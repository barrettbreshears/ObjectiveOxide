# Zero-Rust Migration Plan

Created by Barrett Breshears.

## Goal

Ship Objective Oxide as a self-hosted executable whose compiler, application
runtime, HTTP server, standard library, and package execution are implemented
in Objective Oxide. Native code may remain only where an operating system ABI
requires it, and must be a replaceable, documented bootstrap rather than the
language runtime.

This is separate from the beta goal. The beta may be used to build and serve
sites on macOS and Linux while this plan is in progress. It must not be called
zero-Rust or production-ready until the completion criteria below are met.

## Current Boundary

The compiler entrypoint and its executable bytecode artifact are `.oox`.
Compiled web applications own route registration and route-handler execution.
Rust still owns these responsibilities:

- process startup and command dispatch;
- the bytecode VM and object representation;
- TCP listening, HTTP parsing, response framing, and request concurrency;
- filesystem, environment, clock, random, database, and model host bridges;
- package installation, artifact verification, and release metadata.

The migration must reduce that boundary in dependency order. Rewriting native
code without first defining language-level runtime contracts only moves hidden
behavior and makes the result harder to verify.

## Principles

- Keep the beta runnable after every milestone.
- Replace contracts before implementations: specify the `.oox` interface,
  provide a conformance suite, then move the implementation.
- Preserve security limits during migration. A replacement cannot silently
  relax request budgets, path confinement, deadlines, header rules, or package
  boundaries.
- Require Linux and macOS evidence for every executable/runtime milestone.
- Prefer one supported execution path at a time. A compatibility adapter may
  be temporary, but it needs an owner and removal gate.
- Treat performance and operational behavior as compatibility requirements,
  not post-migration polish.

## Phase 0: Freeze the Bootstrap ABI

**Purpose:** Make the remaining Rust surface measurable and prevent it growing
while the compiler and runtime migrate.

Deliverables:

- A versioned host-ABI manifest naming every native capability exposed to
  `.oox`, its arguments, results, failure modes, limits, and platform support.
- Contract tests that run the same capability cases through source execution
  and compiled bytecode execution.
- Runtime-boundary release metadata generated from the manifest rather than
  free-form documentation.
- A removal owner and target phase for every Rust host entrypoint.

Exit criteria:

- No new Rust-exposed capability is accepted without an ABI entry and tests.
- `release-audit` verifies the ABI manifest fingerprint.
- The remaining native boundary can be listed by a checked command.

Current Phase 0 inventory: [`runtime/host-abi-v1.manifest`](../runtime/host-abi-v1.manifest).
It is fingerprinted into the generated runtime-boundary artifact, and release
audit rejects an altered, missing, or structurally incomplete inventory.
Every declared capability records its arguments, results, failure modes,
resource limits, supported platforms, accountable owner, removal phase, and a
package-confined contract harness. The manifest validator rejects a missing,
unsafe, or nonexistent harness path. Run `./bin/oox host-abi` to inspect the
checked contract.

## Phase 1: Compiler and Deterministic Artifact

**Purpose:** Make `.oox` own the compiler completely before it owns a native
executable.

Deliverables:

- Expand `compiler/ooxc.oox` from its current supported subset to the language
  required by the standard library and server runtime.
- Define a versioned bytecode/module format, including imports, constants,
  debug locations, capability requirements, and deterministic serialization.
- Make the compiler artifact reproduce itself and compile a multi-module site
  without invoking a Rust compiler path.
- Move package source resolution and compilation planning into the compiler
  artifact; keep package extraction as a temporary host adapter only.

Exit criteria:

- A clean Linux and macOS checkout produces byte-identical compiler and sample
  application artifacts from the same inputs.
- The artifact compiles itself plus the standard library and a representative
  web application.
- Compiler diagnostics retain source locations across imported modules.

