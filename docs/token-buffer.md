# Token Buffer

Created by Barrett Breshears.

`TokenBuffer` is the language-owned compiler boundary for a mutable stream of
lexical tokens. It is declared in `stdlib/core.oox` so the lexer and parser can
depend on an Objective Oxide protocol rather than a bootstrap-specific string
representation.

## Contract

- `append(token)` appends one normalized token.
- `next()` yields the next token in insertion order.
- `reset()` rewinds the read cursor without discarding buffered tokens.
- `count()` reports the number of buffered tokens.
- `isEmpty()` reports whether the read cursor is exhausted, not whether tokens
  are retained. Appending after exhaustion makes the appended token readable.
- `join()` materializes the buffered stream once, separated by newlines.
- `text()` materializes all retained tokens without separators.

The future self-hosted lexer will append structured token records to this
buffer, and the parser will consume them through `next()` and `reset()`.
Implementations must preserve insertion order, use bounded cursor state, and
avoid repeated full-stream string concatenation. Both source and bytecode
runtimes enforce an 8 MiB aggregate token budget, including newline separators
used by `join()`, so compiler token streams cannot grow without bound.

The bootstrap engine implements `TokenBuffer.new()` and these messages in both
source execution and bytecode execution. The self-hosted compiler uses it for
its primary lexer, declaration parsing, and bytecode statement traversal.

The generated C backend also supports this contract with 1024 live buffers,
65536 live token entries, and the same per-buffer 8 MiB aggregate byte bound.
Unreachable buffers/entries are collected, including strings held only by
tokens. These are native-profile limits, not evidence that the full compiler
can yet run without the bootstrap. See [native execution](native-c-backend.md).

`SourceCursor.new(source)` is the paired linear traversal primitive. It exposes
`peek`, `next`, `isEmpty`, and `position` without allocating a new source suffix for every
character. `compiler/ooxc.oox` now uses it for its primary lexer path.

`[cursor takeAsciiWhile: alphabet]` takes one borrowed String and returns the
maximal consecutive run of ASCII characters present in that alphabet. The
first nonmember, any non-ASCII scalar, and EOF stop the run without consuming
the boundary. Empty alphabets and EOF return empty text. Duplicates and ASCII
NUL are allowed in the alphabet; actual NUL is consumed only when explicitly
included and is not confused with EOF. Position advances by consumed scalars,
and borrowed handles observe the same state. Non-ASCII alphabets, wrong types,
and wrong arity fail before moving the cursor. Token cursors do not support it.
Source execution, bytecode, the scalar VM and generated C share this contract.
Native results retain their source allocation, and alphabet validation and
source scanning remain metered under the existing instruction/deadline limits.
This primitive carries no identifier, number, whitespace or import policy:
`SourceSyntax` supplies its exact ASCII alphabets and still admits the entire
parent before publishing imports or compiler tokens.

`TokenCursor.new(tokens)` is the matching traversal contract for newline-
delimited lexer output. It is the migration boundary for parser and validation
passes that still use recursive string-line traversal.

`[tokens advanceUntil: stops]` skips rows until the next exact member of the
newline-delimited `stops` String, leaving that row unread. It returns the number
of rows consumed. EOF returns zero without moving; an empty stop list consumes
the remaining rows. A stop list containing an empty row can match an empty
token. Both inputs use the existing CRLF row normalization; an unterminated
trailing carriage return remains part of its row. Matching preserves Unicode
and embedded NUL bytes and does not treat substring matches as membership.
Wrong argument types or arity fail before movement. Source cursors do not
support this message. The compiler chooses its own stop rows; the adapter
contains no declaration, scope, type or diagnostic policy. Native scanning is
metered under the existing instruction and deadline limits.

Both cursor contracts are also implemented by the generated native backend.
`SourceCursor` EOF is a NUL scalar; `TokenCursor` EOF is empty text. Token lines
normalize CRLF, and `tokenAt:`, `remaining`, `callTokens` and `callTokensAfter:`
do not move the cursor. Balanced call capture requires `lparen` at the selected
position, includes the closing `rparen`, and preserves the available suffix for
an unclosed call. Native cursor views retain their input allocation, and 1024
combined live source/token cursor slots are admitted before explicit exhaustion.

`[cursor position]` takes no arguments and returns a Number: the zero-based count
of consumed Unicode scalar values for `SourceCursor`, or consumed normalized
records for `TokenCursor`. Empty token records count; UTF-8 bytes and CRLF bytes
are not position units. The query does not advance or allocate another cursor.
Peek, lookahead and non-consuming token extraction leave it unchanged;
successful `next` advances it once, while repeated EOF reads remain at the input
count. Borrowed handles share
the position. This contract is implemented by the source interpreter, bytecode
VM, language-owned scalar VM and generated C backend. Ordinary object methods
named `position` retain their declared behavior. Wrong cursor-message arity fails
instead of moving the cursor.

`[cursor advance: count]` is a TokenCursor-only traversal operation. It takes one
Number, consumes at most that many normalized records, and returns the actual
number consumed. Nonpositive counts are no-ops; positive counts clip at EOF.
Blank records count, borrowed handles observe the updated position, and retained
prefix/remaining strings stay valid. Wrong arity or argument type fails without
moving the cursor. `SourceCursor` does not support this operation; ordinary
objects may still declare their own `advance:` method. Source execution, the
bytecode VM, the scalar VM and generated C implement the same contract. Native
execution charges each consumed record and its scanned bytes to the existing
instruction/deadline budgets; it does not admit an unmetered bulk skip or raise
the cursor allocation limits.

The compiler uses this primitive only to align validation cursors. Declaration
selection, capture, restart and fallback behavior remain language-owned.

`[cursor prefix: count]` is a TokenCursor-only String query over the first
`count` records of its original input, independent of current position. Negative
counts clamp to zero and oversized counts clamp to the input count, including
signed Number extremes. It joins normalized records with LF, preserves empty
records and a terminal lone CR, and never moves the cursor. The source
interpreter, bytecode VM, scalar VM and generated C implement this contract;
SourceCursor rejects it. Counts must be Numbers and arity must be exactly one.

The current protocol parser accepts zero-argument requirements without return
annotations. The concrete `String`, `Number`, and `Bool` result types above are
part of the TokenBuffer design contract and will be encoded once protocol
return annotations cover zero-argument requirements.
