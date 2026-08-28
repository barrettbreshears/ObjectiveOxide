# Production Readiness

Created by Barrett Breshears.

This file tracks the path from working prototype to production-ready Objective
Oxide.

## Status

Verified current status: prototype with working package commands, app server, model
registry, media APIs, harnesses, first IR artifacts, bytecode artifacts, a VM
command path, package symbol indexes, type-name validation, protocol conformance
checking, and basic body type checking with argument validation, move-after-use
checks for calls, bindings, assignments, and returns, plus same-call borrow
conflict checks.
Developer tooling now includes project scaffolding, editor metadata output, and
a newline JSON editor protocol loop with full-document and range-based sync,
diagnostics,
formatting, document symbols, workspace symbols, definition, hover, and
completion, plus workspace diagnostics, semantic tokens, typed hover details,
and completion ranking.
Package typecheck diagnostics now include file, line, column, and compiler
stage for parse failures and common typecheck symbol failures. Package
typecheck also validates duplicate core symbols across library and compiler
sources and checks those sources as one linked graph without their independent
entry points.
Package manifests can now declare library, compiler, application, and example
source roles, with linked source sets remaining explicit boundaries.
Source files can declare relative imports, which the package checker resolves
inside declared package and linked-set boundaries with cycle rejection.
The `bytecode`, `run`, and `vm` commands resolve the same import graph for a
single entry-point program.
The package server applies the declared source list as an import boundary before
it starts, so a served application cannot load undeclared local source files.
Runtime diagnostics now include Objective Oxide call stack frames for command
failures and route handler failures.
Server and media hardening now includes fixed request body limits, socket read
and write deadlines, upload payload limits, data URL MIME validation, and
media-directory confinement for file responses. HTTP request framing rejects
ambiguous length headers and unsupported transfer encodings, while responses
include default browser security headers.
The server also applies a bounded per-client fixed-window request budget before
reading a request and returns `429` when the configured budget is exhausted.
Package profiles now load plain settings and environment-backed secret
references, including request limits, media limits, and local model endpoints.

Production status: not ready yet. The checks below document verified prototype
behavior and release-preparation coverage; they are not a production approval.

## Supported Deployment Today

Objective Oxide can currently run a bootstrap-backed internal application or
prototype API on macOS or Linux. The deployment uses the installed `oox`
launcher and the checked bootstrap runtime. It is appropriate for development,
internal tools, and isolated staging work where the operator owns the host,
network boundary, database, and secrets.

Before starting a server, use a production profile with environment-backed
secrets and review its security audit:

```sh
./bin/oox security-audit
./bin/oox install
./build/install/objective-oxide-0.1.0-beta.1/bin/oox serve
```

Place TLS termination, firewall policy, backups, monitoring, and database
access controls outside the application process. Do not process raw card data
or describe a customer-facing deployment as approved until every item in
External Production Evidence has passed in isolated staging.

The current server relies on the Rust bootstrap runtime. The self-hosted
Objective Oxide compiler artifact is still required before a zero-Rust
deployment claim is valid.

## Next Focus

1. Expand and validate the commerce application surface. The repository now
   includes a checked webhook application with sessions, CSRF controls,
   migrations, hosted checkout, payment finalization, audit logging, and a
   route-level signed-delivery, replay, and invalid-CSRF checkout test. SQLite
   inventory reservation races are covered with concurrent competing orders.
   SQLite backup and restore are implemented and verified against a mutation
   after snapshot.
   Catalog, session-owned order, cart mutation, and cart-to-order preparation
   routes are exercised against SQLite. Checkout preparation snapshots active
   catalog pricing, reserves stock, closes the cart once, and rolls back when
   stock is unavailable. A deployment-level storefront suite still needs
   coverage.
2. Finish live payment-provider verification: hosted checkout redirects, signed
   webhook verification, idempotency, audit events, and the HTTPS checkout
   request boundary are implemented. A real provider test account and webhook
   delivery verification remain required. Objective Oxide must not accept raw
   card data.
3. Finish the AI runtime surface: remote tool routing and executor-native
   progress streaming for long image jobs.
