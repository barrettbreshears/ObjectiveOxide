# Language-Owned Scalar Runtime

Private host bindings are not inherited by scalar child programs. Child
`Secret.bound`/`Secret.require` use an explicitly seeded private snapshot; see
[private-secret support](scalar-private-secrets.md). Public child settings cannot impersonate the reserved
credential keys `session.secret`, `payment.webhook_secret`,
`payment.provider_secret`, or `server.admin_token`: Config access refuses those
keys. Child `Config.set` also refuses `session.*`, `csrf.*`, and `payment.*`
policy changes. Ordinary public configuration and recovery after refusal remain
supported. Clock and identifier dispatch likewise requires explicit independent
provider grants; see [scoped time and identifiers](scalar-time-random.md).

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
`String.contains 2`,
`String.isDigit 1`, `String.isIdentifierStart 1`,
`String.isIdentifierContinue 1`, and `String.isWhitespace 1`.
Traversal and prefix logic run in `.oox` using host cursor/buffer utilities,
without dispatching the child's operation to the matching native String call.
Substring search is a core primitive: scalar dispatch validates both String
operands and delegates `String.contains` to that primitive. It tests exact UTF-8
substring presence, returns true for an empty needle, supports embedded NUL,
and performs no Unicode normalization. The native C provider implements it
without Rust, allocation or NUL-terminated string assumptions; candidate and
byte comparisons charge the unchanged native instruction/deadline budget.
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

`String.concat` transfers checked operand charges when both encoded operands
match the canonical string record produced by `stringValue:`. JSON escaping
is additive across the two string contents, so the output charge is the sum
of the input charges minus 29 (one empty string record and its separator).
Canonical checks preserve fallback measurement for alternate field ordering,
whitespace, extra fields, escaped Unicode, and other valid noncanonical records.
Both operands are popped through the existing metadata checks before size
arithmetic; a rejected result does not leave an output stack value. Canonical
charges smaller than the empty-record charge fail as invalid metadata.

`runtime-string-concat` checks exact admission, one-character-short rejection,
Unicode/escape spelling, noncanonical fallback, and reuse after failure in
source and compiled modes. Engine differential cases cover all codepoints
0..255 plus Unicode boundary/supplementary scalars, empty strings, alternative
escapes, operand order, and signed-minimum stack metadata. A cold-cache concat
of two 5,000-character strings drops from 241,285 to 584 host-VM instructions,
guarded below 1,000. Canonical encoding/comparison and native string copying
still cost work: this is not end-to-end timing or total memory acceptance.
`runtime-stack-budget` checks exact encoded-number boundaries, rejected pushes,
pop/return reclamation, suspended frames, and reuse after failure. Engine tests
also check Unicode scalar counting and configuration in source and artifact
execution. This is not total memory accounting: heaps, module metadata,
native frame-field copies, intermediate strings, and byte-level storage remain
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
bound native object storage, temporary strings, or total heap bytes.

`ScalarLocalScope` retains mutable `ScalarLocalEntry` objects rather than a
serialized local table. Replacements update only the matching entry. A per-scope
most-recent-entry cache accelerates repeated access; other name lookups remain
linear. Suspended scopes are linked to their callees rather than copied into
serialized frames, and remain charged until their own return. Execution creates
a fresh scope, so old aliases cannot change subsequent executions.

Stack-to-local stores, local loads, and parameter admission carry already checked
Unicode size metadata instead of rescanning encoded values. Entry metadata is
validated before admission arithmetic or stack insertion; invalid metadata and
failed budget checks leave existing values and counters unchanged. Lowering the
character ceiling below an existing entry's charge still rejects replacement,
including a smaller candidate. Generic `storeLocal:value:` measures new values.
`runtime-local-records` checks nested scope isolation, metadata rejection,
lowered-limit compatibility, and reset. A cold-cache engine fixture with 64
bindings and a 5,000-character replacement dropped from 246,110 to 1,689 native
VM instructions; loading it takes 1,569, with both guarded below 2,200. These are
narrow instruction-count checks, not peak-memory or production timing acceptance.

## Caller Frames

