# Lexical validation consolidation

Two validation paths now avoid repeated word parsing.

`checkLexicalInstructions` reads opcode text directly with the existing ASCII
cursor primitive. Every recognized local opcode consists only of lowercase
letters and underscores. A following non-whitespace character invalidates the
candidate, preserving behavior for suffixes, digits, punctuation, NUL and Unicode.
Exact opcode matching and the original operand parser remain in place. The
condition-only stop keeps its untrimmed `jump_if_` prefix rule.

`checkLinkedLocalNames` records local read operands during its declaration scan.
It validates that list after all declarations are known, instead of rescanning
the entire frame. A one-character prefix preserves empty operands in the buffer.
Read order, forward declarations, unterminated-frame diagnostics, unknown-local
priority and the complete flow solver remain unchanged. This integrates the
previously deferred read-collection work; it does not skip flow analysis.

The selected paths use supported primitives and preserve all existing limits.
882 differential lexical cases match the frozen original method, including
whitespace, missing operands, malformed opcodes and condition stops. Another
391 full-frame cases match the former declaration/read passes. Compiler-source
ownership/type checking passes. The direct-parser-only version passes 262 broad
compiler tests. The combined version passes 263 tests and executable bootstrap
(112 checks plus eight retained executions), with exact compiler/backend bytecode
and C reproduction. Build regenerates 238 sources/four models.

Source-bound native compiler-body cost falls from 143,226,062 to 141,930,740 steps
(1,295,322 fewer). The direct parser alone saves 477,802 steps; this is distinct
from the combined result. Earlier three-prefix and first-character variants
were set aside after comparing mixed fixtures and complete-workload cost.
All 411 package tests and 434 native message checks pass. Both native packaging
profiles reproduce 238 artifacts / 27,357,103 bytes, with ten refusal checks.
Benchmarks, security, editor metadata and six local server requests pass.
Formatting still reports sixteen files. Final release audit is 21/29, and entry
acceptance remains 134/142 with the same eight budget failures. The workload is
still 61,930,740 above ordinary 80M admission. Default commands still use Rust.

Retained pipeline: `build/verified-pipeline-CUpyyB`, receipt
`f095492547e1aeffe539ec7f1a3a875fd72f18be6a58da06239843e078108bfb`.
Evidence and source snapshots: `build/verification/compiler-lexical-validation/`.
Candidate reports agree with source-bound qualification but do not replace it.
Nothing was installed, deployed or sent to a live provider.

The cursor-reuse and frame-word test references are adjusted for the removed
second read scan; diagnostic/state and performance assertions remain intact.
The last qualified read-collection reference uses the current compact solver,
so its comparison isolates the read pass rather than claiming projection gains.
