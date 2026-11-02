# Immutable Bytes

## Canonical Envelope Signing

`AuthPayload.encode(bytes)` emits canonical unpadded base64url directly from raw
bytes, without text conversion or normalization. Its existing `limit` applies to
encoded ASCII bytes, remains restricted to 1..8,192, and is checked before any
result is returned. Empty input encodes to empty text with no diagnostic. Failure
returns empty text with a diagnostic, never a partial encoding; every encode or
decode attempt clears prior diagnostics. The encoder uses existing bounded byte,
arithmetic, token-cursor and buffer operations, with no new host primitive.

`AuthEnvelope.sign(payload, key)` (message `sign:key:`) emits
`base64url(payload).base64url(HMAC-SHA-256(key, encodedPayload))`. The MAC covers
the exact encoded payload bytes, matching the existing verifier and host format.
Keys require at least 32 bytes, payloads must be nonempty, and the existing token
policy remains 1..8,192 total bytes. The signer reserves 44 bytes for the period
and 43-character tag. A 4,096-byte policy admits 3,039 raw payload bytes; 8,192
admits 6,111. The next raw byte exceeds those policies and is refused, not
truncated. Policy values below 46 cannot hold a valid signed nonempty payload.

Signing returns empty text on failure and exposes a nonsensitive diagnostic.
Every signing attempt, including success, clears previously verified payload
state; only a subsequent successful `verify:key:` publishes `payload`. Previously
saved immutable payload bytes remain valid. Signing takes an explicit key and
does not inspect JSON, authorize claims, select a clock/expiry, generate a nonce,
read configuration/secrets, or implement replay consumption. It is a pure envelope
producer, not public Session issuance or production deployment acceptance.

## Raw HMAC Signing

`Bytes.hmacSha256(key, payload) -> Bytes` takes two borrowed immutable byte values
and returns an owned, exactly 32-byte HMAC-SHA-256 tag. Inputs remain reusable.
Both inputs may be empty or binary and are independently bounded by the existing
8-MiB byte-composition limit; larger inputs fail with the generic
`HMAC-SHA-256 byte limit exceeded` diagnostic. Wrong types and arities refuse in
source, VM, language-compiler validation and native lowering/execution.

The source/VM implementation uses the existing locked HMAC/SHA-256 crates. Native
C uses the existing CommonCrypto or OpenSSL provider, sharing digest computation
with verification. Verification retains its exact 32-byte signature requirement,
input bounds, provider-failure refusal and platform constant-time comparison; it
does not allocate a returned signing tag. Signing performs no configuration,
credential, clock, randomness, filesystem or network lookup and adds no capability
grant. Native linking follows the existing crypto marker/provider contract.

This raw primitive is an issuance prerequisite, not a token issuer. Empty keys
are valid for the general primitive, not for the private session authority's
32-byte credential policy. Callers must still authenticate claims, choose trusted
keys and expiry/nonce policy, and encode envelopes. Public `Session.*` emission
and issuance remain gated. Tags and key values are ordinary application data;
no taint tracking or zeroization guarantee is introduced. The minimal scalar
child now implements the existing Bytes operations with bounded language-owned
binary storage; see [ScalarVm bytes](scalar-bytes.md) for its separate retention
limits and remaining qualification work. Native execution adds no Rust fallback.

## Native Credential Delivery

The internal `SessionAuthority` adapter can now run in generated native C using
explicit `--secret session.secret FILE` and `--time-random system none` grants.
The session and CSRF verifiers use the private file snapshot and OS clock, not
public settings. Missing/unavailable or short keys refuse authentication. This
does not add public `Session.*` emission, issuance, payment/audit providers or
deployment provisioning. Native private grants are separate from public config
and source snapshots; see `docs/native-c-backend.md` for admission and byte limits.
Older unavailable-native-provider checkpoints below describe the prior state.

## Private Session Authority

