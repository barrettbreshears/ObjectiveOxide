# Single-pass arena sweeping and coalescing

After root tracing finishes, arena collection frees unreachable blocks while
coalescing adjacent free blocks in the same linked-list traversal. Before merging
the next block, it checks both its live flag and mark, then clears its live flag.
This preserves the preceding collector's layout, descriptor reuse, allocation
hints and largest-free-block selection. The mark reset and root tracing order
are unchanged; no capacity, layout or allocation policy changes are involved.

The frozen comparison runs both collectors in optimized and address/undefined
sanitizer builds. It compares 260,932 bytes of exact allocator and retained-root
state over all 256 eight-block retention patterns and 32 rounds of deterministic
randomized allocation/reuse. It checks contiguous arena coverage, coalescing,
descriptor order, all three allocation hints and retained string contents.
Holding both 8 MiB allocations still refuses the next byte with the existing
arena exhaustion diagnostic. Fixture work falls from 5,139,986 to 5,128,697 steps.

The qualified compiler-body workload falls from 121,943,919 to 120,889,562
instructions, saving 1,054,357. It still exceeds ordinary admission by
40,889,562 instructions. The new arena test, seven existing GC tests, nine native
JSON tests and 265 compiler tests pass (23 compiler tests ignored). Bytecode/C
reproduce exactly, and bootstrap passes 112 checks plus eight retained executions.
All 411 package tests and 434 native message checks pass. Both native package
profiles reproduce 238 artifacts (27,601,169 bytes each), with ten refusal checks.
Build, benchmarks, security, editor metadata and six local server requests pass.
Release audit remains 21/29; formatting reports 17 files. Evidence is retained in
`build/verification/native-arena-sweep/`. All four production gates remain open;
this is not production acceptance.