`ScalarCallFrame` owns suspended caller state as a typed, linked `.oox` record.
Calls retain the original code cursor, saved program counter, labels, operand
stack and its size metadata, current local counters, return override, and
diagnostic function/PC. Return restores the same code cursor and removes the
top frame. Returned frames clear their payloads and enter a reusable pool;
sequential calls do not allocate new frame objects after warm-up. Locals remain
in their separately linked scopes. Call depth bounds the active frame chain and
its per-execution pool high-water mark; stack/local limits include suspended callers.
No JSON encoding/parsing or cumulative serialized frame-list rebuilding is
required to suspend, resume, or traverse callers for a stack trace.

A missing caller frame is rejected before return releases callee accounting.
Execution clears abandoned frame payloads and resets the frame chain and pool
after success or failure. The packaged
`runtime-call-frames` harness covers restoration, caller accounting, missing
frame rejection, and reset in source and compiled modes. An engine test checks
pointer identity for a retained 30,000-character code cursor, frame-object reuse
across 100 sequential calls, and payload clearing on recycle/error reset; existing nested
calls, constructor/method returns, depth limits, stack limits, and bounded
diagnostic traces remain in the regression suite. Strings and objects still
use native storage. The host VM retains language-object identities across
executions; frame pooling does not establish process-lifetime memory reclamation
or total physical-memory acceptance.

## Return Value Admission

Bytecode `return_value` captures the checked top-of-stack charge, pops through
the existing metadata guards, and hands that charge to `finishSized:characters:`.
Explicit Unit and fall-through returns use the known 16-character Unit/separator
charge. Successful return releases leftover callee stack/local charges, restores
the caller, and admits the result under the caller's shared limits without
remeasuring its encoded text. Raw/noncanonical returned records keep their
exact spelling and charge. A rejected result leaves the restored caller values
and accounting intact, with no inserted return value.

Underflow or corrupt pop metadata now stops before unwinding, preserving the
callee function/PC, frame, and counters for diagnostics and subsequent reset.
The sized helper rejects nonpositive charges before releasing state. Generic
`finish:` still measures its caller-provided value on admission. Constructor
return overrides deliberately use generic measurement of the override instead
of the discarded initializer value's size; nested caller overrides are restored
independently.

`runtime-return-values` checks Unicode/escaped returns, suspended caller state,
underflow trace preservation, and reset in source and compiled modes. Engine
cases cover exact and one-short limits, raw noncanonical spelling, explicit
Unit/fall-through returns, override replacement/restoration, leftover callee
reclamation, and invalid/signed-minimum metadata. A cold-cache 10,000-character
Unicode return drops from 241,295 to 546 host-VM instructions, guarded below
1,000. Native string copying/storage and generic override/direct-call
measurement remain; this is not total memory or end-to-end timing acceptance.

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

Each buffer identity resolves to one mutable `ScalarBufferEntry`. Its fields
hold the item lines, count, cursor and character charge. Appends check the
prospective charge, including separators, before updating the entry. Aliases
see the same updates. A fresh index and sentinel reset storage on execution.
Missing identities and
empty stored records preserve the unknown-buffer diagnostic. Internal writes
to missing identities remain no-ops, matching the previous record replacer.
Lookup uses a skew-binary forest of complete trees. Sequential allocation
prepends a leaf, or combines the first two equally weighted trees beneath the
new entry. Tree roots hold the newest identity; left then right subtrees cover
successively older contiguous ranges. Lookup skips whole ranges and descends
one balanced tree. Appends perform at most one merge; lookup traverses
logarithmically many forest/tree nodes. The newest entry retains a direct path.
Only trusted sequential VM allocation appends entries to this internal index.
`bufferRecord:` serializes a snapshot on demand. `saveBuffer:record:`
replaces that snapshot and discards the old item lines. The next buffer
operation decodes the replacement once. Individual items still use JSON.
Appending still copies the growing string of item lines.

An indexed-lookup regression checks every identity at allocation counts around
merge boundaries through 1,024 buffers. Its maximum measured lookup cost is
470 host-VM instructions, with a 600-instruction ceiling. It also checks signed
integer endpoint identities, missing entries, old/middle/new record updates,
and execution reset. The packaged index driver verifies all 128 identities,
shared mutation, and invalid identities in source and bootstrap-VM modes.

