# Entry token spans

Entry source merging captures normalized token spans through the existing
`TokenCursor.takeUntil:` adapter, stopping before each exact `import` row. The
language implementation still consumes the import and its two following rows,
including truncated imports. Each nonempty span contributes one buffer element;
the public total counts original token rows, including empty ones, using cursor
position differences. Ordinary appends and captured spans may be mixed.

This reduces temporary buffer elements without changing the buffer's element
limit or the package source/token byte limits. Each captured span is bounded by
the existing cursor/string limits. Empty spans are distinguished from one empty
row through the number of rows consumed. Joining preserves exact normalized
output, including CRLF normalization and an unpaired final carriage return.

The frozen per-row reference verifies empty and truncated inputs, import-like
identifiers, embedded NUL, Unicode, CRLF and final CR. It also compares a 32,769-row
span crossing the old flush boundary, mixed with ordinary appends, imports and
empty rows. The focused 4,096-row VM fixture drops from 180,238 instructions to
57; host scanner work is excluded from that metric.

The full native compiler-body run drops from 107,200,956 to 101,619,493 instructions,
saving 5,581,463 (5.21%). It remains 21,619,493 above the unchanged 80-million limit.
Entry acceptance stays 138/146, with the same eight budget failures. This is
partial entry policy, not full native typechecking or production acceptance.

Source-bound results are retained in
`build/verification/compiler-entry-token-spans/`. The existing source-verified
producer is reused; no fresh bootstrap is claimed. The compiler/backend source
closure is unchanged. All four [production gates](finish-plan.md) remain open.

Verification passes the focused former-loop test, all 276 active compiler tests
(23 ignored), 413 package tests, build (242 sources/four models), benchmarks,
security, editor metadata and six local server requests. Optimized and sanitizer
native package runs reproduce 242 artifacts (29,398,542 bytes each), with ten
refusal checks. Release audit remains 21/29: six release metadata failures,
runtime-boundary evidence and installation consistency remain unresolved.
Formatting reports nineteen files. No installation, deployment, persistent image
activation/export or external provider request occurred.
