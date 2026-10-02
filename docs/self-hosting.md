# Self Hosting

Created by Barrett Breshears.

Objective Oxide should become self-hosted. The compiler entrypoint lives at:

```text
compiler/ooxc.oox
```

Run the current compiler path:

```sh
./bin/oox compile examples/hello.oox
```

Run the compiler-owned diagnostic contract:

```sh
./bin/oox test
```

Verified current behavior: compiler-owned top-level declaration scanning, source reading, tokenization, AST summaries, type
checking, first `oox-ir` summary output, bytecode summary output, and package
symbol index reading when a package index is available. This is a reporting
path, not yet a native compiler backend. The standalone bytecode interpreter
currently covers core functions, results, branches, returns, classes, fields,
and message dispatch; application and host-runtime instructions remain in
progress.

The bootstrap engine exists under `bootstrap/engine` so `.oox` files can run
today. It is not the user programming model, the standard library, or the
long-term compiler frontend.

`compiler/ooxc.oox` defines `CompilerBootstrap`, the language-level contract
implemented by `OxCompiler`. It covers source compilation, artifact emission,
lexing, and parser-owned JSON output. The contract is kept with the compiler
until the single-source build path links library imports. Protocol requirements
and implementing messages preserve declared return types in their artifact
nodes, and conformance validation rejects mismatched return types.

## Ownership Split

- `.oox` files define the language surface, standard library contracts, app
  framework, model APIs, compiler entrypoint, and examples.
- `.ooxh` files define harness profiles, available models, runtime settings,
  and repeatable project checks.
- The bootstrap engine loads and runs `.oox` while the self-hosting compiler
  matures.

## Compiler Path

The current and planned compiler path is:

1. Read Objective Oxide source through `File.read`.
2. Scan top-level declaration lines through `OxCompiler.scan` in `.oox`.
3. Tokenize source through `OxCompiler.lex`, then render its compiler-owned
   token stream into the legacy token report.
4. Parse source into Objective Oxide-owned syntax nodes through
   `OxCompiler.parseTopLevelJson`.
5. Lower tokens into first `oox-ir` summaries through `OxCompiler.lower`.
6. Type-check the currently implemented type, protocol, ownership, borrow, and
   async job checks.
7. Emit the first executable bytecode subset through `OxCompiler.bytecode`.
8. Future work: extend the compiler-owned scanner into a token stream, complete
   parser and type checker, and add a native backend.
9. Future work: replace the bootstrap frontend with `compiler/ooxc.oox`.

`String.firstLine`, `String.afterFirstLine`, `String.startsWith`, and
`String.isEmpty` make up the narrowly scoped bootstrap text ABI used by the
language-owned compiler. `String.isEmpty` is a borrowing query. They are
temporary execution support, not compiler
logic. The compiler source owns the declaration classification and recursive
scan; future bootstrap reduction replaces these ABI calls with standard-library
implementations as string and collection primitives become language-owned.

The declaration scanner is exercised through both the direct runtime and the
current bytecode VM by `examples/compiler-scan.oox`, including compiler-owned
lowering. The compiler entrypoint still needs configuration, package indexing,
file access, and later compiler stages that remain outside the VM host boundary.

The compiler also owns an initial lexical kernel for whitespace, identifiers,
numbers, quoted strings, line comments, message brackets, and single-character
symbols. It emits an explicit token stream and rejects unterminated quoted strings before the
bootstrap parser is invoked. The compiler reports `unterminated string literal`
for a newline or end-of-file before the closing quote. This behavior is covered
by a package harness.
Unsupported source characters are also rejected before the bootstrap parser,
for example `unexpected character \`@\``. Source locations, diagnostic recovery,
and the complete language token set remain the next lexer work.

The `compile` path no longer calls any bootstrap `Compiler.*` hook. Its legacy
`tokens` report is rendered from the Objective Oxide token stream, its
declaration-level `oox-ir` report is emitted by `OxCompiler.lower`, and its
syntax, semantic, and bytecode reports are owned by `.oox`. The `bytecode`
command now dispatches to the compiler's `.oox` bytecode-output mode instead
of calling the Rust host compiler directly. Package symbol indexing remains
package tooling, outside the compile-path contract. The Rust launcher and VM
are still temporary bootstrap dependencies.

