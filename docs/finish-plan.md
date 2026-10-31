# Finish plan: production requires zero Rust

This is the current execution plan. The user confirmed that keeping Rust for the
first production release is not acceptable. Earlier chronological checkpoints
are evidence/history, not the work queue. No new product or language features
are in scope unless needed to satisfy an existing contract below.

## Definition of finished

The normal compiler, application runtime, server, package commands and supported
providers execute without Rust binaries/libraries performing language or product
semantics. Application/runtime policy is owned by Objective Oxide; remaining
native adapters have documented OS/provider boundaries. Current-source Linux and
macOS clean-host, security, failure/recovery, upgrade/rollback and release checks
pass. A compiler-only executable or opt-in image is not this deliverable.

## Critical path and exit criteria

| Gate | Deliverable | Exit evidence | Current state |
| --- | --- | --- | --- |
| 1. Finish the compiler | A self-reproducing compiler with complete required semantics that can compile/check the real package within existing limits | Exact executable bootstrap; 146/146 entry checks without failures; compiler semantic/ownership/diagnostic conformance; all required application artifacts actually lower and execute | Executable bootstrap passes locally. Entry acceptance is 138/146 with 8 budget failures. Existing entry checks are partial policy, not complete typechecking. Bytecode parity alone does not prove native execution. |
| 2. Finish runtime and providers | Objective Oxide implementations of existing runtime/application contracts, with narrow audited native adapters | Operation-by-operation source/reference/native conformance, refusal/recovery/cancellation/resource tests; no Rust fallback; current Linux/macOS evidence | Incomplete. Native Config.set, language-VM Config/Secret dispatch and explicitly granted Clock.now/Id.new now work. Standalone configured/system VM hosts execute natively with independent child and OS grants. Default CLI provider/private-broker integration and platform/profile evidence remain open, as do other ABI families. |
| 3. Make zero-Rust the normal product | Default build/run/test/serve and package/configuration/model/job/media/cluster lifecycles use the verified implementation | Normal commands on an isolated host without the Rust engine; complete package harness execution; assets/configuration/capabilities preserved; tampering fails closed | Default `bin/oox` still uses Rust. Compiler-only opt-in execution is implemented. |
| 4. Qualify the release | Reproducible supported-platform bundles with verified operations and recovery | Current-source clean-host installation, service/load/soak and fault tests; upgrade/rollback; provenance/SBOM; all release audit checks pass | Release audit is 21/29. Six stale metadata fields, runtime-boundary evidence and installation consistency fail. Platform/operational qualification is incomplete. |

These are four delivery gates, not four small tasks. All must pass. Clearing the
eight audit failures does not by itself complete the migration.

## Current compiler checkpoint: flow dispatch and update refusals

Flow dispatch removes redundant pure predicates while preserving target-before-
fall-through scheduling. More importantly, over-budget updates now leave the
visited marker false and the state absent; repeated offers cannot read a state
that was never stored. Failed initial bitset admission returns its budget
diagnostic. The 16,384-update and 4,096-instruction limits are unchanged.

All 480 former-dispatch graph traces match. The reproduced budget-refusal defect
is fixed in both state representations and verified in optimized/sanitizer native
execution. Full compiler-body work falls from 101,087,702 to 100,745,470 instructions,
saving 342,232 (0.34%). It remains 20,745,470 above the ordinary limit; entry
acceptance stays 138/146 with eight budget failures. See
[flow dispatch](compiler-flow-dispatch.md) and
`build/verification/compiler-flow-dispatch/`. All four gates remain open.

A [pinned virtual-source profiling mode](compiler-candidate-profiling.md) now tests
candidates, including their own analysis cost, before seed regeneration. It keeps
the physical producer closure pinned and does not claim candidate self-reproduction.

Verification passes 281 active compiler checks (280 in the full suite plus the
new native refusal regression; 23 ignored), nine snapshot/profile tests, 413
package tests and 434 native message checks. Fresh bootstrap passes 112 checks
plus eight retained runs. Both native package profiles reproduce 242 artifacts
with ten refusal checks. Build, benchmarks, security, editor metadata and six
local requests pass. Release audit remains 21/29; formatting reports nineteen files.

## Previous compiler checkpoint: name lookup wrappers

Caller profiling attributes 44,814 membership calls to declaration lookup and
9,465 to instruction-name lookup. Those wrappers now execute the same boundary
comparison directly. All 504 comparisons match the former implementation,
including its distinct multiline-query behavior and fallback rules. Full native
compiler-body work drops from 101,160,941 to 101,087,702 instructions, saving only
73,239 (0.07%): wrapper removal alone is insufficient. The workload remains
21,087,702 above the unchanged ordinary limit; entry acceptance stays 138/146 with
eight budget failures. See [name wrappers](compiler-name-wrapper-scan.md) and
`build/verification/compiler-name-wrapper-scan/`. All four gates remain open.

All 278 active compiler tests, 413 package tests and 434 native message checks pass.
The extended 504-case wrapper test passes. Fresh pipeline bootstrap passes 112
checks plus eight retained runs with exact bytecode/C reproduction. Both native
package profiles reproduce 242 artifacts with ten refusal checks. Build,
benchmarks, security, editor metadata and six local requests pass. Release audit
remains 21/29; formatting reports nineteen files.

## Previous compiler checkpoint: flow operation scanning

The later [straight-line flow experiment](compiler-linear-flow.md) was rejected:
although its focused fixture improved 55%, full native compiler-body work increased
by 545,970 instructions. The accepted compiler and seed were restored byte for byte.
Further flow work must address branch-heavy frames. This experiment does not
change the accepted instruction count or completion status.

The flow graph builder scans ordinary ASCII operation names directly through the
existing source cursor, retaining the former parser for empty spans and Unicode
or nonprintable continuations. All 264 former-parser/projection comparisons match
graph state, diagnostics and limits. Full native compiler-body work drops from
101,594,547 to 101,160,941 instructions, saving 433,606 (0.43%). It remains
21,160,941 above the unchanged ordinary limit. Entry acceptance stays 138/146
with eight budget failures. See [flow scanning](compiler-flow-operation-scan.md)
and `build/verification/compiler-flow-operation-scan/`. All four gates remain open.

All 277 active compiler tests, 413 package tests and 434 native message checks pass.
Fresh pipeline bootstrap passes 112 checks plus eight retained runs with exact
bytecode/C reproduction. Both native package profiles reproduce 242 artifacts
with ten refusal checks. Build, benchmarks, security, editor metadata and six local
requests pass. Release audit remains 21/29; formatting reports nineteen files.

## Previous compiler checkpoint: keyed arity-cache presence

Arity memo membership uses the existing result map while retaining source-snapshot
checks and key-inventory bookkeeping. All 252 comparisons against former behavior
match returned values and cache state. Full native compiler-body work drops from
101,619,493 to 101,594,547 instructions, saving 24,946 (0.025%). This modest change
does not resolve the main remaining name/state lookup costs. Work remains
21,594,547 above the ordinary limit; entry acceptance stays 138/146 with eight
budget failures. See [keyed arity presence](compiler-arity-keyed-presence.md) and
`build/verification/compiler-arity-keyed-presence/`. All four gates remain open.

All 277 active compiler tests, 413 package tests and 434 native message checks pass.
Fresh pipeline bootstrap passes 112 checks plus eight retained runs with exact
bytecode/C reproduction. Both native package profiles reproduce 242 artifacts
with ten refusal checks. Build, benchmarks, security, editor metadata and six local
requests pass. Release audit remains 21/29; formatting reports nineteen files.

## Previous compiler checkpoint: entry token spans

Entry source merging now captures normalized spans between imports instead of
appending every token separately. Import filtering, exact joined rows and token
counts match the frozen per-row reference, including a 32,769-row boundary case.
Full native compiler-body work drops from 107,200,956 to 101,619,493 instructions:
5,581,463 fewer (5.21%). It remains 21,619,493 above the unchanged ordinary limit.
Entry acceptance stays 138/146 with eight budget failures. See
[entry spans](compiler-entry-token-spans.md); source-bound evidence is retained in
`build/verification/compiler-entry-token-spans/`. All four gates remain open.

