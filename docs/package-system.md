# Package System

Created by Barrett Breshears.

Objective Oxide projects use `oox.pkg` to declare the app, source files,
harnesses, and model dependencies.

## Experimental Native Import Admission

`oox-package-imports.oox` is a reporting component, not the default package CLI.
It accepts the same explicit source grants as native source admission and config
keys `package.operation` (`plan` or `admit`) and `package.input` (manifest grant).
Admission normalizes relative imports within the logical root, requires declared
membership independently for the package and each linked set, rejects cycles and
returns ordered dependencies. Comments and string data are not imports. Invalid
lexical characters, import syntax and delimiter pairs reject; this is not full
source syntax or semantic validation. Logical normalization does not prove
filesystem canonical identity or alter the compiler's own import resolver.

Reports use `native-package-import-admission`, format version 1. Successful
`inventory` fields are `kind`, `formatVersion`, `sourceInventorySha256`, `imports`,
`scopeRoots` and `scopeOrder`; maps use newline-separated logical paths. The
`inventorySha256` hashes canonical JSON with UTF-8 ordered keys. Rejections have
only `kind`, `formatVersion`, `valid` and `error`. Bounds are 4,096 unique edges,
64 dependency levels and 16,384 visits, in addition to source-admission limits.

Run `node scripts/native-package-imports-smoke.mjs <trusted-native-image>` for
focused optimized/sanitized cases plus the real repository gate. The latter
now passes on macOS and offline Linux ARM64 within the unchanged instruction budget. `--fixtures-only`
runs conformance alone and explicitly reports that repository imports are unverified.
Native bytecode emission and lowering use separate stage budgets, matching the
launcher's build pipeline; combined `compile` remains a failing budget gate.

`--diagnose-repository` additionally bisects repository source prefixes to locate
instruction-budget exhaustion. It uses the normal optimized/sanitized executable
and limits, and only tolerates the expected omitted-dependency scope refusal
after prefix scanning. It records the last prefix scanned within budget, first
budget-failing prefix and whether the boundary source alone fits. This probe is
not package admission and reports `repositoryImportsValidated: false`. It deliberately
fails when the old budget failure no longer reproduces; use the default smoke
for acceptance in that case.

The compiler's `lexImports` projection uses the same cursor lexer, comment and
escape rules and error tokens as normal lexing. It retains delimiters and import
tokens, raw path strings, and the immediate next token needed to reject malformed
imports. It omits unrelated payloads/punctuation and caps candidate identifiers
at seven characters; longer names cannot be confused with `import`. Normal `lex`
resets projection state, and the projection resets its state on return. Registered
`compiler-import-lexer` checks compare the projection with a normal-lexer oracle
and verify reuse on host/bootstrap VM and native optimized/sanitized binaries.

## Commands

### Experimental Native Entry Graphs

`oox-package-entries.oox` supplies a separate explicit-grant `plan`/`admit`
component using the same `package.input`/`package.operation` contract. After full
source/import admission it resolves one dependency-first graph per declared
application/example root, within package source membership. Library/compiler
roles and linked-only members are not roots. Each graph includes only reachable
imports and its root, with repeated imports/diamonds deduplicated. All package
imports must still be valid, including those in unreachable libraries.

A successful `native-package-entry-admission` version-1 report has `valid`,
`error`, `inventory`, `inventorySha256` and `entryGraphsResolved` (true only when
at least one entry exists). `entryCompilerChecksExecuted`, `entryTypecheckExecuted`,
`packageTypecheckExecuted` and `defaultRustHostRemoved` remain false. The inventory
binds `importInventorySha256`, normalized `imports`, `entryCount` and an `entries`
map keyed by logical root path. Each record has `role`, `order` and `sourceCount`.
Its digest uses canonical UTF-8 key-ordered JSON. Failed reports expose only
kind/version/valid/error. Consumers must check `valid` and must not infer semantic
validation, executable entry selection or authenticated provenance from graph
resolution. The separate entry checker below performs imported `main` filtering.

Run `node scripts/native-package-entries-smoke.mjs <trusted-native-image>` for
optimized/sanitized isolation, roles, diamonds, rejection/recovery, hash/order
checks and the complete repository's entry closures. The stages share a single
successfully admitted declaration; rejection clears cached state. Key hashing
memoizes at most 256 keys and preserves uncached/collision behavior. Existing
source/import/traversal/runtime limits are unchanged.

### Experimental Native Entry Compiler Checks

`oox-package-entry-check.oox` checks one explicit entry closure per invocation.
First run the graph admission component, require `valid`, verify its inventory
digest, and select that root's dependency-first `order`. Grant that exact text as
`package.order`, set config `package.entry` to the root, and grant the same source
snapshots by logical path. The checker requires a nonempty root at the end of
the order, rejects duplicate members and missing grants, and uses a fresh compiler.
It strips top-level `main` functions only from imported members, retaining root
`main` and class methods named `main`. Other imported declarations still undergo
the existing linked compiler's syntax, duplicate/type/call, lexical-local and
definite-assignment checks. A root without a top-level `main` rejects. These are
supported compiler checks, not full source typechecker or entry-signature parity.

A successful `native-package-entry-check` version-1 report includes a canonical
`inventorySha256` and inventory with `entry`, exact `order`, `sourceCount`,
`sourceBytes`, pre-filter `tokenBytes`, and per-logical-path `sourceSha256` values
over the actual UTF-8 snapshots read. Compare these hashes to the admitted
snapshots before accepting the pipeline. Failures contain only kind/version/valid/error;
native grant/path/resource failures can instead terminate the process, so callers
must also require successful exit and complete JSON output. Optional `package.again`
exercises a second order on the same checker, using the same root and grants.

