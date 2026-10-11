# Native HTTP Application Dispatch

## Public Api Provider

Import `runtime/http-api.oox` (or its relative import path) to bind `Api.new()`
to the declared `.oox` `httpApiNew() -> Api` provider. The compiler requires
exact zero-parameter/Api-result metadata when class Api is declared; a missing
or mismatched provider is a diagnostic, not a Rust fallback. Without that
class, legacy host Api compilation remains unchanged.

The language Api owns an application and transport. `get:use:`, `post:use:`,
`put:use:`, `patch:use:` and `delete:use:` register only
`&Request -> Response` callbacks; invalid signatures and router errors remain
sticky and do not increment route count. Defaults are 64 routes, 2,048 target
characters, 16,384 route bytes, 1 MiB request/response bodies, 32 headers,
8,192 head characters and 2,048 line characters. The application/transport
objects remain inspectable; admission applies the existing HTTP profiles.

`listen:` returns `HttpServerResult` and runs the shared `.oox` server loop.
It rejects ports outside 0 through 65535 before consulting TCP. A positive
port must equal the explicitly granted listener's bound port; zero selects
that grant's port, including an ephemeral listener. It never creates an
implicit network grant. Use installed native `serve` for the service profile.
Native capability admission requires the listener grant at executable startup
even when an invalid-port or invalid-handler branch never consults TCP.
The bundled `runtime/native-server.oox` demonstrates this public API.

This provider does not migrate default host command dispatch, accept legacy
owned-Request handlers, implement Response.file/streams, or contain fatal
runtime failures. Source/VM/TCP acceptance is recorded in production-readiness.

## Explicit Handler Failure Recovery

All three language dispatch forms use checked `Function.invokeAsElse` contracts:
public `&Request -> Response`, internal `&HttpApplicationRequest -> Response`,
and legacy `(&HttpApplicationRequest, &mut HttpApplicationResponse) -> ()`.
Only valid explicit `Runtime.fail` recovers. The fallback marks `handlerFailed`;
dispatch discards the partial response and creates a fresh empty 500 response
under the original application limits. Partial bodies, headers, redirects and
handler-expanded limits are never sent. GET and HEAD use the same empty fallback.
Intentional returned 500 responses do not count as handler failures.

Transport results expose `handlerFailed`, with the redacted diagnostic
`HTTP handler failed`; private Runtime.fail text is not copied to HTTP output or
server diagnostics. Server results count `handlerFailures` independently of
`written`/`failed`: a successfully written fallback increments both `written`
and `handlerFailures`, not `failed`. A failed fallback write also increments
`failed` and reports `response write failed`. Counters are independent per run.
Resource exhaustion, signature/result admission and other fatal runtime errors
are not caught. Prior output, shared mutations and external effects are not
rolled back; this is not a general transaction or descriptor-cleanup boundary.

The packaged `runtime/http-handler-recovery-driver.oox` covers all handler forms,
nested factory failure, partial response disposal, repeated recovery, following
healthy dispatch, redaction and accounting. Native and TCP acceptance must use
a matching fresh compiler image; see the current production-readiness entry.

## Content-Type Metadata

`[request contentType]` returns an independent `HttpMediaType`: `count`,
`essence`, `parameters`, `charsetPresent`, `charset` and `error`. It uses the
existing singleton header query, so missing fields have count zero without a
parse error; duplicate header fields propagate `ambiguous HTTP header` rather
than selecting a value. An empty present field is invalid.

The parser follows [RFC 9110 media-type syntax](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.3.1):
case-insensitive type/subtype and parameter names, semicolon-separated token or
quoted values, and quoted-pair unescaping. Values retain case and whitespace.
Empty parameter segments are allowed; whitespace around `=` is not. Comma lists,
incomplete quotes and trailing non-parameter text are rejected. The current
ASCII-only request profile excludes obs-text. This application profile rejects
duplicate parameter names even if their values match, rather than choosing a
first or last value.

There is a 1,024-character input ceiling and a 32-parameter ceiling; inherited
request/header limits still apply. Failed construction exposes empty essence,
empty parameters and no charset, with `invalid Content-Type`,
`duplicate Content-Type parameter`, `Content-Type character limit` or
`Content-Type parameter limit`, or the upstream header error. Results are normal
mutable nominal objects, not authenticated capabilities; parser cursor/helpers
are implementation state, not a supported reparsing API.

