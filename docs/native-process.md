# Native Process Execution

## Explicit Source Directory Forwarding

`Process.runTextWithSourceDirectory(executable, arguments, directory, deadlineMs,
captureLimit, sourceKey, childKey)` adds one explicit source-directory transfer to
the ordinary process contract below. It requires both `process` and `filesystem`
capabilities. `sourceKey` must name an existing `--source-directory` grant; a
source snapshot, output or process-directory grant does not substitute for it.
The child receives the selected held directory descriptor under `childKey`,
not a copied physical path. Other descriptors are still scrubbed, the environment
is still empty, and working-directory selection does not change the source root.
The parent retains its original close-on-exec descriptor and authority.
Forwarding uses a separately owned close-on-exec duplicate numbered at least 3,
so a parent source grant that occupies a closed standard-stream slot also works.
The transfer duplicate is closed after the child is reaped or during failure
cleanup; the original grant is neither consumed nor made inheritable.

The provider appends `--source-directory-fd CHILD_KEY DESCRIPTOR` to the native
child arguments. All three strings count against the existing 64-argument,
4,096-byte per-argument and 65,536-byte combined bounds; the method does not
increase the deadline, capture, instruction or arena limits. Thus the new method
can accept at most 61 caller arguments. Ordinary `Process.runText` retains its
64-argument contract and still forwards no source descriptors.

The native child accepts this explicit inherited-descriptor grant only for a
directory handle present at startup, numbered at least 3. It prepares all such
grants before opening any other grant. This ordering prevents a write-only output
directory descriptor created during grant parsing from being reinterpreted as
inherited read authority. Duplicate inherited keys/descriptor numbers, malformed
numbers, standard streams, unavailable handles and non-directories are refused.
The child duplicates the admitted descriptor with close-on-exec, checks identity
and consumes/closes the incoming handle. Forwarded and ordinary source-directory
grants share the existing 32-root quota and normal bounded capture rules.
These are per-process quotas, not an aggregate descendant I/O or instruction
budget. Delegation does not copy the parent's already-consumed capture counters
into the child. A pipeline must bound its stage count and admit each stage under
its declared limits; whole-pipeline resource acceptance still needs evidence.

This is native-only mechanical capability transfer: AST/bytecode host execution
refuses it, and no Rust spawn or path-reopening fallback is present. It does not
authenticate the granted executable or provide a general process sandbox. The
language-owned caller must still choose fixed stage arguments, admit successful
child results, bind artifact receipts and enforce pipeline policy. Compiler
sequencing, complete staged self-reproduction, public command/image migration
and production acceptance remain separate gates.

## Ordinary Execution

`Process.runText(executable, arguments, directory, deadlineMs, captureLimit)`
returns Json in generated native C. Its types are String, Json, String, Number,
Number. The compiler declares the `process` capability. AST and bytecode VM
execution reject this native-only operation; there is no Rust spawning fallback.

```oox
fn main() {
    let arguments = Json.array();
    [arguments appendString: "--version"];
    let result = Process.runText("tool", arguments, "work", 1000, 65536);
    println([result encode]);
}
```

Grant explicit logical executable and directory keys to the generated executable:

```sh
./program --execute tool /absolute/path/to/executable \
  --process-directory work /absolute/path/to/directory
```