Current progress: oox-bytecode 1 provides a validated module identity,
deterministic resolved-import metadata, and compiler-derived capability
requirements for compiler-produced artifacts. Deployments can set
`runtime.allowed_capabilities` to a comma-separated allowlist; artifacts that
request anything else fail before execution. String, number, and Boolean
literals emitted through the compiler lowering path are serialized as ordered
module constants and loaded with `load_const`, which the VM validates before
execution. The compiler records each emitted top-level function's resolved
source path and declaration line; the VM includes that location in failures when
`runtime.debug_locations=true`. Instruction-level locations remain open Phase
1 format work. Bytecode execution defaults to a bounded instruction budget;
deployments can set smaller positive `runtime.max_instruction_steps` and
`runtime.max_call_depth` limits for individual execution contexts. The
compiler-artifact harnesses cover a compiled loop and recursion under a
three-step deployment limit and assert the resulting budget diagnostics.
Source and bytecode execution also apply a shared output-capture budget:
`runtime.max_output_bytes` bounds accumulated program output before it is
retained or printed.
The compiler's `TokenBuffer` uses a shared 8 MiB aggregate token budget in
both runtimes, including separators materialized by `join()`.
`compiler-bootstrap-vm-import-debug-location` also proves that a bytecode
failure raised by an imported function reports that imported declaration before
the importing caller frame.

The normal `oox bytecode <source>` command now invokes the persisted compiler
artifact after the initial `oox build` seed. Rust continues to own the bytecode
VM that runs that artifact, but normal bytecode emission no longer needs the
Rust source interpreter. The normal `oox compile <source>` report path uses the
same artifact. `oox verify-compiler-artifact` recompiles the compiler and every
declared package source through that persisted artifact, requiring exact matches
with the build outputs before release proceeds.

Package planning now runs an iterative `.oox` cursor scan for `source`,
`library`, `compiler`, `example`, and `application` directives. It accepts
indented directives, tabs, quoted or unquoted paths, and preserves the first
occurrence of each source in declaration order. Non-source directives do not
enter the compilation plan. The compiler-artifact regression compares source
and compiled planning for a manifest with more than 1,000 lines, including
the `source` form emitted by project creation. Native manifest validation and
package extraction remain migration work.

Build summaries under `build/oox-ir/` now use `oox-artifact-summary 1`: the
source identity followed by the exact bytecode emitted by the persisted `.oox`
compiler. The former isolated Rust compilation used only to generate these
reports has been removed; imported modules therefore share the executable
compiler's resolution path. Native typechecking remains a release validation
gate and the initial compiler seed still uses the bootstrap.
Benchmark typechecking uses the declared import graph, while its `bytecode_us`
column measures persisted `.oox` compiler emission instead of a second isolated
Rust bytecode compiler. Lexing and parsing columns still measure the bootstrap
frontend and must not be presented as fully migrated compiler benchmarks.

The scalar runtime implementation exposed two additional Phase 1 gaps that are
now covered: local reassignment emits a `store_local` instead of being silently
discarded, and argument validation skips balanced nested call/message tokens
before advancing to the next outer parameter. The nested-argument harness
checks a decrementing local loop, nested static calls, and the formatter's
implicit `value` message-parameter syntax.
Function return-type and parameter-type lookup, plus conditional validation,
now scan token cursors iteratively. The larger branch-capable runtime is a
regression input for both source compiler execution and compiler-artifact
execution without increasing their call-depth allowances.

## Phase 2: Objective Oxide Runtime Core

Child decimal formatting now uses fixed negative powers, preserving the signed
integer minimum while removing repeated power construction. A differential
regression compares 47 values with the previous algorithm, enforces identical
output, and checks at least a threefold parent instruction reduction. The JSON
parser also avoids numeric formatting in whitespace checks. Its host-seeded
comparison no longer overrides the normal 30-second execution deadline; broader
performance acceptance and zero-Rust completion remain open.

Structural JSON parsing now has a language-owned implementation in
`runtime/json-syntax-parser.oox`. It validates the full JSON grammar with bounded
input scalars, aggregate member/element counts, and container depth, and compacts
text using the existing language-owned string codec. Source/native-bytecode
corpus tests and executable-compiler-produced scalar child execution cover valid
syntax, failures, recovery, and limits. Numeric lexemes, duplicate keys, and
member order are preserved. This is parser ownership, not completion of child
`Json.parse`: typed heap materialization, numeric policy, and allocation rollback
are still required. Multi-parameter initializer scanning now recognizes the
comma-separated declarations emitted by formatting, exercised by this parser's
three-limit constructor.
Import flattening also omits top-level dependency `main` functions, preserving
only the entry source's `main`. The child runtime validates bounded informational
import records without loading files; its duplicate-function rejection remains
intact. This removes two blockers discovered by parser child execution without
introducing a new filesystem host operation.

