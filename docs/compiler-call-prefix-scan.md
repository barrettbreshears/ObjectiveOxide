# Prefix-aware call-validation scan

Call validation uses `TokenCursor.advanceUntil:prefix:` to skip rows that are
neither declaration/condition keywords nor identifier tokens. The exact stop
rows and identifier prefix are supplied by Objective Oxide. Static calls, free
calls, condition types, declaration scope capture and diagnostic ordering still
use the existing language implementation.

`TokenCursor.previous` supplies the last consumed row after a skipped span. This
preserves the predecessor needed to distinguish a free call from a member call
or function declaration. It is queried only after positive advancement. The
native cursor records the previous row's byte start during consumption, so the
query is constant time and does not copy or rescan long string-literal rows.

The new cursor operations are mechanical container operations. Prefix scanning
stops before an exact stop-row or a row starting with the supplied prefix and
returns the number consumed. An empty prefix matches the current row. Previous
is empty before consumption, retains empty rows, normalizes CRLF like `next`,
and leaves position unchanged. EOF reads and non-consuming queries retain the
last consumed row. SourceCursor rejects both selectors. Borrowed String arguments,
arity/type refusals and the existing cursor/string bounds remain in place.

A former-loop oracle compares call diagnostics, condition diagnostics, previous
token state, scope metadata and final cursors across all static/function/condition
mode combinations. Cursor conformance compares source, bytecode, language VM and
optimized/sanitized native execution against an independent row-array oracle.
Qualification and current production gaps are recorded in the finish plan and
`build/verification/compiler-call-prefix-scan/`.

All 197 validator comparisons match across mode and predecessor combinations.
The punctuation-heavy fixture falls from 288,876 reference VM instructions to
123, excluding work inside the host scanner. The new cursor conformance covers
160 fixtures; the existing 128 stop/capture fixtures also pass. Wrong bytecode
argument kinds and arities preserve cursor state. Full native workload evidence
is recorded separately and controls acceptance.

The full native compiler-body workload falls from 109,561,442 to 108,106,192
instructions, saving 1,455,250 (1.33%). It remains 28,106,192 above ordinary
admission. Entry acceptance stays 138/146 with the same eight budget failures.
All 276 active compiler tests pass (23 ignored). Fresh executable bootstrap
passes 112 checks plus eight retained executions. Four native VM host profiles
pass 58 checks and twelve refusals, including language-compiled prefix/predecessor
operations executed by the source-owned cursor dispatcher.

Historical cursor-position comparisons now count bulk advances in their manual
position model. The EOF-wrapper cost test reconstructs the former per-row scan
to isolate that older optimization. Their state/performance assertions remain;
the production prefix scan has its own former-loop differential.

All 413 package tests and 434 native message checks pass. Both native package
profiles reproduce 242 artifacts (29,396,687 bytes each) with ten refusals, and
native raw-suffix regression verification passes 708 comparisons. Build,
benchmarks, security, editor metadata and six local requests pass. The final
release audit remains 21/29; nineteen formatting failures also remain open.

These changes do not complete typechecking, remove the default Rust host or
qualify a production release. Instruction limits remain unchanged.
