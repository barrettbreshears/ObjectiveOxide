# Linux Native Verification

### Failed Bootstrap Progress Diagnostics

When the native bootstrap loop exits unsuccessfully, its verifier now includes
a bounded file-presence snapshot in the error before removing private scratch
files. It records both seed files and each planned stage's output, optional
build source and build file. The original error remains the exception cause;
stdout still contains no success report, and failure prevents image export.
Only the validated bootstrap program supplies names (at most 64 stages).
Inspection errors, directories and symbolic links are reported as absent.

These are diagnostics, not accepted stages or executable admission evidence.
A present file may be empty or partial; presence does not identify whether a
later timeout occurred during child execution, output validation or building.
No payload contents are read or retained, no bootstrap work is split across new
budgets, and execution deadlines and success checks remain unchanged.

A diagnostic retry from the retained seed image fails at the unchanged native
deadline with outputs 0..14 present, stage 14's build source present but its
build file absent, and outputs 15..19 absent. This narrows the investigation
window, not the exact root cause. No image is exported. All 543 macOS script
tests, 13 focused macOS/Linux ARM64 tests, 369 package checks, retained-release
audit, formatting and diff checks pass. Logs and the real retry diagnostic use
`/private/tmp/oxide-bootstrap-progress-*`. This is not full-gate acceptance.

### Latest Full Resource Attempt Refused

The fresh offline ARM64 runner with `--address-space-mib 64 --fd-limit 32`
passes compiler preflight, all 540 script regressions and seed bootstrap, then
stops at image bootstrap with `native-error: execution deadline exceeded` in
the native process executor. Its journal ends with `image-bootstrap failed 1`;
none of the later gates run and no completion receipt is emitted. An isolated
image-bootstrap retry from the new seed image fails with the same diagnostic
after the concurrent package test has finished. Root cause is not yet isolated.

Evidence is preserved at `/private/tmp/oxide-full-resource-linux/run/`, with
retry diagnostics in `image-bootstrap-retry.err` beside it. Resource options
apply only to later soaks and were not applied to the failing bootstrap. No
deadline/ceiling was increased. Earlier passing full gates and fresh individual
soaks do not override this failure. All 369 package checks and retained-release
audit pass separately. Full current image-bootstrap acceptance remains open.

### Address-Space Gate Runner

The full Linux runner now accepts `--address-space-mib 64..4096` with optional
descriptor and architecture settings in any order:

```sh
sh scripts/linux-native-check.sh /absolute/path/to/new-evidence-directory --expect-arch arm64 --fd-limit 32 --address-space-mib 64
```

Canonical integer values are required; missing, duplicate, malformed and
out-of-range options exit 64 before preflight or evidence writes. Both
resource-probed service soaks receive the same requested address-space limit,
with descriptor policy independently optional. Architecture is passed only to
preflight. Defaults and gate sequence are unchanged. A failure in either soak
is journaled and prevents completion publication.

All 28 runner tests pass on macOS and offline Linux ARM64, including all six
option orders, address-space-only forwarding, combined policies and failed
queued shutdown. Stage forwarding uses stubs. This runner integration is not
a fresh full native run; real constrained-service evidence remains in
`/private/tmp/oxide-address-soak-{concurrent,queued,completion}.{json,err}`.
Production memory policy, hosted x64 and default Rust removal remain open.

### Optional Address-Space Policy Validation

Completion now accepts optional Linux service address-space metadata only as a
complete pair: integer `addressSpaceMiBRequested` from 64 through 4096 and
`addressSpacePolicy: "linux-child-only-never-raise-inherited-soft-or-hard"`.
Both soaks must agree on configuration and limit. Partial/null/string/invalid
metadata, unknown policies and mixed configured/unconfigured reports refuse.
Reports omitting both fields remain compatible. Version-8 exact report hashes
bind configured fields without upgrading hosted or production acceptance.

The fresh concurrent and queued-shutdown reports under requested address space
64 MiB and 32 descriptors validate alongside seven matching retained reports:
`/private/tmp/oxide-address-soak-completion.json`, with empty stderr. This is
combined retained-evidence validation, not a fresh full native gate run. The
full runner exposes optional address-space configuration as described above. Virtual address
space is not RSS or aggregate-memory acceptance; reported policy is not exact
observed kernel configuration or authenticated enforcement.

### Fresh Constrained ARM64 Run

The opt-in runner completes all 14 stages offline on Linux ARM64 under requested
descriptor limit 32, with fresh seed/image bootstraps and matching process,
admission, TCP, selection and both soak reports. Its version-8 completion receipt
binds all nine exact report snapshots and the new image manifest
`e1c0e5fb6c8007b7aa23a67b0d5f9543fefb2d8b56bb32542740cbb7d85da66c`.
Evidence: `/private/tmp/oxide-constrained-full-linux/run-fixed/`.
Both soaks pass 8,320 requests and all 65 descriptor samples (maximum four);
queued shutdown closes all 12 clients with zero response bytes. Stderr is empty.

The first attempt stopped at script tests and remains at `run/` beside the retry.
Permission-mutation fixtures now establish their initial mode explicitly, so
the runner's umask 077 cannot turn the intended chmod mutation into a no-op.
All 525 script tests pass in the fresh Linux runner. This run uses retained
generated C references, so independent cold bootstrap is still open. It does
not establish hosted x64, production resource policy or default Rust removal;
both hosted and production acceptance fields remain false.

### Opt-In Constrained Gate Runner

The full runner accepts `--fd-limit 16..1024` in addition to its optional
`--expect-arch x64|arm64`, in either option order:

```sh
sh scripts/linux-native-check.sh /absolute/path/to/new-evidence-directory --expect-arch arm64 --fd-limit 32
```

Limits must be canonical decimal integers; missing values, leading zeros,
out-of-range values, unknown options and duplicate options exit 64 before
preflight or evidence writes. Only the two resource-probed service soaks receive
`--fd-limit=32`; architecture remains a preflight option. Both reports then
pass the paired descriptor-policy completion checks. Omitting the limit keeps
the existing measurement-only defaults. Failure still journals the failing gate
and prevents subsequent gates from running.

All 24 focused runner tests pass on macOS and offline Linux ARM64. Forwarding
and failure sequencing use stubbed gates, not a fresh compiler/bootstrap run.
The real constrained-soak and retained completion evidence from prior milestones
remain separate. This flag does not establish production resource policy or
hosted-runner acceptance.

### Optional Descriptor Policy Validation

Completion accepts unconstrained soak reports only when both descriptor-policy
fields are absent. A configured report must include an integer
`descriptorLimitRequested` from 16 through 1024 and
`descriptorLimitPolicy: "child-only-never-raise-inherited-soft-or-hard"`.
Concurrent and queued-shutdown reports must agree on configuration and limit;
partial metadata, null/string/out-of-range limits, unknown policies and mixed
configured/unconfigured reports refuse completion. Every ordered descriptor
sample must fit the requested ceiling in addition to existing growth checks.

Published receipts remain version 8 and bind these fields through the exact
report-byte hashes. Unconstrained historical reports retain compatibility.
This validates a reported launch policy, not an observed exact kernel limit,
authenticated enforcement, a lifetime descriptor peak or production acceptance.

### Resolved Archive Destination Containment

Before creating staging, the archiver resolves the source image and the existing
destination parent. A destination routed into the source through an ancestor
symlink is refused, even when the source is itself reached through an ancestor
alias. External destination aliases remain supported. This supplements, rather
than replaces, the lexical containment check and exclusive publication policy.

