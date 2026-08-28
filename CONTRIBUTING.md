# Contributing

Objective Oxide is early-stage language work. The project is public so the
design, implementation, examples, and tests can improve in the open.

## Development Setup

Install Rust, then build the temporary bootstrap engine:

```sh
cd bootstrap/engine
cargo build --locked --release
```

From the repository root, run the project checks:

```sh
./bin/oox fmt --check
./bin/oox doctor
./bin/oox typecheck
./bin/oox test
```

The ONNX image backend is optional for most language development. Model files
are not committed to the repository; see `models/README.md` and
`docs/onnx-image-backend.md` when working on image-generation paths.

## Pull Requests

- Keep changes focused on one language feature, runtime behavior, or doc topic.
- Add or update `.oox` fixtures and `.ooxh` harnesses when changing compiler
  behavior.
- Include docs updates for user-facing language or package changes.
- Do not commit generated output, local virtual environments, model weights, or
  media uploads.

## Code Style

Use the repository commands instead of formatting files by hand:

```sh
./bin/oox fmt --check
```

Rust bootstrap code should remain implementation machinery for the current
interpreter/compiler path. Language-facing APIs belong in `.oox`, `.ooxh`, and
the design docs.
