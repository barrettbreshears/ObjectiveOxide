# Language VM binary file snapshots

ScalarVm implements `File.readBytes` and `File.existsBytes` against explicitly
provided in-memory snapshots. `sourceBytes:content:` admits immutable raw Bytes;
the existing `source:content:` admits text. Byte reads accept either mode and
encode text as UTF-8 without losing NUL or Unicode. Raw snapshots preserve all
256 byte values. No child operation reads the ambient filesystem or inherits a
parent host's grants.

Text and raw snapshots share logical names and the binding count configured by
`sourceLimits:characters:` (64 by default). Cross-mode duplicate names refuse.
Same-mode replacement remains privileged host setup and does not mutate earlier
read results. Both grant APIs use the existing SourcePath policy. Text reads of
raw snapshots refuse with `source grant is not text`; text existence returns
false, even for empty or UTF-8-compatible raw data. Byte existence remains true
for an empty granted snapshot. Missing reads and invalid paths refuse.

Raw snapshots have an 8,388,608-byte aggregate payload bound. Admission checks
replacement credit, shared binding capacity and path/mode before mutation; failed
admission preserves stored data and counters. The legacy escaped-character text
budget remains separate. These are VM embedding bounds, not a relaxation of the
native host's independent startup-snapshot or memory limits.

Grants persist across `execute`, like existing text snapshots. Each byte read
returns an immutable value through the [bounded per-execution byte store](scalar-bytes.md).
Repeated large reads can exhaust that store; reclamation and broader physical
resource/platform qualification remain open. Byte handles are scoped to their
execution. The standard configured/system hosts do not automatically forward raw
host grants: an embedding must explicitly call `sourceBytes:content:`.

Tests compare source/reference VM and optimized/sanitized native behavior for
all octets, Unicode/NUL text, empty files, replacement/read immutability, shared
binding exhaustion, mode conflicts, absent/unsafe paths, wrong types and recovery.
The exact raw-payload quota and failed replacement accounting are additionally
checked in the reference VM. The extended native host smoke compiles an explicit
asset-forwarding fixture through the `.oox` compiler/backend and checks that the
parent asset name remains inaccessible to the child, raw data cannot be read as
text, and invalid UTF-8 cannot enter through a text startup grant.

Evidence is retained in `build/verification/scalar-byte-files/`. Default CLI
broker integration, Linux and broader profiles remain open. All four
[production gates](finish-plan.md) still apply; no installation or deployment is
part of this local verification.

Final verification passes 79 scalar/runtime tests, the strengthened quota test,
and 413 package tests. All six language-compiler/native host profiles pass 72
checks and 14 refusals. Both native package profiles reproduce 242 artifacts
(30,073,520 bytes) with ten refusal checks. Build, benchmarks, 29 security checks,
editor metadata and six local requests pass. Entry acceptance remains 138/146;
release audit remains 21/29 and formatting retains nineteen existing failures.
The compiler checker and named work are unchanged; 4,936 added source-admission
ticks match the added source bytes. Unchanged source-pinned bootstrap/message
evidence is reused after digest verification. No production readiness is claimed.
