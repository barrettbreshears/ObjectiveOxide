# Flow operation scanning

The flow graph builder reads the first printable ASCII span of each instruction
directly through the existing source cursor. A span ending at whitespace or EOF
is the complete operation. An empty span uses the existing word parser at the
same position. An ASCII prefix followed by Unicode or a nonprintable character
resets the source cursor to the current instruction and uses the existing parser.
The token cursor's non-consuming predecessor query supplies that instruction.

The fallback preserves leading whitespace, Unicode operation names, embedded NUL,
malformed operations and the operand cursor position. No operation classification,
graph projection, label/assignment logic, diagnostic order or budget changes.
No host API was added: parsing and flow policy remain Objective Oxide code.

The extended former-parser/projection reference compares 264 cases, including
operations/operands, labels, states, seen nodes, counts, updates and diagnostics.
It covers empty rows, ASCII/Unicode separators, operation prefix confusables,
NUL, jumps, duplicate/unknown labels and 4,096/4,097 instruction boundaries in
both projected and full modes. The combined reference fixture uses 434,299 VM
instructions versus 311,419; this includes the earlier projection optimization,
so the full native workload comparison is used to quantify this change alone.

Compiler source changed, so exact self-reproduction and a fresh executable
pipeline are required. Source-bound evidence is retained in
`build/verification/compiler-flow-operation-scan/`. The four
[production gates](finish-plan.md) remain the acceptance criteria.

Full native compiler-body work drops from 101,594,547 to 101,160,941 instructions,
saving 433,606 (0.43%). It remains 21,160,941 above the unchanged 80-million limit.
Entry acceptance remains 138/146 with eight budget failures. All 434 native message
checks pass. This does not complete native typechecking or default-command migration.

All 277 active compiler tests (23 ignored), 413 package tests, the 242-source/four-
model build, benchmarks, security, editor metadata and six local server requests
pass. Fresh pipeline bootstrap passes 112 checks plus eight retained executions,
with exact bytecode/C reproduction. Both native package profiles reproduce 242
artifacts (29,408,427 bytes each), with ten refusal checks. Release audit remains
21/29 with eight failures; formatting reports nineteen files. Default commands
still use Rust. No installation, deployment, image activation/export or external
provider request occurred.
