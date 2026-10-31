# Keyed arity-cache presence

Arity memoization tests the existing result map for membership instead of scanning
the parallel newline-separated key inventory. The language implementation still
checks that the stored source records equal the queried records before reusing a
result. Missing results, changed record snapshots and malformed keys still take
the existing lookup path. Cached misses remain distinguishable from absent keys
because stored results retain the `memo` framing prefix.

Both maps and the inventory are reset together by compiler initialization and
bytecode compilation. Every normal insertion stores the source, framed result and
inventory key. The inventory remains available with unchanged bookkeeping; it is
no longer searched to establish memo presence. These are compiler-managed cache
fields, not an interface for independently mutating cache indexes.

A frozen former-membership reference compares returned values and all three
cache fields across 252 observations: repeated compiler reuse, changed and empty
records, duplicates, missing/empty selectors, Unicode, NUL and newline/CR keys.
Both the comparison and the existing arity snapshot regression pass. The paired
VM test uses 21,209 reference and 18,834 candidate instructions; full native work
is measured separately.

The full native compiler-body workload falls from 101,619,493 to 101,594,547
instructions, saving 24,946 (0.025%). This is a small reduction: the workload
remains 21,594,547 above the unchanged ordinary 80-million limit. Entry acceptance
remains 138/146, with eight budget failures. The much larger membership cost in
the profile comes from other name/state lookups; this cache was not its main cause.

Compiler source changed, so exact bytecode/C self-reproduction and a fresh
executable pipeline are required for this checkpoint. Evidence is retained in
`build/verification/compiler-arity-keyed-presence/`. This change alone does not
complete the [four production gates](finish-plan.md).

Verification passes 277 active compiler tests (23 ignored), 413 package tests,
434 native message checks, the 242-source/four-model build, benchmarks, security,
editor metadata and six local server requests. The fresh executable pipeline
passes 112 checks plus eight retained runs, with exact bytecode/C reproduction.
Both native package profiles reproduce 242 artifacts (29,397,987 bytes each),
with ten refusal checks. Release audit remains 21/29; formatting still reports
nineteen files. Default commands still use Rust. No installation, deployment,
persistent image activation/export or external provider call occurred.
