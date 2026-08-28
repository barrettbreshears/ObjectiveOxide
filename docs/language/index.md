# Objective Oxide Language Guide

Created by Barrett Breshears.

Objective Oxide is an experimental language that combines Objective-C-style
message sends with explicit ownership, borrowing, protocols, and compile-time
checks.

This guide documents the language surface that exists in the repository today.
Some design goals are still future work; those are called out separately in
[Language Design](../language-design.md).

## Start Here

- [Syntax](syntax.md): files, functions, variables, classes, message sends,
  imports, control flow, and comments.
- [Types And Ownership](types-and-ownership.md): built-in types, `Result`,
  moves, borrows, fields, protocols, and current compiler checks.
- [Examples](examples.md): small programs that show common Objective Oxide
  patterns.

## Minimal Program

```objective-oxide
fn main() {
    println("Hello from Objective Oxide");
}
```

Run it with:

```sh
./bin/oox run examples/hello.oox
```

## Message Sends

Objective Oxide keeps Objective-C-style bracketed message sends:

```objective-oxide
let button = Button title: "Save";
[button setEnabled: true];
[button click];
```

Keyword labels are part of the message name, so APIs can read like sentences:

```objective-oxide
[peers peerRequestFinished: "/sync" status: 200];
```

## Current Bootstrap Status

The current command engine is bootstrap machinery. It can parse, typecheck, run,
emit bytecode, execute bytecode through the VM path, and run the checked-in
harnesses. The native backend and self-hosted compiler are still under active
development.

Useful commands:

```sh
./bin/oox parse examples/messaging.oox
./bin/oox typecheck
./bin/oox run examples/results.oox
./bin/oox bytecode examples/hello.oox
./bin/oox vm examples/hello.oox
./bin/oox test
```

## Design Principles

- Message sends should stay readable and explicit.
- Ownership and borrowing should be visible at API boundaries.
- Protocols should describe behavior without forcing inheritance.
- Runtime services should look like ordinary typed APIs.
- Current docs should distinguish implemented behavior from future direction.
