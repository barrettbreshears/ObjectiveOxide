# Objective Oxide

Objective Oxide is an experimental programming language that combines
Objective-C-style message sends with ownership, borrowing, and compile-time
safety guarantees.

```objective-oxide
let button = Button title: "Save";
[button setEnabled: true];
[button onClick: |event| {
    println("saved");
}];
```

The project is early, but the repository is intended to be useful and readable:
language design, standard library shape, examples, harnesses, bootstrap runtime,
and release checks live together so behavior can be discussed against concrete
source.

## Status

Objective Oxide is not production-ready. The current command engine is temporary
bootstrap machinery used to execute `.oox` files while the self-hosted compiler
in `compiler/ooxc.oox` is developed.

The language-facing project is:

- `stdlib/*.oox` for the standard library surface.
- `compiler/ooxc.oox` for the self-hosting compiler entrypoint.
- `examples/*.oox` for sample applications and language use.
- `fixtures/*.oox` and `harnesses/*.ooxh` for compiler/runtime checks.
- `docs/` for design, architecture, and roadmap notes.

Downloaded model weights, generated media, local virtual environments, and build
artifacts are intentionally excluded from source control.

## Goals

- Preserve readable Objective-C-style message sends for object interaction.
- Provide ownership-based memory safety without default garbage collection.
- Make ownership and borrowing visible, teachable, and enforceable.
- Support protocols, traits, value types, and reference-counted objects.
- Interoperate cleanly with C and Objective-C.
- Stand as a language with its own semantics, IR, runtime, and native backend
  path.
- Stay fast by default through static dispatch where possible, predictable
  ownership, minimal runtime overhead, and no hidden global garbage collector.

## Non-Goals

- Being source-compatible with Objective-C.
- Copying another systems language syntax wholesale.
- Hiding ownership behind dynamic runtime behavior.
- Depending on global garbage collection for ordinary programs.
- Acting as a thin wrapper, macro layer, or cosmetic transpiler.

## Quick Start

Install Rust, then build the bootstrap engine:

```sh
cd bootstrap/engine
cargo build --locked --release
cd ../..
```

Run a small Objective Oxide program:

```sh
./bin/oox run examples/hello.oox
```

Parse a file and print its AST:

```sh
./bin/oox parse examples/messaging.oox
```

Emit bytecode:

```sh
./bin/oox bytecode examples/hello.oox
```

Run through the bytecode VM path:

```sh
./bin/oox vm examples/hello.oox
```

Run the compiler entrypoint:

```sh
./bin/oox compile examples/hello.oox
```

## Validation

Run the core checks before opening a pull request:

```sh
./bin/oox fmt --check
./bin/oox doctor
./bin/oox typecheck
./bin/oox test
```

Additional package and release checks:

```sh
./bin/oox build
./bin/oox release
./bin/oox release-audit
```

The GitHub workflow builds and tests the Rust bootstrap engine on Linux and
macOS, then runs the package verification commands.

## Common Commands

```sh
./bin/oox new my-app
./bin/oox build
./bin/oox typecheck
./bin/oox typecheck-set examples/cross-file-shared.oox examples/cross-file-main.oox
./bin/oox doctor
./bin/oox docs
./bin/oox symbols
./bin/oox lsp-info
./bin/oox lsp --stdio
./bin/oox bench
./bin/oox load-test
./bin/oox security-audit
./bin/oox release-audit
./bin/oox release
./bin/oox install
./bin/oox test
./bin/oox serve
```

## Examples

- [Hello World](examples/hello.oox)
- [Messaging](examples/messaging.oox)
- [Compile Shape](examples/compile-shape.oox)
- [API Shape](examples/api.oox)
- [HTTP Server](examples/server.oox)
- [Local LLM Gateway](examples/local-llm.oox)
- [Media Uploads](examples/media.oox)
- [Delegates](examples/delegates.oox)
- [Result Types](examples/results.oox)
- [Typed Jobs](examples/typed-jobs.oox)
- [Cross File Typecheck Shared](examples/cross-file-shared.oox)
- [Cross File Typecheck Main](examples/cross-file-main.oox)
- [Commerce Redirect](examples/commerce-redirect.oox)
- [Commerce Webhook](examples/commerce-webhook.oox)

For storefront, order, payment-boundary, and production controls, see
[E-commerce Applications](docs/ecommerce.md).

## Local LLM and Image Backends

The local LLM gateway expects Ollama to be listening at `127.0.0.1:11434`:

```sh
./bin/oox run examples/local-llm.oox --harness harnesses/local-vision.ooxh
```

The checked-in vision profile uses `llava:13b`, and fast-text examples use
`llama3.2:latest`.

ONNX image generation uses a local model directory declared with a dependency
string:

```text
diffusion://onnx/models/sdxl
```

Model weights are not committed. See [Objective Oxide Models](models/README.md)
and [ONNX Image Backend](docs/onnx-image-backend.md) for setup details.

## Documentation

- [Language Guide](docs/language/index.md)
- [Syntax](docs/language/syntax.md)
- [Types And Ownership](docs/language/types-and-ownership.md)
- [Examples Guide](docs/language/examples.md)
- [Language Design](docs/language-design.md)
- [Architecture](docs/architecture.md)
- [Async Jobs](docs/async-jobs.md)
- [Harnesses](docs/harnesses.md)
- [Delegates And Protocols](docs/delegates.md)
- [Cluster Runtime](docs/cluster-runtime.md)
- [Package System](docs/package-system.md)
- [Local LLM Integration](docs/local-llms.md)
- [Media](docs/media.md)
- [ONNX Image Backend](docs/onnx-image-backend.md)
- [Developer Tools](docs/developer-tools.md)
- [Self Hosting](docs/self-hosting.md)
- [Token Buffer](docs/token-buffer.md)
- [Production Readiness](docs/production-readiness.md)
- [Server Platforms](docs/server-platforms.md)
- [Safety And Performance](docs/safety-and-performance.md)
- [Roadmap](docs/roadmap.md)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for local setup, validation, and pull
request expectations.

Security notes are in [SECURITY.md](SECURITY.md).

## License

Objective Oxide is available under the [MIT License](LICENSE).
