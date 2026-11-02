# Unsupported-call token batches

`OxCompiler.bytecodeUnsupportedTokens:` skips to the next `ident ` token with
the existing cursor prefix operation. The original static-call and field-chain
handlers, their token consumption, and their diagnostic order are unchanged.
No call is admitted by removing a check, and no resource limit is raised.

The frozen former scan and batched scan match on diagnostic text and final cursor
position in 649 cases, including malformed chains, calls through fields, `self`,
Unicode, NUL and CRLF. An irrelevant-token pressure case verifies at least a
tenfold instruction reduction. The complete candidate workload falls from
97,360,171 to 96,843,270 instructions: 516,901 fewer (0.53%), still above the
ordinary 80-million limit.

Adding a similar scan to the function-name collector passed 288 repeated/cache
cases but worsened the combined workload to 96,857,621. That addition is excluded.
Its first native measurement hit the system C compiler timeout under heavy host
load; the retained retry used unchanged limits and completed. This is distinct
from an instruction-budget result.

Exact executable self-reproduction of compiler bytecode and generated C passes.
Current pipeline, package, entry and release qualification results are retained
under `build/verification/compiler-unsupported-batches/` as they complete. This
checkpoint does not establish production readiness or migrate the default CLI.

The wider compiler run has 283 passes and eight deadline failures under heavy
host load. All eight subsequently pass in isolated serial reruns with unchanged
30-second limits (291 active checks; 23 ignored). The local build passes for 242
sources and four models. Fresh pipeline bootstrap passes 112 checks and eight
retained executable runs.

The fresh native cost run initially timed out in the system C compiler; its
isolated retry under unchanged limits matches the pilot at 96,843,270
instructions. Entry acceptance remains 138/146 with the same eight budget
failures. Native message checks pass 434/434, and native hosts pass 92 checks
with 14 refusals. Both native package profiles reproduce 242 artifacts
(30,094,032 bytes), with ten refusal checks. All 413 package tests, benchmarks,
security/editor checks and six local requests pass. Release audit remains
21/29. All four production gates remain open; nothing was installed or deployed.
