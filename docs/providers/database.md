# Database operations (OOX-78)

[Shared sources and scope](README.md) · [Public protocols](../../stdlib/database.oox)
· [SQL contract](../databases.md) · [Commerce](../ecommerce.md)

The manifest's `harnesses/runtime-conformance-host-capabilities.ooxh`
opens SQLite, binds a write and read, and closes the handle. All the
selectors below reach Rust `database_*` helpers or handle accessors in
[both reference dispatchers](../../bootstrap/engine/src/runtime.rs). Neither
ScalarVm nor the C emitter exports a database provider. Preserve the existing
contracts when moving policy to Objective Oxide and isolating driver calls.

| Protocol | Declared selectors | Owner, result and boundary | Example regression | Next |
| --- | --- | --- | --- | --- |
| `DatabaseFactory` | `open:` | `Database.open` probes a SQLite path. PostgreSQL accepts postgres or postgresql locators and defers connection until use. Reject other schemes. | `sqlite_database_binds_parameters_and_returns_json_rows` | OOX-102, OOX-103 |
| `DatabaseConnection` | `locator`, `close` | Rust stores the original locator and a closed flag. Close changes handle state. Operations check the flag, while locator reads can return credentials. | `compiler-bootstrap-vm-database.ooxh` | OOX-102, OOX-103 |
| `DatabaseConnection` | `execute:parameters:`, `query:parameters:` | Bind JSON arrays, return checked affected counts or JSON rows. Reject ambiguous names, invalid numbers and unsupported SQL forms. | `sqlite_database_refuses_duplicate_result_names_without_partial_json`, `postgres_placeholder_preflight_precedes_provider_access_for_all_operations` | OOX-102, OOX-103 |
| `DatabaseConnection` | `migrate:sql:` | Apply once under a transaction with an ID ledger. PostgreSQL uses an advisory lock. IDs allow 1–128 ASCII letters, digits, underscores or hyphens. | `sqlite_migrations_are_transactional_and_idempotent`, `postgres_migration_control_preflight_precedes_connection_for_later_statements` | OOX-104 |
| `DatabaseConnection` | `transaction:` | The public argument is a JSON batch of 1–128 statements. Refuse application transaction controls, check the total before commit and roll back failures. The manifest mentions callbacks but exposes no corresponding selector. | `sqlite_database_transaction_cannot_commit_early_and_leave_partial_writes` | OOX-105 |
| `DatabaseConnection` | `backup:`, `restore:` | SQLite publishes a new snapshot under `build/backups` and validates the source before restore. Names follow the migration ID limits. PostgreSQL requires deployment snapshots. | `sqlite_backup_and_restore_preserve_the_snapshot`, `sqlite_restore_refuses_zero_byte_snapshot_without_erasing_live_data` | OOX-106 |
| `DatabaseConnection` | `addCartItem:customer:product:quantity:`, `prepareCheckout:customer:order:provider:`, `checkoutDetails:customer:` | Check positive quantity, single-line checkout IDs up to 256 bytes, customer ownership and active stock. Snapshot prices and reserve inventory atomically. | `checkout_preparation_atomically_snapshots_cart_prices_and_reserves_inventory` | OOX-107 |
| `DatabaseConnection` | `reserveInventory:product:quantity:expiresAt:`, `releaseReservations:`, `releaseExpiredReservations:`, `consumeReservations:` | Require available stock, positive quantity and future expiry. Release once, expire by time, consume against payment. | `concurrent_inventory_reservations_do_not_oversell`, `consuming_reservations_requires_payment_and_is_idempotent` | OOX-108 |
| `DatabaseConnection` | `transitionOrder:from:to:`, `recordPaymentEvent:provider:order:eventType:payload:`, `finalizePayment:provider:order:event:payload:` | Guard state edges, deduplicate per provider, bind order and provider, and commit inventory and payment together. Event fields are 1–256 bytes on one line, payloads 1–1,048,576 bytes. | `order_transitions_are_state_guarded_and_allow_only_declared_edges`, `payment_finalization_is_atomic_and_replay_safe` | OOX-109 |
| `DatabaseConnection` | `finalizeRefund:provider:order:event:payload:` | Verify the provider and event bounds, then atomically record the event and refund transition. | `refund_finalization_requires_the_bound_provider`, `refund_finalization_is_atomic_and_replay_safe` | OOX-110 |

## Provider limits to qualify

The bootstrap reopens connections per operation. SQLite uses rusqlite.
The postgres client selects NoTls and translates numbered placeholders outside
supported quoted regions. Its integer binding expects BIGINT. Locate deadlines
at the provider before claiming bounded waits, especially during migrations.
OOX-102 and OOX-103 also need close and reuse tests across aliases. Source
dispatch updates the receiver variable, while the VM shares a mutable handle.

## Platform evidence

On macOS arm64, all 13 harness checks and 52 focused Rust tests passed.
The PostgreSQL subset covers preflight and SQL handling. Live PostgreSQL,
native driver execution and matching Linux evidence remain open.

```sh
./bin/oox harness harnesses/compiler-bootstrap-database-arity.ooxh harnesses/compiler-bootstrap-vm-database*.ooxh harnesses/runtime-conformance-host-capabilities.ooxh
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- sqlite_database_ sqlite_migration_ sqlite_migrations_ postgres_placeholder_ postgres_transaction_ postgres_migration_ sqlite_transaction_ sqlite_backup_ sqlite_restore_ checkout_details_ inventory_reservations_ order_transitions_ payment_event_records_ payment_finalization_ refund_finalization_ checkout_preparation_ consuming_reservations_ releasing_reservations_ expiring_reservations_
```