`runtime/session-authority.oox` provides the internal `SessionAuthority` adapter:
`subject:`, `role:`, `hasRole:role:` and `validateCsrf:token:`. Unlike the pure
verifiers, these methods do not accept a caller-supplied key or clock. Each
operation obtains the fixed `session.secret` private binding through
`Secret.require` and samples the runtime `Clock.now` provider. Public settings,
including a forged `session.secret` or `clock.now`, are never consulted.

Private keys must contain at least 32 UTF-8 bytes. Missing or declared-unavailable
bindings throw `secret binding is unavailable`; empty/short bindings throw
`session secret binding requires at least 32 bytes`. These are provider failures,
not a false authorization decision or an invitation to use public configuration.
With a valid provider, invalid `subject:`/`role:` requests throw
`invalid session token`; invalid `hasRole:role:`/`validateCsrf:token:` requests
return false. An authenticated missing/empty role remains a valid empty String.
No key/token values are included in adapter diagnostics or output.

Each operation creates fresh verifier state and does not cache claims or
authorization. Role checks use one clock snapshot for verification and permission;
CSRF verification uses one snapshot for both session and CSRF expiry. The private
binding is the host's runtime snapshot, not a fresh environment lookup per request.
Safe harness changes preserve authority; attempted private replacement is refused
atomically. Credentials returned by `Secret.require` remain ordinary application
data, not taint-tracked or guaranteed to be zeroized.

Source and bytecode execution are verified with host-injected fixture bindings.
The actual `.oox` compiler emits `Secret.require` and `Clock.now`, not a host
`Session.*` or `Config.get` fallback. Native lowering still refuses
`unavailable native credential provider`; no native credential grant is invented.
The package driver checks linkage only and never accesses real credentials.
This adapter does not enable public Session static calls, issuance/randomness,
native credential delivery, production release or deployment.

## Verified CSRF Session Binding

`runtime/verified-csrf.oox` provides `VerifiedCsrf.verify:session:key:now:` and
`diagnostic`. Supply the CSRF token, complete session token, immutable key Bytes
and a trusted nonnegative millisecond clock explicitly. The verifier first
authenticates and validates the session, including subject, optional role and
expiry. An expired, malformed or incorrectly signed session cannot be rescued
by a correctly signed CSRF token bound to its text.

The CSRF envelope has the host's 8192-byte complete-token limit. Its signature is
verified before strict UTF-8 and unique-key JSON parsing. The root must be an
object with a String `session` exactly equal to the complete supplied session
token and an unsigned integer `expiresAt` strictly later than `now`. Sessions
with identical subjects/roles but different nonces are not interchangeable.
Escaped keys are decoded, duplicate keys anywhere are rejected and every numeric
value passes finite-range validation, even in unknown fields. Unknown fields,
including `nonce`, do not change validation. Expiry retains the full `u64` range.

Success returns true with an empty diagnostic. Every attempt clears the previous
diagnostic; all failures return false with `invalid verified CSRF token`, without
including token or key material. Verification does not cache an authorization
decision. Both session and CSRF expiry use the same explicit clock snapshot.

This is an internal verification adapter, not public `Session.validateCsrf`
emission or a trusted credential/clock provider. Issuance/randomness, public API
integration, origin/transport policy and complete resource/provider acceptance
remain separate gates. Tokens are not single-use: signature, binding and expiry
checks do not provide replay consumption or rotation guarantees. No release,
installation or deployment is implied.

Focused regression matrices use independent bounded executions rather than a
single program making many verification calls. The initial aggregate exceeded
the existing 50-million-instruction budget; no budget was raised. Large signed
token boundaries and the maximum session token are tested in isolated runs with
their own failure/recovery checks under the same limits.

## Authentication JSON Number Ranges

`runtime/auth-json-number.oox` provides `AuthJsonNumber.accepts:` for a complete
numeric token of at most 4096 UTF-8 bytes. It first requires exact JSON number
grammar, with no surrounding whitespace. It then matches the finite-number
acceptance of the locked host deserializer (`serde_json` 1.0.151 with default/std
features, without float_roundtrip or arbitrary_precision). It does not convert
the token to a signed integer or floating-point value.
`accepts:limit:` additionally admits an explicit byte limit in `1..=8192`;
invalid limits refuse. The default method always retains its 4096-byte limit.

