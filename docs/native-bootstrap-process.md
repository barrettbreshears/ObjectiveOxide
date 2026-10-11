# Native Bootstrap Stage Execution

On the image-backed path, the adapter constructs the initial executor and
seed-policy tool through the trusted native compiler's `compiler.mode=build`.
`scripts/native-bootstrap-tool-build.mjs` supplies fixed capability grants,
requires the exact build acknowledgement and first admits generated C using
`lstat`: a regular file with one link, no set-id bits, positive size and the exact
independent reference length minus its emission newline. This rejects symlinks,
directories, FIFOs and linked/mis-sized snapshots before a potentially blocking
read. It opens C with `O_NOFOLLOW | O_NONBLOCK`, checks the opened descriptor's
device/inode/mode/link count/size against the preflight, and reads at most the
reference length (one byte beyond the expected C length). Descriptor metadata
and the current path identity are checked again after reading. The descriptor
closes on success and every failure. It then compares raw published C with
independent emission (which prints one extra newline) and rechecks the
executable's kind, single-link count, mode
and size. Unsupported older images fail without a Node
C-build fallback. Cold first-image setup still explicitly uses host compilation.
Setup builds are outside the twenty measured stages and do not establish compiler
authentication or physical-budget acceptance. See [Native Compiler Build](native-compiler-build.md).

Twenty-nine focused tests include artifact-admission and eight deterministic
descriptor-read regressions. The
FIFO test runs in a bounded subprocess so removing the guard cannot hang the test
runner. Equal-length altered C must still fail exact byte comparison. The full
image-backed twenty-stage bootstrap passes locally on macOS ARM64 against the
unchanged accepted arity-tail image, including exact regeneration and native
source/nested-import execution without Rust launcher invocation. Evidence:
`/private/tmp/oxide-tool-snapshot-bootstrap.json` for the earlier preflight gate
and `/private/tmp/oxide-tool-bound-read-bootstrap.json` for descriptor-bound reads.
Tests replace the path before open with regular files, symlinks and FIFOs, replace
it during reads, grow/truncate the opened file, inject read failure and exercise
partial reads. No probabilistic race timing is required. Nonblocking open prevents
a replaced FIFO from stalling before descriptor admission, while no-follow rejects
a replacement symlink. The C read is bound to the admitted descriptor, but this
does not freeze concurrent writes, atomically reserve directory entries or retain
an executable lease through later execution. Those broader competing-writer
races, filesystem rollback and physical sandboxing remain open.

`runtime/native-bootstrap-process-driver.oox` executes measured bootstrap stages
using `Process.runText`, not the standalone C resource probe. With
`operation=bootstrap`, one native invocation owns all twenty stages, their six
C builds, output publication and admission of generated executables. The adapter
supplies seed executable grants, `/usr/bin/cc`, an explicit executable-directory
grant, immutable reference grants, logical path bindings and output grants.
The loop retains captured C references in memory and emits the twenty resource
rows only after completion. Failed output, build or executable admission stops
the loop before dependent execution and prevents any accepted report/export.

The diagnostic single-step executor retains `operation=stage` and
`operation=build`. It validates
`stage.index`, `stage.name`, `stage.generation` and
`stage.profile` through `NativeBootstrapEvidence.stagePlan` before running a
child. The executor derives flags, configuration values, resource profile and
source names from its own native bootstrap program. `binding.source/<key>` and
`binding.output/<key>` configuration grants supply absolute paths for the
program's logical input keys. Missing or relative bindings fail before child
execution. Host `argument.*` or compiler configuration values are not used to
construct the command. `stage.child` and
`stage.work` are the required executable and directory grant keys. There is no
shell, PATH resolution or Rust fallback. The child gets an empty environment,
null stdin, a 170-second deadline and a combined 2 MiB stdout/stderr ceiling.
Outer native resource ceilings still apply.

Cancellation, child diagnostics, invalid UTF-8, capture overflow, nonzero exit,
signal, timeout and invalid resource receipts fail closed. The executor builds
the seven-field native resource receipt and admits it through the existing
`childResult` policy. It then applies shared `stageText` output admission to the
captured stdout before publishing it to `stage.stdout`. The adapter supplies the
required immutable reference grants to the executor. Exact reference/expected
text checks apply to ordinary stages; captured C stages 9/12 retain their existing
header-prefix admission and later exact regeneration checks. Missing references
and rejected stdout cannot create a staging file or accepted receipt. Positive atomic
publication/directory-sync acknowledgement is required. Only then does it emit
the receipt. A publication failure may leave a committed private staging file;
the failing invocation cannot advance to staged-file acceptance, dependent execution,
report or export.

The Node adapter reads the staged stdout only after the executor exits cleanly.
It still requires the native child receipt gate, staged-file output recheck and
completion gate before report/export. It does not directly spawn a stage binary
or the C resource probe. The executor's C is regenerated with the regenerated
compiler and compared by the native tool-regeneration gate before export.