**Purpose:** Replace the Rust VM with a runtime implemented in `.oox` and
executed by the compiler-produced artifact model.

Deliverables:

- Specify language-level value layout, dispatch, collections, strings, errors,
  stack traces, modules, task scheduling, and memory/resource ownership.
- Implement the runtime core and standard library in `.oox`.
- Build a differential conformance suite comparing the existing VM and the new
  runtime for supported programs, failures, and resource limits.
- Establish bounded execution controls: instruction/time budgets, recursion,
  allocation, file handles, and cancellation.

The first language-owned interpreter now lives in `runtime/scalar-vm.oox`.
It executes a scalar function bytecode profile with typed values,
constants, stack operations, locals, arithmetic/string calls, captured output,
and a child instruction budget. Its `.oox` program counter now handles labels,
unconditional branches, Bool conditional branches, and compiled `while`/`if`
programs. Duplicate/empty labels and unresolved targets are rejected before
execution; backward jumps remain instruction-budgeted. Unsupported calls and instructions fail
without handing the child module to Rust execution. The runtime artifact still
runs on the bootstrap VM and uses native primitive providers. This starts the
replacement implementation; it does not yet execute the compiler or a site.
The runtime also owns explicit function frames, argument binding, return values,
caller restoration, and a configurable child call-depth ceiling. Its function
and branch state is isolated per invocation, while the instruction budget is
shared across frames. Compiler-produced nested/recursive scalar programs are
compared against the existing VM. Class declarations, scalar field defaults,
identity-bearing object allocation, initialization, field mutation, and selector
dispatch are now handled by the same `.oox` heap/frame implementation. Constructor
results survive nested calls; aliases share mutations while instances remain
isolated. Providers, collections, total allocation accounting, and compiler/site
execution remain open gates.

The runtime now bounds owned object allocations and captured output independently
of instruction/call-depth limits. Defaults are 1024 objects and 65536 Unicode
scalar values of output (including newlines), with configurable positive
ceilings. Checks occur before heap insertion/output append, are shared across
child frames, and reset between executions. Module/field/intermediate-string
byte accounting and a total allocation budget are still required; these bounded
counts do not establish untrusted-program safety.
Operand stacks now have `.oox`-owned value and encoded-character budgets, shared
across active and suspended frames. Checks precede insertion, pops and returns
release accounting, and subsequent executions reset it. Defaults are 1024 values
and 262144 encoded Unicode scalars including separators. A declared driver and
source/artifact tests cover boundaries, suspended stacks, discarded callee
values, failure recovery, Unicode counting, and configuration. Serialized frame
copies and byte-level allocation accounting remain open.
Local tables now replace bindings by key, eliminating retained assignment
history in loops. `.oox`-owned binding/encoded-character budgets are shared
across active and suspended frames and include parameters and implicit `self`.
Checks precede table replacement, smaller replacements reclaim capacity,
returns release callee accounting, and execution resets after failures.
Declared and source/artifact regressions cover those invariants and Unicode
configuration boundaries. Physical serialized copies and total allocation
accounting remain open gates.
Source harness checks now resolve standalone imports through the shared CLI
loader. Declared stack/local driver conformance checks compare source execution
with executable-compiler bytecode, rather than relying only on hand-assembled
engine tests. Nested/diamond imports, library entrypoint filtering, missing
dependencies, cycles, and source-location errors have focused loader tests.
The shared loader remains native, and scalar child-module imports remain open.
The native standalone loader now enforces 128 active levels, 4096 canonical
sources, 4 MiB per source, and 64 MiB total source bytes. Tests cover exact quota
boundaries, long acyclic graphs, canonical aliases, nonregular inputs, and byte
rejection before UTF-8 decoding. The package-boundary collector and `.oox`
compiler traversal are separate; parser allocation and I/O deadline controls
remain incomplete.
Compiler import graph depth/count checks now live in `.oox`: defaults are 128
active levels and 4096 distinct resolved paths, entry included. Exhaustion
preserves the first diagnostic and returns no tokens; the next invocation resets
accounting. A source harness and executable-compiler artifact tests exercise
exact boundaries, duplicate paths, rejected limits, and recovery. This does not
canonicalize filesystem aliases or bound host `File.read` allocations; those
remain separate migration/hardening gates.
The shared `.oox` name-membership helper now iterates a local cursor rather than
recursing over copied suffixes. Source harness coverage checks 4097-record late
matches and misses under an eight-frame ceiling; executable-compiler artifact
tests check the same large-list behavior plus empty/CRLF/exact-match boundaries
and recovery. This removes record-count-dependent call depth without widening
host ABI or runtime limits. Compiler-wide allocation and throughput gates remain.
Child-runtime `stackTrace` diagnostics now retain function identities and calling
instruction offsets in `.oox` frame records. Formatting caps frames at 32 and
names at 128 Unicode scalar values, without changing child errors/output.
Source/native-bytecode/executable-compiler checks cover failure/recovery,
caller restoration, truncation, and instruction-budget offsets. Source mapping
and replacement of frame-record JSON/string host primitives remain open.
The scalar loader now parses and validates function-level `debug` records in
`.oox`, retaining at most 1024 records, 4096 payload characters per record, and
65536 payload characters per execution.
Trace formatting adds bounded declaration paths/lines, resets mappings between
runs, and rejects duplicate/invalid metadata before invocation. Exact-boundary
source/native-bytecode tests and executable-compiler mapping checks pass as
required verification gates. Instruction-level location emission and replacement
of the internal location-record JSON/string primitives remain open.
Call argument-boundary logic now lives in iterative `.oox` scans: nested message
brackets are balanced for arity and nested parentheses/brackets are skipped when
finding an outer argument separator. Source/executable-compiler conformance and
invalid-second-argument diagnostics supplement direct artifact tests with 300
nested brackets. Complete expression parsing and receiver-specific typing remain
compiler migration gates.
The compiler now consumes complete dotted chains when counting call arguments,
and fully advances `self` field arguments after lowering. A declared package
fixture compares local/self Number/String chains on source, native-bytecode,
executable-compiler, and scalar paths, with a direct 300-segment artifact scanner
check. Receiver-specific field/type validation remains open.

