# Batched validation scope capture

The compiler uses `TokenCursor.takeUntil:` to capture ordinary token rows between
`let`, `lbrace` and `rbrace`. Those structural tokens are still processed by the
existing Objective Oxide declaration and nesting logic. Cursor positions supply
the consumed-token count; TokenBuffer record counts no longer stand in for token
counts when one record holds several rows.

The cursor adapter returns a normalized consecutive row span and stops before an
exact supplied delimiter. It owns no declaration, type, ownership or scope policy.
Native code reuses the existing stop-row scanner and bounded cursor join instead
of copying the entire remaining source. Empty captured rows are retained by
checking position changes rather than string emptiness.

Differential compiler tests compare the former token loop with batched capture:
returned counts, cursor positions and remaining text, captured scope, initializer
tables and cache-reset state. Cases include nonzero starting positions, nested
and repeated locals, checked callback initializers, CRLF, Unicode, NUL, empty rows,
truncated input and compiler reuse. Cursor conformance separately compares source,
bytecode, language-VM and optimized/sanitized native execution against a row-slice
oracle for both `advanceUntil:` and `takeUntil:`.

The 420 capture cases match. A 2,048-row ordinary-token fixture falls from 41,136
reference VM instructions to 157; this metric excludes work inside the host row
scanner and is not a native compiler speedup claim. Historical per-row dispatch,
exhaustion and lazy-capture cost tests reconstruct the unbatched loop to isolate
those optimizations. Their semantic comparisons and performance thresholds stay
in place; the new differential tests cover the production batched path.

The full native compiler-body workload falls from 115,123,920 to 112,947,185
instructions, saving 2,176,735 (1.89%). It remains 32,947,185 above the ordinary
80-million limit; entry acceptance remains 138/146 with the same eight budget
failures. All 273 active compiler tests pass (23 ignored), as do 413 package tests,
434 native message checks and fresh executable bootstrap (112 checks plus eight
retained runs). Four native VM host profiles pass 54 checks and twelve refusals,
including a language-compiled child using the source-owned cursor implementation.
Both native package profiles reproduce 242 artifacts (29,233,432 bytes each) and
pass ten packaging refusal checks. Build, benchmarks, security, editor metadata
and six local requests pass. The release audit remains 21/29, and the same
nineteen formatting failures remain open.

Current qualification results and remaining production gates are recorded in
the finish plan and `build/verification/compiler-scope-batches/`. This change
does not raise instruction limits or migrate the default Rust-backed commands.
