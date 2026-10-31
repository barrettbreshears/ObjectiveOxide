# Shared compiler call validation

Normal compilation and linked-entry checking now validate static calls and
unqualified function calls in one token walk. Both use the same lazy scope
capture and inferred-local table. The existing static-only and function-only
helper selectors delegate to that implementation with explicit mode flags;
their previous-token and scope-clearing behavior remains supported.

Static-call diagnostics retain priority over function-call diagnostics, even
when a bad function call appears earlier in the source. The compiler keeps the
static diagnostic in its existing error field, saves the first function error
separately, and swaps diagnostic state only around an actual function call.
At completion, the function error is selected only when no static error exists.
An error from an earlier compiler stage retains priority over both. Every call
check still executes; the implementation does not suppress checks after an
earlier failure.

This removes repeated traversal and scope capture without retaining a new scope
cache. Condition, returned-expression, lexical-local and initialization-flow
checks remain separate and required. It does not establish complete native
typechecking, native application execution or production readiness.

## Verification

The original walkers are frozen outside production code in
`bootstrap/engine/src/compiler_call_validation_reference.txt`. Differential tests
compare 185 fixtures and 370 diagnostic/previous-token/scope snapshots, including
conflicting errors, earlier failures, nested calls, shadowing, checked function
invocation and Tool/JSON calls. Full linked-check comparisons exercise downstream
condition and message interactions. Historical reference builders now target the
shared walk or the frozen walkers as appropriate. Fault probes verify that
non-identifiers avoid Tool dispatch and that the negative control reaches it.

The compiler test run passes 256 tests, with 21 pre-existing diagnostic tests
ignored. An explicitly run paired whole-compilation test compares the old and
shared implementations on the same current inputs under the ordinary
50-million-instruction and 30-second limits, with identical emitted bytecode:

| Input | Two-pass reference | Shared walk | Output bytes |
| --- | ---: | ---: | ---: |
| `compiler/ooxc.oox` | 38,219,511 | 36,892,919 | 691,503 |
| `oox-staged-compiler.oox` | 49,168,432 | 47,561,164 | 813,892 |

The complete native compiler-body diagnostic falls from 153,870,284 to
152,471,562 steps. The ordinary 80-million probe still fails, and the entry sweep
still accepts 134/142 entries. Component gains and compilation headroom do not
count as additional entry acceptance. No resource ceiling is raised.

Qualification evidence is retained under
`build/verification/compiler-shared-call-walk/`. The current package/release
results and remaining production gates are recorded in
[the finish plan](finish-plan.md).
