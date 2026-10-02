# Language-Owned Scalar Runtime

`runtime/scalar-vm.oox` starts the Phase 2 replacement runtime. It interprets
compiler-produced `oox-bytecode 1` scalar programs itself. The child program is
not passed to a native bytecode execution capability. The bootstrap VM still
executes the runtime artifact and provides strings, JSON, cursors, arithmetic,
configuration, and file reads; this is not a Rust-free executable yet.

## Contract

The initial module profile requires a nonempty module identity, ordered scalar
constants, `entry main`, function declarations with ordered `param` headers,
and a terminating `end` for each function. Main must have zero parameters.
Debug metadata is accepted but not yet attached to runtime failures.
Imports, capabilities, and other metadata
are rejected rather than dispatched to the native VM.

Supported instructions are `load_const`, `store_local`, `load_local`, `call`,
`pop`, and the inline `push_string`, `push_number`, and `push_bool` forms.
`call <function> <arity>` invokes declared functions, including forward calls
and recursion. `return_value` and `return_unit` return to the saved caller;
falling off a function returns Unit. Each function has its own label table,
locals, operand stack, instruction stream, and program counter. Explicit frames
save and restore those values in `.oox`, without recursively executing the child
function through the native VM. Arguments are popped in reverse stack order and
bound in declaration order. Callee temporaries and leftover stack values cannot
leak into caller state. Duplicate functions/parameters and misplaced parameter
headers fail during module loading. Arity mismatch fails before argument binding.
Control flow uses `label`, `jump`, and `jump_if_false`. Module loading collects
labels and rejects empty or duplicate declarations, then resolves every branch
target before execution, including branches that would not be taken. Conditional
jumps require a Bool and consume it exactly once. The program counter and branch
dispatch are implemented in `.oox`; backward jumps do not invoke the host VM.
Labels and jumps each consume one child instruction step, so even an otherwise
empty backward loop exhausts the configured budget.

Supported calls are `println 1`, `Number.add 2`, `Number.subtract 2`,
`Number.isPositive 1`, `Number.parse 1`, `Number.toString 1`,
`String.concat 2`, `String.equals 2`,
`String.isEmpty 1`, `String.firstChar 1`, `String.afterFirstChar 1`,
`String.firstLine 1`, `String.afterFirstLine 1`, `String.startsWith 2`,
`String.isDigit 1`, `String.isIdentifierStart 1`,
`String.isIdentifierContinue 1`, and `String.isWhitespace 1`.
Traversal and prefix logic run in `.oox` using host cursor/buffer utilities,
without dispatching the child's operation to the matching native String call.
Characters are Unicode scalar values, including embedded NUL. Empty first-char
results are empty strings (unlike SourceCursor EOF). First-line strips CR only
before LF; a lone trailing CR is preserved. After-first-line preserves the
entire suffix after LF without normalization. Empty prefixes match every string.
Arguments require String records; underflow preserves the first failure.
Classification also runs in `.oox`, without calling native classification
providers. Digit and identifier checks require exactly one ASCII character:
digits are `0` through `9`, identifier starts are letters or underscore, and
continuations additionally accept digits. Unicode letters/digits are rejected.
Whitespace accepts a nonempty sequence consisting entirely of Unicode
White_Space scalars (25 entries); NUL, zero-width space, and BOM do not qualify.
These internal utility allocations do not consume child cursor/buffer identity
budgets and do not establish a total memory bound or a Rust-free string backend.
Values are typed JSON records; the stack stores encoded
records rather than raw text, preserving quotes and embedded newlines.
Number addition retains the existing saturating integer provider semantics.
Decimal parsing and formatting algorithms run in `.oox`. Parse accepts an
optional ASCII plus/minus and one or more ASCII digits, including leading zeros;
whitespace, Unicode digits, other numeric syntax, and out-of-range values fail.
Significant digits are checked against the exact signed 64-bit boundary before
negative accumulation, so overflow is not silently saturated. Formatting emits
canonical decimal text with no plus sign or leading zeros and handles the
minimum signed integer without taking its unrepresentable positive magnitude.
Internal typed-record serialization still uses native Number/JSON providers;
this is not yet an independent machine arithmetic or storage backend.
Each invocation resets constants, locals, stack, output, error, and steps.
It also resets function declarations, saved frames, depth, and the main result.
Classes and the object heap are reset as well; references cannot cross executions.
`result` returns the encoded typed main value after successful execution.

