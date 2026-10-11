# Language-Owned Bootstrap Evidence

## Native Process Provider

The backend now exposes [Process.runText](native-process.md). Generated `.oox`
executables can run explicitly granted native tools with literal arguments,
empty environment, a held working directory and bounded text capture. The smoke
suite includes optimized/sanitized C compiler invocation and service-compatible
cancellation. The [native stage executor](native-bootstrap-process.md) now uses
this provider for actual measured stages, admitting results before publication.
Node starts the executor and retains seed/tool C builds and orchestration transport;
it no longer directly spawns stage binaries or the C resource probe. Evidence
requires `processDriverSourceSha256` instead of `resourceProbeSha256` and exact
executor regeneration before export. Path-based execution
has a check/exec race, and grants are neither content authentication nor a child
sandbox. Physical resource enforcement and Linux acceptance remain open.

The executor also owns the six generated-stage C builds. Native stage/build-name
and source admission precede source publication and compiler execution; `.oox`
constructs fixed C compiler argv and applies child-result policy before accepting
the next binary. Build receipts are outside the twenty measured stage rows.
The initial seed/executor and auxiliary tool builds remain host-owned.

Stage command semantics are now native too: the executor reads its own `.oox`
program to derive resource profile, configuration flags/values and source names.
The adapter supplies `binding.source/<key>` and `binding.output/<key>` absolute
path grants, not positional argument arrays. Missing/relative required bindings
fail before child execution; legacy `argument.*` and compiler configuration
overrides cannot change the command. Build-name validation reads the same program
instead of a separate table. Node still controls iteration, executable/path
binding, initial tool setup and report transport.

The executor now applies `stageText` output admission directly to captured
stdout after child-result admission and before atomic publication. `stageOutput`
delegates to the same policy for the subsequent staged-file recheck. Required
reference grants are supplied to the executor; wrong stdout and missing
references cannot become staged output. Ordinary stages use exact comparisons;
captured C stages 9/12 retain prefix admission followed by later exact regeneration
checks. This is not independent authentication of those captures.

## Process Lifecycle Boundary

`scripts/native-resource-probe.c` remains an independently tested OS transport,
but is no longer the bootstrap stage execution path. Each child becomes the leader of a dedicated process group
before `execv`; the parent also establishes that group to close the launch race.
SIGINT/SIGTERM are forwarded to the group and the bounded alarm sends SIGKILL
to the group. After leader exit, the probe uses `waitid(WEXITED | WNOWAIT)` to
keep its PID reserved, kills remaining group members, and then reaps the leader
with `wait4` for its status and resource measurements. Cleanup also applies to
successful commands that launch background workers holding inherited pipes.

The probe does not become a subreaper, measure aggregate descendant RSS, or
contain children that deliberately change process groups/sessions. It cannot
clean up after its own SIGKILL, host crash, or a transport failure that kills it
without invoking its handlers. Those boundaries still need separate acceptance.
Node still owns executor launch, accepted-receipt decoding and orchestration.
The native provider and executor are accepted locally; full language-owned
orchestration remains open. The existing macOS/Linux
CI resource-probe suite exercises literal
arguments, exit/signals, deadlines, background workers, TERM-ignoring descendants
and invalid arguments. Linux acceptance requires an actual Linux run.

Local verification is recorded in `/private/tmp/oxide-process-cleanup-*.log`.

## Child-Result Admission

`inspect-bootstrap-child` first verifies stage metadata, then requires the raw
UTF-8 `child.report` grant and explicit outer probe status/signal. The outer
status must be exactly `0` with no signal. `.oox` admits exactly one LF-terminated
`native-resource ` record with no diagnostic lines or trailing records. The
JSON payload is bounded to 16,384 characters, 128 items and four levels, and must
have exactly seven fields: `elapsedNanoseconds`, `userMicroseconds`,
`systemMicroseconds`, `peakResidentBytes`, `exitCode`, `signal`, `timedOut`.
Missing, extra and duplicate decoded keys fail closed.