`entryCompilerChecksExecuted` is true on success. `entryGraphAdmissionVerified`
is always false: this stage consumes supplied order rather than revalidating
manifest membership/import edges, and raw unchecked order is not package acceptance.
`entryTypecheckExecuted`, `packageTypecheckExecuted`, and `defaultRustHostRemoved`
remain false. A caller must require graph admission and matched source hashes;
source hashing alone is not authenticated provenance. Unreachable libraries are
not semantically checked by this stage. The default package dispatcher is unchanged.

Splitting the stages avoids the compiler instruction-budget exhaustion encountered
when embedding both operations in the graph component. No runtime cap was raised.
The checker bounds source count at 256 and source/token bytes independently at
4 MiB; the existing grant, token-buffer, arena and instruction limits also apply.
The entry smoke above builds both stages with the current standalone compiler,
tests their optimized/sanitized pipeline and checks selected real repository roots.
All repository graphs resolving does not mean all repository entries typecheck.

### Entry Evidence Binding

`scripts/native-package-entry-results.mjs` exports `verifyEntryResults` for
already-collected successful native process reports. The graph component also
accepts `package.operation` values `sources` and `imports`, exposing its existing
source/import admission stages independently without changing graph admission.
Collect those reports, graph admission and compiler checks from successful exits
with complete bounded JSON output and the same captured manifest/source bytes.
The verifier accepts `manifestBytes` (Buffer), `snapshots` (Map of logical paths
to Buffers), `plan`, `sourceAdmission`, `importAdmission`, `graphAdmission`, and
`entryChecks`. The supplied plan must come from the trusted native declaration
stage for that manifest; this verifier does not independently parse declarations
or re-lex import edges and cannot authenticate report producers.

It verifies canonical inventories, manifest/source bytes and membership, source
sizes/counts, source-to-import and import-to-graph digest links, identical import
edges, per-entry role/closure/postorder, and exact checker root/order/count/hash
binding. Unknown or duplicate checks, changed snapshots, mismatched inventories,
cycles, linked-only entry imports and overclaimed flags reject.
Entry checker reports and their inventories also require the exact version-1
field sets emitted by `oox-package-entry-check.oox`. Unknown fields reject even
if the inventory is correctly resealed or an extra readiness flag is false.
Unsupported production/authentication claims cannot be silently ignored in
admitted checker evidence; schema extensions require explicit verifier support.
This strictness does not authenticate the producer or replace byte/snapshot
binding. Traversal keeps
the 64-depth/16,384-visit bounds, and source/count budgets remain unchanged.
Canonical serialization preserves UTF-8 ordering even for integer-like JSON keys;
ordinary JavaScript object insertion order is not sufficient for that case.

Complete coverage of the supplied plan is required by default. Explicit
`requireComplete: false` supports diagnostics only: the result lists
`inventory.pendingEntries`, counts checked roots and keeps aggregate
`entryCompilerChecksExecuted` false while any root is missing. Empty packages
also do not count as compiler execution. Successful evidence reports bind all
parent digests and individual checker digests in a new canonical inventory, report
`verificationRuntime: "node"`, and never claim authenticated provenance, full
typechecking, default Rust removal or production acceptance. Native stage reports
are not mutated. This is an evidence-consistency boundary, not a native package
dispatcher or signature/physical-file identity check.

### Repository Entry Sweep

Run `node scripts/native-package-entries-smoke.mjs <trusted-native-image>
--repository-sweep` to attempt every declared repository application/example
closure after successful native source/import/graph admission. The additional
sweep runs only the optimized checker. The existing sanitizer fixture and
three-repository-root checks still run; this is not all-entry sanitizer coverage.
Each sweep process has a 20-second wall-clock deadline and two-MiB output ceiling,
on top of the unchanged native instruction/grant/token/arena limits.

`repositorySweep.inventory.attempts` records each root as `accepted`,
`compiler-rejected`, `process-failed`, `timeout`, `invalid-output`, or
`evidence-rejected`. Exit failure, signal, timeout, stderr, malformed/non-UTF-8
output, duplicate JSON reports and incorrect report kinds/flags cannot count as
accepted. Compiler rejection requires the exact structured rejection contract;
a process failure is not classified as a source-language rejection. Accepted
reports must also pass the source/import/graph/check evidence verifier.
Failure diagnostics are bounded to 2,048 characters. Records use safe own keys.

The sweep's canonical inventory binds the entry graph and accepted evidence
digests, attempted count, per-root outcomes, grouped counts and pending roots.
Attempted coverage is not accepted coverage. Aggregate compiler coverage is true
only when every root passes; full typechecking, default Rust removal and production
acceptance remain false regardless. A completed diagnostic sweep can exit zero
with rejected entries: consumers must inspect the sweep counts and pending list.
Timing/resource outcomes are specific to the tested platform and contention,
not evidence that the corresponding source is invalid or unsupported everywhere.

The supported compiler's builtin-type catalog now recognizes `SourceCursor`,
`TokenBuffer`, `Function` and `Response`, matching those existing entries in the
host catalog (`collect_known_types` in `bootstrap/engine/src/runtime.rs`). This
applies to function parameters/returns and borrowed method arguments without
requiring fake source declarations. Exact name matching, unknown-type diagnostics
and argument-type checks remain active. The catalog change is not complete builtin
API, ownership, method inference or source typechecker parity.
The catalog also recognizes `TokenCursor` and `Request`, with the same typed
parameter/return/borrow and mismatch/lookalike policies. Object is now also
recognized with directional compatibility in supported argument, return and
field checks: expected Object accepts any inferred actual type, but actual Object
does not satisfy narrower expected types. Missing-return and undeclared-type
checks remain active. Declared Object-valued call results are tested in negative
String contexts; inference from arbitrary parameter expressions remains a known
gap. This does not imply complete source assignability or ownership parity.

