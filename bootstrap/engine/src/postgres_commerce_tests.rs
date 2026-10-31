use super::*;
use std::os::unix::fs::DirBuilderExt;

// Opt-in only: always create our own private cluster, never use an existing URL.
struct LocalPostgres {
    root: PathBuf,
    binaries: PathBuf,
}

impl LocalPostgres {
    fn start() -> Self {
        let binaries = PathBuf::from(
            env::var_os("OOX_TEST_POSTGRES_BIN")
                .expect("set OOX_TEST_POSTGRES_BIN to the directory containing initdb and pg_ctl"),
        );
        let root = Path::new("/tmp").canonicalize().unwrap().join(format!(
            "oox-pg-{}-{:016x}",
            std::process::id(),
            rand::random::<u64>()
        ));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let fixture = Self { root, binaries };
        fixture.command("initdb", &["-A", "trust", "--no-locale", "-U", "oox_test"]);
        fs::create_dir(fixture.root.join("socket")).unwrap();
        fixture.command(
            "pg_ctl",
            &[
                "-w",
                "-t",
                "30",
                "-l",
                fixture.root.join("server.log").to_str().unwrap(),
                "-o",
                &format!(
                    "-F -k {} -c listen_addresses='' -c unix_socket_permissions=0700",
                    fixture.root.join("socket").display()
                ),
                "start",
            ],
        );
        fixture
    }

