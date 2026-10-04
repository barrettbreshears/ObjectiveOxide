# Language-Owned HTTP Router

`runtime/http-router.oox` owns a bounded registry and request-target selection
in Objective Oxide. The native transport driver uses it before response encoding;
the C socket adapter contains no HTTP routing. This is a native-server primitive,
not a replacement for callable `Api`/`Request` providers or production `serve`.

## Registration

Construct `HttpRouter routes: 64 target: 4096 handler: 64 bytes: 32768`.
All limits must be positive. They bound entry count, target/pattern octets,
handler-name octets and the sum of method/pattern/handler payload octets. Payload
accounting is not total-memory acceptance: segment buffers, objects and temporary
matching state have their own unchanged native ceilings.

`[router add: "GET" path: "/items/:id" handler: "item"]` returns an empty
diagnostic on success. GET, HEAD, POST, PUT, PATCH, DELETE and OPTIONS are supported.
Handler names are ASCII identifiers and dispatch keys, not evaluated code or
automatically resolved functions. Patterns must be origin-form paths without a
query. A segment beginning with `:` is a nonempty parameter name containing
ASCII letters, digits or underscore; names cannot repeat within a pattern.
Parameters match one nonempty segment. Literal empty segments and trailing
slashes remain distinct. There are no regex, wildcard or optional segments.

Exact duplicate method/pattern registration fails. Overlapping patterns select
the first registered match; literal routes have no implicit precedence.
Registration failures are sticky in `router.error` and leave accepted count,
payload bytes and entries unchanged. Lookup on a failed registry returns 500
with its diagnostic and no handler; such a registry must not be started.

## Lookup

`[router lookup: "GET" target: "/items/x?view=full"]` returns an independent
`HttpRouteMatch`: status, handler, path, raw query, `hasQuery`, Allow, raw parameter
JSON, matching state and diagnostic. Failed requests do not change the registry.
Results do not share parameter mutation.

- Targets begin with `/`. Path/query accept ASCII URI characters and well-formed
  percent triplets. Fragments, whitespace, controls, non-ASCII literal characters
  and malformed escapes return 400. The first `?` splits path/query; later ones
  belong to query. Over-budget rejection retains no partial path/query.
- Paths and parameters are raw, not decoded or normalized. Encoded slashes stay
  within a segment; dot segments and repeated slashes remain distinct. Never
  treat these values as safe filesystem paths or decode them twice. Strict URI
  decoding, static-root containment and Request query/form APIs remain open.
- Exact method matches select status 200 and their dispatch key. HEAD falls back
  to GET only without an explicit matching HEAD route. Explicit HEAD outranks
  GET fallback regardless of registration order.
- A matched path without the requested supported method returns 405 and Allow.
  GET implies HEAD; matched paths also advertise OPTIONS. Automatic OPTIONS
  returns empty 204 unless an explicit OPTIONS handler exists. Allow is deduplicated
  in GET, HEAD, POST, PUT, PATCH, DELETE, OPTIONS order. Unknown paths return 404,
  without Allow or parameter values.
- Unsupported methods, including lowercase `get`, TRACE and CONNECT, return 501.
  Absolute, authority and asterisk forms are unsupported, including OPTIONS `*`.
  Full origin-server/proxy target acceptance is not claimed.

The HEAD and [405/Allow rules](https://www.rfc-editor.org/rfc/rfc9110.html#section-15.5.6)
follow RFC 9110. [RFC 9112](https://www.rfc-editor.org/rfc/rfc9112.html#section-3.2.1)
specifies origin-form grammar. The driver binds GET/POST `/` to health output and
GET `/items/:id` to raw parameter output. These are conformance endpoints, not a
site or generic callable-handler dispatcher.

## Verification

The packaged driver has source-conformance and executable-bootstrap checks.
The native framing script builds three independently bounded request, response
and routing corpora through the relocated installed compiler. The routing oracle
covers 80 lookups, 16 invalid targets, 14 invalid registrations, four invalid
profiles, registration/target budgets, duplicates, precedence, recovery, raw URI
preservation and detached results. Optimized and ASan/UBSan execution must match
exact output with no diagnostic stderr; ordinary execution uses an empty environment.

The TCP script adds 16 routing wire cases and repeats them under sanitizers.
Existing framing, reset recovery, connection budgets, cumulative output,
deadlines, handles, installed build/run and UTF-8/NUL response checks remain
required. Reports bind final source/image/IR/C hashes. CI runs the same scripts
on macOS/Linux; local macOS checks are not completed Linux CI evidence.

Production `serve` still uses Rust. Native callable Api/Request/Response wiring,
authority/application admission, URI decoding, request-scoped CPU/memory,
streaming, concurrency, TLS, native AI, physical-resource, Linux/staging and
release-lifecycle acceptance remain open. Routing raises or resets no native quota.
