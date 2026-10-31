# Time-provider fault verification

The scoped time/random adapter's failure boundary is exercised directly in
source execution, reference bytecode and native optimized/sanitizer builds.

| Injected fault | Required behavior |
| --- | --- |
| Clock callback writes a String | Fatal typed-result refusal; no child output |
| Identifier callback writes a Number | Fatal typed-result refusal; no child output |
| Callback has one argument instead of two | Signature refusal before its body runs |
| Callback takes readonly rather than mutable JSON | Signature refusal before its body runs |
| Callback returns Number rather than Unit | Signature refusal before its body runs |
| Callback expects String rather than JSON context | Signature refusal before its body runs |
| A denied call has a misconfigured callback | Recoverable child denial; callback is not invoked |

Signature cases contain an output canary; no canary may appear. Result-kind
cases leave stdout empty. Source errors retain Fatal classification, reference
bytecode returns an error, and native executables exit with status 1. The two
reference tests cover the existing 33-observation grant/recovery harness and
these seven cases in both execution modes. Native verification retains the
eight normal profiles/208 observations and adds 14 contract checks, including
12 contract refusals; combined with OS-grant refusals the total is 24.

These tests establish fail-closed behavior for trusted-provider mistakes.
Missing result values remain the separate recoverable child error tested by
the original harness. They do not change the runtime implementation, provider
authority, limits or default CLI integration. Full production qualification
still requires all gates in `finish-plan.md`.

Both reference tests pass. The current 413 package tests pass and release audit
remains 21/29. The prior 240-artifact package reproduction and compiler proof are
reused only after checking their source bindings against the unchanged
implementation. No fresh package reproduction or compiler bootstrap is claimed
for this test-only change. Reports and snapshots are retained in
`build/verification/scalar-time-provider-faults/`.