Entry token merging uses 16,384-row chunk buffers to preserve complete lexical
order beyond the per-buffer 65,536-row native limit. Chunks use exactly one
newline separator, with no empty tail or trailing newline at exact boundaries.
Source/token byte, grant, instruction and arena ceilings still apply; imported
main filtering and compiler validation are not bypassed. This removes the
aggregate buffer bottleneck, not every later large-closure limit.

For stress diagnostics only, a reserved `package.merge-policy` text source grant
containing an integer from 0 through 65,537 enables token generation/joining.
It returns `native-entry-token-buffer-policy` with `tokenCount`, `tokens` and
`entryCompilerChecksExecuted: false`, not a native entry compiler report. Do not
use that reserved logical path as a package source or treat this output as entry
acceptance. The ordinary checker still uses only its existing `package.entry`,
`package.order`, optional `package.again` and source snapshots. The smoke tests
compare complete distinct token sequences in optimized/sanitized builds.
The shared current-compiler builder labels child failures by stage: seed build,
source emission, bytecode lowering, C compilation or self-reproduction. The
wrapper retains the original error as `cause` (including process error codes
and signals), stops immediately and does not retry. Snapshot integrity and
exact self-bytecode checks remain mandatory; stage attribution does not relax
timeouts, capture limits or native admission requirements.
The diagnostic invocation also supplies a configuration grant such as
`--config package.entry merge-policy`; native capability admission still requires
that grant even when the diagnostic branch does not read it. Final stress runs
pass all nine boundaries on both optimized and sanitizer binaries (18 cases per
platform). Large repository closures now get past merging but can still fail the
unchanged JSON-container or instruction budgets during compiler validation.

The linked compiler declaration pass now suppresses unused function/member JSON
nodes while preserving declaration/type/member/selector/protocol registration.
Class/protocol containers remain allocated and native resource caps are unchanged.
The mode is restored before returning diagnostics; shared policies verify normal
AST output before/after success and rejection and preservation of prior ASTs.
Final ARM64 sweeps on macOS and Linux get all five formerly JSON-container-blocked
roots to structured diagnostics: four duplicate compiler selectors and one missing
String return. Acceptance remains 85/119, with 15 compiler rejections and 19
instruction failures. This is reduced allocation, not full semantic acceptance.

### Experimental Native Linked Compiler Checks

Declared nullary class values are inferred only during function-return checking.
The class registry is built/reset during existing type registration; initialized
locals and parameter types take precedence over class fallback. Ambiguous repeated
initializer names remain unknown. The return-only mode restores after accepted
and rejected checks. Ten shared policies cover mismatch/matching/alias returns,
binding precedence, forward declarations, arity errors, Object and registry reset.
Three field assertions verify LF/CRLF and absent declarations; no-class inputs avoid
field scans. Final ARM64 linked samples and entry sweeps pass verification on both
platforms; entry acceptance remains 86/119 with 33 pending. Host/bootstrap policies
and retained-image smokes do not establish complete semantic parity or production
readiness. Existing caps and deadlines are unchanged.

Labeled constructor expressions (ClassName label: value) now infer their nominal
head type before local lookup. Direct/local/alias top-level function returns and
nested returned expressions can reveal mismatches instead of remaining unknown.
Nine shared policies cover invalid and matching returns plus existing Object
acceptance and valid separate-branch repeated names. Repeated initializer names
remain unresolved rather than borrowing the first binding's type; this is not full
lexical binding/type resolution. The pre-fix host/bootstrap harness fails on a missing Card-versus-String
diagnostic and the corrected harness passes. This is expression type inference,
not zero-argument constructor disambiguation, complete constructor argument
validation, method-body inference, ownership or general assignability.

A same-named initializer is not automatically a self-reference:
explicit function-call and labeled-constructor syntax can supply a type. The
function-call initializer path uses the existing current-source declaration
context during return validation, including differently named locals and aliases.
Ordinary argument inference still uses its caller-supplied source. Bare
same-named values, member expressions and alias cycles remain
unresolved; this is not complete lexical shadowing or assignment inference.

Return-header type discovery scans iteratively rather than consuming one call
frame per token. It retains the same first-arrow rule, base-identifier result,
empty/malformed-type result and opening-body/semicolon boundaries. Long headers
therefore do not require a higher call-depth allowance. This does not add full
generic assignability or borrowed-return inference.

The declaration parser's no-argument `skipBlock` reads each token directly from
its existing string cursor instead of calling `hasCursorToken` and `nextToken`
and copying a temporary token. The opening brace is already consumed on entry;
depth, exact brace-token matching, closing-boundary remainder and exhausted-input
behavior are unchanged. Tokens do not escape the loop. Ordinary `nextToken` and
the separate cursor-taking block skipper retain their existing behavior.
The nonescaping `consumeBlockStart` and `skipDeclarationEnd` scans use the same
direct string-cursor approach. Opening-brace, semicolon, nested-body and
exhaustion boundaries retain their previous cursor/flag/depth behavior. Other
parser token consumers still use the normal copying helper when tokens escape.

Linked return traversal reuses a snapshot of the already captured indexed
function scope (header plus bounded body). It no longer allocates a second
TokenBuffer or scans/copies the same body with a separate functionBodyTokens
collector. Two selected-function checks and three shared assertions verify nested
parameter returns, later-function exclusion, active-scope cleanup and checking the
later bad function when selected. Existing semantic and AST-preservation policies
remain in place. This eliminates duplicate collection work without raising caps,
not full inference, ownership, all-path return analysis or complete entry coverage.

