# Cursor-based declaration body skipping

The string-based declaration skipper uses a TokenCursor for LF-only token text.
It advances directly to brace rows while Objective Oxide maintains nesting and
the existing `skipDepth` behavior. The cursor suffix is written back once at the
end. Native suffix extraction uses views; the gain comes from fewer per-row
operations and field updates.

Exact raw cursor text is part of this helper's contract. Inputs containing CR
retain the former string loop. For LF-only input, the existing Bytes operations
inspect the final byte once; a trailing LF is restored to a nonempty remaining
cursor, including a remaining empty row. EOF still produces an empty cursor and
zero depth. No host operation, grant or instruction limit is added.

A frozen former-loop oracle compares return values, raw cursor suffix, depth and
retained diagnostic state on reused compiler objects. Cases include empty and
truncated input, nesting, confusable delimiter text, Unicode, NUL, CR/CRLF and
multiple trailing newlines. Full compiler/bootstrap/package qualification and
native workload measurements are recorded in the finish plan and
`build/verification/compiler-declaration-batches/`.

This is a compiler optimization checkpoint, not production acceptance or default
command migration.

All 354 raw-state comparisons match. The long fixture uses 92 reference VM
instructions instead of 127,022. This counter excludes the host cursor scanner;
it does not represent the full native compiler saving.

The native raw-state smoke compiles a driver with the language compiler and
executes the same 354 cases in optimized and sanitizer builds: 708 comparisons
against an independent raw-line oracle. It reuses the compiler object across
cases and checks exact suffix, depth and retained diagnostics, including CR after
NUL. Run `node scripts/native-declaration-skip-smoke.mjs --local-build DIRECTORY
RECEIPT_SHA256` against source-verified pipeline executables.

The full native compiler-body workload falls from 110,330,043 to 109,561,442
instructions, saving 768,601 (0.70%). It remains 29,561,442 above the ordinary
80-million limit. Entry acceptance is still 138/146 with eight budget failures.
All 275 active compiler tests pass (23 ignored), along with 413 package tests,
434 native message checks and fresh executable bootstrap (112 checks plus eight
retained runs).

Four native VM host profiles pass 54 checks and twelve refusals. Both native
package profiles reproduce 242 artifacts (29,275,522 bytes each) with ten
packaging refusals. Build, benchmarks, security, editor metadata and six local
requests pass. The release audit stays 21/29; nineteen formatting failures also
remain open.
