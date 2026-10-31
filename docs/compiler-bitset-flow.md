# Bounded bitset flow candidate

`CompilerLocalFlow.checkCompact` can represent definitely initialized local names
as a nonnegative signed 64-bit mask. Joins intersect masks with `Number.bitAnd`;
stores add an absent bit. `check` retains its original indexed string states.

Selection requires at least 32 parsed instructions, 4–63 unique nonempty ASCII
identifier rows, canonical trailing newlines, no carriage returns, and at most
8,192 name bytes. Ineligible inputs use the existing string solver. The graph
parser validates labels before selection. Both solvers retain the 4,096-node
and 16,384-update limits, branch ordering, reachability and diagnostic scan order.
Only bits 0–62 are assigned, avoiding signed overflow and negative masks.

`Number.bitAnd` has integer-only dispatch in the interpreter, bytecode VM,
source scalar VM and native backend. Native emission uses the existing checked
integer accessor. The primitive was admitted into compiler/backend metadata
and reproduced from the existing seed before compiler source began calling it.
This preserves the executable bootstrap transition.

Focused tests compare compact and string results, including noncanonical name
fallbacks and 63/64-name boundaries. Native primitive tests cover signed edges
and 100,000 generated pairs under optimized and address/undefined sanitizers.
Current-source pipeline, package and cost checks are required before accepting
the optimization. Exact bootstrap reproduction alone does not close a production
gate. See `finish-plan.md` for the full zero-Rust release criteria.

The retained checkpoint is `build/verification/compiler-bitset-flow/`.
Source-bound native work is 138,091,369 instructions, down 3,839,371 from
141,930,740, but still above the unchanged 80,000,000 admission limit. All 504
flow comparisons and selection/update boundaries pass, together with 264 compiler
tests, 411 package tests, 434 native message checks and both 238-artifact package
profiles. Entry acceptance remains 134/142 and the release audit remains 21/29.
These results do not establish production readiness.