The language policy retains a canonical decimal unsigned significand up to
`u64::MAX`. Integer overflow increments the decimal exponent while discarding
additional digits; fraction overflow discards remaining fraction digits without
adjusting that exponent, matching the host. Explicit exponents saturate at 10000:
under the maximum 8192-byte input bound the mantissa cannot cancel an exponent this large
back into the finite overflow boundary. Zero and negative-exponent underflow
remain accepted, including huge exponents. Nonzero positive overflow is refused.

For final exponents 289..308, a 20-entry decimal ceiling table models the host's
`u64`-to-f64 rounding and multiplication boundaries exactly. Each test run derives
the largest accepted unsigned significand by binary-searching the real locked
host parser and compares every table entry, its predecessor and its successor.
This is intentional host compatibility, not an approximate mathematical-decimal
cutoff. Dependency/feature changes that alter these boundaries must update the
policy and its differential evidence, not silently retain stale thresholds.

`AuthJsonSyntax` applies this check to **every numeric value**, including nested
unknown claims fields. Thus unknown `1e999` is now rejected before field
extraction; zero and underflow remain valid. JSON numeric lexemes are preserved
unchanged, and session expiry still independently requires an exact unsigned
integer. No new runtime primitive, hidden Rust parser fallback or instruction/
call-depth/time budget increase was added.

## Iterative Authentication JSON

`runtime/auth-json-syntax.oox` provides `AuthJsonSyntax.parse:` and `diagnostic`.
It accepts at most 4096 UTF-8 bytes and 127 nested containers (objects and arrays
both count), matching the host unique-value deserializer's 128th-container
refusal. Validation uses an explicit bounded frame stack rather than recursive
container calls. Per-object inventories store canonical quoted decoded keys;
escaped aliases and control-character keys cannot bypass duplicate detection,
and keys from separate sibling objects do not collide. Frames restore both
continuation state and the enclosing object's inventory after a child closes.
Success returns compact JSON preserving member order and numeric lexemes.
Failure returns an empty String and `invalid authentication JSON`. Every parse
resets all state, including after depth or duplicate rejection. Root scalar
values are permitted by this syntax API, not by the session schema adapter.
`parse:limit:` accepts an explicit byte limit in `1..=8192`, used by CSRF
verification; `parse:` always resets to 4096, even after an explicit-limit parse.
Invalid limits clear parser state and reject. Nesting and uniqueness policy do
not change with the byte limit.

`skipValidated:` consumes one value from a cursor over a previously successful
`parse:` result. It is an internal extraction helper, not a validation API for
untrusted input. It skips nested containers and quoted delimiters iteratively.
`VerifiedSessionClaims` calls it only after full-document authentication and
syntax validation. The legacy `JsonSyntaxParser` and `JsonTreeParser` APIs and
their limits are unchanged.

Numeric values also pass `AuthJsonNumber`'s host-compatible finite-range policy.
No public Session static calls, trusted provider, issuance or public CSRF integration
is admitted by this change.

## Bounded Authenticated Session Claims

`runtime/verified-session-claims.oox` composes `AuthEnvelope`, `AuthText`,
`AuthJsonSyntax` and `SessionClaimPolicy`. Construct
`VerifiedSessionClaims`, then send `verify: token key: bytes now: milliseconds`.
The key and trusted nonnegative clock must be supplied explicitly. The complete
token is limited to 4096 bytes. Verification authenticates the exact encoded
payload before decoding strict UTF-8 or extracting any JSON fields.

The root must be an object with a nonempty String `subject` of at most 256 UTF-8
bytes and a numeric canonical unsigned integer `expiresAt` later than `now`.
Missing `role` means empty; a present role must be a String, either empty or
1..64 ASCII lowercase letters, digits or hyphens. Escaped field names are
decoded, recursive duplicate keys are rejected, and expiry remains a decimal
String so the complete `u64` range is preserved. Unknown fields are skipped only
after the whole document passes unique-key syntax validation. Subject text is
not trimmed or restricted beyond the host's byte-length rule.