## Stack Budgets

`stackLimits:characters:` sets positive limits for retained operand values and
Unicode scalar values in their encoded records, including each record separator.
Defaults are 1024 values and 262144 encoded characters. The runtime entry point
reads `scalar.max_stack_values` and `scalar.max_stack_characters`.
Budgets are shared by the active stack and all suspended caller stacks. Push
checks both limits before insertion; pop releases accounting. Return discards
remaining callee values before restoring the caller and inserting the result.
Execution resets accounting after success or failure. Invalid nonpositive limits
and exhausted budgets fail with explicit stack diagnostics.
`runtime-stack-budget` checks exact encoded-number boundaries, rejected pushes,
pop/return reclamation, suspended frames, and reuse after failure. Engine tests
also check Unicode scalar counting and configuration in source and artifact
execution. This is not total memory accounting: heaps, module metadata,
serialized frame copies, intermediate strings, and byte-level storage remain
separate limits to implement.

## Local Budgets

Local storage updates the current binding by key, removing stale records on
assignment instead of retaining an assignment history. `localLimits:characters:`
sets positive ceilings shared by active and suspended frames, including
parameters and implicit `self`. Defaults are 1024 bindings and 262144 encoded
Unicode scalar values. `scalar.max_local_bindings` and
`scalar.max_local_characters` configure the runtime entry point.
Character accounting includes each key, encoded value, and two reserved record
separators. Replacement credits the old record before checking the candidate;
rejected writes leave the table and accounting unchanged. Return releases the
callee's retained locals before restoring the caller. Execution resets all local
accounting after success or failure. `runtime-local-budget` covers repeated loop
assignments, replacement, rejected growth, suspended parameters, implicit `self`,
return reclamation, and recovery. Engine cases cover configuration, Unicode
boundaries, and shrinking replacements. These logical storage budgets do not
bound serialized frame copies, temporary table rebuilds, or total heap bytes.

## Objects

Class declarations support named fields, scalar constant/literal defaults,
`init`/`end_init`, and selector-named `msg`/`end_msg` bodies, terminated by
`end_class`. Missing defaults produce Unit. Classes may appear before `entry
main`, as emitted by the compiler, or among the declarations after it.
Duplicate classes, fields, initializers, and selectors fail while loading. Unsupported class declarations
and nonliteral defaults are rejected, not delegated to the native VM.

`construct <class> <arity>` allocates an identity-bearing reference in a
language-owned heap. Initializers bind ordered arguments and `self`; their
return value is replaced with the constructed reference. This override survives
nested method/function calls. Classes without an initializer require zero
arguments. `send <selector> <arity>` dispatches through the receiver's declared
class and binds `self` in a normal explicit frame. Both operations use the shared
instruction budget and call-depth ceiling. `send_local <name> <selector> <arity>`
uses a local receiver without consuming an extra stack value, matching emitted
message statements. Both message forms return a value on the caller stack.
Field loads/writes require an object
and a declared field. The heap retains identity across function arguments and
aliases, so writes are visible to every reference to that object while separate
instances remain independent. Heap writes replace records, rather than keeping
an unbounded history of old field values. Other collection/provider messages are still
unsupported. Objects display as `<Object #id>` in `println`; `result` exposes
their typed reference, not a serialized heap snapshot.

## Token Buffers

`TokenBuffer.new 0` now allocates a language-owned buffer reference, not a child
native provider value. Supported messages are `append:`, `next`, `reset`,
`count`, `isEmpty`, `join`, and `text`, through both `send` and `send_local`.
Append requires one String; other messages require zero arguments. Unknown
selectors and incorrect arities fail without native dispatch.

