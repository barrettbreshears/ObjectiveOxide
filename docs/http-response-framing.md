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
- Statuses 100 through 599 are accepted. Known codes have fixed reason phrases;
  other codes have an empty phrase with the required separating space. Codes
  outside that range fail, including signed 64-bit extremes.
- 1xx, 204, 205 and 304 require empty content, even for HEAD. Content-Length is
  omitted for 1xx, 204 and 304; 205 emits Content-Length: 0. The encoder does not
  know a 304's selected-representation length and does not invent that header.
  Informational status encoding does not implement an interim/final exchange;
  protocol upgrades and CONNECT tunnels remain unsupported by the transport.
- Errors are sticky in `response.error`. Failed fields leave the accepted count
  and serialized fields unchanged. Failed encoding returns an empty string,
  never a partially framed response. Callers must check `error` before writing.

The length and HEAD/204 rules follow [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.6).
Bodyless responses follow [RFC 9112 section 6.3](https://www.rfc-editor.org/rfc/rfc9112.html#section-6.3)
and [RFC 9110 section 15.3.6](https://www.rfc-editor.org/rfc/rfc9110.html#section-15.3.6).
CRLF framing follows [RFC 9112](https://www.rfc-editor.org/rfc/rfc9112.html#section-2.1).
Response policy limits do not raise native process arena, instruction, output or
deadline limits, and do not establish a long-lived server memory profile.

## Verification

The packaged harness checks compiler/source and executable-bootstrap behavior.
`scripts/native-http-framing-smoke.mjs` builds separate bounded request and
response corpora with the relocated installed native compiler. Both must match
exact output under ordinary empty-environment execution and ASan/UBSan, with
no stderr diagnostics. The response corpus checks all 500 accepted codes and
56 known-status/HEAD combinations, 44 UTF-8/NUL body-boundary cases, 12 rejected names, 34 rejected
values, exact/one-short head budgets, reserved fields, transactional failures,
sticky bodyless failures, repeated encoding and duplicate Set-Cookie preservation.

`scripts/native-tcp-smoke.mjs` checks the actual transport driver using this
encoder, a HEAD response with no body, and a custom-field response with six
exact UTF-8/NUL body bytes, both ordinarily and under sanitizers. Reports bind
source, compiler-image, corpus, IR, C and output hashes. CI runs both scripts
on its macOS/Linux matrix; local verification does not prove a Linux run.

Production `serve` still uses Rust. Routing/application integration, persistent
request-scoped resources, native AI providers, physical-resource acceptance,
Linux/staging and release-lifecycle acceptance remain separate open gates.