`subject`, `role` and `expiresAt` publish only after all checks succeed. Every
verification attempt clears old fields first. Failure returns false and the
generic diagnostic `invalid verified session claims`, without payload/secret
details. Successful verification clears the diagnostic. `permits: role now: ms`
rechecks subject, role and expiry at the supplied clock, including after an
earlier successful verification. Rejected attempts cannot retain authorization.

This is an internal bounded adapter, **not the public Session implementation or
a production-ready authentication provider**. Its iterative parser now matches
the host's 127-container nesting limit and checks numeric range in unknown fields
as well as known fields. Focused differential tests cover these formerly divergent
cases; full public API/provider/resource integration remains unfinished.
No implicit secret/clock/randomness provider, session issuance,
public CSRF integration, public Session static-call emission, or deployment is enabled.
Deep-fixture bytecode tests now pass with the generic VM's default call-depth
limit of 16, including host-limit nesting. Production instruction/time budgets
are unchanged.

## Typed Session Claim Policy

`runtime/session-claim-policy.oox` provides pure `SessionClaimPolicy` messages:
`future:now:`, `role:`, `validate:role:expiresAt:now:` and
`permits:role:expiresAt:now:required:`. Expiry is a canonical unsigned decimal
JSON integer lexeme in `0..=18446744073709551615`, not a signed `Number` or a
floating-point conversion. Trusted current time is a nonnegative `Number` in
milliseconds. Expiry must be strictly greater than current time; equality is
expired. Leading zeroes, signs, whitespace, fractions, exponents, non-ASCII digits
and overflow are refused. Values above `i64::MAX` retain their exact meaning.

Subjects must contain 1 through 256 UTF-8 bytes. They are not trimmed, normalized
or restricted to printable characters, matching the existing host contract.
The optional role may be empty; otherwise it must contain 1 through 64 ASCII
lowercase letters, digits or hyphens. A required role must be nonempty and valid.
`permits` validates all subject/role/expiry fields before checking an exact role
match, so matching role text cannot bypass an expired or invalid subject.

This is typed-field policy, not token authentication. A caller must first
authenticate the envelope, decode strict UTF-8/unique-key JSON, require an object,
and distinguish missing/wrongly typed fields from valid field values. In
particular, a JSON string containing digits is not an integer expiry. The class
does not sample a clock, fetch a key, parse claims or implement CSRF binding or
issuance. The public compiled Session API remains refused until the complete
adapter and representation/depth/resource parity gates are verified.

## Strict Authentication Text

`runtime/auth-text.oox` supplies `AuthText` with `decode:` and `diagnostic`.
It accepts at most 8192 raw bytes and preserves valid UTF-8 exactly. Invalid
leading/continuation bytes, truncation, overlong sequences, surrogate code points
and values above U+10FFFF return empty text with a diagnostic. Empty input is
valid empty text; callers must check the diagnostic, not the result's length.
Each call resets the diagnostic and never returns a partially decoded prefix.
No new host decoding primitive or implicit configuration/secret access is used.

Decoded claims text can be checked with `JsonSyntaxParser.parseUnique:`. This
rejects duplicate decoded object keys recursively, including escape-equivalent
keys, without changing the default duplicate-preserving `parse:` contract.
The packaged driver exercises signed envelope verification, strict UTF-8
decoding and unique-key JSON syntax as one executable pipeline.

Neither API authorizes a session. The JSON parser still accepts root scalars,
preserves numeric lexemes outside machine range, and retains its existing
64-container depth ceiling. Its syntax acceptance is not equivalent to the
host claims deserializer's numeric-range/depth acceptance. Object shape,
subject/role checks, unsigned expiry comparison, CSRF binding, issuance and
full resource/host-policy parity remain required before public Session emission.

## Bounded Authentication Envelopes