All 66 focused image tests pass on macOS and offline Linux ARM64. A real retained
Linux image refuses an internal destination alias before staging and round-trips
through an external alias with a byte-identical manifest. Evidence:
`/private/tmp/oxide-archive-containment-linux-real.log` and
`/private/tmp/oxide-archive-containment-linux-tests.log`.
Resolution is a preflight observation, not a directory-descriptor lease:
concurrent ancestor replacement, bind-mount aliases, same-user stage mutation,
signed provenance and crash durability remain outside these guarantees.

### Archive Declared Payload Snapshots Only

Local archiving now copies only the verified manifest and its declared files
into a private staging tree, using bounded single-link regular-file reads with
mutation checks. The copied tree is independently reverified against the
initial manifest before tar runs. Tar never traverses the live source tree, so
incidental notes, unrelated directories and undeclared symlinks are excluded,
and source changes after snapshot validation cannot change the packaged bytes.
Ordinary file/directory permission bits and the image basename are retained.
Snapshot and tar staging paths are separate even for an image named `image.tar`.

All 64 focused image tests pass on offline Linux ARM64. New fixtures exercise
an undeclared private file/symlink, mutation during a declared-file read,
post-snapshot source mutation and a staging-name collision. The retained real
Linux image again archives to 5,693,440 bytes and restores with matching payloads,
permission bits and byte-identical manifest. This does not authenticate producer
provenance, protect against ancestor/path races or another process modifying the
private staging tree, or supply crash durability. No CI upload was enabled;
complete-image external artifact retention still requires explicit approval.

### Local Image Archive Round Trip

`archive-native-compiler-image.mjs` verifies a complete image and packages it
with `/usr/bin/tar`, preserving the image's required Unix modes. Use a new
destination outside the image, whose parent already exists. Both the lexical
path and resolved parent must place the archive outside the resolved image:

```sh
node scripts/archive-native-compiler-image.mjs /absolute/compiler-image /absolute/new-image.tar
```

The helper stages beside the destination, checks tar success, and publishes
with an exclusive hard link. Existing files, directories and dangling symlinks
are refused; a destination created during tar execution is not overwritten.
Failure removes staging without publishing partial output. The archive itself
is mode 0600. Normalizing that outer file's mode does not change its entries.

Extract only an archive you trust into a new empty directory, then verify the
restored image on its matching platform/architecture before using it. The
archive preserves its source directory basename. A tar archive is not signed
provenance; ancestor/path races, private-stage mutation and crash durability
remain outside this helper's guarantees. Do not execute an uploaded
verifier merely because it accompanies an image; trust its origin separately.

All 61 focused image tests pass on offline Linux ARM64 (including six local
archive tests), and all 493 script tests pass on macOS. A retained real Linux
image archives to 5,693,440 bytes, restores and passes full image verification;
its manifest remains byte-identical with SHA-256
`ae8857a5ab9dff8e2b1f58e955197037137c3ea6adfcf5bcd511d9da01324def`.
This is local retained-image validation, not fresh native execution.

The hosted workflow still uploads only the manifest alongside reports, not this
complete image archive. Auto-review refused extending external artifact export
without explicit approval for the compiler sources/binaries and GitHub Actions
destination. That workflow change was not applied. Local archiving performs no
upload; full-image CI artifact integration remains pending user approval.

### Required Raw Latency Evidence

Version-8 published completion requires `requestLatencySamples` and
`requestLatencyTails` for both concurrent and queued-shutdown soaks. All four
categories must contain exactly 2,080 finite, nonnegative raw durations; the
shared latency checker recomputes nearest-rank percentiles, p999 and threshold
counts from those durations. Summary-only or tail-only evidence cannot produce
a current completion receipt. The general diagnostic checker still supports
historical summary-only reports outside the completion gate.

All 44 focused evidence tests pass on macOS and offline Linux ARM64. The real
runner and CI CLI layouts accept the prior full Linux run's complete raw samples
and refuse either stripped soak with empty stdout. Version 8 preserves all nine
retained report hashes and false hosted/production acceptance fields. This is
retained-report revalidation, not a fresh soak run. Older evidence without raw
samples needs a new measured run, not reconstructed durations or inserted data.
Samples are reported observations, not authenticated measurement provenance,
and their verification does not establish a latency SLO or parallel handlers.

### Evidence Read Consistency

`readEvidenceFile` requires a nonnegative safe-integer byte limit and a bounded,
regular, singly linked file without set-ID bits. It opens without following the
final symlink and compares device, inode, mode, link count, size and nanosecond
modification/change timestamps against preflight metadata at open, after reading
and at the final pathname inspection. Reading one extra byte detects growth;
short or changed reads refuse publication. The descriptor closes on refusal.

Focused tests exercise same-inode same-size rewrites before open, one-nanosecond
timestamp discrepancies, and rewrite/growth/truncation/mode/hardlink/replacement/
symlink mutations during reads and after descriptor inspection. All 42 evidence
tests passed on macOS and offline Linux ARM64 when the reader was hardened.
The fresh journaled run's retained nine reports revalidated at format 7 at that
milestone; the required raw-latency gate above subsequently advances it to 8.

Metadata comparisons detect observable changes, not an immutable or atomic
filesystem snapshot. Filesystem timestamp precision varies; ancestor swaps,
mutations after inspection and adversarial changes not reflected in compared
metadata remain outside this guarantee. Image verification and execution races,
producer authentication and signed provenance are separate open gates.

### Soak Image Binding

Version-7 published completion also requires `manifestSha256` in both concurrent
and queued-shutdown soak reports, matching the accepted compiler image. The
producer hashes the manifest when verifying the image, before compiling and
running its service fixture. Workload/source/probe fingerprints remain required;
matching workloads cannot override a missing or different image digest, even
when both soaks claim the same wrong image. Version-6 reports without these
soak bindings need fresh affected-gate runs, not manually inserted fields.
This is snapshot identification, not authenticity or check/exec race protection.

### Process And Selection Image Binding

Version-6 published completion requires `manifestSha256` in process, admission
and repository launcher-selection reports, matching the accepted image manifest.
Selection now also records Linux platform and architecture, checked against the
platform report. Process bootstrap diagnostics emit a null manifest digest and
cannot satisfy native-image completion. Missing fields, mismatched digests and
cross-platform/architecture selection evidence are refused before publication.
Older reports must be rerun; inserting identity fields is not fresh evidence.

The digests identify the image reported by these gate producers. They are not
signatures, producer authentication, immutable executable leases or protection
against file mutation between verification and execution. The existing race
limitations and false hosted/production acceptance fields remain unchanged.

### Report Snapshot Fingerprints

Published completion receipts now use format version 8 and include `reportSha256`
for all nine logical reports. The CLI reads each bounded regular report once,
then validates and hashes those exact bytes; it does not reread the path or hash
reserialized JSON. Snapshot publication rejects an incomplete/extra report set,
non-buffer, empty, oversized, invalid UTF-8 or invalid JSON snapshots and failed
gates before emitting a receipt. Runner and CI layouts share this code path.

Compare a retained report's SHA-256 with its receipt entry to detect subsequent
changes, including formatting-only edits. These fingerprints do not freeze files,
authenticate the producer or verify a receipt's signature. A later valid report
can produce a different receipt; historical reports can still be revalidated
when they meet current gates. A revalidation is not proof of a fresh gate run.
Version-7 semantic validation is the internal baseline; byte-bound published
receipts are version 8. Version-7 published receipts did not require raw latency
samples at completion. Version-6 published receipts lack required soak
image bindings. Version-5 published receipts bind report bytes
but lack the required process/selection image bindings. Earlier version-4
published receipts lack report hashes. Both remain historical evidence.