The focused former-loop test, 276 active compiler tests and 413 package tests pass.
Both native package profiles reproduce 242 artifacts, with ten refusal checks.
Build, benchmarks, security, editor metadata and six local requests pass. Release
audit remains 21/29; formatting reports nineteen files. No deployment occurred.

## Previous compiler checkpoint: message checker scanning

Message return/type checking skips irrelevant rows through the existing cursor
adapter, preserving predecessor state when helpers consume expression rows.
The former-loop reference passes 538 diagnostic/local-state comparisons across
nested scopes and repeated object reuse. Full native compiler-body work falls
from 108,106,192 to 107,200,956 instructions: 905,236 fewer (0.84%). It remains
27,200,956 above the ordinary 80-million limit. Entry acceptance remains 138/146;
the same eight entries exceed budget. All four production gates remain open.
See [message scanning](compiler-message-prefix-scan.md); evidence is retained in
`build/verification/compiler-message-prefix-scan/`.

All 276 active compiler and 413 package tests pass. Native message checks pass
434 cases. Both native package profiles reproduce 242 artifacts with ten refusal
checks. Build, benchmarks, security, editor metadata and six local requests pass.
Release audit remains 21/29; formatting reports nineteen files. This checkpoint
reuses the source-verified producer and does not claim a fresh bootstrap.

## Previous compiler checkpoint: prefix-aware call validation

Call validation skips rows outside declarations, conditions and identifier tokens
through a prefix-aware cursor operation. A non-consuming predecessor query keeps
the exact prior token needed by free/member-call checks. Language code still owns
scope capture, signature checks and diagnostic ordering. All 197 former-loop
comparisons pass across mode/predecessor combinations. New cursor conformance
covers 160 fixtures across source, bytecode, language VM and native execution;
the existing 128 stop/capture fixtures also pass. Invalid bytecode arguments and
arities preserve cursor state. See [call scanning](compiler-call-prefix-scan.md).

Full native compiler-body work falls from 109,561,442 to 108,106,192 instructions,
saving 1,455,250 (1.33%). It remains 28,106,192 above the ordinary 80-million limit.
Entry acceptance stays 138/146 with the same eight budget failures. No instruction
limit was raised and no compiler check was removed.

All 276 active compiler tests pass (23 ignored), plus 413 package tests, 434 native
message checks and 58 native VM host checks with twelve refusals. Fresh executable
bootstrap passes 112 checks plus eight retained runs with exact bytecode/C
reproduction. Native raw-suffix verification passes 708 optimized/sanitizer
comparisons. Build covers 242 sources/four models; both native package profiles
reproduce 242 artifacts (29,396,687 bytes each) with ten refusal checks.
Benchmarks, security, editor metadata and six local requests pass. Formatting
still reports nineteen files. Final release audit remains 21/29: six stale release
metadata fields, runtime-boundary evidence and installation consistency remain open.

Evidence: `build/verification/compiler-call-prefix-scan/`. Full typechecking and
default-command migration remain incomplete; all four production gates stay open.
No installation, deployment, persistent image export or external provider request
occurred.

## Previous compiler checkpoint: declaration cursor fast path

The string-based declaration skipper scans LF-only input through the existing
cursor adapter and updates its raw suffix once. The former loop remains for CR
input; a trailing LF is restored when needed, including remaining empty rows.
All 354 differential raw-state cases match. A language-compiled native driver
passes 708 optimized/sanitizer comparisons against an independent raw-line
oracle, reusing the compiler object. See
[declaration skipping](compiler-declaration-batches.md).

Full native compiler-body work falls from 110,330,043 to 109,561,442 instructions,
a modest saving of 768,601 (0.70%). It remains 29,561,442 over the ordinary
80-million limit. Entry acceptance stays 138/146 with the same eight budget
failures. No instruction limit or compiler check was removed.

All 275 active compiler tests pass (23 ignored), plus 413 package tests, 434 native
message checks and 54 native VM host checks with twelve refusals. Fresh executable
bootstrap passes 112 checks plus eight retained runs with exact bytecode/C
reproduction. Build covers 242 sources/four models. Both native package profiles
reproduce 242 artifacts (29,275,522 bytes each) with ten refusal checks.
Benchmarks, security, editor metadata and six local requests pass. Formatting
still reports nineteen files. Final release audit remains 21/29: six stale
release metadata fields, runtime-boundary evidence and installation consistency
remain open.

Evidence: `build/verification/compiler-declaration-batches/`. Full typechecking
and default-command migration remain incomplete; all four production gates stay
open. No installation, deployment, persistent image export or external provider
request occurred.

## Previous compiler checkpoint: batched statement capture

Block and semicolon statement scanners batch ordinary rows through the verified
cursor capture operation. Nesting, terminator consumption, `if`/`else` attachment
and diagnostics remain in Objective Oxide. All 1,233 differential cases preserve
joined statement text, cursor position/tail and block errors, including prefilled
buffers and malformed input. Scratch buffer record layout changes; its compiler
consumers use joined text and emptiness. See
[statement batching](compiler-statement-batches.md).

Full native compiler-body work falls from 112,947,185 to 110,330,043 instructions,
saving 2,617,142 (2.32%). It remains 30,330,043 above the ordinary 80-million limit.
Acceptance is still 138/146 with the same eight budget failures. No limit was
raised and no check was removed; full typechecking remains incomplete.

All 274 active compiler tests pass (23 ignored), along with 413 package tests,
434 native message checks and 54 native VM host checks plus twelve refusals.
Fresh executable bootstrap passes 112 checks plus eight retained executions,
with exact bytecode/C reproduction. Build covers 242 sources/four models; both
native package profiles reproduce 242 artifacts (29,243,947 bytes each) with ten
refusal checks. Benchmarks, security, editor metadata and six local requests pass.
Formatting still reports nineteen files. Release audit remains 21/29: six stale
release metadata fields, runtime-boundary evidence and installation consistency
remain open.

Evidence: `build/verification/compiler-statement-batches/`. Default commands
still use Rust and all four production gates remain open. No installation,
deployment, persistent image export or external provider request occurred.

## Previous compiler checkpoint: batched validation scopes

Validation scope capture batches ordinary token rows through the mechanical
`TokenCursor.takeUntil:` adapter. Declaration, initializer and nesting policy
remain in Objective Oxide. Consumed counts use cursor positions, preserving
empty rows, nonzero starting positions and truncated-input behavior. All 420
differential capture cases and 128 cursor conformance fixtures pass. Historical
per-row performance tests isolate their former token loop; production batching
has its own complete capture/cursor/state comparison. See
[scope batching](compiler-scope-batches.md).

The full native compiler-body workload falls from 115,123,920 to 112,947,185
instructions, saving 2,176,735 (1.89%). It remains 32,947,185 above the ordinary
80-million limit. Entry acceptance is still 138/146 with the same eight budget
failures. No instruction limit was raised and no compiler check was removed.

All 273 active compiler tests pass (23 ignored), along with 413 package tests
and 434 native message checks. Fresh compiler/backend bytecode and C reproduce
exactly; executable bootstrap passes 112 checks plus eight retained executions.
Four native VM host profiles pass 54 checks and twelve refusals, including a
language-compiled cursor child executed by the native language VM. Build passes
for 242 sources/four models. Benchmarks, security, editor metadata and six local
requests pass; formatting still reports the same nineteen files.
Both native package profiles reproduce 242 artifacts (29,233,432 bytes each)
with ten refusal checks. The final release audit remains 21/29: six stale release
metadata fields, runtime-boundary evidence and installation consistency still
fail. These failures remain production gates.

Evidence: `build/verification/compiler-scope-batches/`. Default commands still
use Rust, full typechecking remains incomplete, and all four production gates
remain open. No installation, deployment, persistent image export or external
provider request occurred.

## Previous compiler checkpoint: local-flow projection membership

The compact local-flow parser uses exact framed membership for its fixed retained
operation set and constructs graph keys only for retained instructions. The
original-instruction counter and all existing limits remain in place. All 174
differential cases preserve complete graph state and diagnostics. The focused
projected fixture falls from 434,299 to 368,763 VM instructions (15.1%). See
[optimization contract](compiler-flow-projection-membership.md).

The full native compiler-body workload falls from 115,502,306 to 115,123,920
instructions: a modest saving of 378,386 (0.33%). It remains 35,123,920 over the
ordinary 80-million limit. Entry acceptance stays 138/146 with the same eight
budget failures. This does not close compiler admission or full typechecking.

