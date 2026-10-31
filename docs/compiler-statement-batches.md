# Batched statement capture

Block and semicolon statement extraction use the existing `TokenCursor.takeUntil:`
operation for ordinary token rows. Objective Oxide still handles braces, nesting,
semicolon consumption, `if`/`else` attachment and malformed-block diagnostics.
Position differences distinguish an empty captured row from no captured rows.

The compiler's scratch TokenBuffer may hold several rows in one record. Its
consumers use joined text and emptiness, rather than individual record counts or
record iteration. Joined statement text, cursor movement and diagnostics retain
the former token-loop behavior. Appending to a prefilled buffer is covered too.
The existing native row scanner, string bounds and resource limits are reused;
this change adds no host operation or grant.

A differential oracle reconstructs both former statement loops and compares
joined buffers, return values, cursor positions, remaining rows and block errors.
Cases cover all three statement entry points, nonzero starts, prefilled buffers,
nested/unterminated blocks, empty rows, exact versus prefix-confusable delimiters,
Unicode, NUL and CRLF. Full compiler-output, executable-bootstrap and package
qualification are recorded in the finish plan and
`build/verification/compiler-statement-batches/`.

This optimization does not complete typechecking, default-command migration or
production qualification. The ordinary instruction limit remains unchanged.

All 1,233 differential cases match. The long joined-statement fixture uses 253
reference VM instructions instead of 82,129. That focused counter excludes work
inside the native row scanner; the full native compiler measurement determines
acceptance and is reported separately.

The full native compiler-body workload falls from 112,947,185 to 110,330,043
instructions, saving 2,617,142 (2.32%). It remains 30,330,043 above the ordinary
80-million limit. Entry acceptance remains 138/146 with eight budget failures.
All 274 active compiler tests pass (23 ignored); fresh executable bootstrap
passes 112 checks plus eight retained executions.

All 413 package tests, 434 native message checks and 54 native VM host checks
plus twelve refusals pass. Both native package profiles reproduce 242 artifacts
(29,243,947 bytes each) with ten packaging refusals. Build, benchmarks, security,
editor metadata and six local requests pass. Release audit remains 21/29;
nineteen formatting failures also remain open.