`./bin/oox vm-bootstrap <source.oox>` exercises the supported bytecode subset
end to end through `compiler/ooxc.oox`: the compiler returns bytecode as a
value and the bootstrap VM executes that value. The existing `vm` command
still uses the legacy host compiler until its wider language coverage is
reimplemented in `.oox`.

The self-bootstrap regression command is:

```sh
./bin/oox vm-bootstrap compiler/ooxc.oox
```

It proves that the complete compiler source can emit an executable bytecode
artifact and that the bootstrap VM can execute it. This is not yet a zero-Rust
runtime: the launcher and bytecode VM are still Rust bootstrap components.
Package builds write `build/bytecode/ooxc.oox.ooxbc` through that same
Objective Oxide compiler path rather than the legacy host compiler. The release
runtime-boundary record fingerprints this artifact and identifies its producer
as `oox-bootstrap`; release audit rejects a missing or altered artifact.
Package bytecode and IR filenames preserve their source path so equally named
files from different directories cannot overwrite each other.
`./bin/oox vm-artifact <source.oox> [--harness <profile.ooxh>]` loads that persisted artifact, has it
compile the requested source, and executes the returned bytecode. Release runs
this path against `examples/hello.oox` and the typed clock/identifier fixture
after building the compiler artifact.

`./bin/oox verify-compiler-artifact` asks the persisted artifact to compile
`compiler/ooxc.oox` and requires the returned bytecode to exactly match the
persisted artifact. It also asks the artifact for the package source plan,
recompiles every declared package source, and requires each result to exactly
match its persisted bytecode artifact. Release runs this reproducibility check
before writing its manifest.

The bootstrap runtime regression suite also executes that artifact as a
compiler for `examples/hello.oox`, then runs the returned program bytecode.
That second-stage check proves the artifact can compile a separate program,
not merely start with its own source as input.

The compiler's `typecheck` report now reflects its owned semantic stage:
declaration uniqueness, declared type names, protocol claims, and protocol
selector contracts. The package-wide bootstrap type checker still enforces the
broader runtime language surface and remains a separate compatibility gate.

`OxCompiler.bytecode` now emits the VM's textual instruction format for
zero-argument functions with literal `println` statements. String, number, and
boolean literal arguments are supported, along with literal `return` values.
Supported literal `println` statements are emitted in source order before a
literal `return` in `main`. The compiler emits executable instructions and its
`entry` declaration, without a bootstrap-generated operation-count summary.
The subset also lowers `let name = <literal>;` to `store_local name` for
String, Number, and Bool literals, and supports that local name as a `println`
or `return` value.
It also lowers typed function parameters and calls with up to eight literal or
local arguments in local initializers, standalone statements, and return
values. Calls to declared functions are checked for arity and for mismatched
String, Number, and Bool literal arguments before bytecode emission. The same
check applies to local variables initialized from those literals. General local
function declarations retain their parameter bindings even when classes are
present elsewhere in the source unit.
inference remains a later compiler milestone. Declarations and calls with more
than eight parameters or arguments are rejected before emission.
Direct calls to undeclared functions are also rejected by the compiler before
they can become a VM error.

