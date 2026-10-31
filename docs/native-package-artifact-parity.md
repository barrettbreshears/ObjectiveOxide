# Native Package Artifact Parity

The native scalar-storage checkpoint reproduces 238 artifacts in both publication
profiles: 26,824,422 bytes each, 240 captured source files totaling 1,714,885 bytes
and ten passing refusal checks. Current evidence:
`build/verification/native-json-scalars/`.

The compiler string-span checkpoint reproduces 238 artifacts in both publication
profiles: 26,818,792 bytes each, 240 captured source files totaling 1,713,812 bytes
and ten passing refusal checks. Current source-bound evidence:
`build/verification/compiler-string-spans/`.

The JSON key-presence checkpoint reproduces all 238 artifacts in both publication
profiles: 26,813,152 bytes each, 240 captured source files totaling 1,713,554 bytes
and ten passing refusal checks. Current source-bound evidence:
`build/verification/json-key-presence/`.

The flow membership checkpoint reproduces all 238 artifacts in both publication
profiles: 26,769,912 bytes each, 240 captured source files totaling 1,712,257 bytes
and ten passing refusal checks. Current source-bound evidence:
`build/verification/native-flow-membership/`.

The later message-parameter index checkpoint reproduces all 238 artifacts in
both publication profiles: 26,768,217 bytes per profile, 240 captured source files
totaling 1,712,166 bytes and ten passing refusal checks. Source-bound evidence:
`build/verification/native-message-parameter-index/`.

The native JSON/flow indexing checkpoint reproduces all 238 artifacts in both
optimized and sanitizer publication fixtures: 26,762,973 bytes per profile,
240 captured source files totaling 1,711,140 bytes and ten passing refusal checks.
Evidence for that earlier checkpoint: `build/verification/native-json-flow-indexing/`.
Artifact parity does not establish full native typechecking or production readiness.

The staged compiler can reproduce the repository's package bytecode artifacts
using its actual native executables. The test harness obtains the source list
from the native `.oox` package parser, freezes the declared sources and linked-only
inputs in a private project, and independently compiles every artifact entry.
The compiled `.oox` package coordinator then owns a second complete package loop,
calling verified native pipeline workers and validating their digest receipts.
Node verifies both runs; it does not parse the package manifest or compile the
language. No user application, model or live provider is executed.

```sh
node scripts/native-pipeline-package-smoke.mjs --local-build /absolute/saved-build TRUSTED_BUILD_RECEIPT_SHA256
```

The saved build receipt must be independently trusted. Its compiler payloads and
current compiler-source closure are checked before use and rechecked afterward.
Compiler and publication fixtures are private temporary directories. This
command does not export or activate a persistent compiler image, replace workspace
artifacts or install anything. Existing `build/bytecode` files remain read-only
comparison references; the publication tests write and inspect separate fixtures.

## Verification Contract

The current publication fixture enables `package.transaction=true`: the native
coordinator creates a private stage, checks each worker's output-directory
identity and commits the complete directory through `Directory.publishNew`.
Both optimized and sanitizer runs reproduce and publish all 238 artifacts
(26,755,798 bytes per run); ten refusal cases pass. Failed partial stages remain
unpromoted and existing destinations retain their identity and contents.
See [directory publication](native-directory-publication.md) for return values,
trusted-parent requirements and the distinction between namespace atomicity and
crash/storage durability. Evidence is retained in
`build/verification/native-message-conditions/`; preceding checkpoints remain under
`build/verification/native-message-arguments/`,
`build/verification/native-message-results/`,
`build/verification/native-message-assignments/`,
`build/verification/native-message-scopes/`,
`build/verification/native-message-returns/`,
`build/verification/native-while-conditions/` and
`build/verification/native-directory-commit/`.

The native package-manifest driver executes through the staged pipeline and
returns the declared source/linked-source graph. Manifest refusal, unsafe paths,
duplicate entries and collisions in the established artifact filename mapping
fail verification. A separate temporary native utility executes the compiler's
own `packagePlan` routine, the plan used by the current artifact build. Both
native source lists must match exactly, including declaration order, before the
sweep starts. This prevents a self-consistent incomplete parser plan from passing.
The auxiliary utility is isolated from the final corpus snapshot and its source
is bound by the harness hash. The private corpus snapshot contains only the declared
universe; imports cannot rely on other workspace files. Defensive transport
bounds follow the existing package-analysis limits of 1,024 files and 32 MiB,
with individual reads bounded at 8 MiB. Empty source files remain valid inputs.
These transport checks do not raise any native compiler resource profile.

