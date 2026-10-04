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

Native named function values now lower from the compiler's existing
`push_function` contract. They retain checked module-local identities and traced
display names through parameters, returns, locals and object fields. The
callback-retention probe also required fixing standalone constructor statements:
initializers are now actually emitted, with arity checks and class-name shadowing
preserved. See [the native function-value contract](native-c-backend.md#function-values).
Checked indirect invocation and native callable Api/Request/Response wiring are
still open; this is not handler execution or zero-Rust completion.

Current native image: `build/install/native-callback-values-2026-10-03`, with fresh
20-stage exact regeneration, relocated command/self-build, native HTTP/TCP and
sanitizer evidence. The unchanged package compiler gate now uses 49,860,462 of
50,000,000 instructions, leaving 139,538. Local release verification passes
389 engine tests, 64 CLI tests, 72 native-script tests and 296 package checks over
113 sources. Physical acceptance and the remaining completion gates are still open.

The native driver selects through a bounded `.oox` route table: path/query
separation, raw parameters, method-aware dispatch keys, explicit HEAD precedence
and automatic OPTIONS/405/Allow. Native corpus and wire/sanitizer checks exercise
the real policy. See [the router contract](http-router.md). Callable Api/Request
wiring, URI decoding, production `serve` and long-lived request resource scopes
remain open. That routing milestone did not change compiler/backend sources;
the function-value and constructor work above does.

HTTP response framing now belongs to a bounded `.oox` encoder, not hand-written
transport-driver strings. It owns octet lengths, reserved fields, HEAD and empty
204 responses. Native corpus and TCP/sanitizer verification cover the library;
that milestone's compiler image was `build/install/native-lazy-static-scope-2026-10-03`
because compiler/backend sources are unchanged. See
[the response contract](http-response-framing.md). Production `serve` and
long-lived request-resource scopes remain open.

Lazy static-call scope capture restores some compiler headroom (2026-10-03,
macOS ARM64). Combined-entry admission now uses 49,732,107 instructions under
the unchanged 50,000,000 limit, down from 49,922,425; only 267,893 instructions
remain. That milestone's native image was
`build/install/native-lazy-static-scope-2026-10-03`, with fresh exact regeneration,
installed-command, native HTTP and TCP/recovery/budget/sanitizer evidence.
This optimization preserves validation and does not close server or AI gates.

Native per-connection byte accounting now passes real-wire and sanitizer checks
(2026-10-03, macOS ARM64). Explicit `--connection-bytes` grants narrow read/write
allowances; exhaustion is recoverable and the next handle starts with fresh
connection counters. The unchanged 16 MiB process output ceiling is verified
across multiple connections and remains fatal. That milestone's image was
`build/install/native-connection-bytes-2026-10-03`; current reports use the
optimized compiler image above. This is a connection
budget, not a long-lived CPU/memory request profile or production `serve` switch.

Native TCP peer recovery now passes real-wire and sanitizer checks (2026-10-03,
macOS ARM64). A reset while reading or failure while sending is recoverable;
the same native process closes that handle and answers the next client with
fresh state. That milestone's image was
`build/install/native-peer-recovery-2026-10-03`; current reports have since moved
to the connection-byte image above. This does not add a long-lived server profile or reset
resource budgets. Complete typed errors and production integration remain open.

The native boundary also includes executable TCP transport (2026-10-03, macOS
ARM64). A fresh installed image builds/runs the actual `.oox` framing policies
over a granted listener, with raw binary reads, checked handles, connection
deadlines and language-owned fixed responses. Wire, sanitizer, self-regeneration
and release evidence is retained for `build/install/native-tcp-2026-10-03`.
This is a bounded conformance driver, not the production server: `serve` still
uses Rust, and native execution still has a 180-second process ceiling. See
[the provider contract and remaining gates](native-tcp-provider.md).

Native HTTP policy execution is now verified on macOS ARM64 (2026-10-03): the
installed Rust-free compiler builds the actual request/body/Host policies, and
an optimized default-profile executable plus ASan/UBSan execution match the
framing corpus oracle. The retained report is
`build/native-http-framing-verification.json`; the platform workflow now retains
the same evidence, with remote Linux acceptance still open. This establishes the
parser's native backend compatibility, not native socket transport or a server
switchover. Rust still owns live listener integration. See
[the native HTTP checks](http-request-framing.md#rust-free-native-policy-execution).

As of 2026-10-02, the executable `.oox` compiler passes exact persisted
self-reproduction and package-bytecode reproduction on the native host VM.
Package/release commands and isolated installation verification pass. The
language-owned ScalarVm self probe still exceeds its unchanged 500-million
parent-instruction ceiling, now in label lookup; the Rust-free runtime and the
remaining migration exit criteria are not complete.

An opt-in execution-cost diagnostic now distinguishes parent work from child
work. Its 2026-10-02 run reached the 180-second parent deadline after 296,925,728
parent instructions and 256,734 child instructions, in
`OxCompiler::msg::tokenForWord:`. Host self-compilation used 48,993,716
instructions. Host input used an absolute path and child input used the portable
path, so these are workload measurements, not an identical-stream comparison
or a reproduction proof. The observed parent/child overhead is about 1,157
instructions per child instruction across this partial run; it is not a
prediction of full-run cost or elapsed time. The diagnostic passing means it
collected evidence, not that child self-compilation passed.

The next execution milestone must address the nested-interpreter architecture:
establish a compiler-generated Rust-free execution path and its primitive/OS
boundary, with fail-closed unsupported operations and differential tests, before
treating more local instruction-count reductions as a route to full
self-hosting. A handwritten native language VM would merely replace Rust with
another native runtime and would not satisfy Phase 6. Existing resource ceilings
and exact-reproduction gates stay unchanged.

The first generated native path now exists in `runtime/native-c.oox`: direct
scalar C11 functions and branches, with no bytecode interpreter in the emitted
executable. The packaged numeric example runs on macOS from an unrelated
working directory with an empty environment and links only the system library.
The backend itself compiles through `.oox` compiler code, and its native output
has differential and undefined-behavior-sanitized tests. This starts the native
backend; initial emission still uses Rust, and the fixed scalar profile does
not yet compile the full compiler or server. Classes, field defaults,
aliased mutation and selector dispatch now lower to direct native functions.
Object cycles and string fields participate in bounded collection; object
display parity and compiler/server resource acceptance remain open. UTF-8 strings now
have differential sanitizer coverage and a bounded non-moving collector with
explicit roots and descriptor reuse. Fragmentation, view pinning, and physical
memory acceptance remain open. Native `Number.parse`/`parseOr` now use checked, locale-independent
byte-span accumulation rather than a Rust provider. The CI string sample
also covers parsing. Linux CI
execution has been added but remains unverified until an actual run completes.
Native `TokenBuffer` storage now supports bounded append/read/reset/join/text
and participates in collection through retained token strings and object fields.
Native source/token cursors now support Unicode/line traversal, relative
lookahead, normalized remaining text and balanced call capture. They retain
bounded cursor state and root immutable input spans; resource acceptance remains
open. Inspection of the built compiler's call targets confirms that `Json.object`
and `Json.array` remain required, including dictionaries used during bytecode
validation and emission, not only optional AST reporting. Constructed JSON
containers now have bounded native storage, snapshot semantics, typed access
and encoding. JSON parsing/null/floating-point values remain separate gaps.
The built compiler artifact currently contains 316 messages, one initializer,
and one top-level entry function. The backend now admits 512 program functions
and selectors without widening per-function or execution budgets. A real-artifact
emitter produces compilable C with enforced configuration/filesystem declarations.
Explicit config/source grants support `Config.get`, `File.exists`/`File.read`.
Native compiler execution produces bytecode for a small input; self-compilation
still fails at the unchanged 50-million-instruction budget. Non-consuming field
lookahead advances the native probe past syntax diagnostics. Forward scope
capture in static-call validation advances it to function-call validation.
Function-call scope capture is now lazy and avoids ordinary suffix copies.
Deferring static lookahead and exact-delimited cache membership reduce measured
cost to 43607334 charged steps before that phase, including 20964426 in static
validation. Reusing current function names also advances it past returned-call
validation to condition validation. Overlapping scope capture now restarts over
the original token stream without copying the suffix or moving existing cursors.
Lazy condition capture skips unused intermediate scopes while retaining final
cache state. The preceding probe completed condition validation and reached
emission name collection. A single explicit combined scan now supplies validation
and emission; direct calls still scan their own input. Declaration lookahead
replaces per-token pending flags while preserving malformed-token behavior.
Native buffer joins now reuse exact contiguous owned spans with collection-safe
rooting and copy fallbacks. Direct scope exhaustion checks now avoid per-token
wrapper calls. Direct condition exhaustion checks preserve final cache capture
and save more than 50000 instructions in a same-input differential test. Current
condition entry is 40634233 steps (previously 40898101). Native normalized cursor
views previously saved 436117 instructions on unchanged input. Shared exact-line
lookup reached emission at 47763751 (preceding 48458732), with slightly changed
compiler source, so this comparison is phase evidence. Class fields complete and
the bounded native character-search cache reached emission at 47757009,
saving 6742 steps on unchanged compiler input. Non-owning cache keys are
invalidated before collection recycles strings. Per-cursor line bounds reuse
reached emission at 47347533, saving another 409476 steps on unchanged input;
initializer scanning starts at 48430645. Cold byte-scan charges remain exact and
cached reads charge one tick. Metadata resets with new cursor identities and
does not add string roots.
Direct EOF checks in static/function call validation now reach emission at
47030498, saving 343423 steps versus 47373921 for the prior binary on identical
current compiler input; initializer scanning starts at 48113942. Differential
tests retain cleanup, previous-token state, diagnostics and cursor exhaustion.
Conservative native CR-free metadata advances emission entry to 46574800
(455698 earlier on unchanged compiler input) and initializer entry to 46879411
(1234531 earlier). The sole class initializer completes; its diagnostic-captured
6563-byte constructor bytecode matches the persisted host artifact exactly.
Class-message emission starts at 48976961. The unchanged budget still exhausts
at 50000001 in message-body call-argument emission (`bytecodeCallPushes:`).
Empty-concat identity then reaches emission at 46455884 (118916 earlier on
identical input), initializer scanning at 46760473 and class messages at 48857384.
At the unchanged 50000001-step failure, cumulative allocation requests fall by
40469 and requested bytes by 2013653; both partial probes collect 14 times.
This is not peak-memory or full-workload acceptance. That failing frame was
message-body block scanning (`bytecodeNextBlockStatement:buffer:`).
Balanced first-character keyword dispatch halves host classification cost over
28672 differential inputs while retaining exact spellings and identifier fallback.
Matched native probes with identical current compiler input reach emission at
46617934 before and 45648991 after, saving 968943 steps. Initializer scanning
starts at 45953580 and class messages at 48056498. The unchanged 50000001-step
failure is now inside nested if/else emission, in
`bytecodeNextSemicolonStatement:buffer:`. Preceding phase samples use different
compiler input and are not this paired benchmark's baseline.
Two-entry native lookahead offset reuse then saves 339097 emission-entry steps
on unchanged input (45648991 to 45309894), preserving cold byte/token charges,
rooted source ownership and slot-reuse invalidation. Initializer scanning starts
at 45614483 and class messages at 47717401. At the unchanged 50000001-step
failure, the named frame is `bytecodeNextStatement:` within nested if/else/body
emission. Added bounded cursor metadata does not prove full memory acceptance.
Adjacent immutable concatenation now reuses one bounded live arena allocation
or an explicitly registered source snapshot. Snapshot membership is charged;
unregistered pointers, separate grants, gaps, overlaps and reversed views copy.
On unchanged compiler input, emission entry moves from 45309894 to 42421236,
saving 2888658 steps. At that matched phase, nonempty allocation requests fall
from 227763 to 59706 and requested bytes from 3221863 to 2068475: 168057 copies
and 1153388 requested bytes avoided. Later final-budget totals are not comparable
because the optimized compiler executes more emission work before rejection.
Class messages start at 44828743; full native self-compilation still exceeds
the unchanged instruction ceiling. No timing or total physical-memory acceptance.
Partitioned transient arity records now preserve exact/colon-extension
dependencies while limiting lookups and publication invalidation to one bucket.
Colon-boundary normalization keeps bare selectors with their extensions; exact
records and first-declaration precedence remain separate and unchanged. Empty
indexes return early, and both indexes reset between compilations. On identical
modified compiler input, initial emission costs 181 more instructions, but the
matched `lexCursor:buffer:` publication moves from 49599666 to 49265239 (334427
earlier). The unchanged budget admits 90 publication entries instead of 83;
these are entries, not completed messages. The optimized failure is now uncached
message-arity lookup during value-message/return emission. Full native artifact
emission and self-reproduction remain incomplete; no ceiling was raised.
Cold arity queries now use a lazy ordered declaration index, extended only when
active table snapshots match publication state. Table replacement rebuilds it;
CR-bearing tables preserve the linear path and reset clears readiness. Exact and
prefix precedence, duplicates and empty arities remain unchanged. Five fields
and four helper messages add storage and compiler source; whole-workload memory
acceptance is still open. Matched native probes on identical modified input
save 87109 instructions by `bytecodeAllowedDatabaseSelector:` publication and
admit 83 entries instead of 78 before rejection. Initial emission costs 588 more
instructions. This modest fixed-input gain is not comparable with earlier
revision totals: the larger compiler source itself requires more compilation
work. Full native self-reproduction still fails at the unchanged instruction
ceiling, now in nested else/if statement emission.
Native self-reproduction now exactly emits the full 560122-byte artifact in an
uninstrumented binary with explicit `--resource-profile compiler` (80 million
charged instructions, 2 MiB stdout) and the unchanged 16 MiB arena. Large
allocation splits use trailing edges, avoiding the measured compiler-workload
fragmentation failure while preserving nonmoving ownership and GC roots. The
diagnostic run charges about 66.2 million instructions; the default 50-million instruction
and 64 KiB stdout contracts still do not admit it. Fixed-profile compute/output
admission is now implemented explicitly; physical-memory/time evidence and
native backend re-emission remain the next compiler gates.
Native compilation of the backend driver and its imports now exactly matches
the package artifact after flattening its nested instruction dispatch, with no
raised local/call or other limits. The seeded native driver emits executable
hello C. Full compiler and driver C emission now succeed under the unchanged
compiler profile after ordered name lookup, single-pass initialization and buffered
output assembly. The native regeneration verifier builds both explicit C seeds,
checks source-to-package bytecode equality, regenerates both C files exactly, and
repeats the chain with regenerated binaries without invoking the Rust launcher.
Initial seed provisioning, native packaging/provider migration, physical-resource
acceptance and Linux/staging evidence remain incomplete.
Canonical relative subdirectory imports now allow explicitly granted nested
module graphs. The regenerated native compiler/backend compile, lower and run
the packaged nested-import example without Rust, while deduplicating imports
and excluding a library entrypoint. The revised 560147-byte compiler still
reproduces exactly under the unchanged compiler profile. A combined
frontend/backend entrypoint now exists at `oox-native.oox`. Its current native
source-to-bytecode and bytecode-to-C costs are 76186830 and 66403814 diagnostic
steps under the unchanged 80-million ceiling. Both stages independently pass
uninstrumented admission and reproduce exactly across two native generations.
Guarded JSON name indices removed the earlier 94903214-step lowering failure.
Package build now admits this entrypoint at the host compiler VM's unchanged
50000000-step ceiling; the absolute-path self-hosted regression measures 49762015
steps. Fresh package artifacts pass all 20 native bootstrap verification stages,
including exact combined regeneration and nested source execution. This closes
package/native bootstrap admission, not installed native CLI/provider migration.
Lexical whitespace batching, exact keyword membership, syntax/import prefilters
and local validation state remove the preceding host admission failure.
Buffered constant emission, normalized library-main absence scanning
and bounded native substring skip search reduced the former frontend cost
without raising production limits. The scalar lexer fixture explicitly allows its
two fixed buffers. The original zero-Rust and
production exit criteria remain unchanged.
Per-function frame/argument, execution and memory
budgets must not be silently raised to bypass failures. Full migration and production
acceptance criteria below remain intact.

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

Unicode scalar ordering now lives in `runtime/string-order.oox`. Both JSON object
insertion and parsed-object ordering use it, removing their native `String.compare`
calls. Child `String.compare` also dispatches through this shared algorithm.
Differential coverage includes 132 comparisons across ASCII, NUL, combining
sequences, supplementary characters, maximum scalars, and deterministic varied
Unicode strings, plus operand/arity failures. An executable-compiler fixture
exercises the helper and public operation inside the child interpreter. Native
cursor/codepoint storage remains a dependency; this is not a Rust-free string
backend or completion of compiler-in-child execution.

Child decimal formatting now uses fixed negative powers, preserving the signed
integer minimum while removing repeated power construction. A differential
regression compares 47 values with the previous algorithm, enforces identical
output, and checks at least a threefold parent instruction reduction. The JSON
parser also avoids numeric formatting in whitespace checks. Its host-seeded
comparison retains the bounded 120-second test profile because repeated full-suite
concurrency can still exceed 30 seconds. Production defaults, broader performance
acceptance, and zero-Rust completion remain unchanged or open.

Structural JSON parsing now has a language-owned implementation in
`runtime/json-syntax-parser.oox`. It validates the full JSON grammar with bounded
input scalars, aggregate member/element counts, and container depth, and compacts
text using the existing language-owned string codec. Source/native-bytecode
corpus tests and executable-compiler-produced scalar child execution cover valid
syntax, failures, recovery, and limits. Numeric lexemes, duplicate keys, and
member order are preserved by the syntax layer. `runtime/json-tree-parser.oox`
now materializes child `Json.parse` into typed heap records, sorting decoded keys
and keeping the last duplicate. Parsing commits one root identity only after
validation; nested snapshots stay detached. Existing getters and mutation work,
and root scalars encode and insert into JSON containers. Numeric lexemes remain
exact; integer getters use checked signed-64-bit conversion. Floating-point
canonicalization/native numeric parity (including overflow exponents), total
temporary-memory accounting, and production timing acceptance remain open.
Focused and packaged tests cover allocation rollback, recovery, limits, keys,
snapshots, and compiler-produced child execution. Internal materialization records
have a 65,536-scalar ceiling to stop nested snapshot escaping before root commit.
Expanding the runtime exposed a compiler validation bottleneck: scope discovery
now reads the remaining cursor text only at `fn`/`msg`/`init` declarations, rather
than at every token in three validation passes. A direct regression verifies
scope preservation and non-consuming cursor behavior; validation is not skipped.
Multi-parameter initializer scanning now recognizes the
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
per-value size/depth before commit. Text ordering now uses the shared `.oox`
`compareUnicodeStrings` algorithm, while field storage/framing and mutation remain
language-owned. JSON string quoting/decoding now also live in the dedicated
`runtime/json-string-codec.oox` codec: control/Unicode escapes, surrogate pairs,
exact literal/output limits, streaming cursor consumption, and first-error
recovery. Arrays/objects use its quoting path atomically. Unicode scalar-number
conversion remains an explicit native primitive alongside internal metadata
serialization. General JSON syntax and typed materialization now run in `.oox`,
but numeric backend parity and additional primitive calls remain necessary before the compiler can execute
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

The native `Tcp` provider now connects the actual request/body/Host policies to
real TCP bytes in `runtime/native-http-transport-driver.oox`, through the installed
Rust-free compiler and a narrow POSIX adapter. Explicit listener grants,
accept/read/write deadlines, partial-send failure, stale/closed handle rejection
and cleanup have native wire checks. The adapter contains no HTTP policy.
Production listener integration, long-lived request budgets, typed recoverable
transport errors, body storage, general responses, routing/security policy,
scheduling and cross-platform/physical-resource acceptance remain open.

The first standalone framing policy is `runtime/http-body-framing.oox`: bounded
header-field admission, ASCII token/name validation, UTF-8 byte accounting,
duplicate content-length policy, transfer-encoding rejection, and overflow-safe
body limits. It is checked in source and compiler-produced bytecode, but is not
connected to the native listener. Raw-byte listener integration, response framing, scheduling,
and cross-platform server verification remain open. See
`docs/http-body-framing.md` for the precise contract and intentional stricter
decimal grammar.

`runtime/http-request-framing.oox` now layers incremental octet admission,
strict CRLF transitions, request-line validation, duplicate-preserving field
retention, exact head/line limits, and body/EOF completeness on that policy.
It now requires exactly one Host field and validates bounded URI-host syntax
in `.oox`, with IPv6, IPvFuture, registered-name, port, and rejection regressions.
Tests cover chunk boundaries and binary bodies; listener integration, target and
authority routing semantics, non-ASCII header compatibility, deadlines, and platform parity remain
open. See `docs/http-request-framing.md` for the bounded prototype contract.

Generic programs now use the same `.oox` bytecode compiler validation/emission
path as non-generic programs. A generic return annotation no longer bypasses
argument/arity validation or turns code-generation diagnostics into malformed
bytecode. Negative fixtures and the executable compiler-artifact regression cover
these failures alongside valid generic imports. This is not full generic
typechecking or completion of the self-compilation/native-provider gates.

Bootstrap lookup work now retains append-only exact selector results while
selectively invalidating affected misses/prefix matches, indexes four-token local initializer prefixes
per declaration, and avoids duplicate static-call checks in the bytecode condition pass.
Standalone semantic condition validation keeps its own call checks, and named
condition calls retain the eight-argument ceiling. Focused
compiled-VM tests compare inference/diagnostics with the original scans and bound
repeated lookup work. Package and release compiler self-reproduction still exceed
the unchanged 50,000,000-instruction limit. Transient hits are checked before the
growing exact cache. Current-class field metadata now has a first-match index
and a four-entry class-scoped positive validation cache. Compiled-VM regressions
cover duplicate precedence, repeated classes, eviction, missing fields, and
module reset, and compare instruction counts against the original scans.
The direct executable self-rebuild still exceeds the unchanged instruction
limit during class-body emission. Class-message traversal now skips initializer
and method bodies on its existing cursor rather than reconstructing cursors from
token tails; nested bodies, truncated blocks, constant pools, and trailing
declarations have a compiled-VM regression. The block scan itself remains, and
self-reproduction still exceeds the budget. Block scanning and emission remain
targets. Statement collectors now check exhaustion directly and keep block
depth in local state; a compiled-VM regression preserves token boundaries and
scope restoration and bounds a 2,000-token scan below 52,000 instructions
(50,128 measured versus 58,147 before). Continuous self-rebuild still exceeds
50,000,000 instructions. An unchecked exact-arity JSON index was rejected
because missing-key reads throw; replacing it requires a miss-safe language-owned
lookup, not a new Rust-only provider. The exact cache now uses guarded JSON
buckets with full selector matching: compiler-style names are grouped after
the `bytecode` prefix, and other names use a separate first-character namespace.
A regression preserves collisions, zero arity, misses, and reset, and bounds
an isolated warm lookup below 500 instructions (136 measured versus 4,804 in
the flat cache). This is not a constant-time map; collisions remain linear.
Continuous compiler self-reproduction still exceeds the unchanged budget.
Branch/loop emission now reuses the emitted body's trailing tokens instead of
rescanning its block. A compiled-VM regression covers nested execution, empty
and truncated tails, scope boundaries, and module reset, and bounds a
200-statement branch below 95,000 instructions (90,837 measured versus 110,479
before). Class boundary scans remain. Continuous compiler self-rebuild still
exceeds 50,000,000 instructions; this is not executable-bootstrap acceptance or
native-provider removal.
No native provider has been removed by these optimizations.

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

The native compiler image exporter and relocated-image smoke verifier are now
implemented in `scripts/native-bootstrap-verify.mjs --export`,
`scripts/native-compiler-image.mjs`, and `scripts/native-compiler-image-smoke.mjs`.
They cover compiler-only export, integrity verification and isolated execution,
not replacement of the installed package/server/AI CLI. See the standalone image
instructions in `docs/native-c-backend.md`. Existing destinations are never
overwritten; image manifests are unsigned integrity records, not release
authenticity evidence. The broader bundle lifecycle gates below remain open.

Version-2 images add a compiler-only `bin/oox` command interface for bytecode,
compile-to-C, lowering, build and run. Compiler behavior stays in the `.oox`
entrypoint; POSIX shell translates explicit grants and orchestrates the host C
linker/child lifecycle, with no Rust fallback. The shell is a temporary
release-engineering boundary, removed when language-owned process/filesystem
providers and the full native CLI lifecycle are verified. Normal package/server/
AI command migration and cross-platform/physical/staging acceptance remain open.

Native `run` now has an explicit `--` compiler/application option boundary.
Configuration, read-only file snapshots and resource profiles are independently
granted to each execution; compiler imports do not become application files,
and application grants cannot satisfy imports. The existing native runtime owns
application-grant validation before language entry. This makes configured native
applications runnable through the compiler-only command, not a replacement for
server/AI/package orchestration or the remaining platform providers.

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

The full compiler-source self-compilation probe now exists and requires
byte-identical output. It exposed per-character JSON expansion in child source
cursors; compact language-owned handle storage now passes a compiler-sized
source regression without raising cursor limits or adding a native operation.
Bounded exact-value size caching avoids repeated accounting scans for large
stack/local values. The diagnostic probe still exceeds its explicit parent
instruction profile and is not part of the passing release suite. Compiler
self-reproduction in the child remains unproven, not complete.

The child loader now has independent module-input and aggregate retained-table
admission ceilings, with exact-boundary and recovery coverage. This bounds the
language-owned program representation without claiming total temporary-memory
protection or replacement of native cursor/string storage. Production resource
acceptance remains required before the zero-Rust exit criteria can close.

The actual compiler can now execute inside `ScalarVm` and emit an imported
class/constructor program from explicitly granted sources; `ScalarVm` also
executes the output. The packaged `runtime-compiler-child` harness compares
source and executable-compiler-produced parent execution under an explicit
bounded test profile. Fresh-artifact engine coverage avoids depending on a
prior release build. Bounded function-record caching and cursor-indexed constant
access support this workload without raising its test instruction budget.
Complete self-reproduction in the child, all compiler modes, production resource
acceptance, native storage replacement, and the Rust-free backend remain open.

The first child file provider is a language-owned read-only source snapshot.
`File.read` and `File.exists` see only explicit embedding grants; unsafe paths
and absent grants never reach host filesystem APIs. The snapshot has file,
encoded-character, and path ceilings, with transactional replacement and
pre-execution profile validation. Compiler-produced file-call fixtures and an
installed packaged isolation driver verify this boundary. Real-file acquisition,
other I/O operations, portable provider binding, and native storage removal
remain required; a source snapshot does not establish a Rust-free compiler.

Scoped child configuration now executes through `StringSettings` in `.oox`,
with explicit embedding seeds, transactional bounded writes, and per-execution
reset. It does not inherit native host settings. Compiler-produced configuration
programs and the packaged isolation/recovery driver are verification gates.
Nested message arguments on field receivers are lowered without dropping their
instructions. Native storage, file providers, and full compiler-in-child
execution are still required before removing the Rust runtime.

Report migration progress by completed exit criteria, not a percentage. Each
change should name the boundary it shrinks, the behavior it preserves, the
tests that prove it, and any remaining native dependency. Beta release notes
should say that the compiler/runtime migration is active and identify the
current bootstrap boundary.

The compiler's initializer collector now scans each class once, using a local
cursor and emitted body tails. The initializer emitter no longer recursively
collects declarations that its caller will collect again. Focused compiled-VM
coverage checks exactly-once emission, metadata, class boundaries, and truncated
input; the 200-method scanner fixture drops from 94,319 to about 43,325
instructions. This is compiler work reduction, not native provider removal.
The executable self-rebuild remains over its unchanged 50-million-instruction
limit, so the first self-bootstrap exit criterion remains open.

Call-arity and nested-argument scanners use direct cursor-exhaustion checks,
removing a language wrapper invocation per scanned token. Compiled-VM
regressions bound 2,000-level message/function argument scanning at 120,000 /
130,000 instructions (measured 118,181 / 128,231, previously 130,192 / 140,242).
Counts, member chains, truncation, and starting-count saturation are covered.
Executable self-bootstrap still exceeds 50 million instructions during nested
static-call emission. No native dependency was removed, and the executable
self-reproduction gate remains open.

Fused call-argument emission removes the second arity pass for supported forms,
while preserving a scanner fallback for unsupported raw forms. Parent counts
are local across nested emission. Declaration collectors reuse emitted method
tails and the consumed class cursor. Compiled-VM regression ceilings are 47,000
instructions for 20 nested static calls and 35,000 for the two-class/40-method
fixture, with bytecode and execution parity checks. The direct executable
bootstrap command now completes within the unchanged host VM budget. Exact
persisted compiler/package reproduction is a stronger separate check; this
does not establish language-owned ScalarVm self-reproduction or remove any
Rust runtime provider.

The stronger compiler artifact verifier now passes exact self-reproduction
and package artifact reproduction. The complete package test and release
commands pass; installed verification runs from an isolated directory, and a
fresh six-request compiled HTTP smoke and release audit pass. These establish
an executable, reproducible language-owned compiler on the native host VM.
They do not establish a Rust-free runtime. The strict language-owned ScalarVm
self probe still fails at 500 million parent instructions in buffer-record
replacement (`replaceRecord:records:value:`); reducing that runtime overhead
without widening limits is the next evidence-backed migration gate.

Buffer-record replacement now uses mutable language-owned linked entries,
following source-cursor storage, instead of rebuilding the complete serialized
heap. Aliases, execution reset, missing/empty records, and unchanged content
and allocation budgets have focused and packaged source/compiled coverage.
The newest-entry update in a 64-buffer fixture drops from 2,083 to 54
instructions (regression ceiling 80). Older-entry lookup, per-record encoding,
native object storage, and total temporary-memory acceptance remain open;
this does not remove a Rust provider or establish child self-reproduction.

The fresh buffer-entry release passes all 251 harness checks, exact compiler
and package reproduction, and isolated installation verification; 83 sources
typecheck and 64 CLI tests pass. The 343-test full engine run passes, with both
buffer tests rerun after the final empty-record compatibility adjustment.
The unchanged strict child-self probe still fails at 500 million parent
instructions, now sampled in `tail:` / `not:` during instruction dispatch.
That location does not prove any phase completed. Dispatcher parsing and
remaining encoded-record costs need evidence-backed optimization, while native
storage/backend removal and production acceptance remain required.

Known opcode operand extraction now uses fixed-width skips after exact prefix
validation, without changing generic parsing or resource budgets. All 14
affected prefixes have differential empty/whitespace/quoted/newline/Unicode
operand coverage. The 100-jump dispatch fixture falls from 18,700 to 8,700
host-VM instructions (ceiling 9,500). This is interpreter overhead reduction,
not removal of a native provider or proof of language-owned self-reproduction.

The strict probe still exhausts its unchanged 500-million parent-instruction
budget in `bufferStorage:` during a buffer-record save. Older-buffer traversal
remains linear. This sampled location does not establish a completed phase;
language-owned self-reproduction remains an open migration gate.

The opcode-prefix release passes 251 package checks, exact compiler/package
reproduction, and isolated install verification. All 344 engine tests, 64 CLI
tests, and 83-source typechecking pass. Compiled HTTP smoke reports six requests
and zero failures; release audit passes. The strict child-self probe above is
still a failing gate, not part of those passing beta release claims.

Buffer identity lookup now uses a language-owned skew-binary forest instead of
linear traversal. Sequential allocation performs at most one tree merge and
lookup traverses logarithmically many nodes; mutable records still preserve
aliases and the newest entry has a direct path. Exhaustive lookup at tested
merge boundaries through 1,024 allocations measures at most 470 host-VM
instructions (regression ceiling 600). Missing identities, signed endpoints,
record updates, reset, and source/compiled parity have focused coverage. No
native provider or instruction/resource budget changed; total temporary-memory
and full self-reproduction acceptance still require separate evidence.

With indexed lookup the unchanged strict probe returns a child buffer-allocation
error in `OxCompiler::msg::lexCursor:buffer:` pc 54 after 384,740 child steps,
rather than stopping at the parent instruction limit. The lexer allocates a
scratch TokenBuffer per identifier/number/string. Removing that allocation
pattern without widening the 1,024-buffer ceiling is the next concrete gate;
this result does not prove self-reproduction or native-provider removal.

The fresh indexed-buffer release passes all 253 package checks, exact compiler
and package reproduction, and isolated install verification. All 346 engine
tests, 64 CLI tests, and 84-source typechecking pass. Compiled HTTP smoke
reports six requests and zero failures; release audit passes. The strict
compiler probe remains failing at the unchanged buffer-allocation ceiling.

Cursor lexer scratch values now use local strings instead of allocating one
TokenBuffer per identifier/number/string. The executable compiler adds a
`lex-value` entrypoint returning raw tokens from `compiler.input`. A focused
child test and packaged compiler-artifact harness verify 1,050 mixed tokens
using exactly one buffer, with token/error boundaries and repeat-execution
recovery covered. Runtime/resource budgets and native providers are unchanged.

The full strict probe still fails at 500 million parent instructions, sampled
in `measure:ceiling:` while charging a stored local value. That is not proof
that lexing or another compiler phase completed; full language-owned
self-reproduction, encoded-value/resource acceptance, and native-provider
removal remain required.

The lexer-scratch release passes all 255 package checks, exact compiler/package
reproduction, and isolated installation verification. All 348 engine tests,
64 CLI tests, and 85-source typechecking pass. Compiled HTTP smoke reports six
requests and zero failures; release audit passes. The full strict compiler
probe remains a failing migration gate; no Rust provider was removed.

ScalarVm locals now use mutable `.oox` entries and linked suspended scopes,
avoiding whole-table replacement and caller-local serialization. Checked size
metadata passes from stack to locals, from locals to stack, and into function
parameters. A per-scope most-recent-entry cache accelerates hot-name access;
other names still require linear lookup. Logical accounting, rejection
precedence, caller isolation, and fresh-execution behavior have focused tests
and a packaged source/compiled harness. A cold-cache 64-binding fixture reduces
a 5,000-character replacement from 246,110 to 1,689 native VM instructions;
loading it takes 1,569, with both guarded below 2,200. Native object storage,
peak-memory acceptance, and production timing are not replaced by these counts.

The strict self probe still exceeds the unchanged 500-million parent ceiling,
now sampled in `instructionAfterTen:` during opcode-prefix decoding. The sampled
location is not proof of a completed compiler phase. Full language-owned
self-reproduction and actual Rust removal remain required.

The local-entry release passes all 257 package checks, exact compiler/package
reproduction, benchmarks, and isolated installation verification. All 351
engine tests, 64 CLI tests, and 87-source typechecking pass. Compiled HTTP smoke
reports six requests and zero failures with model hydration skipped; release
audit, formatting, and diff checks pass. This completes the bounded local-store
milestone, not the full compiler self-reproduction or zero-Rust gates.

Caller frames now use typed linked `.oox` records rather than JSON strings.
Suspension and return retain the original code cursor, preserve checked stack
metadata and local counters, and restore caller labels, PC, and return overrides.
Stack traces walk the bounded frame chain without JSON parsing. Missing-frame
rejection is checked before accounting release; repeat execution resets the
chain. A per-execution pool reuses returned frames after clearing their payloads;
100 sequential calls allocate no additional frame objects after warm-up. Error
reset clears abandoned payloads. Native process-lifetime identity reclamation
remains open. The source/compiled fixture and engine pointer-identity test cover this
boundary alongside existing nested/deep-call regressions. This removes frame
serialization and cursor rebuilding, but native object/string storage, full
compiler self-reproduction, and actual Rust removal remain required.

The final pooled-frame strict probe still hits the unchanged 500-million parent
instruction ceiling, sampled in `measure:ceiling:` through `call:` and `push:`. That sampled
location is not proof of a completed compiler phase, and no resource ceiling
was raised to make the migration probe pass.

The final typed pooled-frame release passes all 259 package checks, exact
compiler/package reproduction, benchmarks, and isolated installation
verification. All 352 engine tests, 64 CLI tests, and 89-source typechecking
pass. Compiled HTTP smoke reports six requests and zero failures with model
hydration skipped; release audit, formatting, and diff checks pass. Native
object/string storage and process-lifetime reclamation, full language-owned
compiler self-reproduction, and the remaining zero-Rust exit gates remain open.

Canonical child string concatenation now transfers validated encoded sizes
rather than rescanning the result. Both operands must match canonical string
records; valid alternative JSON spelling falls back to generic measurement.
The exact charge is the sum of operand charges minus the 29-character empty
record/separator overhead. Unicode/escape differential tests, exact and
one-short budget checks, malformed metadata, fallback in both operand
positions, and a packaged source/compiled recovery harness cover the contract.
A cold-cache 10,000-character output fixture drops from 241,285 to 584 host-VM
instructions, guarded below 1,000. This narrows an interpreter cost; canonical
encoding/comparison, native string/object storage, full self-reproduction, and
the actual Rust removal gates remain open.

The fresh canonical-concat strict probe still exceeds the unchanged
500-million parent instruction ceiling, sampled in `push:` through `finish:`.
The sampled stack is not proof of a completed compiler phase; return-value
admission and other generic measurement costs remain alongside the full
self-reproduction and Rust removal gates.

The canonical-concat release passes all 261 package checks, exact compiler/
package-bytecode reproduction, benchmarks, and isolated installation
verification. All 354 engine tests, 64 CLI tests, and 90-source typechecking
pass. Compiled HTTP smoke reports six requests and zero failures with model
hydration skipped; release audit, formatting, and diff checks pass. The strict
compiler-in-ScalarVm probe remains failing, and no Rust provider was removed.

Bytecode returns now transfer checked encoded charges through caller restoration,
including known Unit/fall-through charges. Constructor overrides and generic
direct finishes retain measured admission, preserving the override's independent
size and nested caller override state. Failed pops stop before frame release so
the faulting callee trace survives. Source/compiled recovery and engine boundary
tests cover Unicode, noncanonical spelling, exact/one-short limits, leftover
reclamation, and malformed/signed-minimum metadata. A cold-cache
10,000-character Unicode return drops from 241,295 to 546 host-VM instructions,
guarded below 1,000. Native storage, remaining generic measurement, full
language-owned self-reproduction, and actual Rust removal remain open.

The fresh checked-return strict probe still fails at the unchanged
500-million parent instruction ceiling, sampled through `instruction:` and
`labelIndex:` in `not:`. The sample does not prove a completed compiler phase;
full language-owned self-reproduction and the remaining migration gates stay open.

The checked-return release passes all 263 package checks, exact compiler/
package-bytecode reproduction, benchmarks, and isolated installation
verification. All 356 engine tests, 64 CLI tests, and 91-source typechecking
pass. Compiled HTTP smoke reports six requests and zero failures with model
hydration skipped; release audit, formatting, and diff checks pass. The full
compiler-in-ScalarVm probe remains failing, and no Rust provider was removed.
