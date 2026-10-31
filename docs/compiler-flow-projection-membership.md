# Local-flow projection membership

The compact local-flow parser checks its fixed retained-operation set with one
newline-framed membership expression. It no longer invokes the general
line-membership helper for every instruction. `jump_if_` operations retain their
existing prefix rule. Graph keys are converted to strings only after an
instruction is retained. Full, unprojected graphs still retain every instruction.

The instruction counter still advances for every original instruction, before
projection. The 4,096-instruction boundary, graph solver, initialization rules,
labels, reachability, diagnostics and update limits are unchanged. Exact line
framing prevents prefixes or suffixes of operation names from being retained.

A differential test reconstructs the previous parser and compares diagnostics,
complete operation/operand/label/state/reachability tables, count, updates,
label-name records and error state. Its 174 cases cover projected and ordinary
graphs, all retained operations, unknown and prefix-confusable operations,
Unicode whitespace, NUL data, missing/duplicate/unreachable labels, empty
operands, reuse, and the 4,096/4,097 instruction boundary.

The valid projected straight-line fixture falls from 434,299 to 368,763 reference
VM instructions, a reduction of 65,536 (15.1%). This focused result does not prove
the compiler meets its ordinary native budget. Current native/compiler/package
qualification is recorded in the finish plan and
`build/verification/compiler-flow-projection-membership/`.

The full native compiler-body workload falls from 115,502,306 to 115,123,920
instructions, saving 378,386 (0.33%). It remains 35,123,920 instructions above
ordinary admission. Acceptance remains 138/146 with the same eight budget
failures. The focused fixture's 15.1% reduction is not a whole-compiler speedup.

Qualification passes 272 active compiler tests (23 ignored), fresh executable
bootstrap (112 checks plus eight retained runs), 413 package tests and 434 native
message checks. Both native package profiles reproduce all 242 artifacts and
pass ten refusal checks. Build, benchmarks, security and six local requests
pass. The release audit remains 21/29; the existing nineteen formatting failures
also remain open.

This is a compiler optimization checkpoint. It does not migrate default commands,
complete typechecking or qualify a production release.