4. Expand the multi-server runtime: richer message routing policies and
   persistent peer state.
5. Add developer tools: expand workspace diagnostic summaries and richer
   type-aware completions.
6. Harden release delivery: install packaging polish and release audit
   expansion.

## External Production Evidence

Local tests and release audits prove repository behavior only. Production
approval requires recorded evidence from an isolated staging deployment using
the intended provider, database, secrets manager, and network boundary.

- Payment sandbox: create a checkout from a real cart, verify the provider
  redirect origin, deliver a signed paid webhook once and again, confirm one
  payment event, one inventory consumption, and one audit event. Repeat for a
  signed refund event.
- PostgreSQL: apply the commerce migration, run cart mutation and checkout
  preparation, verify insufficient-stock rollback, then run concurrent checkout
  attempts against the same inventory. Preserve the command output and final
  inventory counts.
- Recovery: stop a staging process while image and reservation-expiry work is
  active, restart it, and verify durable job state, cancellation, and expired
  reservation release behavior.
- Load: run the configured load test against the staging origin with production
  request limits, then capture latency, failure counts, and resource limits for
  `/health`, storefront routes, job polling, and authenticated monitoring.
- Operations: verify secret injection, TLS termination, database backup and
  restore runbooks, alert delivery, log retention, access review, and rollback
  procedure with the deployment owner.

These checks remain required before describing Objective Oxide as production
ready.

### Evidence Audit

Record each staging gate in an isolated evidence directory, then run:

```sh
./bin/oox staging-audit staging-evidence
```

The audit requires these files:

- `payment-sandbox.evidence`
- `postgres-commerce.evidence`
- `recovery.evidence`
- `load.evidence`
- `operations.evidence`

Each file is UTF-8 key-value text with its matching `gate` name, non-empty
`target` and `evidence`, a UTC `captured_at` timestamp in
`YYYY-MM-DDTHH:MM:SSZ` form, and `status=passed`. Record the package fingerprint
from `./bin/oox source-digest` in `package_sha256` for every file. The command
rejects evidence from another source tree, a different production gate, or an
invalid capture record. It fingerprints every input with SHA-256 and writes a
versioned report under `build/staging/`. This is an audit trail for real
deployment evidence, not a substitute for the staging tests themselves.

The local benchmark, load, and security reports also record the package
fingerprint. `release-audit` rejects a report produced from different source
files or a different `oox.pkg`, so release evidence must be regenerated after
the package changes.
The fingerprint includes every declared package source and every linked
`typecheck_set` source, test harness, and serve harness.

Release metadata, the installed command manifest, the runtime boundary, and
editor metadata carry the same fingerprint. The release audit verifies these
artifacts against the source files and manifest that are being released.
The install manifest also records SHA-256 fingerprints for its launcher and
compiler command. A modified installed binary or launcher fails release audit.

## Production Tracker

Use this section as the working checklist. A gate is ready only when its
acceptance check passes and the docs describe the supported behavior.

- Compiler and VM: in progress. Current bytecode, VM, diagnostics, and package
  build outputs, including package symbol indexes and core symbol validation,
  pass the project gate. The compiler does not yet emit complete bytecode for
  `compiler/ooxc.oox` within a two-minute bounded local check, so the
  self-compilation gate remains open.
- Type safety: in progress. Current ownership, borrow, protocol, generic
  result, and async job checks pass the project gate.
- Package system: in progress. Current package profiles, model dependencies,
  harnesses, build targets, and release output pass the project gate.
- Standard library: in progress. Current HTTP, media, JSON, streams, jobs,
  cluster, security, devtools, SQLite, and PostgreSQL APIs pass the project
  gate.
- Runtime stability: in progress. Current structured logs, request limits,
  socket deadlines,
  controlled errors, durable jobs, recovery, timestamp-based retention, bounded
  job listing, job summary, durable worker-state refresh for job polling, and
  event streaming pass the project gate.
