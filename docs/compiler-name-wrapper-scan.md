# Name membership wrappers

The native caller probe attributes 44,814 membership calls to declaration lookup,
9,465 to instruction-name lookup and 1,510 to initializer lookup in the compiler-
body workload. The first two wrappers now perform their existing exact boundary
comparison directly, avoiding the extra language method invocation. No cache,
native API, membership rule or resource limit was added.

Declaration lookup retains canonical-name checks and its token-cursor fallback
for empty/multiline names and CR records. Instruction lookup retains its own
empty-name and CR-record fallbacks, including its existing multiline-query
behavior. Appending a newline to records still admits an unterminated final row;
prefix and interior matches still require the same record boundaries.

A frozen wrapper reference compares 504 results across empty records, blank rows,
duplicates, prefix confusables, unterminated rows, CRLF/bare CR, whitespace, Unicode,
NUL and multiline names. Large-list first/last/missing lookups use 6,976 reference
VM instructions and 6,400 candidate instructions. Full native cost is measured
separately and is the performance acceptance result.

The full native compiler-body workload falls from 101,160,941 to 101,087,702
instructions, saving 73,239 (0.07%). This small saving confirms that removing the
wrapper call alone does not remove most of the membership work. The workload is
still 21,087,702 above the unchanged 80-million limit. Entry acceptance remains
138/146 with eight budget failures; all 434 native message checks pass.

Compiler source changed, requiring exact self-reproduction and a fresh executable
pipeline. Source-bound evidence is retained in
`build/verification/compiler-name-wrapper-scan/`. The four
[production gates](finish-plan.md) remain the definition of finished.

Verification passes 278 active compiler tests (23 ignored), the extended 504-case
wrapper test, 413 package tests, build (242 sources/four models), benchmarks,
security, editor metadata and six local server requests. Fresh executable pipeline
bootstrap passes 112 checks plus eight retained runs with exact bytecode/C
reproduction. Both native package profiles reproduce 242 artifacts (29,417,667
bytes each), with ten refusal checks. Release audit remains 21/29 with eight
failures; formatting reports nineteen files. Default commands still use Rust.
No installation, deployment, image activation/export or external provider call
occurred.