Token buffers are the first language-owned compiler collection. Their allocation,
encoded token storage, shared alias/cursor mutation, rewind, count, exhaustion,
and join/text operations now live in `.oox`; child messages are not delegated to
the native buffer provider. Separate positive allocation/content ceilings bound
buffers and include join separators even for empty tokens. Compiler-produced
buffer programs are compared against native and source/compiled runtime paths.
Source/token cursors now also have `.oox`-owned contents, shared positions,
lookahead, EOF behavior, remaining-token joins, and balanced call extraction.
Unicode scalar traversal and CRLF line normalization are compared against the
existing VM, with independent allocation/input ceilings. String first-character,
suffix, first-line, emptiness, and prefix operations now have `.oox` dispatch and
traversal logic, differentially checked for Unicode, NUL, CRLF, empty inputs, and
argument failures. They still use host cursor/buffer utilities; replacing those
lower-level providers remains necessary for an actually Rust-free backend.
Digit/identifier classification and nonempty all-whitespace checks are now
implemented in `.oox` as well. ASCII and the full native Unicode whitespace
set are compared across native/source/compiled paths, including neighboring
non-whitespace scalars and multicharacter rejection.
Signed decimal parse/format algorithms now live in `.oox`, including exact
64-bit overflow rejection and minimum-integer formatting. Native arithmetic and
typed-record serialization remain underneath them; these are not yet a complete
Rust-free numeric backend. Differential cases cover extrema, decimal powers,
leading zeros, invalid syntax, type/arity errors, and failure recovery.
That runtime code exposed premature closing-bracket consumption in nested
message arguments. The compiler now scans to the matching closing bracket
iteratively, retaining multipart selector tails; the nested-argument harness
checks three levels of messages and a subsequent selector argument.
Call-tail scanning now uses a local token cursor and balanced-parenthesis depth
instead of shared compiler scratch fields. Missing opening parentheses and
unterminated calls/messages return a first-error diagnostic at EOF rather than
looping on an empty token stream. Source execution and direct calls through the
emitted compiler artifact cover nested suffix preservation, 300 delimiter
levels, sticky first errors, and diagnostic reset on a subsequent valid compile.
The source driver is `compiler/bootstrap-delimiter-scan.oox`; the artifact test
invokes the emitted helpers directly rather than recompiling an imported full
compiler driver beyond the existing compilation budget.
JSON arrays now have `.oox`-owned construction, typed append dispatch, compact
framing, nested snapshots, and per-value item/content/depth limits. Native JSON
utilities still escape strings and serialize internal records. JSON aliases and
mutable parameters now share updates consistently in source, bootstrap bytecode,
and `.oox` array execution. Object-field array sends share that identity as well.
The bootstrap VM stages mutation to preserve snapshot insertion and avoid
self-insertion borrow conflicts. The `.oox` array heap has an independent
allocation ceiling and resets identities after success/failure. Native object
and parsed-value alias tests plus the four-path array fixture verify these
contracts. JSON object construction, sorted typed fields, replacement, mixed
array/object snapshots, and typed getters now also live in `.oox`. Detached
object getters consume the shared JSON allocation budget; replacement recomputes
per-value size/depth before commit. Text ordering uses the explicit native
`String.compare` primitive, while field storage/framing and mutation remain
language-owned. JSON string quoting/decoding now also live in the dedicated
`runtime/json-string-codec.oox` codec: control/Unicode escapes, surrogate pairs,
exact literal/output limits, streaming cursor consumption, and first-error
recovery. Arrays/objects use its quoting path atomically. Unicode scalar-number
conversion remains an explicit native primitive alongside internal metadata
serialization. General JSON parsing and
additional primitive calls remain necessary before the compiler can execute
entirely inside this interpreter.