Each compilation requires status zero, no signal/error, no stderr and a valid
bytecode envelope. The CLI's one final `println` LF is removed exactly once;
artifact whitespace and existing trailing newlines are never trimmed. The raw
artifact size and SHA-256 must then equal the pinned reference. Source/helper
bytes are checked throughout the run, and every reference artifact is rechecked
at the end. A failure stops at the first entry and cannot report a complete sweep.

The JSON result records planned, attempted and reproduced counts, per-entry
artifact sizes/digests, source input hashes and explicit incomplete migration
flags. Stderr contains bounded JSON progress events, not compiler diagnostics;
individual compiler stderr must be empty. Temporary source/compiler/application
fixtures are removed on normal completion or handled failure.

## Current Evidence

### Exclusive Artifact Creation

Package body mode `publish` now uses `File.publishNewBytes` rather than ordinary
replacement publication. An existing artifact is refused at the atomic commit
boundary, including a filesystem-equivalent alias. Receipt-only operations and
intermediate compiler `stage` outputs retain their prior behavior. This narrows
the publication operation without changing grant counts or resource ceilings.

The current proof completes all 237 entries and verifies all 26,596,415 artifact
bytes in both optimized and sanitizer-instrumented coordinator publication runs.
Seven refusal cases pass. The added existing-artifact case requires unsuccessful
exit, no artifact/completion receipt, unchanged sentinel contents and unchanged
device/inode identity. The output directory must contain only that original
artifact. Earlier partial-publication and logical collision tests still pass.

The native primitive's optimized/sanitized tests also cover a competing creator,
hardlinks, observed case/Unicode aliases, exact-8-MiB data, output authority and
link/sync/cleanup failures. A two-call regression verifies that an unacknowledged
post-commit temporary removal is resolved before another publication can replace
its cleanup record. The wider source/artifact authority group passes 16 tests;
12 pipeline inventory and seven backend-contract tests pass. All 935 tooling and
411 package checks pass, as do the 237-source build, benchmark, local six-request
server smoke and security audit. The native compiler again passes 112 bootstrap
checks and eight retained-build checks. Release audit remains 21/29, with the
same eight failed checks listed below.

