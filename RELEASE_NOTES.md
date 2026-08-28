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
- `vm-bootstrap` validates supported bytecode programs through the Objective
  Oxide compiler and the bootstrap VM.
- The Rust bootstrap runtime is still required to execute the complete package.
- Full self-hosting, where `compiler/ooxc.oox` emits and executes its own
  complete compiler artifact, is not complete.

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