- AI runtime: in progress. Current text, vision, embedding, ONNX image status,
  model discovery, model hydration, tools, async text jobs, async embedding
  jobs, async image jobs, generated media files, and served image URLs pass the
  project gate.
- Multi-server system: in progress. Current persistent service discovery, peer
  registry inspection, cached peer health, routing policies, retries, peer
  delegates, and distributed job notifications pass the project gate.
- Developer experience: in progress. Current project templates, formatter,
  typecheck, docs, editor metadata, editor protocol diagnostics, formatting,
  document symbols, workspace symbols, definition, hover, completion, tests,
  workspace diagnostics, semantic tokens, typed hover details, completion
  ranking, package symbol indexes, examples, benchmark, and release commands
  pass the project gate.
- Production hardening: in progress. Current security controls, media controls,
  load tests, benchmark reports, release metadata, install script, and
  versioned runtime boundary pass the project gate. Security audit automation
  and install manifest generation have started. Release audit expansion now
  includes bundle consistency checks, editor metadata, install metadata, and
  package symbol index validation.
- Server platforms: in progress. Linux and macOS are declared supported server
  targets. The automated release-bootstrap build and package verification matrix
  must remain green on both targets before a portable release can be approved.

## Gate 1: Compiler And VM

- Bytecode instruction format: started for the current AST surface.
- Bytecode VM command: executes generated bytecode directly for functions,
  parameters, primitives, local bindings, calls, result construction and
  extraction, `try` propagation, branches, returns, class construction, field
  access and mutation, defaults, message dispatch, `String.concat`, and
  numeric parse and validation intrinsics, plus local JSON construction,
  mutation, parsing, typed reads, and encoding. Host-runtime and asynchronous
  instructions remain to be implemented. Direct bytecode execution also has a
  bounded call depth to reject unbounded recursion before process stack
  exhaustion and a process-wide instruction budget to reject CPU-bound loops.
- Bytecode execution parity checks: started with `hello` and typed result
  propagation.
- Diagnostics with file, line, column, and stage: started for package
  typecheck, parse failures, unknown function calls, and unknown bindings.
- Package-wide core symbol validation: started for library and compiler
  sources.
- Compiler stages owned by Objective Oxide source.
- Package symbol index: started with build, release, and compiler entrypoint
  visibility.

Acceptance check:

```sh
./bin/oox bytecode examples/hello.oox
./bin/oox vm examples/hello.oox
./bin/oox build
./bin/oox test
```

## Gate 2: Type Safety

- Unknown type rejection: done for current source files.
- Protocol conformance checking: done for declared class conformances, required
  messages, selector shape, and protocol parameter types.
- Function call checking: done for current single-file source checks.
- Constructor arity checking: done for current class initializers.
- Field access checking: done for current class fields.
- Message send checking: done for current class and host runtime message
  surfaces.
- Return type checking: done for direct return expressions.
- Argument type checking: done for functions, constructors, static host calls,
  and message sends.
- Linked source type checking: done through `typecheck-set`, manifest
  `typecheck_set`, and harness `check typecheck`.
- Core package graph type checking: started for declared library and compiler
  sources, with explicit source roles and linked-set boundaries.
- Source-level import checking: started with relative paths, declared-boundary
  enforcement for both entry points and imports, and import-cycle rejection.
- Imported graph execution: started for bytecode output and VM execution with
  a single retained entry point.
- Protocol conformance checking.
- Ownership and move checking: started with local move-after-use detection for
  by-value calls, `let` bindings, assignments, field assignments, and returns,
  plus rejection of borrowed values escaping through returns, fields, or owning
  parameters.
- Immutable and mutable borrow checking: started with same-call conflict
  detection.
- Result and error flow checking: started with `Result<T, E>` syntax,
  recursive generic validation, runtime `Result.ok` and `Result.err` values,
  typed branch extraction, `let value = try result;` propagation, and result
  return type enforcement.
- Async job type checking: started with `Job<T>` syntax, typed `result`, and
  typed `finish:` and `onComplete:` message checking.
- Conditional ownership checking: started with conservative branch merging.
  A value moved or borrowed in either branch retains that state after the
  conditional. Complete lifetime analysis across loops, closures, and
  asynchronous boundaries remains required.
