# Native Service Resource Soak

## CPU-Constrained Service Soaks

The service diagnostic accepts `--cpu-seconds=1..190` with `--peak-resources`:

```sh
node scripts/native-service-soak.mjs /absolute/current-image --concurrent --peak-resources --fd-limit=32 --cpu-seconds=3
node scripts/native-service-soak.mjs /absolute/current-image --queued-shutdown --peak-resources --fd-limit=32 --cpu-seconds=3
```

It composes in any CLI order with one workload mode, descriptor limits and
Linux address-space limits. The producer orders descriptor, address-space and
CPU options before the probe PID channel. API and CLI admission reject
noncanonical, duplicate, out-of-range, noninteger and unprobed limits before
image access. No CPU limit is enabled by default.

Configured reports add `cpuSecondsRequested`,
`cpuLimitPolicy: "child-only-never-raise-inherited-soft-or-hard"` and
`cpuEnforcement`, either `kernel-rlimit-cpu` on Linux or
`darwin-owned-leader-sampling-10ms-and-rlimit-cpu` on Darwin. These describe
requested launch policy and the selected adapter, not authenticated execution
attestation or an exact aggregate CPU ceiling. Existing resource, latency,
recovery and descriptor checks remain independent.

The Linux version-8 completion validator accepts this metadata only as a complete
triple with an integer from 1 through 190 and the exact Linux policy/adapter.
Both required soaks must agree, including whether CPU policy is configured.
Exact report-byte hashes bind the optional fields. Older reports with no CPU
fields remain supported. Darwin adapter metadata cannot establish Linux
completion. Physical-resource, hosted-runner and production acceptance remain
false. The full Linux runner now accepts `--cpu-seconds 1..190` and forwards
matching settings to both required soaks; the production launcher does not.

The service/evidence tests pass 98/98, including all CLI option permutations,
API refusal before image access, optional-field compatibility and malformed,
partial, mixed and platform-conflicting receipt refusal. Full tooling passes
841 checks and package conformance passes 411/411; release admission remains
21/29 with all 215 bytecode artifacts reproduced exactly. The scoped receipt is
`build/verification/service-cpu-policy.json`.
No sustained current-source CPU service-soak result is claimed:
none of the 98 local compiler images matched all four current source inputs.
Creating a matching local verification image was requested but has not yet
been authorized. Existing images and source-match checks were not altered.

## Opt-In Diagnostic CPU Supervision

The raw diagnostic probe accepts `--cpu-seconds 1..190` after optional
descriptor/address-space limits and before the PID channel and absolute command:

```sh
/absolute/probe --timeout-seconds 30 --fd-limit 32 --cpu-seconds 3 /absolute/program
```

Canonical decimal values, fixed option order and one occurrence are required.
The admitted child lowers soft and hard `RLIMIT_CPU`, preserves either lower
inherited value, and requires exact kernel readback before exec. Limit setup
failure exits 70 without executing the command. Supervisor limits are unchanged;
descendants inherit the per-process limits, not a shared aggregate allowance.

On Darwin, a local busy-loop experiment showed that ignoring `SIGXCPU` outlived
an equal soft/hard one-second limit until the separate four-second wall deadline.
Consequently the Darwin supervisor also samples its own unreaped direct child's
user-plus-system CPU every 10 ms, converts Mach absolute-time counters through
the system timebase, and kills the owned process group at the effective ceiling.
Timebase/accounting preflight failures refuse before exec; later accounting,
counter regression, observation or termination failures trigger cleanup and exit
70 without a resource measurement. The waitable leader prevents PID reuse during
sampling and cleanup. Linux uses kernel `RLIMIT_CPU` without Darwin sampling;
the new CPU path has not been verified on Linux in this checkpoint.

This is opt-in diagnostic enforcement, not a strict hard real-time ceiling:
scheduling and sampling can overshoot, descendants' CPU is not aggregated into
the observed leader counter, privileged post-exec changes are outside its
guarantees, and physical RSS is not bounded. The seven-field resource-report
schema is unchanged. A CPU kill leaves `timedOut: false`; this flag reports only
the wall alarm and does not attest which mechanism caused any signal.
Unconfigured probes do not query or sample these CPU limits. The service-soak
CLI now exposes opt-in configuration above; the production launcher does not.
`physicalResourceAcceptance` remains false.

All 37 probe tests pass on Darwin arm64, including a signal-ignoring busy worker
and cleanup of its background descendant,
idle wall timeout, inherited lower soft/hard limits, descendant inheritance,
malformed options, no-op setters, mismatched readback and injected accounting,
timebase, wait, interval and termination failures. A real native compiler run
under a three-second CPU/32-descriptor ceiling reproduced the current compiler
artifact byte-for-byte (plus the native output newline). Its receipt is
`build/verification/native-cpu-self-compile.json` and records source hashes,
requested limits and measured resources, not production acceptance.
The same receipt retains a clean ASan/UBSan supervisor run against a
signal-ignoring worker, terminated near one CPU second rather than the wall limit.

