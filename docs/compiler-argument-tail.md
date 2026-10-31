# Final argument traversal

Static and function argument validation still check each expected argument type
in order. After checking the current argument, they obtain the remaining expected
types. If none remain, validation returns without scanning to the next argument
or making a recursive call that would immediately return.

The removed traversal only computed a string that was discarded. It did not
validate syntax or publish compiler state. Final-argument type checking, the
static `Any` rule and first-error priority are unchanged. Earlier arguments still
use the existing nested-delimiter traversal to reach the next argument.

A frozen paired comparison covers 960 cases across both validators: empty and
malformed tails, literals, nested calls/messages, unknown values, CRLF, multiple
expected types, final type errors and an existing diagnostic. A nested final
argument uses 700 VM steps instead of 16,509 with the same result.

The qualified native compiler-body workload falls from 120,572,440 to 119,658,849
instructions, saving 913,591. It remains 39,658,849 over ordinary admission.
All 267 compiler tests pass (23 ignored). Compiler/backend bytecode and C reproduce
exactly; bootstrap passes 112 checks plus eight retained executions. All 411
package tests and 434 native message checks pass. Both native package profiles
reproduce 238 artifacts (27,623,579 bytes each), with ten refusal checks. Build,
benchmarks, security, editor metadata and six local requests pass. Entry acceptance
remains 134/142, release audit remains 21/29 and formatting reports 17 files.
Evidence is retained in `build/verification/compiler-argument-tail/`. All four
production gates remain open.
