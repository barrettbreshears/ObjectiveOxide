# Native Binary File Responses

Import `runtime/http-file-response.oox` alongside the language-owned HTTP API
to enable the `Response.file(path, contentType)` factory provider. It is opt-in:
text-only applications do not acquire filesystem capability merely by using
`Response.text` or `Response.html`.

```oox
import "runtime/http-file-response.oox";

fn image(request: &Request) -> Response {
    return Response.file("images/photo.bin", "application/octet-stream");
}
```

Use an explicit native application grant:

```sh
/absolute/path/to/native-image/bin/oox serve app.oox -- \
  --listen 127.0.0.1:8080 1000 \
  --asset images/photo.bin /absolute/path/to/photo.bin
```

`Response.file` validates a safe relative logical path, checks its grant, and
retains the immutable startup Bytes snapshot. Missing grants produce 404 even
when a matching file exists in the native process working directory. Unsafe
paths produce a bounded 500. Source/bootstrap execution uses host file access;
it is not native filesystem confinement. Shared grant limits and special-file
rejection are documented in [Bytes](bytes.md).

`Response.body` remains String for text compatibility. Binary responses use
`binary = true` and `binaryBody: Bytes`; snapshots, cookies, headers and returned
handler dispatch preserve those bytes. Mixed binary/text state is rejected.
The transport now encodes and writes the entire HTTP message with Bytes. Header
and status validation is shared with text encoding. Content-Length is the exact
octet length; HEAD retains that length but sends no body. Bodyless statuses still
require an empty payload. Application body/header/head limits remain authoritative.

Invalid response fields, oversized bodies and binary wire messages over the 8 MiB Bytes
composition bound fall back to an empty bounded 500. The full message is assembled
before `Tcp.writeBytes`, preserving whole-payload connection-budget rejection
without sending a partial header. Network errors can still cause partial writes.
Handler `Runtime.fail` remains redacted and discards partial binary responses;
instruction/resource/contract failures remain fatal.

Legacy String encoders do not silently discard binary content: they reject it
with `binary response requires byte encoding`. Use
`HttpApplicationResponse.encodeBytesWithin` or `HttpResponseFraming.encodeBytes`
for binary output. This is bounded startup snapshot serving, not streaming,
range requests, directory routing, MIME inference or live filesystem access.

## Verification

The current compiler image is `build/install/native-file-publication-2026-10-08`.
Use this source-matching image for current-worktree verification after provider
changes. The earlier acceptance below retains the image and counts from the
original binary HTTP milestone; the intervening
[qualified-call repair](compiler-qualified-calls.md) retains its own dated evidence.

```sh
./bin/oox harness harnesses/runtime-http-file-response.ooxh
node scripts/native-http-files-smoke.mjs /absolute/path/to/native-image
```

The package fixture checks all octets, HEAD, bodyless status rules, mixed payload
rejection, reserved stored headers, file factory dispatch, snapshot preservation
in source and bootstrap execution.
The native verifier compiles current HTTP sources with the matching native
compiler image, then checks GET/HEAD, binary file contents, absent/unsafe grants,
body/header failures, cookies/headers, snapshot mutation/deletion and handler
recovery over real sockets in normal and ASan/UBSan builds. It also verifies
whole-response TCP budget rejection and a following smaller healthy response,
plus exact 8 MiB HEAD/whole-wire boundaries using a real granted file snapshot.
Acceptance uses the matching compiler image
`build/install/native-assets-2026-10-08`; compiler/backend sources did not change
for this HTTP milestone. Current HTTP sources are explicitly granted and compiled
by that native image without Rust fallback. Twenty native bootstrap stages and
relocated installed self-reproduction pass again. The native verifier passes two
fixture variants, 26 binary HTTP wire requests, four budget/following-response
requests, and normal/sanitized 8 MiB checks through routed `Response.file` with
cookies and headers. Existing HTTP checks pass 728 router cases, nineteen recovery
assertions and fatal handler quota exhaustion. Complete TCP regressions pass
284 service-loop requests, sixteen handler-failure/following-healthy requests,
and text-asset/framing/admission/shutdown checks in both variants.

The serial suite passes 448 engine and 64 CLI tests (two existing diagnostics
ignored). Full release passes 349 package checks, exact bytecode reproduction,
154-source benchmarking and isolated installed-host execution/ABI checks.
Six compiled-host load requests pass and their temporary listener is stopped.
Source-aware release audit, formatting and diff checks pass.

Evidence: `/private/tmp/oxide-http-files-native-final.log`,
`/private/tmp/oxide-http-files-focused-final.log`,
`/private/tmp/oxide-http-files-engine-final.log`,
`/private/tmp/oxide-http-files-release-final.log`,
`/private/tmp/oxide-http-files-bootstrap-final.json`,
`/private/tmp/oxide-http-files-image-final.log`,
`/private/tmp/oxide-http-files-http-final.log`,
`/private/tmp/oxide-http-files-tcp-final.log`,
`/private/tmp/oxide-http-files-load-final.log`,
`/private/tmp/oxide-http-files-audit-final.log`.

Initial moved-prefix type rejection, test-only arena exhaustion from repeatedly
doubling a byte array, and pre-repair TCP runs are not final acceptance evidence.
The final-state checks use the corrected ownership path and real bounded grants.
This accepts bounded binary snapshot responses, not general production readiness,
streaming or default-host zero-Rust migration.