The buffer heap stores encoded typed tokens, retaining empty strings, quotes,
backslashes, and embedded newlines. Aliases and function arguments share content
and cursor position. `next` returns an empty String at exhaustion without moving
the cursor. `reset` rewinds but does not clear content. `count` counts all tokens;
`isEmpty` reports cursor exhaustion. Appending to an exhausted buffer makes the
new token readable. `join` includes newline separators; `text` concatenates all
tokens without separators. Neither depends on the cursor. Display uses
`<TokenBuffer count>`, matching the existing VM. Object and buffer identities
have separate sequences, so allocating buffers does not change object IDs.

`bufferLimits:characters:` sets positive allocation and per-buffer content
ceilings (defaults 1024 buffers and 65536 Unicode scalar values). Content
accounting includes join separators, so repeated empty appends are bounded too.
Append checks the prospective count before changing content/cursor. Allocation
checks precede heap insertion. Rewind does not reclaim content capacity; all
buffers persist until execution ends. The heap and identities reset between
executions, including after failure. The runtime still uses primitive JSON,
string, and cursor providers for its own metadata; this is not a Rust-free host.

## Source And Token Cursors

`SourceCursor.new 1` and `TokenCursor.new 1` require a String and allocate
language-owned immutable item records with shared mutable positions. Child
cursor messages are not dispatched to native cursor instances. Both support
`peek`, `next`, and `isEmpty`. Peek never advances; next advances only while an
item exists, and aliases/function arguments observe the same position.

Source cursors traverse Unicode scalar values. Peek/next at exhaustion return
the NUL character, preserving the existing provider contract, and repeated reads
leave the position unchanged. Token cursors split lines like the existing VM:
CRLF becomes a line separator, internal empty lines remain tokens, a trailing
newline adds no extra final token, and a lone carriage return remains content.
Their exhausted peek/next return an empty String.

Token cursors additionally support `remaining`, `tokenAt:`, `callTokens`, and
`callTokensAfter:`. Offsets are Number arguments relative to the current position;
negative values clamp to zero, and out-of-range lookahead returns an empty
String. Remaining joins all unread tokens with newlines. Call extraction only
starts at `lparen`, balances nested parentheses, includes the matching `rparen`,
and returns the available suffix if parentheses are unterminated. Neither
lookahead nor extraction advances the cursor. Unsupported selectors, wrong
arities, and nonnumeric offsets fail explicitly.

`cursorLimits:characters:` sets positive ceilings for combined source/token
allocations and per-cursor input size (defaults 1024 and 65536 Unicode scalar
values). Raw input, including CRLF separators, is counted before normalization.
Checks precede heap insertion; cursor movement does not allocate a new cursor.
Cursor storage/identities reset between executions and have separate sequences
from objects and buffers. Display preserves `<SourceCursor position>` and
`<TokenCursor position>`. These bounds do not provide total byte-level allocation
accounting.

Compiler-produced child conformance includes complete dotted-field arguments
such as `holder.item.number` and `self.item.title`. The `.oox` compiler counts
each chain once and consumes all emitted fields before advancing to the next
argument. Number/String intrinsic and ordinary-function calls are compared
across source, native bytecode, executable compiler, and scalar execution.

## Child Stack Traces

`stackTrace` returns an opt-in diagnostic after a child execution error without
changing the `runtime-error` result or captured child output. Lines are ordered
from the active function to suspended callers and use `at <function> pc <offset>`.
Offsets are zero-based indexes in the function's loaded instruction sequence,
including label instructions, not source line numbers. Suspended frames retain
the calling instruction offset; instruction-budget errors identify the next
instruction that could not run. Returning to a caller restores its identity and
offset. Successful execution and validation errors before invocation have an
empty trace, and each `execute:` resets trace identity with the other VM state.