All 272 active compiler tests pass (23 ignored). Fresh executable bootstrap
passes 112 checks plus eight retained-executable runs, with exact compiler and
backend bytecode/C reproduction. All 413 package tests and 434 native message
checks pass. Build completes for 242 sources/four models. Benchmarks, security,
editor metadata and six local server requests pass. Formatting still reports
the same nineteen files.
Both native package profiles reproduce 242 artifacts (29,153,732 bytes each)
and pass ten refusal checks. Final release audit remains 21/29: six stale
release metadata fields, runtime-boundary evidence and installation consistency
still fail. No release gate is waived.

Evidence: `build/verification/compiler-flow-projection-membership/`. Default
commands remain Rust-backed, and all four production gates remain open. No
installation, deployment, persistent image export or external provider request
occurred.

## Previous runtime checkpoint: standalone configured hosts

The pure configured VM host and optional system-provider host now compile and
execute natively. They preserve all sixteen resource settings, default missing
clock/random permissions to denied, reject invalid grants and require an explicit
source alias. Child grants and native OS permissions remain independent.
Environment variables cannot enable these grants. See
[host contract and verification](scalar-host-configuration.md).

Two focused reference tests pass, including 128 numeric observations and twelve
grant/refusal cases across source and bytecode execution. Four optimized and
sanitizer native host profiles pass 50 checks and twelve refusals using four
child programs emitted by the language compiler. Build passes for 242 sources
and four models. All 271 active compiler tests (23 ignored), 434 native message
checks, security checks and six local server requests pass. Entry acceptance is
138/146; both new hosts pass and the same eight budget failures remain.
All 413 package tests and benchmarks pass. Both native package profiles
reproduce 242 artifacts (29,152,157 bytes each), with ten packaging refusal
checks. The unchanged compiler bootstrap is reused after source-binding
verification; no fresh fixed-point run is claimed.
Formatting reports the same nineteen existing files; both new hosts pass.
The compiler body takes 115,502,306 instructions, still 35,502,306 above the
ordinary 80-million limit. The manifest now includes two additional entries;
this checkpoint makes no compiler optimization claim.
The final release audit passes 21/29 checks. Refreshing editor metadata after
the final source formatting clears its temporary ninth failure. The remaining
failures are six stale release metadata fields, runtime-boundary evidence and
installation consistency. These are not waived by this milestone.

Evidence: `build/verification/scalar-host-configuration/`. The default command
still uses Rust. Other provider families, compiler admission and platform/release
qualification remain open. All four production gates remain open; no installation,
deployment, persistent image export or external provider request occurred.

## Previous runtime checkpoint: scoped time and identifiers

Language `ScalarVm` now dispatches `Clock.now` and `Id.new` through checked
callbacks with independent, denied-by-default grants. Provider context transfers
once; grant updates, revocation and callback replacement preserve it. Missing
results fail explicitly. Compiler-emitted capability declarations require an
explicit grant policy and retain duplicate/placement refusals. Core VM imports
do not add OS authority; the optional system adapter requires independent native
OS grants. See [provider contract](scalar-time-random.md).

All 33 deterministic observations agree in source/bytecode execution. Eight
native optimized/sanitizer profiles pass 208 observations. Fourteen additional
provider-contract checks bring the total native refusals to 24,
including child programs compiled from source by the language compiler. All
271 active compiler tests (23 ignored), two configuration tests, 413 package
tests and 434 native message checks pass. Build completes for 240 sources/four
models. Both native package profiles reproduce 240 artifacts (28,493,360 bytes
each), with ten refusal checks. Benchmarks, security, editor metadata and six
local requests pass. The unchanged producer bootstrap is reused after verifying
its source binding; no fresh fixed-point run is claimed.

Compiler-body work is 115,498,191 instructions, still 35,498,191 above ordinary
admission. Acceptance is 136/144 with the same eight budget failures; the two new
entries pass. Release audit remains 21/29; formatting reports 19 files. All four
production gates remain open, including default CLI and platform integration.
Follow-up fault verification passes both source/bytecode provider tests,
including wrong result kinds and callback arity, parameter, borrow and return
contracts. Signature failures precede callback execution; denied grants precede
contract inspection. All 413 package tests and the release audit were rerun.
The runtime implementation is unchanged; source-valid compiler/package artifact
proofs are reused rather than rebuilt. See
[fault verification](scalar-time-provider-faults.md).

Evidence: `build/verification/scalar-time-random/` and
`build/verification/scalar-time-provider-faults/`. No installation, deployment,
persistent image export or external provider network request occurred.

## Previous compiler checkpoint: collected jump targets

Local-flow parsing now collects jump instruction keys and validates their
operands after the graph is complete. This replaces target validation's full
node scan while retaining diagnostic order, unreachable-target checks and all
graph/update limits. Keys bound auxiliary storage independently of operand
length. All 312 differential graph/state cases match, including more than 8 MiB
of combined target text. All 271 active compiler tests pass (23 ignored).
See [flow contract](compiler-flow-jump-targets.md).

Native compiler-body work is 115,489,862 instructions, saving 795,643 against
the whitespace checkpoint, but still 35,489,862 above ordinary admission.
Entry acceptance remains 134/142 with eight budget failures. Fresh executable
bootstrap passes 112 checks plus eight retained runs. All 411 package tests and
434 native message checks pass; both native package profiles reproduce 238
artifacts with ten refusal checks. Build, benchmarks, security, editor metadata
and six local requests pass. Release audit remains 21/29; formatting reports
18 files. All four production gates remain open. Evidence:
`build/verification/compiler-flow-jump-targets/`.

The operand-text prototype was replaced with bounded keys. Invalid, jump-heavy
frames can cost more work; only the complete native workload supports the net
saving. No installation, deployment, live-provider call or persistent image
export occurred.

## Previous compiler checkpoint: whitespace spans

Subsequent experiment: a multi-class field-position cache passed semantic and
bootstrap checks but regressed full native work by 380,689 instructions. It was
rejected; qualified compiler source and seeds were restored exactly. Evidence:
`build/verification/compiler-class-positions/`. This does not change the
accepted counts or remaining gates below. See the
[optimization history](compiler-budget-optimization.md) before revisiting caches.

The lexer now consumes ASCII whitespace spans with the existing cursor primitive
and retains its Unicode predicate fallback. A frozen character-loop oracle
matches 13,140 normal/import-mode runs and lexer state snapshots. All 270 active
compiler tests (23 ignored), 411 package tests and 434 native message checks
pass. Compiler/backend bytecode and C reproduce exactly; fresh executable
bootstrap passes 112 checks plus eight retained executions. Build, benchmarks,
security, editor metadata and six local requests pass.

Native compiler-body work is 116,285,505 instructions, saving 883,843 against
the bulk-lexeme checkpoint, but still 36,285,505 above ordinary admission.
Entry acceptance remains 134/142 with eight budget failures. All four production
gates remain open. See [whitespace contract](compiler-bulk-whitespace.md) and
`build/verification/compiler-bulk-whitespace/`.

Both native package profiles reproduce all 238 artifacts with ten refusal checks.
Release audit remains 21/29; formatting reports 18 files. No installation,
deployment, live-provider call or persistent image export occurred.

## Previous compiler checkpoint: bulk lexemes

The ordinary identifier/number lexer now scans ASCII suffixes with the existing
cursor primitive. Import projection retains its bounded-prefix path. A frozen
character-loop oracle matches 2,160 lexer runs and their state snapshots.
All 269 active compiler tests (23 ignored), 411 package tests and 434 native
message checks pass. Compiler/backend bytecode and C reproduce exactly; fresh
executable bootstrap passes 112 checks plus eight retained executions. Build,
benchmarks, security, editor metadata and six local requests pass.

Native compiler-body work is 117,169,348 instructions, saving 2,300,605 against
the dictionary-presence checkpoint, but still 37,169,348 above ordinary
admission. Entry acceptance remains 134/142 with eight budget failures. All four
production gates remain open. See [lexer contract](compiler-bulk-lexemes.md) and
`build/verification/compiler-bulk-lexemes/`.

Both native package profiles reproduce all 238 artifacts with ten refusal checks.
Release audit remains 21/29; formatting reports 18 files. No installation,
deployment, live-provider call or persistent image export occurred.