### Resource Probe Identity

Version-4 completion added probe identity. Both lifetime-measured soak
reports must include `resourceProbe`: lowercase SHA-256 fingerprints for the
compiled source snapshot and resulting binary, compiler path `/usr/bin/cc` and
the exact C11/O2/warning-as-error flags. The soak copies source bytes into its
private scratch directory before compilation and hashes those same bytes, so a
later repository edit cannot change which source the report identifies.

Completion refuses absent/malformed identities, unknown identity fields,
different build flags and mixed probe source hashes across the two soaks.
Binary hashes are retained individually, not required to match: compiler/build
environment can differ. Completion receipts retain the shared source hash and
both binary hashes. Hashes are consistency evidence, not signatures,
toolchain authentication or proof that measurements are truthful. The validator
does not require historical source hashes to match the current checkout.
Version-3 receipts without this identity remain historical and cannot be
reissued as current completion receipts. Existing historical latency examples
below describe the earlier validator, not a compatibility bypass.

### Raw Latency Samples

Version-3 completion validation now exactly recomputes summary percentiles and
tail counts when `requestLatencySamples` is present. Four complete arrays with
matching counts, finite nonnegative durations and complete tails are required.
Older version-3 reports without samples remain valid. This is statistical
reproduction, not signed provenance or detection of coordinated/statistically
neutral edits.

Both runner and CI layouts accept a fresh offline Linux ARM64 queued-shutdown
report with prior matching other reports and reject ten malformed/inconsistent
records each with empty stdout. Original evidence remains read-only. Evidence:
`/private/tmp/oxide-raw-latency-layout-results.json`, empty stderr. The fresh
queued report retains 8,320 observations in 248,727 bytes and passes response,
resource and shutdown/rebind checks; healthy p99.9 remains 3,810.476 ms.
All 429 script tests per platform and 369 package checks pass. This is not a
fresh full runner/bootstrap, hosted x64 execution, new release build or accepted
production latency. Hosted/production acceptance remains false.

### Latency Transcript Validation

The existing version-3 validator now checks complete per-category latency
summaries, finite ordered percentiles and matching counts. Optional tail records
must be complete, bounded and consistent with nearest ranks and rounded displays.
Legacy version-3 reports without tails still pass. Both runner and CI layouts
accept copies of one fresh queued-shutdown report and matching prior baseline/
other reports, and reject twenty altered latency records each with empty stdout.
Evidence: `/private/tmp/oxide-latency-integrity-layout-results.json`, empty stderr.
This is report consistency/revalidation, not a new full runner, raw-sample
reconstruction, signatures, hosted x64 or accepted production latency.

### Required Lifetime Peaks

Version-3 runner completions used the same nine reports.
Both concurrent and queued-shutdown commands now include `--peak-resources`;
the hosted workflow uses the same commands on both platforms. Linux completion
requires successful kernel measurements in both reports, an unchanged 128 MiB
peak ceiling and measured lifetime covering the reported soak duration. Missing
records, unknown resource fields, timeout/signal/failure and over-limit peaks
cannot produce a completion receipt. Earlier version-2 receipts required queued
shutdown but not these lifetime records; they remain historical evidence only.

These are diagnostic workload gates, not physical enforcement, capacity/SLO,
hosted provenance or production acceptance. All acceptance flags remain false.

A fresh full pinned offline Linux ARM64 run passes the complete updated sequence,
including both bootstrap/export stages, verifier construction, process/admission,
full TCP sanitizer/wire execution, selected commands/site/cancellations and both
kernel-measured soaks. All gate stderr is empty. Completion evidence:
`/private/tmp/oxide-peak-required-linux-evidence/run/completion.json` (version 3,
nine reports, `gateSequenceCompleted: true`, hosted/production acceptance false).
Concurrent/queued peaks are 20,963,328/19,480,576 bytes. Both layout adapters pass
with copies of these fresh reports and reject sixteen altered peak records each
with empty stdout; originals remain read-only during those checks. Evidence:
`/private/tmp/oxide-peak-required-layout-results.json`, with empty stderr.
All 420 script tests per platform and 369 package checks pass, alongside package
formatting, diff checks, workflow YAML parsing and existing-release audit.
No hosted x64, independent compiler provenance, new release build or compiled-host
load is established. The healthy queued maximum remains 3,813.089 ms.

### Required Queued Shutdown Gate

The earlier version-2 runner required nine reports, including
`queued-shutdown.json` plus empty `queued-shutdown.err`. The runner executes
`native-service-soak.mjs <image> --queued-shutdown` after the ordinary concurrent
soak. The hosted workflow runs the same stage and retains
`native-service-queued-shutdown-verification.json` and `.err` on both platforms.
Linux completion validation refuses absent/failed shutdown evidence rather
than issuing the older eight-report receipt.

Validation checks every cohort/peer, all twelve final client closures, exact
accepted counts, bounded drain/reap, rebind, resource samples and unchanged
false production/SLO/physical claims. Fixture, generated C and source-grant
fingerprints must match the ordinary soak. Version-1 receipts remain historical
eight-gate evidence, not completion of this new required gate.

Local Linux ARM64 integration passes with a fresh queued-shutdown execution
and copied, matching prior full-run reports in both runner and CI layouts.
Both layouts emit a nine-report version-2 receipt and reject missing shutdown,
nonempty stderr, mixed generated-C/source fingerprints, missing client closure
and missing cohort data with empty stdout. The original reports remain on a
read-only mount. This is transcript revalidation with one fresh stage, not a
new end-to-end runner or hosted execution. All 412 script tests pass on macOS
and Linux; workflow YAML parses. Evidence:
`/private/tmp/oxide-required-shutdown-linux-integration.json`, with empty `.err`.

### Queued-Client Shutdown

The separate native `--queued-shutdown` soak passes on pinned offline Linux
ARM64 after eight slow-peer cohorts. With four slow peers and eight healthy
clients connected, TERM closes all twelve without a response in 797.331 ms;
the process is reaped in 1,002.454 ms from setup and immediately releases its
port. Counters show one additional accepted/failed exchange, not admission of
the healthy backlog. All 411 script tests pass. Evidence:
`/private/tmp/oxide-queued-shutdown-linux.json`, with empty stderr. This is not
hosted x64, a new full runner, active-handler preemption, sanitizer coverage,
physical enforcement or production shutdown/latency SLO acceptance.

### Queued Slow-Peer Cohorts

The separate `--queued-slow-clients` soak passes on pinned offline Linux ARM64:
eight four-peer cohorts, 8,320 exact responses, 32 slow failures, 65 resource
samples and clean shutdown/rebind. Linux single-peer mode also still passes.
Healthy maximum latency reaches 3,810.658 ms despite a 10.483 ms pooled p99,
exposing compounded head-of-line delay hidden by the percentile. All 409 script
tests pass. Evidence: `/private/tmp/oxide-queued-slow-linux-final.json`, with
empty stderr. This is not a fresh full runner, hosted x64, arbitrary saturation,
sanitizer measurement, physical peak enforcement or production SLO acceptance.

### Sustained Slow-Client Diagnostic

