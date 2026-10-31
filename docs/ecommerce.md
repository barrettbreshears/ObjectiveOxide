# E-commerce Applications

Created by Barrett Breshears.

## Compiled Checkout

The source runtime and bootstrap bytecode VM support
`Payment.createCheckout(order, amount, successPath, cancelPath) -> Response`.
The language compiler emits the same four-argument call and configuration/server
effect metadata. String arguments are borrowed; a successful call returns a 303
response pointing to the admitted checkout URL.

Both paths use the existing checkout transport: the provider endpoint must be a
configured HTTPS API URL, the provider credential must come from a private
`payment.provider_secret` binding (at least 16 single-line bytes), and private
endpoint/origin policy takes precedence over public shadows. Declared unavailable
private policy refuses instead of falling back. Order identifiers, positive
amounts and local success/cancel paths are validated before connecting.

Provider redirects are not followed. The bounded response must be successful
2xx, valid UTF-8 and unique-key JSON containing a string `url` at the configured
HTTPS checkout origin. `server.write_timeout_ms` bounds the whole request;
certificate verification and the existing response-size ceiling are unchanged.
Effect metadata does not itself authenticate a provider or enforce a sandbox.

Scalar/native checkout providers remain unsupported. Local TLS fixtures do not
constitute a live-provider, staging, release or production acceptance result.
Never submit raw card data through this API.

## Internal Webhook Authority

Import `runtime/webhook-authority.oox` and call
`[authority verify: rawBody signature: signature timestamp: timestamp]` on a
`WebhookAuthority`. It reads only private `payment.webhook_secret` (at least 32
UTF-8 bytes), samples `Clock.now()` once, and delegates canonical signature,
timestamp framing and inclusive freshness checks to `WebhookSignature`.
Neither public key shadows nor a public `clock.now` setting replace these
providers. Missing/unavailable keys and short keys refuse, rather than returning
a successful or unauthenticated result. Invalid signatures return false.

`payment.webhook_tolerance_ms` is protected policy: a declared private snapshot
precedes public configuration, and declared-unavailable private policy refuses
even when a public shadow exists. Otherwise absent, empty, zero or invalid text
uses 300,000 ms. The shared bounded unsigned normalizer accepts at most 8,192
UTF-8 bytes, ASCII digits with optional leading plus and leading zeroes, and no
whitespace trimming. Unsigned overflow defaults; valid unsigned values above
`9223372036854775807` explicitly refuse instead of narrowing through signed
`Number`. These bounds and unavailable-policy refusal are deliberate differences
from the legacy host, not a claim of unrestricted drop-in compatibility.

Native callers grant `--secret payment.webhook_secret FILE` and
`--time-random system none`. Optional policy uses
`--config payment.webhook_tolerance_ms N` or
`--secret payment.webhook_tolerance_ms FILE`; existing private-file protections
apply. Never expose credential files through public source/output grants.

Verification preserves the exact raw body and signed timestamp. It does not
consume events, prevent replay, validate an event schema, authorize fulfillment,
or perform checkout network requests. This internal adapter does not implement
checkout; bootstrap compiler/VM support is described above, while scalar/native
checkout remains closed. Existing explicit-key/clock/tolerance `WebhookSignature` remains usable
for deterministic policy tests.

## Internal Configured Issuance

`[authority issueConfigured: subject role: role]` and
`[authority csrfConfigured: session]` use `session.ttl_ms` and `csrf.ttl_ms`.
Declared private policy snapshots take precedence over protected public settings.
An absent policy uses the existing 86,400,000/3,600,000 ms default. A declared
private binding that is unavailable refuses issuance, even with a public shadow;
it does not silently fall back. This is deliberately stricter than the bootstrap
host's legacy default-on-unavailable policy. Credentials still come only from the
private `session.secret` binding and keep the 32-byte minimum.

The `SessionIssuancePolicy` language class accepts at most 8,192 UTF-8 bytes of
policy text. Within that bound, positive ASCII decimal syntax matches the current
64-bit host's unsigned parsing, including a leading `+` and leading zeroes.
Whitespace, fractional/exponent syntax, negatives, Unicode digits, zero, overflow,
empty or oversized policy text select the fixed default. No trimming occurs:
private policy files must contain the exact intended text, without a trailing
newline. Invalid internal fallback values and negative clocks refuse.

