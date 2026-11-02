# Syntax diagnostic token batches

`OxCompiler.syntaxDiagnostic:` advances over irrelevant token runs with the
existing `TokenCursor.advanceUntil:prefix:` operation. Stops are the seven exact
tokens `fn`, `class`, `protocol`, `msg`, `import`, `var`, and
`unterminated_string`, plus the `unexpected ` prefix. Existing handlers retain
their order and consume declaration headers as before. No syntax check, resource
limit, host operation, or diagnostic is removed.

The frozen former scanner and current scanner agree on diagnostics and final
cursor positions across 883 cases, including malformed headers, prefix
confusables, NUL, Unicode and CRLF. An irrelevant-token pressure case verifies
at least a tenfold reduction in interpreted instructions. The historical
per-token filter test explicitly removes batching to keep its own comparison
independent.

The isolated whole-workload candidate measures 97,360,171 instructions versus
98,729,754 for the unchanged compiler, saving 1,369,583 (1.39%). This remains
above the ordinary 80-million limit. Exact executable compiler self-reproduction
passes for bytecode and generated C. Fresh pipeline, entry, package and release
qualification results are recorded separately; a pilot measurement does not
establish production acceptance.

The fresh self-reproduced pipeline matches the pilot exactly at 97,360,171
instructions. Entry acceptance remains 138/146 with the same eight budget
failures; 434 native message checks pass. The compiler suite has 288 passes and
one historical-filter performance failure, followed by a passing targeted rerun
after isolating that older filter from batching (289 active checks; 23 ignored).
The test repair changes only the reference setup, not the asserted threshold.
All 413 package tests and build pass. Broader release results are retained in
`build/verification/compiler-syntax-batches/`.

Both native package profiles reproduce all 242 artifacts (30,092,217 bytes),
with ten refusal checks. Native hosts pass 92 checks and 14 refusals. Benchmarks
pass on retry under the unchanged deadline after a deadline failure during
concurrent qualification; security, editor metadata and six local requests pass.
Release audit remains 21/29. No installation, deployment or live-provider call
occurred; all four production gates remain open.