## Previous compiler checkpoint: dictionary presence

Three compiler scope/parameter presence queries now use existing dictionaries
while preserving name tables, duplicate precedence, missing-result caching and
diagnostics. A frozen oracle matches 723 outputs/state snapshots. All 268 active
compiler tests (23 ignored), 411 package tests and 434 native message checks pass.
Compiler/backend bytecode and C reproduce exactly; executable bootstrap passes
112 checks plus eight retained executions. Build completes for 238 sources/four
models; benchmarks, security, editor metadata and six local requests pass.

Native compiler-body work is 119,469,953 instructions, saving 202,280 against the
private-secret checkpoint, but still 39,469,953 above ordinary admission. Entry
acceptance remains 134/142 with eight budget failures. All four production gates
remain open. See [contract and differential evidence](compiler-scope-presence.md)
and `build/verification/compiler-scope-presence/`.

Both native package profiles reproduce all 238 artifacts, with ten refusal
checks. Release audit remains 21/29 and formatting reports 18 files. No
installation, deployment, live-provider call or persistent image export occurred.

## Previous runtime checkpoint: language-VM private secrets

Language `ScalarVm` now implements `Secret.bound` and `Secret.require` against
trusted, isolated private snapshots. Missing declarations, bound empty values,
rotation, public-access refusal, limits and recovery are covered by the expanded
67-observation configuration harness. Source and bytecode execution agree; four
native optimized/sanitizer profiles pass 136 observations under ordinary limits.
See [private-secret contract](scalar-private-secrets.md). Verification is retained
in `build/verification/scalar-private-secrets/` with 798 source-hash checks.

All 267 active compiler tests, eight active private-secret tests, 411 package
tests and 434 native message checks pass. Build completes for 238 sources/four
models; benchmarks, security, editor metadata and six local requests pass.
Both native package profiles reproduce 238 artifacts (27,749,407 bytes each),
with ten refusal checks. The initial package attempt was invalidated by a
concurrent reference-artifact rewrite; the stable-artifact rerun passes.
Entry acceptance remains 134/142 with eight budget failures. Compiler-body work
is 119,672,233 instructions (39,672,233 above ordinary admission). Release audit
remains 21/29 and formatting reports 18 files, including the expanded driver. The source-valid retained
compiler bootstrap is reused; this is not a fresh fixed-point run.

Secure CLI broker integration, platform/profile qualification and all four
production gates remain open. This checkpoint does not establish production
readiness or authorize deployment.

## Previous runtime checkpoint: language-VM configuration presence

Language `ScalarVm` now implements `Config.has` as a scoped Boolean query. Empty
values/keys and Unicode/newline keys are supported. Reserved credential names
refuse presence checks before lookup; parent settings are not inherited. The
configuration harness verifies mutation, reset, malformed calls and recovery,
with 24 outputs matching AST/bytecode reference execution. A source-pinned native
smoke compiles that language VM and a Boolean-branch fixture using the retained
language compiler/backend. Both run without Rust under the ordinary native
budget, in optimized/sanitizer profiles (50 total observations).

The compiler suite passes 267 tests (23 ignored); build completes for 238
sources/four models. All 411 package tests and 434 native message checks pass.
Both native package profiles reproduce 238 artifacts (27,659,626 bytes each),
with ten refusal checks. Benchmarks, security, editor metadata and six local
server requests pass. The compiler bootstrap is reused after verifying that its
pinned compiler inputs still match; it was not rebuilt for unchanged inputs.

Current compiler-body work is 119,663,004 instructions, still 39,663,004 over
ordinary admission. Entry acceptance remains 134/142 with the same eight budget
failures and partial-policy coverage. Release audit remains 21/29; formatting
reports 17 files. All four production gates remain open. Private-secret dispatch
in the language VM and profile/platform qualification remain configuration gaps.
See [design and verification](scalar-configuration-presence.md) and
`build/verification/scalar-config-has/`. No installation, deployment, live-provider
request or persistent image export was performed.

## Previous runtime checkpoint: native public configuration mutation

The native backend now lowers `Config.set` under the existing configuration
capability/grant boundary. Public writes preserve secret-binding and trusted-policy
protections. Storage retains its 256-binding/8 MiB limits; replacement accounting
and managed key/value GC roots are verified. Optimized/sanitizer executables match
public AST/bytecode behavior and pass protected writes, capability refusal/backend
recovery, repeated GC, aliases, exact limits and argument-type failures. Eight
existing secret tests pass (one ignored); seven GC tests, one arena test and nine
native JSON tests pass. The compiler suite passes 267 tests (23 ignored).

Compiler/backend bytecode and C reproduce exactly; executable bootstrap passes
112 checks plus eight retained executions. Build completes for 238 sources/four
models. All 411 package tests and 434 native message checks pass. Both native
package profiles reproduce 238 artifacts (27,631,836 bytes each), with ten refusal
checks. Benchmarks, security, editor metadata and six local server requests pass.

Current-source compiler-body work is 119,660,391 instructions, still 39,660,391
over ordinary admission; major compiler-frame costs are unchanged. Acceptance
remains 134/142 with eight budget failures and partial-policy coverage. Release
audit remains 21/29; formatting reports 17 files. All four production gates remain
open. The configuration family is incomplete: language `ScalarVm` lacks
`Config.has` and private-secret dispatch, and profile/platform evidence remains
open. See [operation inventory and design](native-configuration.md) and
`build/verification/native-config-set/`. Nothing was installed, deployed or
persistently exported as an executable image.

## Previous compiler checkpoint: final argument traversal

Static/function argument validators return after checking the final expected
argument instead of scanning its discarded tail and recursing into an empty
type list. Final type errors and first-error priority are preserved. All 960
paired validator cases match; the compiler suite passes 267 tests (23 ignored).
Compiler/backend bytecode and C reproduce exactly. Executable bootstrap passes
112 checks plus eight retained executions. Build completes for 238 sources/four
models. All 411 package tests and 434 native message checks pass. Both native
package profiles reproduce 238 artifacts (27,623,579 bytes each), with ten refusal
checks. Benchmarks, security, editor metadata and six local server requests pass.

Source-bound compiler work falls from 120,572,440 to 119,658,849 instructions,
saving 913,591 (0.76%). It remains 39,658,849 over ordinary admission. Entry
acceptance remains 134/142 with the same eight budget failures; entry policy is
partial and does not prove full native typechecking. Release audit remains 21/29;
formatting reports 17 files. All four production gates remain open. See
[design](compiler-argument-tail.md) and `build/verification/compiler-argument-tail/`.
No installation, deployment or persistent image export was performed.

## Previous compiler checkpoint: local-instruction validation

Lexical local checking skips unrelated opcode prefixes before cursor parsing.
Possible matches retain opcode/whitespace validation. Names from the instruction
word parser use a specialized membership check; empty names and CRLF record lists
retain the general lookup. All 5,760 paired diagnostic cases match the frozen
preceding method. The compiler suite passes 266 tests (23 ignored).
Compiler/backend bytecode and C reproduce exactly; executable bootstrap passes
112 checks plus eight retained executions. Build completes for 238 sources/four
models. All 411 package tests and 434 native message checks pass. Both native
package profiles reproduce 238 artifacts (27,618,839 bytes each), with ten refusal
checks. Benchmarks, security, editor metadata and six local requests pass.

Current-source compiler work falls from 120,889,562 to 120,572,440 instructions,
saving 317,122 (0.26%). It remains 40,572,440 over ordinary admission. Entry
acceptance remains 134/142 with the same eight budget failures; entry checking
remains partial policy, not full native typechecking. Release audit remains 21/29
and formatting reports 17 files. All four production gates remain open. See
[design](compiler-local-instructions.md) and
`build/verification/compiler-local-instructions/`. No installation, deployment
or persistent image export was performed.

## Previous compiler checkpoint: single-pass arena sweeping/coalescing

Arena collection now frees unreachable blocks while coalescing adjacent free
blocks in one traversal. A frozen optimized/sanitizer comparison preserves exact
allocator layout, descriptor order, allocation hints, retained data and arena
exhaustion across all 256 eight-block retention patterns and randomized reuse.
The new arena test, seven existing GC tests, nine native JSON tests and 265
compiler tests pass (23 compiler tests ignored). Compiler/backend bytecode and
C reproduce exactly; executable bootstrap passes 112 checks plus eight retained
executions. Build completes for 238 sources/four models. All 411 package tests
and 434 native message checks pass. Both native package profiles reproduce 238
artifacts (27,601,169 bytes each), with ten refusal checks. Benchmarks, security,
editor metadata and six local server requests pass.