The opt-in `native-service-soak.mjs <image> --slow-clients` diagnostic passes
on pinned offline Linux ARM64: 32 trickling incomplete peers, 8,320 exact
responses, 2,080 recovered handler failures, 65 resource samples and clean
shutdown/rebind. All slow peers close around one second despite new bytes;
healthy p99 is 803.886 ms versus 7.688 ms in the ordinary eight-client baseline.
Both modes pass, with empty stderr, but sequential head-of-line blocking remains.
Evidence: `/private/tmp/oxide-sustained-slow-linux-{final,baseline}.json`.
This separate diagnostic is not a new full runner completion receipt, hosted
x64 acceptance, sanitizer run, physical peak measurement or production SLO.

### Verifier Wrapper Publication Check

Fresh verifier construction and image verification pass on the pinned offline
Linux ARM64 runtime with atomic no-overwrite wrapper publication. All 401 script
tests pass, including four deterministic publication races. The installed
wrapper has mode `0700`, one link and no staging leftovers. Evidence:
`/private/tmp/oxide-wrapper-publication-linux-verify.json` and the matching script
test log. This is not a fresh full runner or hosted x64 acceptance; stable trusted
parents and the remaining executable/authenticity/production gates still apply.

Run from a Linux source checkout with Node 22+, `/usr/bin/cc`, native crypto
headers/libraries and the existing `build/native-compiler.c` and
`build/native-driver.c` references:

```sh
sh scripts/linux-native-check.sh /absolute/path/to/new-evidence-directory
# Require a particular actual runtime architecture:
sh scripts/linux-native-check.sh /absolute/path/to/new-evidence-directory --expect-arch x64
```

The evidence parent must already exist and be a trusted directory that other
users/processes cannot replace. The runner refuses existing evidence paths before
invoking tools, creates the final directory exclusively with private permissions,
and stops at the first failed gate. A destination created during preflight is
refused without overwriting its contents or following its symlink; no parent
directories are implicitly created. Seventeen unit tests exercise
argument, preflight and destination refusal using mocked tools; these are not
Linux runtime acceptance. Three additional orchestration tests cover early-gate
failure, completion refusal and successful completion using mocked gate tools.
After exclusive evidence creation, `gates.tsv` records fixed gate names with
`started`, then `passed`/zero or `failed`/the original exit code. Failure stops
the runner before later gates or a success banner. Compiler build, execution
and exact output, script tests, both bootstrap stages, verifier construction,
process/admission/TCP/selection, both soaks and completion are journaled.
Gate stdout/stderr remains in its existing files. A signal or crash can leave a
`started` entry without a terminal row; do not interpret that as success.
The journal is diagnostic, not an authenticated transcript, durable commit,
replacement for report validation or proof of a gate that was not executed.
A minimal C preflight invokes the compiler with the
same empty environment and fixed C11/O2 plus `-B/usr/bin/` flags as native process execution.
Compiler version, kernel information and preflight diagnostics are retained.
The Node platform preflight runs before evidence creation or C compilation and
records `process.platform`, `process.arch` and the Node version in `platform.json`.
It accepts Linux/macOS on x64/ARM64 with stable Node 22+; the optional architecture
constraint rejects a mismatch without producing successful metadata. There is
no environment-based architecture override. The Linux workflow explicitly
requires x64 before its package/native gates and uploads the preflight JSON with
the native reports. Pure tests simulate supported architectures; they do not
constitute execution on those architectures.

This metadata is an observation, not signed provenance or proof of a hosted
runner. Its `hostedRunnerAccepted` and `productionAccepted` fields remain false.
Only the complete matching-platform gate results can establish scoped runtime
acceptance. Local Linux ARM64 success does not satisfy hosted Ubuntu/x64.
If it passes, the runner executes the complete script suite, cold-reference and
image-backed native bootstrap/export, trusted verifier construction, native
bounded process execution, executable-admission and TCP verification, command/site
checks, the concurrent resource/latency soak and queued-traffic shutdown.
The TCP gate retains `tcp.json` and `tcp.err` and fails the runner before
selected-launcher/soak admission on any optimized or sanitizer failure. It covers
the existing incomplete-header absolute deadline and overlapping healthy-client
recovery scenarios, not sustained hostile-client capacity or parallel handlers.

After every stage succeeds, `linux-native-evidence.mjs` verifies required report
presence, empty per-gate stderr, common Linux architecture, matching bootstrap
C fingerprints, native process/admission coverage, image-bound TCP evidence,
all four mixed-client profile/sanitizer combinations, native selection refusal
checks, complete resource samples from the concurrent soak and matching
queued-shutdown evidence. It writes
`completion.json` only on successful validation; failure leaves stdout empty
and diagnostics in `completion.err`. A partial directory is not a completed run.
Evidence reads are size-bounded and reject symlinks, hard links and detectable
replacement/mutation. The evidence parent must still remain trusted and stable.

This receipt validates a local transcript, not signed provenance, immutable
storage, proof against fabricated reports or hosted execution. It deliberately
keeps `hostedRunnerAccepted` and `productionAccepted` false. A receipt alone
does not verify package/release gates, default-host migration or production SLOs.

Selection validation also requires all six commands, three native failure records
with exact diagnostics and preserved programs, and four distinct SIGINT/SIGTERM
idle/partial-request cancellation records. Each must retain the expected exit
code, bounded shutdown, exact partial-response byte count and immediate rebind.
The static-site HEAD/recovery details, recovered-handler failure count and false
parallel-handler/SLO claims and the baseline's false slow-client claim are checked rather than inferred from
summary booleans. Missing or contradictory detail invalidates the receipt.

Linux CI invokes the same validator with `node scripts/linux-native-evidence.mjs
build --ci` after its native suites succeed. The CI adapter uses the existing
flat `native-*-verification.json` filenames and `native-compiler-image`; it does
not relax validation or fall back to the local runner layout. Each required gate
now captures its actual stderr alongside its report. The workflow uploads those
diagnostics and `native-completion.json`/`.err`, including partial failure evidence
via its existing always-run artifact step. No receipt is treated as hosted x64
acceptance just because the workflow is configured.

## Linux Verification Evidence

### Verifier Construction Guards Passed

The verifier builder now rejects symlinked compiler/image/bin paths and malformed
build outputs before wrapper installation, and refuses existing wrapper paths.
Nine additional refusal regressions preserve foreign state. Fresh native verifier
construction and execution pass against accepted Linux and macOS ARM64 images.
Reports: `/private/tmp/oxide-verifier-guard-{linux,mac}-verify.json`, both with
empty stderr. These are preflight guards, not path-race protection or signed
authenticity. No fresh full runner/bootstrap is claimed for this shell-only fix.
See `docs/native-backend-selection.md` for trust requirements and limitations.
All 397 script tests pass on macOS and Linux; all 369 package checks, formatting,
diff checks and source-matching existing-artifact release audit pass. No fresh
release build or compiled-host load was run. Logs use `/private/tmp/oxide-verifier-guard-*`.

### CI Completion Layout Verified Locally

The CI layout adapter passes against a temporary copy of accepted Linux ARM64
evidence, and rejects contaminated stderr and a missing selection report with
empty stdout. Original evidence is mounted read-only and unchanged. This tests
layout/CLI behavior, not hosted workflow execution or x64 runtime acceptance.
Evidence: `/private/tmp/oxide-ci-completion-layout.json`, with empty `.err`.
Workflow YAML parses. The real hosted Linux x64 job remains unexecuted here.
All 388 script tests pass on macOS and Linux; all 369 package checks, formatting,
diff checks and release audit of existing source-matching artifacts pass. No
fresh full runner/bootstrap, release build or compiled-host load was performed.
Logs use `/private/tmp/oxide-ci-completion-*`; production gates remain open.

