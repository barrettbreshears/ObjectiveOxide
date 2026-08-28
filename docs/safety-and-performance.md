# Safety And Performance

Created by Barrett Breshears.

Objective Oxide is a message-oriented systems language with a safety-first
execution model. Its design takes proven systems-language principles and
combines them with explicit protocols, delegates, and message sends.

## Safety Contract

- Values have one owner unless they are explicitly borrowed or copied.
- A moved value cannot be used again.
- Immutable borrows may coexist; mutable borrows are exclusive.
- Protocol conformance is checked before an application runs.
- Error-capable operations use typed `Result` values rather than hidden
  failures.
- Async jobs have declared result types and explicit completion messages.
- Async job results must use transfer-safe primitives, JSON, or nested
  `Result` values. Arbitrary objects cannot cross an asynchronous boundary.
- Session, media, database, and network boundaries validate external input.
- Request timeouts, size limits, and secure response defaults are enforced by
  the runtime.

The current compiler implements a first ownership pass for bindings,
assignments, arguments, field assignments, and returns, plus same-expression
borrow conflicts. Borrowed values cannot be returned, written into object
fields, or passed to owning parameters. Branch merging conservatively retains
a borrowed state from either branch. It is not yet a complete control-flow
ownership checker.

## Compiler Direction

The ownership checker will advance in this order:

1. Build a control-flow graph for each function.
2. Track moves, immutable borrows, and mutable borrows across branches and
   loops.
3. Reject references that can outlive their owners.
4. Infer when short-lived borrows end without adding hidden allocation.
5. Add generic bounds for protocol-constrained values.
6. Add protocol bounds for project-defined values crossing job and peer-server
   boundaries. The current compiler accepts only built-in transfer-safe job
   result types.

## Performance Contract

- No garbage collector in the language runtime contract.
- Prefer stack allocation and deterministic destruction where the type permits.
- Make allocation, copying, I/O, network calls, and job boundaries visible in
  the program model.
- Keep message dispatch predictable and optimize statically known receivers.
- Reuse buffers for HTTP, media, model, and database paths where possible.
- Use bounded queues, backpressure, timeouts, and cancellation for concurrent
  work.
- Benchmark the compiler, HTTP runtime, database operations, and model job
  path before performance claims.

## Non-Goals

Objective Oxide will not hide unsafe native operations behind friendly syntax,
silently share mutable state, or claim zero-cost behavior without measurement.
Every escape hatch must be explicit, narrowly scoped, documented, and tested.