The six numeric values must be canonical nonnegative integers at most
9,007,199,254,740,991, preserving exact transport through the remaining Node
report adapter. RSS must be positive, child exit and signal zero, and timeout
the literal boolean `false`. Fractional/exponent/quoted numbers, negative zero,
overflow, nonboolean timeout and contradictory outer status are rejected.
The native tool returns the checked JSON receipt only after admission. Node
decodes that receipt for report transport; its prior resource-report parser and
child-success checks are removed from the bootstrap path without fallback.
An OS spawn error still fails in the transport before there is a child receipt.

Admission precedes exact stdout validation, output staging, C build, dependent
execution and eventual report/export. The generic executor cannot build rejected
outputs. Policy calls remain outside the twenty measured compiler rows. Receipts
are stage-metadata-bound, not cryptographic process identities or proof of
physical resource budgets; the transport remains trusted and the policy stateless.
Default Rust-host removal, full native orchestration, signing, rollback and platform
acceptance are still separate gates.

## Report Admission

`NativeBootstrapEvidence` validates the actual `bootstrap-verification.json`
report emitted by the current native bootstrap verifier. `NativeImageVerification`
first performs the pinned-manifest/nine-payload checks of `NativeImageIntegrity`,
then checks the granted report and its relationships to those same immutable
snapshots. Neither native execution path invokes Rust or a host JSON parser.

The report is bounded at 16,384 Unicode characters, 512 JSON items and eight
levels. The fixed current schema has 30 top-level fields, 20 ordered stages and
11 fields per stage. Unknown, missing, duplicate and decoded ambiguous keys fail
closed. Image integrity retains its separate 128-item manifest limit; only its
shared object-schema reader admits 512 items for the report's resource array.

Checks cover caller-selected platform/architecture, isolated/empty execution,
compiler resource profile, fixed build flags and snapshot/measurement boundary
descriptions. All four exact-execution/regeneration flags must be true;
`rustLauncherInvoked` and `physicalResourceAcceptance` must remain false.
Every recorded digest must be strict lowercase SHA-256. Artifact sizes must be
canonical positive integers at most 8 MiB. Resource measurements must be canonical
nonnegative signed-64-bit integers, not fractions, exponents, strings or overflow.
Negative values are rejected before arithmetic, including the minimum integer.
Every stage must report positive output bytes; zero is not accepted even for
outputs whose exact payload is not bundled.

Every stage must match the producer's exact ordered stage/generation/profile
contract and report exit code zero, signal zero and no timeout. Compile-output
sizes are checked against their declared artifact sizes plus the transport newline;
combined-entry C output sizes against the granted C snapshot; fixed execution and
unsupported-mode outputs against their known lengths. Other measurements are
validated for representation, not physical latency or RSS acceptance.

Six digest relationships are recomputed: combined C, combined bytecode, entry
source, compiler source, backend source and JSON codec source. The combined
bytecode length must match `entryArtifactBytes`, and its header must be exactly
`oox-bytecode 1\n`. Compiler/driver C, standalone artifact, resource-probe, native
driver and nested-source payloads are not bundled; their digest/size fields are
validated, but absent payloads are not falsely described as reverified.

## Execution

### Executable Stage Acceptance

The actual bootstrap sequence is now supplied by `NativeBootstrapEvidence.program`
through `emit-bootstrap-program`, not by twenty hard-coded adapter calls. This
version-1 JSON program contains `stages`; every record has exactly `stage`,
`generation`, `profile`, `binary`, `configs`, `sources`, `output` and `build`.
The `.oox` inventory supplies stage metadata, and `.oox` command records select
the executable, compiler configuration, logical source grants, accepted-artifact
dependencies and C build point. `build` is empty when no binary is needed.
An output-origin grant refers to an earlier named accepted output; source-origin
grants bind only the originally captured source pool. There is no adapter-owned
compiler-mode, dependency or stage-order table, and no legacy sequence fallback.

