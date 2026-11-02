# Language VM function values

Child `push_function` resolves a declared function in the loaded module, including
forward declarations. References display as `<Function name>` and survive normal
locals, fields, arguments and Result wrapping as encoded immutable values.
Unknown names fail before a reference is published.

Function receivers support `signature`, `invoke`, `invoke:with:...`,
`invokeBorrowed` and `invokeBorrowed:with:...`. The selector's argument count and
the target declaration's parameter count are checked independently. Borrowed
invocation requires declared signature metadata and borrowed qualifiers on every
parameter. Missing/owned parameter metadata refuses before the body executes.
Signature reporting returns canonical JSON metadata, or an empty string when
metadata is absent. The existing metadata loader remains responsible for its
canonical record and parameter-count checks; this is not a new full typechecker.
The loader now also enforces [canonical type syntax and metadata limits](scalar-signatures.md)
before entry execution. This does not yet enforce argument/result value types.

Arguments are restored in source order and dispatched through the existing
language-owned invocation/frame lifecycle. Stack/local/call-depth/instruction
limits, alias identities, return cleanup and reset/recovery remain in force.
References are module names, not native pointers, and grant no provider or
configuration authority. No separate unbounded callback registry is introduced.

Focused fixtures exercise ordinary/borrowed multiargument ordering, forward
references, signature formatting, metadata refusal, invalid selectors, arity
refusal, unknown functions, mutable JSON aliasing, recursive call-depth refusal
and VM reuse. The native host smoke additionally
compiles a borrowed callback child through the `.oox` compiler. Verification
results are recorded in the finish plan. `Function.invokeAs` and
`Function.invokeAsElse`, checked argument/result contracts, explicit-failure-only
fallback recovery, default CLI migration and platform qualification remain
separate open work; these selectors do not implement those checked operations.