A compiled-VM regression requires updating the newest of 64 buffers in
fewer than 80 instructions. It checks oldest-entry
updates, unrelated records, absent/empty records, reset, and an exact Unicode
content boundary. The packaged buffer-record driver checks shared aliases,
independent buffers, cursor reset, exact content/allocation ceilings, failure
recovery, and re-execution in source/conformance and bootstrap-VM modes.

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
`peek`, `next`, `isEmpty`, and the zero-argument Number query `position`. The
position counts consumed Unicode scalars or normalized token records, not bytes.
Peek and position never advance; next advances only while an item exists, and
aliases/function arguments observe the same position. Empty records count and
EOF reads saturate at the input count. The query reads the language-owned cursor
record; it does not delegate child cursor positioning to the outer host.

`SourceCursor.resetTo:` borrows one String and returns Unit. It replaces the
input and resets position to zero while retaining cursor identity; aliases
observe the replacement. It consumes no child cursor allocation slot. The
replacement must fit the existing per-cursor character limit. Wrong arity,
wrong type and oversized input fail before mutation. Previously returned
strings remain valid. TokenCursor does not support this selector. Host,
bytecode and native providers implement the same state transition; the native
provider drops the obsolete source root and clears scan/lookahead caches.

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

TokenCursor also supports `prefix:` with one Number count. Unlike lookahead,
this query starts at the cursor's original input, not its current position.
Negative counts clamp to zero and oversized counts to the input count. The
language-owned implementation joins normalized item records in bounded buffer
chunks, retaining empty records at chunk boundaries; it does not move the cursor
or delegate the query to an outer native cursor. SourceCursor rejects it.

TokenCursor `takeUntil:` takes one borrowed String of newline-separated stop
rows. It consumes rows before the first exact stop match, returns those rows
joined with newlines, and leaves the stop row unconsumed. It uses the same row
normalization and cursor advancement as `advanceUntil:`. An empty result may
represent zero rows or one empty row; compare cursor positions when the count
matters. Empty stop lists consume through EOF. Wrong argument kinds or arity
are rejected. Native capture retains the existing string byte limit; the
language VM retains its cursor and string limits.

`advanceUntil:prefix:` takes borrowed String stop rows and a borrowed String
prefix, stops before the first exact row or prefix match, and returns the count
consumed. An empty prefix stops immediately. `previous` returns the normalized
last consumed row without advancing; before consumption it returns an empty
String. Empty consumed rows also return empty, so position distinguishes these
states. Non-consuming queries and EOF reads retain the predecessor. SourceCursor
rejects both selectors. See [call-validation scanning](compiler-call-prefix-scan.md).

TokenCursor `advance:` takes one Number, clamps nonpositive counts to zero and
positive counts at EOF, updates the shared language-owned position and returns
the number of normalized records consumed. It does not allocate another cursor
or delegate movement to the outer host. Blank records count. SourceCursor rejects
the selector; invalid arity/type leaves the cursor unchanged. The existing
cumulative allocation and character limits still apply.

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
`setJson:value:`, `string:`, `number:`, `bool:`, `object:`, `array:`, `has:`, and `encode`.
`has:` accepts one String key and returns presence independently of field value
or type, including null, false, zero and empty strings. It does not mutate the
object or allocate a field. Arrays and scalar JSON receivers reject it. See
[JSON key presence](json-key-presence.md) for cross-backend verification. Native C
supports [public JSON parsing](native-json-number-normalization.md). ScalarVm's
source-owned parser delegates numeric conversion to the same bounded numeric
adapter; syntax, tree construction and materialization quotas remain source-owned.
Fields are stored as escaped-key/typed-record pairs. Language-owned insertion
and replacement preserve lexicographic key order through the shared language-owned
`compareUnicodeStrings` function in `runtime/string-order.oox`. The child
`String.compare 2` operation uses that same algorithm, returning -1, 0, or 1 for
Unicode scalar lexicographic order (not locale or normalization order). Empty
strings, prefixes, embedded NUL, and supplementary scalars retain native ordering
semantics. Operand types, stack underflow, and unsupported arities fail explicitly.
Source cursors and scalar/codepoint conversion remain native storage primitives;
the ordering algorithm no longer calls native `String.compare`. Object framing,
typed access, field replacement, snapshot capture,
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
Child `Json.parse` now materializes validated values through the language-owned
`JsonTreeParser`. Ordering is language-owned; cursor/codepoint storage and internal
record serialization still depend on native helpers.

## JSON String Codec

