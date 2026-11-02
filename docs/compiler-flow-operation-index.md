# Fixed operation lookup during flow projection

`CompilerLocalFlow.checkBody` builds a seven-entry local lookup table when
projection is requested. Exact operation membership uses `Json.has` rather than
constructing a framed string for each row. The separate `jump_if_` prefix rule
remains unchanged. Nonprojected parsing, operand extraction, graph records,
solver selection and diagnostic order are unchanged.

The table is local to the call and contains only the seven fixed operation
names. Unknown names do not add entries. It grants no new capability and changes
no instruction, update, string, local-name or graph-size limit.

The candidate passes 1,108 bytecode graph/state comparisons and 554 comparisons
in each native profile, including long operation names across key-cache size
boundaries. The full diagnostic
falls from 85,643,006 to 85,352,138 instructions, saving 290,868 at identical build
settings. The 80-million admission limit remains unchanged. Local compiler/backend
self-reproduction passes. The current-source pipeline passes 112 checks and eight
retained executions. Producer: `build/verified-pipeline-1ULRff`, receipt
`0c59cf9253454ff96ba22bd5990c896ede331f025dc63dd9db900eb78f5469ad`.
Promoted-source cost confirmation reproduces 85,352,138 exactly, leaving
5,352,138 instructions above the unchanged admission limit. Package/release
qualification is in progress. Build passes for 243 sources/four models. Native
package verification reproduces all 243 artifacts (30,842,509 bytes/profile),
both optimized/sanitizer coordination and publication checks, and ten refusal
checks. It does not lower and execute every application artifact. Fresh admission
improves from 140/146 to 141/146: `compiler-import-lexer-driver.oox` now passes at
the unchanged budget. Five failures remain: `compiler-linked-policy-driver.oox`,
`oox-compiler-body.oox`, `oox-compiler-capture.oox`, `oox-native.oox` and
`oox-staged-compiler.oox`. All 413 package tests pass. The current read-only
release audit remains 19/29 with the same ten report/boundary/installation and
stale-inventory failures. Compiler self-reproduction and all package artifact
checks pass. Evidence: `build/verification/compiler-flow-operation-index/`.
No production gate has closed. No release refresh, installation, deployment or
live-provider call occurred.
The older operation-scan and direct-condition tests restore pre-index membership
implementation before constructing their historical oracles. Their original graph,
diagnostic and performance assertions remain unchanged; the new tests above
exercise current indexed membership separately.
All six parser and ten bitset regression cases pass across the initial run and
the three repaired historical-test reruns. Initial shape failures and passing
reruns are both retained under `build/verification/compiler-flow-operation-index/`.
