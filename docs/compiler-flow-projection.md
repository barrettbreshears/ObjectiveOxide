# Flow projection inside the parser

The current-source local pipeline is `build/verified-pipeline-6AzGCq`, receipt
`520ff74d1b04a91ef4c8a74451adee3664b9de7847142d4508e2f392d0a578f0`.
Production readiness is not established.

`CompilerLocalFlow.check:initial:names:` retains the complete graph and original
instruction-indexed state for direct callers. Linked validation uses
`checkCompact:initial:names:`. Both paths share initialization, parsing, label
validation and fixed-point solving.

The compact entry counts up to 4097 original instructions with the existing
TokenCursor.advance adapter. It permits projection only for at most 4096
instructions and when N * (L + 1) <= 16384. L counts name rows, conservatively
including duplicates. The bound is accumulated with early refusal. Ineligible
graphs retain every original instruction.

The original instruction limit is checked during parsing regardless of
projection. Local reads, writes, labels, jumps, conditional jumps and returns
remain in source order. Only instructions that cannot change initialization or
control flow are omitted from the validation graph; emitted bytecode is unchanged.
Labels resolve to compact indices. Duplicate and unknown labels are validated,
including unreachable labels/jumps. The caller still checks all unknown locals
before invoking the flow solver.

Each graph node acquires one initial state and can subsequently lose at most L
distinct names. Its fixed-point updates are therefore bounded by N * (L + 1).
For eligible frames the original solver cannot hit its update limit; removing
irrelevant nodes cannot hide a resource rejection. Larger graphs use the full
solver. No resource ceiling is increased.

The independent former flow class is frozen in a test fixture. Differential
caller tests compare diagnostics across control-flow joins, loops, unreachable
reads, malformed frames, whitespace, repeated checker calls and exact instruction
boundaries. Existing full-graph tests continue to inspect original indexed state.
Native cost measurements and entry sweeps must distinguish candidate inputs from
a source-bound retained pipeline, and budget profiling from ordinary admission.

The broader compiler suite passes 258 tests, including eleven flow regressions,
391 caller differential cases and the additional exact-boundary test.
The source-bound native compiler-body diagnostic falls from 152,471,562 to
145,061,620 steps (7,409,942 fewer). The complete entry sweep remains 134/142;
the same eight entries exceed their ordinary instruction budget. Compiler and
backend bytecode/C reproduce exactly. Bootstrap passes 112 optimized/sanitizer
checks plus eight retained executions. All 411 package tests and 434 native
message checks pass. Both packaging profiles reproduce 238 artifacts totaling
27,258,868 bytes each; ten refusal checks pass. Benchmarks, security, editor
metadata and six local server requests pass. Formatting still reports sixteen
files. The release audit is tracked separately in the finish plan.

Evidence and source snapshots are retained under
`build/verification/compiler-parser-flow-projection/`. Initial v1 reports record
an abandoned restriction to three name rows and failed indexed-state assertions;
v2 and qualified reports describe the selected implementation. No limits were
raised, and no installation, deployment or live-provider call was performed.