`runtime/json-syntax-parser.oox` owns structural JSON grammar using the string
codec, without calling native JSON parsing. `JsonSyntaxParser.parse:` returns
compact validated text or an empty string with a first-error `diagnostic`.
It accepts root scalars, objects, arrays, null, Booleans, signed integers,
fractions, and exponents. Strings are decoded and requoted; number lexemes and
object member order (including duplicate keys) are preserved, not canonicalized.
`parseUnique:` is an opt-in recursive unique-key syntax mode. It rejects repeated
decoded keys, including escaped aliases and duplicates inside unknown nested
objects or arrays. Canonically quoted keys frame the per-object inventory, so
embedded controls cannot inject inventory records. Mode is a call argument,
not mutable parser state; a failed strict call does not change later `parse:`
semantics. Ordinary `parse:` and tree materialization retain their existing
duplicate behavior. Unique-key syntax does not enforce a claims schema, numeric
representation limits, authentication or expiry.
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
inside the source and compiled `.oox` scalar interpreter.
Native internal record serialization and bootstrap execution remain dependencies.
The host-seeded differential test retains a bounded 120-second parent execution
deadline: although a full-suite run passed at 30 seconds after these optimizations,
a repeated concurrent run still exceeded that deadline. Production defaults are
unchanged, and stable 30-second comparative execution remains an open gate.

`runtime/json-tree-parser.oox` performs a second, validated pass into internal
typed records. Objects sort decoded keys and retain the last duplicate, including
escape-equivalent keys. Nested objects are detached snapshots when retrieved;
array getters return encoded text, matching the existing API. Parsed objects and
arrays support existing setters and append operations. Root strings, Booleans,
null, and numbers use a JSON scalar heap reference supporting `encode` and JSON
insertion, not object/array mutation.

Numbers use the pinned provider's canonical encoding: `-0` becomes `-0.0`,
`1.00E+02` becomes `100.0`, and nonzero positive overflow such as `1e9999`
reports a parser diagnostic. Integer values through u64 remain exact. `number:`
getters accept only canonical integer-form signed-64-bit values through the
language-owned checked parser; floating encodings and larger integers fail.
The narrow `Json.numberEncoding` adapter returns an empty String for invalid or
out-of-range numeric tokens. Resource failures remain failures rather than being
converted to invalid-input results.

Input and compact/materialized text are bounded in Unicode scalars, and the
syntax pass counts aggregate item occurrences (including overwritten duplicates)
and container depth, with a ceiling of 64. Parsing builds temporary records
before committing one root heap identity. Syntax, representation-character, or
allocation failures cannot consume a JSON identity or modify existing heap
records. Nested snapshots do not allocate identities until explicitly retrieved.
Each materialized descriptor, field, and framed field list additionally has a
65,536-scalar representation ceiling. Escaping nested snapshots can reach this
limit before the input/depth ceilings; failure leaves the root unallocated.
Parent call-depth, execution, and instruction limits still apply; these logical
limits do not bound total temporary memory. The self-hosted engine test uses a
256-frame parent test profile, without changing production defaults.

The packaged `runtime-json-parse` harness checks getters, failed-parse allocation
state, and recovery on the same VM. Engine regressions also cover nested mutation,
detached snapshots, Unicode keys, lexical numbers, exact resource boundaries,
wrong operand types, heap exhaustion, and executable-compiler child execution.
Decimal formatting uses a fixed negative power table rather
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

Remaining Phase 2 work includes complete runtime conformance, typed failures, source
traces, total allocation
budgets, cancellation, and provider isolation. The compiler and representative
site must eventually run through the language-owned runtime before the Rust VM
can be removed. Linux evidence is still required in addition to local macOS
checks.

## Scoped Configuration

Child `Config.get` and `Config.set` use the language-owned `StringSettings`
store. Embedders seed it with `[vm setting: key value: value]` and must check
the returned diagnostic. Each execution clones that seed; child writes never
change the seed or inherit the parent host configuration. Missing child keys
fail explicitly, while existing empty values and empty keys are valid.
The store's internal `get:` returns an empty string for missing keys; child
dispatch checks `has:` first to preserve the native missing-key failure.

Defaults are 1,024 bindings and 65,536 encoded Unicode scalars, adjustable with
`configurationLimits:characters:`. Both limits must be positive. Accounting
includes escaped key/value strings and two newline delimiters per pair.
Escaping preserves NUL, newlines, quotes, and Unicode. Rejected writes leave
bindings unchanged; execution after success or failure starts from the seed.
Tests cover exact limits, replacements, clone independence, invalid operand
types/arities, missing keys, and parent-secret isolation. The packaged driver
also covers executable compiler lowering of nested message arguments on field
receivers.