- Cross-job sendability checking: started. `Job<T>` accepts only built-in
  transfer-safe result types: primitives, JSON, and nested `Result` values.
  Project-defined protocol bounds and structured peer payload types remain
  required.
- Safety and performance contract: documented in
  [Safety And Performance](safety-and-performance.md).

Acceptance check:

```sh
./bin/oox typecheck
./bin/oox test
```

## Gate 3: AI Runtime

- Text model dependency resolution.
- Vision model dependency resolution.
- ONNX image generation through the app-owned local executor, with a verified
  CPU smoke generation path and no separate image server.
- Embeddings: started with `EmbeddingModel.available`,
  `EmbeddingModel.status`, `EmbeddingModel.require`, and `[model embed:]`.
- Tool calls: started with local function-backed tools, allowlisted remote tool
  registration, tool listing, named lookup, and invocation.
- Model fetching and cache: started with local dependency fetches, optional
  SHA-256 model pins, and local resolution caching.
- Startup model hydration: started with `model.fetch_on_startup` for selected
  package models.
- Durable job registry: started with persisted status, result, created time,
  updated time, and cancellation lookup by job id.
- Off-request image jobs: started with `ImageModel.enqueue:` workers and
  `Job.await(id)`.
- Off-request text jobs: started with `LocalModel.completeJob:`.
- Off-request embedding jobs: started with `EmbeddingModel.embedJob:`.
- Generated image media output: started with durable `media/generated/` files
  and served `/media/generated/...` URLs in image results.
- Queue limits and recovery: started with atomic cross-process
  `jobs.max_active` admission and `jobs.recover_on_startup`.
- Image-worker deadline: started with `jobs.image_timeout_ms`, which stops a
  stalled ONNX worker and records a failed terminal job.
- Image-worker cancellation: started with `Job.cancel(id)`, which preserves
  cancellation and stops an active local ONNX executor.
- Worker job progress: started with persisted progress and stage lookup.
- Job status API: started with `GET /jobs/<id>` and `Job.json(id)` for SPA and
  peer-server polling.
- Job listing API: started with `GET /jobs`, `GET /jobs/summary`,
  `GET /jobs?status=...`, `Job.list()`, `Job.summary()`,
  `Job.listStatus(status)`, most-recently-updated ordering, and bounded list
  limits.
- Job event streaming: started with `GET /jobs/<id>/events` newline-delimited
  JSON progress snapshots, complete-snapshot heartbeats, disconnect handling, and package
  timeout settings.
- ONNX executor progress: started with progress snapshots from the local image
  executor mirrored into persisted jobs.
- Job registry retention: started with timestamp-based startup cleanup for old
  terminal job files and stale progress files.
- Job progress delegates: started with image generation job delegates for
  started, progress, and finished notifications.
- Runtime model swapping.

Acceptance check:

```sh
./bin/oox doctor
./bin/oox serve
```

## Gate 4: Server And Media Hardening

- Upload limits: done for HTTP request bodies and decoded media payloads.
- Socket deadlines: done for request reads and response writes, with package
  profile controls and release-audit limits.
- Request rate limiting: done with `server.rate_limit_requests`,
  `server.rate_limit_window_ms`, and a bounded client-bucket store.
- Request framing: done for duplicate length validation, transfer-encoding
  rejection, and bounded header size.
- Response headers: done for MIME sniffing, frame embedding, referrer, and
  cross-origin resource controls, a constrained content security policy, and
  disabled browser permissions for camera, microphone, geolocation, payment,
  and USB access.
- Outbound application HTTP: done with a fail-closed `network.allowed_hosts`
  policy. `Http.post` accepts only exact configured `host:port` entries and
  rejects schemes, credentials, paths, unlisted targets, malformed paths, and
  oversized bodies before opening a socket.
- Model and peer HTTP: started with exact host-port validation, 15-second read
  and write deadlines, and bounded eight-megabyte request and response bodies.