`scripts/native-bootstrap-program.mjs` is a generic process transport, not a
replacement language runtime. It reads at most 16 KiB of canonical UTF-8 JSON,
requires one trailing newline and exact JSON serialization (rejecting duplicate
keys and ambiguous escaped spellings), rejects unknown fields and validates
bounded identifiers/configuration/grants. The transport allows at most 64 records
and 16 configs/grants per record; native stage admission still fixes the actual
inventory at twenty. Only registered seed or accepted/built binary IDs may run.
All dependencies and seed/build-name conflicts are checked before any stage
spawns. Each native preflight precedes execution; exact native output admission
precedes output staging, C build and dependent execution. Neither shell command
strings nor ambient path grants can be supplied through the program.

After execution, `inspect-bootstrap-completion` requires `stage.count` to equal
the canonical count computed from the language inventory. Its exact acknowledgement
`native bootstrap program complete` is mandatory before success reporting or
export. Per-stage admission alone is insufficient: shortened programs fail this
gate, and additional stages fail native preflight before execution.

The host still bootstraps the two explicit C seeds and policy tool, binds paths,
tracks accepted outputs, performs process spawning/C compilation and resource
measurement, serializes the report, publishes through existing native gates and
cleans owned scratch state. The language now chooses the twenty-stage executable
program, but process providers, setup and transport have not been migrated out
of the host. The program is trusted compiler-tool output, not a signature or
protection against a compromised seed/host.

`NativeBootstrapEvidence.stages` now supplies the same fixed twenty-stage
inventory to report validation and executable bootstrap admission. The native
image tool exposes `plan-bootstrap-stage` and `inspect-bootstrap-stage`, with
canonical `stage.index` (0 through 19), exact `stage.name`, `stage.generation`
and `stage.profile` configuration. Invalid metadata fails before stage execution;
the adapter requires the exact planning acknowledgement before spawning a child.
The index counter and process sequencing still belong to the adapter: this is a
stateless native contract check, not language-owned process orchestration.

After each successful measured child, the adapter stages stdout as the `actual`
text grant and binds immutable reference snapshots. Native acceptance checks
exact text bytes, including NUL, Unicode and line endings; no trimming or Unicode
normalization occurs. Bytecode references receive exactly one transport newline.
Standalone compiler/driver C must equal their original C seeds. Repeated entry
C and combined nested source-to-C must equal their previously admitted captures.
Nested executions and unsupported-mode rejection have fixed exact output text.
Missing text grants and invalid UTF-8 fail closed. No Node output-comparison
fallback remains, and a rejected artifact cannot be returned for build or use.

The first nested and entry C outputs (indices 9 and 12) have no preexisting exact
baseline. Native admission requires the backend's fixed C prelude prefix and
returns `native bootstrap stage accepted capture/9` or `capture/12`; only then
does the adapter preserve a capture. The prefix is not proof of C correctness:
subsequent C compilation, execution and exact regeneration remain required.
Other accepted outputs return `native bootstrap stage accepted`. All responses
end in one newline. References are bound per invocation, rather than retaining
all twenty outputs in a single grant set; the shared 8 MiB limit is unchanged.

The policy tool itself is compiled from eight snapshots pinned before the first
stage, using the explicit standalone C compiler/driver seeds. After all twenty
stages, the regenerated combined entry recompiles those same snapshots. The seed
tool's `inspect-bootstrap-tool-regeneration` compares `tool/seed.c` and
`tool/again.c` exactly, before the regenerated tool is built or executed. Tool
bootstrapping, planning and acceptance checks are outside the existing twenty
measured compiler-stage rows; their resource costs are not included in those rows.
These checks rely on trusted seeds and adapter-provided snapshots, not signatures
or a hostile-host security boundary.

`scripts/native-image-verifier-tool-smoke.mjs` exercises all twenty stage plans,
outputs, metadata rejections and missing grants in optimized and ASan/UBSan native
builds. It also checks byte differences, malformed indices, invalid UTF-8, tool
regeneration and representative acceptance/tamper parity in source and VM modes.

