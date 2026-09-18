# Roadmap

Created by Barrett Breshears.

The active production tracker lives in
[Production Readiness](production-readiness.md).

The staged plan for removing the bootstrap runtime lives in
[Zero-Rust Migration Plan](zero-rust-plan.md). It defines the current Rust
boundary, milestone exit criteria, and the beta-safe sequence for replacing it.

## Milestone 1: Language Shape

- Define lexical syntax.
- Define message-send grammar.
- Decide how classes, structs, protocols, and impl blocks fit together.
- Write example programs before building the compiler.

## Milestone 2: Parser

- Implement a lexer.
- Implement an AST for functions, structs, classes, methods, and message sends.
- Parse examples in `examples/`.
- Add snapshot tests for syntax trees.

## Milestone 3: Static Semantics

- Add name resolution.
- Add type checking.
- Implement move checking for local variables.
- Implement immutable and mutable borrow checking for simple scopes.

## Milestone 4: Execution

- Start with an interpreter or bytecode VM.
- Add basic standard library functions.
- Support method dispatch.
- Run `examples/hello.oox`.

## Milestone 4.5: API Runtime MVP

- Add an HTTP host exposed through Objective Oxide APIs.
- Support `Request`, `Response`, JSON strings, route registration, and `listen`.
- Keep route dispatch cheap and explicit.
- Avoid framework bloat while the language semantics are still forming.

## Milestone 5: Native Compilation

- Choose a backend, likely LLVM or Cranelift.
- Lower typed AST or IR into backend IR.
- Add C ABI interop.
- Later, explore Objective-C runtime interop.

## Performance Principles

- Objective Oxide is not a wrapper or cosmetic transpiler.
- The language needs its own semantic model and intermediate representation.
- Static dispatch should be the default.
- Dynamic message dispatch should be explicit and measurable.
- Values should have predictable ownership and allocation behavior.
- Production APIs should compile toward a single efficient service binary.