Bootstrap evidence now requires `processDriverSourceSha256` instead of
`resourceProbeSha256`; the process driver source is an admitted bootstrap input.
Old probe-bound reports do not satisfy this new schema. The standalone C probe
and its tests remain available independently, but it is not the stage executor.
Resource figures cover each actual stage leader via `wait4`, not all descendants,
and are not physical-budget proof or authenticated process identity.

## Generated C Builds

`operation=build` executes the six build steps attached to the twenty-stage
program. `build.name` must match that program's build field, not a separate
build-name table; stages without
builds reject it. The executor rechecks the `actual` source grant through native
stage-output admission, including required reference grants, before publishing
the admitted text to `build.source`. Positive publication acknowledgement is
required before compiler execution.

The driver constructs the literal argv `-std=c11 -O2 <name>.c -o <name>` itself.
The adapter binds `stage.child` to `/usr/bin/cc`, `stage.work` to the private
scratch directory and `build.source` to `<name>.c` there. Arbitrary compiler
flags/path arguments are not configuration inputs. Compiler diagnostics,
stdout, nonzero exit, signal, cancellation, timeout or invalid receipts prevent
build acceptance. In the full loop the next binary is admitted in the same
invocation only after the native child receipt gate succeeds. Failed compilers
can leave private files, including partial
binaries; rejection is not filesystem rollback or a sandbox for the granted tool.
The adapter must bind the trusted compiler and matching publication paths.

Build receipts use the same child policy but are outside the twenty measured
compiler-stage rows; those rows do not claim aggregate C-build resource coverage.
Initial seeds and setup tools use native builds on the image-backed path
described below. Cold first-image construction retains explicit host builds.
Node still owns startup and report transport.

## Regenerated Image Tool Build

After exact image-tool C regeneration, the adapter invokes the process executor
with `operation=build-image-tool`. The executor independently applies
`toolRegeneration` to the `tool/seed.c` and `tool/again.c` source grants before
publication. Missing or differing references reject before compiler execution.
Only `darwin` and `linux` platform values are accepted. It publishes the admitted
C to `tool/source`, builds the fixed `image-publisher.c`/`image-publisher` names
with `-std=c11 -O2` (and `-lcrypto` on Linux), admits the child receipt, rejects
compiler stdout and admits the generated executable before acknowledging success.

The adapter must bind `tool/source` to that C basename in the private
`bootstrap.work` executable-directory grant and `build.compiler` to its trusted
C compiler. This is a separate native invocation, not a new measured bootstrap
stage. Node still transports regenerated C and invokes the admitted tool after
the executor exits; the initial executor and seed policy tool use native compiler
build mode. Exact regeneration is not compiler authentication, and failed builds
can leave private files. Existing race, sandbox and physical-budget limits remain.

## Initial Seeds From A Native Image

The image-backed command uses the existing image compiler to compile the process
driver and initial policy tool. The adapter validates that image's inventory,
hashes and platform, then the native policy tool admits its complete manifest,
payload relationships and bootstrap evidence before the seed-building executor
starts. This does not authenticate the initial compiler that built the policy
tool: the starting image remains an explicit trusted input, not a signed root.

```sh
node scripts/native-bootstrap-verify.mjs --from-image <trusted-format-3-image> \
  --export <new-directory>
```

`operation=bootstrap-seeds` requires both `build/native-compiler.c` and
`build/native-driver.c` source grants before any seed publication. It publishes
them to `seed/seed-compiler` and `seed/seed-driver` with positive commit/sync
acknowledgements, constructs fixed `-std=c11 -O2 <name>.c -o <name>` argv, invokes
`build.compiler` in `bootstrap.work`, admits each result and dynamically grants
the resulting executable. Only then does the same invocation run the twenty-stage
loop. Diagnostics, stdout contamination, unsuccessful compilation, missing
publication grants or missing executable-directory authority stop before
dependent execution. Failed compiler/private publication artifacts are not
rolled back. C seed inputs and the compiler must be trusted.

The two initial and six generated C builds share native child-result admission;
their resource receipts are outside the twenty measured compiler-stage rows.
Without `--from-image`, the cold C-seed path still builds the initial seeds in
Node to establish a first image. Platform CI explicitly creates that cold image,
then requires an image-backed second bootstrap for the tested image.

## Remaining Ownership

Before export, `operation=strip-image-entry` runs the explicitly granted
`build.strip` tool with fixed `-x entry-second-generation` arguments. It checks
the child result and empty stdout, admits that executable again, runs the
program-derived stage-15 command and requires exact bytecode reproduction before
acknowledging success. Source bindings and the bytecode reference are required
before stripping. This removes local symbol metadata, not code or resource
limits, and keeps the compiler-image payload below the aggregate 8 MiB grant
ceiling. The operation is outside the twenty measured stage rows; the report's
`nativeBuildFlags` describes C compilation, not this separate transform. Failed
strip/reproduction can leave private modified files but cannot accept an export.
The strip tool, like the C compiler, remains an explicit trusted host tool.