Function return inference now initializes a separate indexed local scope for
each function in declaration and linked returned-expression validation, clearing
the active scope afterward. Same-named locals/parameters in another function
cannot supply the active function's inferred return type. Nine shared policies
cover valid order permutations, false rejection, missed local mismatches and
parameter returns plus checked-callback witness changes/recovery on a reused
compiler. Declaration witness lookup uses the current program source. The pre-fix
local-scope harness fails both host/bootstrap checks
and the corrected harness passes. Constructor/complex-expression inference,
lexical shadowing of inferred types, ownership and all-path return analysis
remain incomplete. No Response alias or permissive assignability rule is added.

Explicit method/protocol return declarations now use the recursive signature
parser in validation mode. Nested names and generic arities validate just as
parameters do; separate conformance records retain full generic/borrow/mutability
return identity. Unannotated protocol returns remain unconstrained. The collector
resets on each message. Normal AST return metadata and ordinary signature emission
are unchanged. Twelve shared policies cover mismatches, unknown nested names,
invalid arities and matching/unannotated controls. This does not prove complete
returned-expression inference, general assignability, ownership or Job transfer
safety. Three identical conformance-metadata lookups now share one helper.
That helper uses paired TokenCursors for record/value columns instead of
recursing once per record. Both cursors preserve empty rows, so omitted return
types and empty parameter/label columns remain aligned. Exact first-match
selectors, short value tables, CRLF and missing-row behavior are unchanged.
Lookup depth no longer grows with the message inventory. Requirement validation
also iterates over aligned protocol, message, return-type, parameter-type and
label cursors; blank rows and short columns retain their original meanings.
It checks every requirement in order, skips unrelated protocols, treats omitted
return annotations as unconstrained and preserves the first diagnostic in each
existing mismatch category. Requirement count no longer grows this traversal's
call depth. Protocol claim traversal now iterates over paired claim/container
cursors as well, preserving blank and short container columns, first unknown
protocol errors and dispatch of every known claim to requirement validation.
Depth no longer grows with claim count in this pass. These changes do not
establish general type assignability, ownership or full conformance parity;
other compiler passes retain their own resource limits.

Parameter/argument arity counting also uses a TokenCursor instead of one recursive
call per row. Existing count prefixes, empty rows, CRLF, unterminated final rows
and saturation at nine are preserved. Eight remains the supported argument limit;
long lists now reach the existing over-limit diagnostic without exhausting this
helper's call depth. Other declaration and argument traversals retain their own
resource limits; this is not unrestricted signature-size acceptance.
Function parameter-limit validation also walks the declaration-name inventory
iteratively. It still validates every supplied row in order and preserves the
first over-limit diagnostic or an existing diagnostic. Empty rows, duplicate
names, missing declarations and cached signature lookup retain their behavior.
Call depth no longer grows with the number of names in this traversal.
Parameter-name extraction now iterates over both the prefix before the first
opening parenthesis and its parameter rows. It retains trailing newlines,
duplicates, empty names, first-closing-parenthesis termination and the existing
single type-token skip after a colon, including malformed/truncated inputs.
This does not introduce a new type parser or relax the eight-argument limit.
Long lists can reach that diagnostic at default call depth; other declaration,
generic parsing and emission passes retain their own resource limits.
The bytecode signature helpers reuse these same bounded parameter-name extractors
instead of maintaining duplicate recursive scans. Their public selectors and
exact newline-delimited outputs remain unchanged, including malformed token
behavior. This reduces duplicate compiler bytecode without changing signature
typing, parameter limits or the separate parameter-instruction emitter.

Protocol comparison retains complete canonical parameter types from the existing
selector parser in separate conformance metadata. Generic arguments (including
nested Result/Job types), borrowed/value identity and mutability are compared
exactly. Semicolons delimit complete parameter records; the collector resets for
each message, including zero-argument messages. Eight shared policies cover these
mismatches and matching controls. Normal AST parameter metadata is unchanged.
This does not prove general assignability, ownership, Job transfer safety or full
source typechecker parity.

Method/protocol parameter type parsing now validates every nested generic type
identifier against the declaration pass's known-type registry. The existing
signature parser has an explicit validation mode propagated through recursion;
declaration selector parsing enables it, while ordinary signature emission keeps
the non-validating entry point. Eight shared policies cover unknown first/second
arguments, nested and borrowed unknowns, later parameters, known arguments and
forward-declared classes. Declaration validation also counts recursive type
arguments: Result requires two, Job requires one, and other known types reject
arguments. Twelve additional policies cover bare, nested, borrowed and later
invalid arities, a valid nested Job/Result control and prior unknown-name errors.
General compatibility, Job transfer safety, ownership and other
declaration positions remain separate gaps.

Declaration selector construction now consumes the complete parameter type using
the existing `bytecodeSignatureType` parser. Generic argument identifiers can no
longer become the next selector label; borrowed/mutable and nested generic types
are consumed before scanning subsequent labels. Six shared policies cover valid
generic overloads, nested/borrowed headers, wrong following labels and duplicate
selectors. Normal AST message names are unchanged. This fixes selector boundaries,
not complete generic compatibility. Conformance metadata now retains full
parameter identity; normal AST metadata still retains base types.

Protocol requirements and class conformance records now use complete selectors,
not base names. Lookup distinguishes zero/one-argument selectors and subsequent
labels, so a differently labeled sibling method cannot satisfy a requirement or
mask a matching method's bad types. Missing-selector diagnostics include the full
selector; a label mismatch now reports a missing requirement. Matching selectors
undergo complete parameter-identity and explicit return-identity checks.
Eight shared policies cover declaration-order permutations, multiple labels,
wrong/missing selectors and wrong matched parameter/return types. Normal AST
message names are unchanged. Parameter identity is retained for conformance,
but complete ownership/signature parity is not proved.
Selector construction consumes supported generic headers as well; complete
generic argument/type/ownership validation remains a separate open gate.

