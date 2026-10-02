# Production Readiness

The bounded language-owned JSON syntax parser is implemented and packaged.
It validates structural grammar without native JSON parsing, including nesting,
number syntax, Unicode strings, aggregate item counts, and recovery. Its driver
is compiled by the executable `.oox` compiler and exercised in the scalar child
runtime. Child `Json.parse` integration and typed numeric/heap representation
remain open gates; this does not remove the Rust bootstrap.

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

Compiler call/message delimiter scans now stop at EOF with first-error
diagnostics. Regression coverage checks nested suffix preservation, 300 levels
of delimiters, and recovery on a valid compilation in source execution and the
emitted compiler artifact. This closes a malformed-token loop, not the remaining
compiler/runtime migration or deployment gates.

The language-owned runtime now supports JSON objects alongside arrays, including
typed field mutation/access, sorted encoding, detached object getter snapshots,
and a shared JSON allocation ceiling. General parsing, total memory accounting,
and native text/metadata utilities remain migration work; this is not a zero-Rust
runtime or a production deployment approval. JSON string quoting/decoding is
now language-owned, including surrogate validation and bounded failure recovery;
general JSON parsing is still open. Native Unicode conversion/metadata helpers
remain migration work. Ordinary source objects now share field state across
nested calls, aliases, function arguments, stored fields, and delegate callbacks;
focused regressions check identity, failure visibility, and bytecode parity.
The executable compiler now lowers local `self` assignments rather than silently
dropping them. A declared example checks initializer and method rebinding with
identifier, message, constructor, and function values across source, native
bytecode, executable compiler output, and the language-owned interpreter.
Direct/chained field reads now lower in those same four paths, including field
receivers and constructor/call arguments. Borrowed scalar copies are accepted
without allowing borrowed owning fields to escape. Direct/chained writes now
lower through the existing field opcode, with four-path regressions for shared
aliases, constructor/function/message values, nested `self` fields, and
RHS-before-target evaluation. Source target resolution matches bytecode behavior.
Bare zero-argument constructors now have a declared parity regression covering
default fields, empty initializers, returns, and class-named local/parameter
precedence. Native initializer arity checks reject missing and extra arguments.
Selector-boundary regressions cover exact overload selection, prefix-sharing
names, and native cursor/buffer calls. Source dispatch now distinguishes argument
presence and validates delegate arity. Executable-compiler lookup no longer
accepts arbitrary selector prefixes, but receiver-scoped message typing remains
an open gate.
Executable-compiler missing-field/type diagnostics remain a separate hardening
gate; runtime field checks do not replace complete compiler validation.
Reference-cycle collection and total memory accounting remain open runtime
gates, as do the broader zero-Rust and deployment requirements.
The language-owned runtime now bounds retained operand-stack values and encoded
characters across active/suspended frames, with pre-insertion checks, pop/return
reclamation, and failure recovery tests. This does not bound serialized
frame copies, intermediate strings, or total allocation.
Local tables now replace stale binding records, with shared binding/encoded-
character ceilings covering suspended frames, parameters, and implicit `self`.
Regression tests verify loop storage stays bounded, rejected replacements leave
old values intact, and returns/re-execution release accounting. These are logical
storage controls, not a total physical-memory guarantee.
Source harness checks now load standalone import graphs through the shared CLI
loader, with dependency deduplication, library-entrypoint filtering, and import
error diagnostics. Declared stack/local conformance checks exercise imported
drivers through source and executable-compiler paths. Package-boundary loading
retains its separate declared-source enforcement; the loader remains native.
Standalone import input is now bounded to 128 active levels, 4096 canonical
files, 4 MiB per file, and 64 MiB combined. Reads are capped before UTF-8 decoding
and parsing, with regular-file checks and exact-boundary/alias regressions.
These limits do not cover the separate package or language-owned compiler
collectors; parser allocations and filesystem I/O deadlines remain open.
The language-owned compiler separately bounds import graphs to 128 active
levels and 4096 distinct resolved paths, with per-invocation reset and fail-closed
dependency errors. A declared source harness and executable-compiler artifact tests cover quota
boundaries and repeated invocations. Canonical identity, pre-read byte quotas,
and replacement of host-backed file reads remain open on this compiler path.
Declaration/import name membership now uses a language-owned iterative scan
with a local cursor, avoiding record-count-dependent call depth. Source tests
exercise 4097 records under an eight-frame limit, and compiler-artifact tests
cover large-list lookup and line/exact-match boundaries. General compiler
throughput and compiler-plus-driver instruction-budget exhaustion remain open.
The language-owned scalar runtime now exposes bounded, opt-in child call traces
with active/caller function identities and zero-based instruction offsets.
Source and compiled checks cover nested failures, return/reset behavior, first
error preservation, truncation, and instruction-budget exhaustion. Existing
error/output contracts stay unchanged; source mapping and complete physical
allocation accounting remain open.
Scalar traces now consume function-level compiler debug records in `.oox`, with
duplicate/invalid-record rejection, per-run reset, and bounded metadata/path
formatting. Exact record/character boundaries and source/compiled mapping checks
are covered. Locations identify declarations, not exact failing source lines;
instruction-level source maps and host primitive removal remain open.
Compiler call-argument scans now balance message brackets for arity and ignore
nested call/message commas when locating an outer second argument. Regressions
cover valid nested execution, rejection of an invalid outer argument, and deep
iterative scans in the executable compiler artifact. Full expression/type coverage
and compiler-wide performance guarantees remain open.
Chained field arguments now count once in the `.oox` compiler, and `self` chains
are consumed fully during argument lowering. A declared, installable fixture
compares local/self Number and String chains across source/native-bytecode/
executable-compiler/scalar paths. A 300-segment artifact scan verifies bounded
call depth. Receiver-specific field/type validation remains incomplete.

