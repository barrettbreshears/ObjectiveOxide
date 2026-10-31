# Native Clock And Identifiers

Language `ScalarVm` can now use these providers through an explicitly bound
callback adapter with independent VM grants. See
[scoped language-VM time and identifiers](scalar-time-random.md); importing the
core VM alone grants no OS provider access.

The native backend supports the existing `Clock.now() -> Number` and
`Id.new() -> String` APIs under compiler-emitted `capability time_random`.
Both methods take zero arguments. Lowering rejects missing or duplicate
capability declarations and wrong call arity; source compilation retains its
existing static arity/type validation.

## Authority

Native applications must explicitly receive a startup grant:

```sh
<native-image>/bin/oox run fixtures/time-random.oox -- --time-random system system
```

`--time-random <clock> <random>` selects each provider independently. Each value
is exactly `system` or `none`. `system none` enables only the wall clock;
`none system` enables only identifier generation. A call to a denied provider
fails. `none none` grants neither. A declared time/random capability requires
an explicit grant even if an unreachable function owns the only calls.
Missing/truncated, duplicate, invalid and undeclared grants fail closed.
There is no ambient or config-based authority fallback.

`run` and `serve` forward the grant only after the compiler/application `--`
boundary. Compiler-prefix grants cannot authorize application providers, and
application grants cannot authorize compiler imports. Built applications accept
the same grant directly when their executable is launched.

## Provider Contract

`Clock.now` reads `CLOCK_REALTIME`, returning Unix epoch milliseconds. Negative
epoch seconds clamp to zero; positive overflow saturates at signed 64-bit
maximum. This is wall time, not monotonic time, and can move backwards when the
system clock changes. Transport deadlines retain their independent monotonic
clock. Clock read failure or invalid nanoseconds is fatal, with no guessed time.

`Id.new` requests exactly 16 OS entropy bytes through `getentropy` and returns
32 lowercase hexadecimal characters, preserving the existing source/VM format.
Every call uses fresh OS bytes; no clock/PID/counter seed or insecure fallback is
used. The result uses the existing traced String arena and remains owned across
collection. Entropy failure is fatal rather than a recoverable handler failure.
Identifier uniqueness is probabilistic, not a proof of uniqueness or a general
cryptographic API.

The narrow provider uses system libc on current macOS/Linux. `getentropy` can
block during early boot before the OS entropy source is initialized; that wait
is not interrupted by the runtime instruction deadline. Early-boot/dependency
availability policy remains a deployment gate. See the
[GNU libc contract](https://www.gnu.org/software/libc/manual/html_node/Unpredictable-Bytes.html)
and [portability notes](https://www.gnu.org/software/gnulib/manual/html_node/getentropy.html).
Windows/older libc compatibility is not implemented.

## Verification

`harnesses/time-random.ooxh` compares source and bootstrap bytecode behavior:
positive epoch time, 64 correctly shaped identifiers and duplicate detection.
The sanitized native-backend engine regression verifies declaration/reset,
grant denial, invalid/duplicate authority, arity and executable fixture behavior.

```sh
node scripts/native-time-random-smoke.mjs <source-matching-native-image>
```

The native verifier compiles through the installed image with no Rust fallback,
then checks optimized and ASan/UBSan variants. It compares live clock values to
host epoch time, tests independent grants and cross-process identifier shape,
and retains a pre-collection identifier across 100,000 iterations allocating
two fresh IDs and a concatenation. An external output snapshot checks retention,
not just two aliases pointing at the same arena value.

Generated-C fault shims target only the provider OS-call boundaries. Tests cover
millisecond truncation, negative time, second and final-millisecond overflow,
invalid nanoseconds, clock failure, exact deterministic hex encoding and entropy
failure. These shims are test-only, never application-selectable providers.
The platform workflow runs the verifier and retains its JSON evidence.

This migrates a native provider dependency, not the default Rust host, the
entire server/AI/package lifecycle, full physical-resource acceptance or
Linux/staging readiness. No runtime resource ceiling is increased.

## Accepted Local Evidence

The source-matching macOS ARM64 image is
`build/install/native-time-random-2026-10-08`. Twenty exact native bootstrap
stages and relocated installed-command execution/self-reproduction pass with
no Rust fallback. Combined entry C is 2,063,835 bytes under the unchanged
2,097,152-byte compiler ceiling.

The provider verifier passes eighteen injected OS-call cases, twenty-six runtime
rejections and four compiler rejections across optimized and ASan/UBSan builds.
Live clock/ID contracts, independent authority, cross-process identifier shape,
external-snapshot retention across forced collection and actual installed `run`
execution pass. One hundred verification-script unit tests pass.

Existing binary HTTP verification passes 26 wire requests, four budget/following
requests and the real 8 MiB file/HEAD/header/cookie boundary. Full TCP verification
passes its 284-request service-loop checks, sixteen handler-failure/following
requests, returned responses, text assets, admission and shutdown in both
optimized and sanitized variants. The resource diagnostic passes 8,320 requests
in 38,633 ms with four descriptors throughout and RSS stabilizing at 19,504 KiB.

Final serial verification passes 449 engine and 64 CLI tests, with two existing
diagnostic tests ignored. Full release passes 353 package checks, exact bytecode
reproduction, 156-source benchmarking and isolated installed-host execution,
self-reproduction and ABI checks. The six-request compiled-host load profile
passes with zero failures; that temporary listener is stopped. Final source-aware
audit, formatting and diff checks pass. Linux CI is configured, not claimed as
run locally. The earlier allocation-type compile error is repaired and is not
acceptance evidence.

Evidence is retained under `/private/tmp/`:

- `oxide-time-bootstrap.json`, `oxide-time-image.json`
- `oxide-time-native.json`, `oxide-time-node-tests.log`
- `oxide-time-harness-final.log`, `oxide-time-focused-engine-final.log`
- `oxide-time-engine-full.log`, `oxide-time-release.log`
- `oxide-time-http-files.json`, `oxide-time-tcp.json`, `oxide-time-soak.json`
- `oxide-time-load.log`, `oxide-time-audit-final.log`, `oxide-time-format-final.log`

The intermediate audit ran before the new release manifest was published and
correctly rejected its old package digest/source count. Only the final audit is
accepted. The default Rust host and broader production/zero-Rust exit criteria
remain incomplete.