Both grant kinds are required for execution. A program declaring `process` may
start with neither kind when its selected operation does not use Process.
Supplying only one kind still rejects at startup, and actual operations without
their required logical grants reject before admission or execution. This permits
compiler bytecode/C emission without granting process authority to dormant build
code. There are at most 32 grants of each kind; duplicate
keys are rejected. Startup executable grants bind existing inputs.
`--execute-directory work /absolute/private/directory` grants a working directory
and explicitly authorizes `Process.admitExecutable(key, "work", basename)`.
Ordinary `--process-directory` grants never authorize admission. The native-only
method returns Bool on success and fails closed otherwise; AST/VM reject it.
Admitted keys share the 32-executable limit. Basenames are 1 through 255 ASCII
letters, digits, underscores, hyphens or periods, excluding `.` and `..`.
The provider opens the flat child relative to the held directory, rejects
symlinks, nonregular/nonexecutable/setuid/setgid files and sizes outside 1 through
8 MiB, and holds its descriptor and identity. Admitted executables can run only
with that same directory identity and use relative `./basename` after `fchdir`.
Admission is not content authentication or filesystem/network sandboxing.
Keys follow native source-path rules. Locators must be
absolute and at most 16,384 bytes. Terminal symlinks are rejected. Executables
must be regular, have an execute bit, and have no setuid/setgid bits. The provider
holds executable and directory descriptors, checks the executable's device/inode
and mode before launch, and enters the held directory using `fchdir`.

Arguments must be a Json array containing at most 64 UTF-8 strings, each at most
4,096 bytes and together at most 65,536 bytes. NUL arguments are rejected. There
is no shell interpolation or PATH lookup. The child gets an empty environment,
`/dev/null` stdin, and separate captured stdout/stderr pipes. Other inherited
descriptors are closed by enumerating `/dev/fd` on macOS or `/proc/self/fd` on
Linux, including descriptors above a lowered soft descriptor limit.

The deadline is 1 through 190,000 milliseconds. The combined stdout/stderr limit
is 1 through 2,097,152 bytes. Both pipes are drained concurrently. Overflow and
invalid UTF-8 fail the operation instead of producing a truncated success.
Captured NUL is valid text and is preserved in Json encoding.
The outer native instruction, execution, arena and output budgets still apply;
the process deadline does not override them.

The ten result fields are `stdout`, `stderr`, `exitCode`, `signal`, `timedOut`,
`cancelledSignal`, `elapsedNanoseconds`, `peakResidentBytes`, `userMicroseconds`,
and `systemMicroseconds`. Nonzero child exits and signals are results, not an
automatic success decision. Callers must admit the result before using outputs.
Timing uses a monotonic clock; `wait4` resource figures cover the leader, not all
descendants. They do not prove a physical resource budget.

Each child is held at a private exec barrier immediately after fork, before
signal reset, cwd/stdio setup, descriptor scrubbing or executable launch. Both
socketpair endpoints are close-on-exec. The parent establishes the child's group
or observes its exact matching PGID while the child cannot normally finish or
exec, checks cancellation and the original deadline, then sends one explicit
`G` release byte. EOF, errors and a different byte never grant execution. Only
this trusted parent owns the sending endpoint; this is not an untrusted stream
parser. The child still checks its own group after release, and both endpoints
are closed before exec. `EACCES`/`ESRCH` alone are not positive group proof.

The sender is nonblocking and suppresses SIGPIPE per socket/send, without
changing the caller's SIGPIPE handler or mask. Interrupted release attempts
check the same original deadline/cancellation state and remain instruction-
charged. A failed operation can still have side effects after a successful
release byte: later close/setup/exec/cleanup failure is not rollback.

Deadlines and SIGINT/SIGTERM cancellation kill the group and the owned unreaped
leader, including before a group exists. The leader stays waitable until
residual group cleanup, then is reaped.
The deadline starts before `fork()` and is not reset when it returns. If time
inside fork or its runtime/OS hooks exhausts that budget, the held child is killed
without an exec release. A blocking host operation can delay the provider's own
return; the deadline is not a real-time bound on return latency. Callers must
inspect `timedOut` and signal metadata even when `exitCode` is zero.