This bounds the stored representation, not total temporary host memory.
Native cursor/string storage and outer host configuration remain dependencies.
These settings grant no file capability: compiler file access and complete
compiler execution inside the child runtime remain open gates.

## Read-Only Source Provider

`SourceFiles` supplies child `File.read` and `File.exists` from an explicit
snapshot, not the host filesystem. Embedders grant each relative path and its
content with `[vm source: path content: content]`, checking the returned
diagnostic. No grant is created by filesystem capability metadata. A module
declaring that capability fails if the provider has no grants. Missing valid
paths return false from `File.exists`; reads fail with `source file not granted`.
`File.write` and all other file operations remain unsupported.

Paths are portable slash-separated relative names, limited to 4,096 Unicode
scalars. Empty names/components, absolute paths, dot/traversal components,
backslashes, colons, control characters, and DEL are rejected. There is no host
path resolution or symlink traversal: names identify only snapshot entries.
Content can contain any supported Unicode string, including empty strings,
NUL, and newlines. No bytecode or `.oox` interpretation occurs in the provider.

Defaults are 64 files and 1,048,576 encoded scalars across the escaped framed
path/content pairs. `sourceLimits:characters:` sets positive ceilings. Exact
accounting uses the same two-delimiter representation as `StringSettings`.
Rejected grants/replacements are transactional; shrinking limits below the
existing snapshot makes execution fail before any child instruction. Child
execution cannot mutate these grants, which persist across executions.
The packaged isolation/recovery driver runs through the executable compiler.
The self-seeded compiler test also executes a compiler-produced file-reading
program inside its compiler-produced runtime with explicit source grants.

This is the first read-only provider contract, not live filesystem support or
a Rust-free deployment. Embedding acquisition of real files, source cursor and
string storage, total temporary-memory accounting, broader I/O, and complete
compiler-in-child execution remain unfinished.

The large self-seeded runtime corpus uses an explicit 120-second parent-VM
deadline per execution, including deep JSON cases that exceeded the default
30-second deadline locally. This is a bounded test profile, not a production
timing result or a change to runtime defaults.

The larger provider import graph also exposed the compiler artifact's existing
50-million-instruction ceiling during message-arity validation. The compiler
now memoizes exact and missing-selector lookups in token records, invalidating
the cache on every declaration addition and compilation reset. A focused test
checks warm-lookup instruction reduction, unary and parameterized declaration
invalidation, missing-argument diagnostics, and reuse across compilations.
The compiler's instruction ceiling is unchanged.

## Compiler In The Child Runtime

`harnesses/runtime-compiler-child.ooxh` runs the actual compiler bytecode inside
`ScalarVm`, using explicit `compiler.mode`/`compiler.input` settings and two
read-only source grants. The compiler resolves a relative import and emits a
program with a class, constructor, field, selector, and cross-module function.
The same VM then executes that emitted bytecode and checks the expected output;
the imported library's independent `main` must not execute. The artifact is
loaded by the trusted embedder, not acquired through child filesystem access.

The harness compares source execution with executable-compiler-produced parent
bytecode. Its explicit parent profile is 200 million instructions, 120 seconds,
and 256 call frames; the child has 250,000 instructions, 128 frames, and explicit
stack/local/cursor/buffer/output ceilings. Production defaults are unchanged.
The engine regression seeds a fresh artifact with the `.oox` compiler using
the existing compiler invocation profile and a 64 MiB compiler worker stack;
it does not require a previous build artifact.

The VM indexes admitted functions and constants. It reuses up to eight
parsed declarations by exact encoded content. A ninth distinct declaration
starts a fresh cache. The VM also remembers up to 256 resolved branch
targets and 256 message splits per execution. Branch keys include the
function name so two functions may use the same label. After either table
fills, uncached operations use the ordinary lookup. Every execution clears
all three caches. These bounds cover entry counts, not total memory.

