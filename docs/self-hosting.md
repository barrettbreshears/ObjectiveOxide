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
emission.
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
The bootstrap compiler resolves relative `import` paths recursively before its
semantic and bytecode passes, with completed paths suppressed during that
compilation run. Import cycles, absolute paths, and parent-path traversal are
rejected before the compiler reads an unsafe dependency, and missing imports
are returned as compiler diagnostics.
The bootstrap bytecode mode fails closed for constructs that its `.oox`
lowering does not support yet, including nonliteral field defaults and unknown
static calls. It never emits partial bytecode for those inputs.
This is executable bytecode, not a summary, but it is intentionally a small
subset while bodies, calls, values, control flow, and objects are migrated into
`.oox`.

## Self-Compilation Gate

The compiler is not self-hosted until this command produces complete bytecode
for `compiler/ooxc.oox` within the configured compiler time budget:

```sh
./bin/oox bytecode compiler/ooxc.oox
```

The current compiler source is substantially larger than the executable subset
and does not complete this gate within a two-minute bounded local check. This
is an open compiler scalability and language-coverage requirement, not a
passing self-hosting result.

The first required foundation is the Objective Oxide `TokenBuffer` protocol.
Its contract is documented in `token-buffer.md`; a native language runtime
implementation is still required before the lexer can migrate away from token
text concatenation.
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
`declare function main`; host `oox-ir` summaries remain compatibility output.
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