The native source interpreter now uses shared ordinary-object field handles,
removing stale receiver write-back after nested calls. Aliases, function
arguments, stored fields, and delegate callbacks retain mutations; local `self`
rebinding does not replace the caller's receiver. The object-state fixture is
checked across source execution, native bytecode, the executable compiler, and
the language-owned interpreter. Local `self` rebinding now uses the executable
compiler's local-assignment lowering, with a declared example covering method
and initializer rebinding and identifier/message/constructor/function RHS forms
across all four execution paths. Direct/chained non-`self` reads now lower through
the field opcodes in local/return/condition/call/constructor/message contexts,
with a declared four-path regression. Direct/chained writes now lower through
`store_field`, including constructor/function/message RHS values and nested
`self` targets. A second declared four-path regression verifies alias visibility
and RHS-before-target evaluation when a parent field is replaced. Source target
resolution was extended to match the existing bytecode object semantics.
Bare zero-argument constructor resolution now extends to source and native seed
execution, with explicit `construct` lowering rather than new VM opcodes.
The executable compiler keeps a per-frame bound-name ledger for local and
parameter precedence. A declared regression covers defaults, empty initializers,
returned instances, and borrowed class-named parameters; native arity failures
have focused tests. Broader lexical-scope validation remains open.
Selector lookup now gives exact matches priority over a colon-boundary fallback
instead of accepting arbitrary textual prefixes. A declared regression covers
`next`/`next:` overloads, prefix-sharing selectors, and native cursor/buffer calls
across four paths. Native source dispatch matches argument presence, and delegate
delivery rejects missing/extra values. Receiver-scoped message typing in the
executable compiler remains open; global declaration records are not sufficient
for a complete static contract.
Missing-field diagnostics still rely on runtime lookup for non-`self` targets,
not complete compiler field typing.
Native ownership checks now distinguish copied scalars from borrowed owning
fields, retaining owning-value escape restrictions. Identity equality and nonrecursive debug
formatting tolerate cyclic fields, but cycle collection and total allocation
accounting remain open. This bootstrap correction does not remove Rust or
establish deployment readiness.

The longer cursor program exposed another compiler bootstrap recursion bound:
returned-expression validation recursed once per body token. That scan and its
function-name traversal now use cursors iteratively, retaining nested-block
boundaries and return-type diagnostics without increasing call-depth limits.
The long nested-return harness asserts a mismatch after more than 256 tokens.
See [the scalar runtime contract](scalar-runtime.md) for its current limits,
differential tests, and required next gates.