Formatting is limited to 32 frames and 128 Unicode scalar values per function
name, with `...` marking truncated labels or remaining frames. Trace calls do
not alter the VM's first error or append to child output. Source/native-bytecode/
executable-compiler checks cover nested failures, repeated reads, return/recovery,
pre-execution errors, frame/name truncation, and instruction-budget offsets.
The runtime now loads `debug <function> <path> <line>` records before the entry
declaration. Opt-in traces append `at <path>:<line>` when a function has metadata;
the line is the function declaration location, not the failing instruction's
source line. Functions without records retain offset-only traces. Duplicate
function records, empty fields, and invalid/nonpositive line numbers fail before
invocation. This record grammar has space-separated, unquoted paths, matching
the current bootstrap artifact contract.

Metadata storage is limited to 1024 records, 4096 Unicode scalar values per
record, and 65536 Unicode scalar values
across record payloads (excluding `debug ` prefixes and record separators).
Checks precede insertion; rejected records leave counters/locations unchanged.
Trace path labels are truncated after 256 Unicode scalar values with `...`.
Locations and counters reset between executions. Exact quota boundaries and
path truncation have source/native-bytecode tests; mapped diagnostics and malformed
records also have executable-compiler checks. Internal frame/location records
still use bootstrap JSON/string primitives. Instruction-level source maps and
total physical-memory accounting remain open.

## JSON Arrays And Objects

`Json.array 0` constructs a language-owned heap record with a reference identity.
Both `send` and `send_local` support
`appendString:`, `appendNumber:`, and `appendJson:` (arrays or objects),
returning Unit and updating the shared array only on success. `encode 0` and
display produce compact JSON text. Array framing, content accumulation, typed
dispatch, snapshot copying, and resource accounting live in `.oox`; child array
operations do not dispatch to native Json array instances. Child string quoting
now uses the language-owned codec described below. Internal record serialization
still uses existing native JSON utilities.

Array aliases, mutable function parameters, and object-field references share
mutations, matching source execution and the corrected bootstrap bytecode VM.
Nested appends capture a snapshot, and self-append captures the old value rather
than creating a cycle. The bootstrap VM stages JSON mutations before commit,
so self-insertion can read its old value without conflicting mutable borrows.
Differential tests compare native source/bytecode children against both
source/compiled `.oox` interpreters for these paths.

`Json.object 0` shares the JSON heap and allocation sequence with arrays. Object
selectors support `setString:value:`, `setNumber:value:`, `setBool:value:`,
`setJson:value:`, `string:`, `number:`, `bool:`, `object:`, `array:`, and `encode`.
Fields are stored as escaped-key/typed-record pairs. Language-owned insertion
and replacement preserve lexicographic key order; `String.compare` is an explicit
native text-ordering primitive returning -1, 0, or 1 for Unicode scalar
lexicographic order (not locale or normalization order). It is admitted by the
compiler and both native execution paths; it is not a migrated child string
algorithm. Object framing, typed access, field replacement, snapshot capture,
and limit checks live in `.oox`.

Object aliases and mutable parameters share updates. Nested values are captured
before mutation, including self-insertion. `object:` returns a newly allocated,
detached snapshot; `array:` returns compact snapshot text, matching the existing
native API. Replacement can change a field's type and releases its previous
per-value character/depth contribution, without increasing the field count.
Candidate fields are checked before committing any heap update. Missing fields,
wrong types/selectors, arity errors, and resource failures are explicit runtime
diagnostics.

`jsonLimits:characters:depth:` sets positive per-value item, encoded-character,
and nesting ceilings (defaults 1024, 65536, 32). Empty arrays have depth one and
consume two encoded characters. Characters count Unicode scalars in compact
JSON text, including brackets, commas, quotes, and escape sequences. Prospective
counts and nested snapshot depth are checked before heap mutation.
`jsonAllocationLimit:` separately bounds shared JSON allocations (default 1024),
including detached object getter results, checked before inserting a
reference/heap record. JSON values remain in the heap until
execution ends; dropping an alias does not reclaim budget. JSON identities are
independent of object/buffer/cursor sequences. Limits persist across runs;
the heap, identities, and failure state reset, including after errors. These
limits do not bound total bytes or all temporary native metadata allocations.
General `Json.parse` remains an unsupported child operation. Text ordering and
internal record serialization still depend on native helpers.

## JSON String Codec

