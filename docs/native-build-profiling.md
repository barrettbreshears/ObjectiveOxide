# Native Build Profiling

`scripts/native-build-profile.mjs` isolates C compiler wall time from language
execution. It snapshots one to sixteen explicit C inputs, records their SHA-256
digests and sizes, and builds each serially using `/usr/bin/cc -std=c11 -O2`
with an empty environment and a private scratch directory. Each child retains
the bootstrap's 170-second timeout and two-MiB captured-output bound. The JSON
report includes elapsed monotonic nanoseconds, status, signal, spawn error,
diagnostics and executable size. The first failed build stops the sequence and
sets a nonzero CLI status. Scratch executables are removed on success or failure.

Example using current generated references and an explicitly generated entry:

```sh
build/install/native-report-2026-10-09/bin/oox lower \
  build/bytecode/oox-native.oox.ooxbc --resource-profile compiler \
  > /private/tmp/oxide-build-profile-entry.c
node scripts/native-build-profile.mjs build/native-compiler.c \
  build/native-driver.c /private/tmp/oxide-build-profile-entry.c
```

The lowerer must be a previously verified image whose backend matches the current
backend. Regenerate stale references from verified current artifacts before
interpreting timings. Profiling is not a fallback bootstrap or a trusted image
builder: it executes no generated program, grants no executable authority,
exports no image and always reports `nativeBootstrapAccepted: false`. Compiler
warnings are retained as diagnostic text, not accepted release evidence.
These measurements do not prove physical resource enforcement, exact native
regeneration, ABI compatibility or application behavior.

## Linux Tool Resolution Diagnostic

`--linux-system-prefix` is an explicit Linux-only diagnostic that appends the
fixed GCC lookup prefix `-B/usr/bin/`. Reports include `toolResolution` and the
complete flag list; ordinary invocation still uses only C11/O2. Both modes keep
the environment empty, existing timeout/output bounds and scratch cleanup.
Unknown policies and non-Linux prefix requests fail before compiler execution.
No arbitrary prefix, PATH inheritance or automatic fallback is supported.
All sixteen focused tests pass on macOS and Linux. The profiler never runs or
admits the resulting executables, even when the diagnostic succeeds.

See [Linux Native Verification](linux-native-verification.md) for the observed
GCC baseline failure, successful generated-reference diagnostic and remaining
integration/acceptance work. Native runtime, bootstrap flags and image policy
are unchanged by this diagnostic mode.

The full host script suite passes 286 tests; fresh package release/audit pass
369 package checks, exact reproduction, benchmark and installed self-reproduction
with host ABI. Logs: `/private/tmp/oxide-linux-prefix-scripts.log`,
`/private/tmp/oxide-linux-prefix-release.log` and
`/private/tmp/oxide-linux-prefix-release-audit.log`.

## Verified Push-Only Boundary

The push-only inlining boundary is verified on macOS ARM64 in
`build/install/native-push-2026-10-09`. An isolated repeat with its actual C output
and final generated references measured:

| C Input | Bytes | Compile Seconds | Previous Seconds |
| --- | ---: | ---: | ---: |
| Standalone compiler | 1,259,365 | 12.50 | 20.33 |
| Native backend driver | 449,267 | 2.92 | 3.67 |
| Combined compiler entrypoint | 1,692,272 | 20.67 | 37.34 |

The entrypoint build is about 45% faster. Extrapolating the six large bootstrap
builds now gives about 72 seconds rather than 123; neither extrapolation is a
full-bootstrap measurement. Source hashes and exact timings are retained in
`/private/tmp/oxide-push-boundary-profile.json`. All builds exited zero without
stdout or diagnostics, and scratch executables were removed.

Unlike timing extrapolation, cold and image-backed twenty-stage bootstrap actually
pass unchanged deadlines and exact regeneration. Fifty optimized/sanitized full
build/publication cases, relocation/installed native self-build and all 1,033
optimized/sanitized image-verifier cases pass. Fresh package release/audit also
pass. See [Generated Native Execution](native-c-backend.md) for test coverage and
remaining platform/physical/signing/race/default-host gates.

## Previous Diagnosis

An isolated macOS ARM64 run on October 9, 2026 measured:

| Current C Input | Bytes | Compile Seconds |
| --- | ---: | ---: |
| Standalone compiler | 1,259,339 | 20.33 |
| Native backend driver | 449,215 | 3.67 |
| Combined compiler entrypoint | 1,692,220 | 37.34 |

Source digests, unrounded timings and statuses are recorded in
`/private/tmp/oxide-build-profile-isolated.json`. All three builds exited zero,
with no stdout or diagnostics. The entrypoint was lowered from the current
verified package artifact with the unchanged accepted native backend. An earlier
run overlapped script fixtures and is diagnostic only; the table uses the serial
repeat after those fixtures finished.

The native bootstrap plan builds compiler and backend seeds, their regenerated
copies, and two entrypoint generations. Applying the above timings to those six
builds suggests about 123 seconds of C compilation, excluding the nested-example
build, language execution, source validation/publication and other overhead.
This is an extrapolation, not a measured full-bootstrap duration. The previous
full bootstrap exceeded its unchanged 180-second execution deadline and exported
no image. The combined entrypoint accounts for the largest measured build cost;
next work should investigate generated-C optimization cost while preserving
fixed build flags, runtime semantics, exact regeneration and existing ceilings.

Thirteen focused tests cover command/environment constraints, source fingerprints,
monotonic measurements, early failure, timeout, signals, unexpected output,
missing/empty/non-executable/set-id/symlink/oversized executables and cleanup.
The platform CI script-test step includes them. The full script suite passes
221 tests with the existing subprocess/listener permissions. No native runtime
or bootstrap acceptance policy changed in this milestone.

Fresh package release and source-aware release audit pass after this change:
173 sources, four models, 369 package checks, exact compiler/all-package bytecode
reproduction, benchmarking, fresh installation, installed execution,
self-reproduction and host ABI. Logs are
`/private/tmp/oxide-build-profile-release.log` and
`/private/tmp/oxide-build-profile-release-audit.log`; script results are in
`/private/tmp/oxide-build-profile-scripts-accepted.log`. Formatting and diff checks
pass. These are package gates, not a successful retry of native image bootstrap.
