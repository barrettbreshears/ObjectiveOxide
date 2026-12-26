# Clocks and identifiers (OOX-77)

[Shared sources and scope](README.md) · [Native grants](../native-time-random.md)
· [Callback fault cases](../scalar-time-provider-faults.md)

The ABI lists monotonic timestamps and random bytes. The public surface in
[core.oox](../../stdlib/core.oox) exposes epoch time and encoded identifiers.
Transport deadlines use a separate monotonic clock. Neither standard library
protocol exposes a raw entropy buffer.

| Protocol | Declared selectors | Reference implementation in runtime.rs | Native implementation in native-c.oox | Next |
| --- | --- | --- | --- | --- |
| `ClockSource` | `now` | Source and bytecode `Clock.now` call `now_epoch_ms`. Rust SystemTime yields Unix milliseconds, clamped to zero before the epoch and capped at signed 64-bit maximum. | `clock_now` reads CLOCK_REALTIME. A denied grant, failed read or invalid nanoseconds abort execution. Wall time can move backwards. | OOX-94 |
| `IdentifierFactory` | `new` | `Id.new` calls `new_identifier`. Rust draws 16 bytes with rand and returns 32 lowercase hex characters. | `identifier_new` gets 16 bytes from getentropy and reserves 32 bytes in the string arena. Denial and entropy failure are fatal. An OS wait can outlast an instruction deadline. | OOX-94 |

## Grants, recovery and remaining checks

Both calls take zero arguments. Generated C requires a declared `time_random`
capability and one explicit pair of clock and random grants, each `system` or
`none`. Missing, duplicate, malformed and undeclared grants fail. The
application receives its own pair after the launcher separator.

ScalarVm starts with both grants denied. It calls independent, trusted
two-argument callbacks with mutable JSON context and result objects.
[The system adapter](../../runtime/scalar-system-time-random.oox) forwards to
the public operations. Fixtures can substitute deterministic callbacks.
An absent result or denied child grant gives a child error. Invalid signatures
or wrong result kinds abort the parent. See
`scalar_time_random_requires_explicit_independent_providers` and
`scalar_time_random_refuses_invalid_results_and_callback_contracts`.

The manifest harness `harnesses/runtime-conformance-host-capabilities.ooxh`
checks a positive time and a nonempty ID. `harnesses/time-random.ooxh` samples
64 IDs for shape and repeats. The [OS fault checks](#clock-and-entropy-faults-oox-94) exercise the staged
launcher. Keep independent VM and OS denials in the ordinary-command tests.

## Platform evidence

On macOS arm64, all four harness checks and three Rust tests passed. The
source-matched [local build](../finish-plan.md#admission-evidence) ran eight
optimized and sanitized profiles with 208 observations. All 14 callback
contract checks passed, including 12 fatal refusals and two denials before
callback execution. There were 24 refusals including OS grant tests. The
native command below requires the retained build. Linux remains unverified.

```sh
./bin/oox harness harnesses/time-random.ooxh harnesses/scalar-time-random.ooxh
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- scalar_time_random_ clock_and_identifier_apis_are_typed_and_generate_safe_values
node scripts/native-scalar-time-random-smoke.mjs --local-build build/verified-pipeline-Nnby6A 37995f009dc9a35544dd1ee74f819fd6f91c682e6f3e444d52872a4c2d15bf3c
```

## Clock and entropy faults (OOX-94)

On macOS arm64 at `9fa6f45`, the staged launcher ran the application with
separate grants. Both optimized and ASan/UBSan builds passed, with **18 fault
cases, 26 runtime refusals and four compiler refusals** across the run.
A deliberately wrong receipt hash was rejected before launch. All 25 recorded
inputs and the receipt for the preceding callback run still matched. The four
harness checks and three release-mode Rust tests passed again.

| Boundary | Observation |
| --- | --- |
| Clock | System time fell inside the test interval. Injected seconds and nanoseconds verified millisecond truncation, pre-epoch zero and saturation. Invalid nanoseconds and read failure exited with no stdout. |
| Entropy | A fixed 16-byte sequence encoded as 32 lowercase hex digits. An injected failure refused with no ID. Independent system draws passed shape and uniqueness checks. |
| Lifetime | A retained ID matched the external copy across 100,000 iterations allocating two IDs per iteration. Each fatal OS case ran in its own process. In-process recovery applies to child denials, not fatal parent faults. |
| Authority | Rejected missing, malformed, duplicate, denied and undeclared grants. The launcher refused grants before the application separator. The pipeline reports malformed capability metadata as a backend output failure. The test also checks the precise missing and duplicate capability diagnostics directly on the staged backend. |

```sh
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- scalar_time_random_ clock_and_identifier_apis_are_typed_and_generate_safe_values
node scripts/native-time-random-smoke.mjs --local-build build/verified-pipeline-Nnby6A 37995f009dc9a35544dd1ee74f819fd6f91c682e6f3e444d52872a4c2d15bf3c
shasum -a 256 fixtures/time-random.oox scripts/native-pipeline-launcher.sh
```

The fixture hash is `6aa616675b463d65d47bf3e9f79b6b7a4cbbd843276d6a318235c2042b49317c`
and the launcher hash is `30c64c34a1911bd31effb1a3940e4fd2c7ed1be9c34efbde448ffcfa33709819`.
The separate classic image export with `node scripts/native-bootstrap-verify.mjs --export <new-directory>`
failed with a stage 0 output mismatch. The installed-image run, Linux and
ordinary Rust-free command selection remain open. No raw randomness operation
is declared for applications.