The zero-Rust migration now includes an initial language-owned scalar
interpreter in `runtime/scalar-vm.oox`. Compiler-produced scalar programs run
through its own stack, local bindings, and instruction dispatch, with paired
source/compiled regressions. Its restricted profile is not a production
execution engine: collections, independent memory limits,
and compiler/site execution remain open. See [the runtime contract](scalar-runtime.md).
Language-owned object-allocation and captured-output ceilings now supplement
instruction and call-depth limits, but are not total byte-level memory accounting.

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

`./bin/oox install` now creates a runnable package payload under the install
root containing the declared `.oox` sources, harnesses, manifest, and bytecode
artifacts for every declared package source. The installed launcher enters that
payload before starting the command. `./bin/oox verify-install` executes the
installed launcher from an isolated directory and requires the bundled compiler
artifact to run `examples/hello.oox` and reproduce its own bytecode; `release`
includes that check. Declared local model assets are not copied: the current
ONNX model directory is multi-gigabyte operator-provisioned state.

The local-model application explicitly registers `.oox` operational handlers
from `examples/operational-routes.oox` for `/health` and `/jobs/summary`.
The health JSON contains `status` and `service`; job summary reports persisted
counts for all five states through `Job.summary()`. These handlers execute in
both source and compiled modes. Source route dispatch gives each request a
fresh execution budget even while the listener keeps `main()` on its stack.

The current server relies on the Rust bootstrap runtime. The self-hosted
Objective Oxide compiler artifact is still required before a zero-Rust
deployment claim is valid.

Runtime replacement work has begun with paired source/bytecode conformance
harnesses that compare captured output for initialized classes, dispatch,
scalar arithmetic, functions, strings, and conditionals. They do not remove or
replace the Rust VM; broader behavioral and resource-limit conformance remains
required before that transition. One paired failure harness also asserts the
same unavailable-tool diagnostic from source and bytecode execution.

Direct source execution and compiled bytecode execution apply instruction and
call-depth budgets. A package or harness may set smaller positive
`runtime.max_instruction_steps` and `runtime.max_call_depth` values to bound a
specific execution context. `runtime.max_execution_ms` also bounds wall-clock
execution; zero and invalid values retain the safe defaults. Compiler
invocations use a separate bounded five-minute budget so a target package's
execution limit cannot interrupt compilation.

The source evaluator charges expression and statement evaluation, while the VM
charges bytecode instructions, so they enforce the same configured boundary
without claiming identical internal step counts. The package suite verifies
bytecode loop and recursion failures, while paired conformance harnesses require
both source and bytecode execution to reject the same programs under the shared
configured limit. Source and bytecode output capture is also bounded by the
required `runtime.max_output_bytes` profile setting, which release security
audit validates before retaining program output in memory.

For a PHP-style application workflow, `./bin/oox serve path/to/app.oox` runs
the supplied `.oox` web entrypoint directly. It applies the active package
profile when an `oox.pkg` is present and otherwise uses runtime defaults, so a
standalone script can be served from its own directory. `./bin/oox serve`
continues to require a package manifest and serve its `main` entrypoint, which
remains the release deployment mode.

For the compiler-supported API subset, add `--compiled`:

```sh
./bin/oox serve path/to/app.oox --compiled --skip-model-hydration
```