The bytecode subset lowers `if` and `if`/`else` branches when their conditions
are Bool literals, Bool locals, or calls to functions declared to return Bool.
Branch calls support up to eight literal or local arguments and receive the
same arity and literal argument-type checks as other calls. It emits the VM's
`jump_if_false`, `jump`, and compiler-owned unique `label` instructions
directly, including nested and sequential branches. `String.equals(left, right)`
is lowered as a Bool branch comparison with two String arguments.
`Number.isPositive(value)` is also lowered as a Bool branch check with one
Number argument. Other comparison expressions remain later lowering work.
Known non-Bool branch conditions receive a compiler diagnostic before bytecode
emission. This check uses the static intrinsic return ABI, so a String-valued
call such as `String.firstChar(value)` cannot become a VM-time branch error.
`String.startsWith(value, prefix)` and `String.equals(left, right)` follow the
same ABI and execute as Bool branch conditions in the bootstrap VM, including
the false branch of an `if`/`else` with local String arguments.
The expression subset also lowers `String.concat(left, right)` into a value
that can initialize a local, be printed, or be returned. Its two arguments
are validated as String values before bytecode emission, including in return
expressions.
`Json.object()`, `Json.array()`, and `Json.parse(source)` are also executable
bootstrap expressions. The bootstrap subset also lowers the JSON mutation and
read selectors used by `examples/vm-json.oox` into `send_local` and `send`
bytecode instructions.
The subset also executes `Result` construction, Result selector
sends, and Result-based branches. The lexer scans source one line at a time,
so generic Result annotations can reach the bytecode lowering path without
requiring one recursive call per source character.
The class subset now emits zero-argument class declarations, literal field
defaults, zero-argument object construction, declared message dispatch, and
`self.field` reads and writes. A field can also be bound to a method-local value
or passed directly to a declared function before subsequent calls or returns.
Class methods can copy a value from one field to another for object-local state
transitions.
Boolean `self` fields are valid conditions for compiler-owned `if` and `else`
lowering; fields declared with another type are rejected.
The same Boolean field conditions support compiler-owned `while` loops, backed
by the VM instruction budget for non-terminating loop protection.
Supported `String.isEmpty` conditions also lower into Boolean loop conditions.
Before emitting bytecode, the compiler applies the same compiler-owned call
arity, static argument-type, Boolean-condition, parameter-limit, and returned
call-type checks used by its artifact path. Invalid static predicates, including
`String.isEmpty(7)`, therefore fail before executable bytecode is emitted.
The executable compiler also requires exactly one `String.isEmpty` argument.
Known primitive locals supplied to `String.isEmpty` receive the same type check;
field expressions remain validated by the class-field bytecode path.
`Number.isPositive` follows the same executable contract with one `Number`
argument.
`String.equals` requires exactly two String arguments and validates both known
primitive local and literal operands before lowering.
`String.concat` applies the same two-String executable validation.
Declared function calls are validated against the bytecode compiler's own
parameter discovery, including both parenthesized and bootstrap-style parameter
forms. Known primitive local and literal arguments are checked against declared
parameter types before bytecode is emitted.
Literal field assignments and field-to-field copies are checked against the
declared destination field type.
The `compiler-bootstrap-vm-class`,
`compiler-bootstrap-vm-class-state`, and
`compiler-bootstrap-vm-class-write` harnesses verify that this lowering is
produced by `compiler/ooxc.oox` and executed by `vm-bootstrap`.
The subset also emits one-argument message selectors such as `setTitle:` and
binds their argument as a bytecode method parameter. It also emits multi-part
selectors such as `setTitle:withSuffix:` with parameters in source order.
Class initializers also lower into VM `init` blocks, so construction with
`let banner = Banner title: "Constructed";` can establish instance state.
Constructor arguments can read a surrounding method's `self` fields, enabling
object composition from existing state.
Multi-part initializers use the same source-order argument convention, such as
`Banner title: "Primary" subtitle: "Secondary";`.
Constructor calls are checked against the initializer arity by the `.oox`
compiler before bytecode is returned to the VM.
Declared message selectors are likewise checked against their arity before
bytecode is returned. This covers sends to local objects, message result values,
and stored `self` fields such as protocol delegates.
Protocol declarations are compiler-validated and omitted from runtime bytecode;
classes claiming a protocol still emit their concrete messages and can be run
through the bootstrap VM.
Class messages can dispatch through `self` fields, enabling a stored protocol
delegate to receive messages from another object at runtime. A `self` field can
also be forwarded as the argument of that delegate message or an ordinary local
object message.
Direct `self.field` reads and assignments are checked against the declaring
class before bytecode is returned to the VM.
Bracketed message sends are executable value expressions in local initializers
and return statements, so message results can compose through helper functions
and a surrounding method's `self` fields.
The bytecode subset also lowers declared function calls and supported static
calls directly inside `println` expressions.
Local tools are executable bytecode values: `Tool.register` requires a String
name and a declared function handler, `Tool.named` requires one String name,
and `Tool.available` takes no arguments. The `.oox` compiler rejects invalid
tool-call arity or a non-function registration handler before emitting
bytecode, rather than deferring those errors to the VM.
The bootstrap compiler resolves relative `import` paths recursively before its
semantic and bytecode passes, with completed paths suppressed during that
compilation run. Import cycles, absolute paths, and parent-path traversal are
rejected before the compiler reads an unsafe dependency, and missing imports
are returned as compiler diagnostics.
Source harness execution (`run`, legacy `vm`, and conformance source legs) now
uses the shared standalone CLI import loader, rather than parsing only the entry
file. It canonicalizes and deduplicates dependencies, omits library entrypoints,
and reports cycles, missing imports, and dependency parse errors. Standalone
source loading retains CLI filesystem semantics; package-boundary collection
continues using its declared-source checks. This loader is native bootstrap
infrastructure, not a new language-owned import implementation.
The standalone loader bounds each graph to 128 active source levels (including
the entry), 4096 canonical source files, 4 MiB per file, and 64 MiB combined
source bytes. Canonical aliases count once. It rejects nonregular sources,
caps each read at the per-file ceiling plus one byte, and checks byte budgets
before UTF-8 decoding or parsing. These native input limits do not cover the
separate declared-source package collector or the `.oox` compiler's traversal,
and do not establish parser allocation limits or filesystem I/O deadlines.
The `.oox` compiler now independently enforces 128 active import levels and
4096 distinct resolved path records, including the entry source. Its internal
`bytecodeLexWithImports:depthLimit:sourceLimit:` entrypoint permits positive
limits for focused verification. Each invocation resets graph accounting;
duplicates do not consume slots, and a failed dependency stops traversal and
returns no token result. A source harness and executable-compiler artifact tests cover exact
boundaries, exhaustion, invalid limits, deduplication, and re-execution.
Resolved path records are not filesystem-canonical identities. Compiler file
reads remain host-backed and lack pre-allocation source-byte quotas.
A driver colocated with the compiler exceeded the default 50-million-step
compiler budget during verification; artifact tests invoke the compiled methods
directly without raising that budget. Compiler-plus-driver compilation cost
remains a performance gate. The source harness driver and its input fixtures
are declared `media/` assets so they are available in an isolated install.
The shared `.oox` declaration/import name lookup now walks a local `TokenCursor`
instead of recursively slicing the remaining record string. A declared source
harness finds the final record and rejects a missing name across 4097 records
with call depth limited to eight. Executable-compiler artifact tests also check
large lists, empty records, CRLF boundaries, exact names, trailing-newline
behavior, and repeated calls. The local cursor leaves shared compiler scan
cursors untouched. This removes one recursive scan; it does not establish a
general compiler throughput guarantee or resolve the compiler-plus-driver
instruction-budget gate.
Call-argument scans now balance nested message brackets when computing arity,
and the second-argument scan balances both brackets and parentheses before
accepting an outer comma. Both walks are iterative. Source/executable-compiler
conformance checks cover nested messages inside static calls, and a diagnostic
fixture verifies an invalid outer second argument is not hidden by an inner
comma. Direct compiler-artifact checks cover 300 nested brackets, nested call
commas, missing separators, and repeated scans. This fixes delimiter boundaries;
it does not establish complete expression parsing or receiver-specific typing.
The valid nested-argument program is a declared package example, and the invalid
outer-second-argument fixture is a declared `media/` asset. Their harnesses can
therefore run from an isolated installed bundle, not only the development tree.
Call arity scanning now consumes complete dotted field chains as one argument,
and `self` argument lowering advances past every field it emits rather than
revisiting trailing fields. A declared package fixture covers chained Number
and String fields in ordinary function and intrinsic arguments, on both local
receivers and `self`. Source/native-bytecode/executable-compiler/scalar-runtime
checks compare results; direct compiler-artifact scanning also covers 300 field
segments. This does not add receiver-specific field/type validation or admit
calls on field values as static intrinsics.
The bootstrap bytecode mode fails closed for constructs that its `.oox`
lowering does not support yet, including nonliteral field defaults and unknown
static calls. Static calls are admitted only from the bytecode VM's explicit
intrinsic ABI, rather than merely by receiver name, so an unsupported call such
as `String.trim(...)` is rejected before emission. The compiler also checks
the declared arity for every admitted intrinsic, so calls such as
`String.firstChar(value, extra)` cannot become VM-time arity errors. It never
emits partial bytecode for those inputs. Known literal and local argument types
are also validated against the intrinsic signature, so
`String.firstChar(7)` fails in the compiler rather than in the VM.