`runtime/auth-envelope.oox` provides language-owned `AuthPayload limit:` and
`AuthEnvelope limit:` policies. Limits must be in `1..=8192`. `AuthPayload`'s
`decode:` accepts canonical unpadded URL-safe base64 only, rejects one-sextet
remainders and nonzero unused bits, and returns raw `Bytes`. Empty input is a
valid empty payload; distinguish it from failure with `diagnostic`.

`AuthEnvelope`'s `verify:key:` accepts exactly one dot between a nonempty encoded
payload and a canonical 32-byte HMAC-SHA-256 signature. The configured limit
counts UTF-8 bytes of the complete token, including the dot and signature; 4096
and 8192 match the current host session and CSRF envelope limits. Keys must have
at least 32 bytes, but this does not prove entropy or provenance. HMAC verification
uses the exact encoded payload before decoding it. No configuration, secret,
clock, environment, randomness or filesystem provider is implicitly consulted.

Every verification attempt first clears the stored payload and diagnostic.
`payload` returns immutable verified bytes; a failure leaves it empty. Previously
returned bytes remain unchanged. Invalid framing/encoding/signatures return false
with a diagnostic; resource/type/provider errors are not converted to success.

This verifies an envelope only, not a session. Raw bytes may be invalid UTF-8 or
JSON. Strict claims parsing, duplicate-key rejection, subject/role validation,
expiry, session-to-CSRF binding and issuance still need language-owned policy.
The compiled public Session API remains fail-closed until those gates are met.

## Timestamped Webhook Policy

`runtime/webhook-signature.oox` owns the pure policy selector
`verifyAt:signature:timestamp:now:tolerance:key:`. It signs the UTF-8 bytes of
`decimal_timestamp + "." + raw_body`, without parsing or normalizing the body.
Signatures use `AuthSignature`'s canonical unpadded URL-safe encoding. Timestamp,
trusted current time and tolerance are integer milliseconds in `0..=i64::MAX`;
negative values return false. The window is inclusive in both directions.
Rejecting negative values before subtraction keeps the difference representable.

The caller supplies a borrowed key of at least 32 bytes. This is a byte-length
check, not an entropy or credential-provenance guarantee. The class does not read
configuration, retrieve secrets, sample a clock, retain credentials or perform
I/O. A caller must obtain keys and current time from trusted providers. Native
secret delivery and the full compiled Payment API remain separate open gates.

The complete signed frame, including timestamp and dot, must fit the existing
8,388,608-byte composition limit. At `i64::MAX` the prefix is 20 bytes. Resource,
type and provider failures remain errors; invalid signatures, short keys and
out-of-window requests return false. Freshness does not prevent replay inside
the window: durable event deduplication and transactional idempotency are still
required. This contract is not a claim of compatibility with a payment vendor.

`Bytes` is an immutable, length-delimited sequence of octets, distinct from
`String`. It is available in source execution, bootstrap bytecode execution,
and native C output. No UTF-8 validation or decoding is performed on byte values.

| Operation | Result |
| --- | --- |
| `Bytes.empty()` | Empty bytes |
| `Bytes.fromUtf8(text)` | Exact UTF-8 encoding of a borrowed String |
| `Bytes.fromByte(number)` | One octet; number must be 0 through 255 |
| `Bytes.length(value)` | Byte length, not character count |
| `Bytes.at(value, index)` | Octet as Number; index is zero-based |
| `Bytes.concat(left, right)` | Immutable concatenation |
| `Bytes.sha256(value)` | 64 lowercase hexadecimal characters over exact octets |
| `Bytes.verifyHmacSha256(key, message, signature)` | Bool verifying an exact 32-octet HMAC-SHA-256 tag |

Length, indexing, concatenation and hashing borrow byte values. Concatenation does not mutate
either input. Returned values may share immutable storage; retaining an object
field, function argument, local, or callback result retains that storage through
native collection. A borrowed parameter can be copied into an owned result with
`Bytes.concat(value, Bytes.empty())`.

