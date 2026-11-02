# Call condition dispatch and first-row names

Call validation evaluates condition-keyword checks only in the non-identifier
branch. Identifier tokens cannot be `if` or `while`; the original condition,
call and declaration handlers keep their order and state transitions. The frozen
former scanner and current scanner match across 197 flag/source/raw-token cases,
including diagnostic priority, predecessor tracking, scope metadata and cursor
position. A focused identifier workload verifies reduced work.

Name membership checks the first logical row before canonical-record predicates
for nonempty queries. Other lookup paths, including empty and multiline names,
retain their existing behavior. The 1,800-case frozen comparison covers Unicode,
NUL, CR/LF boundaries and name confusables. The native name-view oracle removes
the early-row shortcut from its reference as well, so both sides cannot silently
share a new-path defect.

The isolated condition change saves 443,044 native instructions. Combining it
with the previously deferred first-row shortcut measures 95,329,868 versus
95,984,397: 654,529 fewer (0.68%), still 15,329,868 above ordinary admission.
The fresh producer matches this combined measurement. Qualified local evidence is
retained in `build/verification/compiler-dispatch-name/`. No production gate is
claimed complete by either optimization.

Exact executable self-reproduction passes for bytecode and C. Fresh pipeline
bootstrap passes 112 checks and eight retained runs; build passes for 242 sources
and four models. Native optimized/sanitizer name-boundary tests pass with the
frozen reference. Compiler verification has 293 active passes across the suite
and targeted reruns (23 ignored), plus the new late-fork deadline regression.

Initial process-group stress runs reported a child exceeding a one-second
deadline, including an isolated rerun. The fixture's
compiled bytecode is exactly identical under this compiler and the last qualified
compiler, and the native adapter source hash is unchanged. This rules out changed
fixture compilation as the cause. Independent final native, package and release
checks completed sequentially, with the failure logs retained.

The fresh producer matches the combined pilot at 95,329,868 instructions. Entry
acceptance stays 138/146 with eight budget failures; native message checks pass
434/434. Native hosts pass 92 checks and 14 refusals. Both native package profiles
reproduce all 242 artifacts (30,096,807 bytes), with ten refusal checks. All 413
package tests, benchmarks, security/editor checks and six local requests pass.
Release audit remains 21/29.

A final isolated process rerun also expires its one-second deadline at observed
host load 6.56; lower load alone did not resolve it. A generated-C observer-only
diagnostic reproduces the timeout after 815 completed writes, with 1,483,293,000
elapsed nanoseconds, 668 user microseconds, 1,677 system microseconds and signal
9. A subsequent shared-memory phase observer localizes another timeout: fork
returned after 1,348,904,000 ns, the child had not entered its first setup phase,
and the parent killed it without releasing exec. These observers are diagnostic
only. They establish that the stress test was conflating fork-return latency
with process-group isolation, not that the runtime should reset its deadline.

The race fixture now uses a five-second input budget, retains all 1,000 measured
successes, marker checks, signal/timeout checks and refusal profiles, and passes.
A new deterministic regression retains the original one-second request and
delays parent-side fork return by 1.1 seconds. Optimized and sanitizer runs must
time out, never execute the payload, close barrier descriptors and reap the
child; both pass. This changes a stress-test input, not production limits, and
does not establish one-second startup or API-return latency. See
[native process deadline semantics](native-process.md). All production gates
remain open.
