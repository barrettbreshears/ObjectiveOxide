# Qualified Call Validation

Qualified builtin calls are resolved by their receiver and member name, not by
an unrelated global function sharing the member spelling. For example, declaring
`fn empty(value: Number) -> Number` must not change `Bytes.empty()`.

The compiler's global-call scan now checks the preceding token before validating
an identifier followed by `(`. Function declarations and dotted members are not
global invocations. Qualified calls retain their existing static arity/type
validation, and nested arguments are still scanned normally. The source argument
validation pass uses the same distinction. No calls are skipped by consuming
their argument tokens, so a global call nested inside a qualified call remains
subject to validation.

`fixtures/compiler-builtin-member-collision.oox` is now in the package acceptance
manifest. It checks colliding `empty`, `concat` and `length` functions, correct
qualified builtin output, ordinary global calls and nested mixed calls in source
and bootstrap execution. The focused engine test also rejects wrong qualified
arity/types, wrong global arity/types, invalid nested calls and unknown qualified
members, then verifies valid compilation recovers unchanged.

```sh
./bin/oox harness harnesses/compiler-builtin-member-collision.ooxh
cargo test --manifest-path bootstrap/engine/Cargo.toml compiler_qualified_members
node scripts/native-qualified-call-smoke.mjs /absolute/path/to/native-image
```

The native verifier requires a matching compiler image and runs normal and
ASan/UBSan output checks plus exact qualified/global rejection diagnostics and
recompilation after failures. The fresh image
`build/install/native-qualified-calls-2026-10-08` passes all twenty exact native
self-bootstrap stages, two normal/sanitized fixture variants and six exact
rejection diagnostics without Rust fallback. Its combined C output is 2,051,740
bytes under the unchanged 2 MiB output ceiling. Relocated installed reproduction
and binary HTTP/returned-handler regressions pass. Complete TCP regressions pass
284 service-loop requests, sixteen failed-handler/following-healthy requests,
and text-asset, framing, admission and shutdown checks in both variants.
Final serial verification passes 449 engine and 64 CLI tests (two existing
diagnostics ignored). Full release passes 351 package checks, exact bytecode
reproduction, 155-source benchmarking and isolated installed-host/ABI checks.
Six compiled-host load requests pass; the temporary listener is stopped.
Source-aware release audit, formatting and diff checks pass.

Evidence: `/private/tmp/oxide-qualified-focused.log`,
`/private/tmp/oxide-qualified-native-final.log`,
`/private/tmp/oxide-qualified-bootstrap-final.json`,
`/private/tmp/oxide-qualified-engine-final.log`,
`/private/tmp/oxide-qualified-release-final.log`,
`/private/tmp/oxide-qualified-image-final.log`,
`/private/tmp/oxide-qualified-files-final.log`,
`/private/tmp/oxide-qualified-http-final.log`,
`/private/tmp/oxide-qualified-tcp-final.log`,
`/private/tmp/oxide-qualified-load-final.log`,
`/private/tmp/oxide-qualified-audit-final.log`.

This repair does not establish overall compiler, production or zero-Rust
completeness. Default host/provider migration, streaming, physical-resource
acceptance, Linux/staging and broader AI/production gates remain separate work.