`runtime/json-syntax-parser.oox` owns structural JSON grammar using the string
codec, without calling native JSON parsing. `JsonSyntaxParser.parse:` returns
compact validated text or an empty string with a first-error `diagnostic`.
It accepts root scalars, objects, arrays, null, Booleans, signed integers,
fractions, and exponents. Strings are decoded and requoted; number lexemes and
object member order (including duplicate keys) are preserved, not canonicalized.
Only JSON's four whitespace characters are accepted. Trailing input, trailing
commas, malformed number parts, and mismatched delimiters fail explicitly.

Construction requires positive `characters:`, `items:`, and `depth:` limits.
Characters bound the entire input in Unicode scalars, including whitespace,
before parsing. Items count object member occurrences and array elements across
the whole document, including duplicates; nesting counts containers, with root
containers at depth one. Depth cannot exceed 64. Each parse resets counters and
diagnostics. These are logical limits, not a total allocation budget.

The packaged driver and engine corpus compare source and native bytecode
execution. The executable compiler also compiles the driver for execution
inside the source and compiled `.oox` scalar interpreter. This does not yet
implement child `Json.parse`: materialization into the existing typed JSON heap,
numeric range/representation policy, and transactional allocation remain open.
Native internal record serialization and bootstrap execution remain dependencies.
The host-seeded differential test again uses the normal 30-second parent
execution deadline. Decimal formatting uses a fixed negative power table rather
than recomputing powers with repeated addition. A 47-value regression, including
both signed integer extremes and deterministic varied values, compares exact
source/native-bytecode output with the prior algorithm and requires at least
a threefold instruction reduction plus a 500000-step ceiling for that corpus.
JSON whitespace classification compares the four permitted characters directly,
without formatting their numeric codepoints. Child instruction/resource limits
and production defaults are unchanged. Self-seeded compiler/runtime conformance
also exercises this parser. These focused improvements are not general
throughput or production-latency acceptance results.
The object fixture referenced by `runtime-scalar-vm.ooxh` is now a declared
package source, so installed harness execution does not depend on checkout files.
Its mutating helper explicitly borrows the counter rather than transferring an
owned value that the caller subsequently reuses; package typechecking verifies
that contract.

Child bytecode can call `String.codepoint 1` and `String.fromCodepoint 1` through
the existing narrow native Unicode boundary. The child validates argument kinds,
requires exactly one scalar for `codepoint`, and rejects negative numbers,
surrogates, and values above U+10FFFF for `fromCodepoint` before dispatch.
Boundary tests cover NUL, both sides of the surrogate range, supplementary
characters, U+10FFFF, and signed-integer extremes. This is explicit primitive
dispatch, not a language-owned Unicode conversion algorithm.

`runtime/json-string-codec.oox` owns JSON string quoting and decoding. Arrays and
objects use `JsonStringCodec.quote:` for child keys/string values instead of
extracting native serializer output. It emits compact standard escapes, including
all control characters, while preserving non-control Unicode scalars. Failed
quoting cannot commit an array append or object-field replacement.

`decode:` accepts exactly one quoted JSON string, rejects trailing content,
invalid escapes, raw controls, malformed hex, isolated/reversed surrogates, and
missing closing quotes, and reports a first-error `diagnostic`. `read:` consumes
one quoted string from a borrowed source cursor and leaves the suffix unread for
the forthcoming structural parser. Each operation resets codec state and checks
a positive character limit. Encoding counts emitted Unicode scalars including
quotes and escapes; decoding counts consumed literal scalars, not decoded output.
Both paths stop at the limit. This codec does not implement general JSON parsing.

`String.codepoint` requires exactly one Unicode scalar and returns its number;
`String.fromCodepoint` accepts a valid scalar number, excluding surrogate code
points, negatives, and values above U+10FFFF. These narrow backend primitives
remain native, as do source-cursor storage and internal metadata serialization.
The string escape grammar, hex conversion, surrogate arithmetic, quoting,
decoding, and bounds live in `.oox`.