This protects existing output files; it does not make a package directory an
all-or-nothing transaction. Prior successful outputs survive later failure, and
crashes can leave a committed file or temporary link requiring recovery.
Directory activation, recovery, full linked typechecking, platform/physical
acceptance and default-host migration remain open. See
[native file publication](native-file-publication.md#exclusive-creation) for
the result distinctions and trusted-filesystem assumptions.

Evidence is in `build/verification/native-exclusive-publication/`, including
`oxide-exclusive-publication-final-native.json`. The current local compiler
fixture is `build/verified-pipeline-ISkoPR`, pinned by receipt
`5d7cfe61ca415f67c96002e347a21561a8fdbf5db83a6bde5a9b35a6d0b2080e`.
Local seed C was regenerated and native self-reproduction verified; no image
export, installation, deployment or live provider call occurred.

### Earlier Replacement Publication

With explicit `package.output`, the `.oox` coordinator now publishes every
declared artifact through the existing body compiler's `publish` mode. Both the
optimized and address/undefined-sanitizer-instrumented coordinators publish all
237 files, totaling 26,590,681 bytes per run. The proof reads every output and
requires exact reference size/digest, private 0600 file modes, the exact filename
inventory and an unchanged private output-directory identity. Receipt-only runs
also complete in both profiles and continue to claim no publication.

The parent computes the established flat artifact names, including the compiler
entry's special name. It refuses exact name collisions before compilation and
preflights the 255-byte filename limit when publishing. Source/VM tests cover
the 255/256-byte boundary and literal configured output paths. The pipeline
forwards an explicit artifact output grant to the body; a successful body receipt
is emitted only after publication is acknowledged. The package completion record
claims publication only in this explicitly requested mode and only after every
entry succeeds. The verifier refuses that claim by default unless publication
was explicitly expected and separately verifies the written files.

Six live refusal checks now cover wrong pins, invalid manifests, missing capture
authority, semantic failure, partial publication and flat-name collisions. On a
second-entry semantic failure, exactly the first verified artifact remains and
no completion record is emitted. This is not an all-or-nothing directory
transaction: publication can replace existing regular files under the existing
file-publication contract, and already published files are not rolled back.
Only fresh private output directories are accepted by this proof. General
filesystem case/normalization collision hardening remains unproven.

Twelve focused source/VM tests, 935 tooling tests, 411 package checks, the current
237-source build, benchmark, security audit and isolated six-request server check
pass. The regenerated four-stage compiler again passes 112 bootstrap checks and
eight retained-executable checks. The release audit remains 21/29 with the same
eight failed checks below. Linked typechecking remains false: the available
native entry checker explicitly describes incomplete semantic coverage, so it
was not relabeled as a full linked typechecker.

Evidence is in `build/verification/native-package-publication/`, including
`oxide-package-publication-native.json`. The local compiler fixture is
`build/verified-pipeline-ROBtRn`, pinned by receipt
`04bb3efa15e80ac8e83377758e79784da050cb9594db02cd0d00bbaccd676402`.
No default package command was migrated, persistent image exported, installation
performed or deployment attempted. Linux execution and broad production
acceptance are not established.

### Earlier Complete Native Coordination

The coordinator now completes all 237 declared entries under the existing
resource profiles. Both optimized and address/undefined-sanitizer-instrumented
coordinators produce exactly the independently pinned artifact sizes and digests:
26,584,208 artifact bytes in each run. The proof reports `completeSweep: true`,
two successful native coordination records, four refusal checks and no failure.
It does not publish those package artifacts.

The body compiler's new `receipt` mode compiles and hashes bytecode in its own
bounded process, without requesting or using a bytecode-publication grant. The
pipeline validates the canonical receipt and caps this mode's stdout at 64 KiB.
`NativePackageCompiler` owns manifest pin validation, source ordering, worker
invocation, per-entry receipt validation and the final completion decision.
It does not import the raw compiler or C backend implementation.

The package parent explicitly receives a `package.pipeline` executable grant,
the project source-directory grant and its working-directory grant. The trusted
caller configures absolute `package.capture`, `package.body` and `package.work`
locators for the worker's startup grants; these are not obtained from package
source or manifest content. Project sources are forwarded through the existing
descriptor-bound API. No shell, Node package scheduler or Rust host is used in
the coordinator's actual compilation loop. Caller-configured executable paths
are not producer authentication.

Using one existing pipeline worker per independent compilation prevents capture
and body receipt validation for the entire package from accumulating inside the
parent's instruction budget. The parent and workers retain their existing limits;
no budget is raised. Physical aggregate CPU/RSS acceptance is still not established.
The prior in-process receipt attempt reached only 111 entries and remains retained
as failed evidence, alongside the earlier 71- and 92-entry attempts.

Four real coordinator refusal tests cover a wrong manifest pin, invalid manifest,
missing capture executable and a two-entry package whose second entry has a
semantic error. The last case must produce exactly the first artifact's matching
receipt, exit unsuccessfully and never emit a completion record. The successful
completion record must keep publication, linked-typecheck, default-Rust-removal
and production claims false.

The four-stage compiler passes 112 optimized/sanitized bootstrap checks plus
eight retained-executable checks, including exact second-generation bytecode/C
reproduction. Ten focused source/VM tests, 935 tooling tests and 411 package
checks pass. The current 237-source build, benchmark, security audit and isolated
six-request compiled-server check pass. The refreshed release audit remains at
21/29 with the same eight failed checks listed below. Linux execution is not
established by this local macOS evidence.

Final evidence is under `build/verification/native-package-stage-receipts/`,
including `oxide-pipeline-receipt-worker-final-native.json`. The verified local
compiler build is `build/verified-pipeline-Dpkrog`, pinned by receipt
`85e3c8369db44609986fa450668e359cd85cdc5ad952fad78b175a82d716c5ad`.
No persistent compiler image was exported, activated, installed or deployed.

### Earlier Framing Scan Reduction

`NativeCompilerPipeline.text` now uses `remaining` on its fresh token cursor,
rather than requesting a prefix of `9223372036854775807` tokens. Both operations
return the complete normalized text from a fresh cursor, but the prefix request
first walks every line to locate an endpoint already known to be the end of the
input. Existing nonempty/final-LF/no-CR checks remain in place. The change removes
that redundant traversal without changing instruction or memory ceilings.

The regenerated four-stage build passes all 84 optimized/sanitized bootstrap
checks and eight retained-executable checks, including exact second-generation
bytecode/C reproduction. Eight focused source/VM tests pass; the framing cases
cover empty lines, repeated final LF, Unicode, NUL, missing final LF and CR
refusal. All 933 tooling and 411 package checks pass. The 237-source rebuild,
benchmarks, isolated six-request compiled-server check and security audit pass.
The refreshed release audit remains at 21/29, with the same eight failed checks
listed in the earlier checkpoint below; compiler self-reproduction and all 237
package artifact checks pass.

The full native package comparison still reproduces all 237 artifacts. The
single-process coordinator now emits 92 receipts before the same instruction
budget failure, compared with 71 before this change. It emits no completion
receipt, and the combined proof remains failed. This is measured progress, not
full native package coordination acceptance. The next open efficiency boundary
is carrying each complete artifact into the parent to compute its digest;
stage-owned digest receipts remain unimplemented.

Evidence is retained in `build/verification/native-pipeline-framing/`. The new
local compiler fixture is `build/verified-pipeline-tGNkpA`, pinned by receipt
`36e98c14d1992273e72dc038f13a3b12672a3c43b891868cfe24bd898a155996`.
This is a local verified build, not an installed or activated compiler image.

### Initial Coordinator Attempt

The initial coordinator attempt includes 237 entries and 239 source inputs.
All 237 individual staged compilations reproduced their pinned bytecode, but
the single-process `NativePackageCompiler` run failed after 71 artifact receipts
with `native-error: instruction budget exceeded`. It emitted no completion
receipt. The combined proof correctly reports `completeSweep: false` and
`packageArtifactsReproduced: false`. This is an open resource-efficiency gate,
not a successful package migration; no resource ceiling has been increased.

The coordinator owns manifest pin validation, ordered iteration, staged compiler
invocation and artifact size/digest receipts in `.oox`. It does not publish
artifacts or run linked typechecks. The proof now requires its full completion
receipt, exact ordered artifact parity and false publication/production flags
in addition to the independent per-entry baseline.

The coordinator's source/VM comparison exposed a Rust bootstrap bytecode-emitter
bug: local `main` values were emitted as references to the top-level function.
The emitter now gives local bindings and function, initializer and message
parameters precedence over top-level function references. Branch-local bindings
do not hide functions in the enclosing scope. Seven targeted inventory tests
pass, including source/VM manifest refusal parity and a regression covering these
shadowing cases. Seven package-proof helper tests pass. The broader tooling run
passed 933 checks. After rebuilding the local host with the emitter fix, all
411 package checks pass and all 237 package artifacts rebuild. Their digests
still match all 237 entries in the earlier native comparison. The local
six-request compiled-server check passes without model hydration or live
providers; security audit reports zero warnings. Failure and follow-up logs are
retained under `build/verification/native-package-coordinator/`. This does not
turn the failed single-process coordinator run into a successful one.

The refreshed release audit passes 21 of 29 checks, including exact compiler
self-reproduction and all 237 package artifact reproductions. The eight failed
checks remain `release_package_digest`, `release_sources`, `release_assets`,
`release_harnesses`, `release_ir_artifacts`, `release_bytecode_artifacts`,
`runtime_boundary` and `install_manifest`. No installation, deployment or broad
release operation was performed.

### Earlier Per-Entry Checkpoint

The complete local sweep reproduces all 236 artifacts: 26,466,626 artifact bytes
compared sequentially against the current references. The frozen source universe
contains 238 files and 1,668,699 bytes, including the two linked-only inputs.
All current manifest and source/helper hashes match. The source list is not a
handpicked subset, and an empty or incomplete plan cannot pass.

Six focused tests cover manifest-result shape, path/count guards, duplicate and
artifact-name collisions, exact LF framing, and process refusal/signals/diagnostics.
They also require agreement with the independent compiler source plan, refusing
omitted, substituted or reordered entries and malformed plan framing.
The workflow now runs this sweep against its freshly retained compiler build on
the configured server-platform matrix and uploads both JSON and progress logs.
Configuration is not an observed Linux or clean-host result.

## Remaining Work

This establishes native front-end artifact parity and language-owned package
coordination, not native package lifecycle ownership. The Node harness still
schedules the independent comparison baseline; the actual coordinator loop is
`.oox`-owned. It does not execute linked typecheck sets, lower every artifact to C, execute user
applications, migrate package/server/AI commands or remove the default Rust host.
No physical-resource acceptance, producer authenticity, transactional publication,
installation or deployment is inferred. Transactional package publication,
linked typechecking, default-command migration and those remaining gates are
still required.