Platform references: Apple's
[resource-limit manual](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/setrlimit.2.html)
and [task resource-accounting implementation](https://github.com/apple-oss-distributions/xnu/blob/main/osfmk/kern/bsd_kern.c).

## Kernel Limit Readback

For configured descriptor or Linux address-space limits, the probe now reads
the kernel soft/hard limits back immediately after successful enforcement.
Both values must exactly match the computed ceiling, including preserved lower
inherited values. Readback errors or mismatches exit 70 without executing the
command. Unconfigured launches make no limit inspection/enforcement/readback
calls and retain their existing defaults and report schema.

Fault-injected probes verify refusal of setters returning success without the
requested change, readback errors and independent soft/hard mismatches. All
32 probe tests pass on macOS and offline Linux ARM64. Fresh real constrained
service reports pass with the hardened probe; evidence uses
`/private/tmp/oxide-limit-readback-{concurrent,queued,completion}.{json,err}`.
Reports still record requested policy, not signed kernel-limit attestation.
This pre-exec check is not an immutable limit lease: privileged post-exec
changes, descendant aggregate memory/handles and physical RSS enforcement
remain outside these guarantees. Production acceptance remains false.

## Address-Space-Constrained Soaks

On Linux, the service diagnostic accepts `--address-space-mib=64..4096` with
`--peak-resources`, optionally alongside `--fd-limit`. CLI flags compose in any
order with one workload mode; the producer orders the probe's fixed options
before its PID channel. Invalid API/CLI limits, duplicate/noncanonical values,
missing probe mode and unsupported platforms refuse before image access.

```sh
node scripts/native-service-soak.mjs /absolute/compiler-image --concurrent --peak-resources --fd-limit=32 --address-space-mib=64
node scripts/native-service-soak.mjs /absolute/compiler-image --queued-shutdown --peak-resources --fd-limit=32 --address-space-mib=64
```

Configured reports add `addressSpaceMiBRequested` and
`addressSpacePolicy: "linux-child-only-never-raise-inherited-soft-or-hard"`.
Linux completion requires both fields together, the exact supported policy,
an integer from 64 through 4096, and matching configuration/limits across both
soaks. Exact report hashes bind these fields in the version-8 receipt. Reports
with neither field remain compatible. This is requested launch policy, not an
observed exact kernel limit or authenticated attestation. Existing sampled RSS,
kernel peak, latency, recovery and descriptor checks still apply independently;
no RSS threshold is reinterpreted as an address-space bound. Defaults are unchanged.

Real Linux ARM64 soaks under requested address space 64 MiB and 32 descriptors
pass 8,320 requests each, with sampled maximum four descriptors, empty stderr
and all 12 queued clients closed without response bytes. Fresh reports combined
with seven matching retained reports pass completion validation. Evidence uses
`/private/tmp/oxide-address-soak-{concurrent,queued,completion}.{json,err}`.
This is not a fresh full native gate, hosted x64 or production memory acceptance.

## Opt-In Linux Address Space

The diagnostic resource probe also accepts `--address-space-mib 64..4096` on
Linux only, after an optional `--fd-limit` and before an optional `--pid-fd-3`:

```sh
/absolute/probe --timeout-seconds 30 --fd-limit 32 --address-space-mib 512 /absolute/program
```

Values are canonical decimal integers. Unsupported hosts, invalid values and
incorrect option order exit 64 before command execution. The admitted child
lowers both soft and hard `RLIMIT_AS` to at most the requested byte ceiling,
preserving either lower inherited limit. Inspection/enforcement failures exit
70 without executing the command. The supervisor's limits, default behavior
and resource-report schema remain unchanged.

This bounds per-process virtual address space, not physical RSS, aggregate
descendant memory or cgroup usage. Mappings, heap growth and stack growth can
fail under the limit; allocation failure must still be handled by applications.
Privileged processes can raise hard limits. See the Linux
[getrlimit manual](https://www.man7.org/linux/man-pages/man2/getrlimit.2.html).
The option is wired into the service diagnostic above and the full Linux gate
CLI (`--address-space-mib 64..4096`), but not the production launcher.
Physical-resource/production acceptance remains false.

Linux fixtures verify allocation refusal and recovery at 64, 128 and 4096 MiB,
preservation of an inherited 32 MiB limit when requesting 64, and injected
inspection/enforcement failures. All 30 probe tests pass on Linux and macOS;
macOS exercises unsupported-option refusal rather than Linux enforcement.
A real native compile-and-run passes with requested limits of 512 MiB and
32 descriptors, exact output and empty stderr. Evidence:
`/private/tmp/oxide-address-space-real/result.json`.

## Opt-In Child Descriptor Enforcement

The resource probe supports an optional child-only descriptor limit:

```sh
./native-resource-probe --timeout-seconds 5 --fd-limit 32 /absolute/command argument
```

Arguments are ordered: optional timeout, optional `--fd-limit`, optional
`--pid-fd-3`, then the absolute command and its literal arguments. The descriptor
value must be a canonical decimal integer from 16 through 1024. Invalid values
exit 64 before child execution. After startup admission and before exec, the
child reads `RLIMIT_NOFILE` and lowers both soft and hard limits to at most the
requested value, never raising a lower inherited limit. Inspection or enforcement
failure prints a diagnostic and exits 70 without executing the command. The
supervisor's own limits remain unchanged; existing status/resource measurements
and process-group cleanup still apply.

Real compiled fixtures verify `EMFILE` exhaustion at limits 16, 32, 64 and 1024,
recovery after closing descriptors, preservation of an inherited limit of 16
when requesting 32, and injected get/set failures. These pass on macOS and
offline Linux ARM64. The limit governs newly allocated descriptor numbers per
process and is inherited by descendants; it does not close already inherited
descriptors, aggregate all descendant handles, or restrict a privileged process
capable of raising hard limits. It is not an OS sandbox.

This option is not enabled by default in the service-soak CLI or production launcher.
Default soaks remain measurement-only, and `physicalResourceAcceptance` stays
false. Production descriptor policy, memory limits, fairness and latency SLOs
remain separate gates. The probe's measurement JSON schema is unchanged.

Run the repeatable diagnostic with a source-matching native compiler image:

```sh
node --test scripts/native-service-soak.test.mjs
node scripts/native-service-soak.mjs build/install/native-receipt-2026-10-09
node scripts/native-service-soak.mjs build/install/native-receipt-2026-10-09 --concurrent
node scripts/native-service-soak.mjs build/install/native-receipt-2026-10-09 --slow-clients
node scripts/native-service-soak.mjs build/install/native-receipt-2026-10-09 --queued-slow-clients
node scripts/native-service-soak.mjs build/install/native-receipt-2026-10-09 --queued-shutdown
node scripts/native-service-soak.mjs build/install/native-receipt-2026-10-09 --peak-resources
node scripts/native-service-soak.mjs build/install/native-receipt-2026-10-09 --queued-shutdown --peak-resources
node scripts/native-service-soak.mjs build/install/native-receipt-2026-10-09 --concurrent --peak-resources --fd-limit=32
node scripts/native-service-soak.mjs build/install/native-receipt-2026-10-09 --queued-shutdown --peak-resources --fd-limit=32
```

The verifier checks compiler-image integrity and source fingerprints, compiles a
small site through the installed native command, and links its generated C with
`cc -std=c11 -O2`. Compilation and application execution receive an empty
environment apart from a fixed system PATH. Imports are explicit source grants;
the application receives only the service profile and an ephemeral localhost
listener. No Rust compiler launcher runs in this path. Node and the system C
toolchain remain test/release-engineering dependencies.

`--fd-limit=16..1024` is an opt-in diagnostic requiring `--peak-resources`.
It composes with one workload mode in any CLI order. The service child is
launched through the probe with `--fd-limit` before its PID channel option;
every ordered descriptor sample must also fit the requested ceiling. Missing
probe mode, duplicate/malformed/out-of-range limits and invalid API values are
refused before image access. Configured reports add `descriptorLimitRequested`
and `descriptorLimitPolicy: "child-only-never-raise-inherited-soft-or-hard"`.
These describe requested launch policy, not an observed exact kernel limit or
authenticated attestation; a lower inherited limit remains lower. Unconfigured
reports retain their prior shape and default behavior. Physical-resource and
production acceptance remain false even for a successful constrained soak.

The actual language-owned `HttpServer` runs continuously, not one process per
request. After 128 warmup requests, 64 batches of 128 requests alternate healthy
200, missing-route 404, duplicate-Host 400 and recovered-handler 500 responses.
Every response is checked byte-for-byte. A 500 ms pause between batches tests
idle retention and keeps the measured workload above 30 seconds. Total: 8,320
requests and 2,080 explicit handler failures followed by healthy requests.

At warmup and after every batch, the verifier records RSS in KiB through `ps`
and numeric file-descriptor counts through macOS `lsof` or Linux `/proc`.
All 65 ordered samples are required. Every sample must remain below 128 MiB RSS,
within 16 MiB of the warmup RSS and at or below the warmup descriptor count.
These fixed diagnostic thresholds do not change native runtime quotas. Missing
sampling tools, invalid measurements, dropped/out-of-order samples, exceeded
thresholds, wire mismatches and premature process exits fail the check.

The service must stop cleanly on TERM, report all accepted/written requests and
handler failures without transport failures, and release its port for immediate
rebinding. Error cleanup destroys the active socket, kills/reaps the owned child
and removes test files. A four-minute watchdog bounds the application lifetime;
compiler subprocesses have their own deadlines.

## Raw Latency Samples

Reports retain `requestLatencySamples`, with four arrays of 2,080 unrounded
millisecond durations measured from client connect start through exact EOF,
including warmup. These contain timings only, not request payloads. The producer
and Linux completion validator recompute `requestLatencies` and
`requestLatencyTails` exactly. Present samples require complete categories,
matching array lengths, finite nonnegative numbers and complete tails. Historical
version-3 reports without samples remain supported.

This permits statistical reproduction, not authenticated provenance. Reordering,
edits preserving every aggregate, or coordinated sample/aggregate changes can
pass; there is no signature or trusted measurement channel added here.

Fresh macOS/offline Linux ARM64 queued-shutdown reports contain 8,320 timings in
248,680/248,727 bytes, below the existing 2 MiB report-reader limit. Both pass
exact responses, resources and shutdown/rebind with empty stderr; healthy p99.9
remains 3,806.519/3,810.476 ms with sixteen observations above 2,500 ms per
category. Evidence: `/private/tmp/oxide-raw-latency-{mac,linux}.json`.
Both completion layouts accept one fresh queued report plus prior matching
other reports and reject ten malformed/inconsistent records each. Evidence:
`/private/tmp/oxide-raw-latency-layout-results.json`, empty stderr. All 429 script
tests per platform, 369 package checks, package formatting and existing-release
audit pass. No fresh full runner, bootstrap, hosted workflow, release build,
compiled-host load or sanitizer soak is claimed; production gates remain open.

## Rare Latency Tails

Each report now includes `requestLatencyTails` for healthy, missing-route,
bad-request and recovered-handler responses. Each category retains its exact
request count, nearest-rank `p999Ms` (99.9th percentile), and `over100Ms`,
`over1000Ms`, `over2500Ms` counts. Thresholds are fixed diagnostic bins, not
accepted SLOs; counts compare raw measured durations strictly greater than each
threshold before the displayed percentile is rounded to three decimal places.
The existing `requestLatencies` shape and connect-start-to-exact-EOF clock are
unchanged, including warmup requests. No server-side parallelism is inferred.

A regression with eight 3,800 ms stalls among 2,080 requests keeps p99 at 5 ms
while p99.9 and all three counts expose the stalls. Boundary, nearest-rank,
zero, malformed, sparse and nonfinite input tests prevent misleading summaries.
Tail fields remain optional in historical version-3 reports; when present their
consistency is validated. The thresholds are not a production pass/fail policy.

The producer and Linux completion validator require exactly four latency
categories, complete per-category counts, known summary fields and finite,
nonnegative ordered percentiles. Present tails require complete categories,
matching counts, p99 <= p99.9 <= maximum and decreasing, nonnegative integer
threshold counts within the sample count. Each count also constrains every
nearest-rank percentile: a rank above the non-exceeding population must be in
the exceeding bin, allowing 0.0005 ms rounding slack for displayed values.
This catches a fast p99.9 paired with many multi-second requests without
rejecting raw durations near displayed threshold ties. Two hundred deterministic
mixed-boundary distributions exercise this arithmetic.

Fresh macOS and offline Linux queued-shutdown runs pass producer-side validation;
healthy p99.9 is 3,806.060/3,809.206 ms with sixteen requests above 2,500 ms per
category. Reports: `/private/tmp/oxide-latency-integrity-{mac,linux}.json`, empty
stderr. Both actual completion layouts accept copies of one fresh queued report
and prior matching baseline/other reports, and reject twenty altered latency
records each with empty stdout. The previous version-3 report without tails
also passes. Evidence: `/private/tmp/oxide-latency-integrity-layout-results.json`,
empty stderr. This is consistency validation and revalidation, not reconstruction
of raw samples, authenticated provenance or a new full runner/hosted execution.
All 427 script tests per platform, 369 package checks, package formatting, diff
checks and existing source-matching release audit pass. Production SLO and other
gates stay open; no fresh release artifact was built.

Fresh macOS and pinned offline Linux ARM64 concurrent baselines and queued-
shutdown runs each pass 8,320 exact responses, 2,080 recovered handler failures,
65 samples, bounded lifetime kernel RSS, clean shutdown and port rebind.
Queued runs additionally pass all eight cohorts and twelve-client shutdown.
Each queued category has sixteen requests above every threshold: 64 of 8,320
total requests (about 0.77%) exceed 2,500 ms. All baseline category counts are
zero, including the 100 ms bin. Healthy timing illustrates why p99 alone is
insufficient:

| Platform | Mode | p99 ms | p99.9 ms | Over 2,500 ms (healthy) |
| --- | --- | ---: | ---: | ---: |
| macOS ARM64 | Concurrent | 5.730 | 10.991 | 0 / 2,080 |
| macOS ARM64 | Queued shutdown | 7.116 | 3,806.780 | 16 / 2,080 |
| Linux ARM64 | Concurrent | 7.378 | 9.901 | 0 / 2,080 |
| Linux ARM64 | Queued shutdown | 12.610 | 3,809.729 | 16 / 2,080 |

Evidence: `/private/tmp/oxide-latency-tail-{mac,linux}-{baseline,queued}.json`,
with empty matching `.err` files. All 423 script tests pass per platform.
All 369 package checks, package formatting, diff checks and release audit of
existing matching artifacts pass. The two new Linux reports also pass version-3
validation with prior matching other gate reports, without modifying originals:
`/private/tmp/oxide-latency-tail-revalidation.json`, with empty stderr. This checks
report compatibility, not a new full runner or authenticated report provenance.
The runs overlap local verification; no isolated benchmark, accepted SLO,
parallel handlers or physical enforcement is claimed. No fresh full runner/
bootstrap, hosted workflow, release build, compiled-host load or sanitizer soak
was executed for this additive diagnostic change. The prior fresh version-3
runner remains separate historical evidence.

## Lifetime Kernel Peak RSS

`--peak-resources` runs the ordinary eight-client soak under the native resource
probe. It can accompany exactly one workload flag in either order, including
`--queued-shutdown`; duplicate, unknown or conflicting workload flags refuse.
The programmatic `peakResources: true` option also composes with slow-peer
and queued-shutdown modes. The probe forwards TERM/INT to its service process
group, enforces its own 190-second deadline, reaps the child and emits `wait4`
CPU time, elapsed time and lifetime high-water RSS. macOS bytes and Linux KiB are
normalized to bytes. An optional private descriptor-3 PID channel identifies the
service for the existing 65 RSS/descriptor samples; that descriptor is closed
before service exec. Missing/unwritable channels refuse; failed writes kill/reap.
The existing stdout and strict single-line resource diagnostics are unchanged.

The soak requires normal exit, no timeout/signal, at least 30 seconds of measured
service lifetime and kernel peak RSS at or below 128 MiB. Unexpected service
stderr still fails. Reports add `kernelPeakMeasured`, `kernelResources` and the
measurement description. A touched-and-freed 32 MiB regression demonstrates that
the probe retains transient memory peaks, unlike post-batch sampling.

Standalone measurement remains optional. The Linux runner and hosted workflow
now require it for concurrent and queued-shutdown soaks. Version-3 Linux receipts
require both `kernelPeakMeasured: true` and strict kernel records: normal exit,
no signal/timeout, bounded peak and measured lifetime covering the reported soak
duration. Missing, malformed or contradictory records refuse completion. The
same nine report names are retained; no additional report is substituted for
either soak. Historical version-2 receipts did not require these kernel records.
The fresh full Linux ARM64 runner now passes version 3 with required lifetime
peaks in both reports. Evidence is retained at
`/private/tmp/oxide-peak-required-linux-evidence/run/`; concurrent/queued peaks
are 20,963,328/19,480,576 bytes. Each verifies 8,320 exact responses and 2,080
handler failures, and queued shutdown closes all twelve clients and rebinds.
Both runner/CI report layouts reject sixteen altered peak records each. This
new full-run evidence supersedes the earlier opt-in status, not its historical
measurements or the remaining physical/latency/hosted acceptance boundaries.
It does not establish physical enforcement, total process-tree memory, kernel
socket buffers, peak descriptor count, production capacity or a latency SLO.
`physicalResourceAcceptance` remains false. Native runtime quotas are unchanged.

Fresh ordinary concurrent runs pass on macOS and pinned offline Linux ARM64.
Final hardened-probe runs also compose peak measurement with eight four-peer
cohorts and twelve-client queued shutdown. Each verifies 8,320 exact responses,
2,080 recovered handler failures, 65 samples, normal exit, no timeout and port
rebind. Final peaks are 19,415,040 bytes on macOS and 19,828,736 bytes on Linux;
measured service lifetimes are 73.682/72.384 seconds. Healthy maximum latency
remains 3,812.368/3,820.166 ms, not production acceptance. Evidence:
`/private/tmp/oxide-kernel-peak-{mac,linux}-queued-final.json`, with empty `.err`.
The ordinary baseline reports use the same prefix without `-queued-final`.
All 418 script tests per platform and 369 package checks pass, along with package
formatting, diff checks and release audit of existing matching artifacts.
No fresh release build, full runner/bootstrap, hosted x64 or sanitizer soak is
claimed. Local overlapping verification is not an isolated performance benchmark.

## Sustained Slow-Client Interference

`--slow-clients` selects eight concurrent workload clients and adds one incomplete
request before every other measured batch: 32 slow connections over the same
8,320 exact responses and 2,080 recovered handler failures. The listener uses a
1,000 ms absolute connection deadline; the slow peer sends an incomplete Host
field, then another byte every 100 ms. After 200 ms, the normal batch begins.
The overlap timestamp is the first actual healthy socket connection event, not
the time a connection attempt was scheduled. Each slow peer must receive no
response and close in the existing 900-2,500 ms diagnostic window despite
continued trickling. All 128 healthy responses must finish by 1,500 ms after
that closure. Every round retains write timestamps, closure/overlap times and
healthy request count; missing, reordered or inconsistent rounds fail.

The server must report exactly 8,352 accepted connections, 8,320 written
responses and 32 transport failures, then stop cleanly and permit immediate
port rebinding. Healthy latency includes the wait behind the slow request.
The existing 65 RSS/descriptor samples remain post-batch measurements, not
peak measurements while slow/healthy sockets are active. Nine tracked client
sockets demonstrate the extra slow peer; this does not imply parallel handlers.
Resource ceilings and native quotas are unchanged. This opt-in diagnostic is
separate from the ordinary Linux runner completion receipt.

This bounded single-slow-peer workload does not establish hostile saturation
capacity, fairness under multiple queued slow peers, physical resource
enforcement or a production latency SLO. Baseline and slow-client reports must
not be treated as interchangeable acceptance evidence.

### Local ARM64 Results

Fresh macOS and pinned offline Linux ARM64 runs pass both the ordinary concurrent
baseline and final slow-client mode. Each slow run verifies 32 absolute-deadline
closures, 8,320 exact responses, 2,080 recovered handler failures, all 65 resource
samples, clean TERM shutdown and immediate port rebinding. Stderr is empty.

| Platform | Mode | Healthy p99 ms | Healthy max ms | Elapsed ms | Max sampled RSS KiB |
| --- | --- | ---: | ---: | ---: | ---: |
| macOS ARM64 | Baseline | 6.730 | 16.809 | 40,591 | 18,960 |
| macOS ARM64 | Slow clients | 802.911 | 804.719 | 72,514 | 18,960 |
| Linux ARM64 | Baseline | 7.688 | 22.365 | 39,404 | 19,300 |
| Linux ARM64 | Slow clients | 803.886 | 806.514 | 71,619 | 19,772 |

All sampled descriptor counts are four. Slow closures range from 1,000.12 to
1,002.04 ms on macOS and 999.69 to 1,002.71 ms on Linux. Reports:
`/private/tmp/oxide-sustained-slow-{mac,linux}-final.json` and `-baseline.json`,
with matching empty `.err` files. Script regression suites pass all 406 tests
on each platform, including complete-round and malformed-evidence checks.

These runs overlapped other local verification work and are not isolated
performance benchmarks. The roughly 803 ms healthy p99 under interference
exposes sequential head-of-line blocking, not acceptable production latency.
`parallelHandlers`, `latencySloAccepted` and `physicalResourceAcceptance` remain
false. Hosted x64, multi-slow-peer saturation and production acceptance remain
unverified. No fresh full bootstrap or full Linux runner is claimed here.

## Queued Slow-Peer Cohorts

`--queued-slow-clients` queues four incomplete trickling peers ahead of the
eight-client exact-response batch. Eight cohorts occur before measured batches
1, 9, 17, 25, 33, 41, 49 and 57. Each peer connects before the next is created,
then sends a byte every 100 ms; healthy work starts after a 200 ms pause.
The report retains the first actual healthy connect timestamp, every peer's
write/closure timestamps and response bytes, and completion of all 128 healthy
responses in that cohort. Total counts remain 32 slow failures, 8,352 accepted
connections, 8,320 exact responses and 2,080 recovered handler failures.

The oracle requires every cohort, four peers in observed connection order,
no slow response, healthy overlap before the first closure, and bounded healthy
recovery after the last closure. Under the current sequential listener, each
closure interval must fit the existing 900-2,500 ms diagnostic window, with
continuous trickling in that interval. A queued peer's client lifetime includes
time before the server accepts it: this is not a 1,000 ms connect-to-close
deadline. The interval oracle observes closures, not an instrumented server
accept timestamp. Future parallel handling would need a different acceptance
oracle rather than silently reusing this sequential expectation.

The peak tracked client count is twelve. All 65 resource samples are still
post-batch, not active-socket peak measurements. Per-cohort evidence matters:
pooled p99 can hide the small number of requests delayed by the queue, so
maximum latency and individual cohort times must also be inspected.
This remains a bounded localhost diagnostic, not arbitrary saturation,
fairness, physical enforcement, sanitizer coverage or a production SLO.

### Cohort ARM64 Results

Final macOS and pinned offline Linux ARM64 cohort runs pass all eight cohorts,
32 slow-peer closures, 8,320 exact responses, 2,080 recovered handler failures,
65 bounded resource samples and clean TERM shutdown/immediate port rebinding.
The macOS ordinary concurrent baseline and Linux single-slow-peer mode also
pass after the cohort addition. All 409 script tests pass on each platform.

| Platform | Healthy p99 ms | Healthy max ms | Elapsed ms | Max sampled RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| macOS ARM64 | 9.970 | 3,806.287 | 72,578 | 18,960 |
| Linux ARM64 | 10.483 | 3,810.658 | 71,509 | 19,840 |

All sampled descriptor counts are four and stderr is empty. Reports:
`/private/tmp/oxide-queued-slow-{mac,linux}-final.json`; regression mode reports
are `/private/tmp/oxide-queued-slow-mac-baseline.json` and
`/private/tmp/oxide-queued-slow-linux-single.json`, with matching `.err` files.
The maximum exposes roughly 3.8 seconds of compounded head-of-line delay that
pooled p99 masks. Runs overlapped other local verification, so these are not
isolated performance benchmarks or production latency acceptance. All existing
false parallel-handler, physical-resource and SLO flags remain false.

## Shutdown With Queued Clients

This mode is now required by `linux-native-check.sh` and the hosted platform
workflow. Version-3 Linux completion receipts require its report and empty
stderr, matching ordinary-soak fixture/C/source-grant fingerprints and complete
cohort/shutdown detail plus lifetime kernel peaks in both soaks. Historical
version-2 receipts covered shutdown without required peaks; version-1 receipts
did not include this shutdown gate.

`--queued-shutdown` first runs the same eight four-slow-peer cohorts, then opens
another four incomplete trickling connections and eight complete healthy
requests. After all twelve clients connect and a 200 ms pause, it sends TERM
while the first incomplete exchange is active. The client sockets may close
via EOF or reset; neither is treated as an HTTP response. Every client must
close and receive zero response bytes. Closure must finish within 2,500 ms of
TERM and the process must be reaped within 3,000 ms of setup starting.

The final server counters must show one additional accepted/failed exchange,
not acceptance of the healthy backlog: 8,353 accepted, 8,320 written and 33
transport failures, plus the same 2,080 recovered handler failures. Counter
validation precedes the shutdown evidence's `activeConnectionsAccepted` field.
The stopped service must immediately release its port for rebinding. Bounded
cleanup settles all client completions before removing fixture state.

This checks TERM shutdown during an incomplete read with a bounded localhost
backlog. It does not establish active-handler preemption, SIGINT/HUP parity,
crash recovery, arbitrary backlog capacity or physical peak enforcement. The
existing 65 resource samples are collected before the shutdown clients open;
they must not be represented as measurements of this extra twelve-client burst.

### Queued Shutdown ARM64 Results

Fresh macOS and pinned offline Linux ARM64 `--queued-shutdown` runs pass the
full cohort workload and final queued-client shutdown. All twelve clients close
with no HTTP response; server counters prove exactly one extra accepted/failed
exchange and no new written response. Both processes exit cleanly with empty
stderr and immediately permit port rebinding.

| Platform | TERM-to-client-closure ms | Setup-to-process-reap ms |
| --- | ---: | ---: |
| macOS ARM64 | 798.375 | 1,002.251 |
| Linux ARM64 | 797.331 | 1,002.454 |

Reports: `/private/tmp/oxide-queued-shutdown-{mac,linux}.json` and matching empty
`.err` files. The ordinary macOS concurrent baseline also passes after this
addition. All 411 script regressions pass on each platform, including refusal
of missing closures, response bytes, extra accepted exchanges, invalid mode
combinations and unbounded drain/reap evidence. These observed timings are not
a deployment shutdown SLO; runs overlapped other verification work. Physical
and production acceptance flags remain false, and no fresh full bootstrap,
full Linux runner or sanitizer workload is established here.

## Bounded Concurrent Clients

### Per-Request Latency Evidence

Both modes now retain `requestLatencies` for healthy 200, missing-route 404,
duplicate-Host 400 and recovered-handler 500 responses. Each request starts a
monotonic client timer immediately before connection creation and ends after
response EOF is delivered. Connection setup and server queueing are included;
batch pauses and compilation are excluded. Only exact validated responses enter
the report. Each category must contain exactly 2,080 measurements, including
warmup. Reports provide count, minimum, nearest-rank p50/p95/p99 and maximum,
rounded to three decimal places. Oracle tests cover numeric ordering, percentile
boundaries, immutability, precision, single/zero samples and invalid evidence.

Final local macOS ARM64 runs against `native-arity-tail-2026-10-09` pass:

| Mode | Healthy p50 ms | Healthy p95 ms | Healthy p99 ms | Healthy max ms | Elapsed ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sequential | 0.604 | 1.202 | 2.420 | 5.446 | 40,096 |
| Eight clients | 4.861 | 9.029 | 10.350 | 13.193 | 40,115 |

Both execute all 8,320 exact requests, recover 2,080 handler failures, retain four
descriptors in all 65 samples, grow sampled RSS by 464 KiB and pass clean shutdown
and immediate port rebinding. All 261 script tests pass. CI already uploads both
JSON reports and therefore retains the four latency categories without a new
artifact path. Evidence: `/private/tmp/oxide-soak-latency-*`.

These are single-run local client measurements, not production SLOs, peak resource
measurements, parallel handler execution or hostile slow-client capacity.
`latencySloAccepted` and `physicalResourceAcceptance` remain false. No compiler/
runtime source or quota changed, and no new image/bootstrap is claimed.

`--concurrent` retains the same 8,320 requests, four exact response oracles,
2,080 recovered handler failures, 65 resource samples, fixed thresholds and
minimum 30-second workload. It schedules each 128-request batch with eight
workers. Every request index is issued exactly once, and the observed peak of
live client sockets must equal eight. The default invocation remains sequential
and must observe a peak of one. There is no unbounded `Promise.all` over requests.

On any exchange failure, workers stop scheduling new requests and settle all
active exchanges before propagating the original error. Each client has a
10-second timeout; premature response closure rejects. Every socket is destroyed
in its exchange's `finally`, with a final owned-socket/process cleanup as well.
Batch unit tests verify exact coverage, bounded overlap, failure settlement,
small batches and invalid dimensions. CI runs both modes on macOS/Linux and
uploads distinct sequential and concurrent JSON reports.

The server still executes one handler at a time. This measures eight queued/
active clients and post-batch RSS/descriptor retention, not eight simultaneous
handlers, peak resource use, hostile slow-client load or a latency/throughput SLO.
Reports retain `parallelHandlers: false`, `latencySloAccepted: false`,
`slowClientsIncluded: false`, `productionListenerMigrated: false` and
`physicalResourceAcceptance: false`. Only the optional mode reports
`concurrentLoad: true`; it also records `concurrentClients` and `peakClientSockets`.
Local macOS ARM64 acceptance passes against
`build/install/native-receipt-2026-10-09`. The eight-client mode completes all
8,320 requests in 38,773 ms with 2,080 recovered handler failures and an observed
eight-socket peak. All 65 samples retain four server descriptors; RSS grows from
18,832 to 19,296 KiB (464 KiB), with maximum and final samples at 19,296 KiB.
The refactored default sequential mode also passes 8,320 requests in 38,498 ms,
with a one-socket peak and the same resource figures. Both stop cleanly and
immediately rebind their ports. All 225 script tests pass. This verification-only
change reuses the accepted image; it does not claim new bootstrap or Linux
acceptance. Evidence uses `/private/tmp/oxide-concurrent-soak-*`.

Fresh release and final source-aware audit pass, including 369 package checks,
exact compiler/package bytecode reproduction, 173-source benchmarking and
installed launcher execution/self-reproduction/host ABI. Formatting, diff and
workflow YAML checks pass. All owned soak and release processes have exited.

The platform workflow runs the oracle tests and real verifier on macOS and
Linux and uploads `build/native-service-soak-verification.json` with native
bootstrap evidence. Configuring that job is not evidence that it has passed.

## Scope

### Linux ARM64 TCP Recovery Verified

The shared Linux runner now requires `native-tcp-smoke.mjs` after native image
and trusted verifier construction, before launcher checks and the concurrent
soak. Fresh pinned offline Linux ARM64 execution passes the full TCP suite,
including four absolute-deadline slow-client cases and four overlapping
slow/healthy-client cases across default/service profiles and optimized/ASan/UBSan
builds. Mixed-client slow-peer closure ranges from 1000.52 to 1001.99 ms;
healthy replies finish within 1.52 ms after it. Raw timings are retained, not
promoted to production latency acceptance. Shutdown/drain/rebind checks pass.

Evidence: `/private/tmp/oxide-tcp-gate-linux-evidence/final/tcp.json`, with empty
`tcp.err`. The complete runner also passes both bootstrap generations, trusted
verifier, selected site/cancellation checks and the 8,320-response concurrent
soak. All 374 script tests pass on macOS and Linux, including two new exact
timing-boundary oracle cases. All 369 package checks, formatting and source-aware
release audit pass; existing matching release/load artifacts were reused, with
no fresh release build or compiled-host load for this verification-only change.
The initial runner attempt stopped at a malformed new unit fixture before
bootstrap; the corrected final run is the accepted evidence.

Older sections saying Linux execution is pending are historical for this ARM64
container. Hosted Ubuntu/x64 remains unverified. Sequential head-of-line blocking,
sustained hostile load, staging and physical/SLO acceptance remain open.

### Slow-Client Deadline Recovery

The separate `native-tcp-smoke.mjs` suite now sends an incomplete HTTP header and
continues writing one byte every 100 ms without a terminating newline or client
half-close. Incoming bytes must not renew the granted 1,000 ms connection
deadline. The evidence oracle requires at least three writes, no gap over 500 ms
including the closure gap, zero response bytes and closure between 900 and
2,500 ms. A 3,000 ms client watchdog fails the test; it does not admit a timeout
as success. Timing slack is test scheduling tolerance, not a runtime quota change.

The same language-owned server then receives a complete healthy request with an
exact 200 response. Its counters must show two accepted requests, one written
response and one failed exchange, followed by clean request-limit shutdown.
The four new scenarios cover default/service profiles in optimized and ASan/UBSan
builds. Unit negative controls reject missing/stalled/out-of-order writes,
premature/late closure, nonfinite timing and response contamination. Both the
oracle and actual native scenarios run through the existing platform CI suite.
Local macOS ARM64 verification passes all four scenarios and the full native TCP
suite against `build/install/native-receipt-2026-10-09`. All 222 script tests pass.
No runtime/compiler code or quotas changed, so this reuses the accepted image
rather than claiming a new bootstrap. Evidence uses
`/private/tmp/oxide-slow-client-*.log`. Fresh release and final source-aware audit
pass: 369 package checks, exact compiler/package bytecode reproduction,
173-source benchmarking and installed launcher self-reproduction/host ABI.
All owned native HTTP and release children have exited. Linux execution remains
pending platform CI.

This is one active slow client followed by a healthy request, not concurrent
load or capacity acceptance. The server is sequential: another client can wait
behind the active connection until its deadline. This regression does not remove
that head-of-line blocking or prove availability under sustained hostile load.

### Mixed Slow And Healthy Clients

The native TCP suite also starts a complete healthy request while the incomplete
header is still being trickled. Four additional optimized/ASan/UBSan default/
service scenarios retain the slow-client absolute-deadline oracle, require zero
response bytes for that incomplete request, and check exact healthy response bytes
and the same two-request server counters. Both client sockets are owned and
destroyed during cleanup; the healthy exchange has a 3,000 ms watchdog and its
rejection is captured immediately, even if it finishes before the slow client.
The slow writer stops on peer EOF rather than writing after shutdown.

Reports preserve each scenario's `queuedAtMs`, `slowClosedMs`, `healthyClosedMs`,
profile and sanitizer mode. Healthy client connection establishment must precede slow-client
closure by at least 100 ms; its response must finish no later than 1,500 ms after
that closure. These are observation tolerances, not new runtime quotas or SLOs.
The oracle permits an earlier healthy response so a future parallel server is
not rejected for avoiding head-of-line blocking. Unit negative controls cover
missing overlap, nonfinite/negative/out-of-order timing and late recovery.
Local macOS ARM64 verification passes the full native TCP suite and all four
mixed-client scenarios against `build/install/native-receipt-2026-10-09`.
Healthy connections establish within 0.20 ms of the first client's start;
slow connections close between 1,000.49 and 1,000.77 ms. Healthy responses
finish between 0.31 and 1.65 ms after slow-peer closure in this bounded fixture.
Raw per-scenario timings are retained in the JSON report, not interpreted as a
production latency SLO. All 226 script tests pass. No runtime/compiler code or
quotas changed, so this reuses the accepted image without a new bootstrap claim.
Evidence uses `/private/tmp/oxide-mixed-client-*`; Linux execution remains pending CI.

Fresh release and final source-aware audit pass: 369 package checks, exact
compiler/package bytecode reproduction, 173-source benchmarking and installed
launcher execution/self-reproduction/host ABI. Formatting and diff checks pass.
All owned native TCP and release verification processes have exited.

This is one incomplete request overlapping one healthy client, not sustained
hostile traffic, eight slow clients, concurrent handlers or capacity acceptance.
Linux/staging, peak resources and production availability remain separate gates.

This is a sampled, small-response resource diagnostic, not peak RSS
measurement, a long-duration production soak, hostile concurrent/slow-client load,
maximum-size binary-response acceptance or sanitizer memory profiling. It does
not establish CPU/latency SLOs, TLS/database/AI provider readiness, default-host
migration or clean-host/staging acceptance. Reports intentionally retain
`physicalResourceAcceptance: false`, `productionListenerMigrated: false` and
`concurrentLoad: false` in the default sequential mode. Full physical-resource
and production gates remain open.

## Local Evidence

On macOS ARM64, the source-matching
`build/install/native-qualified-calls-2026-10-08` image passed 8,320 requests,
2,080 recovered handler failures, clean shutdown and immediate port rebinding.
The workload lasted 38,404 ms. Warmup RSS was 19,056 KiB; the maximum and final
sample were 19,520 KiB. All 65 samples retained four descriptors. Post-warmup
RSS growth was 464 KiB, with no further sampled growth after request 256.
This local result does not establish Linux acceptance.

All 99 verification-script unit tests pass, including independent RSS ceiling,
growth, descriptor, missing-sample and sample-order negative controls. Evidence:
`/private/tmp/oxide-service-soak-final.json` and
`/private/tmp/oxide-service-soak-all-node-tests-final.log`. Earlier short development runs
are not sustained-soak acceptance evidence.

Full package release verification also passes: 351 package checks, exact compiler
and package bytecode reproduction, 155-source benchmarking, isolated installed
launcher execution/self-reproduction and host ABI checks. The final source-aware
release audit, package formatting and diff checks pass. Logs:
`/private/tmp/oxide-service-soak-release.log`,
`/private/tmp/oxide-service-soak-audit-final.log` and
`/private/tmp/oxide-service-soak-format.log`.
This milestone changes verification scripts, CI and documentation, not compiler
or runtime behavior. It reuses a verified source-matching native image rather
than claiming a newly regenerated native compiler or rerun engine suite.

The subsequent time/random provider image
`build/install/native-time-random-2026-10-08` also passes the same 8,320-request
workload in 38,633 ms. All 65 samples retain four descriptors; RSS grows from
19,040 to 19,504 KiB and then stays flat. Evidence is
`/private/tmp/oxide-time-soak.json`. This is retained as historical evidence.

The current file-publication image
`build/install/native-file-publication-2026-10-08` passes the same workload in
38,607 ms, with four descriptors in all 65 samples and RSS growing from 19,056 to
19,520 KiB, then flat from request 256 onward. Evidence:
`/private/tmp/oxide-publication-soak.json`. The example command uses this latest
source-matching image at that milestone; the current command examples now use
the accepted receipt image. Earlier historical results are not overwritten.
