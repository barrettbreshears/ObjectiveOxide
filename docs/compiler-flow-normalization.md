# One-sided flow normalization

The flow solver still uses general intersection for branch joins. Uncached
normalization against the declared-name order now uses `normalize:` instead of
checking membership against that same order for every name.

An empty incoming state has an empty intersection. For a CR-free name order,
every nonfinal row returned by TokenCursor necessarily has a terminating LF in
the original order, so right-side membership is already established. The final
row still uses the original membership test: missing final newlines and duplicate
earlier rows retain their exact behavior. Orders containing CR use the general
intersection. Output order, duplicates, memoization and fixed-point updates are
unchanged. The helper returns a state to the existing offer path; it does not
skip node updates or their budget checks. No limits are raised.

Verification: 13 focused flow tests pass, including an independent
fixed-point model, exact resource boundaries and 196 arbitrary-row comparisons.
The same 196 rows agree natively in optimized and address/undefined-sanitized
builds, including CRLF, empty rows, duplicates, NUL, Unicode and missing final LF.
Compiler-source ownership/type checking passes. Compiler/backend bytecode and C
reproduce exactly. Source-bound native cost falls from 144,823,598 to 143,226,062
steps (1,597,536 fewer); the full entry-policy sweep remains 134/142 with the
same eight budget failures.

The compiler suite passes 261 tests. Source-bound bootstrap passes 112 checks
plus eight retained executions. All 411 package tests and 434 native message
checks pass. Both packaging profiles reproduce 238 artifacts / 27,356,938 bytes,
with ten refusal checks. Build, benchmarks, security, editor metadata and six
local server requests pass. Formatting still reports sixteen files. Release
qualification remains open; the workload still exceeds ordinary admission by
63,226,062 steps.

Retained local pipeline: `build/verified-pipeline-ESBHOu`, receipt
`01abdb88a5e84337750a0cbe2a0d5e23217328235dd1448c3b02bc21abf794d2`.
Evidence: `build/verification/compiler-flow-normalization/`. Candidate measurements
agree with the source-bound reports but do not replace them. Default commands
still use Rust. Nothing was installed, deployed or sent to a live provider.

The initial prototype used an unavailable String suffix helper and was replaced
with the supported final-row test. The initial native test driver also needed
the executable-bytecode header rather than the host summary header. Those failed
prototype reports are not qualification evidence for the selected implementation.
