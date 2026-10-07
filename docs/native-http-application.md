# Native HTTP Application Dispatch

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
HTTP 400 response. Response encoding errors are returned without writing;
an unsuccessful write returns `response write failed` with `written=false`.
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
response limits before the first accept. Construction takes ownership of the
application and transport values; do not reuse moved arguments or mutate server
profiles or registration during a run.
The result is independent per invocation: `accepted`, `written`, `failed`,
`timeouts`, `lastError`, `error` and `reason`. `written` counts transport writes,
including HTTP error responses, not HTTP 2xx responses. Exchange failures set
`lastError` and increment `failed` but do not end the loop. Admission failures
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

`bind:path:callback:` first compares `Function.signature` with the exact declared
contract: `&HttpApplicationRequest`, `&mut HttpApplicationResponse`, and omitted
(`()`) return, in that order. It then admits the route through existing count,
method, pattern and byte-budget checks and attaches the callback to that entry.
Failed admission does not attach a callback or increment the route count;
signature rejection also leaves route bytes and the previously admitted callback
unchanged. Owning parameters, a read-only response, reversed/wrong parameter
types, missing/extra parameters, non-void results and absent metadata are not
admitted. Existing router errors remain sticky and take precedence. Handler
bodies do not run during validation. String-only diagnostic routes still work for
lookup, but application dispatch returns 500 rather than manufacturing a
successful empty response.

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

Handlers mutate `HttpApplicationResponse.status`, `.body` and its bounded
`.framing` encoder. Header validation, reserved fields, byte ceilings, supported
status codes and CRLF/HEAD/204 rules remain owned by `HttpResponseFraming`.
Handler results are ignored; the response object is the output contract.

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