The group-race stress fixture uses a five-second launch budget for 1,000 measured
successful launches. Deadline accounting is tested separately at one second:
an injected 1.1-second parent-side fork return delay must produce a timeout,
leave no payload marker, close the exec barrier, and reap the child. Both
optimized and sanitizer profiles enforce that case. No production deadline range
or instruction limit is changed by the stress fixture's configured input.
Before creating pipes or forking, the provider requires default `SIGCHLD` handling
and no `SA_NOCLDWAIT`; ignored/custom reapers refuse without changing the caller's
disposition. This is necessary for the unreaped-leader ownership assumption.
Foreign code and cooperative handlers must not reap the provider's children.
Cancellation preserves a pre-existing simple signal handler, including service
shutdown, preserves interrupted `errno`, and restores handlers after the
operation. SA_SIGINFO handlers are
unsupported. Fatal runtime cleanup kills/reaps the active child. The generated
runtime is single-threaded; this is not a general multithreaded fork API.

## Trust And Remaining Work

Executables and working directories must be trusted private inputs. Execution is
path-based after an identity check: replacement between check and `execve`,
in-place executable mutation, and hostile ancestor paths are not prevented.
The grants do not authenticate contents or sandbox filesystem/network authority.
Children may escape the process group; retained pipes are deadline-bounded, but
escaped descendants are not guaranteed to be killed. Parent SIGKILL/crash cleanup
and descendant-wide resource accounting are not provided. Linux needs mounted
`/proc/self/fd` and platform CI evidence; local macOS results do not establish it.

The [bootstrap stage executor](native-bootstrap-process.md) now uses this provider
for the complete twenty-stage loop and its six generated C builds in one process.
Node still starts that executor and owns initial seed/auxiliary-tool C builds,
auxiliary-tool argv, logical path binding and report transport. Bootstrap stage
argv is derived by `.oox` from its own program. Migrating the remaining orchestration, default
Rust-host removal, physical limits and deployment gates remain separate work.
This primitive does not establish production readiness.

## Verification

### Current Pre-Exec Barrier

Three focused tests exercise 16 gate scenarios in both normal and ASan/UBSan
builds (32 executions), plus 16 signal-handler combinations in each build mode
(32 evaluations). Gate cases include a delayed parent with a held fast child,
wrong/EOF release, unknown PGID including injected EACCES/ESRCH, early/during/late
cancellation, original-deadline exhaustion, interrupted sends and a closed peer
with SIGPIPE default. Refusals do not execute the payload; cleanup probes verify
reaping and reset control descriptors. Handler probes never signal fabricated
PIDs and verify `errno` plus prior simple-handler chaining.
The reaper regression safely replaces fork with a marker-and-error stub, so no
real child is created under unsupported reaping modes. For ignored, no-cld-wait
and custom handlers in both build modes, generated C with only the new preflight
removed reaches that stub; current code refuses before it. Both variants retain
the caller's actual SIGCHLD state. The first inherited-signal fixture attempt was
invalid baseline evidence and is retained separately, not counted as proof.

The historical normal stress refusal was observed after 395 payload markers;
10,000 subsequent diagnostic launches did not reproduce its precise cause.
This barrier removes the normal child-completion/parent-group-check window by
ordering, rather than accepting an unknown group. Current stress tests pass,
but neither passing repetitions nor this ordering prove all startup failures,
escaped-descendant containment or physical-resource enforcement. Current local
checks are Darwin arm64; older image-backed/Linux reports below do not certify
these changed sources. No new image was exported, installed or deployed.
The current scoped receipt is `build/verification/process-exec-gate.json`.

`node scripts/native-process-smoke.mjs <native-image>` compiles fixtures with the
native image and checks optimized and ASan/UBSan builds. Coverage includes literal
arguments, empty environment, held cwd, high inherited descriptors, exit/signal
results, deadline and residual-worker cleanup, bounded captures, invalid input,
grants, cancellation alongside service shutdown, and invoking the C compiler.
`--bootstrap` is a diagnostic mode using the Rust bootstrap, not native acceptance.
The native-image mode is also wired into the platform CI matrix.

### Linux ARM64 Process Execution Verified