The admitted runtime ABI includes `Config.get`, `Config.set`, `Harness.name`,
and `Harness.activate`. The `compiler-bootstrap-vm-harness-swap` harness proves
that a compiled program can mutate a runtime setting, activate a declared
harness, and observe the replacement setting through the bytecode VM.

`Clock.now` and `Id.new` are also bytecode intrinsics. The
`compiler-bootstrap-vm-clock-id` harness exercises both through nested typed
calls, proving that generated Number and String values can compose with the
existing intrinsic ABI.

`File.read(path)` and `File.exists(path)` are compiler-admitted bytecode
intrinsics with String and Bool result types respectively. SQLite
`Database.open`, `execute`, `query`, `migrate`, `transaction`, `backup`,
`restore`, `locator`, and `close` are also admitted through the compiler and
run in the bytecode VM. The
`compiler-bootstrap-vm-file-exists` harness verifies a Boolean local, printed
result, and typed return through the persisted compiler artifact. The
`compiler-bootstrap-vm-database` harness verifies a parameterized SQLite
create, insert, query, and close cycle through that same artifact. Database
selector arity is enforced during bootstrap compilation. The
`compiler-bootstrap-vm-database-migration` harness proves migration and
transaction execution through compiler-produced bytecode. The
`compiler-bootstrap-vm-database-backup` harness proves snapshot restoration.
`compiler-bootstrap-vm-database-transition` proves a guarded order transition
through compiler-produced bytecode.
`compiler-bootstrap-vm-database-checkout` covers compiled cart mutation,
checkout preparation, inventory reservation lifecycle, and customer-bound checkout lookup.
`compiler-bootstrap-vm-database-reservations` exercises explicit reservation and
release through compiler-produced bytecode.
The paired expiry and consumption harnesses verify automatic stock release and
payment-gated inventory consumption.
The payment event harness verifies idempotent provider event recording. The
final payment and refund harnesses prove that compiler-produced bytecode can
apply the provider-bound payment transitions, including reservation consumption
for a paid order.
The commerce webhook application is also compiled and executed through the
bootstrap VM with a declared local database capability. That path covers nested
declared-function calls used as static-call arguments, session validation,
audit recording, and payment-provider host-call signatures in the compiler ABI.

