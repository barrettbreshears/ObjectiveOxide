# Language VM Result values

Child bytecode supports `Result.ok`, `Result.err`, `isOk`, `isErr`, `valueOr:`,
`errorOr:` and `try_unwrap_or_return`. Successful `try` unwraps the payload;
errors return the original Result through the current call frame. Ordinary
return/stack cleanup and initializer return overrides retain their existing
rules. Non-Result operands, wrong selectors/arities and missing operands fail.
Fallback arguments retain the language's normal eager evaluation.

Results contain an immutable encoded value record. Binary byte references and
mutable object/JSON references preserve their identities through wrapping and
unwrapping. Payload records are nested as JSON objects rather than escaped JSON
strings, avoiding exponential escaping of nested Results. Display is
`<Result.ok>` or `<Result.err>`.

Nesting is limited to 32 wrappers so untrusted child construction remains below
the host JSON parser's depth boundary. Wrapping checks encoded character capacity
before composition and retains the existing 8 MiB native value byte boundary.
Both wrapper and payload count toward normal stack/local character budgets;
there is no unbounded Result registry. Dropping values and resetting execution
use the existing stack/local/frame lifecycle. These are implementation resource
limits, not claims of unrestricted nesting or completed runtime migration.

The binary/runtime fixture group exercises constructors/selectors, nested-call
propagation, binary payloads, JSON aliasing, nesting refusal, type/arity failures,
underflow and reuse recovery in source, reference bytecode, optimized native and
sanitizer profiles. The host smoke separately compiles a Result/try child through
the `.oox` compiler, runs both host variants, and checks stack refusal. Current
verification results are recorded in the finish plan. Default CLI migration,
direct native-backend Result lowering and Linux qualification remain separate
open work.