The source interpreter now shares ordinary object field storage across aliases,
function arguments, object fields, and delegate callbacks. Nested mutating calls
do not restore an older receiver snapshot. Rebinding a method's local `self`
does not replace the caller's receiver; mutations before a method error remain
visible, matching native bytecode behavior. Object equality uses identity, and
debug formatting does not recursively traverse cyclic fields. Reference cycles
can still retain storage: cycle collection and total memory accounting remain
open. These ordinary-object semantics do not change separate API/job/database
value handling. `fixtures/runtime-object-state-program.oox` checks nested calls,
aliases and field storage across source, native bytecode, executable compiler
output, and the language-owned runtime. Local `self` rebinding is now lowered by
the executable compiler through its local-assignment path. The declared
`fixtures/runtime-self-rebinding-program.oox` example checks identifier,
message-result, constructor, and function-result assignments plus initializer
rebinding across all four paths. Initializers return the originally allocated
object even when their local `self` changes. Direct and chained non-`self` field
reads now lower to `load_local`/`load_field`, including local bindings/assignments,
returns, conditions, static/function/message arguments, constructor arguments,
and field receivers. The declared `fixtures/runtime-member-read-program.oox`
example checks these across all four execution paths. Static calls are separated
from reads by their argument parentheses. Missing non-`self` fields are currently
diagnosed by runtime field lookup rather than complete compiler type analysis;
direct/chained field writes now lower through `store_field` as well. The declared
`fixtures/runtime-member-write-program.oox` example checks literal, static-call,
function-call, message-result, field-read, and constructor RHS values, shared
aliases, and nested `self` writes across all four paths. The RHS is evaluated
before resolving the target object chain: replacing a parent field in the RHS
changes which child receives the write. Source target resolution now matches
native bytecode and the language-owned runtime. Missing fields and non-object
targets fail without inserting a field; earlier RHS effects are not rolled
back. Existing direct `self` field diagnostics are retained, while complete
compiler field/type diagnostics remain open.
Bare zero-argument class identifiers now resolve to construction after local
bindings and function names in source execution and native seed lowering.
The executable compiler tracks parameters and preceding local declarations so
same-named bindings take precedence, including a declaration whose RHS still
resolves the class. `runtime-bare-constructor` covers default fields, an empty
initializer, returned instances, and borrowed parameter aliases. Native source
construction also rejects missing and extra initializer arguments explicitly.
This does not close broader lexical-scope, field/type, or lifetime validation.
`runtime-selector-boundary` covers selectors sharing a textual prefix, distinct
`next` and `next:` overloads, and native cursor/buffer messages in the same
program. Executable-compiler arity lookup prefers exact selectors across its
records and only retains a colon-boundary fallback for omitted arguments; it no
longer treats `nextText:` as a declaration of `next`. Source dispatch now matches
argument presence as well as labels, and delegate delivery checks argument
counts before executing a method. Receiver-scoped executable-compiler message
typing remains open: the colon fallback still uses global declaration records.
Native ownership checking permits copying scalar fields from a borrowed object,
but continues rejecting borrowed owning strings/objects that escape through a
return, owning parameter, or field assignment. Complete lifetime/alias analysis
and executable-compiler field diagnostics remain separate gates.
Native seed bytecode string literals
now use JSON serialization rather than Rust debug syntax, which previously
produced invalid bytecode for some control/nonprinting Unicode scalars.
Harness quoted expectations now use standard JSON string decoding, including
escaped backslashes; literal `\\n` is no longer reinterpreted as a newline.

## Execution Limits

`ScalarVm limit: <positive Number>` bounds child instructions across all frames,
not separately for each call. The default child call-depth limit is 64, counting
main. `depthLimit:` changes that positive limit before execution. Both unbounded
loops and recursive calls are bounded independently of the outer VM's call depth.

`objectLimit:` sets a positive allocation ceiling (default 1024). Allocation is
checked before a reference or heap record is added. The heap currently retains
every allocated object until execution ends, so popped references do not reclaim
this budget. Mutation and aliases do not allocate another object. Initializers
and methods share the same heap ceiling as main; the counter resets for every
execution, including one following a failure.

