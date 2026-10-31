# Message checker cursor scanning

The message checker uses the existing cursor adapter to skip rows that cannot
change its state. The outer walk stops at class, protocol and message declarations.
The body walk stops at identifiers, signature markers, braces, bindings, returns,
conditions and message expressions. Objective Oxide still performs all signature,
scope, assignment, expression and diagnostic work.

A positive skipped span updates the predecessor from `cursor.previous`. A zero
span preserves the predecessor recorded by the language loop: helper methods may
have consumed expression rows without changing that loop's predecessor. This
distinction preserves member-assignment behavior after dots and signature parsing.

The refresh differential test retains the former row-by-row walks in its
reference checker. It compares diagnostics and local type state across nested
scopes, shadowing, assignments, messages and repeated compiler/checker reuse.
Native message smoke checks exercise the generated implementation separately.

The full native compiler-body workload drops from 108,106,192 to 107,200,956
instructions, saving 905,236 (0.84%). The ordinary limit stays at 80 million.
Entry acceptance remains 138/146 with eight budget failures. The reference
comparison passes 538 cases; its focused instruction metric excludes host scanner
work and is not used as the end-to-end performance claim.

Verification: 276 active compiler tests pass (23 ignored), 413 package tests,
434 native message checks, the 242-source/four-model build, benchmarks, security,
editor metadata and six local server requests pass. Optimized and sanitizer native
package runs reproduce 242 artifacts (29,398,007 bytes each), with ten refusal
checks. The existing source-verified producer is reused; no new executable
bootstrap is claimed because its compiler/backend sources did not change.
Release audit remains 21/29, with eight release metadata/runtime-boundary/install
consistency failures. Formatting still reports nineteen files. No installation,
deployment, image activation/export or external provider calls were performed.

This optimization does not complete native typechecking, remove the default Rust
host, or qualify a production release. The four gates in [the finish plan](finish-plan.md)
remain the acceptance criteria. Evidence for this checkpoint is stored in
`build/verification/compiler-message-prefix-scan/` when verification completes.