Expiry uses canonical decimal arithmetic and saturating unsigned-64-bit addition.
It does not narrow through signed `Number` or floating point. Fixed-schema JSON
serialization uses the existing string codec for every string field and emits
only the validated canonical unsigned expiry as a raw number. This supports
expiries above signed-64-bit maximum and saturation at `18446744073709551615`.
Field bounds guarantee the quoted strings fit the codec ceiling. Session/CSRF
envelope bounds remain 4,096/8,192 bytes. Each call samples OS time once, and CSRF
issuance verifies and binds the complete exact session token.

Native callers use existing `--secret session.secret FILE` and
`--time-random system system` grants, with optional `--config session.ttl_ms N`,
`--config csrf.ttl_ms N` or private `--secret session.ttl_ms FILE` /
`--secret csrf.ttl_ms FILE` snapshots. No provider or resource ceiling was added.
Protected policy mutation guards remain in force. Fixed-default methods below
remain unchanged and deliberately ignore these settings.

These are internal APIs, not public `Session.*` emission or unconditional host
parity. The policy-text bound, unavailable-private refusal and opaque nonce
representation are intentional differences. They do not authenticate a login,
authorize a role or consume a CSRF token once. Compiled commerce, public security
linkage and deployment/platform/release evidence remain separate gates.

## Internal Default-Policy Issuance

`runtime/session-authority.oox` provides `[authority issueDefault: subject role:
role]` and `[authority csrfDefault: session]`. These are internal language-library
methods, not compiler support for public `Session.*` calls. The former signs
subject, role, expiry and nonce; the latter first verifies the session and signs
the complete exact session token, expiry and a fresh nonce. Session subjects are
1-256 UTF-8 bytes; roles are empty or 1-64 lowercase ASCII letters, digits or
hyphens. JSON construction escapes quotes, controls and Unicode through the
existing structured JSON API. Tokens retain the 4,096/8,192-byte envelope bounds.

Each call requires the private `session.secret` binding (at least 32 bytes),
samples OS time once, and generates a nonce from two independent `Id.new()` calls.
The nonce is 64 lowercase hexadecimal characters carrying 256 random bits. This
differs from the host issuer's 24-byte base64url nonce; both existing verifiers
treat nonce as opaque, and host verification accepts these tokens. A nonce does
not provide replay prevention or single-use CSRF consumption.

The explicitly named default policy fixes session lifetime at 86,400,000 ms and
CSRF lifetime at 3,600,000 ms. Public configuration, harness changes and caller
token claims cannot select a key, clock, nonce or TTL. These methods deliberately
do not read `session.ttl_ms` or `csrf.ttl_ms`; configurable trusted TTL delivery is
still required before replacing the public API. CSRF expiry may exceed session
expiry, as in the host policy, but validation always rechecks the session.
Nonpositive time and signed-64-bit expiry overflow fail rather than saturating or
issuing an already expired token. The pure `expiry:ttl:` arithmetic helper exposes
no credential or issuance-policy mutation.

Native callers must explicitly grant both providers using `--time-random system
system`, plus the private `--secret session.secret FILE` grant. Missing key,
clock or randomness refuses; no environment/public-config or Rust Session fallback
is used. This closes default-policy issuance only. Public security-call emission,
configurable TTL parity, payment/audit integration, compiled commerce and fresh
release/platform/deployment evidence remain production gates. These methods do
not authenticate a login or authorize granting a role; trusted application code
must establish both before issuing credentials.

Objective Oxide can host the application side of an e-commerce system:
storefront routes, products, search, carts, orders, account state, inventory,
fulfillment workflows, media, jobs, and administrative services.