- Media validation: started with base64 data URL and MIME allowlist checks.
- Static media serving controls: started by confining `Response.file` to
  `media/`.
- Structured logs: started with per-request JSON logs containing the method,
  path without query data, response status, and response bytes. Request bodies,
  query values, and credentials are not logged by this boundary.
- Metrics: started with low-cardinality Prometheus-compatible `GET /metrics`
  request, status-class, byte, uptime, and active-job gauges. Metrics and peer
  diagnostics require the environment-backed `OOX_SERVER_ADMIN_TOKEN` through
  `X-Oox-Admin-Token`; without it those built-in routes are unavailable.
- Health checks: done for built-in `GET /health` fallback on served apps.
- Error boundaries: started with controlled JSON responses for malformed
  request lines, oversized request bodies, and route handler failures. Internal
  route errors use a fixed public message and do not expose implementation
  details to clients.
- Crash recovery.
- Secrets and profile configuration: started with package `profile`, `set`,
  `active_profile`, and environment-backed `secret` directives.

Acceptance check:

```sh
./bin/oox doctor
./bin/oox serve
./bin/oox test
```

## Gate 5: Multi-Server Runtime

- Service discovery: started with persisted `Service.advertise`,
  `Service.discover`, `Service.peers`, `Service.registry()`, `GET /peers`,
  and `GET /peers/health`, with validated service names and exact peer
  `host:port` addresses.
- Peer delegates: started.
- Health checks: started with `[peer health]`, `Service.check(name)`, persisted
  health cache fields, and a 30-second configurable freshness lease before a
  healthy routing policy can select a peer.
- Routing policies: started with `Service.route("first-healthy")` and
  `Service.route("first")`, plus healthy-peer `Service.route("round-robin")`.
- Retry policy: started with `[peer send:body:retries:]`.
- Message routing: started with direct peer sends.
- Distributed job notifications: started with peer job routing delegates for
  accepted, completed, and failed outcomes.

Acceptance check:

```sh
./bin/oox test
```

## Gate 6: Developer Experience

- Formatter: started with package-aware `./bin/oox fmt` and `./bin/oox fmt --check`.
- Better diagnostics: started with package file, line, column, and stage
  reporting.
- Stack traces: started with runtime call chains for command failures and route
  handler failures.
- Docs generator.
- Test runner expansion.
- Language server foundation: started with `./bin/oox lsp-info` and
  `./bin/oox lsp --stdio`, including full-document and range-based sync,
  diagnostics,
  formatting, document symbols, workspace symbols, definition, hover, and
  completion, workspace diagnostics, semantic tokens, typed hover details, and
  completion ranking.
- Project templates: started with `./bin/oox new`.

Acceptance check:

```sh
./bin/oox lsp-info
./bin/oox lsp --stdio
./bin/oox docs
./bin/oox test
```

## Gate 7: Release Hardening

- Benchmark suite: started with `./bin/oox bench` and release-attached CSV
  reports for lex, parse, typecheck, and bytecode timings.
- Load tests: started with `./bin/oox load-test`, package-configured target,
  request paths, request counts, and CSV timing report.
- Release artifacts: started with package release manifest, benchmark report,
  load-test report reference, security report reference, install manifest
  reference, and runtime boundary reference.
- Install script: started with `scripts/install-oox.sh` and `./bin/oox install`.
- Install manifest: started with installed command, launcher, package identity,
  runtime boundary, and release report paths in each install image.
- Versioned runtime boundary: started with package and command version metadata
  in `build/runtime-boundary/`.
- Security review checklist: started with `./bin/oox security-audit`, release
  gating, required limit checks, secret reference checks, media/request limit
  consistency, supported model dependency checks, and report output in
  `build/security/`.
- Release audit: started with `./bin/oox release-audit`, manifest field
  checks, report existence checks, zero-failure load report checks, security
  report checks, install manifest checks, runtime boundary checks, and editor
  metadata checks.

Acceptance check:

```sh
./bin/oox bench
./bin/oox load-test
./bin/oox security-audit
./bin/oox install
./bin/oox release
./bin/oox release-audit
```
