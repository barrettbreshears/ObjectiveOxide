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
`peek`, `next`, and `isEmpty` without allocating a new source suffix for every
character. `compiler/ooxc.oox` now uses it for its primary lexer path.

`TokenCursor.new(tokens)` is the matching traversal contract for newline-
delimited lexer output. It is the migration boundary for parser and validation
passes that still use recursive string-line traversal.

Both cursor contracts are also implemented by the generated native backend.
`SourceCursor` EOF is a NUL scalar; `TokenCursor` EOF is empty text. Token lines
normalize CRLF, and `tokenAt:`, `remaining`, `callTokens` and `callTokensAfter:`
do not move the cursor. Balanced call capture requires `lparen` at the selected
position, includes the closing `rparen`, and preserves the available suffix for
an unclosed call. Native cursor views retain their input allocation, and 1024
combined live source/token cursor slots are admitted before explicit exhaustion.

The current protocol parser accepts zero-argument requirements without return
annotations. The concrete `String`, `Number`, and `Bool` result types above are
part of the TokenBuffer design contract and will be encoded once protocol
return annotations cover zero-argument requirements.