Fresh native exports call the image tool's `emit-manifest` operation before any
directory creation, with the nine immutable payload snapshots and no output or
directory grants. This runs the same evidence policy and pins the resulting
manifest digest for final verification. The export adapter no longer validates
report flags, stage rows, artifact headers or linked payload digests in Node.
Later native preparation and publication repeat validation against their own
admitted snapshots; they cannot replace the originally pinned digest. Payload
staging/report serialization remain host adapters. The native image tool checks
its fixed eight-module source inventory before and after each export operation,
against hashes pinned from the original compiler input snapshots.

The driver is `runtime/native-bootstrap-evidence-driver.oox`. Compile with explicit
source grants for this module and the image-integrity/digest/path/JSON syntax/string
modules. Runtime configuration matches the image-integrity driver. Grant the
manifest as text and the nine image payloads explicitly, with
`share/bootstrap-verification.json` provided as a text `--source` grant instead
of a raw `--asset` grant. Text grants also support `File.readBytes`, so manifest
integrity still checks the report's exact original bytes. A raw-only report grant
passes byte integrity but is rejected before text parsing. Duplicate grant names
remain forbidden. The existing aggregate 8 MiB snapshot and execution limits
are unchanged. The command driver prints `native image snapshots verified` on
success and uses `Runtime.fail` for a nonzero failure with a stderr diagnostic.
The library still returns an empty String on success or the diagnostic. A
[standalone native tool](native-image-verifier-tool.md) builds and adapts the
driver without a Rust/Node verification dependency.

```sh
./bin/oox harness harnesses/runtime-native-bootstrap-evidence.ooxh
node scripts/native-bootstrap-evidence-smoke.mjs /absolute/path/to/native-image
```

Tests update the report payload's manifest hash/size and pin the modified manifest
before checking false claims, failed stages and inconsistent relationships. This
ensures report semantics, not only manifest checksum rejection, are exercised.
Optimized and ASan/UBSan builds check the complete real image, then adversarial
reports, artifact-header corruption and recovery after malformed input.

## Trust And Remaining Work

Checking a report does not prove that its author really ran the compiler. A
forged but internally consistent report can pass if the caller trusts its manifest
digest. Independent native bootstrap execution remains the authoritative evidence
for actual regeneration; the report is not an attestation or signature. Signing,
trust roots, revocation, physical resource acceptance and clean-host Linux/staging
remain open. Native image verification checks descriptor-captured permissions
and root identity, not an inode lease or hostile live-tree transaction. JavaScript
still stages inputs, serializes the report, binds grants, parses creation receipts
and cleans matching owned failures. Native code creates, publishes and verifies
fresh exports; compatibility callers retain host policy. Default Rust package
execution and transactional install/upgrade/rollback have not been removed.

## Local Evidence

The child-result milestone uses `build/install/native-child-result-2026-10-09`.
Fresh export passes all twenty exact stages with mandatory child-result admission
and native completion without Rust launcher use. Relocated execution/reproduction
and 1,025 optimized/sanitized/source/VM tool cases pass. All 178 script tests and
the 171-source/four-model build pass. Full release passes 367 package checks,
exact compiler/package reproduction, benchmarking (1,183,811 bytes), and isolated
installed execution/self-reproduction/ABI checks. Six refreshed compiled-host
load requests have zero failures; hydration was skipped and the temporary
listener is stopped. Final source-aware audit passes with matching benchmark,
security and load digests. Formatting, syntax and diff checks pass; engine/CLI
unit suites were not rerun because compiler/provider code is unchanged.
Accepted logs: `/private/tmp/oxide-child-result-export.log`,
`/private/tmp/oxide-child-result-image.log`,
`/private/tmp/oxide-child-result-fresh-tool.log`,
`/private/tmp/oxide-child-result-scripts.log`,
`/private/tmp/oxide-child-result-release.log` and
`/private/tmp/oxide-child-result-audit-final.log`.
The initial missing-grant test setup and argument-binding failures were fixed;
the preliminary audit rejected unfinished release metadata. Those failed logs
are diagnostic evidence, not acceptance evidence.

