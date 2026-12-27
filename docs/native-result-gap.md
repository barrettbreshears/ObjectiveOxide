# Native Result support: remaining contract

## Local Result constructors and `try` ([issue #3](https://github.com/barrettbreshears/ObjectiveOxide/issues/3))

At `f5160610fd155450dd5c86c40c2ff4e3ee9be37a`, the reference checker rejected
the first program below. The linked checker returned an empty diagnostic for
both programs because `tryLocalType` recorded only `Result` for static calls.

```objective-oxide
fn run() -> Result<Number, String> { let x = Result.err(1); let y = try x; return Result.ok(y); } fn main() {}
```

```objective-oxide
fn run() -> Result<Number, String> { let x = Result.err("failure"); let y = try x; return Result.ok(y); } fn main() {}
```

With the fix, both checkers accept the second program without diagnostics.
For the first, both report the original reference diagnostic at `try x`.

```text
type mismatch: expected `Result<Number, String>`, got `Result<Never, Number>`
```

Direct `try` operands and local initializers now share `tryStaticType`. It
preserves the signature of `Result.err` and `Result.ok` with a single number,
string or boolean literal. Nonliteral payloads still use the existing static
return type lookup. The focused test checks both programs, shadowing and scope
restoration, boolean errors, success values, a Unit return and diagnostic order.

```sh
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml compiler_try_non_result_parity_gap_is_characterized
```