The local-model application is likewise compiled and executed through the
persisted compiler artifact with a declared local-vision harness. Its admitted
AI ABI covers model selection and lookup, embedding and image model status and
lookup, queued-job JSON serialization, and media MIME and base64 persistence.

Package builds use the native compiler only to seed `compiler/ooxc.oox` once.
The persisted compiler artifact then emits every package bytecode file,
including its own replacement. This prevents the emitted package artifacts
from silently taking a separate Rust lowering path.

Every artifact produced by that compiler begins with the versioned
oox-bytecode 1 module envelope. The header requires one module source identity
and records the resolved import paths in deterministic compiler order before
the executable declarations. The bytecode VM rejects unsupported envelope
versions, missing module identities, and duplicate or malformed import
metadata. It accepts the legacy headerless seed artifact only during bootstrap;
normal package output is always envelope-versioned. Compiler-produced headers
also record static host-call capabilities in canonical order. The VM validates
those declarations and can enforce a deployment allowlist through
`runtime.allowed_capabilities`. Compiler-lowered String, Number, and Bool
literals are stored in an ordered constant table and executed through
`load_const`; the VM validates both table entries and indices, including
class-field defaults. Compiler-produced headers also record each top-level
function's resolved source path and declaration line, including imported modules. Set
`runtime.debug_locations=true` to append that location to bytecode failures.
Instruction-level locations remain Phase 1 format work rather than an implied
claim of a complete module format.