```oox
fn copy(value: &Bytes) -> Bytes {
    return Bytes.concat(value, Bytes.empty());
}

fn main() {
    let payload = Bytes.concat(Bytes.fromByte(0), Bytes.fromByte(255));
    println(Bytes.length(payload));
    println(Bytes.at(payload, 1));
}
```

Byte construction/composition is bounded at 8,388,608 bytes. Native execution
also retains its existing 16 MiB arena and instruction/output limits. Invalid
octets, negative or out-of-range indexes, and exceeded limits are fatal runtime
errors, not recoverable `Runtime.fail` signals. Type checking rejects implicit
String/Bytes substitution. Checked callbacks admit Bytes signatures separately
from String signatures. Printing a byte value produces `<Bytes N>`, not raw
payload output.

See [SHA-256 Byte Digests](crypto-sha256.md) for platform providers, artifact
verification and the distinction between integrity and authenticity.

## HMAC Verification And Canonical Signatures

`Bytes.verifyHmacSha256` borrows three Bytes arguments. Key and message are each
limited to 8,388,608 bytes; their contents are not decoded or NUL-terminated.
An invalid tag, including any tag length other than 32, returns false. Wrong
types/arity, exceeded input bounds and unavailable crypto providers are fatal
errors. Independent arena, snapshot and execution ceilings still apply. Empty
keys/messages are supported by this low-level primitive, not recommended or
validated as application credentials. It reads no configured secret, performs no
I/O and adds no authority or runtime capability.

Source and bootstrap VM use the existing RustCrypto HMAC provider and its tag
verification API. Generated C uses CommonCrypto HMAC with `timingsafe_bcmp` on
macOS, and OpenSSL HMAC with `CRYPTO_memcmp` on Linux. Timing-safe comparison is
for the fixed-width tag; this is not a constant-runtime claim for decoding,
variable-size inputs, complete authentication or an installed application.
Linux execution and a current native installed image remain acceptance gates.

`runtime/auth-signature.oox` supplies the language-owned `AuthSignature` class.
`decode:` accepts exactly 43 ASCII URL-safe base64 bytes with canonical unused
bits, producing 32 Bytes or empty Bytes on invalid encoding. Padding, whitespace,
standard-only alphabet characters and noncanonical encodings are refused.
`verify:key:payload:` takes the encoded signature and caller-supplied Bytes key
and payload, then uses the raw primitive. Construction/composition over existing
byte ceilings can still fail fatally. The decoder retains no request or key
state. These operations do not implement secret retrieval, minimum key strength,
token claims, roles, expiry, CSRF binding, replay prevention, audit persistence,
checkout or provider acceptance. Session/Audit/Payment compilation remains
fail-closed until its complete contracts are implemented.