Method/protocol parameter declaration scanning now uses a TokenCursor rather than
recursive remaining-String copies. It stops at exact return-arrow/body/semicolon
tokens and retains the base type after `&` and optional `mut`, so unknown borrowed
types no longer bypass validation. Comma-separated declaration/AST parameter-type
metadata includes borrowed base types; separate conformance records retain full
parameter types. Eight shared policies cover unknown immutable/mutable borrowed types
in classes/protocols and later parameters, matching known types and mismatches.
Borrow/mutability modifiers and generic arguments are not preserved by this
metadata; this is not borrow/ownership or complete protocol signature parity.
No native budget or grammar/capability limit is raised.

The final static-call emitter fallback now records
`unsupported bootstrap bytecode static call emission` through the existing
first-error helper instead of silently returning empty bytecode. A static call
can pass the signature whitelist yet lack an emitter (for example Session/Audit
calls); validation alone is not implementation. Such calls now reject linked
checking and ordinary bytecode generation, rather than dropping a statement or
initializer and later reporting a misleading missing local. Nine shared policies
cover declarations, standalone calls, returns, conditions, class initializers and
messages, earlier provider-error preservation and an unaffected supported String
call. The diagnostic is deliberately constant to stay within native compilation
budgets; it does not identify the callee. This does not implement missing providers,
change capability/security policies or prove that every earlier emitter path is
complete. Calls with existing provider-specific errors keep those diagnostics.

The commerce bootstrap harness now expects this compilation rejection and retains
a host typecheck control. It does not execute partially emitted handler code or
claim bootstrap commerce support. The focused harness passes both checks and the
full package suite passes 385 checks. Optimized ARM64 repository sweeps remain at
86/119 accepted, with two compiler rejections and 31 instruction failures; commerce
now gets the unsupported-emission diagnostic. Session/Audit emitters remain missing.

Function return-presence scanning now visits nested branch/loop braces instead of
skipping those blocks. One numeric depth state starts at the function body opener
and stops at its matching closer, so a later function's return cannot satisfy an
earlier function. The scanner consumes each visited token once, does not recurse
and does not increase any native resource cap. Seven shared semantic policies
cover nested branches, loops, missing returns, later-function exclusion and wrong
nested return types. The legacy nested-only presence expectation is updated to
true; top-level literal-type inference remains unchanged. Separate returned-
expression checks still reject inferable mismatches. This is return presence,
not all-path return analysis, unreachable-code reasoning or full type/ownership parity.

Duplicate message declarations are now keyed by the complete selector, including
the first argument colon and subsequent argument labels. `next` and `next:` are
distinct, as are `form:` and `form:bytes:`. Parameter variable names, parameter
types and borrow modifiers do not distinguish selectors, so re-declaring the same
selector still rejects. The selector scan stops at the return arrow, body opener
or protocol semicolon and leaves normal AST names unchanged. Field and initializer
duplicate checks are unchanged. Protocol conformance matching also uses full
selector keys, followed by the existing base-type/explicit-return comparisons.
This does not establish full method typechecking or borrow/ownership parity.

An omitted protocol return annotation no longer rejects an implementation solely
because that implementation declares a return type. Only the local comparison
value is normalized for this case; declaration/AST metadata is not changed.
Explicitly annotated native protocol returns still require an exact return-type
match. Parameter type/label matching, missing requirements and unknown-type
validation still run. Ten shared policies cover unspecified String/Number/Json
and unannotated implementations plus explicit return mismatch, parameter/label
mismatch, missing methods and unknown implementation types. This preserves the
native explicit-return policy without claiming full host protocol grammar/type
parity, overloaded conformance lookup or borrow/ownership compatibility.

`oox-package-linked.oox` is an explicit-grant reporting component, not the default
package typecheck command. Config keys `package.operation` (`plan` or `admit`) and
`package.input` use the existing native admission driver contract. It first admits
the manifest, snapshots and full import graph, then merges each explicit linked
set's dependency order, removing imports but retaining all entry points. It uses
the `.oox` compiler's declaration/call/return/condition and bytecode-body checks,
plus function-parameter type and direct-call resolution checks. It does not
establish full typechecker parity or validate all individual/core entry graphs.
It also validates generated `load_local`/`send_local` names per function, method
or initializer using parameters/stores and implicit method/initializer `self`.
Library-only sets now generate bodies without a synthetic entry; ordinary file
compilation still requires an entry. Bytecode error sentinels are not acceptance.
Frame names include all stores; that frame-wide check alone does not prove source
declaration order, definite assignment, block scope or ownership.
Generated-frame definite assignment is now additionally checked over reachable
IR: initial parameters/`self`, stores, both conditional successors, intersecting
joins, backedges and return termination. Local reads/receivers must be initialized
at the converged node. This does not prove ownership or initialized fields.
Analysis is bounded to 4,096 frame rows
and 16,384 updates, and does not constant-fold branch conditions.

Linked body generation additionally checks instruction operands against locals
visible before each supported source statement. A new `let` binding is added
only after checking its initializer; an existing outer binding remains visible
there. Assignment targets must already be declared. Branch/loop bodies inherit
outer names and restore them on exit, preventing child declarations from leaking
to siblings, later statements or conditions. Conditions are checked in the outer
scope and bodies independently. The checking mode resets after body generation
and is not enabled by ordinary compilation. This does not establish runtime
shadow-slot isolation or full source typechecker parity.