`outputLimit:` sets a positive captured-output ceiling (default 65536 Unicode
scalar values, not UTF-8 bytes or grapheme clusters). Every `println` includes
its trailing newline in the budget. A line is counted before it is appended;
exhaustion never appends a partial line. All child frames share the counter,
which resets on each execution. These checks live in `.oox` rather than relying
on the outer VM's output capture. Outer byte limits still apply independently.
`execute:`
returns newline-terminated captured output on success, or
`runtime-error\n<diagnostic>` on an interpreter failure. This provisional string
result will be replaced by a typed execution result as the runtime grows.
Invalid JSON literals currently fail through the JSON provider. Missing locals
produce an interpreter diagnostic. Local bindings use a language-owned ordered
record stream, with newest writes shadowing earlier values. No child file,
network, or other privileged call is supported.

The standalone entrypoint reads `scalar.input` and uses
`scalar.max_instruction_steps`, `scalar.max_call_depth`, `scalar.max_objects`,
`scalar.max_output_characters`, `scalar.max_buffers`, and
`scalar.max_buffer_characters`, `scalar.max_cursors`, and
`scalar.max_cursor_characters`, `scalar.max_json_items`,
`scalar.max_json_characters`, `scalar.max_json_depth`, and
`scalar.max_json_allocations`. The package provides
10000, 64, 1024, 65536, 1024, 65536, 1024, 65536, 1024, 65536, 32, and 1024 respectively; other embedding contexts must supply these config
keys along with the input path, or instantiate `ScalarVm` directly.
The stack and local configuration keys described above are also required in
explicit embedding settings; the package declares their documented defaults.
Host execution deadlines, allocation/string ceilings, and outer instruction limits remain necessary:
Neither object counts nor captured character counts bound module metadata,
individual fields, intermediate strings, or parsing allocations.
These ceilings are not a total memory budget.
Do not use this profile to run untrusted production programs.

## Verification And Next Gates

Source harness execution now loads standalone import graphs using the same
loader as CLI source execution. Dependency paths are canonicalized and visited
once, imported-library `main` functions are omitted, and cycles, missing imports,
and dependency parse errors fail with source paths. The stack/local drivers now
have declared conformance checks comparing source and executable-compiler
bytecode output. Conformance compares exact printed values on both sides, preserving empty
strings and embedded newlines rather than flattening only source output.
This shared loader is still native bootstrap infrastructure. The child now
validates informational `import` records in the artifact prologue, before other
metadata, without opening paths or loading code. Imported definitions must
already be flattened into the artifact by the compiler. Empty paths, embedded
carriage returns, duplicates, and misplaced records fail. The token cursor
normalizes CRLF record endings. Fixed limits admit at most
1024 records, 4096 Unicode scalars per path, and 65536 aggregate path scalars;
failed records do not change counters, and each execution resets them.
Dynamic child imports and source-file loading remain unsupported.
Standalone loading rejects graphs exceeding 128 active source levels (entry
included), 4096 canonical files, 4 MiB per file, or 64 MiB total source bytes.
Aliases count once; nonregular files are rejected and capped reads are checked
against byte budgets before decoding or parsing. These native loader limits
are not scalar-VM budgets and do not apply to the separate package collector
or language-owned compiler import traversal.