Source-bound compiler work falls from 121,943,919 to 120,889,562 instructions,
saving 1,054,357 (0.86%). It remains 40,889,562 over ordinary admission.
Entry acceptance remains 134/142 with the same eight budget failures and is
still partial policy, not complete native typechecking. Release audit remains
21/29; formatting reports 17 files. All four production gates remain open.
See [design](native-arena-sweep.md) and `build/verification/native-arena-sweep/`.
No installation, deployment or persistent image export was performed.

## Previous compiler checkpoint: allocated-entry sweeping

Two fixed 8 KiB allocation maps let collection skip unused entry slots while
preserving allocation order, capacities, roots and epoch wrap. Paired optimized
and sanitizer fixtures verify exact live slots/values, sparse final-slot reuse,
full-pool retention, bitmap agreement and unchanged overflow refusals. Seven
GC-focused and nine native JSON tests pass; 265 compiler tests pass (23 ignored).
Compiler/backend bytecode and C reproduce exactly. Executable bootstrap passes
112 checks plus eight retained executions. Build completes for 238 sources/four
models; all 411 package tests and 434 native message checks pass. Both native
package profiles reproduce 238 artifacts (27,601,174 bytes each), including ten
refusal checks. Benchmarks, security, editor metadata and six local requests pass.

Source-bound compiler work is 121,943,919 instructions, down 3,128,289 (2.5%)
from 125,072,208, but still 41,943,919 over ordinary admission. Entry acceptance
remains 134/142 with the same eight budget failures. Entry policy remains partial
and does not prove full native typechecking. Release audit remains 21/29 and
formatting reports 17 files. All four production gates remain open.
See [design](native-gc-live-sweep.md) and
`build/verification/native-gc-live-sweep/`. No installation, deployment or
persistent image export was performed.

## Previous compiler checkpoint: native entry marking epochs

Buffer and JSON entries use collection epochs in their existing mark words,
avoiding repeated full-pool resets. Root tracing, sweeping and allocation limits
remain unchanged. Paired optimized/sanitizer tests preserve exact live-entry
sets, retained values, collection counts, capacity/refusal behavior, signed
boundaries and safe epoch wrap. Six GC-focused and nine native JSON tests pass.
The compiler suite passes 265 tests (23 ignored). Compiler/backend bytecode and
C reproduce exactly; executable bootstrap passes 112 checks and eight retained
executions. Build regenerates 238 sources/four models. All 411 package tests and
434 native message checks pass. Both package profiles reproduce 238 artifacts
(27,598,164 bytes per profile), with ten refusal checks. Benchmarks, security,
editor metadata and six local server requests pass.

Current-source native work is 125,072,208 instructions, saving 4,965,701 from
130,037,909. It remains 45,072,208 over ordinary admission. Entry acceptance is
still 134/142 with the same eight budget failures; this remains partial policy,
not full native typechecking. Release audit remains 21/29: six stale metadata
fields, runtime-boundary evidence and installation consistency fail. Formatting
reports 17 files. All four production gates remain open. See [design](native-gc-epochs.md) and
`build/verification/native-gc-epochs/`.

## Previous compiler checkpoint: native JSON key hashing

A bounded native bucket cache avoids recalculating hashes for repeated short
JSON keys. Exact key bytes are copied into fixed storage; no borrowed handles
or pointers are retained. Bucket values and JSON behavior remain unchanged.
All 98,732 property/lifetime checks pass in each optimized/sanitizer profile.
The compiler suite passes 265 tests (23 ignored); all 411 package tests and 434
native message checks pass. Compiler/backend bytecode and C reproduce exactly;
current-source bootstrap passes 112 checks plus eight retained executions.
Build regenerates 238 sources/four models. Both package profiles reproduce all
238 artifacts (27,597,054 bytes per profile), with ten refusal checks. Benchmarks,
security, editor metadata and six local server requests pass.

Current-source native work is 130,037,909 instructions, saving 1,079,368 from
131,117,277. It remains 50,037,909 over the unchanged ordinary limit. Entry
acceptance remains 134/142, with the same eight budget failures; this is partial
policy, not full native typechecking. Release audit remains 21/29 and formatting
reports 17 files. All four production gates remain open. See
[design](native-json-key-memo.md) and `build/verification/native-json-key-memo/`.

## Previous compiler checkpoint: structural token seeking

Nine compiler scans use a generic cursor adapter to skip irrelevant token rows,
with stop sets and all structural handling retained in Objective Oxide. The
public cursor protocol and all four execution paths expose the operation.
Frozen-method comparisons pass 360 cases; restoring those methods recreates the
exact previous compiler source. Adapter comparisons cover interpreter, bytecode,
source VM and optimized/sanitizer native execution. The full compiler suite
passes 265 tests, with 23 ignored. Compiler/backend bytecode and C reproduce
exactly; current-source executable bootstrap passes 112 checks plus eight
retained executions. Build regenerates 238 sources and four models. All 411
package tests and 434 native message checks pass. Both package profiles reproduce
238 artifacts (27,592,709 bytes per profile), with ten refusal checks passing.
Benchmarks, security, editor metadata and six local server requests pass.

Current-source native work is 131,117,277 instructions, saving 6,974,092 from
138,091,369. It remains 51,117,277 over the unchanged ordinary admission limit.
Entry acceptance remains 134/142, with the same eight budget failures; this
remains partial entry policy, not full native typechecking. Formatting still
reports 17 files. Release audit remains 21/29: six stale metadata fields,
runtime-boundary evidence and installation consistency fail. All four production
gates remain open. See
[design](compiler-token-seek.md) and `build/verification/compiler-token-seek/`.

## Previous compiler checkpoint: bounded bitset flow

Compact flow checking now uses integer bitsets for 4–63 canonical ASCII local
names, at least 32 parsed instructions and at most 8,192 name bytes. Other inputs
retain the string solver. Instruction and update limits remain unchanged.
All 504 differential cases and explicit selection/update boundaries pass.
The combined compiler suite passes 264 tests, with 23 ignored. Compiler/backend
bytecode and C reproduce exactly. Current-source executable bootstrap passes
112 checks and eight retained executions. Build regenerates 238 sources/four
models; all 411 package tests and 434 native message checks pass. Benchmarks,
security, editor metadata and six local server requests pass.
Both optimized and sanitizer packaging profiles reproduce all 238 artifacts
(27,520,587 bytes per profile), with ten refusal checks passing.

Source-bound native cost is 138,091,369 instructions, saving 3,839,371 from the
previous checkpoint. It remains 58,091,369 over ordinary admission. Entry
acceptance remains 134/142 with the same eight budget failures. This is partial
entry policy, not full native typechecking. Formatting reports 17 files,
including the changed scalar VM. Release audit remains 21/29: six stale metadata
fields, runtime-boundary evidence and installation consistency fail. All four
production gates remain open.
See [design](compiler-bitset-flow.md) and
`build/verification/compiler-bitset-flow/` for the retained checkpoint.

## Previous checkpoint: lexical validation consolidation

Lexical-local checking now reads opcode text directly with the supported ASCII
cursor primitive and checks its whitespace/end boundary. Exact opcode checks
and the existing operand parser remain. The condition-only jump stop is
preserved. All 882 differential diagnostics and compiler-source ownership/type
checking pass; mixed fixture cost drops from 247,981 to 215,520, and the long
fixture from 569,513 to 434,329 VM instructions. Read operands are also collected
during declaration scanning, removing the second full-frame read scan. All 391
read-pass differential cases agree. Combined native cost is 141,930,740, saving
1,295,322 steps from 143,226,062. The combined compiler suite passes 263 tests.
Compiler/backend bytecode and C reproduce exactly; bootstrap passes 112 checks
plus eight retained executions. Build regenerates 238 sources/four models.
All 411 package tests and 434 native message checks pass. Both packaging profiles
reproduce 238 artifacts (27,357,103 bytes each), with ten refusal checks.
Benchmarks, security, editor metadata and six local server requests pass.
Formatting still reports sixteen files. Final release audit is 21/29: six stale
release metadata fields, runtime-boundary evidence and installation consistency
fail. Source-bound entry acceptance remains 134/142; the native workload is still
61,930,740 steps over ordinary admission. No production gate is closed.
See [design](compiler-lexical-validation.md) and
`build/verification/compiler-lexical-validation/`.
The retained source-bound pipeline is `build/verified-pipeline-CUpyyB`, receipt
`f095492547e1aeffe539ec7f1a3a875fd72f18be6a58da06239843e078108bfb`.

