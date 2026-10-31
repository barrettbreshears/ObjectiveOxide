# Structural token seeking

The compiler owns its token policies in Objective Oxide. Nine scans now ask
`TokenCursor.advanceUntil:` to skip rows that cannot affect their result:
library-scope and block brace scans; known type/protocol collection; function,
class and message name collection; and class-field scanning/indexing. The
existing handling of each selected token remains in the compiler.

The generic cursor adapter accepts a newline-delimited String of exact stop
rows, consumes only nonmembers, leaves the matching row unread, and returns the
number consumed. It shares the existing TokenCursor row normalization and EOF
rules. It carries no compiler policy. Native iteration retains instruction and
deadline checks; no admission limit is raised. The interpreter, bytecode VM,
source scalar VM and native backend implement the same operation.

The backend was first rebuilt and exactly reproduced with selector admission
and emission support, before compiler source began using the new operation.
The compiler/backend bytecode and generated C then reproduced exactly again.
This keeps the executable seed transition valid.

`compiler_cursor_seek_reference.json` freezes the nine old methods. Differential
tests compare results, scope diagnostics, name tables, field state and cursor
positions on canonical, malformed, empty, CRLF, Unicode and long skipped-row
fixtures. Adapter tests independently compare interpreter, bytecode, source VM,
optimized native and sanitizer output. Historical performance tests isolate
their pre-seek implementations, retaining their original work assertions; the
new differential tests cover the production methods.

The retained current-source checkpoint is
`build/verification/compiler-token-seek/`. Native work is 131,117,277 instructions,
down 6,974,092 from 138,091,369. It remains 51,117,277 above the unchanged admission
limit. All 265 compiler tests, 411 package tests, 434 native message checks, and
both 238-artifact package profiles pass. Entry acceptance remains 134/142.
Exact executable bootstrap passes 112 checks and eight retained executions.
Release audit remains 21/29; formatting still reports 17 files.
These results do not establish full native typechecking or production readiness.
