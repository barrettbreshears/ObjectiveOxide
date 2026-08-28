# E-commerce Applications

Created by Barrett Breshears.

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

`Payment.createCheckout(order, amount, successPath, cancelPath)` is the
dedicated provider-session path. Configure a fixed HTTPS
`payment.provider_api_url`, the exact `payment.checkout_origin`, and the
environment-backed `payment.provider_secret`. The runtime sends canonical JSON
with `orderId`, integer `amount`, `successPath`, and `cancelPath`, validates
the provider certificate with the platform verifier, bounds the response, and
requires a JSON response containing a `url` on the configured checkout origin.
The API endpoint is deployment configuration, not application input. A provider
adapter must accept that request and return the documented response shape.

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

`Audit.record(actor, action, target)` writes a structured, append-only local
audit event for commerce and administrator actions. Audit values are bounded
single-line strings and must not include payment credentials or other secrets.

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

The first production schema is [001-commerce.sql](../migrations/001-commerce.sql).
It defines products, inventory, carts, cart items, orders, immutable order
items, expiring inventory reservations, and idempotent payment-event records.
Apply it through the migration API:

```objective-oxide
let db = Database.open(Config.get("database.primary"));
let schema = File.read("migrations/001-commerce.sql");
let applied = [db migrate: "001-commerce" sql: schema];
```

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
before reading event fields or changing an order. The current verifier accepts a
base64url HMAC-SHA256 signature and rejects timestamps outside
`payment.webhook_tolerance_ms`, which defaults to five minutes. Provider
adapters must normalize their signed payload, signature, and timestamp into
this boundary without logging the secret.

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