## Preceding compiler checkpoint: one-sided normalization

Uncached flow-state normalization now omits redundant right-side membership
checks for nonfinal LF name rows. The final row keeps the original check so a
missing final newline behaves identically; CR-containing orders use the full
intersection. Empty states normalize immediately; node updates and all solver
limits are still enforced by the existing offer path. The compiler suite passes
261 tests, including arbitrary-row/native parity and independent state/resource
models. Source-bound native cost is 143,226,062, saving 1,597,536 steps. Entry
acceptance remains 134/142 with the same eight instruction-budget failures.
Compiler/backend bytecode and C reproduce exactly. Bootstrap passes 112 checks
plus eight retained executions; 411 package tests and 434 native message checks
pass. Both packaging profiles reproduce 238 artifacts (27,356,938 bytes each),
with ten refusal checks. Build (238 sources/four models), benchmarks, security,
editor metadata and six local server requests pass. Formatting reports sixteen
files. The final release audit passes 21/29 checks; six stale release metadata
fields, runtime-boundary evidence and installation consistency still fail.

Retained pipeline: `build/verified-pipeline-ESBHOu`, receipt
`01abdb88a5e84337750a0cbe2a0d5e23217328235dd1448c3b02bc21abf794d2`.
See [design and evidence](compiler-flow-normalization.md) and
`build/verification/compiler-flow-normalization/`. The workload is still
63,226,062 steps above ordinary admission. No production gate is closed.

## Preceding compiler checkpoint: calls and conditions

Normal compilation and linked checking now collect condition
diagnostics during the call-validation walk. Call diagnostics retain priority;
return-type validation still runs before a pending condition diagnostic is
published. The standalone condition-checking API remains available. The first
202 full linked diagnostic comparisons and compiler-source ownership checking
pass. Paired ordinary-budget compilation emits identical bytecode: compiler
input uses 35,477,595 rather than 37,302,634 steps; staged input uses 45,905,644
rather than 48,011,820. The broader compiler suite passes 259 tests. Compiler
and backend bytecode/C reproduce exactly. Executable bootstrap passes 112 checks
plus eight retained executions; 411 package tests and 434 native message checks
pass. Both packaging profiles reproduce 238 artifacts (27,336,133 bytes each),
with ten refusal checks. Build (238 sources/four models), benchmarks, security,
editor metadata and six local server requests pass. Formatting still reports
sixteen files. The final release audit passes 21/29 checks; six stale release
metadata fields, runtime-boundary evidence and installation consistency still fail.

The source-bound native cost is 144,823,598 (238,022 fewer steps), still
64,823,598 over ordinary admission. Entry acceptance remains 134/142 with the
same eight budget failures. No production gate is closed by this checkpoint.
Retained pipeline: `build/verified-pipeline-iz1s9K`, receipt
`6d403b62b2e4b6d1b7a5faa8c4f807263c44145f6fe04916b2f125025821e67e`.
See [design and evidence](compiler-condition-validation.md) and
`build/verification/compiler-condition-fusion/`.

## Preceding compiler checkpoint: parser flow projection

The parser can now omit initialization-neutral instructions while building a
bounded validation graph. Direct full-graph callers retain original instruction
indices; linked validation selects compaction only when the original instruction
and fixed-point update limits are provably preserved. The broader compiler suite
passes 258 tests, including differential diagnostics and exact resource bounds.
Source-bound native compiler-body cost is 145,061,620, saving 7,409,942 steps
from the preceding checkpoint. Entry acceptance remains 134/142. Compiler and
backend bytecode/C reproduce exactly; bootstrap passes 112 checks plus eight
retained executions. All 411 package tests, 434 native message checks, both
238-artifact packaging profiles (27,258,868 bytes each), and ten refusal checks
pass. Build regenerates 238 sources/four model declarations. Benchmarks, security,
editor metadata and six local server requests pass. Formatting still reports
sixteen files. The final release audit passes 21/29 checks: six stale release
metadata fields, runtime-boundary evidence and installation consistency still fail.

Retained pipeline: `build/verified-pipeline-6AzGCq`, receipt
`520ff74d1b04a91ef4c8a74451adee3664b9de7847142d4508e2f392d0a578f0`.
See [design and proof](compiler-flow-projection.md) and
`build/verification/compiler-parser-flow-projection/`. This closes no production
gate: the workload remains 65,061,620 steps over native admission; runtime,
default-command and release migration remain incomplete.

## Preceding compiler checkpoint: shared call validation

Static calls and unqualified function calls now share one token walk and lazy
scope capture in normal compilation and linked checking. Static diagnostics keep
priority over function diagnostics, regardless of source order; an earlier
diagnostic keeps priority over both. Function diagnostics are saved separately
only around actual function checks. The former helper selectors delegate to the
shared implementation. No check or resource limit is removed.

The independent two-pass reference is frozen in a test fixture. The compiler
suite passes 256 tests, and paired compilation under the ordinary 50-million /
30-second limits emits identical bytecode for current inputs. Compiler source
compilation uses **36,892,919** rather than 38,219,511 steps. Staged-compiler
compilation uses **47,561,164** rather than 49,168,432, increasing headroom from
831,568 to 2,438,836 steps. These are whole-compilation improvements, not new
entry acceptance. The shared traversal also provides the basis for further
pass consolidation without retaining the rejected scope cache.

The current-source native bootstrap passes 112 checks plus eight retained
executions. Build regenerates 238 source artifacts and four model declarations.
The retained pipeline is `build/verified-pipeline-FqgZ55`, receipt
`c847b0f16bcf878f490552f13174d1e1dcf3e3e359b6e01c48df1b4975a2ae3d`.
See [call-validation details](compiler-call-validation.md) and
`build/verification/compiler-shared-call-walk/` for evidence and limitations.

Qualification passes all 411 package tests, 434 native message checks, both
238-artifact packaging profiles (27,222,748 bytes each), ten refusal checks,
benchmarks, security, editor metadata and six local compiled-server requests.
Entry acceptance remains 134/142. The compiler-body diagnostic takes 152,471,562
steps, still 72,471,562 above the native budget. Formatting still reports sixteen
files. These results do not complete any production gate.
The final release audit passes 21/29 checks: six release metadata fields,
runtime-boundary evidence and installation consistency still fail. No installation
or deployment was performed.

## Preceding runtime checkpoint: JSON numbers

The source-owned JSON tree parser now canonicalizes numbers through the narrow
`Json.numberEncoding` adapter. Negative zero and exponent/fraction spelling match
the pinned provider; nonzero positive overflow produces a source parser
diagnostic. Syntax validation, tree construction, materialization quotas and
signed-i64 getter checks remain language-owned. The native adapter shares the
existing conversion/formatter and reports syntax/range refusal as an empty
String without catching resource failures. Source, bytecode, native and child
dispatch, compiler admission/arity/type/emission metadata and documentation are
updated. The old lexical-output package fixture now expects canonical `150.0`.

Focused verification passes 56 JSON tests, the explicit native authentication
test, the compiler static-call allowlist regression and seven staged-contract
tests. Optimized/sanitizer fixtures compare 140,899 floating encodings and
19,189 numeric inputs, including recoverable syntax/range refusals. Compiler
and backend bytecode/C reproduce exactly. Bootstrap passes 112 checks plus
eight retained executions. Both 238-artifact packaging profiles pass
(27,228,238 bytes each), with ten refusal checks; 434 native message checks
pass. Entry-policy acceptance remains **134/142**, with the same eight budget
failures. These entry checks remain partial policy, not full native typechecking.
The full package harness passes **411/411** after updating the canonical-number
fixture. Build (238 sources/four model declarations), security, editor metadata
and six local compiled-server requests pass. No instruction, String, arena,
cursor or JSON quota was raised.
The refreshed benchmark passes. Final release audit remains **21/29**: the same
six stale release metadata fields, runtime boundary and installation consistency
fail. The fixture correction invalidated four additional reports temporarily;
regenerating benchmark/load/security/editor reports cleared those failures.
Formatting still reports the preceding sixteen files. Evidence and current
source snapshots are retained in `build/verification/runtime-number-parity/`.

