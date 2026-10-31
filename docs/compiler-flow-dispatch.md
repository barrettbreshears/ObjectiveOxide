# Flow dispatch and update refusals

Both flow solvers now dispatch terminal, unconditional-jump and fall-through
operations through mutually exclusive branches. Conditional jumps still offer
their target before fall-through. This removes repeated pure predicates without
changing scheduling, states or the 4,096-instruction/16,384-update limits.

The update helpers publish the `seen` marker only after an update passes the
budget check. Previously an over-budget offer could mark a new node seen without
storing its state. A following offer to that node could fail with a JSON field
error instead of the flow-budget diagnostic. The bitset solver also returns a
failed initial offer's diagnostic before reading the queue or inspecting nodes.
Repeated refused offers leave the marker false and the state absent.

The budget regression was reproduced before the fix. Tests cover both state
representations, repeat offers, failed initial bitset admission and a conditional
jump whose target is also fall-through. Native optimized/sanitizer verification
checks the same diagnostic and state invariants. A former-dispatch reference
compares 480 full graph traces across both solvers, malformed names, unreachable
reads, loops, labels and missing targets. The historical String-index reference
models the idempotent marker write, retaining its uniqueness assertion.

Before promotion, the [virtual snapshot diagnostic](compiler-candidate-profiling.md)
measured a pure dispatch prototype at 100,725,747 instructions against 101,087,702
for an unchanged snapshot, including each compiler's own analysis cost. The
unchanged snapshot reproduced the accepted generated C exactly. This prototype
measurement does not include the subsequent budget fix; final production-source
cost is measured separately after self-reproduction and pipeline verification.

The final source, including budget hardening, measures 100,745,470 instructions:
342,232 fewer than the accepted 101,087,702 baseline (0.34%). It remains 20,745,470
above the unchanged ordinary 80-million limit. Entry acceptance remains 138/146,
with the same eight budget failures. Candidate profiling is not substituted for
this final measurement with the freshly reproduced producer.

Verification passes 281 active compiler tests (a 280-test suite plus the native
budget test; 23 ignored), nine snapshot/cost-profile tests, 413 package tests and
434 native message checks. Fresh executable bootstrap passes 112 checks plus
eight retained runs. Build covers 242 sources/four models; both native package
profiles reproduce 242 artifacts (29,418,117 bytes each), with ten refusal checks.
Benchmarks, security, editor metadata and six local server requests pass.
Release audit remains 21/29 with eight failures; formatting reports nineteen
files. Default commands still use Rust. No installation, deployment, persistent
image activation/export or external provider call occurred.

Evidence is retained in `build/verification/compiler-flow-dispatch/`. All four
[production gates](finish-plan.md) remain the definition of finished.