Successful `native-package-linked-admission` version-1 reports include `valid`,
`error`, `inventory`, `inventorySha256` and explicit coverage flags.
`linkedCompilerChecksExecuted` is true only for at least one checked set;
`linkedTypecheckExecuted`, `packageTypecheckExecuted` and `defaultRustHostRemoved`
remain false. The inventory binds `importInventorySha256`, `linkedSetCount` and a
`sets` map (`linked/0`, etc.) with each set's source `order`, `sourceCount` and
`tokenBytes`. Its digest uses canonical JSON with UTF-8 ordered keys. A failed
report has only kind/version/valid/error and no partial inventory. Consumers must
check `valid`, not only process status, and must not infer complete typechecking
from these partial compiler-check reports. `tokenBytes` is the sum of per-source
normal lexer output byte lengths before import removal, excluding inter-source
join separators, and is bounded to four MiB per set. Existing
import/snapshot/runtime limits remain unchanged.

Run `node scripts/native-package-linked-smoke.mjs <trusted-native-image>` for
optimized/sanitized cross-file checks, strict rejection/scope isolation, recovery,
same-instance compiler policy and the actual repository linked set. The registered
`compiler-linked-policy` harness also checks host/bootstrap-VM behavior.
That full compiler harness uses depth 128, matching the native compiler profile.
The separate `compiler-return-scan` harness uses the default depth 16 to verify
500-token iterative return scans and nested/outer-body behavior.

Create a new app directory with a package file, source file, harness, and
README:

```sh
./bin/oox new my-app
```

Build every source listed in `oox.pkg`. A build runs the complete package
typecheck first, including linked core validation:

```sh
./bin/oox build
```

Run every declared project harness. Add focused regression harnesses to
`oox.pkg` so they are part of the package gate, rather than requiring manual
execution:

```sh
./bin/oox test
```

Type-check every package source:

```sh
./bin/oox typecheck
```

The package typecheck also validates core package symbols across library and
compiler sources so duplicate names are caught before release. It checks those
core sources as one linked graph while excluding their independent `main` entry
points. Examples remain independently runnable unless placed in a
`typecheck_set`.

Type-check linked sources together:

```sh
./bin/oox typecheck-set examples/cross-file-shared.oox examples/cross-file-main.oox
```

Validate package sources, harnesses, main app, and local model paths:

```sh
./bin/oox doctor
```

Generate a project documentation index:

```sh
./bin/oox docs
```

Generate the package symbol index used by compiler and editor tooling:

```sh
./bin/oox symbols
```

Generate editor metadata for Objective Oxide tooling:

```sh
./bin/oox lsp-info
```

Run the editor protocol loop:

```sh
./bin/oox lsp --stdio
```

Format package source, manifest, and harness files:

```sh
./bin/oox fmt
./bin/oox fmt --check
```

Run formatter check, doctor, typecheck, build, test, and write a release
manifest. This validates package artifacts locally, but does not claim staging
load evidence:

```sh
./bin/oox release
```

Create a local install image with a command launcher and runtime boundary file:

```sh
./bin/oox install
```

Run package load tests against the served app:

```sh
./bin/oox load-test
```

Package source declarations must be unique and use the `.oox` extension. The
manifest parser rejects duplicates rather than silently collapsing them, so
source roles and release artifacts always describe one unambiguous graph.
Harness declarations must use `.ooxh`, and profile and model names must be
unique so the active runtime configuration cannot be selected ambiguously.
When present, `main` must be a declared `.oox` package source.
Within one package or profile scope, setting and secret keys must be unique and
cannot overlap. A selected profile may still intentionally override a package
setting or secret of the same name.

Use `asset` to declare a deployable static file used by `Response.file`:

```text
asset "media/site.css"
```

Assets must be unique relative files under `media/` without parent-directory
segments. They are included in the package digest and installed bundle; install
and release audit verify that every declared asset is present.

Run the package security audit:

```sh
./bin/oox security-audit
```

After running `load-test` against the intended staging origin, audit the release
artifacts and report references. This is the certification step and rejects
stale or missing load evidence:

```sh
./bin/oox release-audit
```

Start the app declared by `main` with the `serve_harness` profile:

```sh
./bin/oox serve
```

Compile one source file:

```sh
./bin/oox compile examples/hello.oox
```

Emit bytecode for one source file:

```sh
./bin/oox bytecode examples/hello.oox
```

For a source with imports, `bytecode`, `run`, and `vm` all resolve the same
import graph before producing or executing the entry-point program.

Run one source file through the bytecode VM path:

```sh
./bin/oox vm examples/hello.oox
```

## Native Manifest Admission

`runtime/native-package-manifest.oox` owns a bounded, executable admission
contract for the package DSL. It emits a version-1 `native-package-admission`
JSON report. A successful report contains `valid: true` and `graph`; rejection
contains `valid: false` and a line diagnostic, with no partial graph. The driver
is a reporting component, so consumers must check `valid`, not just exit status.
It does not replace the default Rust package commands yet.

The graph preserves source order and declared/inferred roles, partitions the
library/compiler core from application/example entries, and records explicit
linked sets and their distinct source inventory. Linked-set members may be
outside the source inventory, matching the existing package link boundary.
Main must be a declared source. Harnesses, assets, model references, package
settings/secrets and ordered profile scopes are retained. The first profile is
selected by default; an explicit active profile must exist. Profile values may
override package values, but duplicate or setting/secret-conflicting keys within
one scope are refused. Secret references are never resolved during admission.

Logical source/harness/set paths must be canonical relative paths with the
proper extension. Assets must be under `media/`. This is logical path admission,
not a filesystem containment or executable-race guarantee. Duplicate metadata,
unterminated quotes and adjacent quoted/bare tokens are rejected more strictly
than the legacy Rust loader. Unknown directives fail closed. The older compiler
`package-plan` projection is unchanged and is not this validator.