    fn command(&self, name: &str, args: &[&str]) {
        let output = Command::new(self.binaries.join(name))
            .arg("-D")
            .arg(self.root.join("data"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{name} failed: {} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn database(&self) -> DatabaseValue {
        database_open(&format!(
            "postgres://oox_test@localhost/postgres?host={}&sslmode=disable&connect_timeout=5",
            self.root.join("socket").display()
        ))
        .unwrap()
    }
}

impl Drop for LocalPostgres {
    fn drop(&mut self) {
        let stopped = Command::new(self.binaries.join("pg_ctl"))
            .arg("-D")
            .arg(self.root.join("data"))
            .args(["-w", "-t", "30", "-m", "immediate", "stop"])
            .output();
        // Never remove a possibly running server's data directory.
        if stopped.is_ok_and(|output| output.status.success())
            || !self.root.join("data/postmaster.pid").exists()
        {
            let _ = fs::remove_dir_all(&self.root);
        } else {
            eprintln!(
                "PostgreSQL test cleanup failed; retained {}",
                self.root.display()
            );
        }
    }
}

#[test]
fn postgres_commerce_upgrade_preserves_supported_migration_bytes() {
    let migration = include_str!("../../../migrations/002-commerce-postgres-bigint.sql");
    assert_eq!(postgres_migration_sql(migration).unwrap(), migration);
}

fn wait_for_migration_lock(client: &mut PostgresClient, name: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        let waiting: bool = client.query_one(
            "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE application_name = $1 AND state = 'active' AND wait_event_type = 'Lock')",
            &[&name],
        ).unwrap().get(0);
        if waiting {
            return true;
        }
        thread::sleep(Duration::from_millis(10));
    }
    false
}

#[test]
#[ignore = "requires explicit OOX_TEST_POSTGRES_BIN; starts an isolated local PostgreSQL cluster"]
fn postgres_migrations_live_serialize_first_run_retries_and_isolation_defaults() {
    let fixture = LocalPostgres::start();
    let database = fixture.database();
    let mut observer = postgres_client(&database).unwrap();
    for (existing_ledger, first_fails, same_id, isolation) in [
        (false, false, true, "read committed"),
        (true, false, true, "read committed"),
        (true, false, false, "read committed"),
        (true, true, true, "read committed"),
        (true, false, true, "repeatable read"),
        (true, false, true, "serializable"),
    ] {
        observer
            .batch_execute("DROP SCHEMA public CASCADE; CREATE SCHEMA public")
            .unwrap();
        observer
            .batch_execute(&format!(
                "ALTER DATABASE postgres SET default_transaction_isolation TO '{isolation}'"
            ))
            .unwrap();
        if existing_ledger {
            database_migrate(&database, "seed", "SELECT 1;").unwrap();
        }
        observer
            .query_one("SELECT pg_advisory_lock(90001)", &[])
            .unwrap();
        let valid = "SELECT pg_advisory_xact_lock(90001); CREATE TABLE migration_marker (value BIGINT, isolation TEXT DEFAULT current_setting('transaction_isolation')); INSERT INTO migration_marker (value) VALUES (1);";
        let first_sql = if first_fails {
            format!("{valid} SELECT * FROM deliberately_missing_migration_table;")
        } else {
            valid.to_string()
        };
        let second_sql = if same_id {
            valid
        } else {
            "INSERT INTO migration_marker (value) VALUES (2);"
        };
        let named = |name| DatabaseValue {
            locator: format!(
                "{}&application_name={name}&options=-c%20statement_timeout%3D20000",
                database.locator
            ),
            ..database.clone()
        };
        let first_db = named("oox_migration_first");
        let second_db = named("oox_migration_second");
        let (first_waited, second_waited, first, second) = thread::scope(|scope| {
            let first = scope.spawn(move || database_migrate(&first_db, "concurrent", &first_sql));
            let first_waited = wait_for_migration_lock(&mut observer, "oox_migration_first");
            let second = scope.spawn(move || {
                database_migrate(
                    &second_db,
                    if same_id { "concurrent" } else { "following" },
                    second_sql,
                )
            });
            let second_waited = wait_for_migration_lock(&mut observer, "oox_migration_second");
            observer
                .query_one("SELECT pg_advisory_unlock(90001)", &[])
                .unwrap();
            (
                first_waited,
                second_waited,
                first.join().unwrap(),
                second.join().unwrap(),
            )
        });
        assert!(
            first_waited && second_waited,
            "workers did not overlap in lock waits"
        );
        if first_fails {
            assert!(first.is_err());
        } else {
            assert!(first.unwrap());
        }
        assert_eq!(second.unwrap(), first_fails || !same_id);
        assert_eq!(
            observer
                .query_one("SELECT COUNT(*) FROM migration_marker", &[])
                .unwrap()
                .get::<_, i64>(0),
            if same_id { 1 } else { 2 }
        );
        assert_eq!(
            observer
                .query_one(
                    "SELECT COUNT(*) FROM _oox_migrations WHERE id IN ('concurrent', 'following')",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            if same_id { 1 } else { 2 }
        );
        let rows = observer
            .query("SELECT isolation FROM migration_marker", &[])
            .unwrap();
        assert!(
            rows.iter()
                .all(|row| row.get::<_, String>(0) == "read committed")
        );
    }
    observer
        .batch_execute("DROP SCHEMA public CASCADE; CREATE SCHEMA public")
        .unwrap();
    observer
        .query_one(
            "SELECT pg_advisory_lock($1)",
            &[&POSTGRES_MIGRATION_LOCK_KEY],
        )
        .unwrap();
    let timed = DatabaseValue {
        locator: format!("{}&options=-c%20statement_timeout%3D100", database.locator),
        ..database.clone()
    };
    let refused = database_migrate(&timed, "timeout", "CREATE TABLE after_timeout (id BIGINT);");
    observer
        .query_one(
            "SELECT pg_advisory_unlock($1)",
            &[&POSTGRES_MIGRATION_LOCK_KEY],
        )
        .unwrap();
    assert!(
        refused
            .unwrap_err()
            .render()
            .contains("PostgreSQL migration lock failed")
    );
    assert!(
        observer
            .query_one("SELECT to_regclass('_oox_migrations') IS NULL", &[])
            .unwrap()
            .get::<_, bool>(0)
    );
    assert!(
        database_migrate(
            &database,
            "timeout",
            "CREATE TABLE after_timeout (id BIGINT);"
        )
        .unwrap()
    );
}

#[test]
#[ignore = "requires explicit OOX_TEST_POSTGRES_BIN; starts an isolated local PostgreSQL cluster"]
fn postgres_commerce_live_fresh_and_upgrade_schema_support_i64_workflow() {
    let fixture = LocalPostgres::start();
    let database = fixture.database();
    for upgrade in [false, true] {
        postgres_client(&database)
            .unwrap()
            .batch_execute("DROP SCHEMA public CASCADE; CREATE SCHEMA public")
            .unwrap();
        assert!(
            database_migrate(
                &database,
                "001-commerce",
                include_str!("../../../migrations/001-commerce.sql"),
            )
            .unwrap()
        );
        if upgrade {
            postgres_client(&database).unwrap().batch_execute(
                "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES ('legacy', 'LEGACY', 'Legacy', 7, 'USD', 1, 2); INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES ('legacy', 3, 2)"
            ).unwrap();
        }
        let migration = include_str!("../../../migrations/002-commerce-postgres-bigint.sql");
        if upgrade {
            let interrupted =
                format!("{migration}\nSELECT * FROM deliberately_missing_upgrade_table;");
            assert!(
                database_migrate(&database, "002-commerce-postgres-bigint", &interrupted).is_err()
            );
            let mut client = postgres_client(&database).unwrap();
            assert_eq!(client.query_one("SELECT COUNT(*) FROM _oox_migrations WHERE id = '002-commerce-postgres-bigint'", &[]).unwrap().get::<_, i64>(0), 0);
            assert_eq!(client.query_one("SELECT COUNT(*) FROM information_schema.columns WHERE table_schema = 'public' AND data_type = 'integer'", &[]).unwrap().get::<_, i64>(0), 21);
        }
        assert!(database_migrate(&database, "002-commerce-postgres-bigint", migration).unwrap());
        assert!(
            !database_migrate(
                &database,
                "001-commerce",
                include_str!("../../../migrations/001-commerce.sql")
            )
            .unwrap()
        );
        assert!(!database_migrate(&database, "002-commerce-postgres-bigint", migration).unwrap());
        let mut client = postgres_client(&database).unwrap();
        let columns = client.query(
            "SELECT data_type FROM information_schema.columns WHERE table_schema = 'public' AND table_name <> '_oox_migrations' AND data_type IN ('smallint', 'integer', 'bigint')",
            &[],
        ).unwrap();
        assert_eq!(columns.len(), 21);
        assert!(
            columns
                .iter()
                .all(|row| row.get::<_, String>(0) == "bigint")
        );
        if upgrade {
            let row = client.query_one("SELECT price_cents, active, created_at, updated_at FROM products WHERE id = 'legacy'", &[]).unwrap();
            assert_eq!(
                (
                    row.get::<_, i64>(0),
                    row.get::<_, i64>(1),
                    row.get::<_, i64>(2),
                    row.get::<_, i64>(3)
                ),
                (7, 1, 1, 2)
            );
            assert_eq!(
                client
                    .query_one(
                        "SELECT available_quantity FROM inventory WHERE product_id = 'legacy'",
                        &[]
                    )
                    .unwrap()
                    .get::<_, i64>(0),
                3
            );
        }
        let now = unix_time_ms() as i64;
        let parameters =
            serde_json::json!(["p", "SKU", "Item", 3_000_000_000i64, "USD", now]).to_string();
        database_execute(
            &database,
            "INSERT INTO products (id, sku, name, price_cents, currency, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            &parameters,
        ).unwrap();
        assert_eq!(database_execute(&database,
            "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)",
            &serde_json::json!(["p", 6, now]).to_string()).unwrap(), 1);
        assert!(
            database_execute(
                &database,
                "UPDATE products SET active = ?1 WHERE id = ?2",
                "[2,\"p\"]"
            )
            .is_err()
        );
        assert!(
            database_execute(
                &database,
                "UPDATE inventory SET reserved_quantity = ?1 WHERE product_id = ?2",
                "[7,\"p\"]"
            )
            .is_err()
        );
        assert!(database_execute(&database, "INSERT INTO inventory (product_id, available_quantity, updated_at) VALUES (?1, ?2, ?3)", "[\"missing\",1,1]").is_err());
        assert!(database_add_cart_item(&database, "cart", "buyer", "p", 2).unwrap());
        let checkout: JsonValue = serde_json::from_str(
            &database_prepare_checkout(&database, "cart", "buyer", "order", "test").unwrap(),
        )
        .unwrap();
        assert_eq!(checkout["ready"], true);
        assert_eq!(checkout["amount"], 6_000_000_000i64);
        let details: JsonValue =
            serde_json::from_str(&database_checkout_details(&database, "order", "buyer").unwrap())
                .unwrap();
        assert_eq!(details["amount"], 6_000_000_000i64);
        assert!(database_checkout_details(&database, "order", "other").is_err());
        let row = client
            .query_one(
                "SELECT quantity, unit_price_cents FROM order_items WHERE order_id = 'order'",
                &[],
            )
            .unwrap();
        assert_eq!(
            (row.get::<_, i64>(0), row.get::<_, i64>(1)),
            (2, 3_000_000_000)
        );
        assert!(
            client
                .query_one(
                    "SELECT expires_at FROM inventory_reservations WHERE order_id = 'order'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0)
                > now
        );
        assert!(
            database_finalize_payment(&database, "paid", "test", "order", "payment.paid", "{}")
                .unwrap()
        );
        assert!(
            !database_finalize_payment(&database, "paid", "test", "order", "payment.paid", "{}")
                .unwrap()
        );
        let row = client.query_one("SELECT available_quantity, reserved_quantity FROM inventory WHERE product_id = 'p'", &[]).unwrap();
        assert_eq!((row.get::<_, i64>(0), row.get::<_, i64>(1)), (4, 0));
        assert!(
            database_finalize_refund(
                &database,
                "refund",
                "test",
                "order",
                "payment.refunded",
                "{}"
            )
            .unwrap()
        );
        assert!(
            !database_finalize_refund(
                &database,
                "refund",
                "test",
                "order",
                "payment.refunded",
                "{}"
            )
            .unwrap()
        );
        assert_eq!(
            client
                .query_one("SELECT status FROM orders WHERE id = 'order'", &[])
                .unwrap()
                .get::<_, String>(0),
            "refunded"
        );
        assert_eq!(
            client
                .query_one("SELECT COUNT(*) FROM payment_events", &[])
                .unwrap()
                .get::<_, i64>(0),
            2
        );
        assert!(
            client
                .query_one("SELECT MIN(received_at) FROM payment_events", &[])
                .unwrap()
                .get::<_, i64>(0)
                >= now
        );

        assert!(database_add_cart_item(&database, "low-stock", "buyer", "p", 5).unwrap());
        let unavailable: JsonValue = serde_json::from_str(
            &database_prepare_checkout(&database, "low-stock", "buyer", "rejected", "test")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(unavailable["ready"], false);
        assert_eq!(
            client
                .query_one("SELECT status FROM carts WHERE id = 'low-stock'", &[])
                .unwrap()
                .get::<_, String>(0),
            "active"
        );
        assert_eq!(
            client
                .query_one("SELECT COUNT(*) FROM orders WHERE id = 'rejected'", &[])
                .unwrap()
                .get::<_, i64>(0),
            0
        );
        assert_eq!(
            client
                .query_one(
                    "SELECT reserved_quantity FROM inventory WHERE product_id = 'p'",
                    &[]
                )
                .unwrap()
                .get::<_, i64>(0),
            0
        );
    }
}