### Detailed Selection Receipt Validation

The final validator now refuses omitted or failed individual native-failure and
cancellation records, incomplete site recovery, incorrect handler-failure counts
and upgraded capacity claims. The previous validator checked selection summaries
but could accept missing detailed cancellation evidence. Three new regression
tests cover those omissions/contradictions; nine focused completion/read tests
pass. The accepted Linux ARM64 transcript is successfully revalidated read-only
with the stricter validator; no fresh full runner or bootstrap is claimed here.
Report: `/private/tmp/oxide-completion-detail-linux.json`, with empty `.err`.
All 387 final script tests pass on macOS and Linux; all 369 package checks,
formatting, diff checks and release audit of existing matching artifacts pass.
No fresh release build or compiled-host load was run for this validator-only fix.
Logs use `/private/tmp/oxide-completion-detail-*`. Other production gates remain open.

### Integrated Completion Receipt Passed

The fresh expanded pinned offline Linux ARM64 runner passes both bootstrap
generations, trusted verifier construction, 64 optimized/sanitized general
process checks, 60 admission checks, full optimized/sanitized TCP recovery,
selected native site/cancellation checks and the 8,320-response concurrent soak.
Final cross-report validation produces `completion.json` with empty
`completion.err` and `gateSequenceCompleted: true`; hosted and production
acceptance remain false. Evidence: `/private/tmp/oxide-completion-linux-evidence/run/`.

All 384 final script tests pass on macOS and Linux, including six completion and
bounded-file-read regression tests. The runner's early script stage has 382
tests; the two final file-read cases were added while it ran and verified in the
separate final full Linux suite. All 369 package checks, package formatting,
diff checks and source-aware release audit of existing matching artifacts pass.
No fresh package release build or compiled-host load is claimed for this
verification-only milestone. Logs use `/private/tmp/oxide-completion-*`.
Signed provenance, hosted x64, default-host migration and production gates remain open.

### Bounded Process Gate Verified Independently

The runner now retains `process.json`/`.err` for general native process
verification before admission/TCP/launcher/soak. Fresh independent Linux and
macOS ARM64 executions pass all 64 optimized/sanitized process checks, including
empty environment, held cwd, high-descriptor closure, capture/deadline bounds,
residual-group cleanup and service cancellation. The fixture uses the canonical
compiler resolver and Linux helper prefix without relaxing runtime policy.
All 378 script tests pass on both platforms, including pre-launch image refusal.
Reports: `/private/tmp/oxide-process-gate-{linux,mac}-final.json`; see
`docs/native-process.md` for limitations and failed initial fixture attempts.
No fresh full runner/bootstrap or hosted x64 execution is claimed here.

### Executable Admission Gate Verified Independently

The runner now invokes `native-process-admission-smoke.mjs` after trusted verifier
construction and retains `process-admission.json`/`.err`. The expanded verifier
checks image integrity before compiler execution and tests missing/symlinked
execute-directory refusal. Fresh independent execution against accepted Linux
and macOS ARM64 images passes 60 optimized/sanitized checks with empty stderr.
Linux uses the established canonical compiler grant and fixed helper prefix,
not a relaxation of native symlink refusal. All 376 script tests pass on both
platforms. See `docs/native-process.md` and `/private/tmp/oxide-admission-gate-*`.

No fresh full runner/bootstrap, hosted x64, signed authenticity or live executable
race protection is established by this separate gate execution.

### Native TCP And Slow-Client Gate Passed

Fresh pinned offline ARM64 verification now passes the complete runner with
the native TCP gate included. Both bootstrap generations, trusted verifier,
optimized/sanitized TCP suite, native site/cancellation checks and concurrent
soak pass. TCP evidence confirms four slow-client absolute-deadline recoveries
and four overlapping healthy-client recoveries across default/service profiles
and ASan/UBSan builds, with empty stderr. See `docs/native-service-soak.md` for
observations and limits. This is not hostile-load or production-SLO acceptance.

All 374 script tests pass on macOS and Linux; all 369 package checks pass.
Package formatting, diff checks and release audit of existing source-matching
artifacts pass. No fresh release build or compiled-host load was run for this
script-only integration. The initial run failed a newly added malformed unit
fixture; the corrected full run is in
`/private/tmp/oxide-tcp-gate-linux-evidence/final/`. Logs use
`/private/tmp/oxide-tcp-gate-*`. Hosted x64 and migration/security gates remain open.

### Exclusive Evidence Creation

The runner no longer uses `mkdir -p` after its early nonexistence check. Exclusive
`mkdir` prevents reuse of a competing directory or symlink created while the
platform preflight runs. Four deterministic collision regressions preserve
foreign directory/file/symlink/dangling-symlink state, and a fifth verifies that
a missing parent is not created. All five fail against the former runner and
pass against the fix. This protects initial directory acquisition only; it is
not descriptor-relative evidence writing, a stable-parent guarantee, signed
provenance, or the separate native check-to-exec race fix.

Fresh full Linux ARM64 verification passes both native bootstrap generations,
trusted verifier construction, selected native site/cancellation checks and
concurrent soak. The actual evidence directory has mode `0700`. All 372 script
tests pass on macOS and Linux, including the 17 runner refusal cases. All 369
package checks, package formatting and diff checks pass. Source-aware release
audit passes against the existing matching release and load evidence; no new
release build or compiled-host load was performed for this shell-only fix.
Evidence: `/private/tmp/oxide-exclusive-linux-evidence/run/` and
`/private/tmp/oxide-exclusive-{script-tests,package-tests,fmt}.log`, with audit
in `/private/tmp/oxide-exclusive-evidence-release-audit.log`. Hosted x64,
default Rust-host removal and the other production/security gates remain open.

### Architecture Preflight Verified Locally

The pinned offline Linux ARM64 runner passes with `--expect-arch arm64`, retaining
`platform.json` in `/private/tmp/oxide-platform-linux-evidence/run/`. Both native
bootstrap generations, trusted verifier construction, selected native site and
cancellation checks, and the 8,320-response concurrent soak pass. Requesting x64
on that same runtime fails with `native architecture mismatch`, empty stdout and
no destination directory (`wrong-arch.stderr` under the evidence parent).

All 367 final script tests pass on macOS and Linux; the 20 focused platform/runner
tests also pass on both. The initial sandboxed macOS full-suite attempt failed
because Clang could not create temporary files; the unrestricted rerun passes.
The runner's earlier bundled suite has 365 tests; the two additional refusal
tests were verified in the final full Linux suite after it completed.

Fresh package release passes 369 checks, exact bytecode reproduction, installed
execution/self-reproduction/ABI checks and the 173-source benchmark. Source-aware
release audit passes using the existing source-matching six-request load report;
no fresh compiled-host load was run for this script/workflow-only milestone.
Logs: `/private/tmp/oxide-platform-{release,release-audit}.log`,
`/private/tmp/oxide-platform-script-tests-unrestricted.log`, and
`/private/tmp/oxide-platform-linux-final-script-tests.log`.
Workflow YAML parses, but no hosted workflow execution has been performed.
Hosted Ubuntu/x64 and the other production gates remain open.

### ARM64 Container Runner Passed

The local-binding/frame `finish`/call-argument inlining boundaries clear the
previous image-backed bootstrap deadline failure in the pinned Linux ARM64
container. Both cold-reference and image-backed twenty-stage bootstrap/export
pass exact compiler/backend/entry regeneration with unchanged flags and deadlines,
and report no Rust launcher invocation. The full runner exits successfully after
the empty-environment compiler preflight, 353 script regressions, trusted native
verifier construction, selected native command/static-site/cancellation checks
and concurrent soak. Older failure/projection sections below are historical.

