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
let db = Database.open(Secret.require("database.primary"));
```

Package configuration should keep connection strings in an environment-backed
secret:

```text
secret database.primary "OOX_DATABASE_URL"
```

`Secret.require` reads the host-resolved private binding and fails if it is
unavailable. It does not read the process environment at execution time or fall
back to a public setting. Public SQLite locators may still use `Config.get`.
The commerce example uses `Secret.bound` to select private bindings, including
declared-but-missing bindings, before allowing a public development locator.
Returned secret strings are ordinary application data: do not log them.

## Execute And Query

Objective Oxide uses numbered `?1`, `?2`, and later placeholders in application
SQL for both SQLite and PostgreSQL. The PostgreSQL boundary translates those
placeholders to its native form outside ordinary single-quoted strings,
double-quoted identifiers, line comments and nonnested block comments. UTF-8
text is preserved in all those scanner states; doubled quote delimiters keep
their existing meaning. A bare `?` is rejected rather than guessed as a bind.

The bootstrap adapter now refuses dollar-quoted bodies, E-string literals,
nested block comments and unterminated quotes/block comments instead of
silently rewriting them. Ordinary single-quoted strings containing any backslash
are also refused: bind such values rather than relying on server-dependent
escape settings. Question-mark operators remain unsupported. Line comments
terminate on CR, LF or CRLF; end-of-input line comments remain valid.

Execute/query templates and every transaction template are validated before
provider connection; a later unsupported transaction entry is refused before
any statement is sent. Raw migration scripts follow the separate Migrations
policy below. These
restrictions follow the boundaries described by [PostgreSQL lexical rules](https://www.postgresql.org/docs/current/sql-syntax-lexical.html)
and its [newline scanner rules](https://raw.githubusercontent.com/postgres/postgres/REL_18_STABLE/src/backend/parser/scan.l).
This is still a supported-subset adapter, not a complete SQL parser, injection
certification or live PostgreSQL deployment test. Keep provider integration and
query-template review as release gates.
Previously misencoded database values or schema names are not repaired by this
adapter change; inspect existing data separately before rollout.

SQL values are supplied as a JSON array and bound by the selected database
driver. Do not interpolate request data into SQL text.

```objective-oxide
[db execute: "CREATE TABLE IF NOT EXISTS notes (id INTEGER, name TEXT)" parameters: "[]"];
[db execute: "INSERT INTO notes (id, name) VALUES (?1, ?2)" parameters: "[1,\"Ada\"]"];
let rows = [db query: "SELECT id, name FROM notes WHERE id = ?1" parameters: "[1]"];
println(rows);
[db close];
```

PostgreSQL integer parameters use the driver's signed 64-bit codec: use `BIGINT`
for columns bound from language Number values. PostgreSQL `INTEGER` is INT4 and
is not accepted by that codec; values are not silently narrowed. Required commerce
integer readers likewise expect BIGINT. Commerce deployments must apply the
[provider-specific additive upgrade](ecommerce.md#commerce-schema), not rewrite
the already-applied base migration. SQLite INTEGER is already signed 64-bit.

`execute:parameters:` returns the affected-row count. `query:parameters:`
returns a JSON array of row objects. Supported bound values are `null`,
boolean, number, and string.
Affected-row counts returned by bootstrap execute/transaction must fit both the
host's `usize` and the language's signed 64-bit Number. Oversized provider counts
and transaction-total overflow return errors rather than wrapping, truncating or
panicking. Zero and supported positive counts are unchanged. Transaction totals
are checked before commit; real-provider rollback still requires deployment
verification. For a standalone execute, SQL has already run when its count is
checked: an oversized-count error does not promise that the write was undone.
Do not automatically retry non-idempotent writes on this error.

Result object keys preserve exact column names. The bootstrap SQLite/PostgreSQL
row adapters refuse duplicate names within a returned row instead of silently
overwriting an earlier value. Use explicit, distinct SQL aliases for joins and
repeated expressions (for example `a.id AS left_id, b.id AS right_id`). Names
are compared exactly and case-sensitively; `id` and `ID` are distinct JSON keys.
An empty result still returns `[]`, even if its unused column names repeat.
A conversion refusal returns an error, not partial JSON rows; it does not undo
side effects of application-provided SQL, including write queries with RETURNING.

The bootstrap SQLite result adapter requires valid UTF-8 for TEXT and finite
numbers for REAL. Invalid text or a non-finite real fails the query instead of
substituting replacement characters or JSON null. Valid text (including embedded
NUL), finite reals, signed integers and actual SQL NULL retain their types.
BLOB results retain the `base64:` string convention; use BLOB for arbitrary bytes.
This check applies to values SQLite exposes to the adapter, not transformations
SQLite has already performed (for example representing a NaN expression as NULL).
It does not change PostgreSQL result conversion or establish resource/time limits.

The bootstrap PostgreSQL adapter preserves SQL NULL as JSON null for its supported
boolean, integer, floating-point, BYTEA and string-compatible result types. Non-null
values continue through the driver's typed binary decoders; unsupported types
and malformed non-null payloads remain errors, including unsupported-type NULLs.
BYTEA NULL is distinct from an empty BYTEA (`"base64:"`). Local loopback protocol
tests cover this conversion; they do not certify a real PostgreSQL deployment,
TLS, authentication, SQL execution or provider integration. PostgreSQL FLOAT4
and FLOAT8 non-finite results (NaN and either infinity) now fail query conversion
instead of becoming JSON null. Actual SQL NULL stays JSON null, and finite FLOAT4
values retain the existing widening to FLOAT8/JSON numbers. This does not add
arbitrary-precision numbers or change the JSON parser's float-rounding behavior.

JSON null parameters use a dedicated PostgreSQL NULL binder, not a nullable
string encoder. Once PostgreSQL determines a parameter's type, null can bind
without a text-type mismatch or value bytes, including integer, boolean, binary
and other server-declared types. Non-null values retain strict existing native
encoders; this is not automatic type coercion or support for arbitrary non-null
arrays, objects or numeric types. PostgreSQL still resolves parameter types and
enforces NOT NULL/domain/schema constraints. NULL binding is shared by execute,
query and transaction statements. Local checked-serializer tests do not establish
real server/schema interoperability or successful SQL execution.

The bootstrap SQLite/PostgreSQL adapters bind JSON integers represented as
signed 64-bit values exactly. An unsigned JSON integer above `9223372036854775807`
is refused instead of silently rounded into a floating-point parameter. JSON
floating-point values retain floating-point semantics, including integral-looking
values written with a decimal point or exponent. This is not arbitrary-precision
JSON parsing: literals beyond the JSON parser's integer representation may
already become floats. Bind large identifiers and exact decimal amounts as
strings with an appropriate database schema; do not route them through floats.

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
Bootstrap SQLite migration SQL now uses the native transaction-control authorizer
guard while executing its batch. COMMIT/END, BEGIN/ROLLBACK and savepoint controls
are refused, so they cannot commit schema early or leave an applied-ledger entry
when the migration returns an error. The guard clears before driver rollback,
ledger insertion and commit. Valid multi-statement schema/data scripts and
idempotent migration IDs retain their behavior, including control words inside
quoted values. Initial creation of `_oox_migrations` is still setup outside the
application migration transaction and can remain after refusal. This is not a
SQL sandbox or full preflight: earlier statements may execute before a later
control is denied, then their transaction is rolled back. Real-provider
verification remains a separate open gate.
Existing databases affected by earlier failed migrations are not repaired by
this guard. Review their schema/data and `_oox_migrations` ledger before retrying;
an old false applied marker still causes that ID to be skipped. Do not blindly
delete ledger entries or rerun non-idempotent migration scripts.

Bootstrap PostgreSQL migrations now preflight the whole SQL script before
connecting or reading the applied-ID ledger. They refuse the managed-batch
transaction-control keywords listed below using the same supported lexical
subset. Raw question marks, JSONB question-mark operators, `?N` text and native
`$N` text are preserved byte-for-byte, not bind-rewritten. This is intentionally
stricter than the former unrestricted migration path: dollar-quoted blocks,
E-strings, literal backslashes, nested comments, unfinished quotes/comments and
some compound/procedural forms are refused. Such scripts need a separately
reviewed migration process, not blind rewriting or a disabled guard. Even an
already-applied ID does not bypass this preflight. This is not a full SQL grammar
or real PostgreSQL atomicity/schema/rollback certification; prior partial schema
or ledger damage is not repaired automatically.

PostgreSQL bootstrap migration runners now acquire one transaction-scoped advisory
lock before ledger creation, applied-ID lookup or application SQL. The reserved
64-bit key is `0x4f4f585f4d494752` (`OOX_MIGR`); avoid reusing it for application
locks. All participating runners in a database serialize, including different
migration IDs and schemas. The migration transaction explicitly selects READ
COMMITTED so a waiting runner's subsequent ledger read sees the completed
migration, even when the connection defaults to REPEATABLE READ or SERIALIZABLE.
This changes isolation only for migrations, not ordinary transactions/queries.
[PostgreSQL advisory locks](https://www.postgresql.org/docs/17/explicit-locking.html#ADVISORY-LOCKS)
are cooperative and transaction-scoped locks release on commit/rollback;
[READ COMMITTED](https://www.postgresql.org/docs/17/transaction-iso.html#XACT-READ-COMMITTED)
uses a fresh snapshot for each statement. Lock errors fail before ledger setup.

This does not impose migration ordering by ID, checksum migration SQL, repair
old ledgers, or coordinate older runtimes/manual SQL that do not acquire the same
lock. Keep deployment ordering, writer quiescence and a single migration owner.
The runtime adds no lock-wait deadline; configure appropriate PostgreSQL
`lock_timeout`/`statement_timeout` and startup policy. A caller may block behind a
slow migration, and lack of permission to acquire the advisory lock is an error.
Local PostgreSQL 17.9 tests cover overlapping first runs, same/different IDs,
rollback/retry, stronger connection isolation defaults and a server-enforced lock
timeout before ledger creation. They do not certify hosted authentication/TLS,
other database versions, general commerce concurrency or deployment readiness.

Run the opt-in concurrency matrix with local PostgreSQL binaries as a non-root
user; it always starts its own private Unix-socket cluster, never an existing URL:

```sh
OOX_TEST_POSTGRES_BIN="$(pg_config --bindir)" cargo test --offline --locked \
  --manifest-path bootstrap/engine/Cargo.toml --lib postgres_migrations_live_ \
  -- --ignored --nocapture