That checkpoint's retained pipeline is `build/verified-pipeline-yExt7I`, receipt
`d2fbdc119b3215a574f0910164d00e39550e4d39f068920ad80b49dc072159b3`.
The shared-call checkpoint supersedes this compiler receipt. Neither checkpoint
removes the default Rust host or qualifies a production release.

## Preceding compiler checkpoint

The current sweep accepts **134/142** entries, with eight instruction-budget
failures and no regressions. Preserving valid type tables across empty scopes
adds `runtime/scalar-driver.oox` to the passing entries. Opening an empty block
does not change bindings; closing a nonempty or unknown scope still invalidates
the cache. A full-rebuild reference agrees on 538 diagnostics and table/name
snapshots, including nested empty scopes, shadowing and helper misses.
Current qualification passes 411 package tests, 434 native message checks,
both 238-artifact packaging profiles (27,175,828 bytes each), and ten refusal
checks. Build, benchmark, security, editor metadata and six local requests pass.
The release audit remains 21/29 with the same eight failures; the formatting
check reports the same sixteen files. Evidence is retained under
`build/verification/compiler-empty-scope/`. Compiler core/backend and their
source-bound executable receipt remain unchanged. No installation, deployment,
live-provider call or persistent image activation/export was performed.

The preceding incremental-refresh sweep accepted **133/142**, with nine budget
failures. Incremental message-local type refresh added the earlier pass,
`runtime/http-server-driver.oox`, with no regressions from the 132-entry
cursor-reuse checkpoint below. It retains one pending binding, applies it only
against unchanged compiler names, and falls back to full rebuilding after
scope changes, multiple binds, helper misses or line-bearing names. Fresh
checker instances initialize flags explicitly; applied/discarded pending roots
are cleared. A full-rebuild reference verifies 530 diagnostics and table/name
snapshots, plus rebinding, batch, helper-miss and malformed-name transitions.
The checker-only change preserves the existing compiler/backend source and
their retained executable receipt. Final qualification passes 411 package tests,
434 native message checks, both 238-artifact packaging profiles (27,174,487
bytes each) and ten packaging refusal checks. Build, benchmark, security,
editor metadata and six local application requests pass. The release audit
remains 21/29 with the same eight failures; formatting still reports the same
sixteen files. Current evidence is in
`build/verification/compiler-message-delta/`. No install, deployment,
live-provider call or persistent image activation/export was performed.

Source-cursor reuse raises native entry-policy acceptance from **110/142 to
132/142**, with 22 newly passing entries and no regressions. The ordinary,
uninstrumented `runtime/buffer-records-driver.oox` check now passes at the
unchanged **80,000,000** limit. Its complete diagnostic is **79,337,210** steps,
down 7,197,714 from the preceding 86,534,924-step checkpoint. Diagnostic runs
remain separate from production admission evidence. Neither result proves a
complete native typechecker or native application execution.

`SourceCursor.resetTo:` is implemented in the host interpreter, bytecode VM,
SourceScalarVm and native backend with type/borrow metadata. It retains identity
and aliases, resets position/cache state, validates before mutation, and lets
obsolete source roots be reclaimed while retained output views remain valid.
The compiler reuses cursors in local-flow, both linked-name passes and lexical
instruction checking. Four focused reset regressions, cross-parser comparisons,
ten flow tests and all seven staged budget tests pass. The largest staged input
remains below 50,000,000 steps. A native optimized/sanitizer probe replaces
80 MiB of input using one cursor within the existing 16-MiB arena.

Exact bytecode/C reproduction and executable bootstrap pass locally. The
current retained pipeline is `build/verified-pipeline-istotG`, receipt
`0370e2615bacaf483afafc0b16d49d6a15ba0d6aac84736816c552e7a07244b5`.
The preceding three-loop checkpoint is retained separately under
`build/verification/compiler-cursor-reuse-first/`.
Cursor-reuse checkpoint verification passes 411 package tests, 434 native message checks, and
238 reproduced artifacts in each optimized/sanitizer packaging profile
(27,166,252 bytes per profile), plus ten packaging refusal checks. Benchmark,
29 security checks, editor metadata and six local application requests pass.
Release audit remains **21/29**: six stale release metadata checks,
runtime-boundary mismatch and installation-manifest inconsistency fail.
Evidence is retained under `build/verification/compiler-cursor-reuse/`.
The package formatting check still reports the same sixteen files. No
instruction, String, arena or cursor limit was raised. No install, deployment,
live-provider call or persistent image activation/export was performed.

## Next compiler work and exit evidence

Sparse flow operands are tested and deferred for a larger flow rewrite. The
final variant retains entries whenever the parser reads an operand (including
empty malformed operands), skips unused solver lookups, and leaves general JSON
missing-field errors unchanged. It matches 268 paired graph/solver cases and
passes all 268 candidate compiler tests (23 ignored), including instruction-limit
boundaries. Native compiler-body work falls only from 119,658,849 to 119,612,750
instructions, saving 46,099 (0.04%). An explicit-default helper and a per-row
presence flag were slower (119,883,511 and 119,746,158 respectively). These small
complete-workload changes do not justify separate broad qualification. Qualified
source was restored; candidate source, frozen graphs, tests and measurements are
retained in `build/verification/compiler-sparse-operands/` for combined work.

Lazy expression lookahead is tested and deferred for a larger expression rewrite.
It matches 266 paired type/cache observations; all 268 candidate compiler tests
pass (23 ignored). Native compiler-body work falls from 119,658,849 to
119,580,675 instructions, only 78,174 fewer (0.065%). This does not justify a
separate broad qualification cycle under the retention rule below. The qualified
compiler was restored byte-for-byte. Candidate source, frozen reference, tests
and measurements are retained in
`build/verification/compiler-expression-lookahead-experiment/`; reuse that work
when consolidating expression/type passes rather than repeating this experiment.

Two static-arity experiments were tested and removed. A single-entry receiver/
member memo matches 9,879 paired lookups but increases native compiler-body work
from 120,572,440 to 120,909,893 instructions (337,453 worse). Stateless direct
String/Number name comparisons match 1,404 paired cases but use 120,784,879
instructions (212,439 worse) and fail the existing signature-performance gate.
The qualified compiler source was restored byte-for-byte; no performance gate
was weakened. Evidence is retained under
`build/verification/compiler-static-arity-memo-experiment/` and
`build/verification/compiler-static-arity-direct-experiment/`. Keep the existing
fixed signature tables; further call-validation work should remove repeated
traversal or computation rather than add these lookup strategies.

Replacing scope token accumulation with a cursor over the remaining tail was
tested and removed. All 495 paired scope/initializer cases match, but the
source-bound native compiler-body diagnostic rises from 121,943,919 to
122,472,667 instructions (528,748 worse). The experiment's compiler suite has
265 passes and one frozen source-shape assertion failure; that guard was not
weakened. The qualified compiler source was restored byte-for-byte. Evidence is
archived in `build/verification/compiler-scope-view-experiment/`. A scope
optimization must avoid the extra prefix traversal; do not repeat this form.

Collecting local reads during declaration scanning was initially tested and deferred:
391 differential cases and the existing regression pass; native compiler-body
cost drops to 151,572,131 (899,431 fewer steps), but the full sweep remains
134/142 with the same eight failures. Source/tests and reports are archived in
`build/verification/deferred-local-read-collection/`. That initial candidate was
restored. The current lexical-consolidation checkpoint now integrates the read
collection with direct opcode parsing and qualifies their combined reduction.
The older archive is historical, not the selected implementation.

An empty-set flow-intersection shortcut was tested and removed. All 1,000
differential cases matched, but ordinary full compilation saved no instructions
and the native compiler-body diagnostic increased by 101,461 steps to 152,573,023.
The qualified implementation was restored. Evidence is archived under
`build/verification/rejected-empty-flow-intersection/`; further work should
consolidate larger validation/parser passes rather than add this shortcut.

