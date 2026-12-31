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

The [staged compiler](next-chats-todo.md#nested-compiler-execution) admitted
**146 of 146** entries under the 80,000,000 instruction limit. The staged
compiler reproduced its bytecode and C across two generations in 112 normal
and sanitizer checks plus eight executions of the retained programs.
All 146 [application fixtures](native-applications.md) matched, including
the 73 previously unexecuted applications and the 16 local provider examples.
[Compiler conformance](compiler-contracts.md) remains open. The staged
compiler agrees with Rust on all 35 dispatch decisions and all 24 ownership
decisions in the matrix. Three decisions differ between explicit source
sets and rooted imports. The [scope checks](compiler-contracts.md#source-selection)
exercise those policies separately. All 55 shared refusals match the reference
diagnostic. The full compiler now passes the import case in ScalarVm.
The lexer and self-reproduction workloads pass with explicitly granted
compiled children. Their interpreter runs still exceed the parent budget.

| Gate | Required evidence | Outstanding work |
| --- | --- | --- |
| Compiler | Executable self-bootstrap, 146/146 entries within budget, semantic, ownership and diagnostic conformance, application lowering and execution | Complete [linked type checking and execution](compiler-contracts.md#source-selection), extend [nonliteral type inference](native-result-gap.md) and address the [two remaining interpreter limits](native-applications.md#nested-compiler-limits). |
| Runtime and providers | Per-operation source, VM and native parity with refusal, recovery, cancellation and resource tests on Linux and macOS | Use the [provider inventories](providers/README.md) to qualify adapters and integrate grants and profiles into ordinary commands. |
| Default product | Isolated build, run, test, serve and package lifecycles with assets, grants and tamper checks | The default `bin/oox` still selects Rust. Native images require explicit selection. |
| Release | Reproducible bundles, complete audit, inventories, provenance and SBOM, clean installs, service/load/soak, fault recovery and upgrade/rollback on all targets | No matching release refresh or platform qualification accompanies this checkpoint. Earlier audit scores apply only to those local bundles. |

### Admission evidence

The [current measurements and build hashes](next-chats-todo.md#nested-compiler-execution)
bind entry admission to one staged build. Each package root runs with its
own import graph under the 80,000,000 instruction profile. The [application
audit](native-applications.md) uses that same build for artifact comparison,
C lowering, linking and execution. The 16 applications with local provider
fixtures also have to refuse a run without explicit fixture input.

#### Earlier admission baselines

The OOX-63 measurements below predate the string emission fix.

OOX-63 compares the following local evidence with the committed compiler and
backend from `6864033`. At that checkpoint, the December producer's 26 inputs and
the baseline diagnostic's 259 inputs matched their recorded hashes.
The **87,637,999** instructions are a diagnostic
measurement, **7,637,999** above the 80,000,000 limit. The
[argument experiment](compiler-experiment-history.md) raised the cost to
88,120,149 and was discarded.

| SHA-256 input or report | Digest |
| --- | --- |
| December `compiler/ooxc.oox` | `6820e304495e5b8bb6ee055f34addd5f42563c3ea17bf83ae4338c631f4ec5e0` |
| `runtime/native-c.oox` in both runs | `d3a29e7f9d487f9ec44ade69f59b67f73571492b85050427b995bc9553677c08` |
| December producer `build/verified-pipeline-Nnby6A/build-receipt.json` | `37995f009dc9a35544dd1ee74f819fd6f91c682e6f3e444d52872a4c2d15bf3c` |
| `build/verification/result-argument-walk/summary.json` | `31b9cc1e5e0a8a89d968a8a0afa385c600b5cf14708781a7a729a0daf4cc0fe4` |
| November 5 `compiler/ooxc.oox` | `7c3100a2f3dbcf315f91cdc2ffb4a839a957a419955038f0ebdcbc6fcd71b0f5` |
| `build/verification/task2-entry-admission/summary.json` | `1589ffd7b64fa4117e3959f727b972995c23fd1880b764c45c10346312b32f7b` |

The November 5 sweep used uncommitted changes on `b3e6bd4`. Checking out that
commit alone cannot reconstruct the run. It admitted **138/146** entries with
eight budget failures, superseding an earlier **141/146** with five failures.
The December sweep on the `9fa6f45` compiler found the same eight failures
at lower costs. The diagnostic driver gained support for multiple targets
per build in `492232e`. Its SHA-256 was the only changed input relative to
the earlier compiler-body diagnostic.

To inspect the earlier post-string-fix run, use its matching source snapshot
and generated reports. These paths belong to that local checkout.

```sh
git status --porcelain
git rev-parse HEAD
shasum -a 256 compiler/ooxc.oox runtime/native-c.oox build/verified-pipeline-95sLI5/build-receipt.json build/verification/compiler-execution-01eda37d/{sweep,costs}.json
node <<'NODE'
const fs = require('node:fs'), crypto = require('node:crypto')
const receipt = require('./build/verified-pipeline-95sLI5/build-receipt.json')
const dir = './build/verification/compiler-execution-01eda37d'
const sweep = require(dir + '/sweep.json')
const costs = require(dir + '/costs.json')
for (const inputs of [receipt.proof.inputSha256, sweep.inputSha256, ...costs.map(t => t.inputSha256)]) {
  for (const [path, digest] of Object.entries(inputs)) {
    if (crypto.createHash('sha256').update(fs.readFileSync(path)).digest('hex') !== digest) throw Error(path)
  }
  console.log(Object.keys(inputs).length, 'inputs match')
}
NODE
```

## Historical measurements

“Current” and “latest” below refer to each experiment's inputs. Use the
[gate table](#critical-path-and-exit-criteria) for the delivery decision.

Earlier scoped-`try` candidate: the source-matched staged compiler and all 243
package artifacts reproduce in normal and sanitizer runs. Its compiler-body
entry requires 88,350,662 instructions, exceeding the 80 million limit. The
latest local release audit passes 19/29; ten checks fail for release digest and
counts, source-bound benchmark/load/security reports, runtime boundary,
installation and editor metadata (`/tmp/oxide-local-call-release.log`). The
earlier 22/29 audit applies to an earlier compiler revision.
These checks do not prove zero-Rust migration or production readiness.

Latest current-source evidence: the staged compiler reproduces itself exactly
and passes eight retained executions (`/tmp/oxide-literal-result-pipeline.json`,
receipt `e4cd81043f3c3391501ec5b1bca9bfc0223d8a086eef55cf0732ec9989336c4e`).
The entry sweep accepts 138 of 146 entries; eight exceed the instruction budget
(`/tmp/oxide-literal-result-sweep.json`). This does not establish physical
resource acceptance or production readiness. Earlier checkpoints below describe
their own source revisions and should not be treated as current release results.
The matching instrumented compiler-body diagnostic completes in 87,608,659
instructions, 7,608,659 above the 80 million production limit
(`/tmp/oxide-literal-result-cost.json`). Its largest measured functions include
call validation (5,006,744), local-flow body checking (4,897,793), lexing
(4,803,213), and local-flow membership (3,669,403). Diagnostic execution uses a
higher measurement limit; it does not qualify admission under the normal limit.
The current profiler and entry-source snapshot suites pass all 30 tests
(`/tmp/oxide-current-profiler-tests.log`); these tests validate diagnostic
instrumentation, not admission under the production budget.
Caller attribution for call validation assigns all 5,005,118 measured target
ticks to `checkLinkedTokens:` (`/tmp/oxide-literal-result-call-profile.json`).
This profile identifies the caller, not individual subcalls, and instrumentation
slightly changes the total; it does not by itself establish an optimization.
The corresponding membership caller profile attributes 3,289,118 of 3,670,759
instrumented `CompilerLocalFlow.has:entries:` ticks to `normalize:`
(`/tmp/oxide-literal-result-has-profile.json`). Earlier normalization probes
below include both regressions and a resource-boundary failure; they cannot be
promoted without resolving those issues and rechecking current source.
The current normalization pressure regression passes in both optimized and
address/undefined-sanitized native executions via
`cargo test --manifest-path bootstrap/engine/Cargo.toml compiler_flow_normalization_native_preserves_unusual_rows -- --nocapture`.
This validates the existing implementation, not the rejected indexed candidate.
For the same receipt, package verification reproduced all 243 planned artifacts
in normal and sanitizer profiles (31,055,197 bytes per profile), with ten
refusal checks (`/tmp/oxide-literal-result-package.json`). This verifies package
artifact reproduction and coordination, not linked typechecking or execution of
every generated C artifact.
The current read-only release audit reports 19/29 checks passing
(`/tmp/oxide-literal-result-release-audit.json`). Compiler self-reproduction and
all 243 package bytecode artifacts pass. Ten checks fail: package digest,
source and artifact counts in release metadata; source-bound benchmark, load
and security reports; runtime-boundary metadata; the installed bundle; and LSP
metadata. These are distinct from the eight native instruction-budget failures.
The local editor metadata and security report were then refreshed; the local
security audit completed with zero warnings. The subsequent release audit
confirms both checks pass and reports 21/29 overall
(`/tmp/oxide-literal-result-release-after-lsp.json`). The remaining failures
are release package digest and counts, benchmark and load reports, runtime
boundary, and installed bundle. This local security check alone is not
production security qualification.
The Rust-hosted local benchmark subsequently completed all 243 source files
(`/tmp/oxide-literal-result-bench.log`); the follow-up audit accepts its report
and passes 22/29 checks (`/tmp/oxide-literal-result-release-after-bench.json`).
This is not a zero-Rust performance qualification.
The current-source local bootstrap exported a compiler image and the callback
recovery smoke passed 12 source recovery cases and 12 rejected calls in normal
and ASan/UBSan variants (`/tmp/oxide-current-recovery-smoke.json`). It checks
nested recovery, signature admission, borrowed arguments and fatal resource
failures; it does not verify HTTP recovery, rollback of side effects or the
bootstrap VM, and it does not qualify a production installation.
Separately, the current native image passed the local HTTP returned-response and
handler-recovery smoke in normal and ASan/UBSan builds, including 19 recovery
assertions, 728 router property cases and fatal quota exhaustion
(`/tmp/oxide-current-http-recovery.json`). The production listener and file
factory are not migrated by this test.
The separate current-image HTTP file smoke verifies the public file factory in
normal and sanitizer variants, including exact binary octets, 26 wire requests,
snapshot deletion and four response-budget requests
(`/tmp/oxide-current-http-files.json`). Its result marks the file factory
migrated within that tested path; streaming and the production listener remain
unmigrated. The earlier returned-response smoke does not exercise that factory.
The staged native `serve` launcher also passes its local secret-grant smoke for
the current receipt: it serves a loopback request, rejects missing or unsafe
secret files, and does not disclose the fixture value
(`/tmp/oxide-current-serve-secret.json`). This isolated fixture does not migrate
the default server or qualify production deployment.
All 10 staged-launcher regression tests also pass on the current worktree,
including secret-grant isolation, refusal paths and cancellation
(`/tmp/oxide-current-launcher-tests.log`).
The repository's opt-in native launcher smoke passes against a locally built
image verifier (`/tmp/oxide-current-repo-launcher.json`), including pinned-image
rejection, failure recovery, loopback responses and signal cancellation. Its
report explicitly leaves default Rust host removal and check/exec race
protection false; this local fixture is not production acceptance.
After correcting its stale existing-destination diagnostic assertion, the
current native image-verifier smoke passes 1,033 cases in normal and sanitizer
profiles (`/tmp/oxide-current-image-verifier-smoke.json`). Its report explicitly
leaves signature verification and live-directory race protection false.
The current package test command completed with 413 passed and zero failed
(`/tmp/oxide-current-package-tests.log`). It uses the existing host and does not
prove that normal package tests run without Rust.
The linked-package smoke initially refused the current-source image because its
bootstrap helper assumed an older lexer layout. The helper now preserves an
identical current seed verbatim and recognizes the current statement helper;
its 12 focused tests pass, including byte-for-byte current seed preservation
(`/tmp/oxide-current-compiler-helper-tests.log`).
The current-image linked smoke subsequently passed 76 cases in normal and
sanitizer builds, including repository import and linked-set checks
(`/tmp/oxide-current-linked-package.json`). Its report explicitly says package
and linked typechecking and semantic parity were not established; no such
completion is claimed from this compatibility repair.
The post-verifier release audit remains 22/29, with the same seven failures
(`/tmp/oxide-post-verifier-release.json`); no production gate was closed.
The current-image checked-callback smoke also passes normal and ASan/UBSan
variants, including rejection of 3 signature, 6 static-contract, 5 argument,
12 result-type and 6 declared-parameter cases, plus mutable borrow checks
(`/tmp/oxide-current-checked-callback.json`). This is focused fixture evidence;
it does not establish complete callback conformance or migrate the server.
The broader current-image compiler smoke fails while compiling `hello.oox`
under the default resource profile with `native-error: output budget exceeded`
(`/tmp/oxide-current-compiler-image-smoke.err`, line 59 in the smoke). Earlier
bootstrap and focused callback passes do not establish this default-profile
compiler path. The compiler-image smoke now explicitly selects the compiler
profile for C-generating compile, lower, run and build checks, consistent with
the staged launcher; its separate default-profile callback rejection remains
tested. The full revised smoke passes
(`/tmp/oxide-current-compiler-image-smoke-fixed.json`). Default-profile hello
compilation still exceeds the output budget; this test correction does not
change that behavior or establish default-command production readiness.
The revised smoke verifies relocated-image bytecode and C reproduction,
compile/bytecode/lower/run/build on local fixtures, and a compiler self-build
without invoking the Rust launcher. It explicitly reports physical-resource
acceptance as false and does not establish clean-host or production acceptance.

Rejected candidate: an indexed normalization probe saved 810,213 instructions
but introduced an extra JSON container allocation. With 1,022 retained JSON
objects, the original normalization succeeds and the candidate fails with
`JSON container budget exceeded`. The candidate is removed; the native pressure
test is retained. Evidence: `build/verification/rejected-flow-normalize-map/`
and `build/verification/flow-normalize-map/candidate-cost.json`.

Current working checkpoint: the compiler skips directly to function declarations
for return-type lookup, and the native backend emits shorter metering statements.
The real bootstrap entry lowers to 2,082,745 bytes under the unchanged 2 MiB
limit. A 35-case lookup differential test, the native backend execution test,
and the native report-alias selection test pass. Report generation reuses
identical image payload grants while checking each expected input digest; an
explicit original grant takes precedence over its alias. The native selection
regression hashes the selected payload and confirms a corrupt original is
selected over a valid alias. The current focused alias regression passes
(`/tmp/oxide-current-bootstrap-alias-tests.log`).

The full 20-stage bootstrap passes locally on macOS arm64, including exact native
regeneration and nested-import execution; physical-resource acceptance is not
claimed. Evidence: `build/verification/short-tick/bootstrap-current.json`. The
staged compiler pipeline also passes exact self-reproduction and eight retained
executions; producer `build/verified-pipeline-SrVz9q`, receipt
`c63cdac083d47787ab51c5cc6ceea780c6a7aacbf86d7d1f69951075e730111a`.
Fresh admission remains 141/146 with the same five budget failures. The current
compiler-body diagnostic is 84,561,883 steps, 4,561,883 over budget and 7,930
above the preceding checkpoint. The frame profiler supports the shorter tick
syntax, including rejecting markers appearing only in data; all 23 profiler tests
pass. Native package verification passes both
profiles, reproducing 243 artifacts (30,853,111 bytes per profile) and ten
refusal checks; all 413 package tests pass.
The updated staged launcher subsequently passed native package verification in
both optimized and sanitizer profiles: 243 artifacts reproduced per profile,
with ten refusal checks. Evidence: `/tmp/oxide-package-after-serve.json`.
The read-only release audit remains 19/29 with ten failures; a fresh local `release-audit` confirmed the same ten
failures after the launcher change (log: `/tmp/oxide-current-release-audit.log`).
After refreshing the local LSP metadata for the current package, the latest
read-only audit passes 20/29 checks; the LSP metadata check now passes and nine
failures remain (`/tmp/oxide-release-audit-after-lsp.log`). This fixes stale
editor evidence only and does not close the zero-Rust or production gates.
The local security audit subsequently passed all 29 checks with no warnings;
its source-bound report now passes the release audit, which records 21/29 checks
passed and eight failures (`/tmp/oxide-release-audit-after-security.log`). This
is local security evidence, not a production security qualification.
The local host benchmark subsequently completed all 243 sources, and its
source-bound report passes the release audit: 22/29 checks now pass, with seven
failures (`/tmp/oxide-release-after-bench.log`). The benchmark uses the current
Rust-hosted path and does not qualify the zero-Rust runtime or production load.
The configured local load schedule completed six loopback requests with no
failures against the actual Rust-hosted application with model hydration skipped.
The source-bound report passes the release audit: 23/29 checks pass and six fail
(`/tmp/oxide-release-after-load.log`). This small local test is not production
load qualification. Server startup also performed its normal retention cleanup
and reported 1,432 removed terminal-job/progress entries
(`/tmp/oxide-local-load-server.log`); the listener was stopped after the test.
Default commands still use Rust and the full delivery
gates below remain open. No installation or deployment occurred.
The broad compiler suite finished 311 passed, 2 failed, 23 ignored after its
initial default-stack attempt overflowed. Both failures were stale historical
source-shape fixtures: scope dispatch now reconstructs its historical prefilter
from the unbatched path, and initializer matching accounts for current indentation.
Both focused reruns pass. Logs are in `build/verification/short-tick/`. The explicitly run ignored native scope
dispatch comparison also passes with address/undefined sanitizers.
A full post-fix compiler suite with a 64 MiB test-thread stack and four threads
finished 312 passed, one failed, 23 ignored. The sole failure exceeded the
30-second flow projection deadline under parallel load; its isolated rerun passed
in 21.33 seconds. This is not a fully passing suite run. Logs are retained in
`build/verification/short-tick/`.
The subsequent serial compiler-filtered suite passed: 313 passed, zero failed,
23 ignored, with `RUST_MIN_STACK=67108864` and one test thread. The previously
timed-out projection test passed in that run. Log: `/tmp/objective-oxide-compiler-serial.log`.
The separately invoked ignored native full-string lexer versus VM comparison also
passed locally (one test, zero failures); log: `/tmp/objective-oxide-native-lexer.log`.
The staged-compiler entry measures 93,075,287 steps, 13,075,287 over budget;
its largest costs are call validation, flow parsing and lexing. Evidence is in
`build/verification/short-tick/staged-cost.json`.
The `oox-native.oox` entry measures 97,242,546 steps, 17,242,546 over budget,
with the same three leading shared costs. Evidence:
`build/verification/short-tick/native-entry-cost.json`.
Semantic parity remains incomplete: the linked checker now rejects a known
non-Result literal, direct function call or known static-call operand in `try`,
including `try number()` and `try Number.add(1, 2)`. The static-call change has
focused VM/reference coverage and a passing current-source 20-stage native
bootstrap with exact regeneration and nested-import execution
(`/tmp/oxide-static-try-bootstrap.json`); physical resource acceptance remains
false. The refreshed staged pipeline passes self-reproduction and eight retained
executions (`build/verified-pipeline-FK8Msl`, receipt
`7d025067e6aa28f47983962c21ba854f8f94b1f26114b0e81cf065d1b521bba2`). Its
package verification reproduces 243 artifacts in both profiles and passes ten
refusal checks (`/tmp/oxide-static-try-package.json`); the entry sweep remains
138/146 with eight budget failures (`/tmp/oxide-static-try-sweep.json`). These
checks do not establish linked typechecking. Earlier release reports predate it.
The checker now also compares literal `Result.ok`/`Result.err` payloads against the
enclosing return type, including rejecting propagation into `Unit`. This newer
compiler edit passes focused reference tests, native self-reproduction, a local
build and the 20-stage native bootstrap with exact regeneration and nested-import
execution (`/tmp/oxide-literal-result-bootstrap.json`); physical resource
acceptance is false and the staged package verification still predates the edit.
The focused characterization confirms matching valid and incompatible error propagation
for direct function calls, including nested `Result` types and enclosing method
return types. Other operand forms still need full checking; this focused change
is not a parity pass or a release qualification. Bytecode generation also now
handles `try` on local results, static calls and message expressions; a VM test
executes success and failure propagation for all three forms. Native compiler
self-reproduction also passes in normal and sanitizer profiles for this source
(`/tmp/oxide-try-operands-self.json`). The C backend now has a candidate Result
representation, constructors, propagation and selectors. The current-source
`scripts/native-try-result-smoke.mjs` passes normal and sanitizer execution for
success and failure propagation plus all four selectors. A native pressure
harness also preserves a nested Result containing an allocated string across
1,200 Result allocations and collection, in both profiles
(`/tmp/oxide-native-result-pressure.json`). Native generic signature checks now
validate active payloads recursively; nine parameter and return cases, including
invalid propagated errors, pass in both profiles, and five malformed signatures
are refused (`/tmp/oxide-result-signatures-return.json`). Broader
type and collector cases, full bootstrap and package qualification remain outstanding.
Current-source compiler and backend C self-reproduction pass
(`/tmp/oxide-result-current-self.json`), and the local package build succeeds.
The subsequent native bootstrap initially failed stage 12 because generated entry
C was 2,115,053 bytes, above the 2 MiB limit. Shortening repeated frame references
reduced it to 2,055,430 bytes without increasing that limit. The refreshed
20-stage native bootstrap passes exact native and entry regeneration and nested
execution (`/tmp/oxide-short-bootstrap.json`); physical resource acceptance
remains false. The updated staged pipeline also passes exact self-reproduction
and eight retained executions, with receipt
`319e6d7fec667bd4bc67a78d85992935d38d85ff055fc35ac868b7c06df10776` in
`build/verified-pipeline-4kyT8E` (`/tmp/oxide-result-pipeline.json`). Native
package verification reproduces all 243 bytecode artifacts in both normal and
sanitizer profiles, with ten refusal checks (`/tmp/oxide-result-package.json`).
That package test does not execute linked typechecking, lower all artifacts, or
execute applications. Result conformance and full package qualification remain open.
The current-source entry sweep accepts 138/146 entries; eight exceed the fixed
80 million instruction budget, including three compiler-driver entries that
previously passed. This is a regression from 141/146, not a completed gate.
The current compiler-body diagnostic reaches 86,731,629 instructions, 6,731,629
over budget (`/tmp/oxide-result-entry-cost.json`); the sweep is recorded in
`/tmp/oxide-result-entry-sweep.json`. The diagnostic does not run typechecking.
These measurements predate the later native Result selector and display changes.
The refreshed staged pipeline passes exact self-reproduction and eight retained
executions (`build/verified-pipeline-mObkMy`, receipt
`0c97965aa88bf17b1a82c0fe9a85e9f1ba0d67e4982a607540e6d74e3898d9a2`,
`/tmp/oxide-current-pipeline.json`). A fresh sweep with this receipt confirms
138/146 entries admitted and the same eight instruction-budget failures; graph
policy checks pass in both normal and sanitizer profiles
(`/tmp/oxide-current-entry-sweep.json`). The matching current compiler-body baseline
is 86,733,067 instructions (`/tmp/oxide-current-entry-baseline.json`). An isolated
no-read flow shortcut measured 87,179,363, a 446,296-instruction regression;
it was not promoted or semantically qualified (`/tmp/oxide-no-read-flow-cost.json`).
Before the method-return and bytecode changes,
the compiler passed the
local 20-stage native bootstrap, including exact native and entry regeneration
and nested-import execution; physical resource acceptance remains false. Evidence:
`/tmp/oxide-try-bootstrap-final.json`. The refreshed local build reproduces 243
package bytecode artifacts in the release audit, which still reports 19/29 checks
passed and ten failures (`/tmp/oxide-try-release-audit.log`).
The explicitly run compiler condition-pass production compilation comparison
passes for the current compiler and staged compiler inputs: generated bytecode
matches the historical condition-pass reference, at 21,176,853 and 25,401,727
VM steps respectively. This comparison does not verify native self-reproduction.

A short-circuit lexical-operation dispatch candidate regressed the compiler-body
diagnostic to 84,605,939 steps (44,056 worse). It was not promoted or semantically
qualified; evidence is in `build/verification/rejected-lexical-prefix/`.
Skipping class-name lookup after a known function call likewise regressed the
same workload to 84,563,949 steps (2,066 worse) and was rejected without semantic
qualification. Evidence is in `build/verification/rejected-linked-short/`.
Caller profiling attributes 1,834,228 of 2,144,827 `CompilerLocalFlow.has`
ticks to state normalization. This diagnostic is not a production measurement;
it identifies normalization membership as the next shared optimization target.
Evidence is in `build/verification/flow-normalize-callers/profile.json`.
An identity-state shortcut for normalization regressed the ordinary workload to
84,608,333 steps (46,450 worse); it was rejected without semantic qualification.
Evidence is in `build/verification/rejected-flow-identity/`.
Inlining the existing membership search inside normalization instead measured
84,599,215 steps (37,332 worse). It was rejected without semantic qualification;
evidence is in `build/verification/rejected-inline-flow-membership/`.
Allowing the existing bitset solver for four-instruction frames instead of eight
measured 84,553,496 steps, saving only 8,387 and closing no admission failure.
The candidate is deferred without semantic/resource qualification; evidence is
in `build/verification/deferred-small-bitset/`.
Caching the raw normalization input as well as its result increased the full
workload to 84,606,347 steps (44,464 worse). It was not promoted or semantically
qualified; evidence is in `build/verification/rejected-normalize-input-cache/`.
Replacing lexer punctuation membership with the mutable symbol map increased
the full workload to 84,613,303 steps (51,420 worse) and could change behavior
if that map is modified. It was rejected without semantic qualification; see
`build/verification/rejected-lexer-symbol-map/`.

Earlier attempts and their evidence are retained in
`build/verification/function-return-skip/` and `build/verification/short-tick/`.
An isolated entry-checker candidate reusing the merged token stream measured
84,555,669 steps, 6,214 fewer than the 84,561,883 baseline. It still exceeds
the 80 million limit and was not promoted or resource-qualified. The candidate
and diagnostic output are `/tmp/oxide-entry-reuse.oox` and
`/tmp/oxide-entry-reuse-cost.json`; these temporary files are diagnostic only.
Caller profiling of `hasDeclaredName` attributes 576,969 ticks to bytecode
emission (`bytecodePush`), 564,935 to member registration, and 368,399 to
self-field validation, out of 2,736,619 total. The linked-local-name scan
accounts for only 55,824. Prioritize the former callers when looking for a
shared reduction. Diagnostic evidence: `/tmp/oxide-name-caller.json`.

Current runtime/compiler change: [deferred JSON ordering](native-json-deferred-order.md)
passes 2,304 reference comparisons per native profile, exact 65,536-field capacity
and next-entry refusals, and all ten native JSON regression tests. Local compiler/
backend self-reproduction passes. Promoted-source confirmation measures
84,553,953 instructions, saving 798,185 and leaving 4,553,953 above the unchanged
limit. The current pipeline passes 112 checks and eight retained executions.
The separate linked-policy driver costs 88,041,118 instructions, 8,041,118 above
the limit; its largest attributed functions are flow parsing (5,218,040), call
validation (5,152,852), and lexing (4,914,491). Its current-source diagnostic is
`build/verification/native-json-deferred-order/linked-policy-cost.json`.
The compiler-capture driver takes 94,636,942 instructions, 14,636,942 over the
limit; function return-type lookup alone accounts for 3,917,456. Its diagnostic
is `build/verification/native-json-deferred-order/capture-cost.json`.
Build passes for 243 sources/four models; native package verification reproduces
all artifacts (30,845,674 bytes/profile), both publication profiles and ten refusal
checks pass. Fresh admission remains 141/146 with the same five budget failures.
Producer: `build/verified-pipeline-dTcl3s`, receipt
`dfc988a86dd1ff069cbc87cf6a1063930a49d932c262ce4291bf63507d993436`.
The read-only audit is 19/29 with the same ten failures; compiler self-reproduction
and all 243 package artifacts pass. All 413 package tests pass. Older retained producers below
cannot qualify this changed backend. No production gate closes.

Last qualified change: [fixed flow-operation lookup](compiler-flow-operation-index.md)
passes 1,108 graph/state comparisons and 554 comparisons in each native profile,
including long keys. Exact local compiler/backend self-reproduction passes.
The full diagnostic measures 85,352,138, saving 290,868 against the qualified
checkpoint below; the confirmed gap is 5,352,138 above the unchanged limit.
The current-source pipeline passes 112 checks and eight retained executions.
Build passes for 243 sources/four models; native package verification reproduces
all artifacts (30,842,509 bytes/profile), both publication profiles and ten refusal
checks pass. Fresh admission improves to 141/146: the compiler import-lexer driver
now passes, leaving five budget failures. Producer: `build/verified-pipeline-1ULRff`,
receipt `0c59cf9253454ff96ba22bd5990c896ede331f025dc63dd9db900eb78f5469ad`.
All 413 package tests pass. The read-only audit remains 19/29 with the same ten
failures; compiler self-reproduction and package artifact checks pass. Evidence:
`build/verification/compiler-flow-operation-index/`. The retained producers below
predate this compiler change. No production gate closes.

Last qualified compiler change: [exact-stop dispatch and final-row bitset guards](compiler-stop-dispatch.md)
passes 265 scanner comparisons in both native profiles, 678 preparation/state
comparisons and all ten flow regression tests. Exact local compiler/backend
self-reproduction passes. Its full diagnostic measures 85,643,006, saving 377,709
against the last qualified checkpoint. The current pipeline passes 112 checks
and eight retained executions. Build passes for 243 sources/four models; native
package verification reproduces all artifacts (30,830,299 bytes/profile), both
publication profiles and ten refusal checks pass. Fresh admission improves to
140/146: compiler lexer-chunks and return-scan drivers now pass; six budget
failures remain. Producer: `build/verified-pipeline-cM34Mg`, receipt
`394f4d8242ab21a7efe9a3eae3a850ae04546e0cd0eafbdf3dfa02daa06a5349`.
All 413 package tests pass. The current read-only audit remains 19/29 with the
same ten failures; compiler self-reproduction and all package artifact checks
pass. Earlier retained producers below cannot qualify this changed compiler.
Evidence: `build/verification/compiler-stop-dispatch/`. No production gate closes.

Last fully qualified checkpoint: [bounded short-string character membership](native-short-members.md)
passes 266,000 frozen-reference/oracle comparisons in both native profiles and
exact local compiler/backend self-reproduction. Its disposable full workload
probe saves 540,015 instructions; promoted-source confirmation measures
86,020,715, saving 539,033 and leaving 6,020,715 above the existing limit.
The current-source pipeline passes 112 checks plus eight retained executions.
Build passes for 243 sources/four models; all 413 package tests pass. Native
package verification reproduces all 243 artifacts (30,839,644 bytes/profile),
both publication profiles and ten refusal checks pass. Fresh admission is still
138/146 with the same eight budget failures. Producer:
`build/verified-pipeline-PPMAn2`, receipt
`342da041078bce14f7d3d3cc228d9f581970274d4629c4582a15b310c6130e7e`.
The early flow-row projection experiment was rejected after a full-workload
regression despite improving its isolated pressure case. No production gate closes.

The preceding canonical language-VM signature validation checkpoint passes
659 reference comparisons and 28 loader/refusal/reset cases across source,
bytecode and both native profiles. See [signature validation](scalar-signatures.md).
The new helper adds a package source, but no executable entry. Current-source
requalification passes the 243-source/four-model build, 112 compiler pipeline
checks, eight retained executions and native package reproduction/publication in
both profiles (30,834,734 artifact bytes each, ten refusal checks). Fresh entry
admission remains 138/146 with the same eight budget failures. The producer is
`build/verified-pipeline-QjZg5q`, receipt
`d68058aa73fe6f3e8ad8cf8dba36645b8b327069020ee8f39f805ab8d105584c`.
All 413 package tests pass with zero failures.
Checked callback dispatch and value guards remain open; no delivery gate closes.
The new read-only audit is 19/29: the prior seven failures remain, and the old
release manifest still records 242 sources/IR/bytecode artifacts rather than
243. These three additional stale inventory checks are not new runtime failures.
No release refresh, installation or deployment was performed.

Feature expansion is frozen. Work proceeds in this order:

1. Clear the eight current native compiler admission failures at the existing budget,
   then finish semantic/ownership conformance and actual application execution.
   Recheck the current package before relying on earlier acceptance counts.
2. Close the existing runtime/provider contracts needed by the declared package;
   include checked callbacks, private-provider integration and failure recovery.
   Do not add unrelated language or product features.
3. Make normal build/run/test/serve and package commands use that verified
   zero-Rust path, and prove this on a host without the Rust engine.
4. Qualify current Linux/macOS bundles, clean-host operation, upgrade/rollback
   and recovery. Installation/deployment remain excluded by existing authority.

The current release audit is 19/29: seven source-bound report/boundary/installation
checks fail, and the release manifest has three stale source/artifact counts.
The preceding fully refreshed audit was 28/29. Neither count represents
a percentage of the zero-Rust product completed. All four delivery gates below
remain open. Reports should be regenerated together after the compiler work
stabilizes, rather than treating metadata refresh as closing a product gate.
The current compiler task is native admission. Earlier rejected experiments
are [historical evidence](compiler-experiment-history.md), not the active queue.
Do not unconditionally append a newline in `hasDeclaredName` to avoid its
terminator check: an already terminated maximum-size record list would require
an additional allocation and could change the existing size-limit behavior.
An isolated flow projection candidate skips parsing `push_` and `call` rows;
it is saved in `build/verification/deferred-flow-prefix/candidate.oox` and is
not promoted. Native profile comparison passed, but the existing flow-operation
test's relative performance assertion failed (188,535 versus 188,568 steps).
The compiler-body diagnostic regressed to 85,086,759 steps, 532,806 above the
84,553,953 control, and still exceeds the 80-million limit. Reject this approach;
resource-limit behavior and changed error ordering were not qualified.

The earlier [native cursor stop-list cache](native-cursor-stop-cache.md) checkpoint
completed qualification. Frozen-reference tests pass 687,500 membership
comparisons and cursor-state checks in optimized and sanitizer profiles. Paired
O2 diagnostics with inlining disabled complete at 87,520,191 for the control and
86,559,748 for the current implementation, saving 960,443 instructions. These are not the
older ordinary-build baseline. Generated-function prototypes also now prevent
C inlining: a compiler-body build that timed out at normal O2 completes in 29
seconds with those boundaries. Exact compiler/backend bytecode and C reproduction
passes with local O0 bootstrap executables; O2 compiler/backend output matches it.
The isolated normal pipeline passes 112 checks and eight retained executions.
Build passes for 242 sources/four models and all 413 package tests pass. Fresh
admission remains 138/146 with the same eight budget failures; the diagnostic
gap is 6,559,748 instructions over the unchanged 80-million limit. Isolated native
package verification passes both profiles, both publication checks and ten refusal
checks, reproducing 242 bytecode artifacts (30,654,951 bytes per profile). Its first
concurrent attempt timed out during sanitizer publication; the failed report is
retained. No production gate has closed.

## Earlier native cursor stop-list checkpoint

The bounded stop-list cache and generated-function boundaries are documented in
[native cursor stop-list caching](native-cursor-stop-cache.md). Frozen-reference
tests pass 687,500 membership comparisons plus cursor-state and lifetime cases in
both native profiles; 26 profiler tests pass. The fresh producer is
`build/verified-pipeline-SJ7kyd`, receipt
`71d6438b0ecd51970333536c33c6768a44ddee999a807b018dcc42bc9cfb1a56`.
Compiler `.oox` source is unchanged at SHA-256
`247aa4d544e51bcf57ee83b2ef6b0b9204c5c7f6e6c7312b301b1876e362a1c1`.
Native C backend source SHA-256:
`010b8f5da2dca31fe1e4e5c17df892aeeb2322e0c7fa107244f64a003724d11d`.
Evidence: `build/verification/native-cursor-stop-cache/`.
Normal compilation and sanitizer publication timed out during concurrent runs;
the isolated pipeline and isolated native package verification both pass under
unchanged deadlines. Package verification does not lower and execute every
application artifact. No installation, deployment or live-provider
call occurred. All four production gates remain open.

## Earlier compiler checkpoint: batched return headers and positive receiver-index hits

Return-type discovery now advances directly to `arrow`, `lbrace` or `semicolon`
with the existing token cursor, then reads the same type token. It replaces the
row-by-row loop and repeated two-name membership checks. Receiver validation
uses positive hits from its existing class-arity JSON table for canonical
selectors. Index misses and CR/LF selectors still use the original name-list
path, preserving prefix fallback, duplicate publication and malformed-table
failure behavior. No new cache, native primitive or capacity limit was added.

Frozen return-header tests pass 484 cases and 20 cases in each optimized and
sanitizer native profile. Receiver tests pass 672 queries, including eight fatal
outcomes, with 40 native queries plus matching fatal executions in each profile.
The compiler run passes 307 tests; its one old return-scan fixture initially
expects the removed loop text. That fixture now compares the frozen old loop
against production and its independent expected-value model; all 513 cases pass
on rerun, including the long-header work-reduction check. There are 23 existing
ignored compiler tests. Exact executable bytecode/C self-reproduction, all 112
pipeline checks and eight retained executions pass. Build passes for 242
sources/four models, and all 413 package tests pass. Optimized/sanitizer package
profiles each reproduce 242 artifacts (30,647,086 bytes), with ten refusals.
The fresh release audit remains 22/29: source-bound reports and the release
digest need refresh, and installation consistency fails. They were not
regenerated merely to improve that metadata count during admission work.

The ordinary fresh-producer diagnostic measures **87,523,798 instructions**,
saving **1,637,052** against 89,160,850. Admission remains **138/146**, with the
same eight budget failures. The unchanged 80,000,000 limit still leaves a
diagnostic gap of **7,523,798** instructions. All four production gates remain
open, including full compiler semantics and default zero-Rust operation.

An optional [caller profiler](native-caller-profiling.md) now locates expensive
helper callers; its 26 tests cover native/sanitizer attribution and strict
accounting. It is not used for resource comparisons: extra profiling literals
can shift pointer-hashed native cache collisions. The ordinary control reproduced
the previous qualified count exactly. Evidence is retained separately under
`build/verification/native-caller-profile/`.

Current producer: `build/verified-pipeline-5PS37b`, receipt
`dc7087b5b3ffca81a221d595da14f78720f39fea85a43eb9371e21c08ddff628`.
Compiler source SHA-256:
`247aa4d544e51bcf57ee83b2ef6b0b9204c5c7f6e6c7312b301b1876e362a1c1`.
Evidence: `build/verification/return-receiver/`.
No installation, deployment, live-provider call or image export occurred.

## Earlier compiler checkpoint: direct flow conditions and queue completion

Flow analysis now branches directly on the existing Boolean predicates instead
of calling its separate negation method for those conditions. The bitset and
string-state solver loops call their final read checks when their queues become
empty, and bitset preparation returns directly after its name cursor empties.
Graph construction, diagnostic priority, state publication and the original
instruction/update limits are preserved. The negation method remains available
for the other existing callers. No new native primitive or cache was added.

Frozen graph/diagnostic comparisons pass 1,580 cases. Optimized and sanitizer
native profiles pass 36 comparisons each, including bitset/string states and
Unicode whitespace. The full compiler run passes 304 tests; two checks initially
fail because their shared fixture expects a local index declaration before the
solver. The fixture now compares the current queue layout with its frozen old
scan, and both affected reruns pass, including 312 collected-target cases.
There are 23 existing ignored compiler tests. Exact executable bytecode/C
self-reproduction, 112 pipeline checks and eight retained executions pass.
Build passes for 242 sources/four models, and all 413 package tests pass.
Both native package profiles reproduce all 242 artifacts, with ten refusals.
The current release audit remains 22/29: the release digest and source-bound
reports need refresh, and installation consistency fails. Reports were not
regenerated merely to improve that count during compiler admission work.

Fresh full-workload cost is **89,160,850 instructions**, saving **282,502**
against 89,443,352. Admission remains **138/146**, with the same eight budget
failures. The unchanged 80,000,000 limit still requires **9,160,850** instructions
to be removed. All four zero-Rust production gates remain open. The punctuation
scanner and extra row-prefix filter were rejected after measuring regressions;
their evidence is recorded in [experiment history](compiler-experiment-history.md).

Current producer: `build/verified-pipeline-Lc8knl`, receipt
`3238ba0cd2af6ed85c78948181dd9f135c2f081614d39d66bb069dc9f3f79076`.
Compiler source SHA-256:
`fb328deb74cce47c240d7ecef28c57214eff49a7c589f3e3da765f3bab816edc`.
Evidence: `build/verification/flow-direct-conditions/`.
No installation, deployment, live-provider call or image export occurred.

## Earlier compiler checkpoint: reuse the existing flow label index

Flow graph construction and jump-target validation now query `self.labels`,
the index already populated for every label, instead of scanning `labelNames`.
Label-name records, graph fields, diagnostic priority and all instruction/update
limits are preserved. No cache, new capacity limit or host primitive was added.

Frozen comparisons pass 696 diagnostic/graph-state cases, including repeated
objects, unusual whitespace, Unicode/NUL labels, duplicate/missing targets and
instruction boundaries. Optimized and sanitizer native comparisons each pass
26 cases. The complete compiler run passes 302 tests; two tests initially fail
because their shared fixture expects the old target-lookup expression. The
fixture now recognizes the new expression while retaining its frozen old scan;
both reruns pass (312 collected-target cases and the operand-filter regression).
There are 23 existing ignored compiler tests. Exact executable bytecode/C
self-reproduction, 112 pipeline checks and eight retained executions pass.
Package build passes for 242 sources/four models, and all 413 package tests pass.
Native optimized/sanitizer profiles each reproduce 242 artifacts, with ten
refusal checks. The current release audit remains 22/29: source-bound reports
and the release digest need refresh, and installation consistency still fails.
Reports were not regenerated merely to improve that metadata count during
ongoing compiler admission work.

Fresh full-workload cost is **89,443,352 instructions**, saving **599,967**
against 90,043,319. Admission remains **138/146**, with the same eight budget
failures. The unchanged 80,000,000 limit still requires **9,443,352** instructions
to be removed. All four zero-Rust production gates remain open.

Current producer: `build/verified-pipeline-cWryhP`, receipt
`47ed582431d674eaa926a394c8b12da9de2867450eec580ace8bef77b0244a4b`.
Compiler source SHA-256:
`0415411472cf38ea7b390be968b8cc26392c8b3a1f32b6a564f43fa3862e65a4`.
The compiler's two whitespace-only diff errors are fixed; broader formatting
qualification remains open. Evidence: `build/verification/flow-label-index/`.
No installation, deployment, live-provider call or image export occurred.

## Earlier compiler checkpoint: message scope capture without unused initializers

Message-return validation now uses a dedicated `validationMessageScopeAt:`
capture. It clears scratch local state and retains exactly the same scope and
cursor endpoint, but batches ordinary tokens through `let` declarations instead
of building an initializer index that return validation discards before querying
expressions. The general `validationScopeTokenAt:cursor:` contract is unchanged.

The complete compiler filter passes **302 tests, zero failures**, with 23
existing ignored tests. Frozen comparisons cover 87 scope/cursor cases and 538
return-check observations across shadowing, assignments, nested scopes and object
reuse. Independent native comparisons pass 30 source cases in each optimized
and sanitizer profile, with assertions requiring both accepted and rejected
cases to reach return checking. Exact executable bytecode/C self-reproduction,
112 pipeline checks and eight retained executions pass.

Fresh full-workload cost is **90,043,319 instructions**, saving **269,882**
against 90,313,201. This modest gain still leaves **10,043,319** instructions
above the unchanged 80,000,000 production limit. The fresh sweep remains
138/146, with the same eight budget failures. It is not an admission pass.
Package build passes for 242 sources and four models; all 413 package tests
pass. Optimized and sanitizer native profiles each reproduce all 242 package
artifacts, with ten refusal checks. Package verification is recorded separately
under `build/verification/message-scope/`. The current release audit passes
22/29, failing `release_package_digest`, `bench_report`, `load_report`,
`security_report`, `runtime_boundary`, `install_manifest` and `lsp_info`.
The previous 28/29 audit is historical until reports are refreshed for this
source; all four zero-Rust production gates remain open.

Current producer: `build/verified-pipeline-g7jIPx`, receipt
`a1ee706c35d674947f4b83678a977fc27aade0a665b32bca190ef9d1027514ac`.
Compiler source SHA-256:
`a674b131ab292b905ff4c9c13a7461c0db7af22608874ccee312047bdce21d36`.
No installation, deployment, live-provider call or image export occurred.

## Earlier compiler checkpoint: declaration field reuse and linked policy fusion

The compiler now primes its existing source-bound field-type memo while parsing
declarations, rather than rescanning class bodies for the first field lookup.
Retention remains bounded to 512 entries, 128-byte keys and 256-byte types;
overflow uses the unchanged lazy scanner. First-class/first-field behavior,
source replacement and CRLF token input are covered by frozen comparisons.
Unknown-function discovery and unsupported-call checking now share one cursor,
while preserving unknown-function diagnostic priority and the old cursor endpoint.

Fresh native measurement is **90,313,201 instructions**, saving **3,623,720**
against the previous qualified compiler. The unchanged production limit is
80,000,000, leaving **10,313,201** instructions to remove. Fresh admission is
still **138/146** with the same eight budget failures. This closes no production
gate; the four-gate critical path above is unchanged.

Exact executable bytecode/C self-reproduction and all 112 pipeline checks plus
eight retained executions pass. Focused tests pass 500 field observations,
480 native comparisons in each optimized/sanitizer profile, 588 fused-policy
cursor cases and 20 combined diagnostic observations. The broader compiler run
passed 299 tests with 23 existing ignores; one legacy test initially failed
because it extracted the removed standalone scan by source location. Its frozen
standalone oracle now compares against the production fused path, and its rerun
passes 1,316 cursor cases and 27 integrated diagnostic cases. Package build
passes for 242 sources and four models, and all 413 package tests pass. Native
optimized/sanitizer package profiles each reproduce 242 artifacts (30,607,567
bytes), with ten refusal checks. Native hosts pass 108 checks and 14 refusals.
Benchmarks, security, editor metadata and six localhost requests pass. Verified
local release evidence refresh passes; the fresh release audit remains 28/29,
with only `install_manifest` failing. This audit result does not close any of
the four zero-Rust production gates. Evidence
is recorded in `build/verification/declaration-field-priming/`.

Current producer: `build/verified-pipeline-L1qRCK`, receipt
`156aeb4a85f8956a953a8ff42b52ff664511231d96ce9ba892a7a9e636bccb42`.
Compiler source SHA-256:
`187df61c7977ce1f8347335f32868dbb0eab69684006f997c181e8fdbcac42f9`.
No installation, deployment, live-provider call or image export occurred.

## Earlier compiler checkpoint: bounded frame names and smaller bitsets

The previously deferred frame-local name index, opcode parsing filter and
smaller-frame bitset selection are now integrated and verified together. The
name index is complete only up to 512 names of at most 128 UTF-8 bytes each;
overflow switches the entire frame back to the original membership lookup.
All original instruction rows still reach flow validation. Bitsets now select
canonical eligible frames from eight retained instructions and one name, with
the existing 63-name/8,192-byte bounds. Instruction/update limits are unchanged.

Frozen comparisons pass 190 name/frame cases and 784 bitset diagnostics. An
independent native frozen-reference test passes all 190 cases in each optimized
and sanitizer profile. The complete compiler filter passes 295 tests (23 existing
ignored cases); the additional native test passes separately. Exact executable
bytecode/C self-reproduction and a fresh pipeline pass 112 checks plus eight
retained executions. Build passes for 242 sources/four models, and all 413
package tests pass. Both native package profiles reproduce 242 artifacts
(30,525,637 bytes each), with ten refusals. Native hosts pass 108 checks and 14
refusals through the new producer.

Current-source cost is 93,936,921 instructions, saving 1,392,947 against the
previous qualified 95,329,868. Admission remains 138/146, with the same eight
budget failures and no regressions. The remaining gap is 13,936,921 instructions;
profiling and admission are separate evidence. Full semantic/platform gates
remain open. Benchmarks, six local requests, security and editor checks pass.
Verified release refresh completes; a fresh audit remains 28/29 with only the
installation consistency failure. All 619 installed files remain unchanged.
Formatting qualification also remains open; diff hygiene flags two whitespace-only
lines in the frozen compiler candidate. No formatting-clean claim is made here.
Evidence: `build/verification/release-focus/`; producer
`build/verified-pipeline-w1CgKm`, receipt
`b768a5d1324c71604b69d942e43be9cf9186cbd72191453e4e479ed90c11ea14`.

## Release checkpoint: verified local evidence refresh, 28/29

`bin/oox release-refresh` now separates local evidence regeneration from
installation. It verifies current compiler self-reproduction, all package
artifacts and existing source-bound reports before rewriting the six stale
package/count fields and runtime-boundary record. Existing release identity and
status must already pass, and unknown/future failed gates block writes. Package
digests before/after verification must agree. No audit criteria were relaxed.

All 25 release regression tests pass. The local command executable was rebuilt;
refresh completed successfully. A fresh unchanged 29-check audit now passes
28 checks; its sole failure is `install_manifest`: the installed command is not
the current host, bundled assets/package contents are stale, and source/harness/
asset counts are stale. All 619 installed files have identical before/after
hashes. No installation/deployment occurred. The new release record reflects
242 sources, 259 harnesses and 22 assets, replacing 173/238/19.

This improves local evidence consistency; it does not close any zero-Rust
production gate. The default host is still Rust-backed, and the remaining
installation gate is preserved. The unfinished signature-parser experiment was
archived under `build/verification/deferred-signature-parser/`; qualified runtime
source was restored exactly before this refresh. See
[refresh command](release-refresh.md) and `build/verification/release-refresh/`.

## Runtime checkpoint: child function values and invocation selectors

`ScalarVm` now loads declared function references, displays them, reports their
signature metadata and implements ordinary/borrowed invocation selectors.
Arguments retain source order and reference identity through the existing frame
lifecycle. Borrowed invocation rejects absent signatures or owned parameters
before the callback body. Checked `Function.invokeAs/invokeAsElse` contracts and
explicit-failure-only fallback recovery remain open work.

All 58 runtime fixtures and reuse recovery pass in source, reference bytecode,
optimized native and sanitizer profiles. All 80 scalar tests pass without
ignored cases, including the unchanged dispatch-cost bound. An initial placement
of function-reference dispatch before jumps exceeded that bound; the new branch
now follows existing primitive value instructions instead. The failed and final
passing reports are retained. The `.oox`-compiled host smoke passes 108 checks
and 14 refusals. Build passes for 242 sources/four models, all 413 package tests
pass, and both native package profiles reproduce 242 artifacts (30,487,132 bytes
each), with ten refusal checks. Benchmarks, six local requests, 29 security
checks and editor metadata pass. Release audit remains 21/29 with eight failures:
six stale metadata fields, runtime-boundary evidence and installation consistency.
All four production gates remain open; compiler source/producer are unchanged.
See [function values](scalar-functions.md) and
`build/verification/scalar-functions/`. No installation/deployment occurred.

## Runtime checkpoint: child Result values and try propagation

`ScalarVm` now implements child `Result.ok/err`, `isOk/isErr`, `valueOr:/errorOr:`
and `try_unwrap_or_return`. Payloads preserve binary values and mutable reference
identity. Wrapping uses raw nested value records, checks stack capacity before
composition, retains the native value byte boundary and caps nesting at 32.
Successful try unwraps; an error uses existing call-frame cleanup to return its
original Result. This does not add direct native-backend Result lowering.

The 46-fixture group passes source, reference-bytecode, optimized-native and
sanitizer execution plus reuse recovery. The complete scalar group passes 80
tests without ignored cases. The `.oox`-compiled configured/system host smoke
passes 104 checks and 14 refusals, including try propagation and stack refusal.
Build passes for 242 sources/four models; all 413 package tests pass. Both native
package profiles reproduce 242 artifacts (30,324,757 bytes each), with ten
refusal checks. Benchmarks, six local requests, security and editor checks pass.
Release audit remains 21/29 with eight failures: six stale metadata fields,
runtime-boundary evidence and installation consistency. All four production
gates remain open; compiler source/producer are unchanged.
See [Result contract](scalar-results.md) and
`build/verification/scalar-results/`. No installation/deployment occurred.

## Runtime checkpoint: child integer fallback parsing

`ScalarVm` now dispatches the existing `Number.parseOr` operation for child
programs, sharing its language-owned signed integer parser with strict
`Number.parse`. Invalid integer text falls back; type/stack/resource failures
remain errors. All 63 signed-boundary/fallback comparisons and five type/stack
refusals pass within the 35-fixture binary/runtime group, with reuse recovery in
source, reference bytecode, optimized native and sanitizer profiles. The broader
scalar group passes 80 tests without ignored cases.

The `.oox` compiler/native backend separately compile and execute the child in
configured/system VM hosts: 96 checks and 14 refusals pass across six profiles.
Build passes for 242 sources/four models; all 413 package tests pass. Optimized
and sanitizer native package coordination each reproduce 242 artifacts
(30,142,857 bytes), with ten refusal checks. Benchmarks, six local load requests,
29 security checks and editor metadata pass. Release audit remains 21/29: six
stale metadata fields, runtime-boundary evidence and installation consistency.
Compiler source/producer remain unchanged; all four production gates remain
open. See [integer parsing](scalar-numbers.md) and
`build/verification/scalar-parse-or/`. No installation/deployment occurred.

## Earlier compiler checkpoint: condition dispatch and first-row names

The experiment records below describe the period before integration in the
current compiler checkpoint above; they are not the active work queue.

Rejected flow-row filter: checking each projected row's first character before
operation parsing preserves all 204 graph/state/refusal comparisons, but raises
the combined workload from 93,928,807 to 94,722,553 instructions (793,746 worse).
The additional row dispatch outweighs avoided parsing. Candidate and focused
test were removed from active sources; evidence remains in
`build/verification/rejected-flow-row-filter/`. Do not repeat this per-row
first-character filter from component-cost assumptions.

A further deferred experiment expands existing bitset selection from at least
32 retained instructions/four names to eight instructions/one name. Canonical
name checks, 63-name and 8,192-byte bounds, instruction/update limits and string
fallback remain intact. All 784 diagnostic comparisons pass; retained-label
padding proves selection actually changes (20 reference versus 216 candidate
bitset executions). Earlier discarded padding was projected out and did not
prove the new path. Combined with the frame-local index below, native cost is
93,928,807 instructions, 320,111 fewer than the index candidate but still
13,928,807 over admission. It remains unpromoted pending a larger combined
reduction, native semantic qualification and exact self-reproduction. Evidence:
`build/verification/small-frame-bitsets/`. Production compiler/package sources
are unchanged by these experiments; the last package/release checks remain
413/413 and 21/29 respectively.

Deferred experiment (not a qualified compiler change): a bounded frame-local name
index plus a local-operation parsing filter matches 190 diagnostic comparisons,
including empty/NUL/Unicode names, implicit self, overflow fallback, whitespace,
unterminated frames and 4095/4096/4097 instruction boundaries. The index-only
variant measures 94,828,161 instructions (501,707 fewer than the qualified
95,329,868). The combined candidate measures 94,248,918 instructions, saving
1,080,950 (1.13%), but remains 14,248,918 over ordinary admission. Two attempts
reached the 170-second C build deadline. The completed serial retry used a
diagnostic that now allows ten minutes for C builds
only; entry execution deadlines and instruction budgets are unchanged. Candidate,
test output, complete cost report and timeout evidence are retained in
`build/verification/frame-local-index/`. All 28 diagnostic-tool tests and all
413 package tests pass; release audit remains 21/29 with the same eight failures.
Reuse this candidate when combining a larger measured pass reduction; do not
promote without native semantic and self-reproduction evidence. The default compiler remains at
the qualified checkpoint below.

Condition-keyword handling now runs only for non-identifiers, and nonempty name
queries compare the first logical row before canonical-record predicates. The
focused frozen comparisons pass 197 call-analysis cases and 1,800 name-boundary
cases. The combined pilot measures 95,329,868 instructions versus 95,984,397,
saving 654,529 (0.68%); ordinary admission remains unproven. Exact executable
bytecode/C self-reproduction and fresh pipeline bootstrap pass (112 checks plus
eight retained executable runs). Build passes for 242 sources and four models.
Compiler verification has 293 active passes across the suite and targeted reruns
(23 ignored). Initial process-group stress runs exceeded a one-second launch
budget; identical fixture bytecode and unchanged native adapter source ruled out
changed fixture compilation. Independent final checks completed sequentially: the fresh
producer matches 95,329,868 instructions; entry acceptance stays 138/146; native
message checks pass 434/434, native hosts pass 92 checks and 14 refusals, and both
native package profiles reproduce 242 artifacts (30,096,807 bytes) with ten
refusals. All 413 package tests, benchmarks, security/editor checks and six local
requests pass. Release audit remains 21/29.

Phase diagnostics locate a 1.35-second delay before fork returned, with the child
still before setup. The runtime correctly withheld exec and terminated it. The
group-race fixture now uses a five-second configured budget and passes all 1,000
measured successes and refusal profiles. A new deterministic one-second test
forces fork return 1.1 seconds late and verifies timeout, no payload execution,
closed barriers and reaping in optimized and sanitizer profiles. No production
deadline range or instruction limit changed; one-second startup/API-return
latency is not claimed. See [dispatch and name lookup](compiler-dispatch-name.md)
and [process semantics](native-process.md). All production gates remain open.

## Previous qualified compiler checkpoint: parameter-index batches

The function-parameter index and uncached lookup now skip to exact `fn` tokens.
All 4,608 repeated lookup/cache/cursor comparisons match. The isolated native
pilot saves 858,873 instructions (0.89%), from 96,843,270 to 95,984,397, still
15,984,397 above ordinary admission. Exact executable self-reproduction passes
for bytecode and generated C. Fresh pipeline bootstrap passes 112 checks and
eight retained executable runs; build passes for 242 sources and four models.
Compiler verification has 292 active passes across the suite and targeted reruns
(23 ignored). Historical cache/exhaustion performance tests retain unbatched
setups. The process-isolation stress fixture is prewarmed and now diagnoses
timeout/signal metadata; its 1,000 measured launches retain the original
one-second deadline. Cold-start latency remains outside that fixture's proof.
Final checks ran sequentially. The fresh producer matches the pilot at
95,984,397 instructions. Entry acceptance remains 138/146 with eight instruction
budget failures; all 434 native message checks pass. Native hosts pass 92 checks
and 14 refusals. Both native package profiles reproduce all 242 artifacts
(30,096,282 bytes), with ten refusal checks. All 413 package tests, benchmarks,
security, editor metadata and six local requests pass. Release audit remains
21/29: six stale release metadata fields, runtime-boundary evidence and
installation consistency fail. See [parameter batches](compiler-parameter-batches.md)
and `build/verification/compiler-parameter-batches/`. All four production gates
remain open. No installation, deployment or live-provider call occurred.

## Previous qualified compiler checkpoint: unsupported-call batches

The unsupported-call scanner now skips non-identifier token runs. All 649
refusal/cursor comparisons match; its pilot saves 516,901 instructions (0.53%),
measuring 96,843,270 against the prior 97,360,171 checkpoint. Exact executable
self-reproduction and fresh pipeline bootstrap pass (112 checks plus eight
retained runs). The local build passes for 242 sources and four models.

Compiler regressions have 283 passes plus eight deadline failures under heavy
host load; all eight pass serial reruns with unchanged deadlines (291 active
checks; 23 ignored). The fresh cost run initially hit the system C compiler
timeout while building its instrumented checker. An isolated retry under the
same limits passes and matches the pilot exactly at 96,843,270 instructions,
still 16,843,270 above ordinary admission. Entry acceptance stays 138/146 with
the same eight budget failures; 434 native message checks pass. See
[unsupported-call batches](compiler-unsupported-batches.md) and
`build/verification/compiler-unsupported-batches/`.

All 413 package tests, benchmarks, security, editor metadata and six local
requests pass. Native hosts pass 92 checks and 14 refusals. Both native package
profiles reproduce all 242 artifacts (30,094,032 bytes), with ten refusal
checks. Release audit remains 21/29: six stale release metadata fields,
runtime-boundary evidence and installation consistency fail. All four production
gates remain open. No installation, deployment or live-provider call occurred.

## Previous qualified compiler checkpoint: syntax token batches

Syntax diagnostic scanning skips irrelevant token runs through the existing
cursor operation. All 883 frozen diagnostic/cursor comparisons match. The fresh
self-reproduced producer measures 97,360,171 instructions, saving 1,369,583
(1.39%) from 98,729,754, still 17,360,171 above the ordinary limit. Entry
acceptance remains 138/146 with the same eight budget failures. Exact pipeline
bootstrap passes 112 checks and eight retained executable runs; native message
checks pass 434/434. See [syntax batches](compiler-syntax-batches.md).

Compiler verification has 289 active passes across the full suite and corrected
historical-filter retest (23 ignored). All 413 package tests pass. Both native
package profiles reproduce 242 artifacts (30,092,217 bytes), with ten refusal
checks; native hosts pass 92 checks and 14 refusals. Build, security, editor
metadata and six local requests pass. Benchmarks pass on retry after an initial
30-second deadline under concurrent qualification load; no deadline was raised.
The final release audit remains 21/29: six stale release metadata fields,
runtime-boundary evidence and installation consistency fail. All four production
gates remain open.

Evidence is retained in `build/verification/compiler-syntax-batches/`. No
installation, deployment, live-provider call or persistent image export occurred.

## Previous runtime checkpoint: explicit configuration forwarding

Configured/system hosts now accept explicit public and private name selections,
stage both snapshots before publishing, and refuse private-to-public forwarding,
duplicates and missing bindings. The source/bytecode regression passes eight
selection and rollback scenarios; all 80 scalar/runtime tests pass. Actual `.oox`
compiled native hosts pass the extended fixture checks in optimized and sanitizer
profiles (92 checks and 14 refusals). See [forwarding contract](scalar-forwarding.md).
Build (242 sources/four models), all 413 package tests, benchmarks, security,
editor metadata and six local requests pass. Both native package profiles
reproduce all 242 artifacts (30,089,457 bytes), with ten refusal checks.
The refreshed release audit remains 21/29: six stale release metadata fields,
runtime-boundary evidence and installation consistency fail. The compiler
measurements below remain the prior checkpoint.
Default CLI migration and all four production gates remain open.

## Previous runtime checkpoint: binary file snapshots

ScalarVm supports `File.readBytes`/`File.existsBytes` through explicit text/raw
snapshots. Raw data retains all octets; text reads cannot consume raw grants, and
parent filesystem grants are not inherited by a child. Binding limits are shared
across snapshot modes, raw payload retention is bounded, and replacement leaves
earlier read values immutable. All 79 scalar/runtime tests pass. The `.oox`
compiler/backend also build and run the file-forwarding fixture alongside both VM
hosts: six native profiles pass 72 checks and 14 refusals. See
[binary file snapshots](scalar-byte-files.md) for limits and verification scope.

Current compiler-body measurement is 98,725,845 instructions, still 18,725,845
above the ordinary limit. Entry acceptance remains 138/146. Default CLI broker
integration and supported-platform/resource qualification remain open. No
production gate is closed by this runtime milestone.

Package verification passes 413 tests. Both native profiles reproduce all 242
artifacts (30,073,520 bytes), with ten refusal checks. Build, benchmarks, security,
editor metadata and six local requests pass. Release audit remains 21/29 and
formatting retains nineteen existing failures. No installation/deployment occurred.

## Previous runtime checkpoint: immutable binary bytes

ScalarVm implements the nine existing Bytes operations, including binary HMAC
signing/verification, with bounded language-owned storage. All 29 binary/display fixtures
and a real envelope sign/verify child pass optimized and sanitized native
execution under the ordinary runtime limit. Decoder arithmetic and indexed cursor
metadata remove the integration's former budget failure. Storage reclamation,
broader application/resource coverage and supported-platform qualification remain
open. See [language VM bytes](scalar-bytes.md). This does not migrate the default
CLI or close a production gate.

The measured sign/verify integration falls from 94,029,940 to 25,789,362
instructions (72.6%), within the unchanged 50-million native runtime limit.
All 76 scalar/runtime tests pass; authentication and HMAC regression groups also
pass their active cases. Existing ignored profiles remain explicit open evidence.
Both VM hosts and their children also compile through the verified `.oox`
compiler/backend and pass 66 execution checks plus 12 refusals across four native
profiles. This proves the local executable path, not default CLI migration.

The current whole-repository compiler-body measurement is 98,720,909, still
18,720,909 above the ordinary compiler limit. The generated checker, six-source
inventory and named function ticks are unchanged; the extra 9,677 setup ticks
exactly match 9,677 added repository source bytes. Entry acceptance remains
138/146. Runtime progress does not waive this compiler gate.

Final package verification passes 413 tests; both native profiles reproduce all
242 artifacts (29,866,070 bytes), with ten refusal checks. Benchmarks, security,
editor metadata and six local requests pass. Release audit remains 21/29 and
formatting retains nineteen existing failures. No installation/deployment occurred.

## Compiler checkpoint before runtime expansion: projected flow operands

Flow analysis parses operands only for retained graph instructions. The fresh
self-reproduced compiler matches the pilot at 98,711,232 instructions, saving
350,186 (0.35%) from the prior checkpoint. It remains 18,711,232 above the ordinary
limit; entry acceptance stays 138/146. All 286 active compiler tests pass (23
ignored), including 142 full graph/refusal comparisons. All 413 package tests,
build, benchmarks, security/editor checks and six local server requests pass.
Exact bootstrap passes 112 checks plus eight retained executable runs. See
[projected flow operands](compiler-projected-operands.md). All four gates remain open.

Final native checks pass 434 messages and reproduce all 242 package artifacts in
optimized/sanitizer profiles, with ten refusal checks. Release audit remains
21/29 and formatting retains nineteen existing failures. No deployment occurred.

## Previous compiler checkpoint: canonical name views and UTF-8 VM dispatch

Canonical name lookup reuses terminated record buffers and compares the first row
directly. The fresh self-reproduced compiler uses 99,061,418 instructions, saving
821,763 (0.82%) from the previous checkpoint; it remains 19,061,418 above the
ordinary limit. Entry acceptance remains 138/146. All 285 active compiler tests
pass (23 ignored), including the compiler-artifact roundtrip that exposed and now
verifies missing ScalarVm UTF-8 byte dispatch. Native message checks pass 434/434;
exact bootstrap passes 112 checks plus eight retained runs. See
[canonical name views](compiler-name-view.md). All four gates remain open.

## Previous compiler checkpoint: linked-call discovery scanning

The early linked-call pass skips ordinary token rows through the existing prefix
cursor and reads the immediate predecessor before each candidate. Declaration and
member-call exclusions, name membership and diagnostic ordering remain unchanged.
All 1,316 raw-token/cursor comparisons and 27 full linked checks match the former
loop. Full native compiler-body work falls from 100,745,470 to 99,883,181
instructions, saving 862,289 (0.86%); the fresh producer matches the virtual pilot's
generated C exactly. It remains 19,883,181 above the ordinary limit. Entry
acceptance stays 138/146 with eight budget failures. See
[linked-call scanning](compiler-linked-call-scan.md) and
`build/verification/compiler-linked-call-scan/`. All four gates remain open.

All 282 active compiler tests, 413 package tests and 434 native message checks pass.
Fresh bootstrap passes 112 checks plus eight retained runs with exact bytecode/C
reproduction. Both native package profiles reproduce 242 artifacts with ten
refusal checks. Build, benchmarks, security, editor metadata and six local requests
pass. Release audit remains 21/29; formatting reports nineteen files.

## Previous compiler checkpoint: flow dispatch and update refusals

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

## Earlier compiler work and exit evidence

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
The `Secret.bound/require` rows are implemented for explicit private snapshots;
default CLI broker integration and platform qualification remain open, as recorded
in that operation table. Keep those integration requirements separate from local
operation implementation. The bounded Bytes family is now recorded in
[language VM bytes](scalar-bytes.md), including its retention limits and remaining
qualification work.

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
