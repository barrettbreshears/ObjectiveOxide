# Local-instruction validation

Lexical instruction checking first filters for the `load_local`, `send_local`
and `store_local` prefixes. Possible matches still use the existing opcode and
operand parser, including its whitespace and delimiter checks. Conditional jump
termination still happens before filtering. Unrelated instructions need no
cursor reset or opcode parsing.

Local names returned by `packagePlanWord` cannot contain CR or LF. The internal
`hasInstructionName:records:` helper uses that invariant to avoid checking those
characters again. Empty names and record lists containing CR use the original
general lookup, preserving its blank-record and CRLF behavior. The helper must
only receive names produced by the instruction word parser.

The frozen preceding lexical method reconstructs the previous qualified compiler
source exactly. A paired test covers 5,760 diagnostic cases with malformed opcode
suffixes, reads/writes, missing names, Unicode whitespace, CRLF records, embedded
zero bytes and conditional jumps. A long unrelated-instruction fixture falls
from 434,329 to 286,876 VM steps with unchanged diagnostics.

The qualified native compiler-body workload falls from 120,889,562 to 120,572,440
instructions, saving 317,122 (0.26%). It remains 40,572,440 over ordinary admission.
The prefix alone saves 177,138 instructions; the specialization contributes the
remaining 139,984. These are complete workload comparisons, not isolated costs.

All 266 compiler tests pass (23 ignored). Compiler/backend bytecode and C reproduce
exactly; bootstrap passes 112 checks plus eight retained executions. All 411
package tests and 434 native message checks pass. Both native package profiles
reproduce 238 artifacts (27,618,839 bytes each), with ten refusal checks. Build,
benchmarks, security, editor metadata and six local server requests pass. Entry
acceptance remains 134/142; release audit remains 21/29; formatting reports 17
files. Evidence is retained in `build/verification/compiler-local-instructions/`.
All four production gates remain open.