The selected launcher verifies bytecode/compile/lower/run/build/serve, pinned
digest refusal, no fallback, preserved programs after failures, recovery and
immediate rebind after SIGINT/SIGTERM. Five static-site requests verify exact
HTML/CSS, HEAD framing, ambient-file denial and recovery. The soak checks 8,320
exact responses over 39.26 seconds with eight concurrent clients, including
2,080 intentional handler failures. All RSS samples are 19,492 KiB and descriptor
counts remain four. These are workload observations, not latency-SLO, parallel
handler, slow-client or physical resource acceptance.

Evidence: `/private/tmp/oxide-frame-linux-evidence/run/`; runner completion is in
`/private/tmp/oxide-frame-linux-runner.log`. Toolchain: Node 22.23.3, Debian GCC
12.2.0, LinuxKit 6.10.14 ARM64. Sources and generated references were explicitly
refreshed from the changed backend; the source-only snapshot contains no Rust
binary, repository metadata, models or build caches. The owned container is
removed and the verification listeners shut down. This does not establish
independent cold compiler bootstrap, hosted Ubuntu/x64, release authenticity,
default Rust-host removal, live executable race protection or production readiness.

### Pop And Load Build-Cost Reduction

The generated backend now keeps operand `pop` and local `load` out of line,
alongside the existing `push` boundary. No helper logic, instruction charging,
build flags or deadlines change. Fresh VM-generated compiler/backend/entry C
builds successfully on the pinned Linux ARM64 toolchain with empty diagnostics
at 31.90/7.90/40.69 seconds. The earlier push-only sample measured
39.40/9.94/50.97 seconds. These are diagnostic, non-isolated samples, not runtime
throughput or capacity acceptance. Diagnostic binaries are removed, never run
or admitted. Evidence: `/private/tmp/oxide-pop-load-linux-final.json`.

The weighted image-backed compilation projection falls from about 250 to 201
seconds, excluding source execution, lowering, publication and verification.
It still exceeds the unchanged 180-second native aggregate deadline. No fresh
Linux second-generation image, trusted verifier/site/soak or production
acceptance is claimed. Further build-cost reduction is required; splitting a
single bootstrap to reset its clock is not an acceptable substitute.

### Bootstrap Build Cost Diagnostic

`scripts/native-bootstrap-cost.mjs` verifies an existing image, binds compiler,
backend and entry C to its bootstrap evidence, then profiles those three C inputs
with the existing diagnostic builder. It checks the profiler's actual snapshot
digests again before emitting projections. Diagnostic executables are never
admitted or executed and are removed. Compiler-child timeout/output limits and
empty environments are unchanged; Linux uses the fixed system prefix.

```sh
node scripts/native-bootstrap-cost.mjs /absolute/accepted-image \
  build/native-compiler.c build/native-driver.c
```

For the current fixed schedule it weights compiler/backend/entry measurements
as `[2,2,2]` for reference-seeded bootstrap and `[3,3,2]` for image-backed
bootstrap. Those are projections, not repeated-build measurements, lower bounds
or bootstrap acceptance. Source execution, lowering, publication, admission and
report construction are excluded. All reports retain `diagnosticOnly: true`,
`nativeBootstrapAccepted: false` and the unchanged 180-second execution ceiling.
Failed or incomplete build profiles do not produce a successful projection.
Thirteen focused arithmetic, rejection and snapshot-binding cases bring the
complete suite to 353, passing on macOS and actual Linux ARM64.

Actual Linux ARM64 repeated sampling measured compiler/backend/entry C at
39.40/9.94/50.97 seconds: 200.62 seconds projected reference-seeded C compilation
and 249.96 seconds projected image-backed C compilation. The preceding sample
projected 256.87 seconds image-backed. macOS measured 18.25/3.85/29.73 seconds,
projecting 125.76 seconds image-backed. All three builds succeeded with empty
diagnostics on each platform. Samples overlapped package verification and are
not isolated capacity measurements; prior reference-seeded bootstrap did pass,
so these projections do not replace observed gate results or prove every run
will fail. They identify C compilation as the next optimization target, not a
reason to increase ceilings or split work merely to reset budgets.

Reports: `/private/tmp/oxide-bootstrap-cost-linux-final.json` and
`/private/tmp/oxide-bootstrap-cost-mac.json`; initial Linux evidence is retained
at `/private/tmp/oxide-bootstrap-cost-linux.json`. No new bootstrap, export,
site/soak, physical resource or production acceptance is claimed in this
diagnostic milestone. The second-generation deadline gate remains open.

Host package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source benchmark and installed execution/self-reproduction
with host ABI. Existing source-matching load evidence passes audit; no fresh load
or AI hydration was run. Logs: `/private/tmp/oxide-bootstrap-cost-release.log`
and `/private/tmp/oxide-bootstrap-cost-release-audit.log`. Diagnostic containers
were removed; no verification service was started.

### Canonical Strip Grants

Bootstrap export now selects the fixed system strip executable with
`systemStrip()` in `scripts/native-system-compiler.mjs`. macOS retains
`/usr/bin/strip`; Linux resolves that alias and accepts only a regular,
non-symlink, non-set-id executable with a simple filename directly under
`/usr/bin`. The shared internal selector preserves compiler-selection behavior
and offers no arbitrary alias, PATH search or caller override. Resolution and
inspection errors reject without fallback. Export resolves strip before starting
bootstrap work; report-only runs do not need strip. This does not authenticate
system tools or lease paths against replacement; native admission is unchanged.

Twenty new selector tests bring the script suite to 340, passing on macOS and
actual Linux ARM64 under private umask. The normal/sanitized native process smoke
passes 190 cases on macOS, including strip-symlink grant refusal with entry bytes
and inode preserved. Twenty macOS bootstrap stages and export pass; the fresh
`/private/tmp/oxide-strip-grant-mac-image` passes image verification and all four
actual launcher run/build/publication/preservation checks.

Actual Linux reference-seeded bootstrap/export now passes all twenty stages and
produces `seed-image` with exact regeneration and no Rust invocation. The Linux
runner retains its report and image under
`/private/tmp/oxide-strip-grant-linux-evidence-parent/run`. Image-backed export
and subsequent verifier/site/soak results are recorded separately below.
Reference C and bytecode originated on macOS, so this is not independent cold
bootstrap proof. Evidence: `/private/tmp/oxide-strip-grant-*`.

The subsequent image-backed bootstrap stops inside the native process executor
with `execution deadline exceeded`, before its report/export completes. The
combined seed-build/bootstrap operation remains within the existing resource
profile only on runs that finish before that ceiling; no deadline was increased
or failure treated as acceptance. Diagnostics:
`run/image-bootstrap.err`. The main Linux runner therefore did not reach trusted
verifier construction, selected site or concurrent soak. Next is measuring and
reducing the combined Linux bootstrap cost, then repeating the second-generation
and remaining gates. First-generation export alone is not full Linux acceptance.

Separate checks against the successfully exported Linux seed image pass image
integrity verification, all four actual launcher cases and all 190 normal/
sanitized native process cases, including canonical strip execution and symlink
refusal preserving entry bytes/inode. Log:
`/private/tmp/oxide-strip-grant-linux-smoke.log`. These do not replace the failed
second-generation bootstrap or the runner's unexecuted verifier/site/soak gates.
No release authenticity, staging or physical resource acceptance is claimed.