The eight remaining entries all fail on instruction budget:

| Group | Entries |
| --- | --- |
| Compiler contract drivers | `compiler-import-lexer-driver.oox`, `compiler-lexer-chunks-driver.oox`, `compiler-linked-policy-driver.oox`, `compiler-return-scan-driver.oox` |
| Compiler commands | `oox-compiler-body.oox`, `oox-compiler-capture.oox`, `oox-native.oox`, `oox-staged-compiler.oox` |

1. Preserve the passing frozen checkpoint and its source-bound reports.
2. The current `oox-compiler-body.oox` diagnostic measures **119,663,004**
   steps, **39,663,004** over ordinary admission. Shared call checking accounts
   for 6,991,005 frame-attributed ticks, flow parsing/checking 5,944,977, scope
   capture 5,753,545, lexing 5,583,490, name membership 4,941,041 and lexical-local
   checking 4,042,748. These include provider/collection work charged to the
   active frame; they are not isolated algorithm costs. Use the retained
   `build/verification/scalar-config-has/cost.json` as the current profile, not
   older checkpoints.
   Bitsets, structural seeking, entry-mark epochs, allocated-slot sweeping and
   combined arena sweeping/coalescing are already integrated. Local instruction
   prefix filtering, word-name specialization and final-argument tail elision
   are also integrated.
   Remaining work should remove repeated phase/scope/type computation while
   preserving diagnostic priority and all limits. A profiling run is not
   acceptance evidence. The ordinary entry sweep still has the same eight
   failures. Do not repeat the source-level lookup memos or duplicate flow
   collectors archived under `compiler-name-memo-experiment/` and
   `compiler-flow-collection-experiment/` without a new measured reason: their
   additional lookup/collection work offset or exceeded the intended saving.
3. Test each candidate with focused differential/ownership/resource checks,
   then the actual failing entry. Retain changes based on real admission
   movement, improved ordinary whole-compilation headroom, or a substantial
   repeatable reduction in the complete native workload, with unchanged
   diagnostics/output and no entry regressions. The last category compounds
   measured reductions toward admission; it does not close an admission gate.
   Keep entry acceptance separate from instruction savings. Broad qualification
   follows a meaningful frozen change, not an isolated component benchmark.
4. Rerun all 142 entries to check shared gains and regressions. Reuse the
   source-bound retained compiler while its inputs remain unchanged.
5. After 142/142 partial-policy admission, finish semantic/ownership/diagnostic
   conformance and actual native application lowering/execution. Those are
   separate required parts of Gate 1.

The intersection memo, buffer high-water scan and flow parse-cache experiments
are archived under their `build/verification/rejected-*/` directories. Do not
repeat them from component benchmarks alone. The flow parse cache saved only
450,540 steps and no entries; the buffer scan regressed the real target despite
a much faster isolated fixture. The retained reset operation targets actual
cursor allocations instead of these discarded approaches.

A subsequent bounded membership index built inside each flow intersection was
also rejected. Eleven focused flow tests, boundary tests and exact executable
bootstrap passed, but the real compiler-body diagnostic increased from
153,747,196 to 155,748,139 steps, with acceptance unchanged at 134/142.
Membership ticks fell while flow-checking work rose; the component saving did
not translate into a complete-workload improvement. The prior compiler source
was restored exactly. Candidate source/tests and reports are archived in
`build/verification/rejected-meet-membership-index/`. Do not repeat this
per-intersection indexing approach from an isolated membership benchmark.

A duplicate-initializer presence shortcut was also set aside: it preserved
scope metadata and passed focused, staged-budget and executable-bootstrap
checks, but saved only 195,639 steps on the compiler-body diagnostic
(153,551,557 versus 153,747,196) and cleared no additional entries. Its source
and evidence are in `build/verification/rejected-initializer-presence/`.
The qualified compiler remains the 134-entry checkpoint. Further work must
address substantial repeated computation rather than accumulate marginal
membership changes.

A resource-bounded flow projection is saved for combined work under
`build/verification/deferred-flow-projection/`. It keeps local reads/writes and
control flow, while excluding instructions that do not affect initialization.
Original frame-size checks and unknown-local diagnostics are retained. The
projection is enabled only when `instructionCount * (nameCount + 1) <= 16384`,
which bounds all possible updates in the full graph; larger or noncanonical
frames use the full solver. Twelve flow tests pass, including 391 differential
fixtures, exact boundaries, loops, unreachable code and whitespace. Compiler
and backend reproduce, and current-source compiler self-reproduction passes
the normal instruction/time limits in both generations.

The real diagnostic falls from 153,870,284 to **146,478,120**, saving 7,392,164
steps. Flow-attributed work falls from 33,303,269 to 19,147,113, but work outside
the solver offsets much of that saving. All 142 candidate entry probes retain
the same 134 passes and eight failures. The candidate remains isolated; the
qualified source and generated seeds are restored exactly. The preceding
411/411 package and 21/29 release-audit results therefore remain current.
Do not repeat broad qualification for this unchanged candidate. Its next useful
application is moving projection into existing parsing work or combining it
with larger phase reductions. Prioritize repeated scope/initializer/type work
in `OxCompiler` (102,625,908 attributed steps in that preceding baseline).

A bounded scope-metadata memo was subsequently rejected; its source, tests and
candidate-only native reports are in `build/verification/rejected-scope-memo/`.
It reused scope text and detached initializer metadata across linked checks and
message-return checking within one explicit source session. A flat table capped
retained entries/bytes; oversized captures used the original scanner. Ten scope
tests pass, including 26 full linked/message diagnostic comparisons, detached
restoration, source replacement and per-record size fallbacks. Compiler/backend
bytecode and C reproduce exactly.

The native compiler-body workload nevertheless rises from 153,870,284 to
**155,236,111** steps, with entry acceptance unchanged at 134/142. Scope capture
attribution falls from 7,296,839 to 2,933,613 steps, but the complete workload is
1,365,827 steps worse. Isolated capture savings do not justify this memo design.
All candidate changes are removed and qualified sources/seeds restored exactly.
The next compiler work should examine consolidating repeated validation passes
and their scope context, with diagnostic priority and all existing checks
preserved. Do not add another retained scope cache based on component timings.

## Runtime/provider work inventory

Use `runtime/host-abi-v1.manifest` as the starting operation inventory. Its twelve
families are compiler, runtime, server, filesystem, configuration, time/random,
database, models/tools, jobs, media, cluster and packaging. For each family:

- Enumerate the existing public operations and their named contract harnesses;
  compare that inventory with implemented dispatch/exports so missing operations
  cannot disappear from the checklist.
- Record implementation ownership, remaining Rust execution, native support,
  negative/recovery tests and current Linux/macOS evidence per operation.
- Complete the existing contracts, including private provider/payment flows and
  application security policies where applicable, before marking the family done.

Expand this inventory into checked rows while compiler work proceeds; missing
evidence is open work, not an implicit pass. Existing fixture-only provider
authorization remains in effect. Live-provider calls require separate authority.

The configuration operation rows are now recorded in
[native-configuration.md](native-configuration.md). Native `Config.set` is locally
qualified; language-VM `Config.has` now has scoped native-execution coverage.
The `Secret.bound/require` rows remain explicit implementation gaps. Close those existing contracts without waiting
for unrelated compiler micro-optimizations, and keep profile/platform
qualification separate from operation implementation.

## Work rules to reduce wasted time

- One critical compiler blocker at a time. Separate independent runtime/provider
  work from compiler prerequisites; do not keep extending the feature scope.
- During iteration, run focused regression tests and the target failing entry.
  Run broad bootstrap/package/platform verification after a meaningful fix is
  frozen, rather than after each small edit.
- Reuse still-valid source-bound compiler artifacts; rebuild when their inputs
  change. Never reuse stale application artifacts as current evidence.
- Do not repeatedly regenerate known-stale release/install metadata while the
  executable/runtime boundary is still changing. Repair it with the final bundle.
- Report: failing entry count, open gate, concrete change, validation result and
  next action. Keep benchmark counts separate from completion claims.
- Do not publish a completion percentage or finish date without a validated
  operation-level inventory and measured critical-path work.

No installation, deployment, live-provider calls or persistent image activation
are authorized by this plan. Prepare and verify reviewable local artifacts first;
any required external authorization belongs at the final concrete action.
