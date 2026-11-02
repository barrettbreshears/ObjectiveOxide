# Linked-call discovery scanning

The early linked-call discovery pass skips to identifier rows with the existing
prefix cursor operation. Before consuming each candidate it reads the cursor's
non-consuming predecessor. It no longer visits every ordinary token or keeps a
separate copied predecessor after each row.

The declaration (`fn`) and member-call (`dot`) exclusions are unchanged. Identifier
classification and the following-parenthesis check remain in language code, as do
function/class membership and the `println` exception. Discovery still runs at
the same point in linked checking, so unknown-call diagnostics retain priority
over the subsequent unsupported-code and type/flow passes.

A frozen former-loop reference compares 1,316 raw-token observations, including
cursor position and predecessor, across repeated scanner reuse, blank rows, CRLF,
mixed endings, NUL, Unicode, declaration/member prefixes and truncated calls.
Twenty-seven full linked checks compare diagnostics and scope/name metadata.
The paired padding fixture uses 172,490 reference VM instructions versus 394;
host scanner work is excluded from that focused metric.

The pinned virtual-source pilot includes the candidate compiler in the checked
entry closure. It measured 99,883,181 instructions against the accepted
100,745,470 baseline: 862,289 fewer (0.86%). Final cost must also pass measurement
with the freshly self-reproduced producer. No resource limit or compiler check
was removed or increased.

Evidence is retained in `build/verification/compiler-linked-call-scan/`. All four
[production gates](finish-plan.md) remain the definition of finished.

Final native measurement with the freshly reproduced producer matches the pilot:
99,883,181 instructions, saving 862,289 (0.86%). Generated checker C matches the
pilot byte for byte. The workload remains 19,883,181 above the unchanged ordinary
80-million limit; entry acceptance stays 138/146 with eight budget failures.

All 282 active compiler tests pass (23 ignored), plus 413 package tests and 434
native message checks. Fresh executable bootstrap passes 112 checks plus eight
retained runs with exact bytecode/C reproduction. Build covers 242 sources/four
models. Both native package profiles reproduce 242 artifacts (29,418,477 bytes
each), with ten refusal checks. Benchmarks, security, editor metadata and six local
requests pass. Release audit remains 21/29; formatting reports nineteen files.
Default commands still use Rust. No installation, deployment, persistent image
activation/export or external provider request occurred.