`Api.new`, `Response.json`, `Response.text`, `Response.html`, `Response.redirect`, and `Response.status` are part of the executable bootstrap ABI. The
artifact can compile the server example, retain its `GET /health` function and
requested listener port after `main` returns, and dispatch that route through
the compiled handler to materialize its JSON response. `post:use:`, `put:use:`,
`patch:use:`, and `delete:use:` are also compiled, allowing CRUD endpoints in
the bytecode server subset. Compiled handlers
receive request values with `method`, `path`, `body`, and `header:` accessors.
`Response.status(code, body)` accepts codes from 100 through 599 and produces a
JSON response with that explicit status.
`Response.text(body)` and `Response.html(body)` preserve their source-runtime
content types in compiled routes, enabling plain responses and HTML pages in
the supported server subset.
`Response.file(path, contentType)` is also available to compiled handlers. It
keeps the source-runtime confinement to `media/` and reads the file only while
materializing the HTTP response.
`Response.redirect(path)` accepts only a safe local path and produces the
source-runtime `303` response with a `Location` header.
Compiled responses also support `[response withCookie: name value: value]`.
The VM applies the same `Path=/`, `HttpOnly`, `Secure`, and `SameSite=Lax`
cookie policy as the source runtime before the server writes the response.
Compiled request handlers can read a named cookie with `[request cookie: name]`;
the selector uses the same parser and name validation as source handlers.
They also support `[request form: field]` for form-encoded bodies and
`[request query: key]` for URL query fields. Route matching ignores the query
suffix while the handler receives the full request path for `query:` lookup,
with URL decoding shared by source and compiled handlers.
Routes may use colon-prefixed segment parameters such as `/articles/:slug`;
handlers read them with `[request param: "slug"]`. Matching requires the same
number of path segments, parameters must have identifier names and non-empty
values, and literal routes take precedence over parameterized routes.
Socket binding and network request parsing remain Rust host-runtime work, so
this is compiler and VM parity for server declaration and handler execution
rather than a zero-Rust server claim.
Intrinsic return types are likewise propagated through a nested argument, so
`Number.add(String.firstChar("oxide"), 1)` fails in the compiler rather than
deferring its String-versus-Number mismatch to the VM.
That inferred result is also used for typed function arguments and return
values, so `greet(Number.add(1, 2))` is rejected when `greet` requires a
String, and a Number-returning function cannot return `String.firstChar(...)`.
The artifact-producing compiler path and executable bytecode path apply the
same nested-expression rule, including locals initialized from an intrinsic
expression such as `let count = Number.add(1, 2);`. Declared function calls
also propagate their return type when used directly as a typed argument.
This is executable bytecode, not a summary, but it is intentionally a small
subset while bodies, calls, values, control flow, and objects are migrated into
`.oox`.

## Self-Compilation Gate

The compiler self-bootstrap gate is exercised by:

```sh
./bin/oox vm-bootstrap compiler/ooxc.oox
```

This emits complete bytecode for `compiler/ooxc.oox` and executes that artifact
through the bootstrap VM. The compiler worker has an explicitly larger stack
and bounded 8192-frame bytecode call allowance for this compilation workload;
ordinary bytecode execution retains the lower 16-frame recursion guard, sized
to reject recursion before the bootstrap VM exhausts a normal host thread
stack.

The runtime regression suite also runs the compiler artifact against
absolute-path imported function and class programs, including a cross-file
initializer whose argument is an imported function call, then executes the
returned bytecode. It also covers an imported generic-result program. This
proves that self-hosted import resolution and imported class-message dispatch
do not depend on repository-relative paths. The artifact regression also
executes the API example, including a class construction returned from a
function.

The Objective Oxide `TokenBuffer` protocol is the lexer and parser boundary.
Its contract is documented in `token-buffer.md`; the bootstrap runtime still
provides its current implementation while the zero-Rust runtime is built.
The bytecode entry point is explicitly `main`, even when helper functions occur
earlier in the source file.

