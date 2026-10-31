# Standalone configured scalar hosts

`runtime/scalar-configured-vm.oox` is a native-compilable host for the language
VM. `runtime/scalar-system-host.oox` additionally connects the existing checked
clock and identifier adapters. Both print the VM result explicitly; the native
entry convention does not forward a function's return value to stdout.

The parent requires configuration authority and an explicit source alias. Set
`scalar.input` to that alias and grant it with `--source ALIAS BYTECODE_FILE`.
Missing or empty input returns `runtime-error` and `scalar.input is required`.
An ungranted alias fails at the native source boundary. The child receives no
ambient parent configuration, private secrets or arbitrary filesystem access.

The system host accepts `scalar.clock` and `scalar.random`, each exactly `system`
or `none`. Missing values default to `none`; environment variables do not grant
authority. Invalid spellings fail before execution. Native OS grants are
independent: even a system-enabled child still needs the corresponding native
`--time-random` grant. The system host requires this native policy even for
`none none`. The pure configured host declares no time/random capability.

For a locally compiled system-host executable, an explicit clock-only invocation
has this shape:

```sh
./scalar-system-host --config scalar.input module \
  --source module child.ooxbc --config scalar.clock system \
  --time-random system none
```

The child must also declare the capability required by the VM. Existing checked
callback signatures, result kinds and refusal behavior remain in force. See
[time and identifier contracts](scalar-time-random.md).

All existing resource settings retain their defaults:

| Configuration key | Default |
| --- | ---: |
| scalar.max_instruction_steps | 10000 |
| scalar.max_stack_values | 1024 |
| scalar.max_stack_characters | 262144 |
| scalar.max_local_bindings | 1024 |
| scalar.max_local_characters | 65536 |
| scalar.max_call_depth | 64 |
| scalar.max_objects | 1024 |
| scalar.max_output_characters | 65536 |
| scalar.max_buffers | 1024 |
| scalar.max_buffer_characters | 65536 |
| scalar.max_cursors | 1024 |
| scalar.max_cursor_characters | 65536 |
| scalar.max_json_items | 1024 |
| scalar.max_json_characters | 65536 |
| scalar.max_json_depth | 32 |
| scalar.max_json_allocations | 1024 |

Missing or malformed numeric settings use the default. Explicit zero is
preserved so the VM's positive-limit validation can reject it.

## Verification and remaining work

Two focused reference tests cover all sixteen defaults, overrides, malformed
fallbacks and zero preservation, plus denied and invalid grants in source and
bytecode execution. The native host smoke compiles six child programs with the
language compiler and executes both hosts in optimized and sanitizer profiles:
58 checks and 12 refusals. It tests ignored environment settings, missing/empty
input, source-alias denial, numeric fallback, invalid grants, independent clock
and random authority, native provider denial without partial output, and cursor
capture, prefix-aware advancement and predecessor queries through language-compiled
children in the native language VM.

Run `node scripts/native-scalar-host-smoke.mjs --local-build DIRECTORY RECEIPT_SHA256`
against a source-verified local pipeline. Evidence is recorded under
`build/verification/scalar-host-configuration/`; the current 58-check extension
is in `build/verification/compiler-call-prefix-scan/host-native.json`.

These standalone entries do not migrate the default `bin/oox` command, which
still uses Rust. Other provider families, private-broker integration, compiler
budget failures and supported-platform release qualification remain open. No
installation, deployment, persistent image export or external provider request
is part of this verification.