`[media utf8Error]` is a metadata admission helper. It propagates parsing errors,
returns `missing Content-Type` for an absent field, and accepts absent charset or
case-insensitive `UTF-8`. Other explicit charsets, including an empty quoted
charset, return `unsupported Content-Type charset`. Accepting an absent charset
is this helper's explicit UTF-8 policy, not a universal default for every media
type. It does not decode the payload, decompress Content-Encoding, verify a
media-type registration, validate multipart boundaries, or parse JSON/forms.
`HttpBodyOctets.utf8` remains independently available and ignores these metadata.

## Reusable Connection Exchange

`runtime/http-transport.oox` owns the read/framing/dispatch/encode/write sequence
in `HttpTransport.exchange:application:`. Construct a transport with inbound
`body`, `headers`, `head` and `line` limits, and pass an accepted TCP handle plus
the existing application. Request framing, application contexts and response
encoding are local to this call; the returned `HttpTransportResult` contains only
`bodyBytes`, `written` and `error`, not request/response graphs. Each invocation
creates an independent result. The transport and router can be reused.

The caller owns the handle and must call `Tcp.close` after every normal return,
including errors. Exchange neither accepts nor closes connections. Transport
read errors are `connection byte limit`, `peer failed`, or `read timeout` and
skip dispatch. Framing rejection continues through application dispatch to an
HTTP 400 response. Before writing, `encodeWithin:body:headers:bytes:` tightens
response framing to the application's configured body/header/head ceilings.
A handler replacing its framing with a larger profile cannot enlarge these
limits; already stricter response ceilings remain stricter. Header counts are
checked again after tightening, including fields added under the larger profile.
The transport then replaces framing with `[framing validated]`, a fresh bounded
copy built by parsing stored CRLF fields and passing every name/value through
`field:value:` again. Reserved framing headers, control bytes, malformed lines
and actual header-count overflow are rejected even if a handler assigned raw
`fields` or forged `headers`. Repeated fields retain order and one canonical
separator space is consumed/re-emitted; value whitespace and colons survive.
The single-response transport rejects handler status 100 through 199 with
`informational response cannot complete HTTP exchange`. These cannot be the
only response before closing a connection; protocol upgrades and interim/final
response sequences are not implemented. The error becomes a bounded empty 500,
including for HEAD. The generic `HttpResponseFraming.encode:` remains capable
of encoding informational frames; this admission rule belongs to the transport.
Incoming `Expect` fields are rejected once the complete request head has been
parsed, before waiting for body bytes. The current transport does not implement
100-continue negotiation; any Expect presence (including an empty, repeated or
unknown value) receives an empty 417 Expectation Failed and connection close.
The request framing parser remains policy-neutral. Ordinary requests without
Expect retain their existing body-reading behavior.
Response encoding errors use `encodeOrError:` to attempt a
fresh, empty HTTP 500 response under the original body/header/head limits. No
handler headers or body are copied into the fallback. `error` preserves the
original encoding diagnostic even when `written=true`; a profile too small to
encode the fallback still closes without writing. An unsuccessful write returns
`response write failed` with `written=false`.
There is no retry after a potentially partial response. A successful write sets
`written=true`. `bodyBytes` reports the admitted body bytes even on failure.

This creates a request-local call boundary, not a guaranteed immediate GC pass
or an arena reset. Native fatal resource errors remain process failures. The
transport does not validate handler admission again, reset global budgets,
implement keep-alive, concurrent connections or indefinite server operation.

## Language-Owned Server Loop