Host package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source benchmark and installed execution/self-reproduction
with host ABI. Existing source-matching load evidence passes audit; no fresh load
or AI hydration was run in this milestone. Logs:
`/private/tmp/oxide-strip-grant-release.log` and
`/private/tmp/oxide-strip-grant-release-audit.log`. All owned containers were
removed; no verification service was started.

### Bootstrap Lookup And Evidence Policy

Native stage, seed, loop and setup-tool builders now share fixed platform flags:
macOS uses C11/O2; Linux adds `-B/usr/bin/`. The bootstrap adapter supplies the
platform to the loop, and cold reference preparation and the Linux preflight use
the same lookup prefix. Native report construction, native evidence verification
and Node image validation require the exact per-platform flag list. This is a
coordinated policy migration, not permission to supply arbitrary compiler flags.
Empty child environments, grants, executable admission and ceilings are unchanged.
The prefix affects GCC tool/support-file lookup; it does not authenticate those files.

All 320 script tests pass on macOS and actual Linux ARM64, including four new
wrong-flag publication refusals. On macOS, 188 optimized/sanitized process checks
pass, including literal build/tool argv for both platforms and invalid-platform
refusal; 94 native evidence checks pass, including synthetic per-platform
acceptance and wrong-platform flag rejection. Synthetic Linux policy checks on
macOS are not Linux execution acceptance. Twenty macOS image-backed bootstrap
stages pass with exact regeneration and no Rust invocation.

The actual Linux runner passes preflight, all script tests, all twenty bootstrap
stages and report construction, then stops at export with `process grant open
failed`: `/usr/bin/strip` is a symlink to `aarch64-linux-gnu-strip`. No exported
image or image-backed/site/soak gate is accepted. Failed-run evidence remains at
`/private/tmp/oxide-bootstrap-prefix-linux-evidence-parent/run`. Next is fixed
strip-alias selection with unchanged native symlink refusal, followed by export
and the remaining Linux gates. Reference C/bytecode originated on macOS, so this
is not independent cold-bootstrap proof. Other evidence:
`/private/tmp/oxide-bootstrap-prefix-*`.

A separate actual Linux report-only run passes all twenty stages, exact native
regeneration and native report verification, recording Linux ARM64 with
`["-std=c11","-O2","-B/usr/bin/"]` and no Rust invocation. It exports no image
and claims no physical resource acceptance. Report:
`/private/tmp/oxide-bootstrap-prefix-linux-report.json`. The isolated containers
were automatically removed. Fresh host load verification passes six requests
with zero failures using skipped model hydration; its temporary service was
stopped. This is not AI hydration, native site/soak or staging acceptance.

Host package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source (1,227,393-byte) benchmark and installed execution,
self-reproduction and host ABI. Audit accepts refreshed source-matching load
evidence. Logs: `/private/tmp/oxide-bootstrap-prefix-release.log` and
`/private/tmp/oxide-bootstrap-prefix-release-audit.log`.

### Bootstrap Compiler Grant Selection

The bootstrap adapter and its native setup-tool builder now use
`scripts/native-system-compiler.mjs`. Linux resolves only the fixed `/usr/bin/cc`
alias and accepts a regular non-symlink, non-set-id executable with a simple
filename directly under `/usr/bin`; macOS keeps `/usr/bin/cc`. Unsupported
platforms, malformed paths and filesystem failures reject without fallback.
Cold reference compilation and both native bootstrap compiler grants use the
selected path. The helper does not authenticate the compiler or freeze path
identity; native process admission remains unchanged.

Twenty selector cases and one Linux setup-grant regression bring the complete
script suite to 316, passing on macOS and actual Linux ARM64 under private umask.
Six isolated rejection fixtures initially omitted the new module; copying that
dependency restores their intended rejection assertions. Initial and final logs
are retained at `/private/tmp/oxide-bootstrap-alias-*`.

All twenty image-backed bootstrap stages pass on macOS using the fresh accepted
macOS image, with exact regeneration and no Rust invocation. No new image was
exported in this step. Report: `/private/tmp/oxide-bootstrap-alias-mac.json`.
Native stage flags, manifest/report policy and resource ceilings are unchanged;
canonical compiler grants alone do not provide full Linux bootstrap acceptance.

An actual reference-seeded Linux bootstrap now passes compiler-grant admission
and reaches the native stage loop. Its compiler child fails with
`collect2: fatal error: cannot find 'ld'` under the unchanged empty-environment
C11/O2 argv. This is the native bootstrap failure, not only a standalone probe
or launcher fixture. No report/image acceptance or export follows. The container
had networking disabled, read-only named source/reference mounts and automatic
removal. Full Linux suite and failure diagnostics are retained in
`/private/tmp/oxide-bootstrap-alias-linux-final.log`.

Next: migrate native stage/tool lookup flags and manifest/report validation
together, retaining deadlines and environment isolation, then repeat Linux
bootstrap and image/site/soak gates. Reference C and bytecode were generated on
macOS; this run does not prove independent cold bootstrap.

Host package release and release audit pass 369 checks, exact compiler/package
bytecode reproduction, the 173-source benchmark and installed execution,
self-reproduction and host ABI verification. Existing source-matching load
evidence passes audit; no fresh load or AI hydration was run. Release logs:
`/private/tmp/oxide-bootstrap-alias-release.log` and
`/private/tmp/oxide-bootstrap-alias-release-audit.log`.

### Launcher Compiler Alias Resolution

The current installed-launcher source resolves the fixed Linux `/usr/bin/cc`
alias with `/usr/bin/readlink -e` in an empty environment. It grants only a regular
executable with a simple filename directly under `/usr/bin`; invalid/missing
targets, traversal, multiline output and resolver failure reject without a build
fallback. macOS still grants `/usr/bin/cc`. Native admission still rejects symlink
grants, and no inherited PATH or caller compiler override is introduced.

Eight resolver regressions and one restrictive-umask publisher regression bring
the script suite to 295, passing on macOS and Linux ARM64 under umask `077`.
The initial private-umask run exposed four synthetic publisher fixtures relying
on creation modes; fixtures now explicitly set the modes they claim to publish.
Only fixtures changed: no image-adapter permission repair or admission relaxation.
Failed and final Linux runs are retained in `/private/tmp/oxide-linux-alias-linux.log`
and `/private/tmp/oxide-linux-alias-linux-final.log`.

The new `native-launcher-compiler-smoke.mjs <native-image>` exercises actual run,
build, published executable execution and existing-destination refusal with byte
and inode preservation. All four cases pass on both macOS and Linux ARM64 with
the current launcher. Linux uses entry C generated by the accepted macOS native
backend and compiled inside the isolated container; macOS initially uses a copied
accepted native compiler. This is test-image execution, not verified
image export. The initial macOS staging attempt lacked executable launcher mode;
after matching installation mode, the smoke passes. Logs:
`/private/tmp/oxide-linux-alias-mac-smoke-final.*`.
The Linux smoke result is the final JSON record in
`/private/tmp/oxide-linux-alias-linux-final.log`; no Rust was invoked.

Twenty image-backed native bootstrap stages and export pass on macOS with exact
regeneration. The fresh `/private/tmp/oxide-linux-alias-export` image passes
manifest/payload verification and all four launcher smoke cases. Logs are
`/private/tmp/oxide-linux-alias-bootstrap.*`,
`/private/tmp/oxide-linux-alias-image-verify.log` and
`/private/tmp/oxide-linux-alias-export-smoke.*`. This is a macOS image, not Linux
image acceptance. Platform CI now runs the focused launcher smoke and retains
its report with the existing always-upload evidence; hosted execution is unobserved.

