# Incremental HTTP Request Framing

`HttpRequestFraming body:headers:head:line:` in
`runtime/http-request-framing.oox` consumes one raw octet per `byte:` call.
Octets must be Numbers from 0 through 255. Header and line limits must be
positive; the body limit may be zero. Profiles are checked on the first byte.
Each request requires a fresh instance. An error is sticky; later calls do not
consume bytes or mutate counters. Embedding code must not modify the instance's
runtime-owned fields or embedded framing policy independently.

`feed:` is a convenience adapter, not a UTF-8 decoder: each Unicode scalar of
its String argument represents one octet with the same numeric value. It is
correct for ASCII header chunks and byte-preserving Latin-1-style buffers.
Do not pass decoded Unicode strings as binary socket buffers. The future socket
provider should deliver raw octets directly through `byte:` or a byte-buffer
adapter with this same contract.

## State And Limits

The parser retains one current line, request-line components, and accepted
header lines in arrival order with duplicates intact. `headBytes` counts actual
accepted header octets, including the request line, all CRLFs, and the terminating
blank CRLF. `lineBytes` counts current-line content, excluding CRLF; the same
line ceiling applies to the request line and header fields. Byte admission checks
precede storage growth, and size-limit failures do not advance counters.

Both LF without CR and CR followed by anything except LF fail. CRLF may be split
between calls or chunks. The request line requires a token method, a nonempty
visible-ASCII target, exactly two single-space separators, and `HTTP/1.1`.
Targets are retained verbatim, not interpreted, normalized, or percent-decoded.
Accepted header fields are passed to `HttpBodyFraming` before retention, preserving
its count/body limits, equal duplicate lengths, conflicting-length rejection,
and rejection of every transfer-encoding field. Folded fields and whitespace
before a colon are rejected rather than normalized.

`headersComplete` becomes true only after the terminating blank line. A zero
body length also sets `complete`; otherwise, each body byte increments
`bodyBytes` until the accepted content length is reached. All 256 byte values
are valid body bytes, including CR, LF, NUL, and non-UTF-8 sequences. The body is
not retained or decoded. An additional byte after completion fails: this contract
is for one request per connection with connection closure, not pipelining. The
body remains fixed-length, not EOF-delimited. `finish` must be called
on EOF; it rejects incomplete headers and short bodies rather than treating EOF
as an implicit successful terminator.