Native request handlers can decode retained form bodies using
`[request form: fields bytes: bytes]`, which returns `HttpForm` with explicit
diagnostics and duplicate-aware lookups. See [the strict form contract](http-form.md).
The separate `[request form: "name"]` selector returns a String with the old
`Request.form:` lookup policy. `[request formValue: "name" bytes: limit]`
returns `HttpFormValue` with an explicit encoded-body limit and missing/empty
distinction. Both compatibility selectors ignore Content-Type metadata and
normalize raw body UTF-8 before percent decoding, matching the existing Rust
HTTP boundary. See [the compatibility contract](http-form.md#migration-boundary).
This native request API does not yet replace the Rust-owned `Request` type or
the production `Api`/`Response` dispatch surface.

`runtime/http-server.oox` supplies `HttpServer application:transport:` and
`[server run: requests idle: idle]`. It owns sequential accept/exchange/close,
including close after normal transport failures. A positive request limit counts
accepted connections, not successful writes; zero leaves that limit disabled.
The idle limit counts consecutive accept timeouts and resets after an accepted
connection; zero disables idle termination. Negative limits return
`invalid HTTP server profile` without accepting. Disabling both limits requests
continuous serving, not an indefinite-lifetime guarantee.

`[server admission]` checks router/handler admission, inbound parser limits and
response limits before the first accept. Admission also encodes the empty 500
fallback with the configured response limits. A positive head ceiling that
cannot hold that frame returns `HTTP response profile cannot encode error fallback`
without accepting or waiting on a connection. The current frame requires 76
bytes; zero body and custom-header allowances are supported. Direct framing and
transport helpers retain their existing strict/no-write behavior for undersized
profiles. Construction takes ownership of the
application and transport values; do not reuse moved arguments or mutate server
profiles or registration during a run.
The result is independent per invocation: `accepted`, `written`, `failed`, `handlerFailures`,
`timeouts`, `lastError`, `error` and `reason`. `written` counts transport writes,
including HTTP error responses, not HTTP 2xx responses. Exchange diagnostics set
`lastError`; only unsuccessful writes increment `failed`. Neither ends the loop.
Request parser and expectation rejection diagnostics are retained even when
their 400/417 reply writes successfully. Recovered handler failures use the
redacted handler diagnostic; otherwise response encoding errors take priority
over request errors. Write failures take priority over all of them. These diagnostics
remain local result metadata, not response-body content. Later healthy exchanges
do not erase the server's last error.
An oversized Content-Length rejected by the parser produces an empty 413
Content Too Large without reading the advertised body or dispatching a handler.
Leading-zero and larger-than-integer advertised lengths retain the same bounded
parser rejection. Malformed lengths still produce 400; Expect rejection remains
417 when it is the first parser/transport error. Generic parsing is unchanged.
After a successfully written parser/Expect rejection, transport discards at most
`maxHead` further bytes before closing. Discarding uses the same absolute
connection deadline and input-byte grant, retains the original diagnostic and
does not store/parse bytes or dispatch a handler. EOF, timeout, peer failure or
byte-grant exhaustion stops it. This avoids reset-on-close for small queued
header/body tails. A client that stays open can occupy the connection until its
existing deadline. Beyond the discard ceiling, queued bytes can still cause a
reset; this is bounded best-effort rejection delivery, not unlimited draining,
connection reuse or a guarantee of graceful delivery for arbitrary input.
`HttpTransportResult.discardedBytes` counts only bytes discarded after a written
rejection, separate from parser `bodyBytes`. `discardReason` is empty when no
discard is attempted; otherwise it is `eof`, `read timeout`, `peer failed`,
`connection byte limit` or `discard limit`. Post-write cleanup does not replace
the original request/response diagnostic or change the successful write count.
Server run results aggregate `discardedBytes`, `discardTimeouts` and
`discardLimits` (discard-ceiling or connection-byte exhaustion). They retain
`lastDiscardReason` across later healthy exchanges, but reset all counters for
each run. `timeouts` remains accept timeouts only; cleanup timeouts do not count
as failed writes or replace `lastError`. `[result record: exchange]` centralizes
exchange accounting without incrementing accepted connections.
Admission failures
set `error` with reason `admission`; normal limits produce `request limit` or
`idle limit`. There is no automatic retry of a partially written response.

Use an explicit native `--resource-profile service` for renewal at accept
boundaries; the library cannot select a resource profile or grant a listener.
Default/compiler profiles keep cumulative process budgets. The server does not
close the listener when returning at a request or idle limit, so it can run again
on the granted listener. In the explicit service profile, SIGINT/SIGTERM set a
stop flag. An active exchange retains its existing deadline and byte limits and
can finish before the next accept closes the listener and returns `-1`.
`HttpServer` reports reason `stopped` without counting an accept timeout.
This also applies during post-rejection discard: a stop signal does not cancel
cleanup or grant a fresh deadline. The native TCP verifier receives the complete
413 before signaling, sends eight late bytes without closing the peer, and
requires a cleanup timeout followed by `stopped`, with one successful write,
zero failed writes/accept timeouts and the original oversized-body diagnostic.
Both SIGINT and SIGTERM run in ordinary and ASan/UBSan service builds.
Repeated stopped accepts return `-1`; accepting with an open connection remains
an error. The signal handler only writes a `sig_atomic_t` flag.
Default/compiler profiles retain their original signal disposition. Further
signals do not force termination; a supervisor must supply escalation if needed.
There is no keep-alive, concurrency or recovery from process-fatal quota errors.

## Same-Process Lifecycle Regression

The native TCP verifier generates a bounded connection loop from the transport
driver, retaining application/router initialization and listener announcement
outside that loop. It runs the 37 routing wire cases four times against the same
process and listener: 148 connections in order. Each response is compared byte
for byte, including binary payloads, UTF-8 rejection, invalid targets, duplicate
headers and method handling. Completion requires 148 successful writes and
connection closes, clean process exit, and no timeout or stderr diagnostics.
The same sequence runs under ASan/UBSan. Fixture source/C hashes are recorded in
the report alongside `sameProcessHttpRequestsVerified` and its sanitizer count.
The verifier also compiles the reusable `HttpServer` and runs the same sequence
in default and service profiles, normally and under ASan/UBSan. Separate native
checks verify two idle timeouts with an unlimited request count and a read
timeout followed by a successful exchange on the same server. Library source/C
hashes and explicit lifecycle fields distinguish these from the handwritten
transport-loop checks.

This is a bounded regression, not an indefinitely running server, concurrent
load test, memory-usage measurement, or proof of per-request reclamation. The
shipped transport driver remains one-shot. Global execution/output budgets and
production server lifecycle integration remain separate acceptance gates.

`runtime/http-application.oox` connects the bounded router to retained named
function values. `runtime/native-http-transport-driver.oox` uses this path;
application behavior is no longer selected by string comparisons in the
transport loop.

Register a handler within the existing router profile:

```oox
fn health(request: &HttpApplicationRequest, response: &mut HttpApplicationResponse) {
    response.body = "ok";
    [response.framing field: "Content-Type" value: "text/plain"];
}

fn main() {
    let router = HttpRouter routes: 4 target: 128 handler: 32 bytes: 256;
    [router bind: "GET" path: "/" callback: health];
    let application = HttpApplication router: router body: 1024 headers: 2 head: 256;
}
```

`bind:path:callback:` first compares `Function.signature` with an exact
contract: `(&HttpApplicationRequest, &mut HttpApplicationResponse) -> ()` or
`(&HttpApplicationRequest) -> Response` or `(&Request) -> Response`.
It then admits the route through existing count,
method, pattern and byte-budget checks and attaches the callback to that entry.
Failed admission does not attach a callback or increment the route count;
signature rejection also leaves route bytes and the previously admitted callback
unchanged. Owning parameters, a read-only response, reversed/wrong parameter
types, missing/extra parameters, other result types and absent metadata are not
admitted. Existing router errors remain sticky and take precedence. Handler
bodies do not run during validation. String-only diagnostic routes still work for
lookup, but application dispatch returns 500 rather than manufacturing a
successful empty response.

Returned handlers can use public factories after importing the application:
`fn page(request: &HttpApplicationRequest) -> Response { return Response.html("<h1>My site</h1>"); }`.
The application invokes them through `Function.invokeAs` and the global
`httpApplicationResponseContract`; the contract body never runs. It copies the
returned body and builds fresh response framing for status, Content-Type,
Location and cookies under the application limits. The borrowed reply form
continues to use `invokeBorrowed:with:`. See
`docs/http-public-response.md` for representation and factory restrictions.
`harnesses/runtime-http-returned-response.ooxh` and the native returned-response
smoke cover this form; native TCP smoke verifies HTML, HEAD, redirect/cookie and
OPTIONS bytes in normal and ASan/UBSan executions. Default production API/listener
migration and request-local runtime failure containment remain separate gates.

Public handlers can instead declare `fn page(request: &Request) -> Response`.
Route lookup retains this request kind, and dispatch builds a public Request
snapshot from framing and matched parameters before invoking
`httpPublicResponseContract`. Owned Request and non-Response results are rejected
before registration. Installed native application tests cover decoded
parameters/query, cookies/forms and HEAD; the 71-case TCP routing suite includes
public GET and HEAD wire checks in normal and ASan/UBSan builds using image
`build/install/native-public-lookup-2026-10-07`. This does not migrate the default
production listener or provide request-local recovery from fatal runtime errors.

`dispatch:` requires complete, error-free request framing. Invalid or incomplete
requests return 400 without running a handler. Invalid response profiles and
router configuration errors return 500. Unsupported methods, missing routes,
405/Allow and automatic OPTIONS retain the router's behavior. Automatic OPTIONS
and other non-selected responses do not invoke callbacks. HEAD selects an
explicit HEAD route when present, otherwise invokes GET with the original HEAD
method. The caller passes that method to response encoding to suppress the body
while preserving its octet length.

`HttpApplicationRequest` carries method, raw path/query/parameters, validated
host, header-field text, body octet count and a detached `HttpBodyOctets` payload.
String snapshots do not escape borrowed framing fields. Framing retains accepted
body bytes only, after admitting Content-Length, and never appends bytes after
completion or a sticky error. `body.count` is the retained octet count;
`[body byte: index]` returns a numeric octet (0-255), or -1 for an out-of-range
index. `[body snapshot]` copies into independent storage. `[body json]` encodes
an array of numeric octets, not decoded text, preserving NUL, invalid UTF-8 and
all high bytes. Text decoding is explicit, through `[body utf8]`; no raw binary
response encoder is provided. Percent decoding, query/form/cookie accessors and the existing host
`Request` API are not implemented by this object.

Payload storage uses decimal numeric records in the existing TokenBuffer, bounded
by the request body profile and underlying buffer/entry/arena/instruction limits.
Indexed reads scan a joined record snapshot and are linear, not constant-time;
payload snapshots and JSON conversion allocate additional bounded storage.
Exceeding a native global resource budget remains fatal, rather than a recoverable
HTTP status. This is lossless application access, not a packed byte-buffer ABI or
long-lived request resource-scope implementation. `feed:` follows the existing
codepoint-as-octet convention; arbitrary wire bodies must enter through `byte:`,
as the TCP transport does, rather than through a decoded UTF-8 string.

## Explicit UTF-8 Decoding

`[body utf8]` returns `HttpBodyText` with `.value`, `.error` and `.offset`.
An empty error indicates success, including an empty body; offset is then -1.
The decoder implements the scalar/shortest-form constraints of
[RFC 3629](https://www.rfc-editor.org/rfc/rfc3629/). It rejects stray or wrong
continuation bytes, C0/C1 and F5-FF leads, overlong encodings, surrogate code
points and values above U+10FFFF. Truncated sequences return
`incomplete UTF-8 body`; other malformed sequences return `invalid UTF-8 body`.
Offset is the zero-based octet where rejection is detected, not necessarily the
sequence start; a truncated sequence reports the end-of-payload offset.

Failure returns an empty value, never a partially decoded prefix. Existing body
storage errors propagate with offset -1. Decoding does not mutate body records,
counts or sticky storage errors, and each call returns an independent result.
NUL, a leading BOM, Unicode noncharacters and combining sequences are preserved;
there is no replacement-character policy, normalization or BOM stripping.
The decoder scans one joined record snapshot, with constant work per octet and
bounded output allocation; it does not repeatedly call the linear indexed getter.
Native global resource exhaustion remains fatal. This nominal result object is
not a generic `Result<String, String>` runtime migration.

The demonstration `/utf8` handler explicitly decodes complete request bodies,
echoes valid text and maps decoding errors to 400. Framing does not require all
bodies to be text; `/octets` and binary application access retain their behavior.
Content-Type metadata and explicit charset admission are available separately;
automatic body-policy integration, JSON/form parsing and host `Request` API
parity remain open.

Borrowed reply handlers mutate `HttpApplicationResponse.status`, `.body` and its bounded
`.framing` encoder. Header validation, reserved fields, byte ceilings, supported
status codes and CRLF/HEAD/204 rules remain owned by `HttpResponseFraming`.
These handlers return `()`; returned-response handlers instead supply the
nominal Response used to populate the output contract.

## Header Queries

`[request headers: "X-Field"]` returns detached `HttpHeaderValues` with `count`,
`error`, zero-based `[values at: index]` and `[values json]`. Missing fields have
count zero; present empty values are retained as empty array elements. Lookup is
ASCII case-insensitive and preserves repeated-field wire order. Leading/trailing
SP and HTAB are excluded from values; internal whitespace, case, commas, colons,
quotes and backslashes are preserved. Values are not comma-split or combined.
This follows the name/OWS/order rules in
[RFC 9110 sections 5.1-5.5](https://www.rfc-editor.org/rfc/rfc9110.html#section-5).

`[request header: "Content-Type"]` returns `HttpHeaderValue` with `count`, `value`
and `error`. Exactly one occurrence yields its value; none yields empty value
and count zero; multiple occurrences yield empty value and
`ambiguous HTTP header`, even if all values agree. Callers must check the error
before interpreting singleton metadata or credentials. This is explicit lookup
policy, not automatic duplicate rejection during HTTP framing.

Both methods leave the raw `request.fields` snapshot unchanged and query it
fresh. Results stay independent when a caller subsequently changes that public
snapshot. Invalid query names produce `invalid HTTP header query`. The reusable
`HttpHeaderFields` helper rejects malformed retained CRLF lines, invalid names,
controls other than HTAB, and non-ASCII values as `invalid stored HTTP fields`,
with no partial matches. It does not independently enforce Host, length or
transfer-encoding semantics; HTTP framing owns admission.

Lookup scans the admitted field text and uses existing TokenBuffer records.
Memory/work inherit the request head/header budgets and global runtime ceilings;
there is no hash index or long-lived per-request reclamation yet. This does not
parse content types, cookies, authorization, lists or form bodies. The bootstrap
HTTP/Request APIs have not been replaced by this nominal language API.

## Borrowed Callbacks

`invokeBorrowed:with:` retains caller ownership while invoking the callback.
The static checker treats all arguments as borrowed; the source runtime,
bootstrap VM and native dispatch reject targets with owning declared parameters
before executing their bodies. VM/native calls require declared signature
metadata, including for zero-argument `invokeBorrowed`. Existing `invoke` calls
retain their consuming behavior. Argument/result kind and nominal-class guards,
call depth, instruction budgets and collector argument roots still apply.

This is a dynamic marker check, not static typed function inference, lifetime
reification or a complete mutable-alias checker. Unannotated native bytecode
cannot use this borrowed path. `Function.signature` returns canonical two-field
JSON for declared named functions without invoking them; unannotated bytecode
returns an empty string. Borrow markers, parameter order and the distinction
between void `()` and nominal `Unit` are preserved. Ordinary user classes retain
their own message dispatch; this query is not capability authentication.

The transport checks the binder's sticky error before printing a port or calling
`Tcp.accept`, prints the registration diagnostic and returns on failure. Native
host initialization may already open the explicitly granted OS listener; this
guard is before language-level acceptance, not before that OS bind. It returns
normally (exit status zero); structured startup failure status remains open.
Callback failures after admission remain fatal in the native process, so
per-request exception recovery remains open.

## Verification And Boundary

Header admission/query coverage on 2026-10-05 includes 23 dedicated source/VM
checks, five request-snapshot checks, and 33 native vectors plus all 256 query
codepoints in normal/ASan/UBSan builds. Five real TCP cases cover missing/empty
fields, mixed-case names, OWS, repeated values and duplicate Content-Type errors.
The complete native wire run passes 51 transactions and 32 routing cases with
the freshly regenerated `native-header-query-2026-10-05` image. A global function
named `headers` also verifies the corrected local-first nested argument emitter;
the old image fails that isolated compiler regression. Reports are retained in
`build/native-header-query-{bootstrap,image,tcp,framing}.json`.

`harnesses/runtime-http-application.ooxh` compares source and bytecode dispatch:
request snapshots, response mutations, custom headers, exact HEAD framing,
explicit HEAD precedence, OPTIONS/405, missing/malformed targets, incomplete
framing, unbound routes, duplicate admission and invalid response profiles. Six
invalid handler declarations cover ownership, response borrow marker, order,
arity, result and nominal parameter type; route count/bytes/callback preservation
and sticky subsequent errors are asserted without executing their bodies.
Body regressions check all 256 octet values, detached snapshot mutation, empty
and exact-capacity payloads, invalid octets, rejected lengths, bounds and
post-completion retention. Native framing oracles check exact retained bodies
at every chunk boundary and truncated prefix; a wire handler returns all 256
received octets as independently expected numeric JSON.
The native C regression runs the same driver with ASan/UBSan and exercises
borrowed-call metadata rejection before body execution.

`scripts/native-tcp-smoke.mjs` compiles the callable transport with an isolated,
relocated native compiler. Its wire corpus includes a POST callback observing
method, path, query, host, body count and route parameter and emitting a 201 with
a custom header. A rejected owning handler stops before `Tcp.accept` in both
normal and sanitized transport builds. Runs retain request framing, timeout,
peer recovery and connection/process byte-budget checks.

Text decoding verification on 2026-10-05, macOS ARM64, uses the integrity-verified
admission image with unchanged compiler/backend fingerprints. The native corpus
covers 37 vectors and all 256 single-octet inputs; expected vector admission is
checked independently using Node's strict TextDecoder with BOM preservation.
Normal and ASan/UBSan corpus checks pass. TCP passes seven text-handler cases in
both builds, 46 transactions and 27 routing cases, including NUL/supplementary/BOM
echo and explicit 400 responses for malformed/overlong/surrogate/out-of-range
or truncated bodies. Reports are in `build/native-body-utf8-{tcp,framing}.json`.
Source/VM and native application fixtures, 396 engine and 64 CLI tests serially
(two existing ignored diagnostics), and all 74 script tests pass. Release and
audit pass with 298 package checks, 115-source typechecking, exact artifact
reproduction, benchmarking over 892,038 source bytes and isolated launcher/
self-reproduction/host ABI checks. Six compiled host HTTP requests pass with
hydration skipped; the listener was stopped. These are not production, AI or
physical/cross-platform acceptance; the earlier parallel model-job failure
remains unresolved.

Historical payload verification on 2026-10-05, macOS ARM64, compiles its HTTP sources
using the integrity-verified `build/install/native-handler-admission-2026-10-05`
image. Compiler/backend source fingerprints still match its regeneration report.
TCP verifies 39 transactions and 20 routing cases per build, including a handler
returning all 256 request octets in normal and ASan/UBSan builds. Framing verifies
retained bytes across 88 splits and 87 truncated prefixes. Reports are retained
in `build/native-body-retention-{tcp,framing}.json`. Source/VM and native application
fixtures pass, as do 396 engine and 64 CLI tests serially (two existing ignored
diagnostics) and all 72 script tests. Release verification and audit pass with
298 package checks, 115-source typechecking, exact artifact reproduction,
benchmarking over 884,050 source bytes and isolated launcher/self-reproduction
and host ABI checks. Six compiled host HTTP requests pass with hydration skipped;
the listener was stopped. The earlier parallel model-job fixture failure remains
unresolved; production, AI and physical/cross-platform acceptance remain open.

Historical registration-admission milestone verified on 2026-10-05, macOS ARM64, using
image `build/install/native-handler-admission-2026-10-05`: exact 20-stage
regeneration, relocated commands/self-build and framing/TCP sanitizers pass.
TCP reports 38 transactions and 19 routing cases in normal and sanitized builds,
plus wrong-handler rejection before language-level acceptance in both builds.
Reports are retained under
`build/native-handler-admission-{bootstrap,image,framing,tcp}.json`. Full package
release and audit pass with 298 checks over 115 sources. The serial Rust suite
passes 396 engine and 64 CLI tests (two existing ignored diagnostics); all 72
script tests pass. An earlier parallel model-job connection-refusal failure
passes in isolation, but its cause remains unresolved. These local results do
not establish Linux, staging, AI or physical-resource acceptance.

Production `oox serve` still uses Rust. This prototype is not an
`Api`/`Request`/`Response` compatibility replacement and lacks automatic body-policy/form
handling, packed binary response support, long-lived request resource scopes,
AI providers, static
files and cookie/security middleware. Those remain zero-Rust gates.
