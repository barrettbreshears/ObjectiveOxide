# Bulk compiler lexemes

The ordinary lexer consumes identifier and decimal-number suffixes with the
existing `SourceCursor.takeAsciiWhile:` primitive, then joins the suffix to the
already-consumed first character. Identifier continuation accepts exactly ASCII
letters, underscore and digits; decimal continuation accepts exactly ASCII
digits. Delimiters, Unicode, NUL and EOF remain unconsumed for the enclosing
lexer to handle. Keyword classification and numeric validation are unchanged.

The import-projection lexer retains its bounded-prefix identifier loop and its
existing number-discard loop. It does not materialize arbitrarily long projected
identifiers to detect `import`. No host builtin or resource ceiling was added.

A frozen character-scan oracle compares 2,160 normal/import-mode runs, including
the compiler source, 32,768-character identifiers/numbers, a token-buffer chunk
boundary, keywords, prefixes, malformed characters, Unicode, NUL, comments,
delimiters, EOF and repeated compiler use. Complete token strings and five lexer
state fields agree. The combined fixture uses 28,276,479 instructions instead of
34,289,021. Full native/package qualification is required in addition to this
isolated comparison.

All 269 active compiler tests (23 ignored), 411 package tests and 434 native
message checks pass. Compiler/backend bytecode and C reproduce exactly; the
executable pipeline passes 112 checks plus eight retained executions. Build
completes for 238 sources/four models. Benchmarks, security, editor metadata
and six local server requests pass.

The native compiler-body diagnostic falls from 119,469,953 to 117,169,348
instructions, saving 2,300,605. It remains 37,169,348 over ordinary admission.
Entry acceptance is still 134/142 with the same eight budget failures; these
entry checks are partial policy rather than complete typechecking. All four
production gates remain open. Evidence is retained in
`build/verification/compiler-bulk-lexemes/`.

Both optimized and sanitizer package profiles reproduce all 238 artifacts, with
ten refusal checks. Release audit remains 21/29 and formatting reports 18 files.
No installation, deployment, live-provider call or persistent image export was
performed.
