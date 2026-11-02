# Exact-stop dispatch and bitset name preparation

Five compiler scanners no longer repeat substring-membership checks after an
exact `TokenCursor.takeUntil`/`advanceUntil` stop scan. After excluding end of
input, the next token is already one of the specified stops. Existing equality
dispatch, brace depth, output collection, cursor endpoints, initializer capture
and diagnostics remain unchanged.

Bitset preparation now rechecks name-list membership only for the final row.
Interior rows necessarily include their LF terminator. The final row still uses
the original membership check, preserving refusal of unterminated final names.
Duplicate/empty/non-ASCII names, CR fallback, 63-name/8,192-byte bounds, the
eight-instruction selection threshold and all instruction/update limits remain.

Frozen-method comparisons pass 265 scanner/cursor/scope cases in bytecode and
both native profiles. Another 678 comparisons preserve bitset preparation and
partial map state. The isolated 63-name preparation case drops from 6,530 to
5,361 instructions. Full diagnostic work decreases from 86,020,715 to 85,643,006
with unchanged settings, saving 377,709. It still exceeds the 80-million limit.
Exact compiler/backend bytecode and C self-reproduction passes. All ten flow,
17 local-type/scope, eight field-scanner and one cursor-seek regression tests pass.
The current-source pipeline passes 112 checks and eight retained executions.
Producer: `build/verified-pipeline-cM34Mg`, receipt
`394f4d8242ab21a7efe9a3eae3a850ae04546e0cd0eafbdf3dfa02daa06a5349`.
Promoted-source cost confirmation reproduces 85,643,006 exactly, leaving
5,643,006 instructions above the unchanged admission limit. Package/release
qualification is in progress. Build passes for 243 sources/four models. Native
package verification reproduces all 243 artifacts (30,830,299 bytes/profile),
both optimized/sanitizer coordination and publication checks, and ten refusal
checks. It does not lower and execute every application artifact. Fresh admission
improves from 138/146 to 140/146: `compiler-lexer-chunks-driver.oox` and
`compiler-return-scan-driver.oox` now pass at the unchanged budget. Six entries
still exceed it: `compiler-import-lexer-driver.oox`,
`compiler-linked-policy-driver.oox`, `oox-compiler-body.oox`,
`oox-compiler-capture.oox`, `oox-native.oox` and `oox-staged-compiler.oox`.
All 413 package tests pass. The read-only release audit remains 19/29: seven
existing report/boundary/installation failures plus three stale release inventory
counts. Compiler self-reproduction and all 243 package artifact checks pass.
Evidence: `build/verification/compiler-stop-dispatch/`. No production gate has
closed; no release refresh, installation, deployment or live-provider call occurred.

A separate probe lowered the bitset threshold to one instruction. It saved only
2,238 more instructions than the final-row guard alone and was not promoted.
The production selection threshold remains eight.