Limits are 262,144 input characters, 4,096 directives, 4,096 characters per token,
32 profiles and 64 linked sets, within the unchanged native compiler resource
profile. The bucketed key registry uses full exact names for membership;
hash collisions do not collapse declarations. Failed parsing can be followed
by valid parsing on the same instance without mutating a prior graph.

For a trusted native compiler image, report on a manifest without Rust:

```sh
repo=/absolute/path/to/objective-oxide
/trusted/native-image/bin/oox run "$repo/runtime/native-package-manifest-driver.oox" \
  --resource-profile compiler \
  --source native-package-manifest.oox "$repo/runtime/native-package-manifest.oox" \
  --source source-path.oox "$repo/runtime/source-path.oox" \
  --source json-syntax-parser.oox "$repo/runtime/json-syntax-parser.oox" \
  --source json-string-codec.oox "$repo/runtime/json-string-codec.oox" \
  -- --resource-profile compiler --config package.input package.input \
  --source package.input "$PWD/oox.pkg"
```

Only the manifest snapshot is granted to the application. Admission does not
read declared files, execute linked typechecking, expand environment secrets,
hydrate models, build/install a package or establish release authenticity.
Package names, versions and model locators remain metadata, not admitted
filesystem destinations or provider locators; consumers need their own policy.
Those are separate required migration stages. `Json.array:` returns serialized
String text on host, bootstrap VM and native execution. The shared policy now
checks that API directly and verifies retained accessor text is unchanged when
the copied graph is mutated. The driver checks all eight graph array fields via
String operations and bounded `.oox` JSON syntax-parser round-trips. These
checks leave the admission report format unchanged.

The previous return-kind mismatch diagnosis was incorrect: it attempted to
send `encode` to the returned String. No backend change was needed. Native
lowering still rejects general `Json.parse` with `unknown name: Json.parse`;
the driver does not silently use a Rust fallback. JSON materialization remains
a separate runtime feature, not an array-accessor blocker.

Run native optimized/sanitized policy and full-repository admission checks:

```sh
node scripts/native-package-manifest-smoke.mjs /trusted/native-image
```

## Native Source Snapshot Admission

`runtime/native-package-sources.oox` consumes the manifest admission contract
and requires text snapshots for the ordered union of declared and linked-only
sources. Repeated paths across link sets are included once. An `--asset` grant,
an ambient file or a manifest declaration alone cannot satisfy a source snapshot.
All required text grants are checked before hashing; source and aggregate byte
limits are checked before returning an inventory. Rejection returns a diagnostic
without hashes or a partial inventory. Snapshot loading itself is performed by
the runtime at grant admission, not deferred by this language-level check.

Successful version-1 `native-package-source-admission` reports contain an
inventory with original-manifest SHA-256, ordered paths, byte lengths, content
SHA-256 values, source count and total bytes. `inventorySha256` binds canonical
UTF-8-key-ordered JSON of that inventory, including its kind/version. Changes
to source bytes or even manifest comments change the binding. These are measured
digests, not comparison against an authenticated trust root or a signed release.
Empty source snapshots are admitted as data; their code is not validated here.

Limits are 255 distinct sources (leaving one of the runtime's 256 grants for
the manifest), one MiB per source and four MiB aggregate source bytes. Existing
runtime ceilings are unchanged and still apply to all granted files, including
unrelated inputs. The manifest's declaration budgets remain in force. No
dependency, harness, asset, secret or model provider is implicitly granted.

Build the native reporting component through a trusted compiler image:

```sh
repo=/absolute/path/to/objective-oxide
/trusted/native-image/bin/oox build "$repo/runtime/native-package-sources-driver.oox" /new/source-admission \
  --resource-profile compiler \
  --source native-package-sources.oox "$repo/runtime/native-package-sources.oox" \
  --source native-package-manifest.oox "$repo/runtime/native-package-manifest.oox" \
  --source source-path.oox "$repo/runtime/source-path.oox" \
  --source json-syntax-parser.oox "$repo/runtime/json-syntax-parser.oox" \
  --source json-string-codec.oox "$repo/runtime/json-string-codec.oox"
```

The driver requires `package.operation` to be `plan` or `admit`. `plan` returns
the declaration graph so the issuer can enumerate required paths; it does not
admit source snapshots. For `admit`, grant every inventory source by its exact
logical path, in addition to the manifest. Check report `valid`, not just status.

```sh
/new/source-admission/program --resource-profile compiler \
  --config package.operation plan --config package.input package.input \
  --source package.input "$PWD/oox.pkg"
```

Run actual optimized/sanitized source-admission and independent hash checks:

```sh
node scripts/native-package-sources-smoke.mjs /trusted/native-image
```

This stage does not validate import edges/cycles, linked symbols, source syntax,
native package build/test/install or production readiness. Those remain required
before default Rust removal. A prior inventory remains unchanged after parser
reuse or rejection.

## Manifest Shape

```text
name "objective-oxide"
version "0.1.0"

main "examples/local-llm.oox"
harness "harnesses/core.ooxh"
serve_harness "harnesses/local-vision.ooxh"
active_profile "local"

profile "local"
set server.max_request_bytes "16777216"
set server.read_timeout_ms "15000"
set server.write_timeout_ms "60000"
set media.max_bytes "12582912"
set model.fetch_on_startup "embed"
set jobs.max_active "2"
set jobs.recover_on_startup "true"
secret model.endpoint "OOX_MODEL_ENDPOINT"

library "stdlib/core.oox"
library "stdlib/json.oox"
library "stdlib/streams.oox"
library "stdlib/jobs.oox"
library "stdlib/cluster.oox"
library "stdlib/security.oox"
library "stdlib/devtools.oox"
compiler "compiler/ooxc.oox"
example "examples/hello.oox"

typecheck_set "examples/cross-file-shared.oox" "examples/cross-file-main.oox"

model "vision" "ollama://llava:13b"
model "image" "diffusion://onnx/models/sdxl"
model "embed" "embedding://ollama/nomic-embed-text"
```