```

## Transactions

`[db transaction: statements]` executes a JSON array of parameterized SQL
statements inside a managed transaction. It returns the total affected-row count.
This is the required write path for orders, inventory reservations, and their
audit state.

Bootstrap SQLite transaction batches refuse application transaction/savepoint
control statements through SQLite's native authorizer, including COMMIT/END,
BEGIN/ROLLBACK and savepoint operations. This prevents application SQL from
committing early and leaving partial writes after a later batch failure. The
guard is installed after the driver begins its transaction and removed before
driver commit/rollback, including early-error cleanup. Ordinary data/schema
statements retain their existing permissions; this is not an untrusted-SQL
sandbox. SQLite migration batches use the same guard as described above.
Bootstrap PostgreSQL managed batches now refuse statement-leading ABORT, BEGIN,
COMMIT, END, PREPARE, RELEASE, ROLLBACK, SAVEPOINT and START through their existing
supported-template scanner before connection. This includes comment/whitespace/
case variants and statement starts after unquoted semicolons, not quoted text or
CASE-expression END. PREPARE is conservatively refused even for ordinary prepared
statements. Existing unsupported lexical forms are still refused, and compound/
procedural forms may be conservatively rejected. This is not a full SQL grammar
validator or live PostgreSQL transaction/rollback certification. Standalone
execute/query retain their existing policy. PostgreSQL migration scripts use the
same control policy without bind rewriting, as described above. Application SQL
must not manage the surrounding transaction itself.

Bootstrap execute/query scalar parameter conversion now completes before
opening a provider connection. Transactions convert the entire batch before
connecting or executing any statement, including refusal of unsupported objects,
arrays and represented unsigned integers above the signed 64-bit range in later
entries. PostgreSQL also retains its supported-template preflight. This is not
full SQL/schema/type/placeholder-count validation: those checks still happen at
the provider, and valid SQL may have side effects. SQLite `Database.open` still
initializes the file; this change prevents invalid later operations from
reopening/recreating a missing database, not that initial creation. Batch size
remains capped at 128 statements; no new byte, memory or execution-time cap is
established by preconverting their parameters.

Transaction JSON must have unique decoded object keys throughout the document.
Repeated `sql` or `parameters` fields, escaped equivalents such as `sql` and
`\u0073ql`, and duplicates inside nested metadata are refused before provider
access rather than silently choosing the last value. Unique metadata remains
ignored, omitted parameters still mean `[]`, and case-distinct keys remain
distinct. This intentionally tightens bootstrap transaction input only; general
`Json.parse`, ordinary parameter-array parsing and raw migration SQL are unchanged.
It does not authorize untrusted SQL, validate SQL/schema behavior, or add a JSON
byte/memory cap. Application-provided SQL remains trusted code.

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

The bootstrap snapshot writer reserves an exclusive random sibling staging file
before invoking SQLite. On Unix, fresh staging/snapshot files request mode 0600
subject to umask; inherited ACLs are not attested. A completed snapshot is
published with a no-replace hard link, not an overwriting rename. Any existing
destination, including a dangling symlink or a file created during the backup,
causes publication to fail without replacing that entry. The filesystem must
support hard links; there is no overwriting/copy fallback.

Owned staging files are removed on normal success/error unwinding, best effort;
unrelated files are not swept. This is not crash recovery, fsync durability,
quota/rotation or stale-lock repair. SQLite sidecar cleanup is not independently
guaranteed. Keep the backup directory and its ancestors trusted; ownership,
symlinked ancestors, mount topology and hostile directory writers are not
attested. Backup publication alone does not certify restore admission; the
bootstrap restore checks below are separate. No installed release host is
promoted by local debug verification.

Bootstrap restore now opens the source with SQLite read-only/no-create and
`SQLITE_OPEN_NOFOLLOW` flags before opening the live destination. Within one
read transaction it requires positive `PRAGMA page_count` and an exact `ok` from
`PRAGMA quick_check(1)`, then restores through SQLite's backup API from that same
open connection. A missing source cannot be silently created and restored as an
empty database. Zero-byte/unmaterialized, corrupt and symlinked source paths are
refused before destination opening. A materialized empty-database snapshot made
by the backup API remains a valid explicit restore.

Use real non-symlinked snapshot paths: bundled SQLite can refuse symlinked
ancestors too. Production paths are not canonicalized to bypass that policy.
The read transaction pins the admitted SQLite view, including WAL snapshots;
it does not attest source provenance or prevent hostile raw filesystem writes.
Validation adds a database scan and does not verify application semantics,
authenticity, encryption or all possible corruption. Maintenance mode and restore
drills remain required. The existing path-based regular-file precheck is not
atomic descriptor admission; SQLite VFS operations are not given a filesystem
deadline or FIFO-substitution guarantee. Keep directory writers/ancestors trusted.
Copy stepping retains three cumulative busy results with 100-ms retry sleeps
and immediate locked/error refusal; this is not a whole-operation deadline or
crash-durability guarantee. Admission refusal is before live destination opening;
later copy failures are a separate boundary. SQLite sidecars remain managed by
SQLite, not independently certified here. Live Linux/provider/native deployment
and installed-release verification remain open.

PostgreSQL backup and restore remain deployment-provider operations because
application-local snapshot files are not an appropriate production boundary
for a remote database.
