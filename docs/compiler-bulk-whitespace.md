# Compiler whitespace spans

Before classifying a token, the lexer consumes a maximal ASCII space/tab/CR/LF
span with the existing `SourceCursor.takeAsciiWhile:` primitive. It then checks
the next character with the original Unicode whitespace predicate. Each accepted
non-ASCII whitespace character (or ASCII vertical tab/form feed) is consumed
individually, followed by another ASCII span. EOF, NUL, zero-width space, BOM and
other non-whitespace remain boundaries. Normal and import-projection modes share
this behavior; no syntax, provider or resource limit changes.

A frozen version of the former character loop agrees across 13,140 lexer runs.
The comparison includes every pair of the 25 Unicode White_Space characters,
ASCII/Unicode mixtures, CRLF, EOF, NUL, BOM/zero-width boundaries, comments,
imports, dense tokens, long whitespace spans, buffer chunking, compiler source
and repeated compiler use. Complete token strings and five lexer-state fields
match. The combined fixture uses 30,723,681 instructions versus 38,050,104.
All 270 active compiler tests (23 ignored), 411 package tests and 434 native
message checks pass. Compiler/backend bytecode and C reproduce exactly; fresh
executable bootstrap passes 112 checks plus eight retained executions. Build
completes for 238 sources/four models; benchmarks, security, editor metadata and
six local requests pass.

Native compiler-body work falls from 117,169,348 to 116,285,505 instructions,
saving 883,843. It remains 36,285,505 above ordinary admission. Entry acceptance
remains 134/142 with eight budget failures and partial-policy coverage. This
does not establish full typechecking, default-host migration or production
readiness. Evidence is retained in
`build/verification/compiler-bulk-whitespace/`.

Both optimized and sanitizer native package profiles reproduce 238 artifacts,
with ten refusal checks. Release audit remains 21/29; formatting reports 18
files. No installation, deployment, live-provider call or persistent image
export was performed.