The executable-program milestone uses
`build/install/native-bootstrap-program-final-2026-10-09`. Fresh export and
verification-only runs pass all twenty stages and native completion; relocation
passes exact execution/reproduction without Rust launcher use. The tool suite
passes 837 optimized/sanitized/source/VM cases with independent command-record
expectations, deterministic emission and completion parity. All 175 script tests
pass, including 50 transport regressions and truncated-program rejection before
report/export. The 171-source build and full release pass 367 package checks,
exact compiler/package reproduction, benchmarking (1,180,172 source bytes), and
isolated installed execution/self-reproduction/ABI checks. Final source-aware
audit passes with matching benchmark/security/load digests and zero failing
checks. Six refreshed compiled-host load requests have zero failures; hydration
was skipped and the temporary listeners are stopped. Compiler/provider code and
resource ceilings are unchanged; engine/CLI unit suites were not rerun. Logs:
`/private/tmp/oxide-bootstrap-program-*.log`.

`build/install/native-stage-authority-2026-10-09` passes fresh export and final
verification-only twenty-stage bootstrap with language-owned acceptance, plus
relocated compiler execution/reproduction. The native image-tool suite passes
773 cases across optimized, sanitized and source/VM paths. All 124 script tests
and the 171-source package build pass. Full release passes 367 package checks,
exact compiler/package reproduction, benchmarking (1,171,676 source bytes), and
isolated installed execution/self-reproduction/ABI checks. Final source-aware
audit passes with matching benchmark/security/load digests. Six compiled-host
load requests have zero failures; model hydration was skipped and the temporary
listener is stopped. Compiler/provider code and resource ceilings are unchanged;
engine/CLI unit suites were not rerun. Logs:
`/private/tmp/oxide-stage-authority-*.log`.

The unchanged macOS ARM64 image
`build/install/native-sha256-final-2026-10-08` compiles the new verifier. Optimized
and ASan/UBSan binaries pass 86 cases, including real-image verification, signed
integer boundaries, escaped duplicate stage keys, missing stage fields, zero
outputs, tampered claims, output/bytecode size inconsistencies, six hash
relationships and artifact-header corruption. The shared-schema change also
passes all 82 image-integrity regression cases; the manifest's own JSON item
limit remains 128. Two final source/VM policy checks pass.

All 452 engine, 64 CLI and 102 script tests pass; two existing diagnostic ignores
remain. Full release passes 365 package checks, 168-source typechecking and
benchmarking (1,136,703 bytes), exact compiler/package bytecode reproduction and
isolated installed launcher execution/self-reproduction/host ABI checks. Six
compiled-host load requests have zero failures; the temporary listener is stopped.
Final formatting, diff and source-aware release audit checks pass. The first
audit rejected a pre-edit security-report digest; regenerating the security
report against final sources makes the final audit pass. The failed audit is
diagnostic evidence, not acceptance evidence.

Accepted logs are `/private/tmp/oxide-bootstrap-evidence-native-accepted.log`,
`/private/tmp/oxide-bootstrap-evidence-integrity-regression.log`,
`/private/tmp/oxide-bootstrap-evidence-focused-accepted.log`,
`/private/tmp/oxide-bootstrap-evidence-typecheck-final.log`,
`/private/tmp/oxide-bootstrap-evidence-engine.log`,
`/private/tmp/oxide-bootstrap-evidence-scripts.log`,
`/private/tmp/oxide-bootstrap-evidence-release.log`,
`/private/tmp/oxide-bootstrap-evidence-load.log`,
`/private/tmp/oxide-bootstrap-evidence-security-final.log`,
`/private/tmp/oxide-bootstrap-evidence-audit-final.log` and
`/private/tmp/oxide-bootstrap-evidence-format-final.log`.
Linux CI wiring is present; these local results do not establish Linux or staging
acceptance.
