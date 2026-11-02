# Projected local-flow operands

Local-flow analysis now parses an instruction's operand after deciding whether
that instruction belongs in the projected graph. The original instruction count
and 4,096-row guard still run for every input row. Unprojected graphs retain all
instructions and therefore parse the same operands as before. Operation parsing,
label collection, graph scheduling, diagnostics and limits remain unchanged.

The frozen former ordering and candidate agree on 142 comparisons of diagnostics
and stored operations, operands, labels, states, reachability, counts and errors.
Cases include Unicode/whitespace, malformed instructions, duplicate/missing
labels, unreachable reads, repeated reuse and 4,096/4,097-row bounds. A 4,096-row
discarded-send workload falls from 512,123 to 278,651 reference-VM instructions.

The virtual whole-compiler pilot measures 98,711,232 instructions versus the
99,061,418 accepted checkpoint. A separate empty-name-set shortcut regressed to
99,210,306 and was rejected. Pilot results are diagnostic evidence, not proof of
self-reproduction, complete typechecking, native application execution or
production readiness. Final evidence belongs in
`build/verification/compiler-projected-operands/`.

All four [production gates](finish-plan.md) remain required.

The fresh self-reproduced producer matches the pilot at 98,711,232 instructions:
350,186 fewer (0.35%), still 18,711,232 above the ordinary limit. Entry acceptance
remains 138/146. All 286 active compiler tests pass (23 ignored), as do 413 package
tests, build, benchmarks, security/editor checks and six local server requests.
Fresh bootstrap passes 112 checks and eight retained executable runs with exact
bytecode/C reproduction.

Final native verification passes 434 message checks. Optimized and sanitizer
package profiles reproduce all 242 artifacts (29,505,047 bytes), with ten refusal
checks. Final report input digests match current sources. Release audit remains
21/29: six stale metadata fields, runtime boundary evidence and installation
consistency fail. Formatting retains nineteen existing failures. No installation,
image activation/export, external provider calls or deployment occurred.
