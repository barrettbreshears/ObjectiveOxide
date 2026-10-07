# Runtime Failure

`Runtime.fail(message: &String)` terminates the current execution with a runtime
failure. It is typed as Unit and does not return. This enables language-owned
providers to preserve the public error behavior of migrated host factories
instead of returning invalid values that callers might accidentally serve.

A nonempty message is preserved, including UTF-8, newlines and embedded NUL.
An empty message becomes `runtime failure`. Code after the call does not execute.
This is an execution failure, not a catchable Result or a language exception
unwinding facility. There is no new filesystem/network capability.

The source and bootstrap bytecode engines use their existing error channels.
The language-owned ScalarVm returns its existing `runtime-error` diagnostic
and can reset for a later independent execution. Native execution writes
`native-error: ` plus the length-delimited diagnostic and a newline to stderr,
then exits with status 1. It does not use a NUL-terminated user message or emit
unreachable stdout. Diagnostic strings retain the existing runtime string limits;
no instruction, allocation or output quota is increased by this primitive.

Native failure is process-fatal, not request-local recovery. A production API
binding still needs a verified handler error boundary; this primitive alone
does not prove parity with the host server's caught-error response behavior.

The `.oox` compiler validates the receiver/member, one String argument, and Unit
return type, and emits `call Runtime.fail 1`. The native backend owns the emitted
termination helper; source/VM support remains a bootstrap oracle. This primitive
alone does not bind Response factories or migrate production listener dispatch.

Verification includes the source/bytecode diagnostic and unreachable-code test,
`harnesses/runtime-fail.ooxh`, and `harnesses/runtime-fail-scalar.ooxh` for language
VM failure/reset behavior. `node scripts/native-runtime-fail-smoke.mjs <native-image>`
verifies the image, compiles five diagnostics with an empty environment, and
checks byte-exact stderr, status 1, and empty stdout in normal and ASan/UBSan
executables. It also checks native compiler rejection of wrong types/arities and
unknown Runtime members. A changed compiler/backend needs a freshly regenerated
and verified image; a historical image is not proof of this contract.