The header syntax follows strict octet/CRLF parsing as described by
[RFC 9112](https://www.rfc-editor.org/rfc/rfc9112.html#section-2.2), but this is
not a complete conformant HTTP server. Header octets outside ASCII are currently
rejected, while the native server accepts some Unicode text. HTTP/1.0, leading
blank lines, obsolete folded fields, and transfer coding are unsupported.
Target-form/URI semantics, authority routing policy, and method policy still
require implementation before this parser can replace the listener's parser.
Do not infer full RFC conformance or live-server compatibility from this fixture.

## Host Admission

Each HTTP/1.1 request requires exactly one Host field, recognized with ASCII
case folding. Even identical duplicates fail. Missing Host fails at the blank
line before `headersComplete` or body admission. Invalid or duplicate Host does
not change accepted field counts, retained fields, or the accepted `host` value;
already consumed raw head octets remain accounted for. `hasHost` distinguishes
an absent field from a syntactically valid empty value.

`HttpHost characters:` validates the bounded authority syntax in
[RFC 9110 section 7.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-7.2)
and [RFC 3986 section 3.2.2](https://www.rfc-editor.org/rfc/rfc3986.html#section-3.2.2):
registered names with valid percent triplets, bracketed IPv6 (including IPv4
tails), IPvFuture, and an optional decimal port. Surrounding SP/HTAB is stripped;
internal whitespace, controls, non-ASCII, userinfo, paths, queries, fragments,
malformed percent escapes, and unbracketed IPv6 fail. The raw input character
limit includes surrounding whitespace. A standalone validator is reusable:
each call clears `value` and `error`, and only success commits `value`.

This is URI-host grammar, not DNS validation. Empty registered names, empty
ports, large decimal ports, and registered-name sub-delimiters are syntactically
accepted. There is no numeric port conversion, DNS resolution, percent decoding,
normalization, authority allowlist, or request-target/Host reconciliation.
IPv6 zone identifiers are not part of this base grammar. Routing, cache keys,
and outbound addresses must not treat this validation as authorization.

The Host harness checks both source and `.oox` compiler execution. Native engine
tests cover generated IPv6 spellings against `std::net::Ipv6Addr`, malformed
authorities, exact/one-under character limits, recovery, invalid profiles,
missing and case-insensitive duplicate fields, and sticky transactional failure.
The compiler regressions cover borrowed and mutable-borrowed function argument
types, calls inside local/value/field message arguments, nested self-field
assignment, and clean compiler errors rather than error-wrapped bytecode in the
regular emission path. Generic sources now share that validation/emission path,
with separate type, arity, and field-error regressions. These fixes do not establish complete
borrow-checker parity.

## Verification And Remaining Work

### Rust-Free Native Policy Execution

`scripts/native-http-framing-smoke.mjs` compiles the actual request, body and
Host policies through a relocated version-2 installed native compiler image.
It grants explicit source snapshots and uses `bytecode`, `lower` and `build`;
neither compilation nor execution invokes the Rust launcher. Run:

```sh
node scripts/native-http-framing-smoke.mjs /absolute/path/to/native-image > build/native-http-framing-verification.json
node --test scripts/native-http-framing-smoke.test.mjs
```

The corpus checks all 88 two-chunk boundaries and 87 truncated prefixes of a
duplicate-length request, all 256 binary body octets, trailing bytes, 14 malformed
requests, sticky errors and retained-field transactions, exact/one-under head,
line and UTF-8 byte limits, invalid profiles/octet values, 41 Host authorities,
Host limit/recovery, 32 rejected header controls, header-count admission, seven
invalid lengths and five supported lengths through the signed integer endpoint.
Expected output is an explicit oracle; corpus-generator unit tests alone are
not executable acceptance. This is not exhaustive URI/HTTP grammar coverage.

The optimized executable runs from an isolated directory with an empty
environment and the unchanged default runtime profile. Its native-generated C
also runs under AddressSanitizer and UndefinedBehaviorSanitizer with recovery
disabled. The instrumented execution receives only a symbolizer PATH and
`UBSAN_OPTIONS=print_stacktrace=1:halt_on_error=1`; it is not an empty-environment
check. Successful runs require zero stderr and exact stdout. Compilation uses
the existing compiler profile, not enlarged quotas. The report binds the image
manifest, actual policy sources, generated corpus, IR, C and output by SHA-256.
Generated module paths contain temporary directory names, so IR/C report hashes
are run-specific evidence, not a portable reproduction contract.

This passes locally on macOS ARM64 on 2026-10-03. The platform workflow now runs
the same test and retains its report on both platforms; no remote Linux result
is claimed. Native parser execution does not switch the live listener away from
Rust, establish socket/provider compatibility, or close physical-resource gates.

The package harness checks source conformance and bytecode emitted by the `.oox`
compiler. Engine tests cover every two-chunk split of a duplicate-length request,
every truncated prefix, malformed framing, exact/one-under line and head ceilings,
invalid profiles/octet values, all binary body bytes, trailing-data rejection,
and execution of a minimal request inside the language VM with both native hosts.
The child test artifact is emitted by the native test compiler; full language
compiler/child-runtime request processing remains a separate gate.

This work exposed and fixed two existing discrepancies: native lexing/formatting
now preserves `\r`, and the `.oox` compiler consumes complete `self` member chains
in local/value-message arguments instead of losing a conditional containing one.
A standalone package fixture checks both statement and expression message paths.
The framing policy's bounded character-membership helper no longer allocates a
native cursor per checked character; field-level cursors still exist.

Local macOS verification on 2026-10-02: all four request-framing regressions
passed, followed by 326 engine tests and 64 CLI tests. The request-framing and
selector member-chain package harnesses each passed source conformance and
compiler-produced bytecode execution. Package typechecking covered 78 sources;
format and diff checks passed.

The fresh release built all 78 sources and passed 240 package checks. The
compiler and all package bytecode artifacts reproduced exactly; benchmarks and
isolated launcher/self-reproduction/host-ABI verification passed. The installed
request-framing harness passed both checks outside the repository. Compiled HTTP
smoke testing completed six requests with zero failures, and release audit passed.
That smoke test exercises the existing native listener, not this new parser.

The strict compiler self-compilation probe was rerun with the reproduced
artifact and still exceeded its unchanged 500-million-instruction parent limit,
in `pushSized:characters:` during message-result admission. A different sampled
failure location is not evidence that self-compilation now succeeds or that an
entire compiler phase advanced. Full self-compilation, Rust removal, and
production acceptance remain open.

Still required: raw socket provider, header compatibility and target/authority policy,
body storage/stream delivery, deadlines/cancellation, response framing, routing,
connection scheduling, Linux parity, and sustained security/load verification.
The live server still reads and parses requests in Rust. Input, temporary strings,
cursor backing storage, and body buffers owned by providers are not covered by
these retained header limits; total peak-memory acceptance is also open.

### Host Milestone Verification

The follow-on Host milestone was verified locally on 2026-10-02: ten focused
HTTP tests, all 328 engine tests, 64 CLI tests, and 246 package checks passed.
Typechecking/build/benchmarks covered 81 sources. The fresh compiler and package
bytecode artifacts reproduced exactly. Isolated installation passed launcher
execution, self-reproduction, and Host ABI verification; the installed Host and
borrowed-message harnesses each passed both checks from outside the repository.
Compiled HTTP smoke testing completed six requests with zero failures, and the
release audit, format check, and diff check passed. The native listener remains
the implementation exercised by HTTP smoke testing.

The fresh strict compiler self-compilation probe still failed at the unchanged
500-million-instruction parent limit, in `pushSized:characters:` on the
`execute:` -> `runCode` -> `instruction:` -> `finish:` -> `push:` path. This is
not evidence of completed compiler self-hosting or Rust removal. Complete
typechecking parity, native provider removal, and production acceptance remain
unverified/open.