The repository includes a compact [commerce webhook application]
(../examples/commerce-webhook.oox) that wires migration application, signed
session and CSRF validation, hosted checkout creation, verified payment and
refund webhooks, idempotent finalization, and audit logging. It is a deployment
starting point, not a substitute for provider sandbox verification.
The runtime suite executes that webhook route against a temporary SQLite
database, covering valid delivery, an invalid signature, and a replayed event.
It also starts two simultaneous reservation attempts for one inventory unit and
verifies that exactly one order reserves it.
The checkout route is also executed with an invalid CSRF token and must return
`403` before it can make a provider request.
Its payable order ID and amount come from an `awaiting_payment` order owned by
the signed session and carrying active inventory reservations. Browser form
values cannot select another buyer's order or change the charged amount.
The bootstrap PostgreSQL payable-order lookup returns a runtime error for NULL,
wrong-type or malformed order-ID/amount fields instead of panicking while reading
the row. These are invalid checkout records, not zero/default payable amounts.
Positive amounts and JSON escaping retain their existing behavior. Local
synthetic protocol tests cover decoding, not real PostgreSQL schema/query/TLS
interoperability. Cart-add and checkout-preparation PostgreSQL readers now also
use fallible required-column decoding for product/cart fields, currency, item
count and item snapshots. Invalid required fields return errors instead of
panicking or constructing default records. Existing transaction error paths
propagate those failures; real PostgreSQL rollback/schema behavior still requires
provider integration tests. Optional generic query results keep their separate
NULL-to-JSON-null policy.
PostgreSQL reservation release, consume and expiry count readers also use
fallible decoding. Those counts and checkout item counts must be non-negative
and fit the host's `usize`; invalid values return errors rather than panicking
or wrapping into large counts. This does not change reservation SQL, locking,
payment finalization or SQLite behavior. Synthetic count-reader tests do not
certify real PostgreSQL concurrency, transaction rollback or schema behavior.
The sample checkout route creates that order with
`[db prepareCheckout:customer:order:provider:]`. The primitive closes only the buyer's
active cart, snapshots the current active catalog price and product details,
creates active inventory reservations, and returns the server-calculated total.
All of those changes commit together. An empty, already closed, unavailable, or
out-of-stock cart returns `{"ready":false}` and remains available for a later
retry where appropriate.
SQLite storefront deployments can use the built-in snapshot and restore
operations described in [Databases](databases.md#backup-and-restore). The
runtime suite verifies a snapshot, a subsequent mutation, and restoration of
the original contents.
The sample application also serves `GET /catalog`, a session-owned `GET /cart`,
`POST /cart/items`, and a session-owned `GET /orders?id=...` record lookup.
The cart route validates its CSRF token and positive quantity, creates or
updates only the buyer's active cart inside one database transaction, and reads
the unit price and currency from the active catalog row. It never accepts a
price or currency from the browser. An unavailable product returns `404` with
no cart or audit mutation. Its database parameters are constructed with
`Json.array`, `appendString:`, `appendNumber:`, and `encode`, so request
identifiers and form values stay bound as query values instead of being joined
into SQL text.
Use `GET /health` for liveness checks. Built-in metrics and peer diagnostics are
disabled until the deployment provides `OOX_SERVER_ADMIN_TOKEN`. Monitoring
infrastructure must send that value in `X-Oox-Admin-Token` to read `GET
/metrics`, `GET /peers`, or `GET /peers/health`. Keep this token outside
browser-delivered code. The metrics endpoint reports request, error-class,
response-byte, uptime, and active-job signals.

## Payment Boundary

The application must use a payment provider's hosted checkout page. It may
create a checkout session, redirect the buyer to that provider, receive a
verified webhook, and update an order transactionally. It must never collect,
store, log, or proxy raw card numbers, security codes, or payment credentials.

This keeps payment-page handling outside the Objective Oxide application and
lets the commerce system focus on its own order lifecycle.

## Redirects

`Response.redirect(target)` returns a `303 See Other` response. Redirect
targets must be local absolute paths, such as `/cart` or
`/checkout/complete`. External URLs, protocol-relative URLs, and targets with
line breaks are rejected by the runtime.

Hosted payment redirects use `Payment.checkoutRedirect(sessionUrl)` instead.
Set `payment.checkout_origin` to the provider's exact HTTPS origin in the
deployment profile. The runtime rejects a session URL that does not stay on
that origin, preventing an application-controlled checkout URL from becoming
an open redirect.

Source execution and the direct host VM share these HTTPS origin/target checks.
Host embedders supply the protected `payment.checkout_origin` setting through
trusted runtime options; a private policy binding takes precedence, and a
declared-unavailable binding cannot fall back to a public origin. Missing or
malformed origin policy refuses before producing a response. The VM returns its
existing redirect representation; HTTP serving emits a 303 and Location header,
not the internal redirect content-type marker. Invalid targets produce the
existing redacted handler error without Location, and subsequent requests recover.
This operation performs no provider request and creates no checkout session.
The language compiler emits the checked one-String/Response call with canonical
`configuration` metadata, without time or network effects. Emitted code uses the
same host VM provider and protected policy; no origin policy is embedded or
implicitly admitted. Scalar/native providers remain unsupported, and native
lowering of an actual emitted redirect module still refuses. This is not complete
compiled-commerce or native acceptance.

`Payment.createCheckout(order, amount, successPath, cancelPath)` is the
dedicated provider-session path. Configure a fixed HTTPS
`payment.provider_api_url`, the exact `payment.checkout_origin`, and the
environment-backed `payment.provider_secret`. The runtime sends canonical JSON
with `orderId`, integer `amount`, `successPath`, and `cancelPath`, validates
the provider certificate with the platform verifier, bounds the response, and
requires a JSON response containing a `url` on the configured checkout origin.
The API endpoint is deployment configuration, not application input. A provider
adapter must accept that request and return the documented response shape.

Source and bootstrap-VM checkout creation prepare a private request snapshot
before creating the transport: normalized trusted endpoint/origin, private-only single-line
provider credential, and bounded structured JSON with an exact integer amount.
Private policy bindings take precedence and declared-unavailable bindings do not
fall back to public settings. Public credentials cannot authorize checkout.
Invalid policy or payload refuses before any connection; focused loopback checks
verify that ordering and subsequent runtime recovery. The authorization header
is separate from the JSON body. This preflight extraction preserves platform TLS,
no-follow redirects, response limits and the whole-request deadline. The language
compiler emits this call for the bootstrap VM; scalar/native providers remain
unsupported.

The private plan now also owns the shared bounded POST/result path. Both execution
paths subtract preflight time from the whole-request budget before creating
the transport, preserves sub-millisecond precision and refuses an expired budget
before connecting. Response validation remains inside the original total budget.
Production continues to use platform certificate verification and never follows
provider redirects. Loopback TLS tests exercise exact POST headers/body, accepted
2xx responses, refused status/URL/JSON/UTF-8/truncated results and rejection of an
untrusted root before application bytes. The fixture CA is test-local; no
production root override or TLS verification bypass was added. Failure after
sending does not prove the provider rolled back; no automatic retry, durable
idempotency guarantee or live-provider acceptance is established here.

VM checkout creation was explicitly approved for implementation and local testing
only. Both host- and language-emitted bytecode exercise synthetic private policy
against loopback TLS fixtures. Tests verify public credentials cannot authorize
checkout, unavailable private policy fails closed, and failures recover without
success output or credential leakage. Result admission rejects missing/non-string
URLs, nested escaped duplicate keys, trailing JSON, origin lookalikes and truncated
bodies. This approval does not authorize live-provider calls, installation or
deployment, and does not establish provider acceptance or production readiness.

```objective-oxide
fn beginCheckout(orderId: String) -> Response {
    return Payment.createCheckout(orderId, 2599, "/checkout/complete", "/cart");
}
```

```objective-oxide
fn beginCheckout(sessionUrl: String) -> Response {
    return Payment.checkoutRedirect(sessionUrl);
}
```

```objective-oxide
fn cartSaved(request: Request) -> Response {
    let response = Response.redirect("/cart");
    return [response withCookie: "session" value: "signed-session-id"];
}
```

`withCookie:value:` only permits a constrained cookie name and opaque value.
It always adds `Path=/`, `HttpOnly`, `Secure`, and `SameSite=Lax`. The runtime
does not expose arbitrary response-header construction to application code.

Handlers can read a named inbound cookie with `[request cookie: "session"]`.
The value is external input until the session verifier validates its signature and
expiry.

`Session.issue(subject)` creates a random signed token and
`Session.subject(token)` verifies it before returning its subject. Declare the
secret through the package manifest, for example
`secret session.secret "OOX_SESSION_SECRET"`; the runtime rejects missing or
short secrets. `session.ttl_ms` controls the lifetime and defaults to one day.

`Session.issueRole(subject, role)` adds a signed role claim and
`Session.role(token)` reads it after signature and expiry validation. Roles are
application-defined lowercase identifiers such as `buyer`, `support`, or
`administrator`; issuing elevated roles must remain inside authorized server
workflows.

`Session.hasRole(token, role)` validates the token and checks an exact role
match. Use it before administrator-only operations and record every successful
or denied privileged operation with `Audit.record`.

Use `Session.csrf(session)` to create a short-lived request-integrity token and
`Session.validateCsrf(session, token)` before accepting a state-changing form.
The token is bound to the verified session. `csrf.ttl_ms` defaults to one hour.

The direct host bytecode VM implements verification calls `Session.subject`,
`Session.role`, `Session.hasRole` and `Session.validateCsrf` using the same private
binding and verifier as source execution. Host embedders must supply a trusted
`RuntimeOptions.secrets` binding for `session.secret` of at least 32 UTF-8 bytes.
Missing, declared-unavailable, empty and short private bindings refuse, even when
a public setting contains a valid key. Argument counts and String types are
checked before credential lookup. Subject/role reject invalid tokens; role/CSRF
predicates return false for invalid tokens after a valid authority is supplied.
Verification uses the host wall clock and the existing bounded canonical token,
signature, claims and exact-session CSRF checks; no configurable clock override
or new acceptance rules are introduced.

The language compiler emits these four verification calls after checking their
String argument and result contracts, with canonical `configuration` and
`time_random` metadata once each. This uses the existing host VM provider, not
linked `SessionAuthority` methods or embedded private keys. Actual emitted
modules still refuse native lowering; scalar execution and generated-native
providers remain unsupported and fail closed.

The direct host VM also supports `Session.issue`, `Session.issueRole` and
`Session.csrf` through the existing source signing helpers and the same private
key requirement. Issuance uses the host clock and fresh 24-byte nonces. Session
and CSRF lifetime lookup shares the source positive-usize parser, private policy
precedence (including unavailable bindings), defaults and saturating expiry.
CSRF issuance first verifies its exact session. Subject byte bounds and role
rules are unchanged. This signs tokens; it does not authenticate a caller or
authorize an administrator role. Applications must establish that authority
before issuance. The language compiler emits all three issuance calls with
checked String arguments/results and deduplicated configuration/time metadata.
Actual emitted code uses this Rust host provider, not embedded credentials or
linked `SessionAuthority` methods. Emitted issuance works only with trusted host
options; scalar/native issuance and native lowering remain unsupported.

Explicit `run file.oox`, `vm file.oox`, `vm-bootstrap file.oox` and
`vm-artifact file.oox` do not load package secrets or admit ambient credentials;
they cannot verify or issue sessions without a separate trusted host entry point. The
manifest declaration above applies to package-aware hosting, not implicit
credential admission for explicit scripts. CLI checks preserve that boundary and
verify refusal before success output; host-options API checks cover successful
verification and reuse of borrowed session/CSRF strings.

`Audit.record(actor, action, target)` writes a structured, append-only local
audit event for commerce and administrator actions. Audit values are bounded
single-line strings and must not include payment credentials or other secrets.
The current Rust source host and direct host bytecode VM (`oox vm`) share the
same provider and field validation (three Strings, each nonempty and at most 256
UTF-8 bytes, with no CR/LF). Both return Unit after successful append and propagate
storage failure before subsequent statements. Bytecode calls check arity and
String types before storage access. The language compiler now emits checked
`Audit.record` calls with canonical `filesystem` and `time_random` metadata, using
the existing three-String/Unit signature. `vm-bootstrap` and a freshly regenerated
`vm-artifact` compiler can execute these calls through the current host provider.
This does not enable native audit providers, public Session/Payment lowering or
compiled-commerce acceptance. Native lowering still refuses audit modules; no
implicit Rust fallback or arbitrary named provider function was added. Host VM
execution uses existing current-host filesystem authority, not a sandboxed
native filesystem grant.
Unix bootstrap audit logging refuses symlinked roots/leaves and nonregular log
files, using descriptor-relative nonblocking append and mode-0600 creation for
new files, subject to umask. On Unix the pinned root and opened leaf must belong
to the effective user, without group/other write or setuid/setgid/sticky mode
bits; the leaf must have exactly one hard link. Admission uses descriptor
metadata before any record write. Rejected existing files are not chmodded,
unlinked or rewritten; safe existing modes such as 0640 are retained. Operators
using shared writable audit storage must provision an isolated root and log
before upgrading, rather than relying on automatic permission repair.

These checks are an admission snapshot, not an attestation of inherited ACLs or
protection against metadata changes or new hard links after admission. Keep the audit
root's ancestors trusted; this is not tamper-proof or
transactionally coupled to order changes, and append errors can follow a
committed database action.

Cooperating Unix source/VM writers take an exclusive advisory `flock` on the
admitted log descriptor with `LOCK_NB`, hold it across the complete `write_all`
and `sync_all`, and release it by closing the descriptor on every return path.
Lock contention fails before writing record bytes, without an unbounded lock
wait or automatic application retry. A successful call now acknowledges OS file
synchronization, which adds per-record I/O cost. This does not attest physical
drive caches, guarantee power-loss survival, synchronize directory/ancestor
creation, or provide crash-tail repair. Writers that ignore advisory locks,
external rotation and post-admission metadata changes are outside this contract.
Write/sync failure can leave bytes present despite a failed call; do not blindly
retry a committed business action. Load and crash-recovery acceptance remain
open. Lock admission does not bound time spent in filesystem writes or sync.
Transient `ENOENT` during leaf open gets at most three attempts against the same
pinned directory with unchanged security flags. Other open errors refuse
immediately; a removed pinned directory never redirects to a replacement path.
Non-Unix retains regular-file-only admission and file synchronization,
without the Unix serialization guarantee. Native `Audit.record` compiler/provider support is
still unavailable. Provide operational log collection/retention.

`Clock.now()` returns the current Unix epoch in milliseconds for timestamps and
reservation expiry. `Id.new()` returns a fresh random 32-character hexadecimal
identifier suitable for application records such as carts and orders. These
values must be generated server-side, not accepted from a buyer request.

## Required Commerce Controls

- Session cookies must be secure, HTTP-only, same-site, and signed.
- State-changing requests need CSRF validation.
- Catalog, inventory reservations, and order transitions need database
  transactions.
- Payment webhooks need signature verification, event idempotency, timestamp
  limits, and an audit record.
- Inventory must be reserved before checkout and released when payment expires
  or fails.
- Administrator actions need authorization and audit logs.
- Buyer uploads must pass the existing media size and MIME validation rules.

## Order Lifecycle

The initial supported order states should be `draft`, `awaiting_payment`,
`paid`, `fulfillment_pending`, `fulfilled`, `canceled`, and `refunded`.
Only a verified provider webhook may move an order from `awaiting_payment` to
`paid`. Each transition should be idempotent, logged, and validated against the
current state.

## Commerce Schema

The base commerce schema is [001-commerce.sql](../migrations/001-commerce.sql).
It defines products, inventory, carts, cart items, orders, immutable order
items, expiring inventory reservations, and idempotent payment-event records.
Apply it through the migration API:

```objective-oxide
let db = Database.open(Secret.require("database.primary"));
let schema = File.read("migrations/001-commerce.sql");
let applied = [db migrate: "001-commerce" sql: schema];
```

Declare `database.primary` as an environment-backed package secret for production.
Private bindings are not available through `Config.get`; `Secret.require` fails
when a declared value is missing rather than reusing a public development URL.
The example's `commerceDatabaseLocator` retains public SQLite settings only when
no private database binding was declared. Explicitly returned secret strings must
not be logged. Session/payment credentials and the diagnostics token also require
trusted private bindings, not plaintext `RuntimeOptions.settings` entries.

PostgreSQL deployments, both fresh installs and upgrades, must also apply
[002-commerce-postgres-bigint.sql](../migrations/002-commerce-postgres-bigint.sql)
under migration ID `002-commerce-postgres-bigint`, after `001-commerce` and before
accepting commerce traffic. The original migration remains unchanged. Its
`INTEGER` columns are 32-bit on PostgreSQL, incompatible with the bootstrap
runtime's signed 64-bit bind/read codecs and millisecond timestamps. The additive
migration widens all 21 numeric commerce columns to `BIGINT`, including the
numeric active flag; it preserves existing values, defaults and constraints.
Do not apply this PostgreSQL-only ALTER COLUMN script to SQLite, whose existing
INTEGER columns already store signed 64-bit values. The commerce webhook example
selects this upgrade for both `postgres://` and `postgresql://` locators before
starting its listener.

Both SQL files are now declared package assets and the updated installer copies
them at their existing `migrations/` paths. Their exact bytes participate in package
and installed-bundle integrity checks. Older release hosts do not accept these
migration asset declarations: a verified rebuild/install is still required before
installed-only commerce startup can be certified. Neither declaring nor copying
SQL executes it; the example applies its provider-appropriate migrations explicitly.

```objective-oxide
let upgrade = File.read("migrations/002-commerce-postgres-bigint.sql");
[db migrate: "002-commerce-postgres-bigint" sql: upgrade];
```

For an existing PostgreSQL deployment, take a provider-managed backup and verify
the actual schema and migration ledger first. Schedule a maintenance window:
[ALTER TABLE](https://www.postgresql.org/docs/17/sql-altertable.html) takes locks
and type changes may rewrite tables/indexes, so test
duration, disk headroom and lock timeout policy on a representative copy. Stop
commerce writers, apply through the migration API, verify all numeric commerce
columns are BIGINT and smoke-test checkout before resuming traffic. Do not
delete/reuse migration IDs, narrow columns to roll back values outside INT4, or
assume this repairs earlier partial writes or customized schemas. A failed
upgrade leaves neither its type changes nor its ledger entry committed; fix the
cause before retrying the same ID. Updated PostgreSQL bootstrap migration runners
now serialize ledger setup/check/apply using a transaction-scoped advisory lock,
with local overlapping-run coverage described in [Databases](databases.md#migrations).
Keep an operational migration owner, explicit ordering and server lock timeouts:
older runtimes and manual SQL do not participate, and concurrent commerce traffic
or hosted deployment is not certified by this migration test.

An opt-in Rust integration test creates and stops a private local PostgreSQL
cluster with Unix sockets only (no existing database URL is accepted). It covers
fresh installs, an existing INT4 database with data, rollback of a failing upgrade,
idempotent migration IDs, numeric widths, retained constraints, 64-bit prices and
timestamps, cart/checkout, insufficient-stock rollback and payment/refund replay.
Run it separately from the default suite:

```sh
OOX_TEST_POSTGRES_BIN="$(pg_config --bindir)" cargo test --offline --locked \
  --manifest-path bootstrap/engine/Cargo.toml --lib postgres_commerce_live_ \
  -- --ignored --nocapture
```

The selected directory must contain `initdb` and `pg_ctl`; run as a non-root user.
This local PostgreSQL test does not certify TLS (the current bootstrap client uses
NoTls), hosted-provider authentication, concurrent checkout/load, production data
volume, Linux/native execution, release artifacts or deployment readiness.

Order creation, reservation, and event recording must use one
`[db transaction: ...]` batch. Payment event IDs are unique per provider, so
replayed webhooks can be recognized without double-changing an order.

`[db prepareCheckout: cartId customer: customerId order: orderId provider: providerName]` is the
commerce-specific alternative for creating a payment-ready order from a cart.
It returns JSON with `ready`, and when ready, a server-authoritative `orderId`
and integer `amount`. It never uses cart-provided price values for the order
snapshot. Reservation expiry is set to fifteen minutes and must be released by
the expiry worker when checkout does not complete. `providerName` must come
from the deployment's constrained `payment.provider_name` setting. The value is
stored with the order, so payment and refund webhooks must match it exactly.

When a transaction needs dynamic, bound values, build its JSON payload with the
typed JSON builders instead of joining strings. `setJson:value:` and
`appendJson:` preserve nested parameter arrays without changing their values:

```objective-oxide
let parameters = Json.array();
[parameters appendString: orderId];
[parameters appendNumber: quantity];

let statement = Json.object();
[statement setString: "sql" value: "INSERT INTO order_items (order_id, quantity) VALUES (?1, ?2)"];
[statement setJson: "parameters" value: parameters];

let statements = Json.array();
[statements appendJson: statement];
[db transaction: [statements encode]];
```

## Webhooks

Declare a provider webhook secret as an environment-backed package secret:
`secret payment.webhook_secret "OOX_PAYMENT_WEBHOOK_SECRET"`. Verify the exact
raw request body with `Payment.verifyWebhookAt(payload, signature, timestamp)`
before reading event fields or changing an order. The source and direct host VM verifier
requires canonical unpadded base64url HMAC-SHA256 over these exact bytes:
`canonical_decimal_timestamp_ms + "." + raw_request_body`. The timestamp is a
nonnegative integer in milliseconds, rendered without leading zeros or a plus
sign for signing; the parsed integer is what the verifier renders. Do not parse
and reserialize the body before signing or verification. The signature is 43
encoded bytes and binds both timestamp and body. Timestamps outside the inclusive
`payment.webhook_tolerance_ms` window (default five minutes) are refused;
negative timestamps or tolerances are refused.

This intentionally replaces the previous body-only signature accepted by
`verifyWebhookAt`; there is no legacy fallback. Providers must sign this exact
format, or a trusted adapter must first verify the provider's original protocol
before signing this internal envelope with its own configured secret. Merely
renaming provider headers or copying signatures from another protocol is not
sufficient. Never re-sign unverified incoming requests. No live provider/native
compatibility is certified here, and no installed release host is promoted.
`Payment.verifyWebhook` retains its body-only HMAC format and provides no
timestamp freshness guarantee; do not use it as a fallback on verification
failure. Keep durable event idempotency: valid signed requests can still be
replayed inside the freshness window.

The direct host VM supports `Payment.verifyWebhook` and
`Payment.verifyWebhookAt`, sharing source signature/freshness helpers and policy
lookup. Host embedders must supply a trusted private `payment.webhook_secret`
binding of at least 32 UTF-8 bytes. Public key shadows and absent,
declared-unavailable, empty or short private keys refuse before returning a Bool.
Arity and String/String/Number types are checked before credential lookup.
Freshness uses the host wall clock, not a `clock.now` setting. Private tolerance
bindings take precedence over protected public settings, including unavailable
bindings; existing source default/parsing and signed-range refusal semantics are
unchanged. This adds no replay store, checkout network request or credential grant.

The language compiler emits these two verification calls with checked
String/String/Number contracts, Bool results and canonical configuration/time
metadata once each. Emitted execution uses the existing Rust host verifier, not
linked `WebhookAuthority` methods or embedded private keys. Checkout creation
compiler emission and bootstrap-VM execution are supported as described above;
scalar/native checkout providers remain unsupported. Explicit `run file.oox`,
`vm file.oox`,
`vm-bootstrap file.oox` and `vm-artifact file.oox` do not load manifest secrets
or admit ambient credentials; the
declaration above is for package-aware hosting. Successful VM verification is
tested through trusted host options, not an implicit CLI credential path.

Webhook routes read the provider signature from a named request header, for
example `[request header: "x-provider-signature"]`, and pass the exact
`[request body]` to the verifier.

Parse fields only after the signature check succeeds. `Json.parse` provides a
typed view of the verified body, while retaining the original string for the
idempotency record and payment finalization call:

```objective-oxide
fn paymentWebhook(request: Request) -> Response {
    let rawBody = [request body];
    let signature = [request header: "x-provider-signature"];
    let timestamp = Number.parse([request header: "x-provider-timestamp"]);
    let verified = Payment.verifyWebhookAt(rawBody, signature, timestamp);

    if verified {
        let event = Json.parse(rawBody);
        let eventId = [event string: "eventId"];
        let orderId = [event string: "orderId"];
        let db = Database.open("sqlite://build/store.db");
        let applied = [db finalizePayment: eventId provider: "provider" order: orderId event: "payment.paid" payload: rawBody];
        if applied {
            return Response.json("{\"ok\":true}");
        } else {
            return Response.json("{\"ok\":true,\"replayed\":true}");
        }
    } else {
        return Response.status(401, "{\"ok\":false}");
    }
}
```

After verification, `[db recordPaymentEvent: eventId provider: provider order:
orderId eventType: eventType payload: rawBody]` stores the provider event once.
It returns `false` for a duplicate `(provider, eventId)` before any order
transition or reservation consumption is attempted.

`[db finalizePayment: eventId provider: provider order: orderId event:
"payment.paid" payload: rawBody]` is the atomic verified-payment path. It
records the event, changes `awaiting_payment` to `paid`, and consumes active
reservations together. A replay returns `false`.
When an order has a `payment_provider`, the verified event provider must match
that binding or the entire transaction is rejected.

`[db finalizeRefund: eventId provider: provider order: orderId event:
"payment.refunded" payload: rawBody]` records a verified refund event and
changes an eligible `paid`, `fulfillment_pending`, or `fulfilled` order to
`refunded` in the same transaction. It does not restore already-consumed stock.
The refund event is idempotent by provider and event id; a replay returns
`false`.
When an order has a `payment_provider`, the refund event must use that same
provider.

The sample exposes `POST /webhooks/refund`. It validates the same provider
signature and timestamp boundary as payment capture, then calls
`finalizeRefund` and records `payment.refunded` in the audit log. Configure the
provider to send only verified refund events to this route.

`[db transitionOrder: id from: current to: next]` permits only declared order
lifecycle transitions and updates only when the stored state matches `current`.
It returns `false` for a stale or replayed transition, avoiding a second state
change.

`[db reserveInventory: orderId product: productId quantity: count expiresAt: time]`
uses an atomic conditional update. It reserves only available inventory for an
`awaiting_payment` order and records one active reservation. It returns `false`
when stock is unavailable, the order is no longer eligible, or the reservation
already exists.

`[db releaseReservations: orderId]` releases all active reservations for an
order and decrements only `reserved_quantity` in the same transaction. It is
idempotent: a later cancellation, timeout worker, or replay returns zero.

`[db releaseExpiredReservations: now]` is the checkout-expiry worker primitive.
It releases every active reservation whose expiry is at or before `now` in one
transaction, returning the number released. Run it from a scheduled job.

`[db consumeReservations: orderId]` consumes active reservations only after the
order is `paid`. It decrements both available and reserved inventory once and
marks the reservations `consumed`; later processing retries return zero.

## Production Gate

The commerce surface is not production approved until it has migrations,
transaction tests, a hosted-checkout integration test account, webhook replay
tests, session and CSRF tests, inventory concurrency tests, audit-log coverage,
backup and restore verification, monitoring, and a successful security review.