Object-runtime compilation also exposed compiler contract gaps now covered by
regressions: local type inference in static-call/conditional validation is
bounded to the current function, initializer, or method rather than finding a
same-named binding elsewhere in the module. Multipart method declarations accept
formatter-produced shorthand labels, and returned constructors can consume
`self` fields as arguments. These changes keep the expanding runtime compilable
through the executable `.oox` compiler without delegating emission to Rust.

Initial conformance coverage lives in
`harnesses/runtime-conformance-core.ooxh` and
`harnesses/runtime-conformance-control-flow.ooxh`. They execute initialized
classes, message dispatch, scalar arithmetic, functions, strings, and
conditionals through both the source runtime and compiler-produced bytecode
VM, then compare captured outputs directly. This is an early comparison slice,
not evidence that the Rust VM can yet be removed. The paired
`harnesses/runtime-conformance-missing-tool.ooxh` also asserts an identical
failure for unavailable tool lookups. The
`harnesses/runtime-conformance-host-capabilities.ooxh` slice compares the same
filesystem, configuration, clock/identifier, and SQLite capability case across
source and bytecode execution. The
`harnesses/runtime-conformance-jobs.ooxh` case compares a generic `Job<String>`
callback lifecycle across both paths. The
`harnesses/runtime-conformance-durable-jobs.ooxh` case adds static job-registry
status, result, and cancellation behavior.

Both runtime paths now honor `runtime.max_call_depth` and
`runtime.max_instruction_steps`, plus a `runtime.max_execution_ms` wall-clock
deadline. The source evaluator accounts for statements and expressions while
bytecode accounts for VM instructions; both expose deterministic configured-limit
diagnostics. Compiler invocation has its own bounded five-minute execution
budget, rather than inheriting the target package's deadline. This establishes
a shared resource control surface, but does not yet prove
operation-for-instruction parity. The
paired `runtime-conformance-call-depth` and
`runtime-conformance-instruction-budget` harnesses require both paths to reject
the same recursive and unbounded-loop programs under a shared configured limit.
`runtime-conformance-deadline` adds the same paired proof for the wall-clock
budget. Each retains route-specific diagnostics.

The compiled `examples/model-jobs.oox` artifact also has a deterministic
bytecode-VM regression with a local mock Ollama registry. It verifies declared
text and embedding dependency readiness before `completeJob:` and `embedJob:`
create their respective persisted pending jobs. The bytecode VM admits them
through the durable worker queue and performs model execution off the calling
path; static and instance job reads refresh from the registry, and `Job.await`
observes the native-compatible complete, failed, or canceled terminal state and
structured result. This covers durable background execution and cancellation,
plus bounded retry of transient model-provider failures. Broader provider
fault-parity policy remains open.

Exit criteria:

- The `.oox` runtime executes the compiler, core harnesses, and representative
  site bytecode without the Rust VM.
- Differential tests pass before the Rust implementation is removed for each
  capability.
- Resource-limit failures are deterministic and diagnostic-rich.

## Phase 3: Server Runtime and Portable I/O

**Purpose:** Move web-server policy and request handling into `.oox`; narrow
native code to portable OS I/O primitives.

The local-model application now imports `examples/operational-routes.oox` and
explicitly registers `/health` and `/jobs/summary`. These `.oox` handlers own
the JSON response and route policy in both execution modes. Health reports
`status` and `service`; it does not depend on the source server's automatic
route-count response. The existing `Job.summary()` provider is available to
compiler-produced bytecode, with zero-argument compiler validation. A persisted
five-state job regression compares source and bytecode response bodies, status,
and content type. This closes one operational-route gap; remaining server
fallbacks, streaming, metrics, and scheduling still require migration and
cross-platform verification.

Local macOS verification on 2026-10-01: the configured six-request load profile
passed in source and compiled modes, with three 200 responses from each route.
The source check ran after the listener had exceeded the 30-second execution
deadline. Separate evidence is retained under `build/load/` as
`objective-oxide-0.1.0-beta.1.source.load.csv` and
`objective-oxide-0.1.0-beta.1.compiled.load.csv`. These short diagnostic checks
do not establish full server, concurrency, or Linux parity.

Deliverables:

- Define `.oox` interfaces for listeners, streams, request parsing, responses,
  deadlines, cancellation, and structured logging.
- Implement HTTP/1.1 parsing and response framing in Objective Oxide with the
  existing body/header/deadline/rate-limit security properties preserved.
- Implement a bounded event loop/task scheduler and connection lifecycle
  accounting in `.oox`.
- Move `Response.file`, media confinement, cookie policy, route matching, and
  static serving entirely into the language runtime.

Exit criteria:

- A compiled `.oox` site handles the standard server, security, and load suites
  through the new runtime on Linux and macOS.
- Fuzz/property tests cover malformed HTTP framing and route/path boundaries.
- Operational metrics demonstrate stable resource ceilings under the configured
  load profile.

## Phase 4: Capability Providers

**Purpose:** Convert host bridges into explicitly permissioned providers that
can be implemented natively or remotely without defining application behavior.

Deliverables:

- Provider contracts for filesystem, environment/secrets, clock, randomness,
  SQLite/PostgreSQL, TLS, process signals, model execution, and cluster
  transport.
- Package-declared capabilities with least-privilege defaults and audit output.
- Provider conformance tests and fault-injection suites for timeouts,
  unavailable dependencies, permission denial, and partial writes.
- A portable provider set for macOS and Linux, plus deployment guidance for
  TLS, databases, secrets, and backups.

Exit criteria:

- A site declares every privileged capability it uses.
- The application/runtime has no direct dependency on Rust-specific types or
  command behavior.
- Provider test results are recorded in release evidence on both platforms.

## Phase 5: Self-Contained Executable and Packaging

**Purpose:** Remove the Rust launcher and package tooling from the product
execution path.

Deliverables:

- Define a signed, versioned Objective Oxide application bundle containing the
  compiler/runtime artifact, modules, declared assets, configuration schema,
  and capability manifest.
- Implement bundle build, install, verify, upgrade, rollback, and offline
  verification in Objective Oxide.
- Provide platform launch adapters that only start the bundle and connect its
  declared providers; they may not parse `.oox`, interpret bytecode, or decide
  application behavior.
- Produce reproducible Linux and macOS release artifacts and SBOM/provenance
  records.

Exit criteria:

- A fresh supported host installs and runs a bundle without Rust tooling,
  Cargo, or the bootstrap engine in its execution path.
- Tampering with code, assets, launcher metadata, or capability manifest fails
  verification.
- Upgrade and rollback are proven in isolated staging.

## Phase 6: Native Bootstrap Elimination

**Purpose:** Remove the last native runtime dependency or formally reduce it to
an OS loader with no language semantics.

Deliverables:

- Delete the Rust VM, compiler launcher, HTTP implementation, and package
  execution logic after each has a passing replacement.
- Retain only audited platform adapters where the operating system requires a
  native ABI. Their contract is limited to process launch and provider binding.
- Publish a runtime-boundary report showing no Rust code executes compiler,
  language, package, or server semantics.

Exit criteria:

- The complete compiler-to-server path runs without a Rust binary or Rust
  library loaded for language execution.
- Linux and macOS clean-host verification, security audit, package audit, and
  staging evidence all pass.
- The release notes and architecture documentation can truthfully state the
  remaining native boundary, if any.

## Work Sequencing

The immediate sequence is intentionally narrow:

1. Complete Phase 0 by creating the checked host-ABI inventory and release
   audit input.
2. Continue Phase 1 compiler coverage only for runtime and standard-library
   features needed by real sites; avoid speculative language breadth.
3. Build Phase 2 runtime conformance cases alongside every new compiler
   feature, so Rust behavior is not re-created from memory later.
4. Start Phase 3 only after the runtime can run multi-module compiler output.
5. Introduce Phase 4 providers one capability at a time, beginning with files,
   environment, clock, randomness, and database access.
6. Treat Phases 5 and 6 as release-engineering projects with clean-host and
   staging evidence, not a final refactor.

## Progress Reporting

Report migration progress by completed exit criteria, not a percentage. Each
change should name the boundary it shrinks, the behavior it preserves, the
tests that prove it, and any remaining native dependency. Beta release notes
should say that the compiler/runtime migration is active and identify the
current bootstrap boundary.
