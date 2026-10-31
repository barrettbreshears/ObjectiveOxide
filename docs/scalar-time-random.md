# Scoped language-VM time and identifiers

For standalone native host entries with explicit configuration and OS grants,
see [host configuration](scalar-host-configuration.md).

`ScalarVm` dispatches `Clock.now 0` and `Id.new 0` through explicitly supplied
callbacks. Both grants start denied. Public configuration, environment variables
and the parent runtime's available clock/entropy providers do not grant access.
Denied calls return `clock provider not granted` or `random provider not granted`
as child runtime errors. Wrong arity remains unsupported and does not invoke a
provider. Each successful result goes through the existing typed child stack.

Compiler-emitted `capability time_random` declarations require an explicitly
bound VM grant policy. Explicitly granting neither operation admits a dormant
declaration but leaves both calls denied. Duplicate declarations fail; metadata
after `entry` retains the existing module-trailer refusal. A declaration never
enables a provider by itself. Legacy modules without declarations still require
the same explicit per-operation authority when they call these APIs.

Trusted callers bind callbacks and transfer an owned JSON context with
`timeRandom:identifiers:context:clock:random:`. Each callback takes mutable JSON
context and result arguments and returns Unit. It writes a Number or String at
the result's `value` key. `Function.invokeAs` checks the callback against the
existing mutable-borrow signature. A fresh result is allocated for every call;
missing values produce explicit child errors instead of guessed time or IDs.

Wrong arity, parameter types, borrow modes or return types are rejected before
the callback body runs. A present value with the wrong JSON kind is a fatal
trusted-provider error in source, bytecode and native execution. It produces no
child output. These errors abort parent execution; they are distinct from the
recoverable missing-result child error. Denied grants are checked first, so a
misconfigured callback is neither inspected nor executed by a denied call.

`timeRandomGrants:random:` changes grants without transferring context again.
`timeRandomCallbacks:identifiers:` replaces callbacks while retaining context.
Execution resets child state, while trusted provider context and grants persist
until explicitly changed. Child bytecode cannot invoke these builder methods on
the parent VM or acquire its callback/context values.

The optional `scalar-system-time-random.oox` adapter supplies `scalarSystemClock`
and `scalarSystemIdentifier` callbacks. Importing it introduces the existing
native `time_random` capability. The executable still requires the independent
OS grant `--time-random <clock> <random>`, where each value is `system` or `none`.
VM grants cannot override denied OS grants. Core `scalar-vm.oox` contains no
system-provider calls, so importing the VM alone adds no OS time/random grant
requirement. Native wall-clock milliseconds, entropy, ID shape and fatal OS
failure semantics remain those documented in `native-time-random.md`.

The deterministic harness covers independent grants, typed results, public
configuration isolation, wrong arity without callback side effects, revocation,
missing results, declaration checks and recovery. Its 33 outputs agree in source and bytecode
execution. The source-pinned native smoke runs eight optimized/sanitizer
profiles: 208 observations and 12 startup/provider refusals, including live clock
bounds, 64 fresh identifiers per combined-provider run, and independent VM/OS
grants. The clock/identifier child programs are compiled from source by the
retained language compiler before being embedded in the native VM fixture;
their emitted capability declarations and bytecode hashes are checked.
Executables run under ordinary limits without Rust fallback.

Fault injection adds 14 provider-contract checks across optimized/sanitizer
executables: 12 fatal result/signature refusals and two denied-call checks with
misconfigured callbacks. This brings total native refusals to 24. Signature
failures must precede the callback's output canary; kind failures must leave
stdout empty. Source and bytecode execution check the same six fatal cases and
denial precedence. See [fault verification](scalar-time-provider-faults.md).

This closes two language-VM dispatch gaps. Default CLI integration, the complete
time/random family, profile/platform qualification and the broader zero-Rust
product remain open. No installation, deployment, persistent image export or
external provider network request is performed by these checks.

Local qualification passes 271 active compiler tests (23 ignored), two existing
configuration tests, 413 package tests and 434 native message checks. Both native
package profiles reproduce 240 artifacts with ten refusal checks. Build,
benchmarks, security, editor metadata and six local server requests pass. Entry
acceptance is 136/144 with the same eight budget failures. Compiler-body work is
115,498,191 instructions, above the unchanged 80-million admission limit.
Release audit remains 21/29; formatting reports 19 files. Source-bound evidence
is retained in `build/verification/scalar-time-random/`; the unchanged compiler
bootstrap is reused after source validation rather than rebuilt.
