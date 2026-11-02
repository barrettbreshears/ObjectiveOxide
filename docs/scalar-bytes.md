# Language VM immutable bytes

ScalarVm now dispatches the existing Bytes operations: `empty`, `fromUtf8`,
`fromByte`, `length`, `at`, `concat`, `sha256`, `hmacSha256` and
`verifyHmacSha256`. Binary bytes remain distinct from String, including NUL and
invalid UTF-8. Existing UTF-8 values retain their compact string-backed encoding;
binary results use opaque references to immutable language-owned records.
Both representations display as `<Bytes N>`, using byte length rather than
Unicode character count, consistently with the reference/native value display.
Eight values share each linked record object, so exhausting the 1,024-value store
does not itself require 1,024 native objects. Existing native object limits still
apply independently to the complete running program.

The language implementation owns dispatch, operand validation, reference lookup,
index/composition checks, retention accounting and reset policy. Existing native
byte primitives provide immutable allocation/access and the existing platform
SHA-256/HMAC adapter. No Rust fallback is added to generated native execution.
No credential lookup, provider/network access, signing authority, expiry policy
or capability grant is implied by these pure operations.

Binary records are retained until the next `execute`, with a maximum of 1,024
records and 8,388,608 aggregate payload bytes. This is separate from each native
byte value's existing composition bound and from encoded stack/local limits.
Storage admission checks both quotas and stack admission before publishing a
record. Failure leaves retained counters unchanged. Every execution clears the
registry, including after a refusal. Large allocation-heavy programs can exhaust
this retained store even when their final result is small; byte-store reclamation
and broader runtime/platform qualification remain open work.

Focused tests cover all 256 byte values, SHA-256, empty/binary/RFC HMAC inputs,
verification and mismatches, immutable local reuse, byte-index/type failures,
missing stack operands, record exhaustion, retained-byte boundaries, transactional
stack refusal and reset/recovery. Source interpreter, reference VM and optimized/
sanitized native execution are separate checks. Evidence is recorded in
`build/verification/scalar-bytes/` after verification completes.

The existing envelope signer/verifier now also runs as a ScalarVm child in both
native profiles, using an explicit local fixture key and binary NUL/255 payload.
The integration initially exceeded the ordinary 50-million outer native limit.
Two existing codec costs were removed: sextet lookup now uses strict ASCII
ranges, and power-of-two byte windows use eight bounded bit tests rather than
up to 255 repeated subtractions. All 21,760 valid byte-window inputs and 266
alphabet/malformed/Unicode cases match independent arithmetic/alphabet models;
the alphabet test also compares the former implementation. Encoding policy,
canonical padding/refusal checks, HMAC verification and key policy are unchanged.

Cursor metadata is now indexed by ID instead of rebuilding every cursor record
on each advance. The interleaved alias/Unicode fixture matches its frozen former
representation and falls from 574,246 to 511,720 reference-VM instructions. This
retains cursor allocation/character limits and resets the index each execution.
The internal `cursors` field now holds a JSON map; reset tests verify `{}`.

The 29 binary/signing/display fixtures and subsequent reset/recovery run separately under
unchanged child and ordinary native limits. Only the nested AST correctness
oracle uses a 200-million instrumentation allowance; this is not production
acceptance. The retained pre-codec diagnostic completed at 94,029,940 instructions
under an explicitly expanded 400-million profiling limit. Expanded diagnostic
results are not ordinary-runtime passes.

With the bounded codec arithmetic, the same integration fixture measures
25,789,362 instructions with the ordinary 50-million limit preserved, versus
94,029,940 before that change (72.6% less work). The diagnostic executable only
adds profiling and a terminal measurement marker; the uninstrumented optimized
and sanitizer executables separately pass with the ordinary limit. Source,
artifact and generated-C hashes are retained for both measurements.
This focused instruction comparison uses reference-produced bytecode; the host
smoke below separately checks compilation through the `.oox` compiler.

All 76 scalar/runtime tests pass without ignored cases. The existing
authentication group passes 15 active tests (six existing ignored profiles), and
the HMAC group passes five active tests (two existing ignored profiles). Those
ignored profiles and Linux qualification remain open evidence requirements.

`AuthSignature.byteQuotient` is an internal eight-bit window operation: callers
provide units 1/4/16/64 and values in `0 <= value < 256 * unit`. It is not general
division. Existing encoder/decoder invariants establish that domain; the exhaustive
21,760-case test covers it. Remainders are masked only for those power-of-two units.

The extended `scripts/native-scalar-host-smoke.mjs` additionally compiles the
configured and system VM hosts and all child programs through the verified `.oox`
compiler/native backend. Both optimized and sanitizer profiles execute binary
bytes and the imported envelope signer: 66 checks and 12 refusal checks pass.
This retains the ordinary 50-million outer native limit; the signing child has
an explicit 100,000-step VM limit. Existing clock/random grant, missing-input,
environment-isolation and refusal checks remain exercised. No Rust executable
performs the language/runtime work in that path, and no provider network calls
are made. The default product CLI is still a separate migration gate.

Final package verification passes 413 tests. Both native package profiles
reproduce 242 artifacts (29,866,070 bytes) and pass ten refusal checks. Build,
benchmarks, 29 security checks, editor metadata and six local requests pass.
Entry acceptance remains 138/146. Release audit remains 21/29 (six release
metadata failures, runtime-boundary evidence and installation consistency);
formatting retains nineteen existing failures. No installation or deployment
occurred. Unchanged bootstrap/message evidence is reused only after verifying
its source digests; no production gate is waived.

This implements one existing runtime family. The [production gates](finish-plan.md)
remain open, including default CLI migration and supported-platform qualification.