Fresh host package release/audit pass all 369 checks, exact bytecode reproduction,
the 173-source benchmark and installed execution/self-reproduction/host ABI.
Audit uses existing source-matching load evidence; no fresh load or AI hydration
was performed. Logs are `/private/tmp/oxide-linux-alias-release.log` and
`/private/tmp/oxide-linux-alias-release-audit.log`. Formatting, shell/JavaScript
syntax, parsed workflow smoke/report wiring and diff checks pass.

Bootstrap compiler grants/build flags/report policy and the Linux runner's clean
environment preflight still require migration. Compiler path resolution does not
provide code authentication, transitive-toolchain validation or executable leases.
No full Linux image, package, hosted x64 or production acceptance is claimed.

### Application Builder Integration

`NativeCompilerBuild` in `oox-native.oox` now adds the fixed `-B/usr/bin/` prefix
for `build.platform=linux` in both source and bytecode build modes. macOS argv,
empty child environments, explicit capability grants, deadline, capture bounds
and executable admission remain unchanged. Linux crypto linking still adds
`-lcrypto` only for the generated marker. Launcher unit fixtures now model this
platform policy instead of inheriting PATH to hide the linker failure.

The native build smoke records exact argv for both platforms, with and without
crypto, and its compiler fixture rejects PATH/HOME/test-secret variables. All
286 script tests pass on both macOS and actual Linux ARM64, including all 18
previously failed launcher cases; 72 optimized/sanitized native build cases pass
on macOS. Linux unit results are retained in
`/private/tmp/oxide-linux-builder-linux-scripts-final.log`. An initial combined
container attempt stopped before native smoke and lost its container-local unit
log; subsequent runs retain output directly on the host. One intermediate
snapshot omitted the six runner guard tests; the final snapshot contains all 286.

Actual native Linux build then revealed a distinct admission failure:
`/usr/bin/cc` is a symlink through `/etc/alternatives/cc`, rejected by executable
grant opening. The canonical `/usr/bin/aarch64-linux-gnu-gcc-12` is a regular file.
The native smoke now explicitly grants that canonical path on Linux and adds
a compiler-symlink rejection case on both platforms. No provider admission check
was relaxed and the installed launcher still grants `/usr/bin/cc`; it remains
unaccepted on Linux. Failed native evidence and the compiler path inspection are
`/private/tmp/oxide-linux-builder-linux-native.log` and
`/private/tmp/oxide-linux-builder-compiler-path.log`.

With an explicitly granted canonical GCC executable, all 72 optimized and
ASan/UBSan native build cases pass on actual Linux ARM64 as well as macOS. These
include source/bytecode builds, application execution, publication, exact platform
argv and compiler-symlink refusal. The Linux entry C was generated with the
accepted macOS native image and built inside the network-disabled container;
this is not an independent cold bootstrap or a verified Linux image export.
The report explicitly marks installed-launcher compiler-path acceptance false:
`/private/tmp/oxide-linux-builder-linux-native-final.log`.

All twenty image-backed native bootstrap stages pass on macOS with exact current
entrypoint regeneration and no Rust invocation. No new image was exported. Report:
`/private/tmp/oxide-linux-builder-bootstrap.json`.

Host package/release checks pass: 369 tests, exact bytecode reproduction,
173-source benchmark and installed self-reproduction/host ABI. Initial audit
rejected stale load evidence after the source change; six current-source default
compiled-host requests pass with zero failures and the repeated audit passes.
Model hydration was skipped and the owned server was stopped. Logs are
`/private/tmp/oxide-linux-builder-release.log`,
`/private/tmp/oxide-linux-builder-load.log` and
`/private/tmp/oxide-linux-builder-release-audit-final.log`; the failed initial
audit is retained separately. This is not Linux package or AI acceptance.

Bootstrap stage builders, manifest/report `nativeBuildFlags` and the baseline
Linux runner preflight still use their existing C11/O2 policy. They must be
migrated together in a subsequent step; do not change reports to imply that
those builds already use the new application prefix. No full Linux image,
independent bootstrap or production acceptance follows from this narrow change.

### Explicit Lookup Diagnostic

The build profiler now offers a Linux-only, opt-in diagnostic:

```sh
node scripts/native-build-profile.mjs --linux-system-prefix \
  build/native-compiler.c build/native-driver.c
```

It appends the fixed `-B/usr/bin/` GCC prefix, retains an empty child environment,
the 170-second timeout and two-MiB capture bound, and records the resolution
policy and complete flags. It accepts no arbitrary prefix or inherited PATH.
This prefix affects GCC tool and support-file lookup, not just the linker.
It does not authenticate the system toolchain or modify native build policy.
Generated executables are not run or admitted and are removed after profiling.
The baseline runner remains unchanged and still fails its original preflight.

On the same pinned Linux ARM64 image below, both generated C references compile
with this diagnostic: compiler 1,258,770 source bytes, 2,670,496 executable bytes,
39.90 seconds; backend 449,267 source bytes, 821,360 executable bytes, 10.23 seconds.
Both exit zero with no stdout or stderr. Timings overlapped host release work and
are diagnostic, not a performance baseline. The unchanged minimal baseline still
fails with `cannot find 'ld'`; an isolated minimal compile and execution with the
prefix exits zero. Sixteen focused tests pass on both macOS and actual Linux.

Reports are `/private/tmp/oxide-linux-prefix-profile.json`,
`/private/tmp/oxide-linux-prefix-baseline.json` and
`/private/tmp/oxide-linux-prefix-focused-linux.log`. Containers used only explicit
read-only module/reference mounts, no networking, and automatic removal.

Next integration must make platform-specific flags explicit in native compiler
and bootstrap builders, manifest/report policy and launcher fixtures, followed
by exact regeneration and the complete Linux gate. Do not treat this successful
diagnostic as bootstrap, package or production acceptance.

Docker Desktop was started locally; Linux ARM64 execution is now available.
The isolated toolchain image is pinned to
`node@sha256:0e5f906573693feaa1e21057ebdcfdb5bd5021f050b2dc7c9deceb629c7da2a8`.
It provides Node 22.23.3 and Debian GCC 12.2.0 on Linuxkit 6.10.14 ARM64. Named
source directories and VM-generated C references were copied into an owned
container without Git metadata, model weights or host executables. Networking
was disabled during verification, with no writable repository mount.

The initial 277-test Linux snapshot passes 259 and fails 18 native launcher
cases. Their mock native builders cannot link under the empty environment:

```text
collect2: fatal error: cannot find 'ld'
compilation terminated.
```

The standalone C probe reproduces that failure and the final runner now stops
at this preflight. Bootstrap/export, verifier/site checks and soak are therefore
not accepted on Linux. Evidence is preserved at
`/private/tmp/oxide-linux-native-evidence/script-tests.log` and
`/private/tmp/oxide-linux-toolchain-evidence/`; the owned containers are stopped.

Next: define and test explicit compiler/linker tool resolution under the existing
empty-environment process contract, then repeat all Linux gates. Do not silently
inherit PATH, bypass the failed cases, change compiler flags or claim that a
different toolchain proves GCC acceptance. These are local container findings,
not an observed hosted Ubuntu/x64 CI result. VM-generated seed C does not prove
independent cold bootstrap. Package release, staging/security/physical-resource
gates and default Rust removal remain separate and incomplete.
