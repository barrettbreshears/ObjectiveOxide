# Native configuration mutation

`Config.set(key, value)` now lowers through the Objective Oxide native backend.
It requires the existing configuration capability and String arguments. It
updates or adds public in-process settings; `Config.get` and `Config.has` observe
the result. Host initialization retains its existing requirement for at least
one configuration/private binding grant. The native grant store keeps its existing limits: 256 total bindings
and 8,388,608 combined key/value bytes. Replacing a value releases its previous
byte charge, and replacement is allowed at the binding limit.

Reserved credential keys and every declared private secret binding refuse writes.
The `session.`, `csrf.` and `payment.` policy prefixes also refuse writes, matching
the reference runtime's mutation policy. Checks and resource accounting complete
before the store changes. Ambient environment variables grant no authority.

Managed key/value strings remain GC roots after their original application
frames disappear. Replacement drops the old value's store reference. Collection
does no grant scanning until mutation has introduced an owned string, preserving
the immutable configuration path used by the compiler bootstrap.

The focused test compiles an application using the language compiler and native
backend, then runs optimized and address/undefined sanitizer executables. It
compares public behavior with the AST and bytecode reference runtimes, rejects
11 protected writes, checks capability refusal and backend recovery, exercises
32 collections with owned key/value strings and aliases, and verifies exact
binding/byte limits, replacement and argument type failures.

The public operation inventory is:

| Operation | Reference AST/bytecode runtime | Language `ScalarVm` | Native backend |
| --- | --- | --- | --- |
| `Config.get` | Implemented | Implemented | Existing grant-backed access |
| `Config.has` | Implemented | Implemented; scoped Boolean query | Existing grant-backed access |
| `Config.set` | Implemented | Implemented with StringSettings limits | Added here; native grant limits |
| `Secret.bound` | Implemented | Explicit private snapshot; CLI broker integration open | Existing private grant access |
| `Secret.require` | Implemented | Explicit private snapshot; CLI broker integration open | Existing private grant access |

Reference dispatch/policy lives in `bootstrap/engine/src/runtime.rs`; language
dispatch lives in `runtime/scalar-vm.oox`; native emission and policy live in
`runtime/native-c.oox`. The named family harness is
`harnesses/runtime-conformance-host-capabilities.ooxh`; it does not exercise every
operation above. Mutation/authority/GC coverage added here lives in
`bootstrap/engine/src/native_configuration_tests.rs`; existing native secret
coverage is `private_secret_native_grants_are_private_bounded_and_fail_closed`.
Language-VM presence, isolation and recovery coverage is in
`harnesses/runtime-configuration.ooxh` and
`scalar_configuration_is_scoped_transactional_and_resets`. Native execution of
that language VM, including Boolean conditions, is checked by
`scripts/native-configuration-vm-smoke.mjs`; see
[language-VM configuration presence](scalar-configuration-presence.md).

This closes one native dispatch gap. It does not complete the configuration
family or the zero-Rust product. CLI private-broker integration, profile-limit differences and
current Linux evidence remain open.
The staged `serve` launcher now accepts explicit `--secret key path` application
grants after `--`; malformed grants are rejected before compiler execution.
Launcher option and forwarding tests pass. A local staged-compiler probe with
`Tcp.port()` and a private fixture grant ran under the service profile and
observed `Secret.bound` as true. The same local path passed `Secret.require` for
a fixture grant and refused an explicitly missing binding without printing its
value. A local raw HTTP exchange also returned the expected response after the
service checked the fixture secret, without exposing it. Full service forwarding
and default CLI broker integration remain unqualified.
The repeatable local probe is `scripts/native-serve-secret-smoke.mjs`, which
requires a source-matching retained pipeline and its receipt digest. It also
checks refusal of a fixture secret file with unsafe permissions.
The native-set checkpoint passed 267 compiler
tests (23 ignored), eight existing secret tests (one ignored), seven GC tests,
one arena test and nine native JSON tests. Bytecode/C reproduce exactly;
executable bootstrap passes 112 checks plus eight retained executions. All 411
package tests and 434 native message checks pass. Both native package profiles
reproduce 238 artifacts (27,631,836 bytes each), with ten refusal checks. Build,
benchmarks, security, editor metadata and six local server requests pass.

Compiler-body work is 119,660,391 instructions; entry acceptance remains 134/142.
Release audit remains 21/29 and formatting reports 17 files. Evidence is retained
in `build/verification/native-config-set/`. All four production gates remain open.
No installation, deployment or live-provider request was involved.
