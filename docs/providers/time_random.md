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
64 IDs for shape and repeats. OOX-94 should qualify these existing providers
under ordinary commands and repeat OS fault injection with
`scripts/native-time-random-smoke.mjs` on both platforms. Keep the independent
VM and OS denial paths in the matrix.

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