For that literal return subset, the compiler validates that an explicit function
return type matches the returned value. For example, `fn main() -> String {
return 42; }` is rejected as `function main returns Number but declares String`.
A direct function call in a return expression is checked against the callee's
declared return type as well. Local values initialized from literals receive the
same return-type validation. A non-`Void` function must also contain a return
statement.

The first parser-owned stage consumes that token stream, validates declaration
name token kinds, and emits top-level import, function, class, and protocol
nodes with normalized names. It also recognizes `msg` declarations in class
and protocol bodies as flat member nodes. It emits an executable
`oox-bootstrap-ir-v1` JSON artifact containing the target, source path, lexer
stream, declaration nodes, and a compiler-owned `valid` decision for
declaration headers. Each node is structured JSON with `kind` and `name`,
rather than a formatted string. Function and message nodes preserve an
explicit return type when they declare one, and field nodes preserve their
declared `valueType`. Class nodes preserve their declared `protocols` list.
The artifact also includes compiler-owned declaration operations such as
`declare function main`. Build reports retain their `build/oox-ir/*.ir` paths
but use `oox-artifact-summary 1`, containing the source identity and exact
compiler-produced bytecode. They no longer run a separate Rust compiler pass.
The artifact is intentionally small while nested ownership, source locations,
and an Objective Oxide-owned artifact writer are implemented.

Class and protocol members are now structurally scoped in the artifact. A
class node carries its declared protocols and a `members` array containing
fields, initializers, and messages. A protocol node carries a `members` array
of message requirements. Function bodies and nested expression syntax are
currently skipped after their declaration boundary rather than lowered into a
full statement tree.

Malformed declaration headers receive a compiler-owned first-error diagnostic,
such as `expected function name`. Diagnostics do not yet contain source
locations or recovery suggestions.

Every compiler-owned lexical or declaration diagnostic sets the emitted
artifact's `valid` field to `false`, while retaining the partial declaration
tree for editor and build tooling.

The compiler also rejects duplicate top-level declaration names across
functions, classes, and protocols. Its artifact records `valid=false` and
`diagnostic="duplicate declaration <name>"` while retaining the parsed
declaration list for editor and build tooling. Compiler-owned syntax and
duplicate errors are emitted before compatibility calls into the bootstrap AST
or type checker.

Within a class or protocol, duplicate members with the same member kind and
name are rejected as `duplicate member <container>.<kind> <name>`. Fields,
messages, and initializers use separate member kinds, so an explicitly declared
field and getter may retain the same selector name.

Classes may claim protocols declared anywhere in the same compilation unit. The
compiler completes a protocol declaration prepass before it validates class
conformance, so forward declarations are accepted. A missing declaration is
reported as `unknown protocol <protocol> for class <class>`, while the parsed
class node remains available in the artifact.
Repeated protocol claims on the same class are rejected as `duplicate protocol
<class> <protocol>` before conformance validation.
For each declared protocol, an adopting class must implement every required
message. Missing requirements are reported as `class <class> does not implement
protocol <protocol> message <message>`.
When a requirement declares a return type, the implementing message must declare
the same return type. Mismatches are reported before compatibility type checking.
The compiler also compares message parameter type sequences, so a matching
selector with incompatible parameter types cannot satisfy a protocol.
Field, return, and message parameter types are also validated by the compiler
against built-in types and classes or protocols declared anywhere in the source
unit. An unknown name is reported as `unknown type <name>` before the bootstrap
type checker is invoked.
For multi-part messages, subsequent keyword labels are part of the protocol
contract and must match the implementing selector.
Message nodes expose `parameterTypes` and `parameterLabels` in the compiler
artifact when present, allowing editors and build tools to inspect the same
selector contract the compiler enforces.
The core harness type-checks `fixtures/compiler-protocol-selector-match.oox` to
verify that a matching multi-part selector remains accepted.

## Project Rule

New language-facing features should start as `.oox` or `.ooxh` files. The
bootstrap engine should only receive the minimum hooks needed to execute those
features until Objective Oxide can own them directly.
