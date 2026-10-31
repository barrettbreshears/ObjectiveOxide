# Shared call and condition validation

Normal compilation and linked checking collect condition diagnostics during the
existing call-validation walk. The standalone condition checker remains available
with its previous behavior. Production callers opt in explicitly and clear the
opt-in flag before validating return types.

Diagnostic priority remains: an existing error, static-call errors, function-call
errors, return-type errors, then condition errors. The shared walker saves a
condition diagnostic separately from call diagnostics. The caller publishes it
only after return-type validation and only if no higher-priority error exists.
All checks still run; the change does not accept an invalid condition merely
because another validation phase runs first.

A separate cursor reads condition lookahead without consuming the main call
cursor. It uses the existing constructor; it never aliases and moves the main
cursor and requires no new provider operation. Conditions share the declaration
scope capture already used by call validation. The final scope capture behavior
is retained for declarations that did not otherwise require scope materialization.

The frozen former call walker and standalone condition checker form an independent
oracle. 202 full linked comparisons cover conditions, nested scopes, call and
return diagnostic priority, invalid arguments and malformed syntax. The focused
test checks compiler-source ownership before constructing its VM. Paired full
compilation emits identical bytecode under the ordinary 50M-step/30-second limits:

| Current input | Former separate walks | Shared walk |
| --- | ---: | ---: |
| compiler/ooxc.oox | 37,302,634 | 35,477,595 |
| oox-staged-compiler.oox | 48,011,820 | 45,905,644 |

Source-bound native compiler-body cost is 144,823,598, down 238,022 from the
145,061,620-step checkpoint. Entry acceptance remains 134/142 with the same eight
budget failures. The workload is still 64,823,598 above ordinary admission.
Compiler/backend bytecode and C reproduce exactly. The broader compiler suite
passes 259 tests; bootstrap passes 112 checks plus eight retained executions.
All 411 package tests and 434 native message checks pass. Both packaging profiles
reproduce 238 artifacts / 27,336,133 bytes, with ten refusal checks. Build,
benchmarks, security, editor metadata and six local server requests pass.
Formatting still reports sixteen files. Release qualification remains open.

Retained local pipeline: `build/verified-pipeline-iz1s9K`, receipt
`6d403b62b2e4b6d1b7a5faa8c4f807263c44145f6fe04916b2f125025821e67e`.
Evidence and snapshots: `build/verification/compiler-condition-fusion/`.
The preceding candidate-only reports agree with source-bound measurements but
are not substituted for them. No installation, deployment or live-provider call
was performed, and default commands still use Rust.

Two discarded prototypes are archived separately: v1 aliased a cursor and failed
ownership checking; v2 attempted an unsupported cursor reset. Their results are
not qualification evidence for the selected constructor-based implementation.

Legacy optimization tests retain diagnostic/state comparisons. Tool-guard cost
is now isolated within the same traversal version, alongside fault injection on
the current implementation. The cursor-position regression requires at least
250,000 saved instructions instead of a percentage diluted by independent work
added equally to both variants. Scope test anchors cover the added shared sites.
The older combined-call production oracle includes the standalone condition pass
and was explicitly executed under ordinary budgets with identical output.
No instruction, String, arena, cursor or JSON limit is increased.