Fresh independent general-process verification passes 64 optimized/ASan/UBSan
cases on Linux and macOS ARM64 against the accepted native images. Coverage
includes literal arguments without a shell, empty environments, held cwd,
high inherited descriptor closure after soft-limit reduction, bounded capture,
UTF-8 refusal, deadlines, residual-group cleanup, service cancellation and
building a child through the native process grant. The fixture now uses the
shared canonical compiler resolver and fixed Linux `-B/usr/bin/` helper prefix.
Runtime policy, budgets and check-to-exec semantics are unchanged.

The verifier checks native image consistency before executing its launcher;
two additional unit cases reject missing/unverified images before compiler
invocation. Bootstrap diagnostic mode remains explicitly Rust-backed and does
not claim image verification. Reports now record observed platform/architecture
and false production/race-protection fields. Final native reports are
`/private/tmp/oxide-process-gate-{linux,mac}-final.json`, with empty `.err` files.
Initial attempts failed a missing cwd-helper import introduced during the
fixture edit; the final corrected runs are the accepted evidence.

The shared Linux runner retains `process.json`/`.err` before admission, TCP,
launcher and soak gates. This milestone verified the new gate independently,
not by regenerating the full runner/bootstrap. All 378 script tests pass on
macOS and Linux. Local manifest consistency is not signed authenticity; hosted
x64, escaped child containment, executable races and production gates remain open.

`node scripts/native-process-admission-smoke.mjs <native-image>` checks native
typing, optimized and ASan/UBSan admission, build-then-admit-then-run in one
invocation, ordinary-directory rejection, flat-name restrictions, missing files,
symlinks, file kind/mode/size, duplicate keys, dynamically allocated keys, the
shared grant limit and execution-directory identity. Replaced or newly
nonexecutable admitted files reject at launch; renaming the granting directory
retains held-directory execution. These tests do not close the check/exec race.

### Linux ARM64 Admission Gate

The admission verifier now checks image integrity before invoking its compiler,
with two unit refusal cases proving missing/unverified images cannot execute a
supplied launcher. Image integrity here is local manifest consistency, not
signature authenticity. JSON evidence records observed platform/architecture,
60 optimized/ASan/UBSan checks, and false production/race-protection fields.
Four added native checks reject missing or symlinked execute-directory grants
without stdout, across both build modes. Existing mutation, authority and grant
limit checks remain intact.

Fresh verification passes on accepted macOS and pinned offline Linux ARM64
images. The first Linux attempt exposed the fixture's `/usr/bin/cc` symlink
grant; it correctly failed native admission. The fixture now uses the established
canonical system compiler resolver and fixed Linux `-B/usr/bin/` helper prefix
for its empty-environment build. Runtime grant rules and ceilings are unchanged.
Final reports: `/private/tmp/oxide-admission-gate-{linux,mac}-final.json`, both
with empty corresponding `.err`. All 376 script tests pass on both platforms.

The shared Linux runner now retains `process-admission.json`/`.err` before TCP,
launcher and soak gates. This milestone ran the new gate independently against
the previously accepted images; it does not claim a fresh full runner/bootstrap.
Hosted x64 and executable check-to-exec/in-place-write races remain open.

Scoped admission accepted locally in
`build/install/native-bootstrap-loop-final-2026-10-09`: 56 admission checks and
all 56 preexisting process checks pass on optimized and ASan/UBSan builds.
The real twenty-stage loop and six builds run in one native invocation; exact
executor regeneration, relocation and compiler reproduction pass. Logs use
`/private/tmp/oxide-native-loop-final-*.log`. Linux acceptance remains pending CI.

Accepted local image: `build/install/native-process-isolated-2026-10-09` on
macOS ARM64. All 56 optimized/sanitized process cases pass without Rust compiler
execution, alongside twenty exact bootstrap stages, relocated reproduction and
1,025 native policy cases. The 171-source/four-model build, 367-check full release
and source-aware audit pass. Acceptance logs use the
`/private/tmp/oxide-native-process-*-isolated.log` prefix; earlier diagnostic
attempts are not acceptance evidence. Linux acceptance remains pending CI.
