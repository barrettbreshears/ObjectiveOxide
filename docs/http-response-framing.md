# HTTP Response Framing

`runtime/http-response-framing.oox` owns bounded HTTP/1.1 response encoding in
Objective Oxide. The native TCP adapter only sends the resulting bytes; it has
no HTTP generator. Import the library and construct
`HttpResponseFraming body: 1024 headers: 8 head: 4096`.

## Contract

- `body` bounds UTF-8 octets, including embedded NUL, not Unicode characters.
- `headers` bounds custom fields and may be zero. `head` bounds the entire
  serialized status line, generated fields, custom fields and terminating CRLF.
  Negative body/header limits or a nonpositive head limit fail immediately.
- `[response field: "Content-Type" value: "text/plain"]` returns an empty
  diagnostic on success. Names must be nonempty ASCII HTTP tokens. Values allow
  visible ASCII, space and tab only; controls, DEL and non-ASCII are rejected.
  This is intentionally stricter than general HTTP field-value syntax.
- Content-Length, Transfer-Encoding, Connection, Trailer and Upgrade are
  reserved, case-insensitively. The encoder supplies Content-Length and
  `Connection: close`; no caller can override framing. Other duplicate fields
  are retained in insertion order, including multiple Set-Cookie fields.
- `[response encode: 200 body: "ok" head: false]` returns the complete response.
  `head: true` omits body bytes but preserves the GET representation's octet
  length and still checks its body budget. Encoding is repeatable before error.
- Supported statuses are 200, 201, 204, 400, 404, 405, 413, 500 and 501, with fixed
  reason phrases. A 204 requires an empty body and emits no Content-Length.
  Informational, 205, 304, upgrade and tunnel responses are unsupported.
- Errors are sticky in `response.error`. Failed fields leave the accepted count
  and serialized fields unchanged. Failed encoding returns an empty string,
  never a partially framed response. Callers must check `error` before writing.

The length and HEAD/204 rules follow [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.6).
CRLF framing follows [RFC 9112](https://www.rfc-editor.org/rfc/rfc9112.html#section-2.1).
Response policy limits do not raise native process arena, instruction, output or
deadline limits, and do not establish a long-lived server memory profile.

## Verification

The packaged harness checks compiler/source and executable-bootstrap behavior.
`scripts/native-http-framing-smoke.mjs` builds separate bounded request and
response corpora with the relocated installed native compiler. Both must match
exact output under ordinary empty-environment execution and ASan/UBSan, with
no stderr diagnostics. The response corpus checks 18 supported status/HEAD
combinations, 44 UTF-8/NUL body-boundary cases, 12 rejected names, 34 rejected
values, exact/one-short head budgets, reserved fields, transactional failures,
sticky errors, repeated encoding and duplicate Set-Cookie preservation.

`scripts/native-tcp-smoke.mjs` checks the actual transport driver using this
encoder, a HEAD response with no body, and a custom-field response with six
exact UTF-8/NUL body bytes, both ordinarily and under sanitizers. Reports bind
source, compiler-image, corpus, IR, C and output hashes. CI runs both scripts
on its macOS/Linux matrix; local verification does not prove a Linux run.

Production `serve` still uses Rust. Routing/application integration, persistent
request-scoped resources, native AI providers, physical-resource acceptance,
Linux/staging and release-lifecycle acceptance remain separate open gates.