All eight cases also matched the expected diagnostic byte for byte in an
isolated native driver calling `checkLinkedTokens:` on the current compiler
source. The driver passed with both `-O2` and `-O1 -fsanitize=address,undefined`
on macOS arm64. The local driver and logs are in
`build/verification/result-initializer/`. This focused check used the existing
native compiler and backend C seeds. The [staged pipeline](finish-plan.md)
subsequently passed. The compiler body now fits the [entry budget](next-chats-todo.md#reproduction-and-local-evidence).

## Earlier native and checker evidence

The scalar VM implements `Result.ok`, `Result.err`, `try_unwrap_or_return`,
`isOk`, `isErr`, `valueOr:` and `errorOr:`. The native C backend now has a
candidate implementation using a distinct value kind backed by traced object
storage. `node scripts/native-try-result-smoke.mjs` builds the current compiler
and backend and executes success and failure cases under normal and sanitizer
profiles. This focused test does not establish full Result conformance.
The current-source rerun passes compiler and backend self-reproduction, native
`try` execution, nested Result collector pressure and nine signature cases
(`/tmp/oxide-current-result-smoke.json`); it does not claim production acceptance.
It also checks an allocated string nested in Results across 1,200 allocations
and collection in both profiles. The same pressure test now verifies an object
stored in a Result and an allocated string reachable through that object
(`/tmp/oxide-result-object-gc.json`).
The fixture also fills the shared 1,024-object arena with live Results, verifies
the next allocation is refused, and verifies allocation succeeds after a Result
is released and collected, in normal and sanitizer profiles
(`/tmp/oxide-result-capacity.json`). This is a native C harness, not a claim that
an application can retain 1,024 distinct locals in a single Objective Oxide frame.

The native implementation must preserve the entire payload value, including
strings, objects and nested Results. The payload must remain reachable during
collection: call arguments are rooted in the active frame, and a stored Result
must itself be traced by `mark_value` and the collector's object traversal.
Returning an error from `try_unwrap_or_return` must use the ordinary frame finish
path; unwrapping success must push the payload without losing its root across a
possible collection. Invalid operands, arity and selectors must fail explicitly.

The existing object arena supplies identity, bounded allocation and traced fields,
but a Result needs a distinct kind so it cannot be mistaken for an ordinary class
instance. Its payload must participate in tracing and nested Result values must
not create an unbounded recursive traversal. Generic function signature checks
must validate `Result<T, E>` consistently with the language contract. The native
signature check now descends into the active branch, including nested Results.
Nine valid and invalid parameter and return cases, including error propagation
through `try`, pass in normal and sanitizer builds. Five malformed Result
signatures are rejected during lowering.
Unsupported Result selectors now fail explicitly rather than falling through to
ordinary class dispatch; the native fixture verifies that refusal in normal and
sanitizer builds (`/tmp/oxide-result-selector-refusal.json`).
Native `println` now renders `<Result.ok>` and `<Result.err>`, matching scalar
VM display; both branches pass the native normal and sanitizer fixture
(`/tmp/oxide-result-print.json`).
Native refusal tests also cover incorrect `Result.ok`/`Result.err` arities,
`try` on a non-Result, and incorrect selector arities in both profiles
(`/tmp/oxide-result-invalid-cases.json`).

Qualification requires normal and sanitizer native executions for both branches,
all four selectors, nested values, invalid uses, collector pressure and payload
survival, followed by current-source self-reproduction, native bootstrap and
package verification. The smoke fixture covers successful and failed `try` for
local, static-call and message operands; it is only one part of this gate.

The linked compiler checker now performs a position-aware lookup for local
`try` operands with parameter types or literal initializers. The focused parity
test rejects a Number parameter and an inner Number shadow, while accepting a
valid outer Result after that shadow (`/tmp/oxide-try-scoped-candidate.log`).
The same focused test now rejects a parameter with an incompatible generic
error type (`/tmp/oxide-try-scoped-errors.log`). This remains a candidate:
inferred nonliteral bindings and broader generic cases need checking, as do
native bootstrap, resource and release qualification.
The candidate also passes compiler and backend self-reproduction and the
native Result smoke on macOS arm64, including sanitizer execution
(`/tmp/oxide-scoped-try-native.json`). The prior staged pipeline receipt is
bound to an older compiler source and cannot measure this candidate; current
source-bound resource and package evidence is still required.
The updated source-bound pipeline passes normal and sanitizer staged compiler
self-reproduction (`/tmp/oxide-scoped-try-pipeline.json`). Its compiler-body
diagnostic requires 88,211,057 instructions and fails the 80,000,000 production
budget (`/tmp/oxide-scoped-try-cost.json`), 602,398 more than the previous
compiler source. This validation change is not resource-qualified.
After the ownership correction and local rebuild, the source-matched staged
pipeline again passed normal and sanitizer self-reproduction
(`/tmp/oxide-scoped-try-owned-pipeline.json`). The corrected compiler-body
diagnostic measured 88,231,952 instructions and still exceeded the production
budget (`/tmp/oxide-scoped-try-owned-cost.json`).
The corresponding package smoke reproduced all 243 artifacts with normal and
sanitized native coordination (`/tmp/oxide-scoped-try-owned-package.json`).
It does not exercise linked typechecking or establish production acceptance.
The subsequent local release audit reported 19 of 29 checks passing
(`/tmp/oxide-scoped-try-release-audit.log`): current compiler self-reproduction
and all 243 bytecode artifacts pass, while release metadata, source-bound
benchmark/load/security reports, runtime boundary, installation metadata and
editor metadata need refreshing or qualification for this source revision.
This audit count is not a measure of completion of zero-Rust migration.
A valid outer Result parameter used after an inner Number shadow is accepted
by both checkers (`/tmp/oxide-try-shadow-comparison.log`); a scope-aware fix
must retain that behavior.
The inverse case, `try x` inside the scope where `x` shadows a Result with a
Number, is now rejected by both checkers in the focused test.
The focused test also checks `let x = try x` with an outer Number binding: the
new binding is not visible during that direct initializer, and both checkers
reject the operand (`/tmp/oxide-try-initializer-shadow-fixed.log`). This source
change postdates the pipeline and resource reports above; they must be rerun.
For the initializer correction, the native Result smoke and staged pipeline
passed (`/tmp/oxide-try-initializer-native.json`,
`/tmp/oxide-initializer-pipeline.json`). The source-bound compiler-body
diagnostic measured 88,284,687 instructions, exceeding the 80,000,000 limit
(`/tmp/oxide-initializer-cost.json`); production admission remains failed.
The corresponding package smoke reproduced all 243 artifacts in normal and
sanitized coordination (`/tmp/oxide-initializer-package.json`); it does not
execute linked typechecking.
The candidate now also infers the declared return signature of a direct
function-call initializer. Focused reference parity cases reject a Number
result and an incompatible Result error (`/tmp/oxide-try-local-calls.log`).
This latest source change has not yet been qualified by the native pipeline,
package sweep or instruction-budget diagnostic.
The source-matched staged pipeline subsequently passed
(`/tmp/oxide-local-call-pipeline.json`). Its compiler-body diagnostic measured
88,350,662 instructions, exceeding the 80,000,000 limit
(`/tmp/oxide-local-call-cost.json`).
The corresponding package verification reproduced all 243 artifacts in normal
and sanitizer coordination (`/tmp/oxide-local-call-package.json`); linked
typechecking is not exercised by that package smoke.
The candidate also resolves known static-call initializer return types; the
focused parity test rejects `try` on a local initialized by `Number.add`
(`/tmp/oxide-try-local-static.log`). Static Result constructor payload error
inference remains incomplete. Native and resource qualification must be rerun
for this source revision.

Task 1 baseline qualification (November 5, 2026) now covers that latest static-call
initializer change. Focused reference/linked parity passes, and the staged native
pipeline passes 112 normal/sanitizer checks plus eight retained executions with
exact bytecode/C self-reproduction. The source-bound compiler-body diagnostic
measures 88,412,912 instructions, 8,412,912 above the unchanged 80,000,000 limit;
production admission fails. Evidence and exact commands are retained in
`build/verification/task1-checker-baseline/summary.json`, with adjacent reports.
Producer: `build/verified-pipeline-zjiKv2`; receipt
`281348edcd82d61aa64586839de299be8fb99a7c4e52174830df33f54976aea1`.
No new full entry sweep, package reproduction or release audit was run. Broader
Result conformance and constructor payload/error inference remain open.