Node still starts the executor, supplies logical path bindings from the emitted
program, transports references/counters/receipts and supplies setup-tool grants.
The native image tool now constructs and validates the report before emission;
Node transports its accepted JSON. See [Native Bootstrap Report](native-bootstrap-report.md).
All image-backed C builds are initiated in `.oox`;
the cold C-seed path retains its host builds.
Generated executables are admitted in the same native invocation, only within
the explicitly authorized private working directory. Full language-owned
orchestration, cold first-image construction, parent-crash cleanup, physical limits,
signing/rollback, Linux/staging/AI acceptance and default Rust-host removal remain
open. Executable identity races and child sandboxing limitations are unchanged.

## Verification

`node scripts/native-bootstrap-process-smoke.mjs <native-image>` uses the native
compiler and tests optimized and ASan/UBSan builds. Its 178 cases compare argv for
all twenty stages with the native-emitted program, reject invalid/missing source
bindings before child execution and prove host argument/config overrides do not
change the command. Source paths containing spaces/metacharacters stay literal.
Every stage also rejects wrong stdout before publication; missing references and
missing publication grants reject without an accepted receipt or staging file.
Cases also cover real C
build/execution, invalid build names/stages/operations, source mismatch before
compiler execution, missing publication grants, invalid C and compiler output
contamination, alongside empty environment, exact NUL publication, metadata rejection
before child execution, unsuccessful/diagnostic/signalled/invalid-UTF-8 children
and cancellation without accepted publication.
The full-loop rejection cases stop at the first rejected stage or after an
admitted first stage, preserve only earlier admitted private output and emit no
accepted resource array or rejected-stage output.
Seed cases cover both missing source grants, missing publication authority,
compiler diagnostics/output, missing executable-directory authority and actual
build/admit/run of both seeds before a deliberate stage-zero output rejection.
Regenerated-tool cases cover missing references and exact C mismatch before publication, unsupported
platform, missing publication/admission authority, diagnostics/output and actual
native build/admission followed by execution of the resulting binary.
Strip cases cover real stripped execution, missing admission authority, tool
diagnostics/output, missing executable, missing reference and wrong post-strip
bytecode output.

`node scripts/native-bootstrap-verify.mjs --export <new-directory>` executes the
actual twenty-stage program, admits each result/output and requires exact native
executor/tool regeneration and completion before export. Mock seed unit tests
exercise rejection only; they are not native acceptance evidence.

Latest local macOS ARM64 acceptance uses
`build/install/native-stage-output-2026-10-09`: twenty stages, six native C builds,
exact executor regeneration, 130 optimized/sanitized executor cases,
relocation/exact reproduction and 1,025 native policy cases with source/VM parity
pass. All 178 script tests, the 172-source/four-model build, full 367-check release
and source-aware audit pass, including exact reproduction and installed ABI.
Benchmark output is 1,203,397 bytes; security has zero warnings and six load
requests have zero failures. Engine/CLI unit suites were not rerun. Logs are
`/private/tmp/oxide-native-output-*.log`.

Prior stage-command local macOS ARM64 acceptance uses
`build/install/native-stage-argv-2026-10-09`: twenty stages, six native C builds,
exact executor regeneration, 86 optimized/sanitized executor cases,
relocation/exact reproduction and 1,025 native policy cases pass. Every stage's
argv is compared with the native-emitted program. All 178 script tests, the
172-source/four-model build and full 367-check release pass, including exact
reproduction and installed ABI checks. Final source-aware audit passes with
matching benchmark/security/load digests. Benchmark output is 1,203,104 bytes;
security has zero warnings and six load requests have zero failures. Engine/CLI
unit suites were not rerun. Logs are `/private/tmp/oxide-native-argv-*.log`;
the initial missing-grant failure in the program-emitter fixture is diagnostic.

Prior generated-build local macOS ARM64 acceptance uses
`build/install/native-stage-build-2026-10-09`: twenty stages with six native C
builds and exact executor regeneration, 44 optimized/sanitized executor cases,
relocation/self-reproduction and 1,025 native policy cases pass. All 178 script
tests, the 172-source/four-model build and full 367-check release pass, including
exact reproduction and installed ABI checks. Final source-aware release audit
passes with matching security/benchmark/load digests. Benchmark output is 1,200,617
bytes; security has zero warnings and six load requests have zero failures.
Engine/CLI unit suites were not rerun. Logs are `/private/tmp/oxide-native-build-*.log`;
the initial missing-operation diagnostic failure is not acceptance evidence.

Prior stage-only local macOS ARM64 acceptance uses
`build/install/native-stage-executor-verified-2026-10-09`: twenty exact stages,
28 optimized/sanitized executor cases, relocation/self-reproduction and 1,025
native policy cases pass. All 178 script tests, the 172-source/four-model build,
full 367-check release and source-aware audit pass. Benchmark output is
1,198,384 bytes; security has zero warnings and six load requests have zero
failures. Engine/CLI unit suites were not rerun for this milestone. Logs are
`/private/tmp/oxide-stage-executor-*.log`; diagnostic failures are not acceptance.
This is local stage-execution acceptance, not production or zero-Rust completion.