That mode compiles the entrypoint with the persisted `compiler/ooxc.oox`
artifact and uses the bytecode VM for API route registration and handler
dispatch. The host retains bounded HTTP framing, rate limiting, security
headers, and socket I/O. It is a beta migration path, not a zero-Rust or
production-readiness claim.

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
3. Finish the AI runtime surface: executor-native progress streaming for long
   image jobs now reaches durable job state through stdout JSON snapshots, with
   file snapshots retained as a compatibility fallback. Text and embedding requests now use
   the bounded `model.retry_attempts` profile setting (default `2`, maximum
   `3`) for transient transport failures and `408`, `425`, `429`, or `5xx`
   provider responses; malformed and other `4xx` requests fail immediately.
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

Each `*.evidence` file is UTF-8 `key=value` data tied to the exact package
source digest. Every record requires `gate`, `status=passed`, an HTTPS
`target`, UTC `captured_at`, `evidence`, and `package_sha256`. The audit also
requires gate-specific fields so a generic approval note cannot stand in for
the scenario being approved:

- `payment-sandbox.evidence`: `provider`, `checkout_redirect_origin`,
  `paid_webhook_event_id`, `replay_status`, and `refund_event_id`.
- `postgres-commerce.evidence`: `database`, `migration_version`,
  `stock_rollback`, `concurrent_orders`, and `final_inventory`.
- `recovery.evidence`: `job_id`, `restarted_at`, `cancellation_status`, and
  `reservation_release`.
- `load.evidence`: `duration_seconds`, `requests_total`, `failures_total`,
  `p95_ms`, and `resource_report`.
- `operations.evidence`: `secrets_provider`, `tls_termination`,
  `backup_restore`, `alert_delivery`, and `rollback`.

Use real identifiers, command outputs, or immutable evidence locations as
values. The auditor records each evidence-file SHA-256 in the generated
staging report. Passing local release checks does not replace these deployment
records.

The audit requires these files:

- `payment-sandbox.evidence`
- `postgres-commerce.evidence`
- `recovery.evidence`
- `load.evidence`
- `operations.evidence`

Each file is UTF-8 key-value text with its matching `gate` name, an HTTPS
`target`, non-empty `evidence`, a UTC `captured_at` timestamp in
`YYYY-MM-DDTHH:MM:SSZ` form, and `status=passed`. Record the package fingerprint
from `./bin/oox source-digest` in `package_sha256` for every declared package
file and the versioned host-ABI manifest. The command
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
The runtime boundary also fingerprints the versioned native host-ABI inventory
at `runtime/host-abi-v1.manifest`; release audit rejects a missing, altered, or
structurally incomplete inventory. Each native capability records its arguments,
results, failure modes, resource limits, supported platforms, accountable owner,
and removal phase. This records the Rust bootstrap surface and its planned
removal phases, but does not make that surface language-owned yet.
The install manifest also records SHA-256 fingerprints for its launcher and
compiler command. A modified installed binary or launcher fails release audit.

## Production Tracker

Use this section as the working checklist. A gate is ready only when its
acceptance check passes and the docs describe the supported behavior.

- Compiler and VM: in progress. Current bytecode, VM, diagnostics, and package
  build outputs, including package symbol indexes and core symbol validation,
  pass the project gate. The source compiler can emit bytecode for supported
  programs and `vm-bootstrap` executes that bytecode in the VM. The compiler
  can also compile itself to bytecode and execute that complete artifact through
  the bootstrap VM (`./bin/oox vm-bootstrap compiler/ooxc.oox`). A runtime
  regression then uses that artifact to compile and run `examples/hello.oox`.
  Replacing the Rust launcher and VM remains an open zero-Rust gate.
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
  mutation, parsing, typed reads, and encoding. The bootstrap contract also
  exposes `Config.get`, `Config.set`, `File.read`, and `File.exists` to
  generated bytecode. Host-runtime and asynchronous instructions remain to be
  implemented beyond the current configuration, filesystem, SQLite, generic
  job lifecycle, and declared text/embedding model-job slices. Direct bytecode
  execution also has a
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
./bin/oox vm compiler/ooxc.oox
./bin/oox vm-bootstrap examples/hello.oox
./bin/oox vm-bootstrap examples/vm-json.oox
./bin/oox vm-bootstrap examples/results.oox
./bin/oox vm-bootstrap examples/compile-shape.oox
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
  registration, tool listing, named lookup, and invocation. Compiler-produced
  bytecode preserves both local and remote handlers; remote dispatch validates
  `network.allowed_hosts`, sends bounded JSON input, and rejects non-success
  provider responses.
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
- Compiled text and embedding jobs: started with bytecode worker admission,
  persisted job state, background execution, registry-backed polling, and
  cancellation before provider execution.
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
