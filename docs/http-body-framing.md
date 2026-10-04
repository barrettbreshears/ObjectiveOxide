# Language-Owned HTTP Body Framing

`runtime/http-body-framing.oox` provides `HttpBodyFraming body:headers:bytes:`.
The body limit is a nonnegative signed-64-bit byte count; header count and byte
limits must be positive. Supply each field with `field:value:` in arrival order,
preserving duplicates. A successful call returns an empty diagnostic. A failure
is sticky for the instance and leaves the accepted length and counters intact.
Construct a fresh instance for each request.
Embedding code must not mutate the public counters, limits, or accepted length
independently; these fields are runtime-owned accounting state. Language-VM
cursor/instruction limits still apply and can reject work before a field budget
is exhausted.

The caller supplies the field name without the colon and the exact field value,
including any optional whitespace. Accepted fields charge their UTF-8 byte
lengths plus three bytes for the colon and CRLF. The request line and terminating
blank CRLF are not included in this field budget and must be bounded separately.
Size scans stop at the remaining budget. No field table or body is retained.
Input strings and native cursor backing storage are already allocated by the
caller; these limits do not establish total peak-memory ceilings.

Header names must be nonempty HTTP token characters. Values reject ASCII control
characters except horizontal tab, and reject DEL. Names are compared with ASCII
case folding. Values may contain other Unicode scalars, counted by their UTF-8
width, but a content length must contain only ASCII decimal digits surrounded
by space or horizontal tab. Leading zeroes are accepted. Signs, commas,
embedded whitespace, non-ASCII digits, and Unicode whitespace are rejected.

Absent content length means zero. Equal duplicate content lengths are accepted;
conflicting duplicates fail. Every transfer-encoding field is rejected, including
`identity`, preserving the current server's unsupported-transfer policy. Decimal
digits are bounded against the configured body ceiling before integer
accumulation, so oversized values cannot become valid through saturating math.
The signed-64-bit endpoint is supported; larger lengths are rejected.

The library deliberately tightens the native helper's permissive integer/trim
behavior: that helper currently accepts a leading plus sign and Unicode
whitespace. Differential tests cover the shared supported grammar, with separate
rejection tests for these stricter cases. This library is not yet wired into the
listener. Do not claim that live-server framing has migrated or improved from
this change alone.

## Verification

`harnesses/runtime-http-body-framing.ooxh` checks source conformance and execution
of bytecode produced by the `.oox` compiler. Engine tests compare source/native
bytecode behavior across generated lengths and native framing results, malformed
fields, sticky transactional failures, UTF-8 widths, exact and one-under field
budgets, invalid profiles, and exact body ceilings.
An additional regression executes the framing class inside `ScalarVm`, with
both source and native-bytecode hosts, checking accepted and oversized lengths
and retained counters. That child artifact is emitted by the native test
compiler; the package harness independently checks the `.oox` compiler's output.

Local macOS verification on 2026-10-02: all four framing regressions passed,
followed by 321 engine tests and 64 CLI tests. Package typechecking covered 75
sources; the framing harness passed source conformance and compiler-produced
bytecode checks. These results do not establish live listener integration.

The fresh release built all 75 sources, passed 236 package checks, reproduced
the compiler and every package bytecode artifact exactly, and passed benchmarks
and isolated launcher/self-reproduction/host-ABI verification. The installed
framing harness passed both checks outside the repository. Compiled HTTP smoke
testing completed six requests with zero failures, and release audit passed.
The smoke check exercises the existing native listener, not this new policy.
Full child compiler self-compilation and Rust removal remain open; the strict
self-compilation probe was not rerun for this server-policy change.

The incremental prototype in `docs/http-request-framing.md` now consumes raw
octets and implements request-line/CRLF and body/EOF framing checks on top of
this policy. Still required: compatibility/Host/URI semantics, deadlines,
connection lifecycle, response framing, listener integration, end-to-end
language compiler/VM server evidence, Linux parity, and sustained load/security
verification. Socket I/O and the production parser remain Rust.