`runtime-scalar-vm.ooxh` runs an imported runtime driver in compiler-produced
bytecode mode, covering arithmetic, locals, state reset, and denied host
dispatch. The engine regression seeds an executable `compiler/ooxc.oox` artifact
and uses that artifact to compile both the runtime and its input program. It
compares source and compiled runtime behavior and captured output against the
existing VM, and covers underflow, constant bounds,
unsupported instructions/calls, trailers, and instruction exhaustion. The
compiler-produced program includes a decrementing loop and both conditional
outcomes. Failure cases cover an unbounded backward jump, empty/duplicate labels,
missing targets (including untaken conditional branches), and non-Bool conditions.
The function program adds ordered arguments, nested calls with a live caller
operand stack, recursion, local isolation, scalar returns, and implicit Unit
returns. Failure cases include recursive depth exhaustion, shared instruction
exhaustion, missing arguments, duplicate definitions, and malformed signatures.
The object program adds initialized/defaulted fields, multipart selectors,
mutation through function arguments, instance isolation, nested method calls,
and construction from a method. Paired source/compiled runtime cases compare
its output against the existing VM and reject missing classes/fields/selectors,
duplicate declarations, malformed classes, and object instruction exhaustion.
Resource cases cover exact allocation/output boundaries, an allocation loop,
mutation without extra allocations, output shared across function calls, empty
lines, Unicode scalar counting, and nonpositive configurations. The imported
driver verifies successful budget reset both after success and after failure.
The buffer program compares native/source/compiled behavior for shared aliases,
function mutation, append after exhaustion, rewind, empty tokens, escaped text,
multiline tokens, rendering, and both concatenation forms. Failure cases cover
allocation/content exhaustion, empty-append loops, incorrect types/arities,
underflow, unsupported selectors, and nonpositive limits. Unicode content cases
assert scalar-value accounting and join separators at the exact limit.
The cursor program compares native/source/compiled results for aliases,
non-consuming peek/lookahead, relative and extreme offsets, EOF stability,
multiline token streams, rendering, and nested/incomplete call extraction.
Additional cases cover Unicode scalars, CRLF/internal-empty/trailing-line
semantics, allocation/input limits, invalid types/arities/selectors, and reset
after failure. Compiling the longer program also exercises the compiler's
iterative returned-expression scan; a separate long nested-return harness
ensures it still reports type mismatches beyond the old recursion threshold.
The string program exercises traversal, prefix, and classification calls through compiler
output. A generated native/source/compiled corpus additionally covers empty
strings, Unicode scalars, embedded NUL, repeated CR, CRLF, trailing delimiters,
escaped text, short/nonmatching prefixes, argument types, arity, and underflow.
The packaged driver checks these calls and recovery after a String type failure.
The classification corpus covers every ASCII scalar, every whitespace scalar
derived independently from Rust's full Unicode range, neighboring scalars,
mixed whitespace, multicharacter identifiers, and non-ASCII letters/digits.
Number conversion cases compare signed extrema, adjacent values, powers of ten
and their neighbors, signs, leading zeros, malformed syntax, overflow, argument
errors, and packaged execution recovery after a parse failure.
The JSON object program compares typed setters/getters, sorted Unicode keys,
replacement, aliases, mutable parameters, object fields, mixed nested values,
detached getter snapshots, and self-insertion across all four execution paths.
Object limit cases cover exact encoded size, escaped NUL keys/values, item/depth
exhaustion, shared allocation limits, and getter allocations. The imported object
driver checks successful reuse after both character and allocation failures.
Codec differential tests cover every control scalar, standard and Unicode
escapes, surrogate boundaries, malformed/truncated input, exact character limits,
and recovery, using independent JSON encoding/decoding expectations. The imported
codec driver verifies the same implementation through the executable compiler.
The JSON array program compares empty and escaped values, signed extrema,
local/function aliases, nested snapshots, self-append, and direct display.
Resource cases check exact encoded boundaries, separators, escaped newlines,
Unicode scalar counting, item/depth exhaustion, type and arity errors, underflow,
unsupported selectors, nonpositive limits, and packaged recovery after failure.
The alias harness additionally compares native source/bytecode execution for
mutable parameters and object-field mutation. Native engine cases cover JSON
object/parsed aliases, object self-insertion, and array/object snapshot contents.
Allocation cases cover exact bounds, an allocation loop, independent object IDs,
nonpositive allocation limits, and heap reset after success/failure.
The driver is also a declared example source, so builds and installed bundles
include its executable artifact and import dependency rather than leaving the
example available only in the development checkout.

Remaining Phase 2 work includes general JSON parsing, typed failures, source
traces, total allocation
budgets, cancellation, and provider isolation. The compiler and representative
site must eventually run through the language-owned runtime before the Rust VM
can be removed. Linux evidence is still required in addition to local macOS
checks.
