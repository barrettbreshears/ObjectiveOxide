# Native HTTP Forms

`runtime/http-form.oox` supplies bounded, language-owned decoding of retained
`application/x-www-form-urlencoded` body octets. Native request handlers use:

```oox
let form = [request form: 8 bytes: 1024];
let field = [form one: "prompt"];
```

`HttpApplicationRequest` constructs `HttpForm` from its retained body and parsed
Content-Type. Direct callers can construct `HttpForm body:media:fields:bytes:`.
The field limit must be positive; the encoded-body byte limit is nonnegative.
Admission checks the profile, Content-Type, charset, body storage diagnostic,
record/count consistency and body byte limit before materializing body records.
Negative minimum integers are rejected without negation overflow.

Parsing splits raw `&` and the first raw `=` before decoding. `+` becomes space,
case-insensitive percent escapes become octets, and names/values are decoded
using the existing strict UTF-8 body codec. Encoded delimiters remain data;
subsequent equals signs remain value data. Empty segments are ignored; nonempty
segments require `=`. Empty names, empty values, embedded NUL and line breaks
are supported. Field names are case-sensitive. No Unicode normalization occurs.

Every pair counts toward the field limit, including duplicates. Any malformed
escape, invalid/incomplete UTF-8, storage error or profile/field/byte violation
clears all parsed records and resets the pair count to zero. No partial form is
published. A missing Content-Type, ambiguous header or non-UTF-8 charset is an
error; other media types and multipart/file uploads are unsupported.

`[form one: name]` returns an independent `HttpFormValue` with `count`, `value`
and `error`. Missing fields have count zero; present empty fields have count one
and an empty value. Duplicate names return their occurrence count,
`ambiguous HTTP form field`, and no value. Parse errors propagate with count
zero and no value. Lookups reset and traverse alternating raw name/value token
entries, without newline serialization or native `Json.parse`. Repeated lookups
are deterministic; callers must not mutate parser/body/record state during a
lookup. Parsing is linear in body bytes, and each lookup scans the bounded pairs.
Native object/token/string and execution quotas remain unchanged and can still
fail the process; form diagnostics are not resource-fault isolation.

## Migration Boundary

`runtime/http-legacy-url.oox` now provides the separate, bounded compatibility
core `HttpLegacyUrlCodec bytes:`. `decode:` accepts retained body octets and
returns `HttpBodyText`; `field:name:` returns `HttpFormValue`. The first matching
pair wins (`count` is zero or one, not a duplicate count). Pairs without equals
are ignored, malformed percent escapes remain literal, plus becomes space,
and decoded bytes use maximal-invalid-subpart UTF-8 replacement. NUL and BOM
remain data. There is no Content-Type admission in this compatibility core.
The encoded byte budget, body diagnostic and storage count are checked before
lookup, including when an early matching pair exists. Negative budgets are
rejected, including the minimum integer; zero admits only an empty body.

Native `HttpApplicationRequest` now exposes `[request form: "name"]` returning
String with the legacy first-match policy. Missing fields and compatibility
admission/storage errors return the empty string. Its byte limit is the original
admitted `bodyBytes`. Use `[request formValue: "name" bytes: limit]` for explicit
diagnostics and zero/one presence counts. The limit applies to original raw body
bytes, not expanded replacement text. Neither selector checks Content-Type.

The request adapter uses `HttpLegacyUrlCodec.requestField:name:`: admit the raw
body first, normalize it with `HttpBodyOctets.lossySnapshot`, then decode form
escapes. This order matches Rust's HTTP reader, which constructs a lossy UTF-8
String before `form_value`. For example, a raw C3 byte followed by `%A9` gives
two replacements, not an accented character. The raw codec's `field:name:` is
still available for callers deliberately decoding percent escapes before
lossy conversion. `lossySnapshot` preserves valid UTF-8 bytes, substitutes
EF BF BD for each maximal invalid subpart, and leaves the original body intact.
Its scratch storage is bounded by three times the checked raw byte count;
runtime quotas are unchanged and may fail large requests at the process level.

This does not change strict `form:bytes:` or remove the Rust-backed `Request`
type and production `Api`/`Response` providers. That integration remains open. Direct
callers must not mutate body records during decoding or lookup. Runtime quotas
still apply; these diagnostics do not isolate fatal resource exhaustion.

The engine test `language_legacy_url_matches_rust_in_source_and_bytecode`
compares the language implementation with the existing Rust helpers, including
all 256 single encoded octets, malformed multibyte prefixes, raw Unicode and
first/missing/empty form fields. The packaged `runtime-http-legacy-url` harness
checks admission and storage errors in source and bootstrap VM execution.
`language_request_form_preserves_rust_lossy_body_order` additionally compares
264 raw-body cases with Rust HTTP normalization followed by `form_value`, in
source and VM execution, and verifies that normalization does not mutate input.
`scripts/native-http-legacy-url-smoke.mjs <native-image>` runs a 547-case native
corpus in bounded batches, normally and with ASan/UBSan, and executes that
packaged admission harness natively. Its bytewise percent oracle preserves BOM
and uses lossy UTF-8; the Rust differential tests independently anchor semantics.
The packaged `runtime-http-request-form` harness tests selector coexistence,
repeated lookup, missing/empty distinction, byte limits and storage errors.

This is an explicit strict native contract, not a drop-in replacement for the
Rust-backed `Request.form:` returning String. That legacy helper ignores pairs
without equals, uses the first duplicate, leaves malformed escapes literal and
uses lossy UTF-8 conversion. Integrating the old `Api`/`Request`/`Response`
surface remains required work. The native `form:` String selector now implements
that form compatibility policy, while `form:bytes:` returns strict `HttpForm`.
This milestone does not claim production provider removal or AI/job serving.

## Verification

The packaged admission/decoding harness covers source and bootstrap VM behavior,
duplicate/missing/empty distinction, UTF-8, NUL, encoded delimiters, atomic
failure, pair/byte limits, media/charset rejection and minimum-integer admission.
`scripts/native-http-form-smoke.mjs <native-image>` checks 278 cases, including
all 256 single encoded octets, in nine 32-case-or-smaller compilation batches.
All cases run normally and under ASan/UBSan with unchanged compiler limits.
An initial monolithic generated corpus exceeded the compiler instruction budget;
batching changes test orchestration only, not language/runtime admission.

The native TCP verifier checks nine strict form POST responses and 23 compatibility
cases, including raw/encoded UTF-8 boundaries, plus the complete 69-case routing
corpus repeated four times: 276 connections per server profile,
normally and under sanitizers. It exercises native request integration and
strict Content-Type/charset/percent/UTF-8/duplicate errors without the Rust VM.
