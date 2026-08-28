# Databases

Created by Barrett Breshears.

Objective Oxide provides one parameterized database API for SQLite and
PostgreSQL.

## Open A Database

Use a SQLite locator for an app-local database:

```objective-oxide
let db = Database.open("sqlite://data/app.sqlite");
```

Use a PostgreSQL connection string from package configuration:

```objective-oxide
let db = Database.open(Config.get("database.primary"));
```

Package configuration should keep connection strings in an environment-backed
secret:

```text
secret database.primary "OOX_DATABASE_URL"
```

## Execute And Query

Objective Oxide uses numbered `?1`, `?2`, and later placeholders in application
SQL for both SQLite and PostgreSQL. The PostgreSQL boundary translates those
placeholders to its native form outside quoted strings and SQL comments.

SQL values are supplied as a JSON array and bound by the selected database
driver. Do not interpolate request data into SQL text.

```objective-oxide
[db execute: "CREATE TABLE IF NOT EXISTS notes (id INTEGER, name TEXT)" parameters: "[]"];
[db execute: "INSERT INTO notes (id, name) VALUES (?1, ?2)" parameters: "[1,\"Ada\"]"];
let rows = [db query: "SELECT id, name FROM notes WHERE id = ?1" parameters: "[1]"];
println(rows);
[db close];
```

`execute:parameters:` returns the affected-row count. `query:parameters:`
returns a JSON array of row objects. Supported bound values are `null`,
boolean, number, and string.

SQLite accepts `sqlite://relative/path.sqlite` and `sqlite:///absolute/path.sqlite`.
PostgreSQL accepts `postgres://...` and `postgresql://...` locators.

## Migrations

Use a stable migration id with application-provided SQL. The runtime creates an
`_oox_migrations` ledger and applies a migration once inside a database
transaction. It returns `true` when the migration was applied and `false` when
that id was already recorded.

```objective-oxide
let changed = [db migrate: "001-products" sql: "CREATE TABLE products (id TEXT PRIMARY KEY, name TEXT NOT NULL, price_cents INTEGER NOT NULL)"];
```

Migration SQL is application-controlled schema code, not request input.

## Transactions

`[db transaction: statements]` executes a JSON array of parameterized SQL
statements atomically. It returns the total affected-row count. This is the
required write path for orders, inventory reservations, and their audit state.

## Backup And Restore

SQLite applications can create an online snapshot and explicitly restore it:

```objective-oxide
let snapshot = [db backup: "commerce_20260828"];
let restored = [db restore: "commerce_20260828"];
```

Backup names accept only letters, numbers, hyphens, and underscores. Snapshots
are written beneath `build/backups/` and a duplicate name is rejected. The
runtime uses SQLite's online backup mechanism instead of copying the live
database file. Restore replaces the SQLite database with the named snapshot,
so it belongs in a rehearsed incident-response workflow with the application
stopped or placed into maintenance mode.

PostgreSQL backup and restore remain deployment-provider operations because
application-local snapshot files are not an appropriate production boundary
for a remote database.
