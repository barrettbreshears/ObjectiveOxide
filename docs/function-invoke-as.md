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
field, string or computed value. Its body is never executed. Invocation uses the
contract's argument types, ownership modes and return type. A borrowed parameter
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

Coverage: `fixtures/function-invoke-as.oox`, its source/bootstrap harness, and
the engine tests `function_invoke_as_checks_contracts_types_ownership_and_recovery`
and `oox_checked_invocation_contract_stays_inside_call_and_executes`. Full fresh
native bootstrap and release acceptance remain separate gates.