The [application audit](native-applications.md#nested-compiler-limits)
requires both the import and lexer workloads to complete inside the
80 million instruction parent. It also checks the compiled lexer and
compiled self-reproduction under independent child limits.

This establishes a real imported-program compiler/runtime round trip, not the
entire compiler migration. Full compiler self-reproduction inside the child,
all compiler modes, production timing/memory limits, native storage replacement,
portable provider binding, and a Rust-free launcher remain open gates.

## Program Admission Limits

`ScalarVm` defaults to 1,048,576 Unicode scalar values of module input, 8,192
retained program records, and 2,097,152 Unicode scalar values in the retained
program tables. The embedding selector `programLimits:input:characters:` sets
these positive ceilings; execution resets accounting but preserves the profile.
Input is checked before tokenization. Record and character admission is
transactional before appending to constants, functions, classes, imports, or
debug locations. Function bodies with invalid branches are not admitted.

Each constant descriptor plus its newline is one record. Each function, class,
and debug key plus newline, encoded JSON descriptor, and final newline is one
record. Imports count both retained path copies and their two newlines as one
record. Class methods and constructors count independently as functions. Existing
per-import and per-debug limits still apply. Failed admission never runs child
instructions; a later execution starts with empty tables and counters.

The packaged `runtime-program-limits` harness checks rejection and recovery in
source and executable-compiler-produced execution. Engine coverage checks exact
input and aggregate framed-table boundaries, Unicode input, all five table kinds,
invalid profiles, transactional counters, and reuse in both native execution paths.

These are input and retained-representation limits, not total-memory accounting.
The embedder already owns the input string; creating a native source cursor may
allocate before the size check. Candidate record encoding, loader buffers, active
code/label snapshots, function-cache copies, and frames are not included in the
aggregate table counter. Peak-memory and production timing acceptance remain open.

The larger runtime initially exceeded the executable compiler's existing
50-million-instruction ceiling. Its block scanner now keeps cursor/depth state
locally rather than repeatedly accessing shared fields and calling a per-token
helper. Nested, unterminated, empty, and trailing-token cases plus a bounded
large-block regression cover the change. The compiler ceiling is unchanged.
The same local-cursor pattern also removes shared-field/helper overhead in field
registry and declared-name lookup. Top-level function emission skips completed
class bodies. Debug metadata walks a line cursor rather than copying successive
source suffixes; regressions preserve line offsets, blank lines, trailing lines,
and omission of imported entry points. Formatter work is measured independently
of loader admission overhead while retaining end-to-end output comparisons.
Successful self-field validation retains only the last class/field pair. Exact
pair matches avoid a repeat registry scan; failed lookups are never cached, and
each compilation clears it. The registry only grows within a compilation.
Coverage checks warm work, class isolation, failure non-caching, and reuse after
the registry is reset.

## Compiler-Sized Source Cursors

The self-compilation probe exposed an 8 MiB host token-buffer failure: source
cursors expanded every input scalar into a separate JSON string descriptor.
`runtime/source-cursors.oox` now owns a linked handle store for source cursors,
reusing the existing primitive cursor provider without adding a native API.
The VM retains only count/position metadata in its cursor table. Peek and next
operate on the same stored cursor identity; aliases share advancement, distinct
cursors remain independent, exhaustion preserves NUL behavior, and execution
reset drops the old handle chain. Input-character and allocation ceilings are
unchanged and rejected input never inserts a handle.

`runtime-compact-source-cursor` admits the actual compiler source (over 262,144
scalars) without per-character JSON expansion, across source and compiler-produced
bytecode execution. Focused engine tests also cover Unicode, embedded NUL,
aliases, independent cursors, exact limits, failed admission, and reset.

`runtime/value-sizes.oox` counts runs of common ASCII characters in batches
and advances one scalar at a time over other characters. Cursor creation,
cursor reset, stack admission and local updates check their own ceilings
against the resulting scalar count. The cache holds up to two strings of
4,097 through 1,048,576 scalars. Failed measurements never enter the cache,
and execution resets it. Framing
characters are charged separately. Retained cache snapshots, native cursor
storage, transient copies, and total peak-memory acceptance remain open bounds.

The enlarged runtime exposed the compiler's existing 50-million-instruction
ceiling during function emission. Class emission now retains the non-class token
stream for the function pass, avoiding a second scan of every class body. Block
skipping advances the existing cursor rather than copying/reparsing its suffix.
Function/class/message name scans use local cursors instead of per-token helper
dispatch through shared compiler fields. The compact cursor and size-cache
libraries include no-op standalone entry points for per-source artifact
generation; linked import graphs omit those library entry points.
Focused tests check nesting, trailing cursor position, function ordering around
classes, and per-compilation reset. The compiler/runtime round trip passes with
the original compiler instruction limit; this does not establish child
self-reproduction or production timing acceptance.

Run `./bin/oox harness harnesses/runtime-compiler-self-probe.ooxh` after building
to attempt complete compiler self-reproduction inside the child. This diagnostic
probe is deliberately not a passing release gate: it requires exact equality
with the loaded compiler artifact, not merely a completed invocation. Its
explicit test profile is 50 million child instructions and a 500-million-step,
180-second parent limit. Current attempts get beyond the cursor expansion
failure but exceed the parent instruction budget. Full self-reproduction,
production resource acceptance, and removal of native storage are unfinished.

Final compact-cursor verification on 2026-10-02: 312 engine tests, 64 CLI tests,
and 234 package harness checks passed across 73 sources. Release verification
reproduced the compiler and package artifacts exactly; isolated installation,
the installed cursor harness (two checks), compiled HTTP smoke testing (six
requests, zero failures), and release audit passed. The strict child
self-reproduction probe was rerun with the reproduced compiler artifact and
still exceeded 500 million parent instructions in `measure:ceiling:` called
from `pop`. Retained stack-value size metadata is the next performance target;
the two-entry size cache does not prove full compiler resource acceptance.

## Retained Stack Sizes

The operand stack retains a parallel decimal size list. Each successfully
admitted value records its exact Unicode-scalar charge including the value's
newline framing. Pop releases that recorded charge without scanning the value
again or consulting the two-entry size cache. Calls suspend and restore the size
list alongside the value stack; frame completion and execution reset discard
both. Lowering a configured ceiling after admission does not prevent releasing
an already retained value. Rejected pushes insert neither a value nor a size.

Size entries are internal bookkeeping, not guest-provided declarations. Their
count follows the existing aggregate stack-value ceiling. A positive signed
64-bit size uses at most 19 decimal digits plus a newline, so retained size-list
text adds at most 20 scalars per admitted stack value before frame JSON encoding.
This overhead is separate from the existing encoded-value character charge;
frame encoding, copies, and total peak memory are still not globally bounded.
Missing, nonpositive, unparsable, or frame-charge-exceeding metadata fails before
mutating the stack. Trusted embedders must not forge otherwise plausible sizes
or modify the internal value/size lists independently.

Focused tests clear the size cache before popping three large Unicode values,
require fewer than 500 parent instructions for all three pops, verify exact
counter release, reject invalid metadata transactionally, and recover on reset.
Existing source/bytecode frame-budget tests exercise suspension, restoration,
discarded frame values, errors, and reuse. This removes a measured rescan cost;
it does not prove full compiler self-reproduction or zero-Rust execution.

With retained sizes, the strict self-compilation probe still exceeds the same
500-million-instruction parent profile, now in `measure:ceiling:` reached from
`cursorMessage:arity:receiver:arguments:` through `push:` rather than from `pop`.
Push-time measurement and descriptor construction remain performance work. This
is evidence that the pop rescan was removed, not that the overall resource gate
passed.

Retained-size verification on 2026-10-02: 313 engine tests and 64 CLI tests
passed. Release verification built 73 sources, passed 234 package checks,
reproduced all compiler/package artifacts exactly, and passed benchmarks and
isolated installation verification. The installed stack-budget harness passed
both source and compiler-produced bytecode checks; compiled HTTP smoke testing
completed six requests with zero failures, and release audit passed. The strict
child self-compilation probe remains a verified failure under its unchanged
parent instruction profile.

## Derived Scalar Admission Sizes

Source-cursor peek/next now admit their single-scalar results without rescanning
the encoded descriptor. The path verifies one Unicode scalar, preserves native
string descriptor encoding, and derives the exact charge from JSON escaping:
30 scalars for an ordinary character, 31 for quote/backslash or a short control
escape, and 35 for a six-character control escape, including stack framing.
NUL exhaustion follows the six-character escape rule. Source cursor advancement
and failed-push behavior remain unchanged; token cursor results still use
measured admission.

Internally constructed booleans use language-owned canonical descriptors with
charges of 29 (`true`) or 30 (`false`) including framing. Arbitrary bytecode
literal operands still follow existing parsing and measured admission. A shared
`pushSized:characters:` helper checks existing errors, aggregate value limits,
positive charges, and available character budget before committing the value
and its size record. Derived sizes are trusted implementation metadata, never
guest-supplied allowances; embedders must not pass forged size arguments.

Differential tests cover all scalars from U+0000 through U+00FF plus line and
paragraph separators, both sides of the surrogate range, supplementary Unicode,
and U+10FFFF. They compare actual descriptor encoding, exact-limit admission,
one-under rejection, empty/multi-scalar failures, counter release, and error
precedence. Character and boolean specialized admission each use less than half
the parent instruction work of measured admission in the tested corpus; this
is not a wall-clock or total-memory bound.

The strict compiler self-reproduction probe remains a failure under its
unchanged 500-million-instruction parent profile, in generic `push:` measurement.
Eliminating these validated scalar rescans does not establish complete child
self-hosting, native storage removal, or production acceptance.

The enlarged runtime initially crossed the compiler's unchanged 50-million-step
artifact-compilation ceiling. Compiler bytecode emission now collects function,
class, and message names in one pass with independent name-consumption state,
then resolves `main` by exact membership rather than rescanning every token.
Differential tests compare the combined pass against the public independent
scanners across 1,555 short streams, including adjacent keywords, malformed
names, EOF, and reset; a large-stream test requires reduced instruction work.
Entry lookup tests preserve duplicate-name, prefix, and malformed-token behavior.

Derived-size verification on 2026-10-02: 316 engine tests and 64 CLI tests passed.
Release verification built 73 sources, passed 234 package checks, reproduced all
compiler/package bytecode exactly, and passed benchmarks plus isolated launcher,
self-reproduction, and host-ABI checks. The installed compiler-sized cursor
harness passed both checks; compiled HTTP smoke testing completed six requests
with zero failures, and release audit passed. A fresh strict child
self-compilation probe with the reproduced compiler artifact still exceeded
500 million parent instructions in generic `push:` measurement.

## Typed Number And Unit Admission

Internally constructed signed integer results now use `pushNumber:`. It builds
the canonical number descriptor directly instead of round-tripping through
native JSON parsing/encoding, measures only the existing primitive's decimal
text within a 20-scalar ceiling, and admits that length plus 27 scalars for the
descriptor wrapper and stack framing. Zero, negative values, and both signed
64-bit endpoints retain their exact representation. Primitive decimal formatting
and string/cursor storage remain native providers; guest `Number.toString` keeps
its existing language-owned algorithm. Arbitrary numeric bytecode literal text
still uses the original parsing and measured admission path.

Internal unit results use their canonical descriptor and a fixed framed charge
of 16 scalars. Both paths use the shared admission guard, retained size metadata,
frame accounting, and reset behavior. Typed arithmetic results, integer parsing,
Unicode codepoints, string comparison results, buffer counts, and unit-returning
primitives now use these paths without changing operand validation.

Differential tests compare actual encodings and charges around every decimal
digit transition and the signed 64-bit endpoints. They check exact and
one-under character ceilings, value-limit error precedence, transactional
rejection, counter release, and reduced parent instruction work for every
tested number/unit case. Existing source/bytecode integer-formatting regressions
remain passing. These are descriptor-construction and admission improvements,
not evidence of complete self-hosting, total peak-memory acceptance, or Rust
removal.

Typed number/unit verification on 2026-10-02: 317 engine tests and 64 CLI tests
passed. Release verification built 73 sources, passed 234 package checks,
reproduced all compiler/package bytecode exactly, and passed benchmarks plus
isolated launcher/self-reproduction/host-ABI checks. The installed scalar harness
passed both compiled checks, including integer parsing/formatting cases; compiled
HTTP smoke testing completed six requests with zero failures, and release audit
passed. The strict child compiler self-reproduction probe still exceeds its
unchanged 500-million-instruction parent profile in generic `push:` measurement.

### Opcode Operand Extraction

Instruction dispatch now skips the fixed ASCII prefix after validating the
complete opcode and its space separator. It no longer calls the generic
`tail:` scanner to rediscover that same separator. Generic `head:` and `tail:`
remain unchanged for other parsing paths, including message targets.
Operand whitespace, empty strings, quoted text, newlines, and Unicode are
preserved exactly. Unsupported opcode diagnostics and execution limits remain
unchanged; no cache or native provider was added.

A differential regression covers all 14 affected opcode prefixes against
`tail:`. One hundred jump dispatches use 8,700 host-VM instructions instead of
18,700, with a 9,500-instruction ceiling. This measures that dispatch fixture,
not whole-runtime throughput, retained memory, or child self-reproduction.
