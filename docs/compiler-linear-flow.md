# Rejected straight-line flow experiment

This candidate is **not implemented in the current compiler**. It tested a
Boolean-map initialization walk for frames without jumps or labels, retaining the
graph solver as fallback. It passed 4,080 solver comparisons, 48 linked-frame
diagnostic-priority cases and six indexing boundaries. Its representative fixture
improved from 113,810 to 51,102 VM instructions (55%). An absent-map-key bug found
during testing was corrected before successful candidate verification.

The full native compiler-body workload nevertheless regressed from 101,087,702 to
101,633,672 instructions: 545,970 more (0.54%). Flow work decreased by only 58,939
instructions overall; analyzing the added implementation increased other work.
Branch-heavy frames dominate the workload. The candidate was rejected and reverted.

The candidate passed 281 active compiler tests (a 279-test suite and two focused
runs; 23 ignored), 413 package tests, 434 native message checks, build, benchmarks,
security, editor metadata and six local requests. Fresh bootstrap passed 112 checks
plus eight retained runs; both native package profiles reproduced 242 artifacts
with ten refusal checks. Entry acceptance remained 138/146; release audit remained
21/29. These results describe the rejected candidate, not a new accepted checkpoint.

Candidate source, tests and reports are retained in
`build/verification/compiler-linear-flow-experiment/`. The accepted compiler and
generated seed were restored byte for byte from the prior verified checkpoint.
Next flow work should address repeated work in branch-heavy frames. All four
[production gates](finish-plan.md) remain open.

For the next experiment, first measure a virtual candidate source snapshot with
the existing verified producer. Include that candidate in the checked package
inputs, so its own analysis cost is counted. Regenerate seeds and run the full
release verification only after that workload shows a worthwhile reduction.

After restoration, fresh verification passes 278 compiler tests (23 ignored),
413 package tests, build, benchmarks, security, editor metadata, six local server
requests and native reproduction of all 242 artifacts in both profiles, with ten
refusal checks. Artifact bytes match the accepted checkpoint (29,417,667 per
profile). The existing source-verified producer is reused. Release audit remains
21/29 and formatting reports nineteen files. No deployment occurred.