## Source Roles And Link Boundaries

`library` declares reusable package code. `compiler` declares language tooling.
`application` declares a runnable application entry source. `example` declares
an independently runnable sample. The older `source` directive remains
supported and receives an inferred role, but new package files should declare a
role explicitly.

`typecheck_set` is an explicit link boundary. Files inside a set are type-checked
together and can resolve declarations from one another. A package build always
checks the complete library and compiler core together; examples and
applications are independent unless they are included in a `typecheck_set`.

Source files can state a direct dependency with an import declaration:

```text
import "cross-file-shared.oox";
```

Import paths are relative to the importing file. They must resolve to a file
declared in the current package or linked typecheck set. Import cycles and paths
outside that boundary are rejected.

## Profiles And Secrets

`profile` starts a named configuration profile. `active_profile` selects which
profile is loaded by package commands that run the app. `set` writes a plain
configuration value. `secret` maps a config key to an environment variable name;
if the variable is present, its value is loaded into runtime settings.

Current server settings:

- `server.max_request_bytes`: maximum HTTP request size.
- `server.read_timeout_ms`: maximum time allowed to receive one HTTP request.
- `server.write_timeout_ms`: maximum time allowed for a client to receive a response.
- `media.max_bytes`: maximum decoded media upload size.
- `model.endpoint`: local model endpoint for `ollama://` dependencies.
- `model.<name>.digest`: optional SHA-256 pin for an `ollama://` or
  `embedding://ollama/` dependency. Startup hydration and model use reject a
  locally installed model whose digest does not match.

For an active `production` profile, every declared `ollama://` and
`embedding://ollama/` model must provide a valid `model.<name>.digest` pin for
the security audit to pass.
- `model.fetch_on_startup`: comma-separated model names, `all`, `true`, or
  `false`. Selected models are checked and fetched before app startup.
- `jobs.max_active`: maximum pending or running worker jobs.
- `jobs.recover_on_startup`: when `true`, interrupted `running` jobs are marked
  failed before app startup.
- `jobs.stream_timeout_ms`: maximum job event stream window.
- `jobs.stream_heartbeat_ms`: heartbeat interval for open job event streams.
- `jobs.image_timeout_ms`: maximum runtime for one ONNX image-generation
  worker before it is stopped and marked failed.
- `jobs.retention_ms`: age after which terminal job registry files are removed.
- `jobs.progress_retention_ms`: age after which orphan progress files are
  removed.
- `jobs.list_limit`: default maximum jobs returned by `GET /jobs`.
- `jobs.list_max_limit`: maximum accepted `limit` for job list requests.
- `load.target`: HTTP origin used by `./bin/oox load-test`.
- `load.paths`: comma-separated request paths used by `./bin/oox load-test`.
- `load.requests`: number of requests per path for `./bin/oox load-test`.
- `database.primary`: application database locator, typically loaded with a
  `secret` directive such as `secret database.primary "OOX_DATABASE_URL"`.

Model dependency schemes currently supported by the package runtime:

- `ollama://model-name`: local text and vision model.
- `diffusion://onnx/model-path`: app-owned local ONNX diffusion image model.
- `embedding://ollama/model-name`: local embedding model.

Database locators supported by the runtime:

- `sqlite://path/to/app.sqlite`: local SQLite database.
- `postgres://...` or `postgresql://...`: PostgreSQL database connection.

Use `Database.open(locator)` with parameterized `execute:parameters:` and
`query:parameters:` calls. See `docs/databases.md` for examples.

Image generation can also be run as a job:

```text
let job = [model generateJob: "a happy puppy" delegate: logger];
```

The delegate receives `imageJobStarted:`, `imageJobProgress:stage:`, and
`imageJobFinished:status:` messages.

Local app tools can be registered and invoked from Objective Oxide:

```text
let tool = Tool.register("uppercase", uppercase);
println([tool invoke: "objective oxide"]);
```

Remote tools use the same invocation protocol and require an explicit
`network.allowed_hosts` entry for their exact `host:port` address:

```text
let tool = Tool.registerRemote("catalog", "catalog.internal:8080", "/tool");
println([tool invoke: "find a red jacket"]);
```

Services can advertise peers for multi-server apps:

```text
let peer = Service.advertise("vision", "127.0.0.1:3000");
println(Service.registry());
println(Service.check("vision"));
let worker = Service.route("first-healthy");
println([peer health]);
println([worker send: "/sync" body: "{}" retries: 2]);
```

Peer records persist across app restarts and include `name`, `address`,
`createdAt`, `updatedAt`, cached health fields, and routing metadata. Served
apps also expose `GET /peers`.

Distributed job delegates can observe peer routing:

```text
[peer routeJob: "image-generation" body: "{}" retries: 2 delegate: logger];
```

Docs and release manifests record secret references by environment variable
name, not by secret value.

`build` writes first-stage IR files to:

```text
build/oox-ir/
```

It also writes bytecode artifacts to:

```text
build/bytecode/
```

Package symbol indexes are written to:

```text
build/symbols/<name>-<version>.symbols.json
```

`install` writes a local install image to:

```text
build/install/<name>-<version>/
```

Each install image includes a manifest at:

```text
build/install/<name>-<version>/manifest.txt
```

Runtime boundary metadata is written to:

```text
build/runtime-boundary/<name>-<version>.boundary
```

`security-audit` writes a release security report to:

```text
build/security/<name>-<version>.security
```

This makes Objective Oxide behave like a project, not just a set of individual
example files.
