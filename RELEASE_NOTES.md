# Objective Oxide 0.1.0-beta.1

Created by Barrett Breshears.

## Beta Scope

This release is an early, bootstrap-backed beta of Objective Oxide. It exposes
the language source, package format, standard library contracts, compiler
entrypoint, server APIs, database APIs, jobs, media handling, model registry,
and development tooling for prototypes and isolated internal deployments.

## Compiler Status

The compiler remains under active development.

- `compiler/ooxc.oox` owns the language-level compiler entrypoint, lexical
  kernel, declaration scanning, initial lowering, diagnostics, and executable
  bytecode emission for the supported subset.
- `vm-bootstrap` executes the Objective Oxide source compiler to emit bytecode
  for a supported program, then executes that bytecode in the bootstrap VM.
  The VM carries compiler configuration and file access required by that path.
- The compiler can emit and execute its own complete bytecode artifact through
  `./bin/oox vm-bootstrap compiler/ooxc.oox`.
- The Rust bootstrap runtime is still required to execute the complete package.
- Full zero-Rust self-hosting is not complete: the launcher and bytecode VM
  remain Rust bootstrap components.

## What Is Ready For Beta Use

- Objective-C-style message sends, classes, protocols, fields, initializers,
  functions, typed results, ownership and borrow checks.
- HTTP applications, JSON, SQLite and PostgreSQL interfaces, durable jobs,
  media uploads and serving, model registries, local model harnesses, and
  server-side delegates.
- Package commands for formatting, typechecking, testing, building, security
  auditing, installation, and release evidence generation.
- macOS and Linux bootstrap-backed server targets.

## Important Limits

- This is not a zero-Rust release.
- This is not approved for customer-facing production, payments, or sensitive
  data without the staging evidence listed in `docs/production-readiness.md`.
- ONNX image generation requires installed model files and an available local
  executor. A configured model directory alone does not provide image output.
- Production deployments require externally managed TLS, secrets, database
  backups, monitoring, access control, and rollback procedures.

## Verification Snapshot

Before publishing the beta, run:

```sh
./bin/oox fmt --check
./bin/oox typecheck
./bin/oox test
./bin/oox security-audit
./bin/oox install
```

The release audit must be run only after all generated release evidence matches
the current package fingerprint.