The package driver uses [RFC 4231](https://www.rfc-editor.org/rfc/rfc4231.txt)
cases 1, 2, 3 and 6. Additional checks compare 319 encoded-signature cases,
every tag-byte mutation, malformed lengths, binary keys/messages, repeated
verification, ownership and exact/over-limit bounds. Private generated-C
ASan/UBSan execution covers the same decoder corpus, native type/arity rejection
and exact 8 MiB key/message acceptance. This accepts a crypto dependency, not the
full compiled security surface. The scalar child VM still lacks Bytes and does
not silently forward these operations to an outer host.

## Verification And Remaining Boundary

`fixtures/bytes.oox` and `harnesses/bytes.ooxh` cover all 256 octets,
UTF-8 byte lengths, embedded NUL, immutable copies, fields, and checked callbacks.
Engine tests additionally cover fatal bounds and exact composition limits.

After exporting a current native compiler image:

```sh
node scripts/native-bytes-smoke.mjs /absolute/path/to/native-image
```

The verifier checks matching compiler/backend sources and runs normal and
ASan/UBSan binaries for the fixture, invalid bounds, exact/over-limit
composition, callback signature mismatch, and retained bytes after enough
allocation to force collection.

Accepted image: `build/install/native-bytes-2026-10-08`. All twenty native
normal/sanitized cases and five compiler rejection cases pass. Native bootstrap
passes twenty exact-regeneration stages without invoking the Rust launcher.
The combined compiler emits 2,045,536 bytes under its unchanged 2,097,152-byte
output ceiling. The final serial suite passes 447 engine and 64 CLI tests
(two existing diagnostics ignored); release passes 345 package checks,
150-source benchmarking, exact bytecode reproduction, isolated installed-host
checks and source-aware audit. This accepts only the byte-value foundation.

## Binary File And Transport Integration

`File.readBytes(path)` returns immutable Bytes and `File.existsBytes(path)`
checks byte-readable files. Source/bootstrap execution reads regular host files
with the 8 MiB byte bound; it does not provide native grant confinement.
The language VM now supports both operations through explicitly provided text/raw
[file snapshots](scalar-byte-files.md), with no ambient filesystem fallback.
`Tcp.writeBytes(handle, bytes)` is native-only, like the existing TCP primitives.
It writes exact octets using the existing deadlines and connection/cumulative
byte budgets. A payload over the connection budget sends no prefix and returns
false. This is not a general guarantee against partial writes on network errors.

Native applications admit explicit startup snapshots:

```sh
/absolute/path/to/native-image/bin/oox run app.oox -- \
  --asset images/photo.bin /absolute/path/to/photo.bin
```

Native `serve` also forwards `--asset logical-name OS-locator` to the application.
Compiler input grants remain `--source`, validated UTF-8 text. Asset options
before the `run` separator are rejected. Both grant kinds share one namespace,
256 entries and 8,388,608 total snapshot bytes. Names must be safe relative
logical paths. Duplicate names, symlinks, directories and special files are
rejected; there is no ambient filesystem fallback. Snapshots are immutable
and remain available after the locator changes or is deleted.

`File.read`/`File.exists` admit only text grants. `File.readBytes` and
`File.existsBytes` admit either text or raw grants without decoding. Raw bytes
never bypass the compiler's UTF-8 input validation.

```sh
node scripts/native-assets-smoke.mjs /absolute/path/to/native-image
```

The verifier exercises all 256 octets, text/raw isolation, absent grants,
exact/over-limit shared budgets, unsafe names and special files, plus byte-exact
TCP output after snapshot deletion and following-connection recovery in normal
and ASan/UBSan builds. The fresh image `build/install/native-assets-2026-10-08`
passes all 52 native cases and three compiler rejection cases, plus twenty exact
native self-bootstrap stages. Its combined C output is 2,050,936 bytes under
the unchanged 2 MiB ceiling. Relocated commands, immutable-Bytes collection
checks and HTTP recovery/router regressions pass. Complete TCP regressions pass
284 service-loop requests, sixteen failed-handler/following-healthy requests,
and text-asset, framing, admission and shutdown checks in both variants.
Full serial verification passes 448 engine and 64 CLI tests, with two existing
diagnostics ignored. Release passes 347 package checks, exact bytecode
reproduction, 151-source benchmarking and isolated installed-host/ABI checks.
Six compiled-host load requests pass; the temporary listener is stopped.
Source-aware release audit, formatting and diff checks pass.

Evidence: `/private/tmp/oxide-assets-native-final.log`,
`/private/tmp/oxide-assets-bootstrap-final.json`,
`/private/tmp/oxide-assets-engine-final.log`,
`/private/tmp/oxide-assets-release-final.log`,
`/private/tmp/oxide-assets-launcher-final.log`,
`/private/tmp/oxide-assets-image-final.log`,
`/private/tmp/oxide-assets-bytes-final.log`,
`/private/tmp/oxide-assets-http-final.log`,
`/private/tmp/oxide-assets-tcp-final.log`,
`/private/tmp/oxide-assets-load-final.log`,
`/private/tmp/oxide-assets-audit-final.log`.

This accepts binary snapshots and native byte writes. The subsequent
[binary HTTP milestone](http-binary-files.md) accepts the opt-in native
`Response.file` provider and bounded byte-exact HTTP framing; streaming and
default-host migration remain separate gates.
