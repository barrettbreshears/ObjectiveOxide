# Checked Function Invocation

Use a named function as the static contract for a dynamic callback:

```oox
fn responseContract(text: String) -> Response {
    Runtime.fail("contract body must not execute");
    return Response.text("");
}
fn dispatch(callback: Function, text: String) -> Response {
    return Function.invokeAs(callback, responseContract, text);
}
```

The contract must be a bare, unshadowed global function name, not a local alias,
field, string or computed value. Its body is never executed. The host static
checker uses the contract's argument types, ownership modes and return type.
A borrowed parameter
must match the callback's borrowing mode exactly; an owned argument is moved by
the ordinary ownership rules. Zero-argument contracts are supported.

Before running the callback, execution requires identical declared signatures,
including borrowing modes and nominal result types. Signature mismatches and
metadata-free bytecode contracts fail before the target body. Existing parameter
and result checks still apply. The maximum is 254 callback arguments within the
256-argument instruction limit.

This API does not make `Object` assignable to arbitrary nominal types and does
not change the result type of the existing `invoke` message. Native runtime
failure remains process-fatal; this is not request-local error containment.

## Checked Recovery

`Function.invokeAsElse(callback, contract, fallback, ...arguments)` is now admitted
by the source checker and emitted by the `.oox` compiler. For example:

```oox
fn textContract(value: &String) -> String { return value; }
fn reject(value: &String) -> String { Runtime.fail(value); return ""; }
fn recover(value: &String) -> String { return String.concat(value, " recovered"); }
fn main() {
    let text = "request";
    println(Function.invokeAsElse(reject, textContract, recover, text));
}
```

The contract remains a bare, unshadowed global function. Callback and fallback
are Function values, and arguments/results use the contract's types. Host
ownership checking retains owned moves and borrowed reborrows. General `.oox`
static ownership parity remains open. There are at most 253 callback arguments.

The native lowerer and bootstrap VM accept the internal IR opcode
`call Function.invokeAsElse N`: callback, contract, fallback and forwarded
arguments, with `3 <= N <= 256`. All three functions require identical declared
signatures, including borrowing and nominal result types, before any body runs.
Only a valid explicit `Runtime.fail` invokes fallback. Its failure propagates to
an enclosing boundary; contract, argument/result and resource errors remain
fatal. The VM preserves instruction/time/output accounting and restores its
ordinary call stack/depth on unwind. Object mutation and prior output persist.

Host `RuntimeError.kind` now distinguishes `ExplicitFailure` from `Fatal` without
inspecting diagnostic text. The VM retains that distinction while its existing
String error interface unwinds synchronously, clears it on successful execution
and resets it before a new call. Invalid Runtime.fail arity/types are fatal.

Engine tests `bytecode_recovery_only_catches_explicit_failure`,
`bytecode_recovery_forwards_objects_without_rolling_back_mutation` and
`runtime_fail_preserves_diagnostics_and_stops_execution` cover nested recovery,
1200 failures, stale-state reuse, signature/result rejection, borrowed nominal
arguments/results, retained effects, malformed admission and fatal
instruction/call-depth/output quotas.
Those original VM tests insert the opcode into compiler-produced IR. New
`source_recovery_compiler_and_execution_parity` and
`source_recovery_rejections_and_fatal_errors_stay_distinct` tests exercise source
admission, compiler emission, twelve static rejections, compiler-instance reuse,
host fatal budgets and ownership moves. The packaged source/bootstrap fixture is
`fixtures/function-invoke-as-else.oox`. Native acceptance now compiles source
without rewriting bytecode, with a matching freshly bootstrapped image required.
The fresh `build/install/native-json-gc-2026-10-08` image passes all twenty native
bootstrap stages under unchanged production quotas. Source recovery verification
passes twelve cases in normal and ASan/UBSan builds and twelve compiler rejection
cases, without rewriting emitted bytecode. Language HTTP dispatch now uses the
checked recovery boundary; its separate native/TCP acceptance is recorded in
production-readiness.
HTTP dispatch has not been wired to recovery; this is not request-local HTTP
containment or a production-readiness claim.

## Checked Invocation Coverage

Coverage: `fixtures/function-invoke-as.oox`, its source/bootstrap harness, and
the engine tests `function_invoke_as_checks_contracts_types_ownership_and_recovery`
and `oox_checked_invocation_contract_stays_inside_call_and_executes`.
`node scripts/native-checked-callback-smoke.mjs <native-image>` verifies current
image source hashes, normal/ASan/UBSan execution, three before-body signature
rejections, six compiler contract rejections, five known argument-type rejections
and metadata-free rejection without a Rust launcher. The `.oox` compiler validates
contract names, arity and known argument types, including scoped locals and nested
function calls. The `.oox` compiler now infers contract result types for direct
calls, locals, arguments, returns and conditions, including nominal types. Unknown
expression types still follow the existing inference fallback; ownership parity
remains open. The expanded smoke adds seven result-type rejections and normal/
ASan/UBSan string, boolean and nominal result execution. Fresh native image
`build/install/native-returned-http-2026-10-07` passes these expanded checks,
twenty optimized bootstrap stages and relocated installed-command self-build
under unchanged limits. The previous native instruction-budget failure is
resolved by reusing the initializer prefix. See the production-readiness notes
for current evidence and remaining gates.
Checked calls in class methods now resolve contract arity from the complete
global declaration source, including contracts declared after the method.
The shared HTTP application uses this boundary for borrowed-request handlers
returning nominal Response; general Object assignability remains unchanged.
Fresh bootstrap and release acceptance remain separate gates.

Mutable nominal callback acceptance now checks caller-visible field mutation,
forwarding through a borrowed function parameter, an immutable read after a
mutable call and another mutable call afterward. Source and bytecode execution
must print the same six values. The installed native compiler smoke checks the
same sequence in normal and ASan/UBSan builds, plus immutable/owned callback
signatures rejected against a mutable contract before their bodies execute.
This establishes execution parity for these cases, not static ownership parity
or general alias-conflict rejection in the `.oox` compiler.

Known contracts without a return annotation have an implicit Unit result. The
`.oox` compiler now carries it through direct calls and local bindings, rejects
its use as Number or Bool, and accepts forwarding from another Unit-returning
function. Missing declarations are still distinct from known Unit declarations;
this does not close general unknown-expression inference.
Fresh image `build/install/native-unit-results-accepted-2026-10-07` verifies five
additional Unit rejection cases and positive Unit forwarding in normal and
ASan/UBSan builds, alongside existing mutable nominal acceptance. Its current
compiler fingerprints, twenty-stage bootstrap and relocated self-build pass
under unchanged budgets. Declaration JSON still records only explicit return
annotations; Unit normalization is semantic inference, not a format change.

Scoped argument inference now includes declared function, message and constructor
parameters, including the underlying type of `&` and `&mut` parameters. A Number
parameter cannot enter a String contract or stand in for a Function callback.
Header lookup stops at the opening body brace and does not borrow parameter
types from another declaration. Local initializer inference keeps precedence.
This is type validation, not enforcement of moves or borrowing-mode legality.
