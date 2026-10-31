# Collected local-flow jump targets

`CompilerLocalFlow` records jump instruction keys during graph parsing. Once
the complete graph and label table exist, it validates the operands at those
keys in source order. It no longer visits every non-jump instruction again for
target validation. Unreachable jumps are still checked, and duplicate-label and
instruction-budget failures still precede unknown-target failures.

The list contains numeric instruction keys, not operand text. The unchanged
4,096-instruction limit bounds it to 4,096 records and fewer than 20 KiB including
separators, regardless of operand length. This avoids introducing a TokenBuffer
byte limit on otherwise valid operand storage. Target text remains in the
existing operand table. No graph node, solver step, update limit, label rule or
diagnostic is removed.

A frozen former full-node scan compares return diagnostics and complete
operations, operands, labels, state, reachability, count/update and error
snapshots in ordinary and compact modes. Cases include forward/backward jumps,
loops, unreachable unknown targets, duplicate/empty labels, prefix-confusable
names, Unicode/NUL operands, instruction limits and compiler-object reuse.
Accepted native/package measurements are tracked in the finish plan.

All 312 differential cases match, including the long-target case, and the valid
straight-line fixture uses 6,268,769 VM instructions versus 6,596,419. All 271
active compiler tests pass (23 ignored). The native
compiler-body work falls from 116,285,505 to 115,489,862 instructions, saving
795,643. It remains 35,489,862 over ordinary admission. Entry acceptance stays
134/142 with eight budget failures. Compiler/backend bytecode and C reproduce
exactly; fresh executable bootstrap passes 112 checks plus eight retained runs.
All 411 package tests and 434 native message checks pass. Both native package
profiles reproduce 238 artifacts with ten refusal checks. Build, benchmarks,
security, editor metadata and six local requests pass. Release audit remains
21/29; formatting reports 18 files. Evidence is retained in
`build/verification/compiler-flow-jump-targets/`.

Collecting keys can add work before rejection on invalid, jump-heavy frames.
The focused performance assertion therefore measures a valid straight-line
frame; correctness snapshots still cover every invalid case, including more
than 8 MiB of combined target text. Full native workload measurements determine
acceptance; no uniform per-input speedup is claimed.
