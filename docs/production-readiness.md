# Production Readiness

### Bounded Protocol Claim Traversal

Protocol claims now use paired claim/container TokenCursors instead of one
recursive call per claim. Thirteen differential fixtures run with empty and
pre-existing diagnostics, preserving unknown-protocol order, dispatch of known
claims to requirement validation, missing-method errors, duplicate claims,
blank rows, short/empty container columns, CRLF and unterminated final rows.
A late unknown protocol after 128 known claims with blank container rows now
produces its exact diagnostic at unchanged default call depth; recursion
exhausts that limit. The shared host/bootstrap/native driver also asserts
late-error container alignment and restores its modified fields before the
remaining policies.

Claim, requirement and class-message metadata inventory passes now all iterate
rather than accumulating depth per inventory row. This does not prove complete
type/ownership/conformance parity, unrestricted source-size acceptance or
bounded depth in every compiler pass.

All six selected Rust regressions (three traversal/metadata tests, two parameter
conformance tests and unknown-protocol rejection), both policy harness checks,
385 package checks, 650 tooling tests, 189-source typing (194 core symbols),
formatting and diff checks pass. macOS/offline Linux ARM64 each pass 76
optimized/sanitized linked checks plus 24 graph, 118 compiler, 40 binding and
18 merge cases with exact current self-bytecode reproduction. All four final
native stderr files are empty. Full optimized inventories match at 86/119
accepted, one compiler rejection and 32 instruction-budget failures; all entry
outcomes are unchanged. No full-sweep sanitizer coverage is claimed.

Initial Linux commands failed before execution because Docker Desktop's daemon
was unavailable. Docker Desktop was started in the background and verified
ready; the offline reruns below pass without image/network/limit changes.
macOS evidence: `/private/tmp/oxide-claim-rows-{linked,entries}-mac.{json,err}`;
Linux evidence: `oxide-claim-rows-{linked,entries}-linux-restored.{json,err}`;
logs: `oxide-claim-rows-{units,parameter-units,unknown-unit,focused,package,tooling,typecheck,format,release-audit}.log`.
Read-only release audit retains eight failures. The 33 pending entries,
complete type/ownership parity, authenticated images, native lifecycle,
full-sweep sanitizer and deployment gates remain open. Retained releases
and default Rust dispatch are unchanged; production readiness is not established.

### Bounded Protocol Requirement Traversal

Requirement validation now walks aligned protocol/message/return/parameter/label
TokenCursors instead of recursing per requirement. Thirteen differential column
fixtures run both with empty diagnostics and with pre-existing diagnostics.
They preserve missing methods, return/parameter/label mismatch categories,
first errors, unspecified-return wildcard behavior, unrelated protocol rows,
blank rows, short columns, CRLF and simultaneous independent mismatch categories.
The baseline and current implementations produce identical diagnostic fields.

A required missing message after 128 unrelated rows now produces its exact
diagnostic under unchanged default call depth; the recursive baseline exhausts
depth. A shared host/bootstrap policy tests the late requirement after blank
message rows and resets its diagnostic before the remaining policies. The same
assertion runs in optimized/sanitized native linked verification. Only requirement
traversal is bounded here; protocol claim traversal remains recursive, and
general assignability/ownership/conformance parity is not established.

All four selected Rust regressions (two protocol traversal/metadata and two
existing parameter-conformance tests), both policy harness checks, 385 package
checks, 650 tooling tests, 189-source typing (194 core symbols), formatting and
diff checks pass. macOS/offline Linux ARM64 each pass 76 optimized/sanitized
linked checks plus 24 graph, 118 compiler, 40 binding and 18 merge cases, with
exact current self-bytecode reproduction. All four native stderr files are
empty. Full optimized inventories match at 86/119 accepted, one compiler
rejection and 32 instruction-budget failures; all entry outcomes are unchanged.
No accepted-entry gain or full-sweep sanitizer coverage is claimed.

Evidence: `/private/tmp/oxide-requirement-rows-{linked,entries}-{mac,linux}.{json,err}`;
logs: `oxide-requirement-rows-{units,parameter-units,focused,package,tooling,typecheck,format,release-audit}.log`.
Read-only release audit retains eight failures. The 33 pending entries, remaining
recursive claims, complete type/ownership parity, authenticated fresh images,
native lifecycle and deployment gates remain open. Retained releases and
default Rust dispatch are unchanged; production readiness is not established.

### Bounded Parameter-Name Extraction

Parameter-name extraction now iterates over the prefix before the first opening
parenthesis and over parameter-list tokens instead of recursing per token.
Twelve differential fixtures run through both extraction entry points, retaining
empty/duplicate names, trailing newlines, CRLF, first closing-parenthesis
termination, borrowed/generic token tails and malformed/truncated colon/type
behavior. This intentionally preserves the existing single type-token skip,
not a new type parser. At unchanged default call depth, 128-row extraction and
128-token prefix search now succeed; the recursive baseline exhausts depth.
A real nine-parameter declaration now produces the existing
`function big has more than 8 parameters` diagnostic at default depth rather
than failing in parameter extraction. The shared policy driver checks exact
128-row output in host/bootstrap and optimized/sanitized native execution.

The initial accumulator returned its owned local directly at an early branch,
which the host checker reported as a moved-value error at its final return.
The retained source uses the existing String.concat copy convention for that
early return. Initial unsuffixed evidence is exploratory; only `-final`
verification below applies to the retained ownership-corrected implementation.

All six selected compiler-parameter Rust regressions, both policy checks,
385 package checks, 650 tooling tests, 189-source typing (194 core symbols),
formatting and diff checks pass. macOS/offline Linux ARM64 each pass 76
optimized/sanitized linked checks plus 24 graph, 118 compiler, 40 binding
and 18 merge cases, including exact current compiler self-bytecode reproduction.
All four final native stderr files are empty. Full optimized inventories match
at 86/119 accepted, one compiler rejection and 32 instruction-budget failures;
all entry outcomes are unchanged. Full-sweep sanitizer coverage is not claimed.

Evidence: `/private/tmp/oxide-parameter-extraction-{linked,entries}-{mac,linux}-final.{json,err}`;
logs: `oxide-parameter-extraction-{units,focused,package,tooling,typecheck,format,release-audit}-final.log`.
Read-only release audit retains eight failures. Other recursive traversal,
generic/type/ownership parity, 33 pending entries, authenticated images,
native lifecycle and deployment gates remain open. Default Rust dispatch
and retained releases are unchanged; production readiness is not established.

### Bounded Declaration Parameter-Limit Traversal

Function parameter-limit validation now iterates over its declaration-name
inventory instead of recursing once per name. It still checks every row in
order and preserves the first over-limit diagnostic or an existing diagnostic.
Nine differential cases cover zero/eight/nine/ten parameters, reversed error
order, empty/blank rows, CRLF, duplicate/missing names and prior diagnostics.
These diagnostic cases use depth 64 to isolate unchanged recursive parameter
extraction. A separate 128-distinct-function, zero-parameter case uses the
unchanged default depth: the former traversal fails, while iteration completes
without a diagnostic. The shared host/bootstrap/native driver also checks
128 repeated names against a real zero-parameter declaration.

All five selected compiler-parameter Rust regressions, both policy harness
checks, 385 package checks, 650 tooling tests, 189-source typing (194 core
symbols), formatting and diff checks pass. macOS/offline Linux ARM64 each pass
76 optimized/sanitized linked checks plus 24 graph, 118 compiler, 40 binding
and 18 merge cases, including exact current compiler self-bytecode reproduction.
All four native stderr files are empty. Full optimized inventories match at
86/119 accepted, one compiler rejection and 32 instruction-budget failures,
with no entry outcomes changed. No full-sweep sanitizer coverage is claimed.

Evidence: `/private/tmp/oxide-declaration-limits-{linked,entries}-{mac,linux}.{json,err}`;
logs: `oxide-declaration-limits-{unit,units,focused,package,tooling,typecheck,format,release-audit}.log`.
Read-only release audit retains eight failures. Parameter-name extraction,
other recursive traversals, 33 pending entries, full typing/ownership parity,
authenticated images, native lifecycle and deployment gates remain open.
The default Rust host and retained releases are unchanged; this is not
production readiness.

### Bounded Parameter Arity Counting

Parameter/argument row counting now uses a TokenCursor instead of recursing
once per row. Twelve differential cases preserve count prefixes, empty inputs,
blank rows, CRLF, unterminated final rows and saturation at nine. A 128-row
list returns nine under the unchanged default call-depth limit; the former
recursive implementation exhausts that limit. The shared compiler policy driver
also asserts saturation on its long metadata table. The eight-argument limit
and existing diagnostics are unchanged; other signature/declaration traversals
and unrestricted source-size acceptance remain separate gates.

All 16 selected arity Rust regressions, both host/bootstrap policy checks,
385 package checks, 650 tooling tests, 189-source typechecking (194 core symbols),
formatting and diff checks pass. The initial restricted tooling run failed
25 fixture checks; the approved execution rerun passes all 650 without test
changes. macOS and offline Linux ARM64 each pass 76 optimized/sanitized linked
checks plus 24 graph, 118 compiler, 40 binding and 18 merge cases, including exact
current compiler self-bytecode reproduction. All four native stderr files are
empty. Full optimized inventories are identical at 86/119 accepted, one compiler
rejection and 32 instruction-budget failures, with no entry outcomes changed.

Evidence: `/private/tmp/oxide-arity-{linked,entries}-{mac,linux}.{json,err}`;
logs: `oxide-arity-{unit,units,focused,package,tooling-full,typecheck,format,release-audit}.log`.
Read-only release audit still fails eight gates. The 33 pending entries,
full-sweep sanitizer coverage, authenticated fresh images, native lifecycle,
complete type/ownership parity and deployment acceptance remain open.
Retained releases and the default Rust host are unchanged; production readiness
is not established.

### Bounded Protocol Metadata Lookup

Class-message metadata lookup now uses paired TokenCursors for record/value
columns instead of recursing per record. Empty rows are preserved, retaining
alignment for unspecified return types and empty parameter/label columns.
Twelve differential cases preserve exact selectors, prefix distinction, first
duplicate matches, short/missing columns, blank rows, CRLF, full generic/borrow
identities and label text. A hit after 128 preceding records succeeds under the
unchanged default call-depth cap while the recursive baseline exhausts it.
The shared host/bootstrap driver adds long-table hit/miss assertions, also
executed by optimized/sanitized native linked smokes. The new differential unit
and two existing protocol parameter-signature regressions pass.

String-loop variants, with and without whole-column copies, exceeded the native
linked instruction cap. They are not retained; no resource limits were raised.
Paired cursors preserve blank rows using the existing TokenCursor contract and
pass the native gate. Intermediate failures use
`/private/tmp/oxide-protocol-rows-linked-{mac,linux}{,-scoped}.err` and
`oxide-protocol-rows-linked-mac-bounded.err`. Lookup depth is bounded only for
this helper; protocol claim/requirement traversal remains separately recursive.

All 385 package checks, 650 tooling tests, 189-source typing (194 core symbols),
formatting and diff checks pass. Final macOS/offline Linux ARM64 each pass 76
optimized/sanitized linked checks plus 24 graph, 118 compiler, 40 binding and
18 merge cases, with exact current compiler self-bytecode reproduction. All
four final native stderr files are empty. Full optimized inventories match at
86/119 accepted, one compiler rejection and 32 instruction failures; all entry
outcomes are unchanged. No accepted-entry gain or full-sweep sanitizer coverage
is claimed.

Native evidence: `/private/tmp/oxide-protocol-rows-{linked,entries}-{mac,linux}-cursors.{json,err}`;
logs: `oxide-protocol-rows-{unit,parameter-units,focused,package,tooling,typecheck,format,release-audit}-cursors.log`.
Read-only release audit retains eight failures. Retained releases, default Rust
dispatch and production acceptance are unchanged. The 33 pending entries,
other recursive traversal limits, complete lexical/generic/method/ownership
typechecking, authenticated fresh images, native lifecycle and deployment
acceptance remain open.

### Declaration Delimiter Scan Cost

consumeBlockStart and skipDeclarationEnd now advance their existing string
cursor directly instead of calling hasCursorToken/nextToken and copying
temporary tokens. Twenty differential cases preserve cursor remainder, parser
flags, body depth and retained diagnostic state for empty, nested, truncated,
LF/CRLF, semicolon and delimiter-prefix inputs. On the 4,096-token header-prefix
fixture, opening-block search falls from 155,697 to 102,436 VM instructions
(about 34.2%) and declaration-end search from 180,402 to 127,141 (about 29.5%).
These are local scan measurements, not overall native throughput estimates.
Ordinary token helpers and resource caps are unchanged. Six selected Rust
declaration/scope/field-boundary regressions and both shared host/bootstrap
policy checks pass.

All 385 package checks, 650 tooling tests, 189-source typing (194 core symbols),
formatting and diff checks pass. Final macOS and offline Linux ARM64 each pass
76 optimized/sanitized linked checks plus 24 graph, 118 compiler, 40 binding and
18 merge cases, with exact current compiler self-bytecode reproduction. All
four final native stderr files are empty. Full optimized inventories match at
86/119 accepted, one compiler rejection and 32 instruction failures, with all
entry outcomes unchanged from the preceding baseline. No accepted-entry gain
or full-sweep sanitizer coverage is claimed.

Native evidence: `/private/tmp/oxide-parser-delimiters-{linked,entries}-{mac,linux}.{json,err}`;
logs: `oxide-parser-delimiters-{units,scope-units,fields-unit,focused,package,tooling,typecheck,format,release-audit}.log`.
Read-only release audit retains eight failures. Retained releases, default Rust
dispatch and production acceptance are unchanged. The 33 pending entries,
complete lexical/generic/method/ownership typechecking, authenticated fresh
images, native lifecycle and deployment gates remain open.

### Declaration Body Skip Cost

The declaration parser's no-argument skipBlock now reads and advances its
existing string cursor directly rather than calling hasCursorToken/nextToken
and copying a temporary token on each iteration. Ordinary nextToken and the
cursor-taking block skipper are unchanged. Ten differential fixtures preserve
cursor remainder, skip depth and retained diagnostic state for empty, nested,
truncated, LF/CRLF, closing-boundary and brace-prefix inputs. In the 4,096-token
body-prefix fixture, work falls from 180,283 to 127,022 VM instructions (about
29.5%). This is a local scan measurement, not an overall native throughput claim.
The new cost/parity regression, three scope regressions and the existing class
field-boundary regression pass, as do both shared host/bootstrap policy checks.

All 385 package checks, 650 tooling tests, 189-source typing (194 core symbols),
formatting and diff checks pass. macOS and offline Linux ARM64 each pass 76
optimized/sanitized linked checks and 24 graph, 118 compiler, 40 binding and
18 merge cases, with exact current compiler self-bytecode reproduction. All
four final native stderr files are empty. Full optimized inventories match at
86/119 accepted, one compiler rejection and 32 instruction failures; all entry
outcomes are unchanged from the prior baseline. No accepted-entry gain or
full-sweep sanitizer coverage is claimed.

Native evidence: `/private/tmp/oxide-parser-skip-{linked,entries}-{mac,linux}.{json,err}`;
logs: `oxide-parser-skip-{unit,scope-units,fields-unit,focused,package,tooling,typecheck,format,release-audit}.log`.
Read-only release audit retains eight failures. No resource profile, retained
release or default Rust dispatch changed. The 33 pending entries, full source
typing/ownership parity, authenticated fresh images, native lifecycle and
deployment acceptance remain open. This is not production readiness.

### Iterative Return Header Scanning

Return-header type discovery now scans iteratively instead of recursing once
per token. Differential fixtures preserve empty/malformed input, LF/CRLF,
first-arrow behavior and body/semicolon boundaries. A header with 128 prefix
tokens succeeds under the unchanged default call-depth cap; the former recursive
scanner exhausts it. The existing borrowed-parameter signature regression now
passes. A stale return-scan regression was updated to the current bounded-scope
API instead of the previously removed functionBodyTokens collector, retaining
its diagnostic and instruction-savings assertions. Seven selected Rust return,
signature and parameter-tail regressions pass, as does the shared host/bootstrap
policy harness.

An explored source-bound return-index fast path measured 48,304 versus 232
instructions in a warmed synthetic lookup, but real native linked compilation
exceeded the unchanged instruction cap on both platforms. That fast path and
its synthetic test were removed; no indexed-lookup speedup is claimed for the
retained header-only implementation. Intermediate failures are recorded in
`/private/tmp/oxide-return-index-linked-{mac,linux}-final.err`; the initial missing
JSON-key guard and recursive-depth failure are in the corresponding unit logs.

All 385 package checks, 650 tooling tests, 189-source typing (194 core symbols),
formatting and diff checks pass. Final macOS and offline Linux ARM64 optimized/
sanitized linked smokes each pass 76 checks with exact current self-bytecode
reproduction and empty stderr. Final macOS and Linux entry verification passes 24 graph,
118 compiler, 40 binding and 18 merge cases; the full optimized inventory remains
86/119 accepted, one compiler rejection and 32 instruction failures, with no
changed outcomes and identical platform inventories. No accepted-entry gain or full-sweep sanitizer coverage is
claimed.

Final evidence uses `/private/tmp/oxide-return-header-linked-{mac,linux}.{json,err}`
and `/private/tmp/oxide-return-header-entries-{mac,linux}.{json,err}`. All four
final native stderr files are empty. Logs:
`oxide-return-header-{units,signature-unit,tail-units,focused,package,tooling,typecheck,format,release-audit}.log`.
Read-only release audit retains eight failures. Retained releases, default Rust
dispatch and production acceptance are unchanged. The 33 pending entries,
complete lexical/generic/method/ownership typechecking, authenticated fresh
images, native lifecycle and deployment gates remain open.

### Function-Call Local Return Inference

Return-only expression inference now resolves function-call initializer types
against the existing current full-source declaration context. Differently named
locals and aliases therefore expose return mismatches instead of losing the
callee signature inside the bounded function scope. This replaces the narrower
same-name special case and reuses the existing indexed cache for self-reference
and alias cycles. Ordinary argument inference still uses its caller-supplied
source. Five shared policies cover Number/String mismatches, matching aliases,
Object acceptance and a nested forward-declared call. The pre-fix host/bootstrap
harness reproduces false acceptance; final focused checks pass both modes and
retain all previous scope, mode-restoration and cycle policies.

All 385 package checks, 650 tooling tests, 189-source typing (194 core symbols),
formatting and diff checks pass. macOS and offline Linux ARM64 each pass 76
optimized/sanitized linked checks and 24 graph, 118 compiler, 40 binding and
18 merge checks, with exact current compiler self-bytecode reproduction and
empty final stderr. Full optimized inventories are identical at 86/119 accepted,
one compiler rejection and 32 instruction failures. All entry outcomes are
unchanged; no new accepted entry or full-sweep sanitizer coverage is claimed.

Native evidence: `/private/tmp/oxide-call-alias-{linked,entries}-{mac,linux}.{json,err}`;
logs: `oxide-call-alias-{before,focused,package,tooling,typecheck,format,release-audit}.log`.
Read-only release audit retains eight failures. Resource limits, retained releases
and default Rust dispatch are unchanged. Complete lexical shadowing, assignment,
generic/method/ownership inference, the 33 pending entries, authenticated fresh
images, native lifecycle and deployment gates remain open. This is not production
readiness or full source typechecker parity.

### Exact Entry Evidence Schemas

The entry-result binder now requires exact version-1 checker-report and
inventory fields, matching the unchanged native producer. Unsupported
production/authentication claims and unknown fields reject even with valid
resealed inventory digests. Six regressions cover true and false extra claims,
unknown report metadata, an inventory typecheck claim and a prototype-named
JSON field. All six reproduce acceptance before the fix; the final combined
entry verifier/classifier suites pass 66 tests. This hardens the evidence
contract without claiming authenticated provenance or native verifier ownership.

All 385 package checks, 650 tooling tests, 189-source typing (194 core symbols),
formatting and diff checks pass. Actual macOS and offline Linux ARM64 entry
verification each passes 24 graph, 118 compiler, 40 binding and 18 merge cases
using optimized/sanitized binaries and exact current compiler self-bytecode
reproduction. Full optimized inventories match at 86/119 accepted, one compiler
rejection and 32 instruction failures; both inventories match the previous
baseline, with no changed outcomes. Final stderr files are empty. No full-sweep
sanitizer coverage, new accepted entry or production readiness is claimed.

Native evidence: `/private/tmp/oxide-entry-schema-entries-{mac,linux}.{json,err}`;
logs: `oxide-entry-schema-{before,focused,package,tooling,typecheck,format,release-audit}.log`.
Read-only release audit still has eight failures. Compiler source, resource caps,
retained releases and default Rust dispatch are unchanged by this milestone.
The 33 pending entries, complete source typechecking, authenticated fresh images,
native lifecycle and deployment acceptance remain separate open gates.

### Same-Named Initializer Return Inference

Indexed local inference now recognizes a labeled constructor even when its
class name matches the new local. Explicit same-named function calls resolve
their return type against the current full-source declaration context. The
existing per-scope cache, rather than a blanket name rejection, still leaves
bare self-reference and alias cycles unresolved. Four shared policies cover
matching and mismatched call/constructor returns; three direct assertions cover
bare self-reference and both sides of an alias cycle. The pre-fix host/bootstrap
harness reproduces a falsely accepted Card-as-String return. An intermediate
native run also reproduces the same-name function-call gap. The final focused
host/bootstrap harness passes both checks.

An initial larger guard exceeded the unchanged linked instruction cap on both
platforms. The final smaller cache-based candidate passes 76 optimized/sanitized
linked cases on macOS and offline Linux ARM64, with exact standalone compiler
self-bytecode reproduction and empty stderr. Final macOS and Linux entry verification
passes 24 graph, 118 compiler, 40 binding and 18 merge cases; the optimized full
inventory remains 86/119 accepted, one compiler rejection and 32 instruction
failures, with identical platform inventories and no changed entry outcomes.
Full-sweep sanitizer acceptance is
not claimed. Final native evidence uses
`/private/tmp/oxide-same-name-linked-{mac,linux}-scoped.{json,err}` and
`/private/tmp/oxide-same-name-entries-{mac,linux}-scoped.{json,err}`.

All 385 package checks, 644 tooling tests, 189-source typing (194 core symbols), formatting and diff
checks pass. Evidence logs use `oxide-same-name-{focused-scoped,package-scoped,tooling-scoped,typecheck-scoped,format-scoped,release-audit-scoped}.log`.
Read-only release audit still has eight failures. No resource limits, retained
release or default Rust dispatch changed. Complete lexical shadowing,
same-name bare nullary construction, assignment/method/ownership inference,
native lifecycle, fresh images and production gates remain open.

### Native Bootstrap Stage Errors

The shared current-compiler builder now identifies thrown child failures by
seed build, source emission, bytecode lowering, C compilation or exact
self-reproduction. Original errors are retained as `cause`; execution stops
at the first failure without retries or relaxed resource limits. Fifteen
injected failures cover ETIMEDOUT, ENOBUFS and ENOENT at all five stages,
including error identity, process metadata and absence of subsequent calls.
All 385 package checks, the focused 11-test suite and 644 tooling tests pass.
Package evidence: `/private/tmp/oxide-stage-errors-package.log`. The initial restricted
tooling run had 25 native process/temp-file permission failures; the authorized
rerun passes. Source typing passes for 189 files and 194 core symbols, with
formatting and diff checks clean.

Actual macOS and offline Linux ARM64 current-compiler builds reproduce exact
self-bytecode and each pass 76 optimized/sanitized linked smoke cases with empty
stderr. Evidence: `/private/tmp/oxide-stage-errors-linked-{mac,linux}.{json,err}`;
logs: `oxide-stage-errors-{focused,tooling-final,typecheck,format,release-audit}.log`.
This diagnostic milestone does not resolve instruction-budget failures. No full
entry sweep was rerun: the last verified inventory remains 86/119 accepted and
33 pending. Read-only release audit still has eight failures. Retained releases,
default Rust dispatch and production acceptance are unchanged; complete source
typing, native lifecycle, fresh images and deployment gates remain open.

### Nullary Constructor Return Inference

Return validation now recognizes a declared class used as a zero-argument value,
including initialized locals and aliases. Current class names are collected in
the existing type-registration pass and reset for each source. Initializer and
parameter bindings take precedence; unresolved repeated initializer names remain
unknown. A return-only mode is restored after declaration and linked return
checks, rather than expanding ordinary argument inference.
Ten shared policies cover direct/local mismatches, matching/alias returns,
parameter/local shadowing, forward classes, arity rejection, Object acceptance
and registry reset. Three field lookup assertions preserve LF/CRLF declarations
and absent-declaration results; an early absence guard avoids unnecessary scans.
Exact declaration-token guards are consolidated without consuming caller cursors.
The existing scope-cursor Rust unit test passes, and the focused host/bootstrap
harness passes. The original policy reproduces false acceptance in both modes.
This is not complete lexical, constructor, ownership or source typechecker
parity, and does not establish production readiness.

Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76
linked, 24 graph, 118 entry compiler, 40 binding and 18 merge cases, including
ten nullary return policies, restoration checks and three field lookup assertions.
Standalone compiler self-bytecode reproduces exactly and final stderr is empty.
Optimized full inventories match at 86/119 accepted, one compiler rejection and
32 instruction failures, with all 33 pending outcomes unchanged. No coverage
increase or accepted-entry regression is claimed. Exploratory broad inference
exceeded the linked instruction cap; return-only inference and bounded field
lookup preserve existing caps. Two macOS construction runs timed out under
existing seed/C compiler deadlines; final scoped runs pass without relaxing them.

All 385 package checks, 643 tooling tests, 189-source typing (194 core symbols),
formatting/diff checks pass. The focused host/bootstrap harness passes both checks,
and the final caller-cursor Rust regression passes its selected test.
Final evidence: `/private/tmp/oxide-nullary-type-linked-mac-verified.{json,err}`,
`/private/tmp/oxide-nullary-type-linked-linux-scoped.{json,err}`,
`/private/tmp/oxide-nullary-type-entries-{mac,linux}-scoped.{json,err}`;
logs: `oxide-nullary-type-{before,focused-final,package-final,scripts,typecheck,format,scope-unit-final,release-audit}.log`.
Read-only release audit retains eight failures. Retained releases and default
Rust dispatch are unchanged; full lexical/constructor/method/ownership/typechecker
inference, full sweep sanitizer, authenticated fresh image, native lifecycle
and production gates remain open.


### Labeled Constructor Type Inference

Expression inference now recognizes the labeled constructor form
ClassName label: value and returns its nominal head type before ordinary local
lookup. Direct returns, initialized locals and aliases can therefore reveal a
declared top-level function return mismatch rather than silently yielding an
unknown type. Nine shared policies cover direct/local/alias mismatches, nested
returns, matching nominal returns, the existing Object acceptance rule and
valid repeated names in separate branches. Repeated initializer names are kept
unresolved instead of applying the first binding's type to another lexical branch.
The pre-fix constructor harness fails both host/bootstrap checks because a Card
constructor is accepted as a String return. The ambiguity regression separately
reproduces a false Card-versus-String diagnosis in a valid branch. An initial
candidate also caused 16 HTTP package check failures from branch-misbound callback
types; final ambiguity handling is verified separately. Full lexical binding
resolution is not implemented: ambiguous inferred types remain unknown.
Zero-argument constructor disambiguation, constructor argument validation,
method-body inference, ownership, shadowed inferred types and general
assignability remain separate gates. No type alias or resource cap is changed.

Final macOS and offline Linux ARM64 optimized/sanitized samples each pass 76
linked, 24 graph, 118 entry compiler, 40 binding and 18 merge cases, including
the nine shared constructor/ambiguity policies. Standalone compiler self-bytecode
reproduces exactly and final stderr is empty. Optimized full inventories match
at 86/119 accepted, one compiler rejection and 32 instruction failures, with all
33 pending outcomes unchanged. The eight exploratory HTTP false diagnostics are
gone; no accepted-entry regression or coverage increase is claimed.

All 385 final package checks and 643 tooling tests pass, along with 189-source
typing (194 core symbols), formatting/diff checks. The final focused policy and
two affected HTTP harnesses pass all six host/bootstrap checks.
Final evidence uses
`/private/tmp/oxide-constructor-type-{entries,linked}-{mac,linux}-final.{json,err}`;
logs: `oxide-constructor-type-{focused-final,package-final,scripts,typecheck,format,release-audit}.log`.
Reproductions use `oxide-constructor-type-before.log` and
`oxide-constructor-type-ambiguity-before.log`. Read-only release audit retains
eight failures. Native caps, retained releases and default Rust dispatch are
unchanged; complete lexical/constructor/method/ownership/typechecker inference,
full sweep sanitizer, authenticated fresh image, native lifecycle and production
gates remain open.


### Bounded Return Scope Reuse

The linked returned-expression pass now snapshots the already captured indexed
function scope instead of allocating a second TokenBuffer and scanning/copying
the function body again. The duplicate functionBodyTokens collector is removed.
The snapshot contains the header and exactly one complete body; return traversal
still visits nested blocks and stops at that captured function boundary.
Two selected-function checks and three shared assertions cover a nested parameter
return, exclusion of a later bad function, active-scope cleanup and detection of
that bad return when the later function is explicitly selected. Existing return,
conformance and AST-preservation policies remain in place. No native resource
cap is raised. This removes duplicate collection work, not full inference,
ownership, all-path returns or complete entry acceptance.

Final macOS and offline Linux ARM64 optimized/sanitized samples each pass 76
linked, 24 graph, 118 entry compiler, 40 binding and 18 merge cases, including
the selected-function boundary/lifecycle assertions. Standalone compiler
self-bytecode reproduces exactly and final stderr is empty. Optimized full
inventories match at 86/119 accepted, one compiler rejection and 32 instruction
failures, with 33 pending and all outcomes unchanged. Duplicate collection is
removed, but no measured speedup or entry coverage increase is claimed.

The focused host/bootstrap harness and all 385 package checks, 643 tooling tests,
189-source typing (194 core symbols), formatting/diff checks pass. Evidence uses
`/private/tmp/oxide-return-reuse-{entries,linked}-{mac,linux}.{json,err}`
and matching focused/package/scripts/typecheck/format/release-audit logs.
Read-only release audit retains eight failures. Native caps, retained releases
and default Rust dispatch are unchanged; instruction/arena headroom, full
expression/ownership/typechecker, full sweep sanitizer, authenticated fresh
image, native lifecycle and production gates remain open.


### Function Return Scope Isolation

Return inference now builds the existing indexed local scope for each function
in both declaration return validation and the linked returned-expression pass.
Each pass clears its active scope afterward. This prevents a later function's
same-named initializer or a previously cached function-local type from controlling
another function's return diagnostic. Nine shared policies cover declaration-order
permutations, false rejection, missed local mismatches, parameter inference and
wrong parameter returns plus checked-callback witness changes and recovery on a
reused compiler. Declaration witness lookup is bound to the current program
source before checking returns. The pre-fix local-scope harness fails both host/bootstrap
checks with a valid String function incorrectly inferred as Number; the corrected
harness passes both. No type alias or permissive Response assignability rule is
added. Constructor/complex-expression inference, lexical shadowing of inferred
types, ownership and all-path return analysis remain separate gaps.

Final macOS and offline Linux ARM64 optimized/sanitized samples each pass 76
linked, 24 graph, 118 entry compiler, 40 binding and 18 merge cases, including
the nine shared scope/source policies. Standalone compiler self-bytecode
reproduces exactly and final stderr is empty. Optimized full inventories match
at 86/119 accepted, one compiler rejection and 32 instruction failures, with
33 pending. The sole changed outcome is runtime/http-request-form-driver.oox:
its false HttpApplicationResponse-versus-Response return diagnostic is gone,
but checking now reaches the existing instruction budget. It is not accepted;
no repository coverage increase or accepted-entry regression is claimed.
Constructor inference remains incomplete, so this is not full Response typing.

The focused host/bootstrap harness and all 385 final package checks, 643 tooling
tests, 189-source typing (194 core symbols), formatting/diff checks pass.
Final evidence uses
`/private/tmp/oxide-return-scope-{entries,linked}-{mac,linux}-complete.{json,err}`;
logs: `oxide-return-scope-{focused,package-complete,scripts,typecheck,format,release-audit}.log`.
The initial six-policy reproduction is `oxide-return-scope-before.log`.
Read-only release audit retains eight failures. Native caps, retained releases
and default Rust dispatch are unchanged; full expression/ownership/typechecker,
full sweep sanitizer, authenticated fresh image, native lifecycle and production
gates remain open.


### Protocol Return Declarations

The existing recursive signature parser now consumes explicit method/protocol
return declarations during selector parsing. Declaration checks validate nested
type names and Result/Job arity, and separate conformance records retain complete
return identity, including generic arguments and borrow/mutability prefixes.
Unannotated protocol returns remain unconstrained; the return collector resets
for every message. Normal AST return metadata and ordinary signature emission
retain their existing representations. Twelve shared policies cover mismatched
generic/nested/borrowed returns, unknown nested names, invalid arity, matching
borrowed generics and unannotated requirements. Three identical conformance
metadata lookups share one helper to keep native compilation within existing
budgets. This is declaration validation and exact identity, not full returned
expression inference, general assignability, ownership or Job transfer safety.

Final macOS and offline Linux ARM64 optimized/sanitized samples each pass 76
linked, 24 graph, 118 entry compiler, 40 binding and 18 merge cases, including
the twelve new shared return policies. Standalone compiler self-bytecode
reproduces exactly and final stderr is empty. Optimized full inventories match
at 86/119 accepted, two compiler rejections and 31 instruction failures, with all
33 pending outcomes unchanged. Initial linked compilation exceeded its budget;
consolidating duplicate metadata lookups resolved that without raising caps.

The focused host/bootstrap harness and all 385 final package checks, 643 tooling
tests, 189-source typing (194 core symbols), formatting/diff checks pass.
Final evidence uses
`/private/tmp/oxide-return-identity-{entries,linked}-{mac,linux}-final.{json,err}`
and focused/package-final/scripts/typecheck/format/release-audit logs.
Read-only release audit retains eight failures. Native caps, retained releases
and default Rust dispatch are unchanged; complete expression inference,
generic assignability/Job transfer safety, ownership/typechecker parity,
full sweep sanitizer, authenticated fresh image, native lifecycle and production
gates remain open.


### Protocol Parameter Identity

Selector parsing now retains each complete canonical parameter type in separate
conformance metadata, including recursive generic arguments and borrow/mutability
prefixes. Protocol matching compares that identity rather than erased base types.
The collector resets for every message; semicolons separate complete parameter
types without confusing commas inside generic arguments. Existing normal AST
parameter metadata and message names remain unchanged. Eight shared policies
cover different Result/Job arguments, nested and later mismatches, value/borrow/
mutable-borrow mismatches, matching borrowed generics and a zero-argument sibling.
This is exact parameter declaration identity, not general assignability, ownership,
Job transfer safety, full return identity or full source typechecker parity.

Final macOS and offline Linux ARM64 optimized/sanitized samples each pass 76
linked, 24 graph, 118 entry compiler, 40 binding and 18 merge cases, including
the eight new shared identity policies. Standalone compiler self-bytecode
reproduces exactly and final stderr is empty. Optimized full inventories match
at 86/119 accepted, two compiler rejections and 31 instruction failures, with all
33 pending outcomes unchanged. No entry regression or coverage increase is claimed.

The focused host/bootstrap harness and all 385 package checks, 643 tooling tests,
189-source typing (194 core symbols), formatting/diff checks pass. Evidence uses
`/private/tmp/oxide-parameter-identity-{entries,linked}-{mac,linux}.{json,err}`
and matching focused/package/scripts/typecheck/format/release-audit logs.
Read-only release audit retains eight failures. Native caps, retained releases
and default Rust dispatch are unchanged; complete ownership/typechecker,
generic assignability/Job transfer safety, full return identity, full sweep
sanitizer, authenticated fresh image, native lifecycle and production gates remain
open.


### Parameter Generic Arity

Declaration validation now counts recursive method/protocol parameter type
arguments: Result requires two, Job requires one, and other known types reject
type arguments. Bare generic types and nested/later/borrowed invalid arities are
rejected. Twelve shared policies include valid nested Job/Result controls and
unknown-name diagnostic preservation. Ordinary signature emission is unchanged.
Generic argument compatibility, Job transfer safety, ownership and validation of
other declaration positions remain separate gates.

Final macOS and offline Linux ARM64 optimized/sanitized samples each pass 76
linked, 24 graph, 118 entry compiler, 40 binding and 18 merge cases, including
the twelve new shared policies. Standalone compiler self-bytecode reproduces
exactly; final stderr is empty. Optimized full inventories match at 86/119
accepted, two compiler rejections and 31 instruction failures, with all 33 pending
outcomes unchanged. Early versions exceeded the linked-checker compilation
budget; deduplicating related label/terminator scans resolved that without raising
caps. No retained release or default Rust dispatch changed.

The focused host/bootstrap harness and all 385 final package checks, 643 tooling
tests, 189-source typing (194 core symbols), formatting/diff checks pass.
Final evidence: `/private/tmp/oxide-type-arity-linked-mac.{json,err}`,
`/private/tmp/oxide-type-arity-linked-linux-final.{json,err}`,
`/private/tmp/oxide-type-arity-entries-{mac,linux}-final.{json,err}`;
logs: `oxide-type-arity-{focused,package-final,scripts,typecheck,format,release-audit}.log`.
Read-only release audit retains eight failures. Full generic compatibility,
ownership/typechecker parity, full sweep sanitizer, authenticated fresh image,
native lifecycle and production gates remain open.

### Nested Parameter Type Names

Method/protocol parameter parsing now validates identifiers inside generic types,
not only the outer base type. An explicit signature-parser validation mode is
enabled by declaration selector parsing and propagated to nested arguments;
ordinary signature emission retains its existing non-validating entry point.
Eight shared policies cover unknown argument positions, nested/borrowed unknowns,
later parameters, known controls and forward-declared classes. This is name
validation for these parameter declarations, not generic arity/compatibility,
ownership or validation of every other declaration position.
Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76 linked,
24 graph, 118 entry compiler, 40 binding and 18 merge cases, including eight new
shared parameter-name policies. The focused host/bootstrap harness passes both
checks. Standalone compiler self-bytecode reproduces exactly and stderr is empty.
Optimized full inventories match at 86/119 accepted, two compiler rejections and
31 instruction failures, with 33 pending and no changed repository outcomes.
All 385 package checks, 643 tooling tests, 189-source typing (194 core symbols),
formatting/diff checks pass. Evidence uses
`/private/tmp/oxide-generic-type-names-{entries,linked}-{mac,linux}.{json,err}` and
matching focused/package/tooling/typecheck/format/release logs. Read-only release
audit still reports eight failures. No native caps, retained releases or default
Rust dispatch changed; full generic/ownership/typechecker, full sweep sanitizer,
authenticated image, native lifecycle and production gates remain open.


### Generic Selector Type Boundaries

The selector scanner now uses the existing complete signature-type parser instead
of skipping only borrow markers and one type identifier. Generic argument names
no longer corrupt the following selector label; borrowed/mutable and nested generic
headers are consumed completely before scanning labels. Six shared policies cover
valid generic overloads, nested/borrowed headers, missing labeled requirements and
true duplicates. Normal AST message names stay unchanged. Parameter comparison
metadata still erases borrow/mutability and generic argument identity, so full
generic validation, compatibility and ownership remain open.

Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76 linked,
24 graph, 118 entry compiler, 40 binding and 18 merge cases, including the six new
shared generic-boundary policies. The focused host/bootstrap harness passes both
checks; standalone compiler self-bytecode reproduces exactly and final stderr is
empty. Optimized full inventories match at 86/119 accepted, two compiler rejections
and 31 instruction failures, with all 33 pending outcomes unchanged. No acceptance
increase or accepted-entry regression is claimed; full sweep sanitizer and fresh
authenticated image acceptance remain open.

All 385 package checks, 643 tooling tests, 189-source typing (194 unique core
symbols), formatting/diff checks pass. Evidence uses
`/private/tmp/oxide-generic-selectors-{entries,linked}-{mac,linux}.{json,err}` and
`oxide-generic-selectors-{focused,package,scripts,typecheck,format,release-audit}.log`.
Read-only release audit still has eight failures. Native caps, retained releases
and default Rust dispatch are unchanged; production readiness is not established.

### Exact Protocol Selector Lookup

Protocol requirements and class comparison records now use the complete selector
already computed during declaration parsing, rather than the base message name.
This fixes overload selection independently of declaration order and prevents a
same-named sibling with different labels/arity from satisfying a requirement.
Eight shared policies cover valid permutations/multi-label overloads, missing
selectors and a correctly selected method with incompatible parameter/return types.
Normal AST names are unchanged. Exact diagnostic harnesses now require full
selector names; different labels report a missing selector, not an incompatible
same-name signature. Rejection coverage is retained. Borrow/mutability/generic
comparison and complete ownership/typechecker parity remain unresolved.

Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76 linked,
24 graph, 118 entry compiler, 40 binding and 18 merge cases, including the eight
new shared selector policies. Standalone compiler self-bytecode reproduces exactly
and final stderr is empty. Optimized full inventories match at 86/119 accepted,
two compiler rejections and 31 instruction failures, with 33 pending. Outcomes are
unchanged from the preceding milestone: no accepted-entry regression or increase
in repository coverage. Generic-header selector construction remains limited;
these policies establish supported flat selector lookup, not full signature parity.

Both focused exact-diagnostic harnesses pass; all 385 package checks, 643 tooling
tests, 189-source typing (194 unique core symbols), formatting/diff checks pass.
Evidence uses `/private/tmp/oxide-protocol-selectors-{entries,linked}-{mac,linux}.{json,err}`
and `oxide-protocol-selectors-{focused,package,scripts,typecheck,format,release-audit}.log`.
Read-only release audit retains eight failures. Native caps, retained releases and
default Rust dispatch are unchanged; full sweep sanitizer, authenticated image,
full ownership/typechecker, native lifecycle and production gates remain open.

### Borrowed Declaration Base Types

Native class/protocol parameter declaration scanning previously discarded types
after borrow markers, allowing unknown borrowed types through and omitting their
base types from protocol comparison metadata. An iterative TokenCursor scan now
retains those base types and stops at exact arrow/body/semicolon tokens. Eight
shared policies cover immutable/mutable unknowns, later borrowed parameters,
matching known base types and protocol base-type mismatch. Normal declaration/AST
parameter-type metadata now includes these base types. Borrow/mutability modifiers,
generic argument identity and full ownership/conformance remain separate open gates.

Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76 linked,
24 graph, 118 entry compiler, 40 binding and 18 merge cases, including the eight
new shared declaration policies. Standalone compiler self-bytecode reproduces
exactly and final stderr is empty. Optimized full inventories match at 86/119
accepted, two compiler rejections and 31 instruction failures, with 33 pending.
Repository outcomes are unchanged from the preceding milestone: no accepted-entry
regression or increase in acceptance. The direct recursive borrow-skip patch
exhausted native linked-smoke compilation; the cursor rewrite passes within the
unchanged budgets. This is validation coverage, not measured throughput or full
borrow/typechecker parity. Full sweep sanitizer/authenticated image gates remain.

All 385 package checks, 643 tooling tests, 189-source typechecking (194 unique
core symbols), formatting/diff checks pass. Final native evidence uses
`/private/tmp/oxide-borrowed-declarations-{entries,linked}-final-{mac,linux}.{json,err}`;
package/tooling/typecheck/format/release logs use `oxide-borrowed-declarations-*-final.log`.
Read-only release audit still reports eight failures; retained releases/default
Rust dispatch are unchanged. Production readiness has not been established.

### Missing Static Emitters Reject

The commerce `customerId` diagnostic was not lost block scope: a validated
`Session.subject` call had no emitter and silently returned empty code, dropping
the declaration's store. The final static emitter fallback now records a constant
unsupported-emission error through `bytecodeBlockFailure`, preserving earlier
errors. Both linked checking and ordinary generation reject instead of reporting
successful partial IR. Nine shared policies exercise declaration/statement/return/
condition/class paths, provider-error preservation and a supported String control.
An isolated probe confirms commerce now returns `compiler-error`, not partial IR.

Static signature recognition is not provider implementation. This change does
not add Session/Audit implementations, native security/capability acceptance or
complete emission/typechecker parity. Previously accepted entries that relied on
silently omitted operations must not be counted as newly supported functionality.

Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76 linked,
24 graph, 118 entry compiler, 40 binding and 18 merge cases, with exact standalone
compiler self-bytecode reproduction and empty stderr. Optimized full sweep
inventories match exactly at 86/119 accepted, two compiler rejections and 31
instruction-budget failures, with 33 pending and no formerly accepted entry
regressing. Commerce now reports unsupported static-call emission; the response
return mismatch remains. Acceptance has not increased and no missing provider is
implemented. Full sweep sanitizer/authenticated image acceptance remain open.

The full package suite initially found the old commerce bootstrap-success
expectation (383 passed/one failed). Its existing harness now keeps a bounded host
typecheck control and asserts ordinary bootstrap compilation's exact error output,
instead of accepting a program with silently dropped handler operations. This is
an explicit unsupported-feature gate, not commerce bootstrap/runtime acceptance.
A temporary host-run probe started an unbounded development server and was stopped;
the final harness does not run that server. The focused harness passes both checks.
All 385 final package checks, 643 tooling tests, 189-source typing (194 unique core
symbols), formatting and diff checks pass. Named emission diagnostics exhausted
native linked-smoke compilation in intermediate attempts; the final constant
diagnostic uses the existing first-error helper and passes without raising caps.

Native evidence uses `/private/tmp/oxide-static-emission-{entries,linked}-verified-{mac,linux}.{json,err}`.
Final package evidence is `/private/tmp/oxide-static-emission-package-accepted.log`;
the bounded control uses `oxide-static-emission-commerce-harness-bounded.log`.
Final tooling/format/release logs use `oxide-static-emission-*-complete.log`, with
`oxide-static-emission-typecheck-accepted.log` for source typing. Read-only release
audit still has eight failures, retained releases/default Rust dispatch are
unchanged, and production readiness has not been established.

### Nested Function Return Presence

The native declaration pass no longer reports no return solely because every
return lies inside a branch or loop. Its presence scan now consumes tokens once
with one numeric brace-depth state, recognizing nested returns while stopping at
the enclosing function's closing brace. It does not recurse, allocate another
body buffer or raise native caps. Seven shared policies cover branch/loop presence,
missing returns, exclusion of subsequent functions and nested return-type mismatch.
The previous nested-only presence assertion encoded the old behavior and is
updated; top-level literal-type inference and later-function boundary assertions
remain unchanged. Returned-expression type checks remain active. This milestone
does not establish all-path returns, reachability, complete inference or ownership.

Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76 linked,
24 graph, 118 entry compiler, 40 binding and 18 merge cases, with exact standalone
compiler self-bytecode reproduction and empty stderr. Optimized full sweep
inventories match exactly: 86/119 accepted, two compiler rejections and 31
instruction-budget failures, with 33 pending and no accepted-entry regression.
Both false no-return diagnostics are gone: `oox-native.oox` now reaches the
instruction budget and commerce now reports `unknown linked local customerId`.
The HttpApplicationResponse/Response return mismatch remains. Acceptance is
unchanged; these deeper failures are still unresolved and full sweep sanitizer
acceptance is not established.

The initial entered-flag/depth implementation exhausted native linked-smoke
compilation. The compact single-depth implementation compiles within unchanged
caps; an intermediate policy run then rejected the outdated nested-only presence
assertion. Final runs use the corrected assertion and preserve the literal-type
and later-function boundary checks. Authoritative evidence is
`/private/tmp/oxide-nested-return-{entries,linked}-verified-{mac,linux}.{json,err}`.
All 384 package checks, 643 tooling tests, 189-source typechecking (194 unique core
symbols), formatting/diff checks pass; logs use `oxide-nested-return-*-verified.log`.
Read-only release audit still reports eight failures. Retained releases/default
Rust dispatch are unchanged, and production readiness is not established.

### Omitted Protocol Return Compatibility

A protocol requirement without a return annotation no longer rejects a typed
implementation solely for its return type. The native checker clears only its
local comparison value when the required return is empty; all recorded metadata,
explicit return constraints and parameter/label/missing-method/type checks remain.
Ten shared policies cover unspecified returns with String/Number/Json/unannotated
implementations and the preserved negative checks. The host's selector conformance
does not constrain an omitted return; native explicit-return constraints are
preserved, not claimed as complete host grammar/typechecker parity. Overloaded
conformance lookup and borrow/ownership validation remain separate open gates.

Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76 linked,
24 graph, 118 entry compiler, 40 binding and 18 merge cases, including the new
shared policies, with empty stderr and exact standalone compiler self-bytecode
reproduction. Optimized full sweep inventories match exactly: 86/119 accepted,
three compiler rejections and 30 instruction-budget failures, with 33 pending and
no previously accepted entry regressing. The four compiler-driver protocol return
rejections are gone; all four now reach the instruction budget. Acceptance has
not increased. Existing main/Response return diagnostics remain, and these sweeps
do not prove full-repository sanitizer or authenticated image acceptance.

The initial helper-based and expanded inline versions exhausted the native
linked-smoke compilation budget. The final three-line normalization avoids adding
a helper or boolean local, and both platforms pass without increasing caps.
Final evidence is `/private/tmp/oxide-protocol-return-entries-final-{mac,linux}.{json,err}`
and `/private/tmp/oxide-protocol-return-linked-verified-{mac,linux}.{json,err}`;
earlier helper/inline failure logs are not acceptance evidence. All 384 package
checks, 643 tooling tests, 189-source typechecking (194 unique core symbols),
formatting and diff checks pass, with `oxide-protocol-return-*-final.log` files.
Read-only release audit still reports eight failures; retained releases were not
regenerated and Rust remains the default host. Production readiness is not established.

### Complete Selector Duplicate Identity

Native declaration duplicate checks now use complete message selectors rather
than base names. Zero-argument `next` differs from `next:`, and subsequent labels
distinguish selectors such as `form:` and `form:bytes:`. Parameter variable names,
types and borrow modifiers do not distinguish selectors. A header-only cursor
scan stops before return types, bodies or protocol semicolons; normal AST output
and field/initializer duplicate identity remain unchanged. Ten shared policies
cover distinct selectors and true duplicates in classes/protocols, named and
shorthand parameters, borrow modifiers and unchanged field/initializer rejection.

Protocol conformance lookup still uses base-name/signature records. Correct
duplicate identity does not establish overloaded protocol conformance, full
typechecker/ownership parity, authenticated image acceptance or native lifecycle
readiness. Default Rust dispatch and native resource ceilings remain unchanged.

Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76 linked,
24 graph, 118 entry compiler, 40 binding and 18 token-merge cases, with exact
standalone compiler self-bytecode reproduction and empty stderr. Optimized full
sweep inventories match exactly: 86/119 accepted, seven compiler rejections and
26 instruction-budget failures, with 33 pending and no previously accepted entry
regressing. The selector-boundary fixture is newly accepted. Four compiler drivers
now reach a `CompilerBootstrap.compileArtifact` protocol return-type mismatch;
seven HTTP roots now reach the instruction budget instead of false duplicates.
These deeper failures remain unresolved, and full sweep sanitizer acceptance is
not established. Three existing function-return diagnostics also remain.

All 384 package checks, 643 tooling tests, 189-source typechecking (194 unique
core symbols), formatting and diff checks pass. An early test invocation captured
the uncorrected helper parameter binding and failed seven checks; the final full
suite after explicit parameter binding/ownership repairs passes all 384. Final
evidence uses `/private/tmp/oxide-selector-{entries,linked}-{mac,linux}.{json,err}`
and `oxide-selector-{package,scripts,typecheck,format-check,release-audit}.log`.
Read-only release audit still has eight failures; no retained release regeneration,
Rust-removal or production acceptance is claimed.

### Linked Declaration Allocation Reduced

`OxCompiler.checkLinkedTokens` now suppresses unused field, initializer,
function and message JSON output during its declaration pass. Declaration,
member, type, selector and protocol metadata recording still runs; class and
protocol containers remain allocated. The mode defaults off and is restored
before returning diagnostics. Normal AST generation is unchanged. Shared policy
tests compare encoded ASTs before and after both a successful linked check and
an unknown-type rejection, check mode restoration and preserve the earlier AST.

Final macOS and offline Linux ARM64 optimized/sanitized smokes each pass 76
linked cases plus 24 graph, 118 entry compiler, 40 binding and 18 token-merge
cases, with empty stderr and exact standalone compiler self-bytecode reproduction.
Optimized full entry sweeps have identical attempts and binding digests:
85/119 accepted, 15 compiler rejections and 19 instruction-budget failures.
The five JSON-container failures are gone without raising any resource cap;
four now report `duplicate member OxCompiler.message bytecodeLexWithImports`
and one reports `function main declares String but has no return`. These are
newly exposed diagnostics, not resolved semantic parity or increased acceptance.
All 34 pending entries still need resolution, and the full sweep is not sanitized.

All 384 package checks, 643 tooling tests, 189-source typechecking (194 unique
core symbols), formatting and diff checks pass. Final evidence is
`/private/tmp/oxide-metadata-final-{mac,linux}.{json,err}` and
`/private/tmp/oxide-metadata-linked-final-{mac,linux}.{json,err}`, with matching
package/tooling/typecheck logs. Read-only release audit still reports eight
failures. Retained releases were not regenerated; fresh authenticated image,
full native lifecycle, ownership/typechecker parity and production gates remain
open. Rust remains the default host.

### Bounded Aggregate Entry Token Merging

The entry checker now merges tokens through `NativeEntryTokenBuffer`, flushing
each 16,384-row buffer to normalized String chunks and joining them with exact
single-newline separators. The previous aggregate TokenBuffer could exhaust its
65,536-row limit even though each source's lexer was already chunked. Imported
main filtering, source/token byte budgets and all compiler checks remain intact;
no native resource ceiling was raised. Final chunking tests cover empty/single
input, both sides of 16,384, exact multiple chunks and 65,535/65,536/65,537 rows.
They compare the entire distinctive token sequence, not only its endpoints/count.

An explicit reserved `package.merge-policy` text grant enables only the bounded
diagnostic token-generator path; ordinary `package.entry`/`package.order` config
and grants remain unchanged. Diagnostic reports use a different kind and mark
entry compiler checks false, so they cannot stand in for compiler acceptance.
The first trial used unsupported `Number.fromString`; the final code uses the
existing `Number.parse` and validates the diagnostic range without changing any
runtime parser or bootstrap transform. Large closures may still reach later
instruction/arena/semantic limits; getting past token merging is not entry or
production acceptance.

Final macOS and offline Linux ARM64 optimized/sanitized runs each pass 18 exact
merge cases, plus 24 graph, 118 compiler and 40 evidence-binding cases. Both
stderr files are empty and standalone compiler self-bytecode reproduces exactly.
The optimized full sweeps agree at 85/119 accepted with 34 pending. The five
aggregate buffer failures are gone; those closures now stop at the existing
JSON-container budget. Nineteen instruction-budget failures and ten structured
selector/response-return rejections remain. This exposes the next allocation
bottleneck rather than changing the accepted count or proving large closure parity.

All 384 package checks, 643 tooling tests, 189-source typechecking (one linked
set/194 unique core symbols), formatting and diff checks pass. Final evidence is
`/private/tmp/oxide-token-merge-verified-{mac,linux}.{json,err}` and matching package,
typecheck/tooling logs. Earlier trials retain unsupported-parser and missing
configuration-grant failures. The diagnostic branch still needs a configuration
capability grant (`package.entry` suffices), because capability admission happens
before branch execution. Read-only release audit still has eight failures; retained
release artifacts/default Rust dispatch were not changed. Next measured gates are
JSON allocation during validation of large closures and bounded validation cost,
followed by selector/response-return and the broader production gaps.

### Directional Object Compatibility Added

The supported compiler now recognizes the existing host Object type and shares
a directional compatibility rule across function/static arguments, literal and
inferred-call returns, and field assignments. An expected Object accepts any
inferred actual type, matching the host's universal `is_assignable` rule; an actual
Object does not automatically satisfy a narrower expected type. Missing-return
and unknown/lookalike-type checks are retained, and runtime limits are unchanged.
Shared policies exercise scalar Object arguments, literal/call returns, Object
field initialization, Object-to-String call rejection, missing returns and
unknown names. Host/bootstrap policies pass.

An initial negative test using a returned parameter exposed existing incomplete
parameter-expression inference rather than reverse widening. That test was
replaced with declared Object-valued calls, which the checker can infer and reject
in String contexts. The parameter inference gap is not fixed or silently claimed
as covered. This is supported directional compatibility, not full source
typechecker/ownership/receiver/subtyping parity, native package lifecycle,
authenticated bootstrap or production readiness.

Final macOS and offline Linux ARM64 optimized sweeps agree exactly: 85 of 119
entries now pass supported compiler checks and source-evidence binding, up from
84. Thirty-four remain pending: ten selector/response-return compiler rejections,
five token-buffer failures and 19 instruction-budget failures. The Object name
rejection is resolved; resource limits were not increased and deeper validation
was not disabled. No timeout, malformed output or evidence rejection occurred.

Both platforms pass 24 graph, 118 compiler and 40 binding optimized/sanitized
sample cases, including scalar Object arguments, literal/call returns, Object
fields, reverse-call rejection, missing returns and lookalikes. Compiler
self-bytecode reproduction is exact and stderr is empty. Shared host/bootstrap
policies, all 384 package checks, 643 tooling tests, 189-source typechecking
(one linked set/193 unique core symbols), formatting and diff checks pass.
Authoritative evidence is `/private/tmp/oxide-object-final-{mac,linux}.{json,err}`
and `/private/tmp/oxide-object-supported-policy.log`; earlier Object policy/native
runs retain the parameter-inference test failure and are not final acceptance.
Read-only release audit still has eight failures. Retained releases and default
Rust dispatch were not changed. Native validation efficiency/token merging and
selector/response-return behavior remain the highest-value measured gaps, alongside
the incomplete parameter inference and broader production gates.

### TokenCursor And Request Recognition Added

The supported compiler now also recognizes the existing host builtin types
`TokenCursor` and `Request`. Focused policies cover typed parameters/returns,
borrowed method arguments, incorrect Number arguments, undeclared lookalikes
and same-instance reuse, without disabling validation or raising resource caps.
The earlier seven-type trial additionally recognized `Object`, but inspection of
host `is_assignable` showed that Object is universal while native validation
still uses exact type equality. That trial and its incorrect Object mismatch
expectation were removed before final verification. Object remains a separate
recognition/assignability gate rather than being silently claimed as parity.

This is still bounded builtin-name recognition, not complete API, ownership,
selector/return inference or source typechecker parity. Full entry coverage,
aggregate token merging, authenticated bootstrap, native package execution,
deployment readiness and release verification remain open.

Final macOS and offline Linux ARM64 optimized sweeps agree exactly: 84 of 119
entries now pass supported compiler checks and evidence binding, up from 81.
Thirty-five remain pending: 11 structured compiler rejections and 24 native
resource failures. The former comprise unknown Object (1), duplicate selector
diagnostics (8), missing Response return (1) and incompatible response return (1).
The five token-buffer failures remain; the 19 roots previously rejected for
unknown TokenCursor now reach deeper validation but exhaust the unchanged
instruction budget. This is not acceptance of those roots or a reason to raise
the ceiling. No timeout, malformed output or evidence rejection occurred.

Both platforms pass 24 graph, 102 compiler and 32 binding optimized/sanitized cases,
with exact standalone compiler self-bytecode reproduction and empty stderr. The
final shared policy passes on host/bootstrap VM. All 384 package checks, 643
tooling tests, 189-source typechecking (one linked set/193 unique core symbols),
formatting and diff checks pass. Authoritative evidence is
`/private/tmp/oxide-cursor-request-{mac,linux}.{json,err}` and matching verification
logs; earlier `/private/tmp/oxide-builtin-types-second-*` runs reflect the superseded
Object trial and are not final acceptance evidence. Read-only release audit still
has eight failures; retained releases were not regenerated. Next work is bounded
validation efficiency for the 19 instruction-limited closures, token merging,
selector/return behavior and correctly tested Object assignability.

### Native Builtin Type Recognition Expanded

The supported compiler now recognizes `SourceCursor`, `TokenBuffer`, `Function`
and `Response` as existing builtin types. These four names were confirmed against
the host's `collect_known_types` catalog; their absence accounted for 44 first
diagnostics in the prior repository sweep. The change is confined to the compiler's
known-type initialization, with no disabled validators, fabricated source classes,
runtime changes or resource cap increases. Focused checks cover typed parameters,
identity returns, borrowed method arguments, wrong argument types, unknown
lookalike names and repeated use of the same compiler instance.

This is a scoped builtin-name recognition fix, not full typechecker/ownership/API
parity. Further diagnostics exposed after these names are accepted remain real
native checker gates, as do aggregate token merging, selector-member behavior,
authenticated bootstrap, native package execution and deployment/release readiness.

Final optimized repository sweeps on macOS and offline Linux ARM64 agree exactly:
81 of 119 entries now pass supported compiler checks and source-evidence binding,
up from 69. Thirty-eight remain pending: 33 structured compiler rejections and
the same five buffer-entry-budget failures. None of the four repaired unknown-type
diagnostics remain. Later diagnostics are unknown `TokenCursor` (19), `Request` (3),
`Object` (1), duplicate `HttpApplicationRequest.message form` (7), duplicate
`SelectorNames.message next` (1), missing `Response` return in `addCartItem` (1),
and incompatible `HttpApplicationResponse`/`Response` return validation (1).
These are native checker gates; ordinary host typechecking still passes.
No sweep timeout, invalid output or evidence rejection occurred.

Both platforms pass 24 graph, 86 compiler and 24 evidence-binding optimized/sanitized
cases with exact current compiler self-bytecode reproduction and empty stderr.
The shared linked policy passes on host/bootstrap VM. All 384 package checks,
643 tooling tests, 189-source typechecking (one linked set/193 unique core symbols),
formatting and diff checks pass. Evidence uses
`/private/tmp/oxide-builtin-types-{mac,linux}.{json,err}` and matching verification logs.
Read-only release audit remains at eight failures; no retained release artifact was
regenerated. Full entry coverage, full typechecker parity and production acceptance
remain false. Next builtin recognition candidates are the audited host types
`TokenCursor`, `Request` and `Object`, alongside selector/return and merging gaps.

### Full Repository Entry Sweep Added

The native entry smoke now has an opt-in `--repository-sweep` mode that attempts
every admitted entry closure in a fresh optimized checker process. It records
structured compiler rejections separately from process/resource failures,
timeouts, malformed output and failed evidence binding. Each attempt is bounded
to 20 seconds/two MiB of output, while all native resource limits remain unchanged.
Accepted reports must bind to captured source/import/graph evidence. The inventory
binds every attempt, grouped counts and still-pending roots with canonical hashing.
The 22 focused classification tests cover strict report contracts, malformed/UTF-8
output, process failures, signals, timeouts, dishonest flags and bounded diagnostics.

This is optimized diagnostic coverage, not a full sanitizer sweep, full source
typechecker parity, native package execution or production acceptance. Existing
optimized/sanitized fixtures and the three-root repository sample remain separate.
The sweep may finish successfully as a diagnostic while recording rejected roots;
its exit status must not be treated as compiler or package acceptance.

The macOS and offline Linux ARM64 optimized sweeps each attempted all 119 roots,
with byte-identical per-root outcomes: 69 accepted and evidence-bound, 45 structured
compiler rejections, and five process failures (`buffer entry budget exceeded`).
No sweep timeout, invalid output or evidence rejection occurred. Rejections group
as unknown `SourceCursor` (19), `TokenBuffer` (17), `Function` (4), `Response` (4),
and duplicate `SelectorNames.message next` (1). Host typechecking still accepts
all 189 package sources; these outcomes expose native checker/parity gaps and
must not be generalized into invalid source-language programs. Aggregate entry
compiler coverage remains false, with 50 pending roots rather than the previous
116 untested roots. This is a coverage measurement, not an overall completion percentage.

The existing 24 graph, 54 compiler and eight evidence-binding optimized/sanitized
cases still pass on both platforms, with exact compiler self-bytecode reproduction
and empty stderr. All 22 classifier tests and 643 tooling tests pass; typechecking
covers 189 sources/one linked set/193 unique core symbols, with formatting and
diff checks passing. All 384 package checks also pass. Evidence is
`/private/tmp/oxide-entry-sweep-{mac,linux}.{json,err}`;
the inventories bind all attempt records and accepted evidence. Read-only release
audit still has eight failures, with no retained release regeneration.

Next highest-value native checker work is builtin parameter-type parity for
`SourceCursor`/`TokenBuffer`/`Function`/`Response`, bounded aggregate token merging
for the five large closures, and the selector-member diagnostic. Accepted supported
compiler checks still do not establish full ownership/typechecker parity, all-entry
sanitizer coverage, authenticated bootstrap, native package lifecycle or production.

### Entry Evidence Chain Binding Added

The Node-side `verifyEntryResults` now binds captured manifest/source bytes to
native source admission, then import admission, entry graph admission and every
accepted entry compiler inventory. The graph CLI exposes its existing source/import
stages via explicit operations. Verification checks canonical digests, exact
membership/roles, closure postorders, source counts/sizes/hashes, duplicate roots
and checker coverage. Resealing inconsistent inventories does not bypass those
checks. Numeric and Unicode keys use exact UTF-8 canonical serialization rather
than JavaScript's integer-key object ordering.

Complete entry coverage of the supplied trusted declaration plan is required by
default. Partial diagnostics explicitly list missing roots and keep aggregate
compiler coverage false; an empty graph is not compiler execution. The native
stages remain independently bounded, with no resource cap increases or disabled
compiler analysis. This verifier is Node-owned and checks consistency, not report
producer authentication, independent manifest/import parsing, physical-file
identity, full source typechecker parity, package execution or Rust removal.

The 38 focused verifier tests pass, including resealed tampering, changed manifest
and source bytes, missing/extra hashes, broken parent links, cycles/order changes,
partial/duplicate coverage and numeric/Unicode canonical keys. All 621 tooling
tests and 384 package checks pass. Final macOS and offline Linux ARM64
optimized/sanitized runs each pass eight evidence-binding cases alongside
24 graph and 54 compiler-check cases, with exact standalone compiler reproduction
and empty stderr. The actual repository's 119 graphs resolve; its three checked
roots bind successfully only in explicit partial mode, with 116 pending roots.
Default complete verification rejects that same evidence. Logs are
`/private/tmp/oxide-entry-binding-final-{mac,linux}.{json,err}` and the matching
focused/tooling/package logs. Typechecking covers 189 source files, one linked
set and 193 unique core symbols; formatting and diff checks pass. Read-only
release audit still fails eight gates. No retained release artifacts were
regenerated, and production acceptance remains false.

### Isolated Native Entry Compiler Checks Added

The new `oox-package-entry-check.oox` consumes one admitted entry order and explicit
source grants, strips imported top-level mains, preserves the root main and class
main methods, and runs a fresh instance of the supported linked compiler checks.
Missing top-level entry mains, duplicate source orders/declarations, missing grants,
bad calls/types and lexical-local escapes reject without a partial inventory.
Successful inventories bind the root/order, counts, source/token byte totals and
actual per-source UTF-8 hashes. Same-instance failure recovery is covered.

Combining graph admission and checking exceeded the unchanged native compiler
instruction budget (`/private/tmp/oxide-entry-check-mac.err`). The stages are now
separate executables rather than increasing resource limits or disabling analysis.
The checker explicitly reports `entryGraphAdmissionVerified: false`: the caller
must first verify graph admission and bind the checked source hashes to its snapshots.
It is not a manifest/import validator, an authenticated chain, full source typechecker,
or default package dispatcher. Entry/package typecheck and Rust-removal flags remain
false. Complete repository semantic coverage, core-library checks, package execution,
fresh authenticated bootstrap and runtime/deployment/release gates remain open.

Final macOS/Linux ARM64 optimized/sanitized runs each pass 54 compiler-check
cases and 24 graph-admission cases, resolving all 119 repository graphs and
semantically checking three real roots: `examples/hello.oox`,
`fixtures/compiler-local-shadow.oox`, and `examples/compile-shape.oox`. Both
stderr files are empty and current standalone compiler self-bytecode reproduces
exactly. Checks cover imported/root/class mains, reachable versus unused declarations,
diamonds, duplicate/missing orders, call/type/local errors, the four-MiB source
ceiling, honest unverified-graph flags and preserved reports/recovery. Complete
repository entry compiler coverage is explicitly false. Evidence is
`/private/tmp/oxide-entry-check-complete-{mac,linux}.{json,err}`.
All 384 package checks, 583 tooling tests, six focused host/bootstrap policies,
189-source typechecking (one linked set, 193 unique core symbols), formatting and
diff checks pass. Read-only release audit still has eight failures; retained
release artifacts were not regenerated.

### Native Per-Entry Dependency Closures Resolved

`oox-package-entries.oox` now builds an independent dependency-first closure for
every application/example entry after complete manifest, snapshot and import
admission. Each root has a fresh visited set, so unrelated entry points and
unused libraries do not join its graph; diamonds and repeated imports deduplicate.
Library/compiler roles and linked-only members are not entry roots. Entry
traversal still uses the package's admitted source membership and the shared
16,384-visit/64-depth bounds. No native limit was increased. Reports bind the
parent import inventory digest, normalized edges, entry count, roles and ordered
source counts with canonical inventory hashing. Invalid admission returns no
partial inventory. This is logical dependency resolution, not physical identity
or entry semantic acceptance.

The first repository-scale run exhausted its existing instruction budget. Source
admission now retains only a successful declaration (resetting it on every new
admission), import admission reuses it and retains its graph after the last local
use, and entry admission consumes that graph without another manifest parse.
`NativePackageKeys` memoizes at most 256 exact key-to-bucket results while retaining
the original collision membership checks. Uncached/full-cache keys use the old
hash path; newline-containing keys bypass the delimiter-based cache. Policies
cover collisions, absent keys, 260 insertions, the exact cache ceiling, fallback,
multiline keys and cleared declaration state after rejection. Intermediate
budget/ownership/cache-miss failures are retained in the earlier logs.

Final macOS/Linux ARM64 optimized/sanitized smokes each pass 24 cases and resolve
all 119 repository entry closures, with independent edge-to-order reconstruction,
root/role checks, canonical digests and rejection/recovery checks. Both stderr
files are empty and current compiler self-bytecode reproduction remains exact.
The macOS native manifest suite passes 96 cases and linked suite 76; four focused
host/bootstrap policies, all 384 package checks, 583 tooling tests, 188-source
typechecking (one linked set/192 core symbols), formatting and diff checks pass.
Evidence uses `/private/tmp/oxide-entry-graphs-*`. Read-only release audit remains
at eight failures; retained artifacts were not regenerated.

Entry compiler/typecheck and package typecheck coverage flags remain false,
as do Rust-removal and production acceptance. Next is semantic checking over
each isolated entry closure (with imported entry filtering), core-library graph
checking and native package execution, alongside full authenticated bootstrap
and the remaining runtime/deployment gates.

### Standalone Bootstrap Intermediate Artifacts Checked

The staged compiler builder now exclusively creates its emitted bytecode and
lowered C files, alongside the existing current-source and transformed-seed
snapshots. Each created artifact joins the exact-byte checkpoint set. Bytecode
is checked after lowering, C compilation and self-emission; lowered C is checked
after compilation and self-emission. Persistent artifact changes reject, even
when the source snapshots and self-emitted bytecode otherwise match. Pre-existing
bytecode/C files are never overwritten. Reports additionally include
`loweredCSha256`, binding the reported C bytes independently of source/bytecode
digests.

Focused orchestration tests inject bytecode/C changes at downstream stages and
verify refusal, exclusive creation and C digest correctness. Fresh macOS/Linux
ARM64 optimized/sanitized native builds still pass exact current compiler
self-reproduction and shadowing execution with empty stderr. Source, transformed
seed, bytecode and lowered-C digests match across platforms; the reported source
digest matches an independent hash of the unchanged repository compiler source.
All 583 tooling tests, 187-source package typechecking (one linked set/191 core
symbols) and three focused package execution checks pass. Evidence uses
`/private/tmp/oxide-bootstrap-artifact-chain-*`. Read-only release audit still
reports eight failures and no retained image/release artifact was regenerated.

These checkpoints detect persistent changes at the tested stage boundaries.
They are not OS-enforced immutable storage, protection against transient hostile
process races, executable authentication or full cold-bootstrap/image acceptance.
Native package migration, semantic/ownership parity and default Rust removal
remain incomplete.

### Staged Bootstrap Source Snapshots Bound

`buildCurrentCompiler` now captures the current compiler's original UTF-8 bytes
once and exclusively creates `current-compiler-source.oox` in its scratch
directory. Both native emission stages receive that same snapshot under the
existing logical `ooxc.oox` grant, not the live repository path. The transformed
seed is also exclusively created and UTF-8 inputs are validated without lossy
replacement. Current-source and seed bytes are checked after seed construction,
first emission, lowering, C compilation and self-emission. Persistent changes
reject before acceptance. Existing snapshot/seed files are never overwritten.

The helper returns `sourceSha256`, `seedSourceSha256` and `bytecodeSha256`; the
native shadowing report includes these alongside exact self-reproduction.
Snapshot binding does not waive the final byte-for-byte reproduction check.
Comparisons use exact bytes with concise diagnostics, avoiding full-source buffer
diffs when a snapshot is corrupted. Tests cover repository mutation while the
snapshot stays stable, source/seed corruption across stages, invalid UTF-8,
pre-existing evidence and differing self-emitted bytecode. An initial buffer-diff
test failed after expensive diagnostic construction; final concise comparisons
pass. Source and snapshot mutation policy tests are mocked stage orchestration,
not adversarial process-isolation tests.

Fresh macOS/Linux ARM64 native optimized/sanitized execution passes with empty
stderr and exact current compiler self-reproduction. Reported source digests
match an independently recomputed repository-source hash; both platforms report
identical bytecode and seed-source digests. All 581 tooling tests pass, package
typechecking covers 187 sources/one linked set/191 core symbols, and focused
run/conformance/bootstrap checks pass 3/3. Evidence uses
`/private/tmp/oxide-bootstrap-snapshot-*`. Read-only release audit still has eight
failures and no retained artifact was regenerated. These checked temporary
snapshots are not OS-enforced immutable storage, authenticated provenance, an
independent cold bootstrap or refreshed full-image acceptance. Production
readiness and default Rust removal remain open.

### Bootstrap Replacement Method Boundaries Guarded

The staged seed transformations now check the method lists within each replaced
source region and require unique end markers as well as unique start markers.
The lexer region permits only `lex`; an older image with an intervening
`lexImports` or unrelated helper now rejects instead of silently deleting it.
The statement region permits only the emitter and its optional existing lexical
checker in the seed, and requires both in the current source. Unexpected methods
reject regardless of indentation. Duplicate lexer/import/emitter boundary markers
also reject. Already scoped seeds retain byte-identical output on reapplication.

These are explicit known-layout guards, not a generic source parser or proof of
semantic/signed provenance. Unsupported image layouts need an intentional
bootstrap transition; they are not automatically adapted. No accepted seed source,
compiler/runtime implementation, retained image or native limit is changed by
these checks. Native macOS/Linux ARM64 optimized/sanitized shadowing smokes still
pass with exact current-compiler self-bytecode reproduction and empty stderr.
Focused package run/conformance/bootstrap checks pass 3/3, package typechecking
covers 187 sources/one linked set/191 core symbols, and 577 tooling tests pass.
Evidence uses `/private/tmp/oxide-bootstrap-regions-*`. Read-only release audit
still reports eight failures; retained artifacts were not regenerated. Full
authenticated bootstrap acceptance, package migration and Rust removal remain open.

### Shadowed Bindings Restored Across Blocks

The `.oox` statement emitter now preserves a visible binding before a shadowing
`let` and restores it at block exit. Compiler-generated `$shadow_<counter>` locals
use the existing monotonic branch counter; their names cannot be written as source
identifiers. Restoration is emitted in reverse declaration order. The initializer
still reads the outer value, assignments within the block affect the inner value,
and assignments to other inherited bindings persist. Loop bodies save/restore on
each iteration. Function returns need no subsequent restoration in emitted IR
because their frame is discarded. No native resource limit is increased.

The host interpreter separately snapshots each executed declaration immediately
before its initializer, not at block entry, and
restores/removes them on normal exit, return and error, without rolling back
assignments before the declaration or to other inherited names. Three focused
Rust tests cover the shared fixture, restoration on return/error and assignment
before shadowing. The registered `compiler-local-shadow` harness requires exact
records from host `run` and bootstrap VM, with a separate conformance comparison.

The staged bootstrap now copies the complete current statement emitter and its
lexical operand checker into the trusted older seed in addition to bounded lexing.
This is an explicit bootstrap transition, not preservation of every non-lexer
seed method. Its layout/preservation tests reject unsupported/ambiguous emitter
layouts; no analyzer is stubbed. The unchanged final compiler must still reproduce
its own bytecode exactly. This does not refresh the retained full bootstrap image
or establish signed/independent cold provenance.

macOS/Linux ARM64 optimized/sanitized native shadow gates now produce the exact
expected sequence `2,1,3,1,5,4,1,6,1,3,2`; both self-reproduction checks pass and stderr
is empty. The macOS linked admission regression passes all 76 cases including
the current repository. All 384 package checks and 576 tooling tests pass, and package typechecking
covers 187 sources/one linked set/191 core symbols. Final evidence uses
`/private/tmp/oxide-local-shadow-final-*` (expanded native/host tests) and
`/private/tmp/oxide-local-shadow-fixed-*` (linked/tooling checks); package/type/
format/release logs use `oxide-local-shadow-complete-*`; the final package rerun
uses `oxide-local-shadow-verified-package-tests.log`. The preceding failing logs remain
available. Read-only release audit is back to eight failures after package
typechecking refreshed the normal symbol index. Retained release artifacts were
not regenerated. Full semantic/ownership parity, native package lifecycle,
authenticated bootstrap and default Rust removal remain open.

### Runtime Shadowing Regression Exposed

`fixtures/compiler-local-shadow.oox` now exercises then/else, nested blocks,
initialization from an outer binding, assignment to an inner binding and loop
shadowing. The new native correctness gate is:

```sh
node scripts/native-local-shadow-smoke.mjs <trusted-native-image>
```

The gate builds the unchanged current compiler, requires exact self-bytecode
reproduction, lowers the fixture through the trusted image and compares optimized
and ASan/UBSan output against `2,1,3,1,5,4,1,6,1` (one number per line). It emits
both execution results before asserting correctness, and exits nonzero on a
mismatch. It does not encode the incorrect behavior as a passing expectation.
macOS/Linux ARM64 produce `2,2,3,3,5,5,5,6,6` in both builds. A separate host `run`
produces the same incorrect sequence. An inner declaration overwrites the outer
binding rather than receiving isolated storage. The minimal then-block probe
also produces `2,2` instead of `2,1`. Sanitizer-clean execution and self-bytecode
reproduction do not prove semantic correctness.

The linked declaration-visibility checks below remain valid but do not resolve
this runtime defect. Scope-aware local storage/emission and correct restoration
across nested/conditional/loop bodies are the next compiler/runtime gate; the
bootstrap seed must also reproduce the corrected emission, not merely execute
the old behavior consistently. Evidence uses `/private/tmp/oxide-local-shadow-*`
and `/private/tmp/oxide-shadow-probe.*`. Package typechecking passes 187 sources,
one linked set and 191 core symbols; all 575 script unit tests pass. Registering
the fixture makes the retained symbol index stale as well, so read-only release
audit now has nine failures. No retained artifact was regenerated. Runtime
shadowing and production acceptance remain incomplete.

### Linked Declaration Visibility Checked

Linked body checking now validates local instruction operands against the names
visible before each source statement. A `let` initializer cannot see its new
binding, but may read an existing outer binding of the same name. Assignments
must target an already declared local. Recursive branch/loop bodies inherit outer
names and restore them on exit, so child declarations cannot escape into later
statements, sibling branches or later conditions. Condition instruction prefixes
are checked against the outer scope; child bodies are checked independently.
The linked-only checking mode resets after body generation, including rejection;
same-instance policy tests assert that it does not leak into ordinary compilation.

Final macOS/Linux ARM64 optimized/sanitized smokes each pass 76 cases with empty
stderr (`oxide-lexical-scope-final-{mac,linux}.{json,err}`). Package
checks pass 381/381, script tests 575/575, and package typechecking covers 186
sources, one linked set and 191 core symbols without duplicates. The current
macOS compiler reproduces its own bytecode exactly and passes seven nested
receiver contexts plus two rejection cases. Evidence uses
`/private/tmp/oxide-lexical-scope-*`.

This validates declaration visibility for supported linked statement/block forms,
not runtime shadow-slot isolation, ownership, initialized fields or complete
typechecker parity. Ordinary compilation does not enable this linked-only mode.
Native reports still keep full typechecking, Rust removal and production
acceptance false. Read-only release audit reports eight failures; retained release
artifacts have not been regenerated.

### Reachable Local Definite Assignment And Bounded Lexer Bootstrap

`CompilerLocalFlow` now analyzes each emitted frame with a bounded worklist.
Parameters and implicit method/initializer `self` begin initialized; stores add
bindings. Conditional branches propagate to both successors, joins intersect
initialized sets, loop backedges converge, and returns stop propagation. Reachable
local reads and local-message receivers must be initialized at their node after
the fixed point, including when a later predecessor removes an earlier binding.
Missing/duplicate labels reject. Limits are 4,096 frame rows and 16,384 state
updates, in addition to existing runtime limits. Conditions are not constant-folded.

Host/bootstrap policy checks cover 14 raw control-flow cases plus real source
use-before-store, self-initialization, branch-only and zero-iteration-loop stores.
Final macOS/Linux ARM64 optimized/sanitized native runs each pass 62 cases,
including the repository linked set. Full typechecker/Rust-removal flags remain
false: this is intraprocedural definite assignment over generated IR, not source
declaration validity, lexical block scope, alias/ownership or field-initialization
proof. Stores still stand in for declarations and no general untrusted-IR schema
acceptance is claimed.

The larger compiler exceeded the retained lexer's unchanged 65,536-entry budget.
Normal lexing and library-main stripping now serialize 16,384-token chunks while
preserving exact separators, EOF, early-error and small-input behavior. A 32,768
chunk experiment exhausted the fixed native string arena on repeated identifiers;
its failing evidence is retained. Final macOS/Linux ARM64 optimized/sanitized tests
each pass 30 cases, including exact chunk boundaries, 65,537-token streams, main
removal, empty input and lexer errors. No arena, entry, instruction or output
limit is raised.

`native-current-compiler.mjs` bootstraps this lexer from the verified trusted
image's smaller source, preserving its non-lexer implementation. It then compiles
the unchanged unified current source, builds that compiler and requires exact
self-bytecode reproduction before returning it to smoke tests. No analyzer code
is stubbed and no retained source/artifact is overwritten. Transformation tests
check preservation and refusal of unsupported/ambiguous layouts. This staged
compiler evidence is not a refreshed twenty-stage image, signed provenance or
independent cold bootstrap. Logs use `/private/tmp/oxide-local-flow-*`.
Final linked/flow evidence is
`/private/tmp/oxide-local-flow-final-{mac,linux}.{json,err}`; lexer evidence is
`/private/tmp/oxide-local-flow-chunks-final-mac.{json,err}` and
`/private/tmp/oxide-local-flow-chunks-linux.{json,err}`. All final stderr files are
empty. The prior whole-package import gate passes all 68 macOS cases using the
current compiler; its seven nested-receiver contexts/two rejection cases remain
green and self-bytecode reproduction is exact. All 381 package checks, 575 script
tests, 186-source typechecking (one linked set/191 core symbols), formatting and
diff checks pass. Read-only release audit still reports eight failures; retained
artifacts were not regenerated.

### Linked Frame-Local Names And Library Bodies Checked

`OxCompiler.checkLinkedTokens` now checks generated local reads and local message
receivers against a per-function/initializer/message name table built from parameters
and stores. Initializers and messages receive implicit `self`; free functions do
not. Tables are rebuilt per frame, preventing a declaration in another function
or message from satisfying a missing name. Missing reads, receivers, field bases
and returned locals reject with `unknown linked local <name>`.

Regression work also found that the existing body generator returned `bytecode
error: expected function` for sets without `main`, which the linked checker did
not classify as a failure. Such sets previously skipped body checking. Explicit
library validation now emits class/function bodies without requiring or injecting
an entry or `main`. The ordinary four-argument generator retains its entry
requirement; the explicit library overload preserves class-name resolution,
including a class named `main`. Bytecode error sentinels reject rather than count
as checked output. Duplicate user entry declarations remain errors.

The extra generator call exposed a default-depth native entry harness regression
in recursive `bytecodeMessageClose`. Its semicolon/tail scan is now iterative,
preserving the existing first-semicolon behavior. The native entry harness passes
again without changing its profile. A 500-token tail regression passes at the
existing return-scan harness's default depth 16. Initial failing package logs are
retained at `/private/tmp/oxide-local-names-package-tests.log`; focused passing
logs are `/private/tmp/oxide-local-names-{entry,tail}-policy.log`.

This is frame declaration validation, not definite assignment or lexical block
scope: all stores contribute names, including assignments, irrespective of path
or ordering. It does not establish ownership/typechecker parity or validate arbitrary
untrusted bytecode schemas. Native linked reports keep full typecheck/parity/Rust
removal flags false. Per-entry/core semantic graphs and package execution remain
open, as do current-source full bootstrap, signed provenance and production gates.
Fresh macOS and offline Linux ARM64 each pass 54 optimized/sanitized native cases
including the real repository linked set and direct compiler policy/reuse checks.
Both stderr files are empty:
`/private/tmp/oxide-local-names-complete-{mac,linux}.{json,err}`. The final macOS
native-built compiler reproduces its own bytecode exactly and passes all seven
nested-receiver contexts/two rejections; evidence is
`/private/tmp/oxide-local-names-final-self-mac.{json,err}`. All 381 package checks,
573 script tests, 185-source typechecking, formatting and diff checks pass.
Final suite/audit logs use `/private/tmp/oxide-local-names-complete-*`; read-only
release audit still has eight failures and retained artifacts were not regenerated.

### Native Nested Message Receivers Verified

The compiler now emits a nested message receiver before the outer send, using the
existing computed-value message path. Expression and statement forms reject an
unemittable inner receiver with `unsupported nested message receiver`, rather
than generating an outer send without a receiver stack value. This fixes the
stack-underflow mechanism exposed by the linked plan driver's nested JSON encode
expression; that driver's temporary-receiver form remains compatible with retained
images whose frontend predates this change.

The registered fixture covers seven valid contexts: simple and three-level
receivers, a statement with a side-effecting argument, JSON encode, assignment,
return and a nested receiver inside an outer argument. Exact output verifies each
receiver is evaluated once and before its arguments. Fresh macOS and offline
Linux ARM64 smokes build the current standalone `.oox` compiler natively, use it
to emit the fixture, lower with the trusted native image, and execute optimized
and AddressSanitizer/UndefinedBehaviorSanitizer binaries. Both pass seven contexts
and two unsupported-receiver rejection cases with empty stderr, without increasing
native budgets. Both current standalone compilers also reproduce their own
bytecode exactly. Evidence is
`/private/tmp/oxide-nested-receiver-verified-{mac,linux}.{json,err}`.

All 381 package checks and 573 script tests pass; package typechecking passes 185
sources, one linked set and 190 core symbols with no duplicates. Formatting and
diff checks pass. Logs use `/private/tmp/oxide-nested-receiver-*`. This is not full
receiver type-inference or ownership parity, arbitrary expression-receiver support,
twenty-stage image/bootstrap refresh or production acceptance. Read-only release
audit still reports eight failures; retained artifacts were not regenerated.

### Native Linked Compiler Checks, Full Semantic Parity Still Open

`oox-package-linked.oox` now consumes complete import admission and runs
language-owned compiler checks independently for each explicit `typecheck_set`.
It merges the admitted dependency order once, strips import declarations only,
and preserves entry points, so duplicate `main` declarations reject. Cross-file
definitions and protocol implementations work; declarations from another linked
set or unrelated package source do not become visible. A fresh compiler instance
is used per set. Rejected reports return no partial inventory. Successful canonical
inventories bind the import inventory digest, per-set source order/count and token
bytes. Each set has an explicit four-MiB bound on summed per-source lexical
bytes before import removal (excluding join separators), in addition
to existing admission/runtime limits.

`OxCompiler.checkLinkedTokens` reuses declaration, static/function-call, return,
condition and bytecode-body checks, adding declared function-parameter type
validation and unqualified-call resolution. Initial native fixtures exposed a
previously accepted unknown parameter type; the linked checker now rejects it.
Duplicate functions/entry points, wrong argument types, unknown calls/types,
non-Bool conditions, missing protocol requirements, import cycles/scope escapes
and missing grants reject. Forward calls, independent same-named declarations
across sets, parser recovery and retained prior results are tested.

Fresh macOS and offline Linux ARM64 optimized/sanitized runs each pass 42 cases
including the complete 184-source repository and its real linked set, plus direct
same-instance compiler policy checks. Both final stderr files are empty:
`/private/tmp/oxide-package-linked-iterative-{mac,linux}.{json,err}`.
Package-wide typechecking passes 184 sources, one linked set and
190 core symbols with no duplicates. These are bounded compiler checks, not proof
of full Rust typechecker parity: local-variable/control-flow/ownership validation
and broader inference/primitive contracts require acceptance evidence. Final reports
therefore distinguish `linkedCompilerChecksExecuted` from the still-false
`linkedTypecheckExecuted`, `packageTypecheckExecuted` and `defaultRustHostRemoved`.
Individual entry closures and the core-library semantic graph remain unmigrated.

The initial new policy harness hit the bootstrap VM's default depth 16 in
recursive return scanners. `hasReturnInFunction` and `returnLiteralInFunction`
now scan iteratively and preserve nested-block skipping and outer-body boundaries.
The full compiler-check harness explicitly uses depth 128, matching the existing
native compiler profile, because its fixed bytecode-generation call hierarchy
exceeds 16. A separate registered return-scan harness retains default depth 16
and passes 500-token and nested/later-function regressions. No native instruction,
depth, memory or execution ceiling is increased. Initial failures and both passing
focused harnesses are retained in `/private/tmp/oxide-package-linked-policy*.log`
and `/private/tmp/oxide-package-linked-return-scan.log`.

The initial plan driver used `println([[source declarations: text] encode]);` and native
execution failed with `stack underflow`; it now uses the established temporary
receiver pattern. The supported nested message-receiver paths are now fixed and
verified in the section above; broader expression-receiver/type parity remains
open. The current standalone compiler builds natively in a fresh
temporary directory and reproduces its own bytecode exactly; final artifacts are
`/private/tmp/oxide-package-linked-iterative-{seed,again}.ooxbc` and the executable
is `/private/tmp/oxide-package-linked-iterative-standalone/program`. This does not refresh
twenty-stage bootstrap/image evidence or establish cold provenance. Evidence and
verification logs use `/private/tmp/oxide-package-linked-*`; retained release
artifacts were not regenerated and the read-only audit still reports eight failures.
The final full package suite passes all 379 checks, including both new policy
harnesses; all 573 script tests, package typechecking, formatting and diff checks
pass. Final logs are `/private/tmp/oxide-package-linked-complete-package-tests.log`,
`/private/tmp/oxide-package-linked-final-script-tests.log` and
`/private/tmp/oxide-package-linked-final-release-audit.log`.

### Compiler Import Projection Clears ARM64 Repository Admission

`OxCompiler.lexImports` now projects the existing cursor lexer for import admission.
It preserves delimiter/error tokens, raw import strings and immediate import
continuations, while omitting unrelated token payloads and punctuation. Identifier
candidates are bounded to seven characters and only built for names starting
with `i`; normal lexing remains the default and projection state is reset after
use. The package scanner consumes this projected buffer directly.

Fresh macOS and offline Linux ARM64 each pass all 68 optimized/sanitized cases, including the real
181-source package and independently recomputed inventory digests, within the
unchanged 80-million-instruction compiler profile. The report now has
`repositoryImportsValidated: true`. Evidence is
`/private/tmp/oxide-import-projection-candidate-{mac,linux}.{json,err}`; stderr is empty.
The registered differential lexer policy compares projected normal tokens,
comments/escapes, lookalike identifiers, malformed import continuations, invalid
characters, unterminated strings and same-instance normal/projected reuse.
Earlier projection iterations moved the cross-platform budget boundary from
59 to 132, then 158 sources; those are diagnostic evidence, not acceptance.

Current-source bootstrap verification was attempted from the retained macOS
image and stopped at stage 0 with `bootstrap stage output differs: 0`. Its
retained reference artifact lacks `lexImports`/projection fields and is not
current-source evidence. No new image or twenty-stage bootstrap acceptance is
claimed. Logs are `/private/tmp/oxide-import-projection-bootstrap.{json,err}`.
Separately, the retained native launcher's staged `build` produces the updated
standalone compiler in `/private/tmp/oxide-import-projection-standalone/program`.
That executable emits its own current-source bytecode byte-for-byte identically
to the retained native compiler's emission; both use the unchanged compiler
profile and empty stderr. Artifacts are
`/private/tmp/oxide-import-projection-standalone-{seed,again}.ooxbc`.
This proves standalone self-bytecode reproduction, not complete image/bootstrap
regeneration, independent cold provenance or a refreshed release.
All 375 package checks, 573 script tests, 181-source package typechecking,
formatting and diff checks pass. Combined component compilation still exceeds
its budget (`/private/tmp/oxide-import-projection-combined.err`); native acceptance
above uses the established separate bytecode/lower stages. Read-only release
audit still reports eight failures. Logs use `/private/tmp/oxide-import-projection-*`.
Retained release artifacts were not regenerated. Linked semantic validation,
native package execution/default Rust removal, fresh bootstrap/reference
verification and production acceptance remain open.

### Import Scanner Buffer Consumption And Cost Boundary

Import admission now consumes the existing compiler lexer's TokenBuffer directly,
removing the full-token join and TokenCursor reparsing pass. Ownership/typechecking
passes across all 180 package sources. This preserves the lexical/import/delimiter
contract; it does not establish a measured performance improvement or clear the
whole-package gate. The default repository smoke still exceeds the unchanged
80-million-instruction limit.

A bounded `--diagnose-repository` probe bisects ordered source prefixes using the
same executable and resource profile. Prefixes may reject omitted dependencies
after scanning; that specific scope refusal is not counted as package acceptance.
Unexpected errors still fail the probe. Both macOS and offline Linux ARM64 optimized/sanitized binaries
scan 59 sources within budget and exhaust the budget at source 60,
`runtime/native-c.oox` (149,666 bytes). That source alone scans within budget.
This identifies cumulative scan cost, not a failing single-file budget or a
proven optimization target inside the lexer. Diagnostic output explicitly keeps
`repositoryImportsValidated: false`. Evidence is
`/private/tmp/oxide-package-imports-cost-{mac,linux}.{json,err}`; stderr is empty.
All 52 focused cases pass on each platform. The combined compile failure is
reconfirmed in `/private/tmp/oxide-package-imports-buffer-combined.err`.
All 373 package checks and 573 script tests pass after this change, as do
formatting and diff checks. Read-only release audit still reports eight failures;
no retained release artifact was regenerated. Verification logs use
`/private/tmp/oxide-package-imports-buffer-*`.
Next is reducing cumulative lexer/scanner cost and passing the unchanged default
whole-repository smoke, not accepting prefix diagnostics as a substitute.

### Native Import Admission: Focused Conformance, Scale Gate Open

`oox-package-imports.oox` consumes admitted source snapshots and uses the
compiler's lexer to extract top-level imports. It resolves logical relative
paths within the package root, deduplicates edges, enforces package and each
linked-set membership independently, rejects cycles and computes dependency-first
orders. It rejects malformed import declarations, unsafe paths, invalid lexical
characters and unmatched or mismatched delimiters. Rejected reports expose no
partial inventory. Successful canonical inventories bind the source-inventory
digest, edges, roots and per-scope orders.

Fresh macOS ARM64 and offline Linux ARM64 focused execution each pass 52
optimized/sanitized cases, with empty stderr.
The test uses the native launcher's established bytecode/lower stage separation;
combined `compile` exceeded its instruction budget. More importantly, execution
against the full repository also exceeds the unchanged 80-million-instruction
compiler-profile limit. Focused success does not clear repository import admission.
The default smoke includes this scale gate; `--fixtures-only` explicitly omits it
and reports `repositoryImportsValidated: false`. Evidence is
`/private/tmp/oxide-package-imports-focused-{mac,linux}.{json,err}` and the failing
final `/private/tmp/oxide-package-imports-final-scale-mac.err`.

This does not change compiler import execution or physical filesystem identity,
perform semantic source/linked typechecking, or replace Rust package dispatch.
Native package execution and production acceptance remain open. Package-wide
typechecking passes 180 sources, one linked set and 189 core symbols; all 373
package checks and 573 script tests pass. Formatting and diff checks pass.
These package checks are existing harnesses, not proof of repository-scale
native import admission. Read-only release audit still reports eight failures; retained
release artifacts were not regenerated.

### Native Package Source Snapshot Admission

`runtime/native-package-sources.oox` now consumes the declaration graph and
requires text snapshots for its ordered declared/linked-source union. Missing
or raw-asset grants, invalid manifests and count/byte overages reject without
returning a partial inventory. The component preflights grants and sizes before
hashing; the runtime still loads explicit snapshots at startup. Successful
version-1 reports bind exact original manifest bytes, ordered paths, byte lengths,
source SHA-256 values and total bytes in a canonical inventory SHA-256. They
measure content, not authenticity, and do not validate the contents as code.

Fresh macOS ARM64 and offline Linux ARM64 each pass 40 optimized/sanitized cases:
the full 179-source repository, independently recomputed hashes including
non-BMP UTF-8 key ordering, CRLF/Unicode/empty data, linked-only paths and overlaps,
missing/raw grants, exact 255-source/one-MiB-source/four-MiB-total boundaries,
over-limit rejection, changed source/manifest bindings and same-instance reuse.
No runtime instruction, memory, capture or snapshot ceiling is increased.
Evidence is `/private/tmp/oxide-package-sources-{mac,linux}.{json,err}`; both
stderr files are empty. Package-wide typechecking passes 179 sources, one
linked set and 188 core symbols with no duplicates.

The reporting driver supports `plan` (declarations only) and `admit` (source
snapshots), without changing the default CLI. Registered shared policy checks
exercise invalid, missing and empty inventories and prior-result retention.
Import edges/cycles, scope enforcement, source syntax, linked symbols, native
package build/test/install, signed provenance and default Rust removal remain
required. Package System documents issuer grants and the digest/report contract.
Read-only release audit still fails eight checks against retained evidence;
regeneration remains approval-blocked. All 373 package checks pass, including
both new shared source-policy checks; all 573 script tests, formatting and diff
checks also pass. Verification logs use `/private/tmp/oxide-package-sources-*`.

### Package Array Consumers Verified

Inspection confirmed that host, bootstrap VM, scalar VM and the current native
backend already return serialized String text for `Json.array:`. The previous
return-kind mismatch diagnosis was incorrect: the test sent `encode` to that
String. No native backend change is required for array access.

The package policy harness now compares direct accessor Strings for core/entry
inventories and linked sets, and verifies immutable accessor snapshots after
mutating a copied graph. The native package driver checks all eight array fields
with String operations and bounded `.oox` JSON syntax-parser round-trips, without
changing the version-1 report. Fresh macOS ARM64 and offline Linux ARM64 each
pass all 96 optimized/sanitized admission/policy cases with these consumer checks,
including full repository input and the exact large/container boundaries.
Evidence is `/private/tmp/oxide-package-accessors-{mac,linux}-policy.{json,err}`;
both stderr files are empty.

The shared mutation policy runs as native binaries too, not only host/bootstrap
VM checks. All 371 package checks, 573 script tests, 176-source/linked-core
typechecking, formatting and diff checks pass. Verification logs use
`/private/tmp/oxide-package-accessors-*`. Read-only release audit still reports
eight failures; source-bound artifacts were not regenerated.

An attempted direct `Json.parse` round-trip is rejected by native lowering with
`native-c: unknown name: Json.parse`. Those attempts are retained in the nonfinal
logs. The existing syntax parser handles this consumer's serialized arrays; it
does not implement general JSON materialization or introduce a Rust fallback.
Native import/linked-source validation and package execution remain next.
Rust-default removal, release regeneration approval and all broader production
gates remain open.

### Language-Owned Package Manifest Admission

`runtime/native-package-manifest.oox` now implements a bounded package DSL
admission contract, with a native driver and registered conformance/bootstrap-VM
policy harness. Successful version-1 reports contain the ordered source inventory,
declared/inferred roles, core/entry partitions, linked sets and distinct linked
paths, main, harnesses, assets, model references and scoped settings/secrets.
Duplicate declarations, unknown directives/profiles, malformed quotes, unsafe
logical paths and within-scope setting/secret conflicts fail with a diagnostic
and no returned graph. Profile overrides and unresolved secret references are
preserved. Main must be a declared source; linked-set-only paths remain separate.

Fresh macOS ARM64 and offline Linux ARM64 each pass 94 native optimized/sanitized
cases, including the full current repository manifest, exact 4,096-directive
boundary, 32-profile/64-linked-set boundary, over-limit refusal, hash collisions,
space/Unicode paths, ungranted/unrelated file refusal and same-instance recovery.
The registry uses bucketed exact names, not hashes as identity. Input/token
budgets are 262,144 and 4,096 characters respectively; native runtime deadlines,
instruction/memory and capture ceilings are unchanged. Sources are read only
through explicit grants. Logs are
`/private/tmp/oxide-package-admission-{mac,linux}-owned.{json,err}`; both final
stderr files are empty.

Package-wide typechecking passes all 176 sources and one linked set, with 187
core symbols and no duplicates. It caught affine buffer/string transfers that
execution alone did not catch: tokenization now fills a borrowed caller-owned
buffer, and role/profile strings are cloned at ownership boundaries. Native
smoke and package checks were rerun after those fixes. All 371 package checks
pass, including both new shared policy checks. The earlier
package run failed those checks because it sent `encode` to the String returned
by `Json.array:`. The return-kind mismatch diagnosis was incorrect and is
superseded by the direct accessor evidence above. Native smoke independently
parses and checks every graph field. Earlier missing-key and large
registry instruction failures are retained; the parser uses guarded key
registries and early budget admission rather than widening resource ceilings.
An initial sanitizer run emitted external-symbolizer warnings and exited 157;
final sanitizer runs use the existing symbolization-disabled, recovery-disabled
diagnostic configuration without suppressing sanitizer errors. Its initial
failure cause is not established. Initial Linux linking failed with an empty
environment; the harness now uses the existing canonical system compiler and
fixed Linux system prefix, not an inherited PATH.

This is manifest/link-boundary admission, not source-file existence/integrity,
actual import or linked typechecking, native package build/test, secret/model
resolution, install/upgrade/rollback or production acceptance. The old compiler
package-plan and default Rust launcher remain unchanged. Next is consuming the
admitted graph in language-owned source/link validation and package execution.
The package source count is now 176. Retained release audit fails eight checks
after registration; artifact regeneration remains approval-blocked. Package
System documents the contract, stricter-than-legacy syntax and driver invocation.

### Native Child Failure Attribution And MacOS Bootstrap

Native bootstrap status/signal rejection messages now include the existing
seven-field child receipt: exit status, signal, timeout, elapsed time, peak RSS,
user time and system time. Accepted receipts, validation order, deadlines and
capture ceilings are unchanged. Child stdout, argv and source payloads are not
included in these messages. Deterministic exit-7 and SIGTERM fixtures verify
exact receipt fields, status-one rejection, no stdout and no published output.
Tool-builder argv checks also require the current fixture's execution marker
and expected rejection diagnostic before reading its argv file; stale records
cannot masquerade as a new invocation.

Fresh optimized/sanitized process smoke passes 198 cases on both macOS ARM64
and offline Linux ARM64. An isolated macOS image-backed bootstrap passes all
twenty stages and exports `/private/tmp/oxide-child-attribution-mac-image` using
unchanged C11/O2 flags, without invoking Rust. Its manifest SHA-256 is
`035c32bbaa2414a61ea9437614cf11d6cd7485b01cea49d56d84606edb909c01`.
The new macOS image also passes 98 normal/sanitized native evidence checks.
All 573 final script tests and 369 final package checks pass, as do formatting
and diff checks. Final logs are `scripts-final.log`, `package-final.log` and
`fmt-final.log` under the prefix below. Release audit still reports seven
failures in `release-audit-final.log`; retained artifacts were not regenerated.
Logs use `/private/tmp/oxide-child-attribution-*`; passing macOS process smoke
is `mac-process-retry.json`, and bootstrap is `mac-bootstrap.json`, both with
empty `.err` companions.

The earlier overlapping macOS bootstrap hit the outer timeout after stage 2
output publication, before that stage's executable existed. An initial process
smoke received a status-failure diagnostic instead of compiler stderr; a later
attempt read a stale argv record. Those failures are retained in
`/private/tmp/oxide-o1-policy-mac-*` and `oxide-child-attribution-mac-process.err`.
Their underlying intermittent cause is not established. The passing isolated
runs do not establish deadline reliability under competing workloads. No
assertion, timeout or production acceptance criterion was loosened.

The preceding full Linux gate remains its own run evidence; this later
failure-message change has fresh cross-platform process coverage and macOS
bootstrap coverage, not a new full Linux resource/service run. Retained release
audit still fails seven checks and regeneration is approval-blocked. Default
Rust/package lifecycle removal, independent bootstrap/provenance, hosted x64,
ONNX stability and production deployment remain open. See Zero-Rust Migration
Plan for the concrete native package-admission work required before default
launcher migration.

### Full O1 Constrained Linux Gate Passes

The full Linux runner now accepts an explicit `--build-optimization O1|O2`
selector and forwards it only to both bootstrap commands. Default O2 is
unchanged. Invalid and duplicate selectors fail before tools or writes.
Completion rejects missing, unsafe, reordered or mixed bootstrap build flags;
both reports must carry the same exact Linux policy. Focused tests cover
forwarding, option order and stopping on an image-bootstrap failure.

A fresh offline Linux ARM64 run passes all fourteen ordered gates: isolated
compiler probe, all script tests, reference-seeded bootstrap, image-backed
bootstrap, native verifier build, process/admission, TCP, launcher selection,
concurrent resource soak, queued shutdown and completion. Both bootstrap
reports have twenty successful stages, exact regeneration/execution claims,
O1 flags and no Rust launcher invocation. The image manifest SHA-256 is
`f9b453e98f88edfc76b45be741f3a2b80d95d7f674734c62d4a018201501cf17`.

The personal-site fixture passes exact HTML/CSS, HEAD response checks,
ungranted-file denial and post-denial recovery. Both service soaks use requested
descriptor limit 32 and address-space limit 64 MiB, complete 8,320 requests
with 65 samples each, and exit without a signal or timeout. Kernel peak RSS
is 21,127,168 bytes for concurrent soak and 20,819,968 for queued shutdown.
These limits apply to the service children, not the whole bootstrap or host.
Parallel handlers, latency SLO and physical production acceptance remain false.

Authoritative run evidence is
`/private/tmp/oxide-full-resource-linux/run-o1-resource/gates.tsv` and its
`completion.json`, which binds all nine report snapshots to the compiler image.
The receipt retains `hostedRunnerAccepted: false` and `productionAccepted: false`.
Both host and Linux pass all 573 script tests; 83 focused runner/evidence tests,
369 package checks, formatting and diff checks also pass. Host logs use
`/private/tmp/oxide-o1-full-gate-*`. Retained release audit still fails seven
checks for stale source-bound evidence or missing required editor metadata;
artifact regeneration remains blocked pending explicit approval.

This closes the current local full-gate run, not contention reliability,
independent cold bootstrap, trusted provenance, hosted x64, default Rust
removal, ONNX inference stability, production resource/fairness policy or real
deployment. Those remain required before production readiness.

### Opt-In Linux O1 Bootstrap Passes

The native build policy now accepts an explicit Linux-only O1 selector through
the source grant `bootstrap/build-optimization`. An absent grant preserves O2;
unsupported values and Darwin O1 fail before compiler execution. The CLI uses
`--build-optimization O1` to grant a private canonical selector to both the
twenty-stage loop and its report emitter. Native and JavaScript evidence
admission accept only the exact platform-specific flag sequences. Default O2,
the 180-second executor deadline, 170-second child timeout, capture limits and
exact regeneration checks are unchanged.

An isolated offline Linux ARM64 run passed all twenty stages and exported
`/private/tmp/oxide-full-resource-linux/o1-bootstrap-isolated-image`. Compiler,
driver and entry regeneration, both nested-import execution paths and
unsupported-mode rejection passed without invoking the Rust launcher. The
manifest SHA-256 is
`48d8305fe4c22db92170fc78149df7ca3dc6e7e29939d4b231c840f1a53d2bd8`.
Evidence is `/private/tmp/oxide-o1-bootstrap-isolated.json` with empty `.err`.
This is image-backed regeneration, not independent cold bootstrap or physical
resource acceptance. The earlier overlapping O1 run timed out at stage 14;
its evidence remains at `/private/tmp/oxide-o1-bootstrap.{json,err}`. One
isolated pass does not establish deadline reliability under contention.

The exported O1 image passes 198 native process and 98 native evidence cases
across normal and sanitized builds. All 568 script tests, 93 focused Linux
tests and 369 package checks pass; formatting and diff checks pass. Logs use
`/private/tmp/oxide-o1-bootstrap-*`, with final script/package/Linux logs named
`scripts-final.log`, `package-final.log` and `linux-final.log`. An
initial optional-config implementation broke callers with no selector; the
optional source grant restores those callers without changing Config semantics.
Retained release audit fails seven checks because source-bound artifacts are
stale or required editor metadata is missing. Regeneration was blocked by
auto-review and requires explicit approval
to overwrite release artifacts; no current release acceptance is claimed.

Default Rust removal, independent bootstrap/provenance, hosted x64, full native
resource/service gates, ONNX inference stability and deployment remain open.

### Sanitized O1 Entry Workloads Pass

The entry diagnostic now supports a fixed O1 AddressSanitizer/UBSan profile
with recovery disabled. It runs the same exact self-bytecode, self-lowering and
unsupported-mode workloads from verified private image snapshots. Only the
diagnostic profile changes; accepted bootstrap builds remain C11/O2, and no
deadline, executable-size or capture ceiling is raised. No image is exported.

Fresh offline Linux ARM64 passes all three exact workloads with empty stderr
and no signals. The entry C SHA-256 remains
`15baa8155d0e3db715a17b9181871815e2d5627f093544353d90035cdcdf5957`.
The sanitized binary is 6,836,664 bytes and build time is 93.11 seconds; timing
overlapped other verification and is not a controlled performance result.
Initial debug-symbol output was 11,070,576 bytes and was refused before execution
by the unchanged eight-MiB ceiling. Omitting debug symbols enabled the final
diagnostic without increasing limits. Both reports are retained at
`/private/tmp/oxide-entry-sanitized-comparison{,-final}.json` with `.err` companions.

All 563 script tests pass on the unchanged full-suite retry; all 36 focused
Linux ARM64 tests pass, including a real sanitizer-detected bounds violation
that fails diagnostic success. The previous full-suite attempt had multiple
unrelated timeout/status failures with roughly 900-second wall-clock durations;
its cause is not established and its log is retained, not overwritten.
All 369 package checks, retained-release audit, formatting and diff checks pass. Verification logs use
`/private/tmp/oxide-entry-sanitized-*`; full retry is `scripts-retry.log`.

This establishes only selected sanitizer workloads, not full sanitized
bootstrap, process/TCP/resource behavior, hosted x64 or production readiness.
Next is coordinated build-policy evaluation with full regeneration and native
resource/service checks. Full bootstrap deadline acceptance, independent cold
bootstrap, default Rust removal, ONNX inference stability, production resource
and fairness policy, and deployment remain open.

### Exact O1 Entry Workloads Pass

A new trusted-image diagnostic comparison verifies the format-3 image and
copies bounded, digest-matching entry C, bytecode and sources into private
scratch storage. The profiler's optional bounded execution checks require exact
stdout, empty stderr, status zero and no signal/spawn error. A failed workload
stops remaining checks and builds; private snapshots/binaries are cleaned.
Ordinary build-only profiling and accepted C11/O2 bootstrap policy are unchanged.

Fresh offline Linux ARM64 O2 and O1 builds of the retained entry C both pass
exact self-bytecode (838,609 output bytes), exact self-lowering (1,692,435 bytes)
and unsupported-mode rejection (48 bytes). All six checks have empty stderr.
The source SHA-256 remains
`15baa8155d0e3db715a17b9181871815e2d5627f093544353d90035cdcdf5957`.
Diagnostic builds took 129.95 seconds at O2 and 36.75 seconds at O1; these are
not controlled performance measurements because package/script verification
overlapped the run. Selected exact workloads do not establish general runtime
equivalence, sanitizer/resource safety or full bootstrap acceptance.

The first comparison passed both O2 self workloads but its rejection fixture
omitted a required source grant and failed capability admission. The corrected
fixture uses bootstrap's literal source grant; this is not a relaxed rejection
or budget check. Both attempts are retained at
`/private/tmp/oxide-entry-runtime-comparison{,-final}.json` with `.err` companions.

All 557 script tests, 30 focused Linux ARM64 tests and 369 package checks pass,
as do retained-release audit, formatting and diff checks. No new release or
image is exported. Logs use `/private/tmp/oxide-entry-runtime-*`. Next is a
coordinated build-policy evaluation with complete regeneration and native
sanitizer/resource checks. Full bootstrap deadline acceptance, hosted x64,
independent cold bootstrap, default Rust removal, ONNX inference stability,
production resource/fairness policy and deployment remain open. Production
readiness is not established.

### Entry Build Cost Comparison

An opt-in diagnostic-only C11/O1 build profile now supports investigating the
second entry build deadline window while accepted bootstrap flags remain
C11/O2. The profiler permits only O1/O2, preserves child timeout/environment/
capture limits and removes its private binaries; it never admits, executes or
exports them. Defaults and native report/build policy are unchanged.

Offline Linux ARM64 measurements build the same retained entry C digest twice
at O2 (43.73/55.19 seconds) and twice at O1 (19.23/18.84 seconds), all with empty
compiler stdout/stderr. This identifies a promising build-cost experiment,
not semantic equivalence or a production performance claim. Other verification
overlapped portions of the measurements. Details and exact source identity are
in [Linux Native Verification](linux-native-verification.md#entry-build-optimization-diagnostic).
Evidence: `/private/tmp/oxide-entry-build-cost{,-o1}.json`.

All 546 script regressions and 19 focused Linux ARM64 profiler tests pass,
including real CLI compilation, unchanged O2 defaults and arbitrary-flag
rejection. All 369 package checks, retained-release audit, formatting and diff
checks pass; this is not
a new release. Verification logs use `/private/tmp/oxide-entry-profile-*`.

Next is evaluating a coordinated build-policy change with exact regeneration
and native runtime/resource checks, not merely replacing flags to pass a clock.
Current full bootstrap deadline acceptance, hosted x64, independent cold
bootstrap, default Rust removal, ONNX inference stability, production resource
policy/fairness and deployment remain open. Production readiness is not claimed.

### Image Bootstrap Failure Window Narrowed

The verifier now attaches a bounded partial-file diagnostic to native loop
failures before scratch cleanup, preserving the original exception as cause.
It does not read payloads, accept partial stages, export failed images or
increase any deadline/resource ceiling. Inspection failures do not mask the
executor failure. Empty files count as present; directories and symlinks do not.

A fresh offline Linux ARM64 retry from the retained failed gate's seed image
again exceeds the native execution deadline. Both seed files are present, as
are stage outputs 0 through 14. Stage 14 (`lower:entry-again.ooxbc`) has its
build source present but no build file; outputs 15 through 19 are absent.
This narrows investigation to the second entry build window, but neither proves
an exact failing instruction nor identifies the root cause. Concurrent package
checks were running during this diagnostic retry, so no isolated timing claim
is made. The earlier isolated failure remains the separate reproduction.
No image was exported. Diagnostic evidence:
`/private/tmp/oxide-bootstrap-progress-linux.err`.

All 543 script tests pass on macOS; all 13 focused progress/bootstrap rejection
tests pass on macOS and offline Linux ARM64. The deadline fixture verifies the
original error, visible partial-file diagnostics, empty success stdout and no
image export. All 369 package checks, retained-release audit, formatting and
diff checks pass; this is diagnostic
tooling, not a new release or full native gate acceptance. Verification logs
use `/private/tmp/oxide-bootstrap-progress-*`.

Next is reducing the second entry build cost without widening the cumulative
executor deadline, then repeating isolated bootstrap and the full Linux gate.
Hosted x64, independent cold bootstrap, default Rust removal, production resource
policy, ONNX inference stability, fairness/SLO and deployment remain open.
Production readiness is not established.

### Current Full Resource Gate Deadline Failure

The new full offline Linux ARM64 attempt with requested address space 64 MiB
and descriptors 32 passes isolated compiler build/execution/output, all 540
script tests and seed bootstrap, then fails image bootstrap at the native
process executor with `native-error: execution deadline exceeded`. The journal
records `image-bootstrap failed 1`; verifier/process/admission/TCP/selection/
soak/completion stages do not run. No completion receipt is published.

An isolated retry from that newly exported seed image, after package tests
finished, fails with the same diagnostic. Concurrent package verification alone
therefore does not explain the failure; its root cause remains unisolated.
Neither execution deadlines nor resource ceilings were raised. Resource options
are only passed to the later service soaks, which this attempt never reached.
The prior passing full run and standalone constrained soaks remain historical
evidence, not substitutes for this failed current full attempt.

The runner regression now verifies exact normalized arguments for both soaks,
including a successful combined-policy case, with no architecture leakage or
extra arguments. All 540 script tests pass on macOS and in the Linux gate,
including 29 runner tests. All 369 package checks, retained-release audit,
formatting and diff checks pass. Runtime/executor bytes are unchanged; no new
release build is claimed. Evidence:
`/private/tmp/oxide-full-resource-linux/run/gates.tsv`,
`/private/tmp/oxide-full-resource-linux/run/image-bootstrap.err` and
`/private/tmp/oxide-full-resource-linux/image-bootstrap-retry.err`.
Package/script/release logs use `/private/tmp/oxide-full-resource-*`.

Current full image-bootstrap deadline acceptance is open again. Profiling and
reducing the executor/bootstrap work without widening ceilings is next. Hosted
x64, independent cold bootstrap, default Rust removal, production resource
policy, ONNX stability/inference, fairness/SLO and deployment remain open;
physical, hosted and production acceptance are not established.

### Pre-Exec Kernel Limit Readback

The resource probe now reads configured descriptor and Linux address-space
soft/hard limits back after successful enforcement, requiring exact agreement
with the computed never-raise ceiling. Readback errors and either mismatched
value exit 70 before command execution. Unconfigured launches still make no
limit setup/readback calls; defaults and measurement/report schema are unchanged.

All 539 script regressions pass on macOS, including 32 probe tests; all 32
probe tests pass on offline Linux ARM64 without skips. Fault-injected probes
refuse success-returning no-op setters, readback errors and separate soft/hard
mismatches, and prove unconfigured launches unaffected by those faults. Fresh
native soaks under requested address space 64 MiB and descriptors 32 pass:
concurrent 8,320 requests in 39.16 seconds with 20,803,584-byte kernel peak RSS;
queued shutdown 8,320 requests in 71.30 seconds with 19,419,136-byte kernel peak
RSS, all 12 clients closed without response bytes, 799.80 ms drain and
1,002.50 ms child reap. All 65 descriptor samples in each report have maximum
four. Both have empty stderr and matching current probe source SHA-256
`8e3dcf5d86e31548cb8b1b337e6caf373fb74d8f256e287c69587ad381139d7f`.
Both fresh reports validate with seven retained matching gate reports in
`/private/tmp/oxide-limit-readback-completion.json`, with empty stderr.
Verification logs use `/private/tmp/oxide-limit-readback-*`.

This is not a fresh full native gate or release build; earlier full gate
evidence retains its historical probe identity. All 369 package checks,
existing-release audit, formatting and diff checks pass; runtime/executor bytes
are unchanged. Pre-exec readback is
not signed attestation or protection against privileged post-exec changes.
Aggregate resource and physical RSS policy, hosted x64, independent cold
bootstrap, default Rust removal, ONNX stability/inference, fairness/SLO and
deployment remain open. Physical, hosted and production acceptance stay false.

### Address-Space Linux Gate Integration

The full Linux runner now accepts optional `--address-space-mib 64..4096`,
alone or alongside descriptor and expected-architecture options in all six
orders. Canonical values are validated before tools or evidence writes;
duplicates, missing values and malformed/out-of-range values refuse. Both
resource-probed soaks receive matching limits, while architecture remains
preflight-only. Defaults and gate sequence are unchanged; a failed queued soak
is journaled without running completion.

All 537 script regressions pass on macOS; all 28 focused runner tests pass
on macOS and offline Linux ARM64 without skips. These verify forwarding and
sequencing through stubbed stages. The prior real 64 MiB / 32-descriptor soaks
and combined completion receipt remain separate evidence, not a fresh full
run of the updated runner. All 369 package checks, existing-release audit,
formatting, shell syntax and diff checks pass; no fresh release build or changed runtime/executor bytes are
claimed. Logs use `/private/tmp/oxide-address-runner-{scripts,linux,package,release-audit,fmt}.log`.

Production resource policy, hosted x64, independent cold bootstrap, default
Rust removal, ONNX stability/inference, fairness/SLO enforcement and deployment
remain open. Physical, hosted and production acceptance remain false.

### Address-Space-Constrained Native Services

The Linux service diagnostic now accepts opt-in `--address-space-mib=64..4096`
with `--peak-resources`, composing with descriptor limits and workload modes
in any CLI order. Invalid, duplicate/noncanonical and unsupported configuration
refuses before image access. Configured reports record requested limit/policy;
completion validates paired supported metadata and matching limits across
both soaks. Unconfigured reports, receipt version and defaults remain unchanged.

All 533 script regressions pass on macOS; all 82 focused soak/completion tests
pass on macOS and offline Linux ARM64 without skips. The real concurrent soak
under requested address space 64 MiB and 32 descriptors passes 8,320 requests
in 38.90 seconds, with 20,750,336-byte kernel peak RSS and empty stderr. The
queued-shutdown soak passes 8,320 requests in 71.29 seconds, with 19,505,152-byte
kernel peak RSS, all 12 clients closed without response bytes, 800.81 ms drain
and 1,002.64 ms reap. Both have 65 descriptor samples with maximum four and
the same image and current probe identity. Both fresh reports validate with
seven retained matching reports in a version-8 completion receipt. All 369
package checks, existing-release audit, formatting and diff checks pass.
Logs use `/private/tmp/oxide-address-soak-*`; reports are
`/private/tmp/oxide-address-soak-{concurrent,queued,completion}.{json,err}`.

This is not a fresh full native gate or release build; runtime/executor bytes
are unchanged. Virtual address space is not RSS or aggregate-memory enforcement;
requested policy is not exact observed kernel configuration or authenticated
attestation. Full-runner address-space integration, hosted x64, independent
cold bootstrap, default Rust removal, ONNX stability/inference, production
resource policy, fairness/SLO enforcement and deployment remain open.
Physical, hosted and production acceptance remain false.

### Opt-In Linux Address-Space Enforcement

The diagnostic supervisor now supports `--address-space-mib 64..4096` on Linux,
after an optional descriptor limit and before its optional PID channel. Only
the admitted child lowers soft/hard `RLIMIT_AS`; neither lower inherited value
is raised. Noncanonical/out-of-range values, unsupported hosts and incorrect
option order refuse before execution. Kernel inspection/enforcement errors exit
70 without running the command. Default launch behavior and report schema are
unchanged; service-soak, full-gate and production CLI integration remain open.

All 529 script regressions pass on macOS; all 30 probe tests pass on macOS and
offline Linux ARM64 without skips. Linux fixtures prove oversized mapping
refusal and smaller-allocation recovery at 64, 128 and 4096 MiB, preserve an
inherited 32 MiB limit when requesting 64, and inject both kernel setup errors.
macOS tests unsupported-option refusal. A real native compiler launcher
compile-and-run passes with requested address space 512 MiB and descriptors 32,
exact output and empty stderr; recorded kernel peak RSS is 44,949,504 bytes.
Evidence: `/private/tmp/oxide-address-space-real/result.{json,err}`.
Logs use `/private/tmp/oxide-address-space-{focused,linux,scripts,package,release-audit,fmt}.log`.

The current probe source SHA-256 is
`b05b4d521eea580a4ec1ba7f408a487f81ada1beb375511bb92db59e2c77e417`.
The preceding full Linux gate remains historical evidence for its earlier
probe, not a fresh run of this revision. No fresh release build is claimed;
runtime/executor bytes are unchanged. All 369 package checks, existing-release
audit, package formatting and diff checks pass.

Virtual address space is not physical RSS or aggregate descendant memory;
applications must handle allocation failure and privileged processes can raise
hard limits. Physical/production acceptance stays false. Hosted x64, independent
cold bootstrap, default Rust removal, ONNX stability/inference, memory/resource
production policy, fairness/SLO enforcement and deployment remain open.

### Fresh Constrained Linux Gate

A fresh offline Linux ARM64 run with `--expect-arch arm64 --fd-limit 32`
passes all 14 journaled stages: isolated compiler build/execution/output,
all script tests, seed and image bootstraps, verifier build, process/admission,
TCP, native command selection, concurrent soak, queued-shutdown soak and
version-8 completion. The new image manifest SHA-256 is
`e1c0e5fb6c8007b7aa23a67b0d5f9543fefb2d8b56bb32542740cbb7d85da66c`.
Both soaks report the same requested child-only limit 32 and current probe
source identity; each has 65 ordered descriptor samples with maximum four.

Concurrent load passes 8,320 requests in 39.37 seconds with 21,123,072-byte
kernel peak RSS. Queued-shutdown passes 8,320 requests in 71.06 seconds with
21,106,688-byte kernel peak RSS, all 12 queued clients closed without response
bytes, 801.07 ms drain and 1,002.81 ms child reap. All report stderr files are
empty. Evidence: `/private/tmp/oxide-constrained-full-linux/run-fixed/`, including
the exact-report-hash-bound `completion.json` and complete `gates.tsv`.

The first attempt correctly stopped at script tests: two permission-mutation
fixtures assumed a default 0644 starting mode, but the runner's restrictive
umask 077 created 0600 files, making chmod 0600 a possible no-op. These fixtures
now explicitly establish 0644 before mutating to 0600. All 47 focused completion
tests pass under Linux umask 077, all 525 scripts pass on macOS and in the
fresh Linux runner, and all 369 package checks pass. Existing-release audit,
package formatting and diff checks pass. Failed evidence is preserved at
`/private/tmp/oxide-constrained-full-linux/run/`; verification logs use
`/private/tmp/oxide-constrained-full-*`.

This is a fresh reference-seeded native gate, not independent cold bootstrap:
the initial generated C references are retained inputs. No fresh package release
build is claimed. Requested limit policy is not an observed exact kernel limit,
authenticated provenance or a lifetime descriptor peak. Hosted x64, independent
cold bootstrap, default Rust removal, ONNX stability/inference, memory/resource
production policy, fairness/SLO enforcement and deployment remain open;
hosted and production acceptance remain false.

### Constrained Linux Gate Runner

The full Linux runner now accepts optional `--fd-limit 16..1024`, alone or
with `--expect-arch` in either order. It forwards the same limit only to both
resource-probed service soaks; their completion checker validates the paired
policy. Noncanonical, missing, duplicate and out-of-range options refuse
before tool invocation or evidence writes. Default runs remain unconstrained.
The existing gate journal stops immediately on constrained-soak failure.

All 525 script regressions pass on macOS; all 24 focused runner tests pass
on macOS and offline Linux ARM64 without skips. Runner forwarding and failure
sequencing are tested with stubbed gates, not fresh native execution. All 369
package checks, existing-release audit, package formatting, shell syntax and
diff checks pass. Logs use
`/private/tmp/oxide-fd-runner-{focused,linux,scripts,package,release-audit,fmt}.log`.
No fresh full native gate run or release build is claimed; runtime/executor bytes
are unchanged. Real constrained soaks and combined retained completion evidence
are recorded in the previous milestones.

Hosted x64, independent cold bootstrap, default Rust removal, ONNX
stability/inference, memory/resource production policy, fairness/SLO enforcement
and deployment remain open. Production acceptance remains false.

### Descriptor Policy Completion Gate

Linux completion now validates the optional constrained-soak policy as a pair:
both soaks must be unconfigured or report the same integer limit (16..1024)
and child-only, never-raise-inherited-limits policy. Partial/malformed metadata,
unknown policies, mixed configurations and any over-limit ordered sample refuse
completion. Existing unconstrained reports and version-8 receipt shape remain
compatible; exact report hashes bind optional policy fields.

All 521 script regressions pass on macOS, including all 47 completion tests;
the same 47 tests pass on offline Linux ARM64 without skips. The two actual
Linux constrained-soak reports from the previous milestone validate alongside
retained matching image and other gate reports, producing
`/private/tmp/oxide-fd-completion-real.json` with empty stderr. This is combined
retained-evidence validation, not a fresh full gate run. All 369 package checks,
existing-release audit, package formatting and diff checks pass; no fresh release build or changed runtime/executor
bytes are claimed. Verification logs use `/private/tmp/oxide-fd-completion-*`.

Reported launch policy is not exact observed kernel configuration or signed
attestation. Hosted and production acceptance remain false. Hosted x64,
independent cold bootstrap, default Rust removal, ONNX stability/inference,
memory/resource production policy, fairness/SLO enforcement and deployment
remain open.

### Descriptor-Constrained Native Service Soaks

The service diagnostic now accepts opt-in `--fd-limit=16..1024` together with
`--peak-resources`, validates configuration before image access, forwards the
limit to the admitted service child and checks all ordered descriptor samples
against the requested ceiling. Workload modes compose in either flag order;
duplicate/malformed limits and limits without the probe are refused. Configured
reports record the requested limit/policy; unconfigured reports retain their
previous shape and defaults.

All 518 script regressions pass on macOS; all 31 focused soak tests pass on
macOS and offline Linux ARM64 without skips. The real native Linux concurrent
soak under requested limit 32 passes 8,320 requests in 39.42 seconds with
20,353,024-byte kernel peak RSS and empty stderr. All 65 ordered descriptor
samples fit the ceiling, with a sampled maximum of four. The constrained
queued-shutdown soak also passes 8,320 requests in 71.23 seconds with
19,410,944-byte kernel peak RSS, sampled maximum four descriptors, all 12 queued
clients closed without response bytes, child reap in 1,001.89 ms and empty
stderr. Both reports match the same compiler manifest and probe identity.
All 369 package checks, existing-release audit, formatting and diff checks pass.
Logs: `/private/tmp/oxide-fd-soak-{focused,scripts,linux-tests,package,release-audit,fmt}.log`
and `/private/tmp/oxide-fd-soak-{concurrent,queued}.{json,err}`.

The report records a requested launch policy, not an observed exact kernel
limit or authenticated attestation; lower inherited limits remain lower.
Sampled descriptor counts are not a lifetime descriptor peak. Production
launcher/default soak policy is unchanged and physical-resource acceptance
remains false. No fresh full native gate run or release build is claimed;
runtime/executor bytes are unchanged. Hosted x64, independent cold bootstrap,
default Rust removal, ONNX stability/inference, memory/resource policy,
fairness/SLO enforcement and deployment remain open.

### Opt-In Kernel Descriptor Limit

The resource probe now accepts `--fd-limit` with a canonical decimal value
16 through 1024, after its optional timeout and before its optional PID channel.
Only the admitted child lowers its soft/hard `RLIMIT_NOFILE` before exec; neither
inherited limit is raised. Invalid options refuse before execution, and kernel
inspection/enforcement errors exit 70 without running the command. Supervisor
limits, default measurement behavior and the measurement JSON schema are unchanged.

All 515 script regressions pass on macOS, including 26 probe tests; the same
26 probe tests pass on offline Linux ARM64. Compiled fixtures demonstrate
descriptor exhaustion/recovery at limits 16, 32, 64 and 1024, preserve an
inherited limit of 16 when requesting 32, and refuse injected kernel setup errors.
The fresh Linux concurrent soak passes 8,320 requests in 39.22 seconds with
20,598,784-byte lifetime peak RSS and empty stderr. Its rebuilt probe source
SHA-256 is `bd9f03a611107b77cbd4e96db2ab13c5a99e8994410b8d70e4f162bd69b2d359`.
The fresh queued-shutdown soak also passes 8,320 requests in 71.02 seconds,
with 19,156,992-byte lifetime peak RSS, all 12 queued clients closed without
response bytes, child reap in 1,003.21 ms and empty stderr. Both reports match
the same retained compiler image and rebuilt probe source. All 369 package
checks, existing-release audit, package formatting and diff checks pass. Logs:
`/private/tmp/oxide-fd-limit-{scripts,linux,package,release-audit,fmt}.log` and
`/private/tmp/oxide-fd-limit-{concurrent,queued}.{json,err}`.

The opt-in limit is not wired into default soaks or the production launcher.
It limits new descriptor allocation per process, does not close preexisting
handles or aggregate descendant handles, and is not a privileged-process
sandbox. Physical-resource acceptance remains false. No fresh full native gate
run or release build is claimed; runtime/executor bytes are unchanged. Hosted
x64, independent cold bootstrap, default Rust removal, ONNX stability/inference,
memory/resource policy, fairness/SLO enforcement and deployment remain open.

### Declared Image Text Encoding

The host image verifier now rejects malformed UTF-8 in all eight declared text
payloads: shell launcher, generated C, bytecode, four source files and bootstrap
report. It validates encoding after checked reads and digest matching, then
parses the report without replacement decoding. Synthetic tests rehash malformed
payloads and update corresponding bootstrap references, so failure is due to
encoding rather than stale hashes. Valid multibyte text and opaque native
executable bytes remain accepted by the integrity component.

All 511 script tests and all 121 focused image/evidence tests pass on macOS;
the 121 focused tests also pass on offline Linux ARM64 without skips. The
retained real Linux image and all nine completion reports pass revalidation
with empty stderr. All 369 package checks, existing-release audit, package
formatting and diff checks pass. Logs:
`/private/tmp/oxide-image-text-utf8-{focused-final,scripts-final,linux,package,release-audit,fmt}.log`
and `/private/tmp/oxide-image-text-utf8-real.{json,err}`.

No runtime/executor bytes changed, no fresh native gate execution or release
build is claimed. Encoding integrity is not text syntax, executable validity,
signed provenance or immutable execution. Bootstrap-report schema/duplicate
policy, concurrent path races, hosted x64, independent cold bootstrap, default
Rust removal, ONNX stability/inference, physical resource/SLO enforcement and
deployment remain separate open gates.

### Entrypoint Policy On Admitted Metadata

Entrypoint execute bits and declared payload size are now validated against the
metadata snapshot used to admit the checked read. A preceding standalone path
stat can no longer authorize executable permission that has disappeared by
read admission. Policy rejection occurs before payload open; later permission
changes refuse descriptor/snapshot matching. Tests cover both entrypoints,
permission restoration and a change after admission.

All 509 script regressions and all 119 focused image/evidence tests pass on
macOS; the 119 focused tests also pass on offline Linux ARM64 without skips.
Retained real Linux image/completion revalidation passes with empty stderr.
All 369 package checks, existing-release audit, package formatting and diff
checks pass. Logs:
`/private/tmp/oxide-image-admitted-mode-{focused,scripts,linux,package,release-audit,fmt}.log`
and `/private/tmp/oxide-image-admitted-mode-real.{json,err}`.

No runtime/executor bytes changed and no fresh native execution or release
build is claimed. These observations do not lease an executable through launch,
prevent ancestor replacement or authenticate provenance. Duplicate-key policy,
hosted x64, independent cold bootstrap, default Rust removal, ONNX
stability/inference, physical resource/SLO enforcement and deployment remain
open gates.

### Exact Host Image Metadata Inventory

The host verifier now requires exact decoded metadata keys for supported
manifest versions and for every file record. Missing/unknown keys and non-object
shapes are refused, including misleading `productionAccepted` fields,
prototype-named keys and escaped unknown names. Version-1 compiler-only and
version-2 command manifests remain supported; key order remains immaterial.

All 507 script regressions pass on macOS, including 73 focused image tests.
All 117 image/evidence tests pass on offline Linux ARM64 without skips. Copies
of the retained real Linux image refuse extra acceptance metadata at both
manifest and file-record level, then verify after restoring original bytes.
The original image and all nine completion reports pass revalidation with
empty stderr. All 369 package checks, existing-release audit, package formatting
and diff checks pass.
Logs: `/private/tmp/oxide-image-schema-{focused,scripts,linux,negative,package,release-audit,fmt}.log`
and `/private/tmp/oxide-image-schema-real.{json,err}`.

No runtime/executor bytes changed and no fresh release/native gate execution
is claimed. Duplicate JSON keys still collapse before inventory checks, canonical
numeric spelling remains a host/native parity gap, and bootstrap-report schema
handling is unchanged. Signed provenance, concurrent path races, hosted x64,
independent cold bootstrap, default Rust removal, ONNX stability/inference,
physical resource/SLO enforcement and deployment remain open gates.

### Bounded Checked Host Image Verification

The JavaScript image verifier no longer performs unbounded manifest/payload
reads after metadata checks. It shares the checked-file reader with Linux
evidence capture, preserves that module's public reader API, refuses malformed
manifest UTF-8, caps manifest bytes at 2 MiB and the complete declared snapshot
at 8 MiB, and rejects hardlinks/set-ID files and observable read-time mutation.
The aggregate budget is enforced before each payload allocation.

All 504 script regressions pass; all 114 focused image/evidence tests pass on
macOS and offline Linux ARM64 without skips. The initial full-suite run exposed
six copied bootstrap fixtures missing the new reader dependency; those copies
were updated and the complete suite rerun successfully. Retained real Linux
image/evidence revalidation passes with the same manifest digest and empty
stderr after correcting an initially invalid CLI argument. Existing-release
audit, package formatting and diff checks pass, as do all 369 package checks. Logs:
`/private/tmp/oxide-image-checked-reads-{focused,linux,scripts-final,package,release-audit,fmt}.log`
and `/private/tmp/oxide-image-checked-reads-real-final.{json,err}`.

No runtime/executor bytes changed, no fresh release build or native gate
execution is claimed. This is bounded observed-read integrity, not a complete
atomic snapshot, signed provenance, ancestor lease or check/execute protection.
Host JSON duplicate-key handling remains unchanged. Hosted x64, independent
cold bootstrap, default Rust removal, ONNX stability/inference, physical
resource/SLO enforcement and deployment acceptance remain open.

### Archive Destination Alias Containment

The local archiver now resolves the source image and existing output parent
before staging, refusing ancestor-symlink aliases that route an apparently
external destination into the source. Tests cover root/nested destination
aliases, an aliased source ancestor, unchanged source contents on refusal,
and successful publication through an external output alias.

All 500 script regressions and all 66 focused image tests pass on macOS; the
same 66 image tests pass on offline Linux ARM64 without skips. The retained
real Linux image refuses an internal alias before staging, then archives and
restores through an external alias with a byte-identical manifest. Existing
release audit, package formatting and diff checks pass, as do all 369 package
checks. Logs:
`/private/tmp/oxide-archive-containment-{scripts,tests,linux-tests,linux-real,package,release-audit,fmt}.log`.
No runtime/executor bytes changed and no fresh release build or external export
is claimed.

This is a static resolved-path containment check, not protection against
concurrent ancestor replacement, bind-mount aliases or private-stage mutation.
Complete-image CI export still awaits explicit approval. Hosted x64,
independent cold bootstrap, default Rust removal, ONNX stability/inference,
physical resource/SLO enforcement and deployment remain open gates.

### Repeated ONNX Executor Attribution

The readiness diagnostic now uses checked bounded reads and SHA-256 comparisons
before and after every subprocess attempt. Source rewrites, missing files,
symlinks and hardlinks refuse attribution and stop subsequent attempts while
preserving actual exit status, signals and fatal stderr. Format version 3 records
the integrity failure phase and separates executed from unstarted attempts;
a refused start cannot be mistaken for overall success.

All 498 script tests pass on macOS, and all 16 focused readiness diagnostic
tests pass on offline Linux ARM64 without skips. Three real configured SDXL
readiness attempts pass in 41.44, 36.33 and 35.39 seconds, with unchanged executor
bytes, no unstarted attempts and no failed attempts. Existing-release audit,
package formatting and diff checks pass; all 369 package checks pass. Evidence:
`/private/tmp/oxide-onnx-source-identity-real.json` and
`/private/tmp/oxide-onnx-source-identity-{scripts,linux,package,release-audit,fmt}.log`.

This changes diagnostic attribution, not shipped executor/runtime bytes; no new
release build or inference acceptance is claimed. Before/after observations do
not close the check/execute race, pin dependencies/model bytes, or establish an
immutable executable lease. Intermittent ONNX fatal stability, real inference
quality/concurrency/cancellation, hosted x64, independent cold bootstrap,
default Rust removal, physical resource/SLO enforcement and deployment remain
open gates.

### Manifest-Declared Archive Snapshots

The local image archiver no longer asks tar to traverse the live source image.
It copies only the manifest and declared payloads with checked bounded reads,
then reverifies that private tree before packaging. Incidental files/directories
and undeclared symlinks cannot enter the archive; a source rewrite after snapshot
validation does not change packaged bytes. Copy-time mutations refuse publication
and clean staging. Image basenames cannot collide with the staged tar filename.

All 496 script regressions and 369 package checks pass; all 64 focused image
tests pass on offline Linux ARM64. The retained real Linux
image again round-trips through a 5,693,440-byte local archive with matching
payloads, ordinary permission bits and byte-identical manifest. Existing-release
audit, package formatting and diff checks pass. Logs:
`/private/tmp/oxide-image-snapshot-{scripts,linux-tests,linux-cli,linux-extract,linux-verify,package,release-audit,fmt}.log`.
The final separate staging layout also passes real archive/restore verification
in `/private/tmp/oxide-image-snapshot-linux-{cli,extract,verify}-final.log`.
No runtime/executor bytes changed, no fresh native gate execution or release
build is claimed, and no external export occurred.

CI full-image upload remains unchanged and pending explicit approval. Private
staging is not authenticated or immutable against another same-user process;
ancestor/path races, signed provenance and crash durability remain open. Hosted
x64, independent cold bootstrap, default Rust removal, ONNX stability/inference,
resource/SLO enforcement and deployment acceptance remain separate gates.

### Local Complete-Image Archive Validation

Added a local-only archive helper for verified compiler images. It retains full
payloads and Unix modes in tar, stages before publication, refuses existing or
image-contained destinations, preserves a destination created during packaging,
and cleans failed stages without publishing partial output. Synthetic fixtures
cover round trips after normalizing the outer archive mode, invalid images,
existing files/dangling symlinks, tar failure/interruption and publication races.

All 493 script tests pass on macOS; all 61 focused image tests pass on offline
Linux ARM64, including six archive regressions. A retained real Linux image
archives to 5,693,440 bytes and restores with full image verification and the
original byte-identical manifest. All 369 package checks, existing-release audit,
formatting and diff checks pass;
no runtime/executor bytes changed and no new release build is claimed. Logs:
`/private/tmp/oxide-image-archive-{scripts,linux-tests,linux-cli,linux-extract,linux-verify,package,release-audit,fmt}.log`.

The proposed CI archive upload was blocked by auto-review because exporting
compiler sources/binaries to GitHub Actions artifacts needs explicit user
approval. No workflow upload change was applied and no external export occurred.
Local packaging is complete; CI integration is pending that approval. Archive
signatures, image mutation/path races and crash durability are not established.
Hosted x64, cold bootstrap, default Rust removal, ONNX stability/inference,
physical resource/SLO enforcement and deployment gates remain open.

### Single-Frame APNG Publication Refused

The Python publisher now requires Pillow's detected MIME type to be `image/png`
before replacing the destination. A valid one-frame APNG can report one frame
and `is_animated == False`; it previously passed the publisher's frame-count
test despite being refused by the Rust host. It now fails before replacement,
preserves an existing output, removes staging files and never emits `finished`.
No new dependency, runtime limit or retry is introduced.

All 27 required executor tests pass without skips on macOS and offline Linux
ARM64, including three new APNG regressions. All seven host PNG tests, 487 script
regressions and package formatting pass. Logs:
`/private/tmp/oxide-apng-publisher-{python,linux-python,host-png,scripts,fmt}.log`.
The shipped executor changed, so a fresh full release was built and verified:
model readiness, zero-warning security audit, 173-source build, all 369 package
checks, exact compiler/package bytecode reproduction, 173-source benchmarks,
LSP output and installed-launcher reproduction/host ABI pass. The bundled
executor is byte-identical to the source and passes the same 27 tests.
The initial final audit refused the old HTTP load report's stale source digest;
a fresh six-request compiled HTTP load check passes with zero failures, and the
final release audit passes. Model hydration was skipped for that HTTP check;
the owned server was terminated and reaped. Its stderr retains ordinary request
and startup diagnostics, not an empty-stderr claim. Evidence:
`/private/tmp/oxide-apng-publisher-release.log`,
`/private/tmp/oxide-apng-publisher-installed-python.log`,
`/private/tmp/oxide-apng-publisher-load.{log,err}` and
`/private/tmp/oxide-apng-publisher-release-audit{,-final}.log`.

This closes the valid one-frame APNG publication mismatch, not all PNG parser
policy differences, ONNX fatal stability or repeated/concurrent inference
acceptance. Hosted x64, independent cold bootstrap, Rust default removal,
resource/SLO enforcement, provenance, security/staging and deployment stay open.

### Raw Latency Samples Required At Completion

The native completion gate now requires raw durations and tail summaries for
both measured soaks. Every category's 2,080 durations must be finite and
nonnegative, and the existing checker recomputes displayed percentiles and tail
counts. Previously, completion accepted otherwise-valid summary-only reports;
they now refuse publication. Published receipts advance to version 8, with
semantic validation version 7. General historical diagnostic summaries remain
readable outside completion.

All 487 script regressions and 369 package checks pass without failures;
existing-release audit, package formatting and diff checks pass. No runtime or
executor bytes changed, so no new release build or installation is claimed.
All 44 focused evidence tests pass on macOS and offline Linux ARM64, including
summary-only refusal and missing/short/extra/invalid samples or mismatched
percentiles/tails in each of the four categories of both soaks. Both real CLI
layouts accept retained complete evidence and refuse stripped raw samples in
either soak with empty stdout. The version-8 receipts differ from the original
fresh Linux receipt only in format version; all nine report hashes and false
hosted/production acceptance fields are preserved. This is revalidation, not
another full native run or release build. Logs:
`/private/tmp/oxide-latency-required-{tests,linux-tests,linux-cli,scripts,package,release-audit,fmt}.log`.

Raw observations and recomputed summaries are not authenticated provenance,
parallel-handler acceptance or a production latency SLO. Hosted x64, independent
cold bootstrap, default Rust removal, ONNX inference/stability, resource/SLO
enforcement, security/staging and real deployment gates remain open.

### Evidence Reader Mutation Refusals

Completion evidence reads now compare nanosecond modification/change timestamps
and the same complete file identity/metadata set at preflight, open, post-read
descriptor inspection and final pathname inspection. Same-inode same-size
rewrites before open and metadata changes after descriptor inspection no longer
slip through those checks. Invalid byte limits are refused before filesystem
access; descriptors close on mutation failures.

All 42 focused evidence tests pass on macOS and offline Linux ARM64, including
four injected one-nanosecond discrepancies and fourteen real-filesystem mutation
fixtures. All 485 script regressions pass without skips, all 369 package checks
pass, and existing-release audit, package formatting and diff checks pass.
The prior fresh full Linux ARM64 run's nine reports
revalidate with the hardened reader and unchanged version-7 report fingerprints.
This is retained-report revalidation, not another full native run or release
build. Logs: `/private/tmp/oxide-evidence-snapshot-{scripts,linux,package,release-audit,fmt}.log`.

These metadata checks do not provide an immutable snapshot or producer
authentication. Filesystem timestamp precision, unobserved adversarial changes,
ancestor/path races and mutations after inspection remain limitations. Hosted
x64, independent cold bootstrap, default Rust removal, ONNX inference/stability,
physical resource/SLO enforcement, provenance and deployment gates remain open.

### Fresh Full Linux ARM64 Run With A Gate Journal

The Linux runner now retains `gates.tsv`: fourteen fixed stages record started
and passed/zero or failed/original exit code. A failed command stops later gates
and suppresses the success banner. Compiler build/execution/exact output,
script tests, both bootstrap/export stages, verifier construction,
process/admission/TCP/selection, both soaks and completion are journaled.
Twenty focused orchestration/refusal tests pass on macOS and offline Linux
ARM64. The new early-failure, completion-refusal and successful-flow fixtures
mock the compiler probe and gate tools; an initial macOS fixture hit the
Linux-specific compiler environment before reaching its intended mocked gate,
and was corrected without changing the real Linux compiler check.

The fresh full offline Linux ARM64 runner passes all fourteen journaled stages
and emits a version-7 nine-report completion receipt. Cold-reference and
image-backed bootstrap/export, trusted verifier build, optimized/sanitized
process/admission/TCP, selected launcher/site/cancellation and both measured
soaks execute in one new run; this is no longer partial report revalidation.
The new compiler image manifest fingerprint is
`ae8857a5ab9dff8e2b1f58e955197037137c3ea6adfcf5bcd511d9da01324def`.
Both soaks pass 8,320 requests, at 39.41 and 71.27 seconds, with lifetime peak RSS
of 21,127,168 and 20,295,680 bytes. Queued shutdown closes twelve clients with
no response bytes and reaps the service at about 1,003 ms. All required report
stderr files are empty. The receipt keeps hosted/production acceptance false.

All 463 script tests pass on macOS and in the runner's Linux script stage;
the final focused journal fixtures also pass separately on Linux. All 369
package checks, existing-release audit, package formatting, shell syntax and
diff checks pass. No runtime/executor bytes changed, so no new package release
build or installation refresh is claimed. Evidence:
`/private/tmp/oxide-native-journal-{tests,linux-tests,scripts,package,release-audit,fmt}.log`,
`/private/tmp/oxide-native-journal-linux.log` and
`/private/tmp/oxide-native-journal-linux-evidence/run/` (journal, reports and receipt).

The journal is diagnostic, not authenticated or crash-durable; interruption can
leave a started entry without a terminal row. Fixed budgets were not increased.
This closes fresh full local ARM64 verification for the current native gates,
not independent cold compiler bootstrap, hosted x64, default Rust removal,
ONNX stability/inference acceptance, physical-resource/SLO enforcement,
check/exec races, provenance, security/staging or production readiness.

### Concurrent And Queued Soaks Bound To The Native Image

Service-soak reports now record the compiler image manifest SHA-256 before
fixture compilation/execution. Completion requires both concurrent and
queued-shutdown digests to match the accepted image in addition to their
existing workload/source/probe fingerprints. Missing/malformed/mismatched
digests, including the same wrong digest on both otherwise-matching soaks,
cannot produce a receipt. Published receipts advance to version 7 (internal
semantic validation version 6); exact report-byte hashes remain required.

All 48 focused soak/evidence tests pass on macOS and offline Linux ARM64, and
all 460 script tests pass without skips. All 369 package checks, release audit,
package formatting and diff checks pass. Fresh offline Linux ARM64 concurrent and queued-shutdown soaks
each pass 8,320 requests, with elapsed times of 39.23 and 71.37 seconds and
kernel peak RSS of 20,987,904 and 21,065,728 bytes. Both report manifest
`b19d698d3c59fd7824f574690e3f96d1fd2006455e0651b87a7cccf6ab08e277`.
Queued shutdown closes all twelve connected clients with no response bytes and
reaps the service at about 1,001 ms. Both reports have empty stderr and preserve
false physical-resource/latency-SLO acceptance claims.

Runner and CI CLI layouts reject retained unbound soaks and injected mixed-image
copies with empty stdout; both emit version-7 receipts for the two fresh soaks
plus seven retained gates. This is partial fresh execution and revalidation,
not a fresh nine-gate run or hosted acceptance. Evidence:
`/private/tmp/oxide-soak-image-binding-{tests,linux-tests,scripts,package,release-audit,fmt}.log`,
`/private/tmp/oxide-soak-image-binding-run/` and
`/private/tmp/oxide-soak-image-binding-revalidation.json` with matching `.err`.
No executor/host bytes changed; no new full package release or installation
refresh is claimed. Image digests are not signatures, immutable executable
leases or check/exec race protection. Hosted x64/fresh full native execution,
Rust removal, ONNX stability, resource/SLO, provenance, security/staging and
production gates remain open.

### Native Process And Selection Image-Bound Evidence

Native process, admission and repository launcher-selection producers now record
the compiler image manifest SHA-256. Completion requires each digest to match
the verified image; selection also records platform/architecture and must match
the Linux platform report. Bootstrap-host process diagnostics record a null
digest and cannot satisfy this native-image gate. Published receipts advance
to version 6 (internal semantic validation version 5), retaining exact report
byte fingerprints and false hosted/production acceptance fields.

All 19 focused evidence tests pass on macOS and offline Linux ARM64. Missing,
malformed and mismatched digests and cross-platform selection are refused.
All 459 script tests pass without skips, as do all 369 package checks, release
audit, package formatting and diff checks. Fresh offline Linux ARM64 native runs
pass 64 optimized/sanitized
process cases, 60 optimized/sanitized admission checks and selected native
commands/static-site/cancellation checks, all reporting manifest
`b19d698d3c59fd7824f574690e3f96d1fd2006455e0651b87a7cccf6ab08e277`.
Their stderr files are empty. Both runner and CI CLI layouts reject the older
unbound reports and injected mixed-image reports with empty stdout. Both accept
the fresh three reports with six retained gates and emit version-6 receipts.
This is partial fresh execution plus revalidation, not a fresh nine-gate run.

Evidence: `/private/tmp/oxide-native-image-binding-{tests,linux-tests,scripts,package,release-audit,fmt}.log`,
`/private/tmp/oxide-native-image-binding-run/` and
`/private/tmp/oxide-native-image-binding-revalidation.json` with matching `.err`.
The initial scratch harness expected a digest refusal but encountered the
missing selection-platform refusal first; its diagnostic is retained in
`/private/tmp/oxide-native-image-binding-revalidation-initial.err` and the
corrected harness passes. No executor/host bytes changed and no fresh full
package release is claimed. Fingerprints do not authenticate producers, pin
immutable executables or close check/exec races. Hosted x64/fresh full native
execution, default Rust removal, ONNX stability, resource/SLO, provenance,
security/staging and production acceptance remain open.

### Bounded Head/Tail ONNX Fault Diagnostics

The repeated-readiness diagnostic now emits format version 2 with explicit
`stderrRetention: "utf8-head-tail"`. It preserves short stderr and retains both
startup context and late diagnostics from long observed stderr, separated by a
middle-omission marker. UTF-8 normalization precedes the 16 KiB retained-text
budget: invalid input cannot inflate retained text beyond the byte limit.
Status, signal, capture errors and prior failed attempts retain their existing
failure semantics. This affects the separate diagnostic, not runtime capture.

All 14 focused tests pass on macOS and offline Linux ARM64, including an actual
noisy failed child, late fatal-trace fixtures, malformed UTF-8, multibyte text,
short-output preservation, timeout and capture-overflow refusal. All 457 script
tests pass without skips. All 369 package checks, release audit, package
formatting and diff checks pass.
Three real local SDXL readiness attempts pass with zero failures (39.33, 35.99
and 35.38 seconds); none generates an image. The report retains explicit false
inference/production acceptance fields. The intermittent abort did not recur;
it is not resolved or proven absent by this sample.

Evidence: `/private/tmp/oxide-onnx-trace-retention-{tests,linux-tests,scripts,package,release-audit,fmt}.log`
and `/private/tmp/oxide-onnx-trace-retention-readiness.json` with matching `.err`.
No executor or host bytes changed, so no release rebuild or installation refresh
was required. No fresh full release or hosted x64 acceptance is claimed. Capture
still has a 64 KiB limit and cannot retain bytes never observed; head/tail
retention is not complete traceback capture, descendant containment, dependency
pinning, model provenance or absolute deadline enforcement. ONNX stability,
inference acceptance, Rust removal and the remaining production gates stay open.

### PNG Checksum Regressions And Full Host Suite

Two additional host decoder tests isolate zlib Adler-32 integrity from PNG chunk
CRC integrity. A healthy stream split across two IDAT chunks is accepted; a
damaged zlib trailer split across newly CRC-valid chunks is refused. A corrupt
IEND checksum and all twelve terminal-chunk truncations are refused, followed
by successful decoding of the healthy fixture. All seven focused PNG decoder
tests pass.

The full locked Rust suite passes: 501 library/runtime tests and 67 CLI tests,
with no failures. Two existing compiler cost-profile diagnostics remain ignored:
`compiler_combined_execution_cost_profile` uses an expanded diagnostic budget,
and `compiler_self_execution_cost_profile` requires a freshly verified compiler
artifact. Neither is a release-acceptance test; this is not a no-skip claim.
All 369 package checks, release audit and package formatting pass. This milestone changes tests and
documentation only, so the previous release-host build and installed runtime
remain unchanged. No new full release, benchmark, Linux/hosted execution or real
inference run is claimed.

Evidence: `/private/tmp/oxide-png-checksums-{focused,rust,package,release-audit,fmt}.log`.
The prior milestone's remaining production gates still apply, including ONNX
fatal-signal stability, general media validation, Rust removal and deployment
acceptance. Passing checksum regressions does not close those gates.

### Independent Host Validation Of ONNX PNG Output

Both synchronous and queued ONNX execution now validate output in the Rust host
before accepting success. A replacement executor's zero exit and finished
progress are insufficient: the bounded output bytes must decode as a
non-animated 512x512 8-bit RGB/RGBA PNG. The `png` decoder checks checksums,
fully decodes pixels and consumes through IEND; trailing bytes are refused.
The same validated bytes are used for response encoding, without rereading.
Existing regular-file checks, 12 MiB input bound and failure cleanup remain.
Decoder allocations have an 8 MiB library budget and a 1 MiB pixel buffer cap;
these are not total process resource enforcement. Text/ICC metadata decompression
is skipped, with chunk checksums still checked.

All 33 focused ONNX tests pass, covering independent Pillow output, RGB/RGBA,
dimensions/depth/mode/animation, truncation, header and late ancillary CRC errors,
CRC-valid invalid compressed pixels, trailing data and zero-exit invalid-output
supervision. All 33 focused job tests, 67 CLI tests, 453 script tests, 24 Python
executor tests without skips and 369 package checks pass. The locked release-host
build, ONNX-enabled doctor, installation refresh, isolated installed-package
verification and release audit pass. The prior source-matching package release
was audited with the refreshed host; this turn did not rerun the full release
workflow, benchmarks, Linux Rust-host build or real model inference.

Evidence: `/private/tmp/oxide-host-png-{check,tests,cli-tests,job-tests,build,scripts,python,package,doctor,install,verify-install,release-audit,fmt}.log`.
This closes the ONNX replacement-executor output decoder gate, not general
provider/upload media validation. Intermittent ONNX fatal signals, inference
quality/concurrency acceptance, Rust removal, fresh full/hosted x64 native
verification, provenance, resource enforcement, latency/security/staging and
production gates remain open. Filesystem open races and crash durability are
unchanged. See `docs/onnx-image-backend.md` for the host validation contract.

### Required ONNX Executor Tests Without Skips

The server-platform workflow now configures Python 3.12 on both matrix platforms,
installs the pinned Pillow 12.3.0 test decoder and uses
`scripts/check_onnx_executor_tests.py` rather than plain unittest discovery.
The gate refuses failed/error results, any skipped test and an empty suite.
Dependency-free discovery remains available locally but cannot satisfy this gate
when the seven real-PNG tests are skipped. No model packages or weights are needed.

Five gate regression tests cover success, failure/error, skip despite unittest's
nominal success, empty discovery and a real isolated CLI without site packages
that fails on missing Pillow. All 24 executor tests run without skips on macOS
and offline Linux ARM64. Linux uses a published pinned CPython 3.11 ARM64 wheel
extracted in a disposable network-disabled container; this is not the configured
hosted Python 3.12 job. Workflow YAML parses and setup/install/gate ordering is
checked for the shared Ubuntu/macOS matrix. Hosted CI acceptance remains open.
All 453 script tests and 369 package checks pass, as do ONNX-enabled doctor,
current release audit, package formatting and diff checks. The five gate tests
pass on both macOS and offline Linux ARM64. The prior freshly regenerated release
remains valid; this test/workflow-only change does not require regenerating it.

Evidence: `/private/tmp/oxide-onnx-ci-gate-{tests,linux-tests,executor,linux-executor,workflow,scripts,package,doctor,release-audit,fmt,wheel-download,wheel-sha256}.log`.
The pin is test-only, not a runtime dependency lock or signed provenance proof.
No executor/runtime bytes changed, so a new build or installation refresh is not
required. Rust-host media validation, ONNX stability, inference quality,
Rust removal, fresh full/hosted x64 native verification, resource enforcement,
latency/security/staging and production gates remain open.

### Verified ONNX PNG Publication

The shipped Python executor now validates staged output before replacement.
It reads at most 12 MiB plus one byte, rejects empty/oversized output, restricts
decoding to PNG, requires a single 512x512 RGB/RGBA image, checks file integrity
and reopens the same bytes for full pixel decoding. Invalid output is removed
without replacing the destination or emitting finished progress. Pillow is an
existing executor dependency; no new runtime dependency was introduced.

All 24 Python tests pass in the configured virtual environment. Seven real-PNG
tests cover RGB/RGBA publication, invalid/truncated/oversized files, dimensions,
mode/animation, CRC corruption, CRC-valid broken compressed pixels, destination
preservation, scratch cleanup and no finished progress on invalid pipeline output.
System Python passes the other 17 tests and explicitly skips these seven when
Pillow is unavailable. All 453 script tests, 369 package checks, ONNX-enabled
doctor and refreshed installed-package verification pass.

Changing executor bytes correctly invalidated the older release fingerprint,
benchmark/load/security/editor reports; initial audit records five refusals in
`/private/tmp/oxide-png-publication-release-audit.log`. The full release workflow
then passed against the new fingerprint: readiness, zero-warning security,
173-source build, 369 package checks, exact compiler/package regeneration,
173-source benchmarks and isolated installed self-reproduction/host ABI.
Final audit passes, including source-matching reports and bundled runtime support.
Evidence: `/private/tmp/oxide-png-publication-release-audit-final.log`.
Package formatting and diff checks pass. The initial refusal remains retained;
the regenerated local release is not production acceptance.
The separate fresh compiled-host load check passes six requests with zero
failures for `/health` and `/jobs/summary`. Model hydration was skipped and the
owned server terminated by SIGTERM; this does not exercise image inference.
Evidence: `/private/tmp/oxide-png-publication-load.log` and matching `.err`.
Evidence: `/private/tmp/oxide-png-publication-{python,system-python,scripts,package,doctor,install,verify-install,release,release-audit,fmt}.log`.

This hardens only the shipped Python publisher. Decoder validation in the Rust
host for replacement executors/media inputs, ONNX fatal-signal stability,
inference quality/concurrency, fresh full/hosted x64 native verification, Rust
removal, resource enforcement, latency/security/staging and production gates
remain open. Publication verification does not establish production readiness.

### Exact Evidence Snapshot Receipts

Published Linux completion receipts now use format version 5 and retain SHA-256
fingerprints for all nine raw JSON report snapshots. The same byte buffers are
validated and hashed, avoiding a second path read or JSON reserialization.
Publication rejects incomplete/extra sets, non-buffer/empty/oversized snapshots,
invalid UTF-8/JSON and failed gates. Existing version-4 semantic gate and probe
identity checks remain required; no acceptance flags are upgraded.

Focused tests cover all nine hashes, formatting-only changes, snapshot refusal,
failed gate refusal, input preservation and identical runner/CI receipts.
Offline Linux CLI checks on copies of retained reports pass in both layouts,
verify every hash against file bytes, detect formatting-only changes and refuse
a failed gate with empty stdout. The checks reuse existing reports and compiler
image, restore executable modes on scratch copies and explicitly record
`revalidationOnly: true` and `newGateRuns: false`; they are not a fresh runner.
Original evidence remains untouched.
All 45 focused tests pass on macOS and offline Linux ARM64, alongside all 453
macOS script tests and all 369 package checks. ONNX-enabled doctor, existing
release audit, package formatting and diff checks pass. No Rust runtime change,
rebuild or installation refresh was needed for this evidence-only milestone.

Evidence: `/private/tmp/oxide-receipt-bytes-{tests,linux-tests,scripts,package,doctor,release-audit,fmt}.log`
and `/private/tmp/oxide-receipt-bytes-layout-results.json` with empty `.err`.
Hashes allow comparison against a retained receipt but do not authenticate the
producer, freeze files or provide signatures. ONNX stability, fresh full/hosted
x64 verification, Rust removal, resource enforcement, latency/security/staging
and production acceptance remain open.

### Native Resource Probe Provenance

Lifetime-measured service soaks now compile a private source snapshot and record
its SHA-256, the resulting probe binary SHA-256, compiler path and exact build
flags. Version-4 Linux completion requires valid identities and the same probe
source in both soaks, and retains shared source plus individual binary hashes.
Missing identities, malformed hashes, unknown fields, changed compiler/flags and
mixed probe sources fail closed. Historical receipts without identities cannot
be reissued as current completions. Binary hashes need not match across builds.

All 42 focused tests pass on macOS and offline Linux ARM64, and all 450 macOS
script tests pass. Fresh concurrent and queued-shutdown Linux ARM64 soaks each
complete 8,320 requests; lifetime peaks are 20,885,504 and 19,623,936 bytes, with
empty stderr. Both identify current probe source
`ff0463942ba4c8fbd4b843de2f1f75ed2a05a8130413c7ef34729a65dbf7830d`
and binary `d6f946e4e63c24ebe8c245533177f14362597bcd185873abc605d9b090fd34e3`.
Version-4 revalidation passes using these two fresh reports and the seven prior
runner gate reports; this is not a fresh complete nine-gate run. The wrapper
explicitly records `revalidationOnly` and lists inherited reports.
All 369 package checks, ONNX-enabled doctor, existing-release audit, package
formatting and diff checks pass. No Rust rebuild or installation refresh was
needed for these standalone verification-script changes.

Evidence: `/private/tmp/oxide-probe-identity-{tests,linux-tests,scripts,package,doctor,release-audit,fmt}.log`,
`/private/tmp/oxide-probe-identity-{concurrent,shutdown,revalidation}.json` and
matching empty `.err` files. Hash consistency does not authenticate toolchains,
measurement truth or hosted provenance. ONNX stability, full fresh/hosted x64
verification, Rust removal, resource enforcement, latency/security/staging and
production gates remain open.

### Repeated ONNX Readiness Diagnostic

`scripts/onnx-readiness-repeat.mjs` performs bounded repeated `--check` attempts
with explicit absolute interpreter/executor/model paths and Python fault traces.
It accepts 1 through 10 attempts, uses a 120-second direct-child timeout and
64 KiB capture bound, retains up to 16 KiB observed stderr per attempt and emits
one JSON report. Every attempted result remains visible; any failure makes the
CLI nonzero even when later attempts pass. Reports record executor SHA-256,
elapsed time, status/signal and timeout/capture errors, with inference and
production acceptance false.

All ten diagnostic tests pass on macOS and offline Linux ARM64. Coverage
includes an abort between successes, timeout/capture/spawn errors even with a
nominal zero status, bounded diagnostics, input/CLI refusal and an actual stalled
child killed with SIGKILL plus a real output-overflow child. All 449 macOS script
tests pass.

Five sequential local SDXL readiness attempts completed with exit 0, no signals,
timeouts or capture errors, taking 41.417, 40.481, 48.148, 35.908 and 35.222 seconds.
Optimum duplicate-distribution and non-scalar-timestep warnings remain. The
known abort did not recur; five passing loads do not resolve its earlier failures
or establish generation/concurrency stability. Other package/doctor checks ran
on the same host during the diagnostic; this is not an isolated benchmark.
All 369 package checks, ONNX-enabled doctor, release audit, package formatting
and diff checks pass. Existing installed-host integrity remains valid; no Rust
rebuild or installation refresh was needed for this standalone diagnostic.

Evidence: `/private/tmp/oxide-onnx-repeat-{tests,linux-tests,scripts,package,doctor,release-audit,fmt}.log`
and `/private/tmp/oxide-onnx-repeat-model.json` with matching `.err`.
This diagnostic does not authenticate sources, pin model/dependency/environment
state, supervise escaped descendants or exercise real image generation. No Rust
host change or installation refresh is needed. Repeated readiness alone does not
close model stability, inference/quality, Rust removal, resource/provenance/
latency, hosted x64, security/staging or production gates.

### ONNX Python Fatal-Signal Trace Capture

Readiness, synchronous generation and queued generation now share
`onnx_python_command`, which adds `-X faulthandler` before executor arguments.
Fatal Python tracebacks enter the existing bounded stderr capture; exit/signal
classification, timeout and cleanup policy are unchanged. A real `os.abort()`
fixture disables core dumps, requires SIGABRT status and a Python traceback,
checks the bounded diagnostic message and verifies a subsequent healthy command.
All 28 ONNX library tests pass. This does not suppress the known model abort.

All 67 CLI tests, 439 script tests, release host build, 369 package checks,
ONNX-enabled doctor, package formatting and diff checks pass. Installation was
refreshed; launcher artifact execution, exact compiler self-reproduction and
host ABI verification pass outside the checkout, as does release audit. The
real model-load doctor run did not reproduce the mutex abort; its successful
exit is not model-stability acceptance. The existing unused `BufRead` warning
remains unchanged.

Evidence: `/private/tmp/oxide-onnx-fault-trace-{tests,cli-tests,scripts,build,package,doctor,install,verify-install,release-audit,fmt}.log`.
The real abort test is a controlled Python fixture, not reproduction or diagnosis
of the native ONNX mutex failure. Tracebacks may be truncated, and complete
native stacks are not guaranteed. No real inference, fresh full release pipeline,
native full runner, hosted x64 or production acceptance is implied. Model
stability/acceptance, Rust removal, resources, provenance, latency and broader
production gates remain open.

### Unique Progress Snapshot And Stream Fields

The job-record unique-object decoder is now shared as `UniqueJsonObject` by
progress snapshot and stdout parsing. Both channels reject duplicate decoded
top-level keys, including repeated identical values, escaped aliases and unknown
fields. File snapshots fail the job; stdout lines remain advisory and invalid
updates are ignored. Missing snapshot defaults, clamping and nested metadata
semantics remain unchanged. Job duplicate diagnostics now say
`duplicate top-level field` rather than `duplicate job field`.

All 16 progress tests, 33 job tests, 27 ONNX library tests and 67 CLI tests pass.
New coverage verifies duplicate rejection and recovery on both channels. The
queued-supervisor fixture now has nine cases, including an executor that
publishes duplicate progress and must be reaped, cleaned up and persisted as a
failed job. No production injection option was added.

All 439 script tests, release host build, 369 package checks, package formatting
and diff checks pass. Installation was refreshed; launcher artifact execution,
exact compiler self-reproduction and host ABI verification pass outside the
checkout. Release audit confirms active-host and installed-artifact integrity.
These checks do not override the ONNX readiness failure recorded below.

The first ONNX-enabled doctor run failed during model loading with SIGABRT and
`recursive_mutex lock failed: Invalid argument`. The original diagnostic is
preserved in `oxide-progress-unique-doctor.log`; a separate retry does not erase
or resolve this stability failure. This reproduces the known model-runtime
abort at readiness checking, not an image-generation acceptance result.
The separate retry passes ONNX-enabled doctor; that is evidence of intermittent
behavior, not a fix or a green model-stability gate.

Evidence: `/private/tmp/oxide-progress-unique-{tests,job-tests,onnx-tests,cli-tests,scripts,build,package,doctor,doctor-retry,install,verify-install,release-audit,fmt}.log`.
Nested duplicates still use ordinary JSON semantics. This is metadata
consistency, not authenticated progress, image validation, real ONNX inference,
full release execution, native full-runner or hosted x64 acceptance. Model
stability/acceptance, Rust removal, physical resources, provenance, latency and
broader production gates remain open.

### Regular Progress Snapshot Admission

Queued ONNX progress reads now inspect the path with `symlink_metadata`, reject
non-regular entries before opening, and check the opened descriptor again before
the existing 4096-byte bound. Only `NotFound` means no snapshot; dangling links
and other metadata errors no longer disappear behind `Path::exists`. This closes
the pre-existing-FIFO opening hang without changing progress JSON semantics.

Four focused progress-file tests cover directory/socket/FIFO/link/dangling-link
rejection, malformed ancestors, absent paths, byte/JSON bounds and regular-file
recovery. Artifact cleanup removes a rejected progress link without deleting its
target. The queued-supervisor fixture now has eight subprocess cases, including
a real FIFO publisher that must fail promptly, reap its executor, remove image
and progress artifacts and persist failed-job state. All 27 ONNX library tests
and 67 CLI tests pass. The first fixture attempt exceeded macOS's Unix-socket
path limit; the owned fixture uses a shorter directory/socket name.

All 439 script tests, release host build, 369 package checks, ONNX-enabled doctor,
package formatting and diff checks pass. The package-local installation was
refreshed; launcher artifact execution, exact compiler self-reproduction and
host ABI verification pass outside the checkout. Release audit confirms active
host and installed artifact integrity. The existing unused `BufRead` warning
remains; unrelated formatting/refactors were not applied.

Evidence: `/private/tmp/oxide-progress-regular-{tests,onnx-tests,cli-tests,scripts,build,package,doctor,install,verify-install,release-audit,fmt}.log`.
Metadata admission does not close inspection/open replacement races, hostile
ancestor changes or arbitrary filesystem read stalls. No new PNG validation,
real ONNX inference, full release pipeline, broad host suite, native full runner
or hosted x64 acceptance is implied. Model stability/acceptance, Rust removal,
resource/provenance/latency and broader production gates remain open.

### Probe Startup Cancellation And Real Broken-Pipe Coverage

Test-only wrappers now exercise two startup boundaries with actual signals:
after pipe creation before fork, and after group creation before admission.
SIGINT and SIGTERM each run 25 repetitions at both boundaries. Tests require
status 130/143, no command output, consistent child exit/signal accounting and
no timeout. A separate wrapper kills the waiting child, observes it without
reaping, then performs a real pipe write with no live reader. It requires exit
70 rather than supervisor SIGPIPE death, a startup-publication diagnostic,
no command output and no measurement. Pipe closure is bounded by test timeouts.

All 22 focused probe tests pass on macOS and offline Linux ARM64; all 439 macOS
script tests pass, including the 1000-iteration fast-leader/background-worker
stress check. All 369 package checks, ONNX-enabled doctor, release audit,
package formatting and diff checks pass. Evidence:
`/private/tmp/oxide-probe-startup-cancel-{tests,linux-tests,scripts,package,doctor,release-audit,fmt}.log`.

Production code is unchanged this milestone and no installation refresh is
needed. These deterministic boundaries do not exhaust every signal interleaving
or prove escaped-group containment. No fresh native measurements, full release
pipeline, broad Rust host suite, hosted x64 workflow or real ONNX inference is
implied. Darwin cleanup ambiguity and the documented ONNX, Rust-removal,
provenance, latency, security/staging and production gates remain open.

### Probe Startup Handshake

The probe now uses a private parent-to-child admission pipe instead of competing
`setpgid` calls. The child waits before exec; only the parent establishes the
group, and every setup error refuses admission. The parent no longer accepts
`EACCES` or `ESRCH` as successful group setup. Failed pipe/group/admission
publication paths kill and reap waiting children, and startup descriptors close
before exec. Supervisor SIGPIPE is ignored for publication error handling;
executed commands restore default SIGPIPE behavior.

Test-only wrappers inject pipe, group setup and admission-write errors and
require exit 70, no command output and no successful measurement. Additional
coverage checks descriptor closure and expands fast-leader/background-worker
stress from 100 to 1000 repetitions. All 437 macOS script tests pass, including
the lifecycle test that failed on both parent and child setup in the previous
milestone. Offline Linux ARM64 passes all 20 focused tests. Release audit,
ONNX-enabled doctor, all 369 package checks, package formatting and diff checks
pass. Child signal coverage also verifies default SIGPIPE restoration. Evidence:
`/private/tmp/oxide-probe-startup-{tests,linux-tests,scripts,package,doctor,release-audit,fmt}.log`.

The competing setup operations have been removed, but repetitions do not prove
every signal/startup interleaving or explain every historic failure. Darwin's
cleanup-EPERM exception remains ambiguous; escaped groups, physical containment
and fresh native resource acceptance remain open. No Rust host changes or
installation refresh, broad host suite, fresh full release pipeline, native full
runner, hosted x64 workflow or real ONNX inference is implied. ONNX stability,
model acceptance, Rust removal, provenance, latency and broader production gates
remain open.

### Probe Report Publication And Reproduced Setup Failure

Final resource-report publication now checks `fprintf` and `fflush`, returning
exit 70 on failure after child cleanup and reaping. Included-source test wrappers
inject write and flush errors; a real closed stderr descriptor also refuses
success. Flush failure may leave report bytes, so consumers must validate exit
status as well as parsing. Failed stderr cannot guarantee diagnostic delivery;
no durable delivery or changed SIGPIPE policy is claimed.

The full macOS script run passed 434 of 435 tests: the repeated fast-leader test
failed at iteration 25 with exit 70 and the newly available diagnostic
`native resource probe parent setpgid: Operation not permitted`. This is concrete
evidence for a setup failure, not a proven explanation of every earlier exit 70.
An owned Darwin diagnostic found parent `setpgid` and `getpgid` can both return
`ESRCH` for an unreaped exited child, while group signals return `EPERM`. No
blanket parent-EPERM exemption or speculative race fix was added.

The final focused macOS run passed 17 of 18 tests: iteration 18 reproduced
`native resource probe child setpgid: Operation not permitted`, followed by a
valid measurement containing child exit 70. Both sides of group setup therefore
need investigation; a parent-only zombie exemption is insufficient. Offline
Linux ARM64 passed all 18 focused tests. The new report-write, report-flush and
closed-descriptor cases pass on both platforms. ONNX-enabled doctor, release
audit, package formatting and diff checks pass.
All 369 package checks pass. The macOS script and focused suites remain red;
successful package/release integrity checks do not override that gate.

Evidence: `/private/tmp/oxide-probe-report-{tests,linux-tests,scripts,package,doctor,release-audit,fmt,darwin-group}.log`.
No Rust host changes, fresh native measurements, full release pipeline, hosted
x64 execution or real ONNX inference are implied. Probe setup reliability and
the previously documented ONNX, Rust-removal, provenance, latency and broader
production gates remain open.

### Probe Cleanup-Error Classification

Post-observation process-group cleanup now refuses a successful resource report
on unexpected `kill` errors, emits an operation-specific diagnostic and still
reaps the leader. `ESRCH` remains accepted. An initial stricter check exposed
Darwin's zombie-only-group `EPERM` behavior: an owned diagnostic confirms both
SIGKILL and signal-zero return it before leader reaping. Darwin `EPERM` is
therefore explicitly exempted, not certified as successful cleanup.

A test-only wrapper performs real group cleanup before substituting `EIO`,
checking exit 70, the diagnostic and absence of a measurement without leaking
the fixture worker. All 16 focused probe tests pass on macOS and offline Linux
ARM64. The Linux run initially exposed feature-macro redefinition in included
fault wrappers; guarded definitions fix strict glibc compilation. All 433 macOS
script tests, 369 package checks, ONNX-enabled doctor, release audit, package
formatting and diff checks pass. Evidence:
`/private/tmp/oxide-probe-cleanup-status-{tests,linux-tests,scripts,package,doctor,release-audit,fmt,darwin-group}.log`.

The Darwin exception cannot distinguish every real permission refusal. Fault
injection classifies a returned error after actual cleanup, not an unkillable
worker; escaped groups and physical containment remain unproven. No Rust host
code changed or installation refresh was needed. No broad host suite, real
inference, fresh full release pipeline, native full runner or hosted x64 workflow
was executed; existing native measurements were not recaptured. The earlier
intermittent probe failure, ONNX stability, model acceptance, Rust removal,
queue latency, independent provenance and security/staging/production gates
remain open.

### Probe Signal-Handler Error-State Preservation

The native resource probe's forwarding handler now preserves `errno` around
`kill`, preventing signal delivery from clobbering interrupted code's error
state. A test-only C wrapper forces `kill` to fail with `ESRCH` and verifies
saved error values, group/direct-child forwarding, timeout-to-SIGKILL mapping
and pending-signal handling without an active child. Production forwarding
behavior and resource-report fields otherwise remain unchanged.

All 15 focused probe tests pass with strict C compilation; all 432 script tests,
369 package checks, ONNX-enabled doctor, release audit, package formatting and
diff checks pass. Evidence:
`/private/tmp/oxide-probe-errno-{tests,scripts,package,doctor,release-audit,fmt}.log`.

This fixes a concrete errno-clobbering bug, not a proven cause or reproduction
of the earlier intermittent exit 70. No Rust host code changed, so no host
rebuild/installation refresh was needed. No broad host suite, real inference,
fresh full release pipeline, native full runner or hosted x64 workflow was run;
existing measurements were not recaptured against the new probe source hash.
Probe reliability, ONNX stability, model acceptance, Rust removal, queue latency,
physical/descendant confinement, independent provenance and security/staging/
production gates remain open.

### Deterministic Probe Wait-Error Coverage

A test-only C wrapper calls the real `waitid` and then returns `EIO` after the
leader becomes waitable. Its fixture has started a background worker retaining
inherited pipes. The test checks exit 70, an operation-specific wait diagnostic,
prompt pipe closure and absence of a successful resource report. The production
probe has no injection switch and its implementation is unchanged this turn.

All 14 focused probe tests pass with strict C compilation, and all 431 script
tests pass. All 369 package checks, ONNX-enabled doctor, release audit, package
formatting and diff checks pass. Evidence:
`/private/tmp/oxide-probe-wait-fault-{tests,scripts,package,doctor,release-audit,fmt}.log`.

The injected error occurs after successful observation; it is not coverage of
every kernel wait failure, proof of descendant reaping or escaped-process-group
containment, or a reproduction/fix of the earlier intermittent exit 70. No Rust
host rebuild/installation refresh was needed for this test-only change. No
broad host suite, real inference, fresh full release pipeline, native full
runner or hosted x64 workflow was executed; existing measurements were not
recaptured. Probe reliability, ONNX stability, model acceptance, Rust removal,
queue latency, physical confinement, independent provenance and security/
staging/production gates remain open.

### Resource-Probe Failure Diagnostics

Following the earlier unexplained background-descendant exit 70, the native
resource probe now emits operation-specific diagnostics for PID channels,
signal setup, monotonic clocks, fork, process-group setup and wait calls.
Failure exit codes and successful resource-report fields remain unchanged.
PID-channel failure fixtures now assert the diagnostic, and a new stress test
runs 100 alternating fast-leader/background-descendant lifecycles.

All 13 focused probe tests pass, compiling the C helper with strict warning
flags, and all 430 script tests pass. The earlier exit 70 was not reproduced;
its cause is still unresolved, not repaired by adding diagnostics. All 369
package checks, ONNX-enabled doctor, release audit, package formatting and diff
checks pass. Evidence:
`/private/tmp/oxide-probe-diagnostics-{tests,scripts,package,doctor,release-audit,fmt}.log`.

No Rust host code changed or host rebuild/installation refresh was needed for
this probe-only milestone. No syscall-fault injection, broad host suite, real
inference, fresh full release pipeline, native full runner or hosted x64 workflow
was executed. Existing native measurements bind their original probe source
hash and were not recaptured. Passing repeated fixtures is not proof of race
freedom or descendant containment. Probe reliability, ONNX crash stability,
model acceptance, Rust removal, queue latency, physical confinement, independent
provenance and security/staging/production gates remain open.

### Exclusive Job-State Staging

Job saves now use random 128-bit same-directory staging suffixes and exclusive
creation, replacing timestamp-only names and overwriting writes. An ownership
guard closes the staged file before best-effort removal on write/rename error
or unwinding, and is disarmed after successful rename. Failed exclusive creation
does not claim or remove a pre-existing file or symlink.

A new fixture verifies existing staging-file and symlink refusal without target
mutation, actual rename failure against a directory, owned staging cleanup and
successful retry. All 48 job tests, 27 focused ONNX tests and 67 CLI tests pass.
The first script run had 428 passes and one native-resource-probe background
descendant failure (exit 70). The isolated probe rerun passes all 12 tests and
the full rerun passes all 429; the initial failure remains unexplained, not fixed
or discarded. Evidence is retained in `scripts.log`, `probe-retry.log` and
`scripts-retry.log` below.

Release-profile host build, all 369 package checks, ONNX-enabled doctor, package
formatting and diff checks pass. Installation refresh succeeds after one
automatic-approval timeout and retry. Installed-launcher artifact execution,
exact compiler reproduction and host ABI verification pass from an isolated
directory; final release audit passes with `active_host=true` and
`runtime_support=true`. Evidence:
`/private/tmp/oxide-job-staging-{host-tests,onnx-tests,cli-tests,scripts,probe-retry,scripts-retry,build,package,doctor,install,verify-install,release-audit,fmt}.log`.
The pre-existing unused `BufRead` compiler warning remains.

No disk-full/write-syscall fault was injected. This is not fsync/crash durability
or hostile parent/replacement confinement; abrupt termination can leave staging
files. No real inference, HTTP cancellation, broad host suite, fresh full release
pipeline, native full runner or hosted x64 workflow was executed. Probe-test
reliability, ONNX crash stability, model acceptance, Rust removal, queue latency,
physical/descendant confinement, independent provenance and security/staging/
production gates remain open.

### Unique Top-Level Job Fields

Persisted job objects now reject duplicate top-level keys rather than selecting
the last value. A Serde map visitor checks decoded field names, so escaped
spellings of the same key are also duplicates. This applies to known and unknown
top-level fields, avoiding ambiguous status, identity and generation records.
The existing Serde dependency is made direct; the lockfile changes only the
engine's dependency list, with no version updates.

A new test covers repeated equal/mismatched IDs, status/generation duplicates,
escaped field-name duplicates, unknown-field duplicates, cancellation refusal
without record mutation and recovery with a nested metadata object. All 47 job
tests, 27 focused ONNX tests, 67 CLI tests and 429 script tests pass.
Release-profile host build, all 369 package checks, ONNX-enabled doctor, package
formatting and diff checks pass. Installation is refreshed; installed-launcher
artifact execution, exact compiler reproduction and host ABI verification pass
from an isolated directory. Final release audit passes with `active_host=true`
and `runtime_support=true`. Evidence:
`/private/tmp/oxide-job-unique-{host-tests,onnx-tests,cli-tests,scripts,build,package,doctor,install,verify-install,release-audit,fmt}.log`.
The pre-existing unused `BufRead` compiler warning remains.

Nested objects still use ordinary JSON value parsing; this is not recursive
duplicate-key enforcement or record authenticity. Legacy field omissions,
generation/path trust, filesystem races and crash durability limits remain.
No real inference, HTTP cancellation, broad host suite, fresh full release
pipeline, native full runner or hosted x64 workflow was executed. ONNX crash
stability, model acceptance, Rust removal, queue latency, physical/descendant
confinement, independent provenance and security/staging/production gates remain
open.

### Persisted Job Identity Validation

When a job record includes `id`, the reader now requires an unsigned 64-bit
integer matching the requested filename/job ID. A copied record can no longer
silently supply another job's identity. Missing IDs remain accepted for legacy
records; generation/status ownership checks remain unchanged.

A new test covers mismatches, negative/fractional/string/null IDs, the full
`u64` boundary, valid-record recovery and refusal to overwrite a mismatched
record during terminal completion or cancellation. Existing legacy round trips
still pass. All 46 job tests, 27 focused ONNX tests, 67 CLI tests and 429 script
tests pass. Release-profile host build, all 369 package checks, ONNX-enabled
doctor, package formatting and diff checks pass. Installation is refreshed;
installed-launcher artifact execution, exact compiler reproduction and host ABI
verification pass from an isolated directory. Final release audit passes with
`active_host=true` and `runtime_support=true`. Evidence:
`/private/tmp/oxide-job-id-{host-tests,onnx-tests,cli-tests,scripts,build,package,doctor,install,verify-install,release-audit,fmt}.log`.
The pre-existing unused `BufRead` compiler warning remains.

This detects misplaced records, not authenticity or malicious forgery. Legacy
ID omission, duplicate-key last-value behavior, generation/path trust and
filesystem race/durability limits remain. No real inference, HTTP cancellation,
broad host suite, fresh full release pipeline, native full runner or hosted x64
workflow was executed. ONNX crash stability, model acceptance, Rust removal,
queue latency, physical/descendant confinement, independent provenance and
security/staging/production gates remain open.

### Bounded Regular-File Job Reads

Persisted job reads now consume at most 8 MiB plus one byte and reject oversized
records before JSON parsing, matching the writer's byte ceiling. UTF-8 errors
are explicit. The reader requires a regular file using `symlink_metadata` before
opening and checks the opened descriptor again. Existing FIFOs, directories and
symlinks (including dangling links) are rejected; only an absent path returns
no record. Metadata failures are no longer silently treated as absence.

Two new tests cover exactly 8 MiB, one byte over, 16 MiB, invalid UTF-8,
recovery, missing records, directories, FIFOs and symlinks without following or
removing their targets. All 45 job tests, 27 focused ONNX tests, 67 CLI tests
and 429 script tests pass. Release-profile host build, all 369 package checks,
ONNX-enabled doctor, package formatting and diff checks pass. The installation
is refreshed; installed-launcher artifact execution, exact compiler reproduction
and host ABI verification pass from an isolated directory. Final release audit
passes with `active_host=true` and `runtime_support=true`. Evidence:
`/private/tmp/oxide-job-read-bound-{host-tests,onnx-tests,cli-tests,scripts,build,package,doctor,install,verify-install,release-audit,fmt}.log`.
The pre-existing unused `BufRead` compiler warning remains.

This bounds file input, not JSON allocations or total process memory. It does
not impose a read deadline, prevent path replacement/ancestor races or blocking
remote regular-file storage, reject duplicate keys, validate record IDs or add
crash durability. No real inference, HTTP cancellation, broad host suite, fresh
full release pipeline, native full runner or hosted x64 workflow was executed.
ONNX crash stability, model acceptance, Rust removal, queue latency,
physical/descendant confinement, independent provenance and security/staging/
production gates remain open.

### Structured Persisted Job Records

Job records now use complete JSON parsing and top-level object fields rather
than substring extraction. Required `name`/`status` strings and present optional
string/integer fields are type checked. Malformed syntax, trailing data, arrays
and nested substitutes are rejected; escaped strings are decoded correctly.
Missing optional fields preserve legacy defaults, including absent generation,
progress and timestamps. Existing status semantics remain unchanged.

A new fixture covers malformed/nested/wrong-type records, escaped strings,
nested ownership/progress exclusion and load/save recovery. The existing legacy
record round trip still passes. All 43 job tests, 27 focused ONNX tests, 67 CLI
tests and 429 script tests pass. Release-profile host build, all 369 package
checks and ONNX-enabled doctor pass. Before refresh, release audit correctly
rejects the old install with `active_host=false`; after `install`, final audit
passes with `active_host=true`. Installed-launcher artifact execution, exact
compiler reproduction and host ABI verification pass from an isolated directory.
Package formatting and diff checks pass. Evidence:
`/private/tmp/oxide-job-json-{host-tests,onnx-tests,cli-tests,scripts,build,package,doctor,stale-audit,install,verify-install,release-audit,fmt}.log`.
The pre-existing unused `BufRead` compiler warning remains.

Duplicate keys retain the parser's last-value behavior. This does not add record
ID validation, bounded job-file reads, special-file/race confinement or crash
durability. No real inference, HTTP cancellation, broad host suite, fresh full
release pipeline, native full runner or hosted x64 workflow was executed. The
installed host is refreshed, but ONNX crash stability, model acceptance, Rust
removal, queue latency, physical/descendant confinement, independent provenance
and security/staging/production gates remain open.

### Executing-Host Audit And Installation Refresh

Release audit now requires the installed command digest to match the executable
running the audit, reported as `active_host`. Previously an installation could
pass using its own old manifest digests despite a newer repository host. A new
test covers equal, altered, missing installed and missing reference files. The
rebuilt repository host rejects the previous installation with exactly one
failure, `active_host=false`, while its stored artifact digests remain valid.

All 67 CLI tests, 27 focused ONNX tests, 429 script tests, release-profile host
build, all 369 package checks and ONNX-enabled doctor pass. The package-local
installation is refreshed using `install`; installed-launcher artifact execution,
exact bundled compiler reproduction and host ABI verification pass from an
isolated directory using `verify-install`. Installed host and ONNX executor
bytes match their repository counterparts. Final release audit passes with
`active_host=true` and `runtime_support=true`; package formatting and diff checks
pass. Evidence:
`/private/tmp/oxide-active-host-{cli-tests,runtime-tests,scripts,build,package,doctor,stale-audit,install,verify-install,release-audit,fmt}.log`.
The pre-existing unused `BufRead` compiler warning remains.

This refresh includes the output read cap, terminal-commit ownership, result
persistence failure reporting and regular-file admission changes documented
below. The comparison establishes executing/installed host equality, not
source-to-binary reproducibility: unbuilt Rust edits or an audit executed solely
by an old installed host cannot establish repository freshness. This was an
installation refresh and verification, not a fresh full release pipeline or
fresh benchmark/load report. No real inference, broad host suite, native full
runner or hosted x64 workflow was run. Intermittent ONNX aborts, model acceptance,
Rust-host removal, queue latency, physical/descendant confinement, independent
provenance and security/staging/production gates remain open.

### Regular-File ONNX Output Admission

The shared synchronous/queued image reader now rejects non-regular paths using
`symlink_metadata` before opening and checks the opened descriptor again before
reading. This prevents a FIFO already present at inspection time from blocking
the post-executor output read. Directories, sockets and symlinks, including
dangling links, are rejected rather than treated as generated image files.

A Unix fixture covers each rejected path, a readable regular-file recovery and
artifact cleanup that removes a rejected symlink without deleting its target.
All 27 focused ONNX tests, 66 CLI tests, 429 script tests and seventeen Python
executor tests on both system and project Python pass. Release-profile host
build, all 369 package checks, ONNX-enabled doctor, existing-release audit,
package formatting and diff checks pass. Evidence:
`/private/tmp/oxide-onnx-file-types-{host-tests,cli-tests,scripts,build,package,doctor,release-audit,fmt}.log`.
The pre-existing unused `BufRead` compiler warning remains.

This follows the existing binary-reader type-check pattern but rejects symlinks
as well. It does not close replacement races between inspection and open,
impose a file-read deadline, validate PNG bytes or confine hostile parent-path
changes. No real inference, HTTP cancellation, broad host suite, fresh full
release/installed refresh, native full runner or hosted x64 workflow was run.
The installed host lacks this and the preceding three host changes; its audit
checks integrity rather than freshness. ONNX crash stability, model acceptance,
Rust removal, queue latency, physical/descendant confinement, independent
provenance and security/staging/production gates remain open.

### Terminal Result Persistence Failure Reporting

An output under the 12 MiB image-file ceiling can still exceed the 8 MiB job
JSON ceiling after base64 encoding. Previously the refused save silently left
the job running. Terminal publication now attempts a failed record with a
4096-character-capped diagnostic when its first save fails. Both attempts stay
under the existing admission locks and generation/status check. Image retention
remains refused even if the failure record is successfully saved. The shared
publisher covers text and embedding results as well.

A regression uses the actual generated-result encoder with a 7 MiB payload,
triggers the job JSON limit, checks persisted failure and image/progress removal,
then verifies recovery with a new generation. All 26 focused ONNX tests, 42 job
tests, 66 CLI tests, 429 script tests and seventeen Python executor tests on both
system and project Python pass. Release-profile host build, all 369 package
checks, ONNX-enabled doctor, existing-release audit, package formatting and diff
checks pass. Evidence:
`/private/tmp/oxide-onnx-result-limit-{host-tests,job-tests,cli-tests,scripts,build,package,doctor,release-audit,fmt}.log`.
The pre-existing unused `BufRead` compiler warning remains.

The fallback is best effort: a second save failure can still leave the job
running. This does not expand accepted result size, guarantee filesystem/crash
recovery, or validate PNG payloads. No actual filesystem write fault, real
inference, HTTP cancellation, broad host suite, full release/installed refresh,
native full runner or hosted x64 workflow was exercised. The installed host
lacks this change and the preceding two host changes; audit success checks its
integrity, not freshness. ONNX crash stability, model acceptance, Rust removal,
queue latency, resource/descendant confinement, independent provenance and
security/staging/production gates remain open.

### Queued ONNX Output Commit Ownership

Queued image generation now carries its artifact guard through terminal job
publication. The output is retained only when the result is successfully saved
for the same running job generation. A cancellation, replacement, missing or
corrupt record can no longer refuse the terminal commit while leaving the old
image retained. Lock and save failures also refuse retention. Text and embedding
workers keep their existing terminal-state behavior.

A real-subprocess fixture changes job records after successful generation but
before terminal commit. It checks successful retention, cancellation and
replacement preservation, missing/corrupt record preservation, and output and
progress cleanup. All 25 focused ONNX tests, 41 job regression tests, 66 CLI
tests, 429 script tests and seventeen Python executor tests (both system and
project Python) pass. The release-profile host rebuild, all 369 package checks,
ONNX-enabled doctor, existing-release audit, package formatting and diff checks
pass. Evidence:
`/private/tmp/oxide-onnx-commit-{host-tests,job-tests,cli-tests,scripts,build,package,doctor,release-audit,fmt}.log`.
The pre-existing unused `BufRead` compiler warning remains.

This is a terminal-commit ownership fix, not a filesystem transaction or crash
durability guarantee. Deletion remains best effort. Tests do not inject lock or
save failures, run real inference, or exercise HTTP cancellation. No broad host
suite, full release, installed-host refresh, native full runner or hosted x64
workflow was run. The existing installed host lacks this fix and the preceding
output read cap; its passing audit is an integrity check, not freshness evidence.
Intermittent ONNX aborts, model acceptance, Rust-host removal, roughly 3.8-second
queue stalls, descendant containment, physical/capacity enforcement, independent
provenance and security/staging/production gates remain open.

### Bounded ONNX Image Output Reads

Synchronous and queued generation now share an output reader that consumes at
most 12 MiB plus one byte before data-URL construction. Empty and oversized
outputs fail; artifact cleanup removes them rather than retaining a successful
image. Missing/read-error diagnostics retain their existing context. The fixed
ceiling matches the default media limit and is independent of configured
`media.max_bytes` overrides.

A new boundary test covers missing/empty files, exactly 12 MiB, one byte over,
twice the limit, guard cleanup and recovery after rejection. The real-subprocess
queued fixture now has seven cases, including successful exit with empty or
13 MiB output; both cases clean artifacts and persist failure. All 24 focused
ONNX host tests, 429 script tests and seventeen Python executor tests pass
(system and project Python). The release-profile rebuild, all 369 package
checks, ONNX-enabled doctor, existing-release audit, package formatting and diff
checks pass. Evidence:
`/private/tmp/oxide-onnx-output-bound-{host-tests,build,scripts,package,doctor,release-audit}.log`.
The pre-existing unused `BufRead` compiler warning remains.

This bounds input bytes, not total memory: base64/result construction adds
bounded overhead. It does not validate PNG contents, impose a file-read deadline,
prevent special-file blocking or enforce physical memory confinement. No real
inference, broad host suite, fresh full release, installed-release refresh,
native full runner or hosted workflow was executed for this host-only change.
The preceding refreshed install does not include this new read cap. Intermittent
ONNX crashes, model acceptance, hosted x64, Rust-host removal, roughly
3.8-second queue stalls, descendant containment, physical/capacity enforcement,
independent provenance and security/staging/production gates remain open.

### ONNX Executor Bundling And Fresh Release

Packages declaring ONNX models now include `scripts/oox_onnx_image.py` as runtime
support in the installed bundle and package fingerprint. Release audit compares
installed support bytes with current package bytes and rejects missing or altered
files. Non-ONNX packages remain unaffected; duplicate ONNX declarations include
the executor only once. Python environments, dependencies and model weights
remain separately provisioned. This closes the missing installed-executor gap,
not Rust-host removal or model acceptance.

Two new tests cover conditional support selection, missing-file failure,
executor-sensitive fingerprints and missing/altered bundle rejection. All 66
CLI tests, 23 focused ONNX runtime tests, 429 script tests and seventeen Python
executor tests pass (system and project Python). The rebuilt host intentionally
rejects the previous release's stale fingerprints and absent installed support:
`/private/tmp/oxide-onnx-bundle-stale-audit.log`.

A fresh full local release passes ONNX-enabled doctor, zero-warning security
audit, the 173-source build, all 369 package checks, exact compiler/package
bytecode reproduction, the 173-source benchmark and installed-launcher artifact
execution/self-reproduction/host ABI verification. The installed host and
executor bytes match the rebuilt repository files. The installed executor loads
the provisioned model from `/private/tmp` using explicit external Python/model
paths and exits zero. Six fresh compiled-host load requests pass without model
hydration; the owned temporary listener is stopped. Final release audit passes,
including `runtime_support=true`; package formatting and diff checks pass.
Evidence: `/private/tmp/oxide-onnx-bundle-{cli-tests,runtime-tests,scripts,build,release,release-audit,load}.log`,
`/private/tmp/oxide-onnx-bundle-installed-evidence.json` and
`/private/tmp/oxide-onnx-bundle-installed-check.{out,err}`.

This refreshes the local installed release with the recent host fixes. It does
not claim real inference, general crash stability, broad host-library coverage,
native full-runner or hosted x64 acceptance. ONNX/Optimum loading warnings and
the pre-existing Rust unused `BufRead` warning remain. Intermittent ONNX aborts,
model acceptance, default Rust-host removal, roughly 3.8-second queue stalls,
descendant containment, physical/capacity enforcement, independent provenance
and remaining security/staging/production gates stay open.

### Queued ONNX Supervision Integration

Queued generation now delegates to a private command-level supervisor, retaining
the production model/executor selection and arguments. The extracted boundary
allows a real subprocess fixture to exercise progress parsing/persistence,
deadline enforcement, child cleanup, artifact cleanup and terminal job state
together without model dependencies or a public executor override.

Five fixture cases pass: published output plus finished progress followed by
actual SIGABRT; malformed snapshot while the executor remains running; successful
output; zero exit without output; and timeout after output publication. Tests
verify direct-child disappearance, bounded returns, progress removal, failure
image deletion, success image retention/result path and persisted complete/failed
states. The abort case confirms 100% progress does not turn failure into success.
All twenty-three focused ONNX host tests, 429 script tests and seventeen Python
executor tests pass (system and project Python). Release-profile rebuilding,
all 369 package checks, ONNX-enabled doctor, existing-release audit, package
formatting and diff checks pass. Evidence:
`/private/tmp/oxide-onnx-job-integration-{host-tests,build,scripts,package,doctor,release-audit}.log`.
The pre-existing unused `BufRead` compiler warning remains.

Fixture bytes are deliberately not a real PNG or model inference. This is the
production queued-supervision path, not a full host HTTP API/model integration
or image validation test. No full release, installed-release refresh, broad host
suite, native full runner or hosted workflow was executed. Intermittent ONNX
crashes, model acceptance, hosted x64, default Rust-host removal, roughly
3.8-second queue stalls, descendant containment, physical resource enforcement,
independent provenance and remaining security/staging/production gates stay open.

### Direct ONNX Executor Cleanup On Early Returns

Queued generation and the shared synchronous/readiness supervisor now guard
the direct child immediately after spawning. Ordinary early returns, including
progress-persistence errors reached through `?`, no longer simply drop a live
child handle. Guard cleanup checks status and attempts kill/reap when necessary;
already-reaped exit status is preserved. In queued generation the executor guard
drops before the earlier artifact guard, so child cleanup precedes deletion.
Existing explicit timeout/cancellation diagnostics are unchanged.

Three new real-subprocess tests verify cleanup after a simulated consumer error,
cleanup on Rust panic unwinding, and preservation of already-reaped exit code 7.
The early-error case also verifies pipe EOF after cleanup. All twenty-two focused
ONNX host tests, 429 script tests and seventeen executor tests pass (system and
project Python). Release-profile rebuilding, all 369 package checks,
ONNX-enabled doctor, existing-release audit, package formatting and diff checks
pass. Evidence:
`/private/tmp/oxide-onnx-child-guard-{host-tests,build,scripts,package,doctor,release-audit}.log`.
Only the pre-existing unused `BufRead` compiler warning remains.

Guard kill/wait errors are best effort; this is not host-abort recovery,
descendant containment or physical resource enforcement. These guard tests do
not inject an actual job-registry write failure or run real model inference.
No broad host suite, full package release, installed-release refresh, native
full runner or hosted workflow was executed. Intermittent ONNX crashes,
model acceptance, hosted x64, default Rust-host removal, roughly 3.8-second queue
stalls, independent provenance and security/staging/production gates remain open.

### Bounded Post-Exit ONNX Stdout Capture

Queued image generation no longer joins the progress reader without a deadline
after the direct executor exits. A completion channel now gives stdout capture
one second to reach EOF; timeout, reader error or disconnected completion fails
generation and triggers the existing host-owned artifact guard. The stderr
completion wait retains its separate one-second bound. A finished progress
record cannot substitute for successful capture and executor status.

Three new tests cover normal EOF with a final unterminated update, read/channel
errors and a real subprocess whose short-lived descendant inherits stdout after
the parent exits zero. The inherited-pipe test observes a bounded capture error
despite a finished event, then waits for its test descendant/reader to finish.
All nineteen focused ONNX host tests, 429 script tests and seventeen executor
tests pass (system and project Python). The release-profile rebuild, all 369
package checks, ONNX-enabled doctor, existing-release audit, package formatting
and diff checks pass. Evidence:
`/private/tmp/oxide-onnx-stdout-{host-tests,build,scripts,package,doctor,release-audit}.log`.
The pre-existing unused `BufRead` compiler warning remains.

This bounds the caller's post-exit wait, not the lifetime of descendants or a
reader thread blocked on their inherited pipe. Process-tree containment and
physical resource enforcement remain open. No real inference, full release,
installed-release refresh, broad host suite, native full runner or hosted
workflow was executed; existing artifacts do not include this new host change.
Intermittent ONNX aborts, model acceptance, hosted x64, Rust-host removal,
roughly 3.8-second queue stalls, independent provenance and remaining
security/staging/production gates remain unresolved.

### Structured ONNX Progress Parsing

The host now parses stdout progress records and snapshot files with `serde_json`
instead of extracting fields from arbitrary text. Stream records require a
complete object with top-level integer progress and string stage. Invalid JSON,
trailing text, nested-only fields and wrong types are ignored while draining
continues. Snapshot files reject invalid JSON, non-object roots and wrong types
with a path-specific error, but retain missing-field defaults (`{}` is valid).
Escapes decode correctly, extra fields remain allowed and progress is clamped
to 0-100. Existing byte/queue limits and executor-status checks are unchanged.

Two new regression tests cover snapshot rejection/recovery and stream recovery
after invalid records, including escaped strings, nested fields, fractional and
out-of-range integers. All ten focused progress host tests, 429 script tests and
seventeen Python executor tests pass (both system and project Python). The
release-profile host rebuild, all 369 package checks, ONNX-enabled doctor,
existing-release audit, package formatting and diff checks pass. Evidence:
`/private/tmp/oxide-onnx-json-{host-tests,build,scripts,package,doctor,release-audit}.log`.
The pre-existing unused `BufRead` compiler warning remains.

No real inference, full package release, installed-release refresh, broad host
suite, native full runner or hosted workflow was executed for this change.
The existing-release audit does not certify that installed artifacts include
this host change. Intermittent ONNX aborts, model acceptance, hosted x64,
Rust-host removal, roughly 3.8-second queue stalls, physical/capacity enforcement,
independent provenance and security/staging/production gates remain open.

### Atomic ONNX Progress Snapshots

The Python executor now writes progress JSON to a private same-directory staging
file, closes it and replaces the destination atomically before emitting the
matching stdout event. Readers observe a complete old or new snapshot instead
of a transient in-place partial write. Write/replace failures clean up staging,
preserve the previous snapshot and do not emit the new event. Stdout-only
progress remains supported and the JSON schema is unchanged.

Five new tests cover file/event ordering, replacement failure, partial staging
write failure, stdout-only operation and concurrent JSON reads across 100
updates. All seventeen executor tests pass with project and system Python;
the existing workflow test step includes them and YAML parses. All 429 script
tests and 369 package checks pass locally, alongside doctor with ONNX loading
enabled, existing-release audit, package formatting and diff checks. Evidence:
`/private/tmp/oxide-onnx-progress-{scripts,package,doctor,release-audit}.log`.

These are writer tests, not a fresh host-job race or real-model inference run.
Image and progress publication are separate, not a transaction or fsync/crash
durability guarantee; abrupt termination can leave staging files. Exit-status
checks still determine generation success, not a finished snapshot alone.
No host rebuild, broad host-suite rerun, full package release, installed-release
refresh, compiled-host load, native full runner or hosted workflow was executed.
Intermittent ONNX crashes, hosted x64, Rust-host removal, roughly 3.8-second
queue stalls, model acceptance, physical/capacity enforcement, independent
provenance and remaining security/staging/production gates stay open.

### Bounded Synchronous Image Execution

Synchronous ONNX generation now shares the readiness subprocess supervisor:
a fixed 300-second execution deadline, discarded stdout, continuously drained
stderr with 16 KiB retention and 4,096-character failure diagnostics. Stalled
direct executors are stopped/reaped; exit status or signal remains visible even
without stderr. Post-exit stderr completion has a separate one-second bound.
Generation failures still trigger the artifact cleanup guard. Worker jobs retain
their configured timeout/progress path; readiness keeps its 120-second deadline
and now names `ONNX executor check` explicitly in timeout diagnostics.

All sixteen focused ONNX host tests pass, including real subprocess timeout
with image cleanup, an actual SIGABRT without stderr, noisy stdout/stderr with
nonzero exit and successful warning-only execution. The release-profile host
rebuild passes. All 429 script tests, twelve executor tests and 369 package
checks pass locally, alongside doctor with ONNX loading enabled, existing-release
audit, package formatting and diff checks. Evidence:
`/private/tmp/oxide-onnx-bounded-generation-{host-tests,build,scripts,package,doctor,release-audit}.log`.
The pre-existing unused `BufRead` compiler warning remains.

No real model inference, broad host-suite rerun, full package release, installed
release refresh, compiled-host load, native full runner or hosted workflow was
executed for this change. Supervision covers the direct executor, not descendants,
memory confinement or an inference SLO. Intermittent ONNX aborts, hosted x64,
Rust-host removal, roughly 3.8-second queue stalls, model acceptance,
physical/capacity enforcement, independent provenance and remaining
security/staging/production gates stay open.

### Host-Owned ONNX Artifact Cleanup

Both synchronous and worker-job ONNX generation paths now own cleanup guards.
Output is retained only after successful subprocess exit, image read and result
construction. Error, cancellation and timeout returns remove the owned output;
job progress snapshots are removed on every exit. Cleanup is best effort when
filesystem deletion fails, not crash durability, trusted-parent confinement or
descendant-process containment. Direct Python invocations still do not receive
this host-owned cleanup, and abrupt termination can leave Python staging files.

Image output names now include a 128-bit random suffix rather than relying on
millisecond uniqueness, reducing accidental sharing between concurrent calls.
This is not atomic path reservation or protection against hostile writers.
Three focused tests pass: failure versus success retention, simulated SIGABRT
after a finished event, and 128 distinct paths without placeholder publication.
Evidence: `/private/tmp/oxide-onnx-cleanup-focused.log`. No new real inference or
host-API abort integration is claimed; intermittent ONNX stability remains open.

The broader host run with the cleanup guards passes 468 library and 64 CLI tests,
with two library tests ignored (674.62 seconds). It started before the filename
suffix addition; the final three focused tests cover that subsequent delta.
Evidence: `/private/tmp/oxide-onnx-cleanup-host-tests.log`. The rebuild retains
the pre-existing unused `BufRead` import warning; warning-free Rust compilation
is not claimed.

The final release-profile host rebuild passes. All 429 script tests, twelve
executor tests and 369 package checks pass, along with doctor using the rebuilt
host, existing-artifact release audit, package formatting and diff checks.
Evidence: `/private/tmp/oxide-onnx-cleanup-{build,scripts,package,doctor,release-audit}.log`.
The existing installed release was not refreshed and no full package release,
compiled-host load, native full runner or hosted workflow was executed. Hosted
x64, Rust-host removal, roughly 3.8-second queue stalls, model acceptance,
physical/capacity enforcement, independent provenance and remaining
security/staging/production gates stay open.

### Atomic Image Publication; Backend Abort Reproduced

The image executor now encodes to a private same-directory staging file with
the destination extension and publishes with `os.replace` only after saving
succeeds. Ordinary save/replace failures clean up staging and preserve an
existing output; failed first saves leave no destination. Completion follows
publication. Four new tests cover these cases, bringing executor coverage to
twelve passing tests on project and system Python. This is atomic visibility,
not fsync durability, trusted-parent confinement or abrupt-termination cleanup.

A fresh bounded offline inference publishes a decoded, nonblank 512x512 RGB
PNG (248,866 bytes) with no staging files remaining, then aborts with SIGABRT
and `recursive_mutex lock failed: Invalid argument` after emitting `finished`.
Evidence: `/private/tmp/oxide-onnx-publication/inference.{out,err}`, `image.png`
and `progress.json`. This run fails end-to-end. The earlier session policy did
not eliminate intermittent backend instability. Host code checks exit status
before reading/returning an image result; progress completion is not process
success. A complete published file can remain after a failed executor exit;
failed-job artifact cleanup is not implemented by this milestone.

All 429 script tests, twelve executor tests and 369 package checks pass locally;
standalone doctor with ONNX loading enabled, existing-release audit, package
formatting and diff checks pass. Verification logs are
`/private/tmp/oxide-onnx-publication-{scripts,package,doctor,release-audit}.log`.
No new full release, compiled-host load, native full runner or hosted workflow
was executed. Backend crash stability is explicitly unresolved, alongside
model quality/concurrency/cancellation, hosted x64, Rust-host removal, roughly
3.8-second queue stalls, physical/capacity enforcement, independent provenance
and remaining security/staging/production gates.

### Single-Render ONNX Inference

The image executor no longer catches every inference `TypeError` and reruns the
render without its callback. Callback support is chosen from the callable's
signature before one invocation; legacy signatures omit step callbacks, while
explicit keyword support and `**kwargs` receive them. Internal errors propagate,
and saving must succeed before completion is reported. Uninspectable or
incompatible wrappers fail rather than triggering a second render.

One fresh offline local SDXL generation exits zero within a five-minute
deadline. Its decoded, visually inspected output is a nonblank 512x512 RGB PNG
of the requested red mug (245,690 bytes). Progress contains all four denoising
events, is monotonic and ends with saving then completion. Evidence:
`/private/tmp/oxide-onnx-inference.{out,err,png}` and
`/private/tmp/oxide-onnx-inference-progress.json`. Dependency/export/deprecation
warnings and the pipeline's progress display remain on stderr; it is not empty.

All eight executor tests pass with project and system Python, including callback
state preservation, legacy compatibility, single-call inference failure and no
completion on save failure. The existing CI test step picks up these tests;
workflow YAML parses. All 429 script tests and 369 package checks pass locally,
as do doctor with model readiness enabled, package formatting, diff checks and
audit of the preceding milestone's fresh release artifacts. Evidence:
`/private/tmp/oxide-onnx-no-retry-{doctor,release-audit,package,scripts}.log`.
The full release workflow was not rerun for this executor-only change.

This establishes one local generation, not model quality, repeated/concurrent
stability, performance SLOs or cancellation acceptance. No fresh compiled-host
load, native full runner or hosted workflow was executed. Hosted x64, default
Rust-host removal, roughly 3.8-second queue stalls, physical/capacity enforcement,
independent provenance and security/staging/production gates remain open.

### ONNX CPU Session Policy

The image executor now forwards fresh, explicit ONNX Runtime session options to
the CPU diffusion loader: one intra-op thread, one inter-op thread and sequential
execution. Readiness and generation share this policy. It avoids default
CPU-sized pools per diffusion component, but does not bound total process
threads/memory or establish the prior abort's root cause.

The configured local SDXL model passes direct pipeline loading, standalone
doctor and the fresh release workflow after the previously observed
`recursive_mutex lock failed` abort. Dependency/export warnings remain. Four
dependency-free Python tests pass using both the project and system interpreter;
the Linux/macOS workflow now runs them before package verification, and its YAML
parses. All 429 existing script tests and 369 package checks pass locally.

Fresh `./bin/oox release` passes ONNX readiness without skipping it, security
audit with zero warnings, the build and 369 harness checks, exact compiler and
package bytecode reproduction, 173-source benchmarks, and installed-launcher
artifact execution/self-reproduction/host ABI. Evidence:
`/private/tmp/oxide-onnx-session-release.log`,
`/private/tmp/oxide-onnx-session-doctor.log`, and
`/private/tmp/oxide-onnx-session-check.{out,err}`.
The final audit of these fresh release artifacts, package formatting and diff
checks pass; audit evidence is
`/private/tmp/oxide-onnx-session-release-audit-final.log`.

This is local loading/release verification, not inference-quality, performance
or universal crash-stability acceptance. No fresh inference, compiled-host load,
native full runner or hosted workflow was executed. Hosted x64, Rust-host
removal, roughly 3.8-second head-of-line stalls, physical/capacity enforcement,
independent provenance and remaining security/staging gates stay open.

### Raw Latency Reproduction

Soak reports now retain `requestLatencySamples`: four categories of 2,080
unrounded connect-start-to-exact-EOF durations in milliseconds. Producer and
completion checks recompute every summary and tail field exactly from those
8,320 observations. Present samples require complete categories, finite
nonnegative durations, matching counts and complete tails. Historical version-3
reports without samples remain compatible. This reproduces statistics, not
authenticated measurements: coordinated changes or edits preserving all
statistics can still pass.

Fresh macOS and offline Linux ARM64 queued-shutdown soaks pass exact responses,
resource checks, shutdown and rebind with empty stderr. Reports are 248,680 and
248,727 bytes, below the unchanged 2 MiB evidence-reader ceiling. Healthy p99.9
is 3,806.519/3,810.476 ms; sixteen requests per category still exceed 2,500 ms.
Evidence: `/private/tmp/oxide-raw-latency-{mac,linux}.json`. Both runner and CI
layouts accept the fresh Linux queued report with prior matching other reports,
preserve legacy compatibility and reject ten malformed/inconsistent records each
with empty stdout: `/private/tmp/oxide-raw-latency-layout-results.json`.

All 429 script tests pass per platform and all 369 package checks pass. Existing
source-matching release audit and package formatting pass. An additional
`./bin/oox release audit` invocation entered the release workflow rather than the
explicit `release-audit` command and failed during doctor: the ONNX image executor
aborted with `recursive_mutex lock failed: Invalid argument`. It did not establish
a fresh release; the explicit existing-artifact audit subsequently passed.
No fresh full runner,
bootstrap, hosted workflow, release build, compiled-host load or sanitizer soak
is claimed. Queue-latency acceptance, hosted x64, default Rust-host removal,
physical/capacity enforcement, independent provenance and security/staging gates
remain open; this milestone does not establish production readiness.

### Latency Evidence Consistency

The soak producer and Linux completion validator now check complete latency
categories/counts, finite ordered percentiles, strict summary/tail fields and
nearest-rank consistency with raw-threshold counts, allowing display rounding.
Historical version-3 reports without tails remain valid; present tails cannot
be partial or contradict their summaries. Two hundred deterministic mixed-boundary
distributions guard against rounding-related false refusals.

Fresh macOS and offline Linux queued-shutdown runs pass with empty stderr and
unchanged exact-response/resource/shutdown checks. Healthy p99.9 remains
3,806.060/3,809.206 ms, with sixteen requests per category above 2,500 ms.
Both completion layouts accept one fresh queued report plus prior matching
baseline/other reports and reject forty altered latency records with empty
stdout. The prior version-3 report without tails also passes. Evidence:
`/private/tmp/oxide-latency-integrity-layout-results.json`, empty stderr, and
`/private/tmp/oxide-latency-integrity-{mac,linux}.json`. All 427 script tests pass
per platform, all 369 package checks pass, and package formatting, diff checks
and release audit of existing source-matching artifacts pass. This establishes consistency, not authenticated raw observations
or a fresh full runner/bootstrap/hosted execution. No new release build,
compiled-host load or sanitizer soak is claimed. Hosted x64, Rust-host removal,
physical/capacity/SLO, independent provenance and security/staging gates remain open.

### Rare Queue Stalls Are Counted

Native soak reports now retain per-response-category p99.9 and exact counts
above 100, 1,000 and 2,500 ms, using raw strict-greater comparisons. Fresh macOS
and offline Linux ARM64 concurrent baselines have no requests above 100 ms.
Queued-shutdown runs each record sixteen requests per category above 2,500 ms:
64 of 8,320 (about 0.77%). Healthy p99 stays at 7.116/12.610 ms while p99.9 reaches
3,806.780/3,809.729 ms. This quantifies the rare head-of-line stalls without
accepting them as a production SLO. All four runs pass exact responses, kernel
RSS bounds, samples and shutdown/rebind; queued runs pass cohorts and all twelve
final client closures. Evidence:
`/private/tmp/oxide-latency-tail-{mac,linux}-{baseline,queued}.json`, empty stderr.

All 423 script tests per platform and 369 package checks pass, alongside package
formatting, diff checks and release audit of existing matching artifacts. The
two fresh Linux soak reports pass version-3 validation with prior matching other
gate reports; originals remain untouched. Compatibility evidence:
`/private/tmp/oxide-latency-tail-revalidation.json`, with empty stderr. This is
revalidation with two fresh soaks, not a fresh full runner. Existing latency fields and version-3
receipt requirements are unchanged; tail counts are additive diagnostics, not
new acceptance thresholds. No fresh full runner/bootstrap, hosted workflow,
release build, compiled-host load or sanitizer soak is claimed for this change.
Hosted x64, default Rust-host removal, physical/capacity acceptance, queue latency,
independent provenance and security/staging/production gates remain open.

### Required Lifetime Peak Gates

The Linux runner and hosted platform workflow now require kernel high-water RSS
for both concurrent and queued-shutdown soaks. Version-3 completion receipts
retain nine report names and refuse absent/malformed/failed/over-limit kernel
records or a measured lifetime shorter than the reported soak. Workload flags
compose with `--peak-resources` in either order; conflicting or duplicate flags
refuse before image access. Historical version-2 receipts did not require peaks.

The fresh full pinned offline Linux ARM64 runner passes all nine reports:
reference and image-backed bootstrap/export, verifier construction, 64 process
cases, 60 admission checks, full TCP sanitizer/wire checks, native command/site/
cancellation checks and both peak-measured soaks. All gate stderr is empty and
the version-3 receipt succeeds. Concurrent/queued kernel peaks are 20,963,328/
19,480,576 bytes. Each soak verifies 8,320 exact responses and 2,080 recovered
handler failures; queued shutdown closes all twelve clients and rebinds the port.
Healthy queued maximum remains 3,813.089 ms. Evidence:
`/private/tmp/oxide-peak-required-linux-evidence/run/completion.json`.

Both runner and CI layouts pass using copies of this fresh evidence and reject
32 altered peak records with empty stdout, preserving originals. Report:
`/private/tmp/oxide-peak-required-layout-results.json`, with empty stderr.
All 420 script tests pass per platform, all 369 package checks pass, workflow
YAML parses, and package formatting, diff checks and release audit of existing
matching artifacts pass. The exact updated macOS queued-shutdown CLI also passes
with empty stderr. No fresh release build, compiled-host load or hosted workflow
was executed. This changes diagnostic gates, not native quotas or physical
enforcement. Hosted x64, Rust-host removal, head-of-line latency, independent
bootstrap provenance, security/staging and remaining production gates stay open.

### Lifetime Service Peak Measurement

The native service soak now has opt-in kernel high-water RSS evidence, covering
the full service lifetime rather than only post-batch samples. Fresh macOS and
offline Linux ARM64 concurrent baselines pass; final queued slow-peer/shutdown
runs also pass 8,320 exact responses, 2,080 handler failures, eight cohorts,
65 samples, twelve-client shutdown and immediate port rebind. Final lifetime
peaks are 19,415,040 bytes (macOS) and 19,828,736 bytes (Linux), below the unchanged
128 MiB diagnostic ceiling. Reports:
`/private/tmp/oxide-kernel-peak-{mac,linux}-queued-final.json`, with empty stderr.

All 418 script tests pass on each platform, including transient freed memory,
PID identity/descriptor closure and broken-channel cleanup. All 369 package
checks, package formatting, diff checks and release audit of existing matching
artifacts pass. No fresh release build, full runner/bootstrap or hosted workflow
was executed. The measurement is opt-in, not a required version-2 receipt gate.
Physical enforcement, process-tree/kernel-buffer accounting and capacity remain
unaccepted; healthy queued maxima still reach 3.812/3.820 seconds. Hosted x64,
default Rust-host removal, latency/security/staging and other production gates
remain open. See `docs/native-service-soak.md` for scope and usage.

### Queued Shutdown Is Required Evidence

The Linux runner and hosted platform workflow now require the queued-traffic
shutdown stage and retain its JSON/stderr. New completion receipts use version 2
with nine required reports. Validation checks cohorts, counters, drain/reap,
closure/rebind, resource samples and matching baseline fixture/C/source grants.
Missing or contradictory shutdown evidence cannot produce a successful receipt.

Local Linux ARM64 integration uses one fresh shutdown run with copied matching
prior gate reports. Runner and CI layouts both pass and each rejects six injected
missing/tampered/failed report cases with empty stdout. All 412 script tests pass
on macOS and Linux, and workflow YAML parses. Evidence:
`/private/tmp/oxide-required-shutdown-linux-integration.json`, with empty stderr.
All 369 package checks, package formatting, diff checks and release audit of
existing source-matching artifacts pass. No new release artifact was built.
No fresh full runner/bootstrap, hosted workflow, release build or compiled-host
load was executed. Historical version-1 receipts cover eight earlier gates only.
Hosted x64, Rust-host removal, head-of-line latency and remaining production/
security/staging/physical gates remain open.

### Shutdown During Queued Slow Traffic

Fresh macOS and offline Linux ARM64 runs now verify TERM shutdown with four
slow peers and eight healthy clients still queued after the full cohort soak.
All twelve sockets close without a response in about 798 ms after TERM; each
process is reaped about one second after setup, accepts only one additional
exchange and immediately releases its port. Exact counters are 8,353 accepted,
8,320 written and 33 transport failures. Stderr is empty. The ordinary macOS
baseline and all 411 script tests per platform also pass. Reports:
`/private/tmp/oxide-queued-shutdown-{mac,linux}.json`.
All 369 package checks, package formatting, diff checks and release audit of
existing source-matching artifacts pass. No new release artifact was built.

This verifies bounded incomplete-read drain, not active-handler preemption,
signal parity, crash recovery, arbitrary backlog capacity or physical peak
enforcement. The earlier roughly 3.8-second healthy queue stalls remain.
Hosted x64, Rust-host removal and production/security/staging gates remain open.
No fresh full bootstrap, release build or compiled-host load is claimed.
See `docs/native-service-soak.md` for shutdown evidence boundaries.

### Four Queued Slow Peers

An opt-in cohort soak queues four trickling incomplete peers before healthy
work. Final macOS and offline Linux ARM64 runs pass eight cohorts/32 peers,
8,320 exact responses, 2,080 recovered handler failures, 65 resource samples
and shutdown/rebind. Prior macOS baseline and Linux single-peer modes pass
unchanged. All 409 script tests pass on each platform. Reports use
`/private/tmp/oxide-queued-slow-`, with empty `.err` files.
All 369 package checks, package formatting, diff checks and release audit of
existing source-matching artifacts pass. No new release artifact was built.

Healthy maxima reach 3.806/3.811 seconds while pooled p99 stays around 10 ms:
the tail percentile masks rare compounded head-of-line stalls. This is a
bounded diagnostic of the sequential listener, not saturation/fairness,
production SLO, active-socket physical peaks or sanitizer acceptance. Hosted
x64, Rust-host removal, physical/security/staging and authenticity/race gates
remain open. No fresh full bootstrap, release build or compiled-host load is
claimed. See `docs/native-service-soak.md` for precise cohort semantics.

### Sustained Slow-Client Interference

An opt-in native soak now interleaves 32 trickling incomplete requests with the
eight-client workload. Fresh macOS and offline Linux ARM64 runs each pass 8,320
exact responses, 2,080 recovered handler failures, 32 absolute-deadline closures,
65 bounded RSS/descriptor samples and clean shutdown/immediate port rebinding.
Ordinary concurrent baselines also pass unchanged. All 406 script tests pass
on each platform. Evidence: `/private/tmp/oxide-sustained-slow-*`.
All 369 package checks, package formatting, diff checks and release audit of
existing source-matching artifacts pass; no new release artifact was built.

Healthy p99 rises from 6.7/7.7 ms in the macOS/Linux baselines to about 803/804 ms
with interference. This makes the sequential head-of-line risk measurable; it
does not accept production latency. Runs overlap other verification and are not
isolated benchmarks. Physical peaks, hostile saturation, parallel handlers,
hosted x64, default Rust-host removal and remaining security/staging gates stay
open. No fresh release build, full bootstrap or compiled-host load is claimed.
See `docs/native-service-soak.md` for workload bounds and exact reports.

### Exact Verifier Cancellation Forwarding

The repository launcher now forwards HUP, INT and TERM as received while waiting
for its verifier, rather than converting every cancellation to TERM. Three
subprocess regressions observe exact signal delivery, exit statuses 129/130/143,
child reaping and no Rust fallback. All 404 script tests pass on macOS and Linux
ARM64. Fresh real native command/site/failure/cancellation suites also pass on
both platforms with empty stderr and immediate idle/partial-request port rebind.
Evidence: `/private/tmp/oxide-exact-cancellation-{mac,linux}-selection.json`.
All 369 package checks, package formatting, diff checks and release audit of
existing source-matching artifacts pass. Logs use the same
`/private/tmp/oxide-exact-cancellation-` prefix.

Direct verifier-child signal forwarding is not escaped-descendant containment,
an uncooperative-verifier deadline or native service HUP acceptance. Hosted x64,
default Rust-host removal, physical/security/SLO and authenticity/race gates
remain open. No fresh full bootstrap, release build or compiled-host load is
claimed for this launcher-only change.

### Atomic Verifier Wrapper Publication

The verifier builder now stages a private executable wrapper and publishes it
with a no-overwrite hard link. Four deterministic race regressions prove that
late files, symlinks, directories and directory symlinks are preserved, with no
staging leftovers. All 401 script tests pass on macOS and Linux ARM64. Fresh
native verifier builds and image verification pass on both platforms; installed
wrappers are `0700`, with one link and no staging directory remaining.
Reports: `/private/tmp/oxide-wrapper-publication-{linux,mac}-verify.json`.
All 369 package checks, package formatting, diff checks and release audit of
existing source-matching artifacts pass. Verification logs use the same
`/private/tmp/oxide-wrapper-publication-` prefix.

This is final-entry publication protection only. Stable trusted parents remain
required; executable races, signatures, hosted x64, default Rust-host removal
and physical/security/SLO acceptance remain open. No fresh full bootstrap,
release build or compiled-host load is established by this shell-only change.

### Verifier Construction Refusal Guards

The native verifier builder now refuses symlinked compiler/image/bin paths,
malformed generated directories/programs and existing wrapper paths before
installation. Nine new refusal tests preserve foreign state. Fresh native
verifier construction and image verification pass on Linux and macOS ARM64.
All 397 script tests and 369 package checks pass, alongside formatting, diff
checks and release audit of existing matching artifacts. No fresh full runner,
bootstrap, release build or compiled-host load is claimed for this shell-only fix.
Reports: `/private/tmp/oxide-verifier-guard-{linux,mac}-verify.json` and logs.
These path preflights do not establish signed authenticity or live path-race
protection. Hosted x64, default Rust-host removal and physical/security/SLO
acceptance remain open. See `docs/native-backend-selection.md`.

### Linux CI Completion Validation Wired

The hosted Linux workflow now uses the same strict completion validator as the
local runner, via a flat-file CI layout adapter. Required native stages capture
their actual stderr; CI retains those diagnostics and the completion receipt.
Missing or inconsistent gate evidence cannot pass through a separate weaker CI
predicate. The adapter passes locally with copied accepted ARM64 evidence and
rejects missing reports/nonempty stderr without stdout, leaving originals intact.

All 388 script tests and 369 package checks pass, alongside formatting, diff
checks, workflow YAML parsing and release audit of existing matching artifacts.
Evidence: `/private/tmp/oxide-ci-completion-*`. No hosted workflow, fresh full
runner/bootstrap, release build or compiled-host load was executed for this
script/workflow milestone. Hosted x64, default Rust-host removal and
physical/security/SLO acceptance remain open.

### Completion Detail Validation

The Linux completion validator now checks all command/failure-preservation and
idle/partial-request SIGINT/SIGTERM cancellation records, including exact exit
codes, bounded shutdown and immediate rebind. Missing or failed detailed records
can no longer pass on summary booleans alone. It also requires site HEAD/recovery
evidence, exact recovered-handler counts and unchanged false capacity/SLO claims.
All 387 script tests and 369 package checks pass, alongside formatting, diff
checks and release audit of existing matching artifacts. The accepted Linux
ARM64 transcript passes read-only revalidation with the stricter rules.
No fresh full runner/bootstrap, release build or compiled-host load is claimed.
Evidence: `/private/tmp/oxide-completion-detail-linux.json` and matching logs.
Hosted x64, default Rust-host removal and production/security/SLO gates remain open.

### Integrated Linux Completion Evidence

A fresh expanded Linux ARM64 runner now passes bootstrap, verifier construction,
both optimized/sanitized process suites, full TCP/slow-client recovery, native
site/cancellation checks and concurrent soak in one sequence. Its new final
cross-report validator rejects missing/inconsistent evidence and emits a scoped
`completion.json`, while retaining false hosted and production acceptance.
Evidence reads are bounded and reject detectable replacement; this is not
signed provenance or protection against fabricated transcripts.

All 384 final script tests and 369 package checks pass, alongside formatting,
diff checks and release audit of existing source-matching artifacts. No fresh
release build or compiled-host load is claimed for this script-only milestone.
Evidence: `/private/tmp/oxide-completion-linux-evidence/run/` and matching logs.
Hosted x64, default Rust-host removal and physical/security/SLO gates remain open.

### Bounded Native Process Execution

Fresh independent Linux and macOS ARM64 runs pass all 64 optimized/ASan/UBSan
general-process checks: literal arguments, empty environment, cwd/descriptor
isolation, bounded capture, deadlines, residual-group cleanup and cancellation.
The verifier now checks native image consistency before compiler invocation and
uses the shared canonical compiler grant with Linux's fixed helper prefix.
The shared Linux runner retains this gate before admission/TCP/launcher/soak.
Runtime authority policy and ceilings are unchanged.

All 378 script tests and 369 package checks pass, alongside package formatting,
diff checks and release audit of existing matching artifacts. No fresh release
build, compiled-host load or complete runner/bootstrap execution is claimed for
this script-only milestone. Reports are
`/private/tmp/oxide-process-gate-{linux,mac}-final.json` with empty `.err` files.
Hosted x64, default Rust-host removal, escaped child containment, executable
races and physical/security/SLO acceptance remain open. See `docs/native-process.md`.

### Executable Admission On Linux ARM64

The admission verifier now checks local image integrity before compiler
invocation, emits structured evidence, and rejects missing/symlinked executable
directory grants in both optimized and sanitizer builds. The Linux fixture uses
the established canonical compiler grant and fixed helper prefix; runtime grant
policy and ceilings are unchanged. All 60 native admission checks pass on Linux
and macOS ARM64, and all 376 script tests and 369 package checks pass.
Package formatting, diff checks and release audit of existing source-matching
artifacts pass. No fresh release build, compiled-host load or complete runner
execution is claimed for this verification-script change.

The shared Linux runner now retains this gate before TCP/launcher/soak checks.
Evidence: `/private/tmp/oxide-admission-gate-{linux,mac}-final.json` and matching
logs. Manifest consistency is not signed authenticity; reports retain false
production and check-to-exec race acceptance. Hosted x64, default Rust-host
removal and physical/security/SLO gates remain open. See `docs/native-process.md`.

### Linux Native TCP Gate Passed

The shared Linux runner now includes native TCP verification rather than relying
only on selected-site checks and concurrent soak. Fresh Linux ARM64 evidence
passes all four absolute-deadline slow-client and four overlapping healthy-client
scenarios in optimized and ASan/UBSan default/service builds, plus the complete
bootstrap/verifier/launcher/soak sequence. All 374 script tests and 369 package
checks pass; formatting and release audit of existing matching artifacts pass.
No fresh release build or compiled-host load is claimed for this script-only
milestone. Evidence is `/private/tmp/oxide-tcp-gate-linux-evidence/final/`.
Hosted Ubuntu/x64, default Rust-host removal, sustained hostile traffic and
physical/security/SLO acceptance remain open. See `docs/native-service-soak.md`.

### Exclusive Native Evidence Directory

The Linux runner now acquires its final evidence directory with exclusive
`mkdir`, refusing a directory/file/symlink created during platform preflight
without touching foreign evidence. Its parent must already exist and remain
trusted; later path replacement and native executable races are not solved.
Five new regressions fail against the previous runner and pass with the fix.
Fresh full Linux ARM64 bootstrap/verifier/site/cancellation/soak gates pass with
mode-0700 evidence. All 372 script tests and 369 package checks pass, as do
package formatting and source-aware release audit of existing matching artifacts.
No fresh release build or compiled-host load is claimed for this shell-only
change. See `docs/linux-native-verification.md` for evidence and limitations.
Hosted x64, default Rust-host removal and physical/security acceptance remain open.

### Explicit Architecture Gate

Linux CI now requires the actual Node runtime to report x64 before package or
native verification, retaining platform/version metadata alongside its native
evidence. The standalone Linux runner supports `--expect-arch x64|arm64` and
refuses mismatches before creating its evidence directory. Neither mocked x64
unit coverage nor local ARM64 execution counts as hosted Ubuntu/x64 acceptance.
The workflow change has not been executed on a hosted runner; that gate remains
open, as do default Rust-host removal and physical/security acceptance.

The constrained ARM64 full Linux native runner passes both bootstrap generations,
trusted verifier, native site/cancellation checks and concurrent soak. An actual
x64 expectation on that ARM64 runtime is rejected before evidence creation.
All 367 final script tests and the 20 focused platform/runner cases pass on macOS
and Linux. Fresh package release passes all 369 checks and source-aware release
audit passes with existing matching load evidence, not a fresh load run.
Detailed scoped evidence is in `docs/linux-native-verification.md` and
`/private/tmp/oxide-platform-*`. This is not hosted x64 or production acceptance.

### Linux ARM64 Native Runner Passed

The backend now keeps local binding, frame finalization and argument transfer
out of line alongside the existing operand helpers. Their logic and all build
flags/resource ceilings are unchanged; the instruction tick remains unchanged.
The native differential/sanitizer corpus passes, including new deterministic
1024-instruction deadline-sampling checks. All 353 script tests pass on macOS
and Linux; all 369 package checks pass. Fresh VM lowering and macOS cold/image
bootstrap/export, image integrity and native launcher checks pass.

The full Linux ARM64 container runner passes both twenty-stage bootstrap/export
generations with exact regeneration and no Rust invocation, clearing the prior
image-backed deadline failure without a ceiling increase. Trusted verifier
construction, selected native commands/static-site/cancellation checks and an
8-client, 8,320-response soak pass. The soak includes intentional error responses;
RSS and descriptor samples remain stable. See
[Linux Native Verification](linux-native-verification.md) for evidence and scope.

This does not establish hosted Ubuntu/x64, independent cold compiler bootstrap,
physical resource/latency-SLO acceptance, default Rust-host removal, signatures
or live executable race protection. Production readiness remains incomplete.
Evidence: `/private/tmp/oxide-frame-*`. Earlier deadline/projection sections below
describe previous states, not the current ARM64 container result.

Fresh package release and source-aware audit pass, including exact compiler and
package bytecode reproduction, the 173-source/1,227,523-byte benchmark, installed
execution/self-reproduction and host ABI verification. Six fresh compiled-host
load requests pass with zero failures; model hydration was skipped and the owned
listener is stopped. Package formatting and diff checks pass. Repository-wide
Rust formatting remains non-clean from existing differences; no unrelated rewrite
was made. Release/audit logs: `/private/tmp/oxide-frame-release.log` and
`/private/tmp/oxide-frame-release-audit.log`.

### Native Pop And Load Build-Cost Reduction

Generated operand `pop` and local `load` now have explicit inlining boundaries
alongside `push`, with unchanged helper logic, compiler flags and resource
ceilings. The native differential/sanitizer corpus and all 353 script tests
pass. Fresh compiler/backend/entry C lowering passes the unchanged VM ceiling;
the cold-reference macOS twenty-stage bootstrap/export passes exact regeneration.
Fresh-image macOS twenty-stage bootstrap/export also passes; exported image
integrity and four real final-image native launcher build/run/refusal cases pass
without Rust fallback. An older-image attempt correctly fails changed-backend
tool regeneration and does not count as accepted evidence.

Fresh Linux ARM64 compilation passes at 31.90/7.90/40.69 seconds, reducing the
weighted image-backed build projection from roughly 250 to 201 seconds. This
is diagnostic improvement, not bootstrap or throughput acceptance: it remains
above the 180-second deadline, and Linux second-generation/verifier/site/soak
gates stay open. Evidence: `/private/tmp/oxide-pop-load-*`. See
[Generated Native Execution](native-c-backend.md) and
[Linux Native Verification](linux-native-verification.md).

Fresh package release and final source-aware audit pass: 369 checks, exact
compiler/package bytecode reproduction, the 173-source/1,227,445-byte benchmark,
installed execution/self-reproduction and host ABI verification. Six fresh
compiled-host load requests pass with zero failures; model hydration was skipped
and the owned listener is stopped. Package formatting and diff checks pass.
Repository-wide `cargo fmt --check` remains non-clean across existing Rust code;
no unrelated formatting rewrite was made. Accepted release logs are
`/private/tmp/oxide-pop-load-release.log` and
`/private/tmp/oxide-pop-load-release-audit-final.log`. Earlier audits taken before
release completion rejected stale evidence and are not accepted proof.

### Bootstrap C Build Cost Measured

A new image-bound diagnostic profiles exact compiler/backend/entry C and verifies
the profiler snapshots against image evidence. It projects the current six/eight
build schedules without admitting or executing diagnostic binaries, changing
flags/deadlines or claiming bootstrap acceptance. Thirteen focused cases bring
the full script suite to 353, all passing on macOS and Linux ARM64.

Repeated Linux sampling projects roughly 250 seconds of C compilation alone for
image-backed bootstrap; macOS projects roughly 126 seconds. These are weighted
single-build samples, not actual bootstrap durations or isolated capacity
acceptance. They exclude other work and overlapped package verification. The
observed Linux second-generation deadline failure remains open; reducing native
C compilation cost is next, without increasing ceilings. No fresh native export,
site/soak or production readiness is claimed. See
[Linux Native Verification](linux-native-verification.md). Evidence:
`/private/tmp/oxide-bootstrap-cost-*`.

Fresh package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source benchmark and installed execution/self-reproduction
with host ABI. Existing source-matching load evidence passes audit; no fresh load
or AI hydration was run. Format, JavaScript syntax and diff checks pass. Logs:
`/private/tmp/oxide-bootstrap-cost-release.log` and
`/private/tmp/oxide-bootstrap-cost-release-audit.log`. Diagnostic containers were
removed and no verification service was started.

### Native Export Strip Selection

Linux export resolves the fixed strip alias to a regular non-symlink system
executable before granting it, with unchanged native admission and macOS
selection. No PATH fallback, caller override or new authority is introduced.
All 340 script tests pass on macOS and Linux ARM64; 190 normal/sanitized native
process cases pass on macOS, including strip-symlink refusal preserving entry
bytes/inode. Fresh macOS twenty-stage bootstrap/export, image verification and
four actual launcher checks pass.

Actual Linux reference-seeded twenty-stage bootstrap/export now passes exact
regeneration without Rust and produces a seed image. This is not independent
cold bootstrap or production acceptance. Further Linux image-backed, verifier,
site and soak outcomes are recorded separately. See
[Linux Native Verification](linux-native-verification.md). Evidence:
`/private/tmp/oxide-strip-grant-*`.

The Linux image-backed second-generation bootstrap hits the existing native
execution deadline before report/export completion. No ceiling is increased;
the runner does not reach verifier/site/soak gates. Combined seed/bootstrap cost
must be measured and reduced before those gates can pass. First-generation export
is not full Linux or production acceptance, and default Rust removal remains open.

Separate Linux seed-image checks pass image integrity verification, four actual
launcher cases and 190 normal/sanitized native process cases, including canonical
strip execution and symlink refusal. They do not replace the failed second
bootstrap or the unexecuted verifier/site/soak gates. Log:
`/private/tmp/oxide-strip-grant-linux-smoke.log`.

Fresh package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source benchmark and installed execution/self-reproduction
with host ABI. Existing source-matching load evidence passes audit; no new load
or AI hydration was run in this Node-only milestone. Format, syntax and diff
checks pass. Logs: `/private/tmp/oxide-strip-grant-release.log` and
`/private/tmp/oxide-strip-grant-release-audit.log`. Owned Linux containers were
removed; no verification service was started in this milestone.

### Bootstrap Linux Lookup Policy Integrated

Native stage/seed/loop/tool builds now use fixed `-B/usr/bin/` on Linux; report
construction and native/Node evidence validation enforce the matching flags.
macOS flags, environment isolation, admission and ceilings are unchanged.
All 320 script tests pass on macOS and Linux ARM64. On macOS, 188 normal/sanitized
process checks, 94 native evidence checks and twenty image-backed bootstrap stages
pass. Cross-platform synthetic policy checks are not Linux execution acceptance.

Actual Linux preflight, tests, twenty bootstrap stages and report construction
pass; export then rejects the symlink `/usr/bin/strip` at process grant admission.
No Linux export or subsequent image/site/soak acceptance is claimed. Fixed strip
alias selection is next, without weakening native symlink refusal. Independent
cold bootstrap, hosted x64, staging/security/resource gates and default Rust
removal remain open. See [Linux Native Verification](linux-native-verification.md).
Evidence: `/private/tmp/oxide-bootstrap-prefix-*`.

A separate report-only Linux ARM64 run passes all twenty stages, exact
regeneration and native report validation with the new flags, without Rust
invocation or image export. Fresh local package load evidence passes six
requests with zero failures; the temporary service was stopped. Model hydration
was skipped, and native site/soak or staging acceptance is not claimed.

Fresh package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source (1,227,393-byte) benchmark and installed execution,
self-reproduction and host ABI verification. Audit accepts the refreshed
source-matching six-request load report. Format, JavaScript/shell syntax and diff
checks pass. Logs: `/private/tmp/oxide-bootstrap-prefix-release.log` and
`/private/tmp/oxide-bootstrap-prefix-release-audit.log`.

### Bootstrap Compiler Grants Canonicalized

Linux bootstrap transport and native setup-tool builds now select the canonical
system compiler with fixed alias/directory rules and regular/non-set-id checks.
macOS selection and native executable admission are unchanged. Twenty selector
tests and one setup-grant regression bring the script suite to 316, all passing
on macOS and Linux ARM64. Isolated rejection fixtures include the new dependency.

All twenty image-backed native bootstrap stages pass on macOS with exact
regeneration and no Rust invocation. No new image is exported in this step.
Native stage flags/report policy and limits remain unchanged; full Linux
bootstrap/image acceptance remains open. Evidence:
`/private/tmp/oxide-bootstrap-alias-*`. See
[Linux Native Verification](linux-native-verification.md).

Actual Linux reference-seeded bootstrap progresses through compiler grant
admission to the native stage loop, then fails with GCC's `cannot find 'ld'`.
The unchanged empty-environment C11/O2 stage flags remain the next coordinated
builder/report-policy migration. No Linux report/image is accepted or exported;
the isolated container was removed after saving diagnostics.

Fresh package release and release audit pass: 369 checks, exact compiler/package
bytecode reproduction, the 173-source benchmark and installed execution,
self-reproduction and host ABI verification. Audit accepts existing
source-matching load evidence; no fresh load or AI hydration was run. Logs:
`/private/tmp/oxide-bootstrap-alias-release.log` and
`/private/tmp/oxide-bootstrap-alias-release-audit.log`.

### Linux Launcher Compiler Alias Selection

The launcher now resolves the fixed Linux compiler alias in an empty environment
and grants only a non-symlink regular executable directly under `/usr/bin`.
macOS selection and native grant admission remain unchanged. Eight resolver
regressions plus deterministic private-umask publisher fixtures bring the script
suite to 295, all passing on macOS and Linux ARM64 under umask `077`.

A focused actual-launcher smoke covers run/build, published execution and
existing-output preservation; four cases pass on both platforms. Test images are not
verified exports. See [Linux Native Verification](linux-native-verification.md).
Bootstrap policy, full Linux image/site/soak/package verification, hosted x64,
staging/security/physical limits and default Rust removal remain open.

Fresh macOS image-backed bootstrap/export passes all twenty stages with exact
regeneration. The exported `/private/tmp/oxide-linux-alias-export` image passes
manifest/payload verification and the four-case launcher smoke. CI now runs this
focused smoke and retains its report; hosted Linux execution is not claimed.
Native evidence: `/private/tmp/oxide-linux-alias-*`.

Fresh package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source benchmark and installed execution/self-reproduction
with host ABI. Existing source-matching load evidence passes audit; no new load
or AI hydration was run in this milestone. Format, shell/JavaScript syntax,
workflow smoke/report wiring and diff checks pass. Release logs are
`/private/tmp/oxide-linux-alias-release.log` and
`/private/tmp/oxide-linux-alias-release-audit.log`.

### Native Application GCC Lookup Integrated

The source and bytecode application builder now adds fixed `-B/usr/bin/` lookup
on Linux while preserving empty compiler-child environments, grants, admission
and existing time/output ceilings. macOS flags and conditional Linux crypto
linking are unchanged. The native smoke checks exact argv on both platforms and
rejects environment leakage in its compiler fixture.

All 286 script tests pass on macOS and actual Linux ARM64, including the 18
previously failed launcher cases; 72 optimized/sanitized native build cases pass
on both platforms, using an explicit canonical compiler grant on Linux. See
[Linux Native Verification](linux-native-verification.md).
Bootstrap builders, image report policy and the Linux runner preflight still
need a coordinated flag migration. No Linux image or production acceptance is
claimed, and default Rust removal remains incomplete.

All twenty macOS image-backed native bootstrap stages pass exact current entry
regeneration without Rust invocation. Linux native smoke found a separate compiler
alias admission failure: `/usr/bin/cc` is a symlink. Canonical compiler grants are
verified without weakening symlink refusal; the installed launcher's fixed
compiler alias remains an open Linux gate. Evidence: `/private/tmp/oxide-linux-builder-*`.

Fresh release passes all 369 package checks, exact compiler/package reproduction,
the 173-source benchmark and installed execution/self-reproduction/host ABI.
The first source-aware audit rejected stale load evidence; a fresh owned
compiled-host server passed six requests with zero failures and the repeated
audit passes. Model hydration was skipped; the owned server was stopped.
Format, JavaScript syntax and diff checks pass. Initial audit failure is retained
in `oxide-linux-builder-release-audit.log`; accepted audit is
`oxide-linux-builder-release-audit-final.log` under `/private/tmp/`.

### Linux GCC Lookup Candidate Verified

An explicit Linux-only profiler mode appends `-B/usr/bin/` without inheriting
environment variables or increasing limits. Both generated compiler/backend C
references compile with no diagnostics on the pinned Linux ARM64 GCC toolchain;
the unchanged baseline still fails to find `ld`. Sixteen focused tests pass on
macOS and Linux; all 286 host script tests pass. Reports and integration scope
are in [Linux Native Verification](linux-native-verification.md).

Fresh host release and source-aware audit also pass: 369 package checks, exact
compiler/package bytecode reproduction, 173-source benchmark, installed execution,
self-reproduction and host ABI. Evidence: `/private/tmp/oxide-linux-prefix-*`.
Formatting, JavaScript syntax and diff checks pass.

This is diagnostic evidence only: executables are removed without running or
admitting them, and native flags/report policy remain unchanged. Platform-specific
build/provenance integration and the full Linux bootstrap/site/soak gate are next.
Linux acceptance, default Rust removal and production readiness remain incomplete.

### Linux Gate Executed And Failed

Docker Desktop now provides a local Linux ARM64 runtime. An isolated source-only
container using a pinned official Node 22/Debian image ran the initial 277-test
snapshot: 259 pass, 18 native launcher cases fail because GCC 12.2 cannot find
`ld` under the required empty environment. A minimal C11/O2 probe reproduces the
failure. This is observed Linux evidence, not a successful platform acceptance.

Added `scripts/linux-native-check.sh`, a minimal compiler probe and six runner
guard tests. The runner now fails at the clean-environment toolchain preflight,
retains diagnostics/version/kernel data, and only proceeds to bootstrap/export,
selected-native site and concurrent soak gates if it passes. Failed reports are
preserved; the two owned verification containers were removed. See
[Linux Native Verification](linux-native-verification.md).

All 283 host script tests and 369 package checks pass. Fresh host release/audit
pass exact reproduction, the 173-source benchmark, installed self-reproduction
and host ABI. Format, shell syntax and diff checks pass. Host evidence:
`/private/tmp/oxide-linux-gate-*`; Linux evidence:
`/private/tmp/oxide-linux-native-evidence/` and
`/private/tmp/oxide-linux-toolchain-evidence/`.

Next: define explicit compiler/linker resolution under the empty-environment
contract, then repeat the full Linux gate. No runtime contract, compiler flags,
limits or source compiler was changed to bypass failure. No new accepted Linux
image, independent cold bootstrap, default Rust removal or production readiness
is claimed. Hosted Ubuntu/x64 and other production gates remain open.

### Bootstrap C Reads Bound To Admitted Descriptors

Setup-tool C reads now use non-following/non-blocking descriptors, compare opened
device/inode/mode/link count/size against preflight, and read no more than the
reference length. Post-read descriptor metadata and path identity must still
match. Descriptors close on success and failure. Eight deterministic regressions
replace paths with files/symlinks/FIFOs, mutate during read, inject read failure
and exercise partial reads. All 29 focused tests pass. This closes the tested
preflight-to-read path substitution cases without relying on race timing.

All twenty image-backed bootstrap stages pass locally, including exact
compiler/driver/entry regeneration and nested-import execution with no Rust
launcher invocation. All 277 script tests, 369 package checks, fresh release/
exact reproduction/173-source benchmark/installed self-reproduction/host ABI and
release audit pass. Format, JavaScript syntax and diff checks pass. Evidence:
`/private/tmp/oxide-tool-bound-read-*`. See
[Native Bootstrap Stage Execution](native-bootstrap-process.md).

No compiler/runtime change, ceiling increase or new exported compiler image.
The descriptor does not freeze concurrent writes or reserve directory entries;
executable leases, check/exec races, physical/security, Linux/staging, capacity
and default Rust removal remain open. Production readiness remains incomplete.

### Bootstrap Tool Snapshot Admission Hardened

Before reading generated tool C, the bootstrap adapter now requires a regular,
single-link, non-set-id file with positive size matching the independent reference
minus its emission newline. Symlinks, directories, FIFOs, hard links and invalid
sizes reject before reading. Executable admission also requires one link.
Eight new regressions bring the focused suite to 21 tests; the FIFO oracle runs
in a bounded subprocess, while equal-size altered C still fails exact comparison.

All twenty image-backed bootstrap stages pass on local macOS ARM64 against the
unchanged arity-tail image, including exact compiler/driver/entry regeneration
and source/nested-import execution without Rust launcher invocation. All 269
script tests, 369 package checks, fresh release/exact reproduction/173-source
benchmark/installed self-reproduction/host ABI and release audit pass. Format,
JavaScript syntax and diff checks pass. Evidence: `/private/tmp/oxide-tool-snapshot-*`.
See [Native Bootstrap Stage Execution](native-bootstrap-process.md).

No compiler/runtime changes, raised limits or newly exported compiler image.
Metadata preflight does not atomically bind reads or executions to checked inodes;
leases, concurrent replacement, physical/security, Linux/staging, capacity and
default Rust removal remain open. Production readiness remains incomplete.

### Native Soak Latency Evidence Accepted Locally

The native resource soak now records monotonic connection-start-to-response-EOF
latencies separately for healthy, missing-route, malformed-request and recovered
handler-failure responses. Each category requires 2,080 exact validated responses
and reports count/minimum/nearest-rank p50/p95/p99/maximum. Three new oracle tests
cover numeric sorting, percentile boundaries, immutability, precision and invalid
measurements. Both existing CI soak artifacts retain the summaries.

Final macOS ARM64 sequential/eight-client runs each pass 8,320 requests and 2,080
handler recoveries with four descriptors in all 65 samples, 464 KiB sampled RSS
growth, clean shutdown and immediate port rebinding. Healthy p50/p99 are
0.604/2.420 ms sequential and 4.861/10.350 ms with eight clients. These single-run
measurements do not accept a production SLO or concurrent handler capacity.
See [Native Service Resource Soak](native-service-soak.md#per-request-latency-evidence).

All 261 script tests, 369 package checks, fresh release/exact reproduction/
173-source benchmark/installed self-reproduction/host ABI and release audit pass.
Format, JavaScript syntax and diff checks pass. Evidence:
`/private/tmp/oxide-soak-latency-*`. Compiler/runtime sources and limits are
unchanged; no new image/bootstrap is claimed. Linux/staging, hostile slow-client
capacity, physical/security, AI and default Rust removal remain open. Production
readiness remains incomplete.

### Platform Coverage And Failure Evidence Expanded

The macOS/Linux workflow now runs `node --test scripts/*.test.mjs` rather than a
hand-maintained subset, bringing all 258 current script tests into the configured
platform gate. Native evidence upload runs with `always()`. Missing reports remain
an error after successful preceding checks; failed/cancelled jobs warn instead,
so available partial reports can be retained without obscuring the original failure.
The upload list now includes previously omitted seed-bootstrap, process-admission
and compiler-build reports. Structured local YAML checks confirm both platforms,
the full-suite command, conditional missing-file policy and coverage of all 25
JSON reports generated by the native bootstrap step.

The exact expanded test command passes locally. All 369 package checks, fresh
release/exact reproduction/173-source benchmark/installed self-reproduction/host
ABI and release audit pass. Format and diff checks pass. Evidence:
`/private/tmp/oxide-platform-evidence-*`. No compiler/runtime change or new native
bootstrap is claimed. Hosted upload behavior has not been executed here.

The local Docker executable exists but its daemon is unavailable, so no Linux
acceptance is claimed. Platform/staging, physical/security, capacity, independent
cold bootstrap and default Rust removal remain open. Production readiness remains
incomplete.

### Verifier Installation Destination Refusal Accepted Locally

The standalone verifier build helper now rejects existing destination files,
directories and symlinks (including dangling links) before compiler execution.
Six new focused tests prove refusal without compiler invocation, preservation of
installed program/launcher bytes, inodes and modes, and acceptance of new absolute
and relative paths with spaces. CI includes them in its platform suite.
The previous documentation incorrectly attributed refusal to the build adapter;
it now names the helper preflight and its race limitations explicitly.

A real native verifier builds at
`build/install/native-verifier-new-destination-2026-10-09`; reuse rejects with
both executable artifacts unchanged. That verifier passes the full repository
native-command/failure/cancellation/static-site smoke. All 258 script tests,
369 package checks, fresh release/exact reproduction/installed self-reproduction/
host ABI and release audit pass. Format, shell/JavaScript syntax, workflow YAML
and diff checks pass. Evidence: `/private/tmp/oxide-verifier-destination-*`.
See [Standalone Native Image Verifier](native-image-verifier-tool.md).

This prevents accidental installation reuse, not exclusive destination reservation,
two-file crash-safe publication, concurrent replacement, signatures or default
Rust removal. No compiler/runtime change or new compiler bootstrap is claimed.
Production readiness remains incomplete.

### Native Source-Mode Static Site Accepted Locally

The verified repository `bin/oox serve` path compiles a routed site with explicit
runtime source grants and HTML/CSS asset grants. Five exact HTTP exchanges pass:
homepage GET, HEAD with correct length and no body, stylesheet GET, a 404 for an
existing but ungranted routed file, and healthy homepage recovery after denial.
The full router/application/file-response/transport stack runs and exits cleanly.
CI retains the new `staticSite` evidence in its existing native-selection report.
See [Native Backend Selection](native-backend-selection.md#source-mode-static-site).

All 252 script tests, 369 package checks, fresh release and release audit pass,
including exact compiler/package reproduction, the 173-source benchmark,
installed self-reproduction and host ABI. Format, JavaScript syntax and diff
checks pass. Evidence: `/private/tmp/oxide-native-site-*`.
No compiler/runtime change or new bootstrap claim. This is a bounded local site
workflow regression, not a deployed personal site, PHP interpretation, hot reload,
TLS, Linux/staging, hostile capacity, physical/security or default Rust removal.
Production readiness remains incomplete.

### Selected Native Source Rejection And Recovery Accepted Locally

The real repository-launcher smoke now rejects unresolved-function source through
`compile`, `run` and `build`, comparing status, signal and both output streams
exactly with the accepted native image's direct invocation. All three exit 1.
Existing executable bytes, inode, mode and output directory entries survive;
the executable still runs and a subsequent valid compilation reproduces exact C.
CI retains the three failure records and recovery result in its existing smoke
report. See [Native Backend Selection](native-backend-selection.md#rejected-source-and-recovery).

All 252 script tests and 369 package checks pass. Fresh release and release audit
pass, including exact compiler/package reproduction, the 173-source benchmark,
installed self-reproduction and host ABI. Formatting, JavaScript syntax and diff
checks pass. Evidence: `/private/tmp/oxide-native-failure-*`.
No compiler/runtime changes or new bootstrap claim. This accepts source rejection
and recovery, not crash durability, concurrent publication, Linux/staging,
check/exec races, physical/security, capacity, AI or default Rust-host removal.
Production readiness remains incomplete.

### Verified Native Service Cancellation Accepted Locally

The real repository-launcher smoke passes four persistent-service cancellation
cases: SIGINT/SIGTERM, idle/accepted partial request. Each first serves exact
healthy TCP bytes. Active cases require an application-produced acknowledgement
before signalling and observe EOF with only that acknowledgement, never a final
success response. Exit codes are 130/143, diagnostics are empty and all listener
ports immediately rebind. Final local timings are about 3 ms idle and 1,003 ms
active, consistent with the unchanged one-second connection deadline plus cleanup.
Test shutdown uses
monotonic timing and an owned-process-group watchdog, not new runtime limits.

All 252 script tests and 369 package checks pass. Fresh release passes exact
compiler/package reproduction, installed self-reproduction/host ABI and six
default compiled-host load requests with zero failures. Format, JavaScript syntax
and diff checks pass. CI retains the four raw cancellation records in the existing
native-selection smoke report. See
[Native Backend Selection](native-backend-selection.md#real-service-cancellation).
Evidence: `/private/tmp/oxide-native-signal-*`.
Final release audit passes; all owned verification processes have exited.

No compiler/runtime changes or new image/bootstrap claim. This accepts a local
launcher/service lifecycle regression, not crash durability, hostile-load capacity,
physical/security, Linux/staging, AI or default Rust-host removal. Not production
readiness.

### Empty Native Selection Fails Closed

Repository backend selection now distinguishes absent variables from exported
empty values. Any present `OOX_NATIVE_IMAGE`, `OOX_NATIVE_VERIFIER` or
`OOX_NATIVE_MANIFEST_SHA256` enters native validation; incomplete or empty settings
cannot silently select Rust. Unset all three variables to use the default engine.
Seven added regression cases prove that neither lone empty/nonempty settings nor
three empty settings execute the marker Rust engine. All 26 focused tests and
252 script tests pass. The real image smoke passes all six native commands,
exact TCP response/clean service exit and explicit empty-selection rejection.

Fresh release/audit pass: 369 package checks, exact compiler/package reproduction,
173-source benchmark, installed self-reproduction/host ABI and six default
compiled-host load requests with zero failures. Formatting, shell syntax and diff
checks pass. The owned listener is stopped. See
[Native Backend Selection](native-backend-selection.md).
Evidence: `/private/tmp/oxide-native-empty-selection-*`.

This is selection hardening, not compiler/runtime migration or a new native
bootstrap. Default Rust-host removal, check/exec races, physical/security,
Linux/staging, capacity and AI acceptance remain open. Not production readiness.

### Verified Native Backend Opt-In Accepted Locally

Repository `bin/oox` now accepts explicit native image/verifier/trusted-manifest
selection through three environment variables. The independently trusted verifier
must admit the pinned manifest and return its exact receipt before candidate
execution. Invalid configuration, verifier failure, symlinked executables and
unsupported commands reject without Rust fallback. Arguments/caller cwd and
command status are preserved; verifier cancellation is forwarded and reaped.

All 19 focused tests and the full 245-test script suite pass. Real accepted-image
checks pass for bytecode/compile/lower/run/build/serve, including exact TCP response
and clean service exit, wrong-digest rejection and tampered-launcher rejection
before execution. Fresh release passes 369 package checks, exact reproduction,
installed self-reproduction/host ABI and six default compiled-host load requests
with zero failures. Format/syntax/workflow YAML/diff checks pass. CI configures
native-selection tests and uploads the smoke report on macOS and Linux.
Final release audit passes; all owned verification processes have exited.
See [Native Backend Selection](native-backend-selection.md).
Evidence: `/private/tmp/oxide-native-select-*`.

The accepted compiler image remains `build/install/native-arity-tail-2026-10-09`;
no compiler/runtime change or new bootstrap is claimed. This is workspace opt-in,
not default Rust-host removal or package lifecycle migration. Check/exec races,
signatures, physical/security, Linux/staging, capacity and AI gates stay open.
This is not production readiness.

### Shared Argument Scanner Accepted Locally

The compiler shares identical qualified/unqualified identifier argument handling.
Thirty-three differential cases preserve arity and cursor consumption. All 139
compiler tests pass (two diagnostics ignored), including native C execution;
all 226 script tests pass. Combined-entry compilation uses 49,909,875 instructions
under the unchanged 50-million ceiling, saving 34,933 and leaving only 90,125
(about 0.18%). HTTP compilation uses 26,448,826 instructions.

Fresh release passes 369 package checks, exact artifact reproduction, installed
self-reproduction/host ABI, six load requests and final audit. The new macOS ARM64
image `build/install/native-arity-tail-2026-10-09` passes twenty image-backed
bootstrap stages, exact regeneration, 66 optimized/sanitized publication cases,
relocation, installed self-build and the 1,033-case optimized/sanitized image
verifier corpus. See
[Compiler Budget Optimization](compiler-budget-optimization.md).
Evidence: `/private/tmp/oxide-arity-tail-*`.

The margin remains thin. VM-generated cold references do not prove independent
zero-Rust bootstrap; physical/security, Linux/staging, capacity and default
Rust-host removal remain open. This is not production readiness.

### Mixed Slow And Healthy Client Recovery Accepted Locally

Four optimized/ASan/UBSan default/service scenarios pass in the full native TCP
suite: a complete healthy request starts while an incomplete header is trickled,
the unchanged absolute deadline closes the slow peer, and the same server emits
the exact healthy response with correct two-request counters. Slow closure occurs
at about 1,001 ms; healthy responses finish within 1.65 ms afterward in this run.
Reports retain client-connection/closure timing and profile/sanitizer evidence.
All 226 script tests pass. See
[Native Service Resource Soak](native-service-soak.md#mixed-slow-and-healthy-clients).
Fresh release and final audit pass, including all 369 package checks, exact
artifact reproduction and installed self-reproduction/host ABI. All owned
verification processes have exited.
Evidence: `/private/tmp/oxide-mixed-client-*`.

This verification-only change reuses the accepted receipt image without runtime/
quota changes or a new bootstrap. It covers two overlapping clients, not sustained
hostile capacity, parallel handlers, latency SLOs or default Rust-host removal.
Linux/staging and the remaining physical/security/AI gates stay open.
This is not production readiness.

### Bounded Concurrent-Client Soak Accepted Locally

The native HTTP resource soak adds an optional eight-client mode with bounded
workers, exact request coverage, failure settlement and owned socket cleanup.
All 8,320 requests pass over 38,773 ms, including 2,080 recovered handler failures.
All 65 samples retain four server descriptors; RSS grows by 464 KiB to a maximum
19,296 KiB. Clean shutdown and immediate port rebinding pass. The refactored
sequential mode also passes, observing one socket versus eight in concurrent mode.
All 225 script tests, 369 package checks, fresh release/exact artifact reproduction,
installed self-reproduction/host ABI and final audit pass. All owned verification
processes have exited. CI runs and uploads both modes. See
[Native Service Resource Soak](native-service-soak.md#bounded-concurrent-clients).
Evidence: `/private/tmp/oxide-concurrent-soak-*`.

This reuses `build/install/native-receipt-2026-10-09` without runtime/quota changes
or a new bootstrap. It verifies bounded queued clients and post-batch retention,
not parallel handlers, peak RSS, hostile slow-client capacity or latency SLOs.
Linux/staging, physical enforcement, default Rust-host removal and remaining
production gates stay open. This is not production readiness.

### Slow-Client Deadline Recovery Verified On macOS ARM64

The full native TCP suite now verifies incomplete-header trickles every 100 ms
against the unchanged 1,000 ms absolute connection deadline. All four default/
service, optimized/ASan/UBSan scenarios pass: the incomplete request produces no
response, closes on deadline despite ongoing bytes, and the same server then
serves a healthy request with exact wire bytes and correct counters. All 222
script tests pass, including timing-oracle negative controls. See
[Native Service Resource Soak](native-service-soak.md#slow-client-deadline-recovery).
Fresh release and final audit pass, including all 369 package checks, exact
compiler/package bytecode reproduction and installed self-reproduction/host ABI.
All owned verification children have exited.
Evidence: `/private/tmp/oxide-slow-client-*.log`.

This verification-only change reuses `build/install/native-receipt-2026-10-09`;
it does not change runtime quotas or claim a new native bootstrap. The sequential
server still has head-of-line blocking; concurrent hostile-load capacity, Linux,
physical enforcement, default Rust-host removal and other production gates remain
open. This is not production readiness.

### Native Publication Receipt Integrity Accepted On macOS ARM64

Whole-snapshot receipt comparison rejects trailing/duplicate data, blank lines,
missing LF, CRLF, NUL and empty receipts before executable publication. Rejected
replacement preserves an existing executable's bytes and inode. Thirty component
and 66 full-entrypoint optimized/sanitized cases pass. The new image
`build/install/native-receipt-2026-10-09` passes twenty image-backed bootstrap
stages with exact regeneration and no Rust launcher invocation, relocation/native
commands/self-build and 1,033 optimized/sanitized image-verifier cases.

The dedicated budget test passes at 49,944,808 VM instructions, leaving only
55,192 below the unchanged ceiling. All 221 script tests, 369 package checks,
fresh release/exact artifact reproduction, installed self-reproduction/host ABI
and release audit pass. Six compiled-host load requests have zero failures;
hydration was skipped and the listener is stopped. See
[Native Publication Receipt Integrity](native-publication-receipts.md).
Evidence: `/private/tmp/oxide-publication-receipt-*.log`.

This does not authenticate receipt producers or solve directory races, retained
leases or crash durability. Default Rust-host removal, cold-bootstrap independence,
physical enforcement, signatures, Linux/staging and AI gates remain open.
No new cold bootstrap was run for this change. This is not production readiness;
the earlier snapshots below remain historical evidence.

### Native Bootstrap Deadline Gate Closed On macOS ARM64

A push-only C inlining boundary preserves runtime guards/charging while reducing
generated-C optimization cost. The image `build/install/native-push-2026-10-09`
passes cold and image-backed twenty-stage bootstrap, exact regeneration, fifty
optimized/sanitized full-entrypoint build/publication cases, relocation/native
installed commands/self-build and all 1,033 optimized/sanitized image-verifier
cases. Both bootstrap runs keep existing deadlines; no ceiling or equality gate
was relaxed. Cold references were explicitly regenerated through existing VM
harnesses, so cold-bootstrap independence is not claimed.

Sixteen native-focused unit tests, the unchanged compiler budget test (49,942,485
instructions), 221 script tests, 369 package checks, fresh release, installed
self-reproduction/host ABI and source-aware release audit pass. Fresh compiled-host
load has six requests and zero failures; hydration was skipped and the listener
is stopped. See [Generated Native Execution](native-c-backend.md) and
[Native Build Publication](native-build-publication.md). Evidence uses
`/private/tmp/oxide-push-boundary-*.log`.

Default Rust-host removal, Linux acceptance, physical resource enforcement,
signatures, live-directory races and remaining hardening/AI gates remain open.
This is not production readiness. Earlier failed attempts below are historical.

### Native Build-Time Diagnosis

The new diagnostic-only profiler preserves fixed C build flags and bounded child
execution, records source digests and monotonic timings, and removes all scratch
executables. Thirteen focused regressions and all 221 script tests pass. Isolated
compiler/backend/entrypoint builds take 20.33/3.67/37.34 seconds; extrapolating
their two bootstrap generations suggests about 123 seconds in six C builds,
before other work. This does not pass the native bootstrap's 180-second gate or
accept a new image. Next: reduce generated-C build cost, then repeat native image
acceptance. See [Native Build Profiling](native-build-profiling.md).
Fresh package release and source-aware audit also pass, including all 369 package
checks, exact bytecode reproduction and installed self-reproduction/host ABI.

### Compiler Budget Gate Reopened

Grouped exact builtin signature tables and short character prefilters reduce
compiler scan work without changing production ceilings. The dedicated budget
test passes the combined entrypoint at 49,941,939 VM instructions and the HTTP
application at 26,450,019. The entrypoint's roughly 0.12% headroom is narrow;
the instruction gate alone is not native image acceptance. See
[Compiler Budget Optimization](compiler-budget-optimization.md). Earlier failed
attempts below remain historical evidence, not the current budget-test result.

Fresh package release and its source-aware final audit now pass, including 369
package checks, exact artifact reproduction, installed self-reproduction and
host ABI. All 138 compiler unit tests and 208 script tests pass, as do seventeen
native driver assertions and six compiled-host load requests with zero failures.
Security has zero warnings and the listener is stopped. Native image acceptance
is still open: after refreshing a stale compiler C reference through the unchanged
accepted native backend, the isolated bootstrap retry reached entrypoint
generation but exceeded its unchanged 180-second execution deadline. No image
was exported and all owned children are stopped. Last accepted image:
`build/install/native-report-2026-10-09`. Next: reduce bootstrap build time, then
repeat native image, publication and relocation gates. Post-bootstrap package
release audit remains green; this is not production readiness or zero-Rust completion.

### Frontend Budget Progress: Release Still Blocked

Caller-owned statement buffers, iterative condition-header scans and cached
builtin/missing arities let an updated standalone native frontend compile the
full current entrypoint under unchanged native limits. Focused source/bootstrap
VM regression checks pass. A temporary instrumented probe completes at about
79.5 million native instructions; lexing and static validation also contribute
substantially, so body emission is not the sole established bottleneck.

Fresh release verification still fails package self-compilation at the unchanged
50-million VM limit. No new image or release is accepted; the last accepted image
remains `build/install/native-report-2026-10-09`. See
[Native Build Publication](native-build-publication.md) for the diagnostic seed
bridge and residual gates. Logs: `/private/tmp/oxide-statement-buffer-*.log`.
All 369 package checks and 208 script tests pass, with 173 sources typechecked,
eleven native regression assertions, formatting/diff checks and zero security
warnings. Release audit rejects seven stale/incomplete evidence gates. These
results do not establish a fresh accepted release or production readiness.

### Native Build Publication Draft: Not Accepted

Native modes now implement exclusive destination creation and receipt-bound
executable publication. The launcher delegates final creation/publication through
fixed internal grants and rejects missing/contaminated acknowledgements without
a shell fallback. Component verification passes fourteen optimized/sanitized cases
using the exact production dispatch prefix. All 208 script tests pass, including
three new publication acknowledgement failures. Typecheck, formatting and syntax
checks pass. See [Native Build Publication](native-build-publication.md).

Full-entrypoint native self-compilation exceeds the unchanged instruction budget;
the unchanged accepted entrypoint passes with the same grants. A diagnostic phase
probe reaches body emission before failure. Guard consolidation and fewer message
declarations did not resolve it. The full native compiler-build test remains a
failing acceptance gate, rather than using a host fallback or raising a ceiling.
No native publication image is exported or accepted. The last accepted image is
still `build/install/native-report-2026-10-09`. Logs:
`/private/tmp/oxide-native-build-publication-*.log` and
`/private/tmp/oxide-publication-phase.log`.

Next: remove the native frontend body-emission bottleneck and repeat full native
build/bootstrap/image checks. Snapshot identity is not a cross-invocation lease;
failed publication can leave a created directory or committed unacknowledged file.
Default Rust-host removal and the broader production gates remain open.

Package release also fails building `oox-native.oox`: the bootstrap artifact VM
exhausts 50 million instructions in `bytecodeBodyStatement:` during class/message
body emission. Release audit returns six failures, including stale benchmark/load
digests and the older installation/runtime boundary. Security passes with zero
warnings. No fresh image/release or load run is accepted for this draft; the
previous milestone's green release does not certify these changed sources.

### Native Bootstrap Report Construction Accepted Locally

The native image tool now constructs all thirty bootstrap report fields from
explicitly granted input snapshots and raw measured receipts. It verifies all
fourteen input digests, retains actual fingerprints once, derives artifact sizes,
sets fixed boundary/build/claim fields and validates the full report before
emitting JSON. Raw receipt JSON remains intact for duplicate-field rejection.
Node transports paths, expected digests, receipts and accepted report bytes; it
no longer assembles the report metadata. The twenty-stage schema, budgets and
false physical-resource claim are unchanged. See
[Native Bootstrap Report](native-bootstrap-report.md).

On macOS ARM64, an isolated image-backed bootstrap from
`build/install/native-launcher-build-accepted-2026-10-09` exports
`build/install/native-report-2026-10-09` with all twenty stages and exact tool
regeneration accepted. The new native report check passes 26 optimized/sanitized
cases on that image, including changed inputs, contaminated receipts and duplicate
fields. Fresh compiled-host load passes six requests with zero failures; model
hydration was skipped and the temporary listener is stopped. CI includes the new
check and saves its evidence. Logs: `/private/tmp/oxide-native-report-*.log`.

Relocation, exact bytecode/C reproduction, real installed commands and compiler
self-build pass on the exported image. All 205 final script tests, 86 native
evidence cases and 1,033 standalone verifier cases pass, including optimized/
sanitized checks and source/VM parity. Formatting and diff checks pass. Host
engine/provider code and the command startup pipeline are unchanged; their unit
suites and TCP integration are not rerun for this report-construction change.

Fresh package/release verification passes the 172-source/four-model build, all
367 checks, exact compiler/package artifact reproduction, benchmarking (1,224,473
source bytes), installed execution/self-reproduction and host ABI. Final
source-aware release audit passes with matching benchmark/security/load digests;
security reports zero warnings. Initial repeated fingerprinting/JSON-prefix
copying exceeded the existing instruction budget; the retained-fingerprint and
encoded-suffix implementation passes without raising ceilings. Earlier diagnostic
logs are not acceptance evidence; `focused-accepted`, final scripts/package/format,
bootstrap/image/evidence/verifier/release/load/audit logs contain accepted results.

Report policy does not authenticate the producer of supplied measurements or
independently prove execution. Bootstrap startup/receipt transport, shell command
startup/publication, cold first-image construction, default Rust-host removal,
physical limits, executable races/sandboxing, signing/rollback, durability and
Linux/staging/AI acceptance remain open. Production readiness and actual
zero-Rust completion are not claimed.

### Native Command Build Ownership Accepted Locally

Installed native `build`, `run` and `serve` no longer invoke the C compiler from
the shell. They retain a separate source-to-bytecode stage, then invoke native
`compiler.mode=build-bytecode` with generated IR and fixed publication/compiler/
directory grants. `.oox` owns lowering, C-envelope validation, publication,
compiler arguments, child-result checks and executable admission. Application
grants never reach the compiler; imported sources do not reach the IR build
stage. Separate stage budgets and source diagnostics remain intact. The shell
still owns option translation, temporary directories, destination publication,
application startup, signal forwarding and cleanup. See
[Native Compiler Build](native-compiler-build.md).

Accepted on macOS ARM64: `build/install/native-launcher-build-accepted-2026-10-09`
bootstraps from `build/install/native-tool-setup-2026-10-09`, passes twenty stages
and exact executor/tool regeneration, and relocates with exact bytecode/C
reproduction. Real installed commands pass, including compiler self-build and
its exact IR/C reproduction. All 205 script tests pass, including 48 launcher
cases. Native build tests pass 36 optimized/sanitized cases, including exact C
publication and malformed/empty IR rejection before publication or C compilation.
TCP integration passes installed build/run/serve, public API, SIGINT/SIGTERM
cleanup, 71 routing cases and their sanitizer variants, and repeated-request
checks. Fresh compiled-host load has six requests and zero failures; hydration
was skipped and that temporary listener is stopped.

The fresh 172-source/four-model package build and full 367-check release pass,
including exact compiler/package artifact reproduction, benchmarking (1,220,116
source bytes), installed execution/self-reproduction and host ABI verification.
Final source-aware release audit passes with matching benchmark/security/load
digests and zero security warnings. Formatting, JavaScript/shell syntax and diff
checks pass. Engine/provider code is unchanged; its preceding full unit suites
are not rerun for this compiler-entrypoint/launcher milestone.

A first source-to-executable launcher draft was replaced before acceptance to
preserve separate stage budgets and diagnostic behavior. Malformed-IR tests
caught backend diagnostics being passed as C input; the final C-envelope guard
rejects before publication. An overlapping bootstrap hit the existing execution
deadline; only the isolated final-source retry is acceptance evidence. No resource
ceilings were raised. Logs: `/private/tmp/oxide-native-launcher-build-*.log`;
`*-accepted.log`, final package/format, scripts, image, TCP, release and load logs
identify the accepted checks, not the superseded diagnostic runs.

Node bootstrap startup/report transport, shell command startup/publication,
cold first-image construction, default Rust-host removal, physical limits,
executable races/sandboxing, signing/rollback, durability and Linux/staging/AI
acceptance remain open. Production readiness and actual zero-Rust completion
are not claimed.

### Native Bootstrap Tool Setup Accepted Locally

The image-backed adapter now builds its initial process executor and seed-policy
tool through native `compiler.mode=build`, using private work directories and
fixed capability grants. It requires exact success acknowledgements, exact C
comparison with independently emitted C and executable kind/mode/size checks.
Unsupported older images reject without a host C-build fallback. All eleven C
builds on the image-backed path are initiated in `.oox`; cold first-image setup
still uses explicit host builds. Setup builds remain outside the twenty measured
stage rows and do not establish trusted-compiler authentication or physical
resource acceptance. See [Native Compiler Build](native-compiler-build.md).

Accepted on macOS ARM64: an image-backed bootstrap from
`build/install/native-compiler-build-2026-10-09` exports
`build/install/native-tool-setup-2026-10-09`. All twenty stages, exact executor/tool
regeneration, image relocation, exact bytecode/C reproduction and installed
native command checks pass. All 195 script tests pass, including thirteen focused
setup-helper cases. CI includes these cases and the cold-to-image-backed chain.
Fresh release verification passes the 172-source/four-model build, all 367
package checks, exact compiler/package artifact reproduction, benchmarking
(1,219,724 source bytes), installed execution/self-reproduction and host ABI.
Final source-aware release audit passes; security reports zero warnings. Existing
matching six-request/zero-failure load evidence is retained, not a fresh live
load run. Formatting, JavaScript syntax and diff checks pass.
Source-level engine/native suites from the preceding milestone are not rerun
for this adapter-only change. Logs: `/private/tmp/oxide-native-tool-setup-*.log`.

Node startup/report transport, cold bootstrap, shell launcher build commands,
default Rust-host removal, physical limits, executable races/sandboxing,
signing/rollback, durability and Linux/staging/AI acceptance remain open.
Production readiness and actual zero-Rust completion are not claimed.

### Native Compiler Build Mode Accepted Locally

`oox-native.oox` now implements capability-granted `compiler.mode=build`, owning
source compilation, lowering, C publication, fixed compiler arguments, child
result checks and executable admission. The resulting program is not executed
by this mode. Both initial bootstrap-executor construction and invocation are
covered by real optimized/sanitized tests. The Node adapter and shell launcher
have not yet switched their initial executor/tool construction to this mode.
See [Native Compiler Build](native-compiler-build.md).

Dormant Process declarations now permit zero process grants at startup, allowing
normal compiler bytecode/C emission without granting execution authority.
Incomplete supplied grant pairs still reject at startup; actual ungranted calls
still reject before execution. Native image export removes local symbol metadata
through a granted strip operation, admits the stripped compiler and requires
exact bytecode reproduction before export acknowledgement. This keeps aggregate
payload grants within 8 MiB; instruction/output/capture/deadline ceilings are
unchanged. Strip and post-strip verification are outside the twenty measured
stage rows. No compiler authentication, rollback or sandboxing is implied.

Accepted on macOS ARM64: the cold current-backend image
`build/install/native-compiler-build-seed-2026-10-09`, its relocation and exact
bytecode/C reproduction, 26 build-mode cases, 64 Process cases, 56 executable
admission checks, 178 executor cases and 1,033 native tool-policy cases with
source/VM parity. Native suites use optimized and ASan/UBSan builds. All 182
script tests, 462 engine tests and 64 CLI tests pass; two existing runtime
diagnostics remain ignored. The final-source 172-source/four-model build and
367-check release pass, including exact compiler/package artifact reproduction,
benchmarking (1,219,724 source bytes), installed execution/self-reproduction and
ABI verification. The source-aware release audit passes with matching evidence
digests. Security has zero warnings and six compiled-host load requests have zero
failures. Hydration was skipped and the temporary host stopped. Formatting,
syntax and diff checks pass. Acceptance logs: `/private/tmp/oxide-compiler-build-*`.

Old-backend image attempts rejected incompatible generated C. Updated C seeds
were regenerated for the compatible cold image. An image-backed attempt during
concurrent native tests rejected at the existing execution deadline; that attempt
is diagnostic, not acceptance evidence. The isolated image-backed retry passes
with unchanged limits and exports `build/install/native-compiler-build-2026-10-09`
from the compatible cold image. The final image also passes relocation and exact
bytecode/C reproduction. Deadline margin under contention remains a
limitation, not physical-resource acceptance. Physical resource enforcement, executable
races/sandboxing, default Rust-host removal, remaining Node startup/report
ownership, signing/rollback, durability and Linux/staging/AI acceptance remain
open. Production readiness and actual zero-Rust completion are not claimed.

### Regenerated Image Tool Build Accepted Locally

Node no longer directly invokes the C compiler for the regenerated image tool.
The native `build-image-tool` operation independently checks exact C regeneration,
publishes admitted source, runs fixed platform-specific compiler arguments and
admits the resulting executable before acknowledging success. This is a separate
native invocation outside the twenty measured stage rows. Node still transports
the C and starts the resulting tool. Initial executor/seed-policy-tool builds,
cold seed construction and startup/report transport remain host-owned. See
[Native Bootstrap Stage Execution](native-bootstrap-process.md).

Accepted on macOS ARM64: `build/install/native-tool-build-2026-10-09`, starting
from `build/install/native-seed-builds-2026-10-09`. Twenty stages, two initial
native seed builds, six native stage builds and the regenerated native tool build
pass, including exact executor/tool regeneration, relocation and exact bytecode/C
reproduction. All 166 optimized/sanitized executor cases, 1,033 tool-policy cases
with source/VM parity and 182 script tests pass. The 172-source/four-model package
build and full 367-check release pass, including exact compiler/package artifact
reproduction, benchmarking (1,215,701 source bytes), installed launcher execution,
self-reproduction and ABI verification. The final source-aware release audit
passes with matching benchmark/security/load digests. Security has zero warnings;
six compiled-host load requests have
zero failures. Hydration was skipped and the temporary host stopped. Formatting,
JavaScript syntax and diff checks pass. Core compiler/provider code is unchanged;
engine/CLI suites were not rerun. Logs: `/private/tmp/oxide-native-tool-build-*.log`.

Physical enforcement, executable races/sandboxing, signing/rollback, durability,
Linux/staging/AI acceptance and default Rust-host removal remain open. This is not
production readiness or actual zero-Rust completion.

### Native Initial Seed Builds Accepted Locally

The explicit `--from-image` path now publishes, builds and admits both initial
compiler/backend seeds inside `.oox`, then runs the twenty-stage bootstrap and
six generated C builds in that invocation. Both seed source grants are checked
before construction. Failed publication, compiler results/output or executable
admission stop dependent execution. The two initial and six generated build
receipts are checked but remain outside the twenty measured stage rows.

The starting format-3 image is a trusted root. Native policy checks its manifest,
payload hashes/relationships and bootstrap evidence before seed construction;
this does not authenticate the compiler that built the verifier. The cold C-seed
path still uses Node for initial seed construction. CI now runs a cold bootstrap
followed by the image-backed path. See
[Native Bootstrap Stage Execution](native-bootstrap-process.md).

Accepted on macOS ARM64: `build/install/native-seed-builds-2026-10-09`, starting
from `build/install/native-bootstrap-loop-final-2026-10-09`. Bootstrap, exact
executor/auxiliary-tool regeneration, relocation and exact bytecode/C reproduction
pass. All 148 optimized/sanitized executor cases, 1,033 native tool-policy cases
with source/VM parity and 182 script tests pass. The 172-source/four-model package
build and full 367-check release pass, including exact compiler/package artifact
reproduction, benchmarking (1,214,049 source bytes), installed execution,
self-reproduction and ABI verification. The source-aware release audit passes
with matching benchmark/security/load digests. Security has zero warnings; six
compiled-host load requests have zero failures. Hydration was skipped and the
temporary host stopped. Engine/CLI suites were not rerun for this milestone;
core compiler/provider code is unchanged. Logs: `/private/tmp/oxide-native-seeds-*.log`.

Node still builds the process executor and auxiliary tools, supplies paths/grants,
rechecks evidence and transports report/export. Default Rust-host removal,
physical enforcement, executable races/sandboxing, signing/rollback, durability
and Linux/staging/AI acceptance remain open. This is not production readiness or
actual zero-Rust completion.

### Single-Process Native Bootstrap

The `.oox` driver now owns the complete twenty-stage loop, six generated C
builds, output admission/publication and generated-executable admission in one
native invocation. Node no longer iterates stages, maintains the execution
dependency map or restarts the driver for each new executable. It still sets up
initial seeds/auxiliary tools, supplies logical paths and capability grants,
rechecks evidence and transports the final report/export.

`Process.admitExecutable` is native-only and requires an explicit
`--execute-directory` grant. Ordinary working-directory grants cannot admit
binaries. Flat names, file kind/mode/size, duplicate keys and the shared grant
limit are checked; admitted executables retain identity and must run using their
granting directory. Replacement or loss of execute permission rejects launch;
held-directory execution survives directory rename. Check/exec races, content
mutation and sandboxing limitations remain. See
[Native Process Execution](native-process.md) and
[Native Bootstrap Stage Execution](native-bootstrap-process.md).

The loop streams its own program once and reuses parsed rows for argv generation.
Instruction/output/capture/arena/deadline ceilings are unchanged. A small default
output regression was corrected by shortening local identifiers in generated
grant-parser C, not by relaxing limits or changing fixture profiles.

The final macOS ARM64 image is
`build/install/native-bootstrap-loop-final-2026-10-09`. Its twenty-stage bootstrap,
six C builds, exact executor regeneration, relocation and exact bytecode/C
reproduction pass. Native optimized/sanitized checks pass: 56 admission cases,
56 process cases, 134 stage/loop cases, 86 actual-evidence cases and 1,025 tool
policy cases with source/VM parity. Engine/CLI suites pass 462/64 tests with two
existing runtime diagnostics ignored. All 178 script tests and the 172-source,
four-model build pass. Security has zero warnings; six compiled-host load
requests have zero failures, hydration was skipped and the temporary host stopped.
The final-source release passes all 367 package checks, exact compiler/package
artifact reproduction, benchmarking (1,211,763 source bytes), installed artifact
execution/self-reproduction and ABI verification. Final source-aware release
audit passes with matching benchmark/security/load digests. Earlier attempts are
diagnostic, not acceptance evidence. Logs use `/private/tmp/oxide-native-loop-*`
and `/private/tmp/oxide-exec-admission-*`.

Remaining gates include initial seed/tool setup migration, default Rust-host
removal, physical resource enforcement, executable races/sandboxing, signing/
rollback, durability and Linux/staging/AI acceptance. Production readiness and
actual zero-Rust completion are not claimed.

### Native Prepublication Admission Accepted Locally

The `.oox` executor now applies the shared stage-output policy directly to
captured stdout after child-result admission and before publication. Wrong
stdout and missing references cannot create a staging file or accepted receipt.
The separate staged-file recheck remains mandatory. Ordinary stages retain
exact comparisons; C captures 9/12 retain prefix admission and later exact
regeneration checks, not independent capture authentication. See
[Native Bootstrap Stage Execution](native-bootstrap-process.md).

The macOS ARM64 `build/install/native-stage-output-2026-10-09` image passes
twenty stages, six native C builds and exact executor regeneration, relocation/
exact reproduction, 130 optimized/sanitized executor cases and 1,025 native
policy cases with source/VM parity. Every stage has a wrong-stdout rejection
case proving no publication; missing reference/output grants also reject.
All 178 script tests, the 172-source/four-model build and full 367-check release
pass, including exact compiler/package reproduction, benchmarking (1,203,397
bytes), installed execution/self-reproduction and ABI. Final source-aware audit
passes with matching benchmark/security/load digests. Security has zero warnings
and six compiled-host load requests have zero failures. Hydration was skipped
and the listener is stopped. Formatting, syntax and diff checks pass. Engine/CLI
unit suites were not rerun; core compiler/provider code and ceilings are unchanged.
Acceptance evidence is `/private/tmp/oxide-native-output-*.log`.

Node still controls iteration, dependency maps, executable/path binding,
seed/tool setup and report transport. Physical limits, executable races,
sandboxing, signing/rollback, durability, Linux/staging/AI acceptance and default
Rust-host removal remain open. Publication failures can leave private files
without acceptance; this is not rollback. Production readiness and actual
zero-Rust completion are not claimed.

### Native Stage Commands Accepted Locally

The `.oox` executor now derives stage resource profiles, config flags/values and
source names from its own bootstrap program. Node supplies logical absolute
source/output path bindings, not positional argument arrays. Missing/relative
bindings fail before execution, and host argument/config overrides cannot change
the command. Build-name validation reads the same program rather than a separate
table. See [Native Bootstrap Stage Execution](native-bootstrap-process.md).

The macOS ARM64 `build/install/native-stage-argv-2026-10-09` image passes twenty
stages, six native C builds and exact executor regeneration, relocation/exact
reproduction, 86 optimized/sanitized executor cases and 1,025 native policy cases.
The focused suite compares every stage's argv with the native-emitted program,
including original-source/prior-output bindings and literal paths containing
spaces/metacharacters. All 178 script tests, the 172-source/four-model build and
full 367-check release pass, including exact compiler/package reproduction,
benchmarking (1,203,104 bytes), installed execution/self-reproduction and ABI.
Final source-aware release audit passes with matching benchmark/security/load digests.
Security has zero warnings; six compiled-host load requests have zero failures.
Hydration was skipped and the temporary listener is stopped. Formatting, syntax
and diff checks pass. Engine/CLI unit suites were not rerun; core compiler/provider
code and resource ceilings are unchanged. Acceptance logs are
`/private/tmp/oxide-native-argv-*.log`; the program-emitter fixture's initial
missing-capability-grant failure is diagnostic, not acceptance evidence.

Node still controls iteration, dependency maps, executable/path binding,
seed/auxiliary tool builds and report transport. Grants do not authenticate child
binaries or provide a sandbox; physical limits, executable races, signing/
rollback, durability, Linux/staging/AI acceptance and default Rust-host removal
remain open. Production readiness and actual zero-Rust completion are not claimed.

### Native Stage C Builds Accepted Locally

The `.oox` bootstrap executor now executes all six generated-stage C builds.
Native stage/build-name and C-source admission precede source publication and
compiler execution. The driver constructs fixed `-std=c11 -O2` argv, runs the
granted compiler with an empty environment and rejects diagnostics, stdout or
unsuccessful receipts before binding a dependent binary. Initial seed/executor
and auxiliary tool builds remain host-owned. See
[Generated C Builds](native-bootstrap-process.md#generated-c-builds).

The macOS ARM64 `build/install/native-stage-build-2026-10-09` image passes the
twenty-stage bootstrap with six native C builds and exact executor regeneration,
relocation/self-reproduction, 44 optimized/sanitized executor cases and 1,025
native policy cases. All 178 script tests and the 172-source/four-model package
build pass. Full release passes 367 checks, exact compiler/package reproduction,
benchmarking (1,200,617 bytes), and installed execution/self-reproduction/ABI
checks. Final source-aware release audit passes with matching benchmark,
security and load digests. Security has zero warnings and six compiled-host load requests have zero
failures; hydration was skipped and the temporary listener is stopped. Language
formatting, JavaScript syntax and diff checks pass. Engine/CLI unit suites were
not rerun; core compiler/provider code and resource ceilings are unchanged.
Evidence: `/private/tmp/oxide-native-build-*.log`; the initial missing-operation
diagnostic attempt is excluded from acceptance.

Node still launches the executor, prepares seeds/tools, binds argv/paths and
transports counters/references/reports. Build receipts are outside the twenty
measured stage rows, not aggregate physical-resource proof. Failed compilers can
leave private files; grants are not a child sandbox or binary authentication.
Full language-owned orchestration, remaining seed/tool C builds, executable
identity races, physical limits, signing/rollback, durability, Linux/staging/AI
acceptance and default Rust-host removal remain open. Production readiness and
actual zero-Rust completion are not claimed.

### Native Stage Execution Accepted Locally

Measured bootstrap stages now execute through the `.oox` native process driver,
not Node's direct stage spawning or the standalone C resource probe. The driver
validates metadata before execution and admits the child receipt before stdout
publication. Exact executor C regeneration is mandatory before export. Evidence
now binds `processDriverSourceSha256`; old probe-bound reports fail the current
schema. See [Native Bootstrap Stage Execution](native-bootstrap-process.md).

The macOS ARM64 `build/install/native-stage-executor-verified-2026-10-09` image
passes twenty exact stages, relocation/self-reproduction, 28 optimized/sanitized
executor cases and 1,025 native policy cases. All 178 script tests and the
172-source/four-model build pass. Full release passes 367 package checks, exact
compiler/package reproduction, benchmarking (1,198,384 bytes), and installed
execution/self-reproduction/ABI checks. Source-aware release audit passes with
matching security/benchmark/load digests, zero security warnings and six load
requests with zero failures. The temporary listener is stopped; hydration was
skipped. Syntax and diff checks pass. Engine/CLI suites were not rerun in this
milestone; core compiler/provider implementation and resource ceilings are unchanged.
Evidence: `/private/tmp/oxide-stage-executor-*.log`; failed diagnostic attempts
are excluded from acceptance.

Node still starts the executor, binds argv/paths, sets up seeds/tools, invokes
the C compiler and transports counters/references/reports. Native C-build
execution and full language-owned orchestration remain next. Physical limits,
executable identity races, child sandboxing, Linux/staging/AI acceptance,
signing/rollback, durability and default Rust-host removal remain open.
Production readiness and actual zero-Rust completion are not claimed.

### Native Process Provider Accepted Locally

`.oox` now has native-only `Process.runText`: explicit existing executable/cwd
grants, literal argv, empty environment, closed inherited descriptors, bounded
UTF-8 capture, process-group deadlines, exit/resource results and cancellation
that preserves TCP service shutdown. The compiler types it and declares the
process capability; AST/VM execution rejects it without a Rust spawning fallback.
Process-only setup is capability-isolated to preserve existing output/arena
budgets. See [Native Process Execution](native-process.md).

The fresh macOS ARM64 `build/install/native-process-isolated-2026-10-09` image
passes twenty exact bootstrap stages, relocated bytecode/C reproduction, all
56 optimized/sanitized process cases and 1,025 native policy cases with source/VM
parity. Process cases include invoking the C compiler, literal metacharacters,
empty environment, pinned cwd, high inherited descriptors, NUL text, malformed
input/grants, bounded captures, descendant cleanup and service-safe cancellation.
All 178 script tests, 461 engine tests and 64 CLI tests pass; two existing engine
tests remain ignored. Package build passes 171 sources/four models. Full release
passes 367 package checks, exact compiler/package reproduction, benchmarking
(1,195,783 bytes), and isolated installed execution/self-reproduction/ABI checks.
Final source-aware release audit passes with matching security/benchmark/load
digests; security has zero warnings and six compiled-host load requests have
zero failures. Model hydration was skipped and the temporary listener is stopped.
Language formatting, JavaScript syntax and diff checks pass. Repository-wide
`cargo fmt --check` is not clean; no bulk Rust reformat was performed.

Acceptance evidence is the `/private/tmp/oxide-native-process-*-isolated.log`
set, `oxide-native-process-scripts-final.log` and `oxide-native-process-audit.log`.
Earlier output-budget, arena and overlapping-rebuild failures are diagnostic
attempts, not acceptance evidence; broad C whitespace compaction was backed out.

The Node bootstrap adapter still spawns stages. Startup grants bind existing
executables; new generated tools need fresh binding or a scoped admission API.
Path-based check/exec races, mutable executable contents, escaped descendants,
child sandboxing and physical limits remain open. Linux/staging/AI acceptance,
signing/rollback, durability and default Rust-host removal are still required.
Production readiness and actual zero-Rust completion are not claimed.

### Language-Owned Child-Result Admission Accepted

Every measured bootstrap command now passes `.oox` child-result admission before
stdout acceptance, output staging, build or dependent execution. The native gate
checks stage metadata, raw UTF-8 receipt framing, bounded seven-field JSON/schema,
canonical transport-safe integers, positive RSS, outer probe status/signal and
child exit/signal/timeout. Node's former resource parser and child-success checks
are removed from this path without fallback; it decodes only the accepted receipt
for final report transport. See
[Child-Result Admission](native-bootstrap-evidence.md#child-result-admission).

All 178 script tests and the 171-source/four-model package build pass. The fresh
macOS ARM64 `build/install/native-child-result-2026-10-09` export passes twenty
exact stages with mandatory child admission and native completion, without Rust
launcher use. Relocated compiler execution/reproduction and 1,025 optimized/
sanitized native policy cases pass, including source/VM parity, duplicate/escaped
keys, contaminated/malformed/invalid-UTF-8 receipts, integer overflow, contradictory
status, timeout and rejection before export. Full release passes 367 package
checks, exact compiler/package reproduction, benchmarking (1,183,811 bytes), and
isolated installed execution/self-reproduction/ABI checks. Final source-aware
audit passes with matching benchmark/security/load digests and zero failing
checks. Six refreshed compiled-host load requests have zero failures; hydration
was skipped and the temporary listener is stopped. Formatting, syntax and diff
checks pass. Engine/CLI unit suites were not rerun; compiler/provider code and
resource ceilings are unchanged. Evidence: `/private/tmp/oxide-child-result-*.log`.

The preliminary audit correctly rejected pre-release metadata and was rerun only
after the release job completed; it is not acceptance evidence. Native process
spawning, seed/tool setup, path/counter/receipt transport, C compilation and cleanup
remain host-owned. Receipts are not authenticated process identities or physical
resource-budget proof. Signing/rollback, durability, Linux/staging/AI acceptance
and default Rust-host removal remain open. Production readiness and actual
zero-Rust completion are not claimed.

### Native Process-Group Cleanup Accepted Locally

The bootstrap resource probe now forwards cancellation/deadlines to a dedicated
child process group and kills residual workers before reaping the leader. It
keeps the exited leader waitable during cleanup to prevent PID reuse. Focused
tests cover background workers retaining output pipes and TERM-ignoring
descendants, alongside literal arguments, exit statuses and deadline evidence.
See [Process Lifecycle Boundary](native-bootstrap-evidence.md#process-lifecycle-boundary).

All 177 script tests and the 171-source/four-model package build pass. The fresh
macOS ARM64 `build/install/native-process-cleanup-2026-10-09` export passes all
twenty exact native bootstrap stages and completion without Rust launcher use.
Relocated execution and exact bytecode/C reproduction pass, as do 837 native
policy cases with optimized/sanitized builds and source/VM parity. Full release
passes 367 package checks, exact compiler/package reproduction, benchmarking
(1,180,172 bytes), and isolated installed execution/self-reproduction/ABI checks.
Final source-aware release audit, formatting, syntax and diff checks pass.
Evidence: `/private/tmp/oxide-process-cleanup-*.log`.

Live load evidence was not refreshed; the audit accepts the existing matching
source digest. Engine/CLI unit suites were not rerun. This changes the C OS shim,
not compiler/provider language semantics or resource ceilings. Detached sessions,
forced probe termination and host crashes are not contained. Linux execution
remains unverified locally. Node spawning/child-result parsing/orchestration,
signing/rollback, durability, platform/AI acceptance and default Rust-host removal
remain open. Production readiness and actual zero-Rust completion are not claimed.

### Language-Owned Executable Bootstrap Program Accepted

`.oox` now emits the actual twenty-stage program consumed by the bootstrap
transport: binary choice, profile, compiler configs, source/artifact dependencies,
named outputs and C build points. The adapter's hard-coded stage sequence and
compile/lower helpers are removed without fallback. Generic transport validates
the bounded canonical JSON and all dependency/build bindings before execution;
native preflight and exact output admission still gate each stage. A native
completion check rejects truncated runs before reporting/export. See
[Language-Owned Bootstrap Evidence](native-bootstrap-evidence.md).

The fresh macOS ARM64 `build/install/native-bootstrap-program-final-2026-10-09`
export and verification-only run pass twenty stages and native completion without
Rust launcher use. Relocated compiler execution/reproduction and 837
optimized/sanitized/source/VM tool cases pass, including exact command records,
deterministic emission and completion rejection. All 175 script tests pass,
including 50 new transport regressions and truncated-program rejection. Cases
cover dependency order, seed overwrite, malformed/duplicate JSON, lossless UTF-8
and BOM rejection, grant/path rejection and stop-before-build behavior.
The 171-source package build and full release pass all 367 package checks, exact
compiler/package reproduction, benchmarking (1,180,172 bytes), and isolated
installed execution/self-reproduction/ABI checks. Final source-aware audit passes
with matching benchmark/security/load digests and zero failing security/load
checks. Six refreshed compiled-host load requests have zero failures; hydration
was skipped and the temporary listeners are stopped. Formatting, syntax and
diff checks pass. Compiler/provider code and resource ceilings are unchanged;
engine/CLI unit suites were not rerun.
Evidence: `/private/tmp/oxide-bootstrap-program-*.log`.

Process spawning, C compilation, explicit seed/tool setup, path binding, counters,
resource measurement/report transport and cleanup remain host-owned. Signing,
transactional install/rollback, physical durability, Linux/staging and AI
acceptance, and default Rust-host removal remain open. Production readiness and
actual zero-Rust completion are not claimed.

### Native Bootstrap Stage Authority Accepted

`NativeBootstrapEvidence` now owns the fixed twenty-stage inventory, validates
each stage's index/name/generation/profile before execution, and compares exact
stdout before the adapter can build or use it. Original bytecode/C references,
fixed execution/rejection text and admitted nested/entry C captures replace Node
output comparisons without fallback. The seed-built policy tool also compares
its own regenerated C before that tool is built. See
[Language-Owned Bootstrap Evidence](native-bootstrap-evidence.md).

The 171-source package build and 124 script tests pass. The fresh macOS ARM64
`build/install/native-stage-authority-2026-10-09` export and final verification-only
run pass twenty stages without invoking the Rust launcher. Relocated image
execution/reproduction and 773 optimized/sanitized tool cases pass, including
all twenty stage contracts, exact newline/NUL/Unicode comparisons, missing
references, metadata rejection and representative source/VM tamper parity.
Six compiled-host load requests have zero failures; hydration was skipped and
the owned listener is stopped. Formatting, JavaScript syntax and diff checks
pass. Full release passes 367 package checks, exact compiler/package artifact
reproduction, 171-source benchmarking (1,171,676 bytes), and isolated installed
execution/self-reproduction/ABI checks. Final source-aware audit passes with
matching benchmark/security/load digests and zero failing security/load checks.
Compiler/provider code and resource ceilings are unchanged; engine/CLI unit
suites were not rerun for this milestone.
Evidence: `/private/tmp/oxide-stage-authority-*.log`.

The stage contract is stateless; index tracking, process orchestration, resource
report parsing, snapshot transport and recursive cleanup remain host-owned.
Policy-tool setup/admission costs are outside the twenty measured compiler rows.
Initial C captures require a known prelude, not proof of arbitrary C correctness;
subsequent compilation, execution and exact reproduction remain required.
Signing/rollback, physical durability, clean Linux/staging and AI acceptance,
and default Rust-host removal remain open. Production readiness and actual
zero-Rust completion are not claimed.

### Bootstrap Compiler Headroom Accepted

The combined entry was using 49,958,899 of its unchanged 50-million instruction
budget. Profiling identified block scanning as a major cost. The `.oox` scanners
now skip redundant exact brace comparisons for tokens that cannot be braces;
only exact `lbrace`/`rbrace` tokens still change nesting. Missing-block diagnostics,
consumed cursor tails and statement-buffer contents remain unchanged.

The production-budget test passes at 49,165,876 combined-entry instructions
(793,023 fewer), with HTTP compilation at 26,459,182. This restores 834,124
instructions of combined-entry headroom without raising any limit. Focused
scanner tests cover controls, Unicode, misleading substrings, missing delimiters
and consumed tails; 124 script tests pass. The 171-source package build and fresh
macOS ARM64 `build/install/native-bootstrap-headroom-2026-10-09` image pass twenty
exact bootstrap stages without Rust launcher use. Relocated CLI/bytecode/C
reproduction and 409 optimized/sanitized image-tool cases pass. Combined C output
is 1,640,779 bytes under the unchanged 2 MiB ceiling. Six compiled-host load
requests have zero failures; hydration was skipped and the listener is stopped.
Full serial verification passes 460 engine and 64 CLI tests, with two existing
diagnostic tests ignored. Full release passes 367 package checks, exact
compiler/package reproduction, 171-source benchmarking (1,166,084 bytes), and
isolated installed execution/self-reproduction/ABI checks. Final source-aware
audit passes with matching benchmark/security/load digests and zero failing
security/load checks. Formatting and diff checks pass.
Evidence: `/private/tmp/oxide-bootstrap-headroom-*.log`.

This is a prerequisite for extending executable bootstrap acceptance, not a
replacement for it. Exact stage-output comparison and orchestration still live
in the host adapter. Actual zero-Rust and production readiness remain unproven.

### Native Bootstrap Input Authority Accepted

The final original-input change gate now runs in `.oox` for both verification-only
and export bootstrap runs. `NativeImageManifest.bootstrapInputs` owns fourteen
required inputs: seven source files, the resource probe, two C seeds and four
reference bytecode artifacts. The adapter pins hashes before the first stage,
binds current raw snapshots and requires native acknowledgement before emitting
the success report or exporting. Node no longer rereads and compares original
input bytes. Tool-source checks bracket this gate; no host fallback exists.
See [Native Image Assembly](native-image-assembly.md).

The 171-source package build, 124 script tests and all 409 optimized/sanitized
image-tool cases pass. Cases cover every required input's changed/missing bytes
and missing digest, malformed hashes, symlink/nonregular inputs, extra grants and
source/VM acceptance/tamper parity. Six compiled-host load requests have zero
failures; hydration was skipped and the temporary listener is stopped. The fresh
macOS ARM64 `build/install/native-bootstrap-input-authority-2026-10-08` export
and verification-only run pass twenty exact bootstrap stages without Rust launcher
use. Relocated CLI/bytecode/C reproduction and all 409 fresh-image tool cases pass.
Full release passes 367 package checks, exact compiler/package reproduction,
171-source benchmarking (1,165,836 bytes), and isolated installed execution/
self-reproduction/ABI checks. Final source-aware audit passes with matching
benchmark/security/load digests and zero failing security/load checks. Formatting,
JavaScript syntax and diff checks pass. Compiler/provider code and resource
ceilings are unchanged; engine/CLI suites were not rerun.
Evidence: `/private/tmp/oxide-bootstrap-input-*.log`.

Process/stage orchestration, exact output comparison, input staging, report/receipt
handling and recursive cleanup remain host adapters. Independent snapshots do not
prove source authenticity or hostile live-tree protection. Signing/rollback,
physical durability, Linux/staging and AI acceptance, and default Rust-host removal
remain open. Production readiness and actual zero-Rust completion are not claimed.

### Native Snapshot Close Admission Accepted

Native text/raw read grants now require successful descriptor close before
admitting their bytes and permission metadata. Close failure frees the pending
snapshot and terminates before application execution. Interrupted closes are
not retried; earlier admitted snapshots are released on later admission failure.
See [Native Snapshot Permission Metadata](native-snapshot-metadata.md).

The fresh macOS ARM64 `build/install/native-snapshot-close-2026-10-08` image
passes twenty exact bootstrap stages and relocated CLI/bytecode/C reproduction
without Rust launcher use. Optimized/ASan/UBSan snapshot checks pass 51 cases,
including 16 injected faults and five compiler rejections. All 52 asset cases,
307 image-tool cases and publication checks (42 runtime rejections, eight
compiler rejections, 30 faults) pass. Engine/CLI tests pass 459/64 cases with two
existing diagnostic ignores; all 124 script tests pass. Six compiled-host load
requests have zero failures; hydration was skipped and the listener is stopped.
Combined compilation uses 49,958,899 instructions and emits 1,640,295 C bytes,
within unchanged limits. Full release passes all 367 package checks, exact
compiler/package reproduction, 171-source benchmarking (1,164,223 bytes), and
isolated installed execution/self-reproduction/ABI checks. Final source-aware
audit passes with matching benchmark/security/load digests and zero failing
security/load checks. Formatting, JavaScript syntax and diff checks pass.
Evidence: `/private/tmp/oxide-snapshot-close-*.log`.

This closes a snapshot admission gap, not live-tree race protection or physical
crash durability. Signing/rollback, cleanup migration, Linux/staging acceptance,
AI acceptance and default Rust-host removal remain open. Production readiness
and actual zero-Rust completion are not claimed.

### Native Tool Source Authority Accepted

Fresh export now delegates its image-tool source-change gate to `.oox`
`inspect-tool-sources`. The language owns the fixed eight-module inventory and
checks raw read snapshots against lowercase hashes pinned before tool compilation.
Node no longer rereads/compares source bytes before and after the five packaging
operations; it binds the original expected hashes and current physical read
locators. Every operation retains native pre/post checks, with no fallback.
Independent snapshots do not prove source authenticity or hostile live-edit
protection. See [Native Image Assembly](native-image-assembly.md).

The 171-source package build, all 124 script tests and 307 optimized/sanitized
image-tool cases pass. Tests cover each source's changed/missing grant, malformed
hashes, missing configuration, symlink/nonregular inputs and source/VM parity.
Six compiled-host load requests have zero failures; hydration was skipped and
the temporary listener is stopped. The macOS ARM64
`build/install/native-tool-source-authority-2026-10-08` export passes twenty exact
bootstrap stages and all native source-check acknowledgements without Rust
launcher use. Relocated CLI/bytecode/C reproduction and all 307 fresh-image
optimized/sanitized tool cases pass. Full release passes all 367 package checks,
exact compiler/package reproduction, 171-source benchmarking (1,164,173 bytes),
and isolated installed execution/self-reproduction/ABI checks. Final source-aware
audit passes, including matching benchmark/security/load digests and zero failing
security/load checks. Formatting, JavaScript syntax and diff checks pass.
No compiler/runtime provider or resource ceiling changed; engine/CLI suites were
not rerun. Evidence: `/private/tmp/oxide-tool-source-authority-*.log`.
Input staging, report/receipt handling and ownership-aware cleanup remain host
adapters. Signing/rollback, physical durability, Linux/staging acceptance and
default Rust-host removal remain open. Production readiness is not claimed.

### Native Evidence Preflight Authority Accepted

Fresh exports now delegate evidence preflight to native `.oox` `emit-manifest`
before directory creation. Node no longer repeats report flags/stage rows,
artifact-header or linked-payload digest checks on this path. The original
native-generated manifest digest is pinned at preflight and cannot be replaced
by later publication inputs. Preparation/publication still validate their own
admitted snapshots; final verification requires the original intended digest.
Compatibility callers retain host policy. Report serialization, payload staging,
source-change guards, receipt parsing and ownership-aware cleanup remain adapters.
See [Native Image Assembly](native-image-assembly.md).

All 124 script tests pass. The optimized/ASan/UBSan native image tool passes 255
cases, including read-only preflight with no write/directory grants, stage/schema
rejections and linked-payload tampering without candidate execution. The fresh
macOS ARM64 `build/install/native-evidence-authority-2026-10-08` image passes all
twenty exact bootstrap stages and relocated CLI/bytecode/C reproduction without
Rust launcher use. Full release passes 367 package checks, exact compiler/package
reproduction, 171-source benchmarking (1,162,818 bytes), and isolated installed
execution/self-reproduction/ABI checks. Final source-aware audit passes, including
matching benchmark/security/load digests and zero failing security/load checks.
Formatting, JavaScript syntax and diff checks pass; resource ceilings are unchanged.
No compiler/runtime provider changed; engine/CLI and load suites were not rerun.
Evidence: `/private/tmp/oxide-native-evidence-authority-*.log`.
Signing, transactional activation/rollback, cleanup migration, physical durability,
Linux/staging acceptance and default Rust-host removal remain open. Production
readiness and actual zero-Rust completion are not claimed.

### Native Directory Verification Authority Accepted

Fresh exports now delegate preparation identity/mode/type validation and final
directory validation to `.oox`, pinned to the original native creation receipt.
`Directory.snapshotIdentity` captures canonical device/inode strings alongside
mode metadata on the admitted descriptor. `inspect-directories` rejects bad
preparation before publication; `verify-owned` rejects a different root after
publication even when bytes and modes match. The fresh path no longer repeats
these checks in Node or falls back to its compatibility verifier. Legacy callers
retain their checks; receipt parsing, input preflight/staging and ownership-aware
recursive cleanup remain host-owned.
See [Native Directory Snapshots](native-directory-snapshots.md).

The macOS ARM64 `build/install/native-directory-identity-authority-2026-10-08`
image passes twenty exact bootstrap stages and relocated native CLI/bytecode/C
reproduction without Rust launcher use. All 61 optimized/sanitized provider
cases, fourteen injected faults, eleven compiler rejections and 237 image-tool
cases pass. Identity survives path replacement and collection; failed formatting
or truncation rejects admission. Wrong receipts, missing/symlinked children and
foreign replacement roots reject without candidate execution or fallback.
All 459 engine, 64 CLI and 121 script tests pass (two existing diagnostic ignores).
The 171-source package build and six zero-failure compiled-host load requests
pass; the temporary listener is stopped. Combined compilation takes 49,957,853
instructions and combined C is 1,640,197 bytes under unchanged ceilings.
Full release passes all 367 package checks, exact compiler/package reproduction,
171-source benchmarking (1,162,818 bytes), and isolated installed-launcher
execution/self-reproduction/ABI checks. Final source-aware release audit passes,
including matching benchmark, load and security source digests.
Evidence: `/private/tmp/oxide-directory-identity-*.log`.
Captured identities are not inode leases or hostile live-tree race protection.
Cleanup migration, signing, transactional activation/rollback, physical
durability, Linux/staging acceptance and default Rust-host removal remain open.
Production readiness and zero-Rust completion are not claimed.

### Native Directory Snapshot Policy Accepted

`Directory.snapshotMode` now admits immutable, read-only permission metadata via
explicit `--directory-read` grants. Admission opens a final non-symlink directory,
captures its mode with `fstat`, and closes the descriptor before acceptance.
The `.oox` image policy requires exact 0700 for the root and five fixed children;
the standalone adapter no longer decides directory types in shell. Fresh exports
bind the same six grants for authoritative native verification. Pre-publication
ownership/mode checks, the final host directory-type guard and ownership-aware
cleanup remain host-owned. See [Native Directory Snapshots](native-directory-snapshots.md).

Unused programs omit the provider and reject read-directory grants. This keeps
the selector regression below the unchanged default 64-KiB output ceiling.
The compiler uses its existing local unsupported-token cursor instead of repeated
field lookups, and inlines a single-use message-tail token. Source/VM diagnostic
parity passes. Combined compilation takes 49,924,144 instructions under the
unchanged 50-million ceiling; the fresh combined C is 1,640,582 bytes.

The macOS ARM64 `build/install/native-directory-snapshots-declared-2026-10-08`
image passes twenty exact bootstrap stages and relocated native CLI/bytecode/C
reproduction without invoking the Rust launcher. All 49 optimized/sanitized
snapshot cases, eight injected faults, five compiler rejections and 207 native
image-tool cases pass. Modes survive chmod, path replacement and collection;
32 grants pass under a 16-descriptor limit. Directory creation, file-mode and
publication regressions pass. All 458 engine, 64 CLI and 118 script tests pass;
two existing diagnostic ignores remain. Package build passes for 171 sources,
and six compiled-host load requests have zero failures; the listener is stopped.
Full release passes all 367 package checks, exact compiler/package reproduction,
171-source benchmarking (1,161,039 bytes), and isolated installed-launcher
execution/self-reproduction/ABI checks. Final source-aware release audit,
formatting, JavaScript/shell syntax and diff checks pass.
Evidence: `/private/tmp/oxide-directory-snapshot-*.log`.
Independent snapshots require trusted ancestors and do not pin a whole live
tree. Signing, transactional activation/rollback, recursive cleanup migration,
physical durability, Linux/staging acceptance and default Rust-host removal
remain open. Production readiness and zero-Rust completion are not claimed.

### Previous Native Export Verification Authority

Fresh native bootstrap exports now use `.oox` as the authoritative file-policy
acceptance gate. The trusted native tool first generates a manifest from the
intended input snapshots; its original-byte digest is pinned before publication.
Post-publication verification requires that digest, not a digest derived from
potentially changed output. Node no longer constructs or comparatively parses
the output manifest, checks payload hashes/modes, or runs its compatibility
verifier on this export path. Verification failure never falls back to Node.
Legacy callers/fixtures retain compatibility verification and manifest returns.
Input staging/evidence preflight, directory checks and cleanup remain host-owned.
See [Native Image Assembly](native-image-assembly.md).

The fresh macOS ARM64
`build/install/native-verifier-authority-pinned-2026-10-08` export passes twenty
exact bootstrap stages and relocated native commands/exact bytecode/C
reproduction without Rust launcher invocation. All 118 script tests pass;
159 optimized/sanitized native image-tool cases pass, including paired payload/
manifest tampering against an intended digest, with no candidate execution.
Full release passes 367 package checks, exact compiler/package reproduction,
171-source benchmarking (1,158,239 bytes), and isolated installed launcher
execution/self-reproduction/ABI checks. Final source-aware release audit,
formatting, JavaScript syntax and diff checks pass. The existing source-matching
six-request zero-failure load evidence is audited; load and engine/CLI suites
were not rerun because no language/compiler/runtime provider changed.
Evidence: `/private/tmp/oxide-native-authority-*.log`.
This removes a duplicate host file-verification gate, not all Node or Rust use.
Directory metadata/type policy, cleanup, signing, transactional activation/
rollback, physical durability and Linux/staging/default-host acceptance remain
open. Production readiness and zero-Rust completion are not claimed.

### Previous Native Snapshot Permission Milestone

`File.snapshotMode` exposes permission/special bits captured on the descriptor
that admitted each immutable native read snapshot. It never reopens an ambient
path and output/directory grants do not authorize it. `.oox` now owns exact
0755 executable and 0600 ordinary payload/manifest checks, including rejection
of extra permission or special bits. Standalone manifest operations use this
policy; actual native bootstrap exports also run native post-publication
verification. Node compatibility verification remains redundant, not removed.
See [Native Snapshot Permission Metadata](native-snapshot-metadata.md).

The fresh macOS ARM64 `build/install/native-snapshot-metadata-2026-10-08` image
passes twenty exact bootstrap stages, 41 optimized/sanitized metadata cases,
six injected faults and five compiler rejections. Captured modes/bytes survive
chmod, path replacement and collection without ambient fallback. All 157
optimized/sanitized image-tool cases pass without executing candidate
entrypoints. Directory, publication, persistence and relocated exact native
compiler reproduction regressions pass. Combined C is 1,634,092 bytes and
combined compilation uses 49,921,265 instructions under unchanged limits.
All 456 engine, 64 CLI and 115 script tests pass (two existing diagnostic ignores).
Full release passes 367 package checks, exact compiler/package reproduction,
171-source benchmarking (1,158,239 bytes), and isolated installed launcher
execution/self-reproduction/ABI checks. Six compiled-host load requests and
final source-aware release audit pass; the temporary listener is stopped.
Formatting, JavaScript/shell syntax and diff checks pass.
Evidence: `/private/tmp/oxide-snapshot-mode-*.log`.
Directory metadata/type policy, recursive cleanup, signed transactional
activation/rollback, physical durability, Linux/staging acceptance and default
Rust-host removal remain open. Production readiness and zero-Rust completion
are not claimed.

### Previous Native Directory Creation Milestone

Actual native bootstrap export uses language-owned `prepare-image`, explicit
new-directory grants and descriptor-bound mode/sync acknowledgement instead of
host mkdir. The fixed tree is private (0700), inputs/evidence are validated before
creation, and a device/inode receipt precedes child work. Failed exports are
cleaned only when that exact owned identity still matches; foreign replacements
and unidentified roots are preserved. See
[Native Directory Creation](native-directory-creation.md).

The fresh macOS ARM64 `build/install/native-directory-creation-2026-10-08` image
passes twenty exact native bootstrap stages and 43 optimized/sanitized directory
cases, 12 injected failures and eight compiler rejections. Combined C is 1,632,421
bytes under the unchanged 2 MiB ceiling. Tool-call validation skips punctuation
and declaration tokens without changing diagnostics, reducing the combined
compiler to 49,894,104 steps under the unchanged 50-million limit.
All 115 script, 455 engine and 64 CLI tests pass (two existing diagnostic ignores).
Publication/file-state regressions, 127 optimized/sanitized image-tool cases,
relocated native compiler reproduction and six load requests pass; the temporary
listener is stopped. Full release passes 367 package checks, exact compiler/
package reproduction, 171-source benchmarking (1,156,037 bytes), and isolated
installed launcher execution/self-reproduction/ABI verification. Source-aware
release audit, formatting and JavaScript/shell syntax/diff checks pass.
Evidence: `/private/tmp/oxide-native-directory-*.log`.
Atomic activation/rollback, signing, physical durability, Linux/staging
acceptance and default Rust-host removal remain open. Production readiness and
zero-Rust completion are not claimed.

### Native Executable Publication Accepted

`File.publishExecutableBytes` and the separate `--output-executable` grant now
set mode 0755 on a completed temporary before file sync and rename. Ordinary
output/read grants cannot authorize execution; executable grants cannot authorize
ordinary publication. Permission failures preserve prior bytes/mode, while a
post-rename directory-sync failure reports an already committed executable.
The `.oox` image role policy selects only `bin/oox` and `bin/oox-native`;
actual native bootstrap exports no longer call host chmod. The adapter checks
exact permissions without repairing them. See
[Native File Publication](native-file-publication.md) and
[Native Image Assembly](native-image-assembly.md).

The fresh macOS ARM64 `build/install/native-executable-publication-2026-10-08`
image passes twenty native bootstrap stages. Optimized/sanitized publication
checks pass 42 runtime rejections, eight compiler rejections and 30 injected
faults, including executable mode under 077/777 umasks, actual execution,
authority separation and old-mode preservation. All 111 script, 453 engine and
64 CLI tests pass; two existing diagnostic ignores remain. Twenty-four file-state
cases and six compiled-host load requests pass; the listener is stopped.
The combined native image-tool suite passes 121 optimized/sanitized cases,
including executable-role fault handling and source/VM rejection parity.
Relocated commands and exact bytecode/C reproduction pass. Full release passes
367 package checks, 171-source verification/benchmarking (1,146,885 bytes),
exact compiler/package reproduction and isolated installed execution/
self-reproduction/ABI verification. Final source-aware audit, formatting,
JavaScript/shell syntax and diff checks pass; resource ceilings are unchanged.
Evidence: `/private/tmp/oxide-executable-publication-*.log`.
This is native executable permission migration, not native directory creation,
authenticated bundles, atomic activation/rollback, physical durability, clean
Linux/staging acceptance or default Rust-host removal. Production readiness and
zero-Rust completion remain unproven.

### Owner-Only Permission Normalization Accepted

Native publication now explicitly sets mode 0600 on its private temporary
descriptor before writing, syncing or renaming. Restrictive process umasks no
longer produce unreadable published payloads. Permission-setting failure returns
the precommit result, preserves the prior bytes/mode and cleans the temporary.
The new macOS ARM64 image `build/install/native-publication-mode-2026-10-08`
passes twenty exact native bootstrap stages, optimized/sanitized publication
checks (32 runtime rejections, four compiler rejections, 22 injected faults),
113 image-tool cases, 24 file-state cases and relocated compiler reproduction.
All 110 script tests, 452 engine and 64 CLI tests pass; two existing diagnostic
ignores remain. Six compiled-host load requests pass and the listener is stopped.
Full release passes 367 package checks, 171-source verification/benchmarking
(1,145,217 bytes), exact compiler/package bytecode reproduction and isolated
installed launcher execution/self-reproduction/ABI verification. Final
source-aware release audit, language formatting, JavaScript syntax and diff
checks pass. Evidence is in `/private/tmp/oxide-publication-mode-*.log`.
See [Native File Publication](native-file-publication.md).
This does not migrate executable-role chmod or directory creation into native
providers, establish ACL/power-loss durability or complete signing, activation,
rollback, Linux/staging acceptance or default Rust-host removal.

The native image assembly operation now validates snapshots before writing,
publishes all nine payloads through native output grants and publishes its manifest
last. Fresh bootstrap exports use this path; host writing remains only in legacy
low-level callbacks/fixtures. Directory creation, input/report staging, fixed
executable-role binding and compatibility verification remain host adapters.
Partial and unsynchronized assembly is rejected; this is not whole-bundle
transactional activation, signing, rollback or default Rust-host replacement.
See [Native Image Assembly](native-image-assembly.md).
Local acceptance passes twenty native bootstrap stages, 113 optimized/sanitized
tool cases, relocated native compiler reproduction and all 110 script tests.
Full release passes 367 package checks, 171-source verification/benchmarking
(1,145,163 bytes), exact bytecode reproduction and isolated installed launcher
execution/self-reproduction/ABI checks. Six load requests, final source-aware
audit, formatting and diff checks pass; the temporary listener is stopped.
Engine/CLI suites were not rerun, and no compiler/backend/OS provider or resource
ceiling was changed. Production readiness and zero-Rust completion are not claimed.

At the preceding manifest-only export milestone, bootstrap exports compiled and
invoked the `.oox` manifest publisher with explicit snapshot/output grants. Node validated the published
regular, bounded, mode-0600 file without serializing or writing its manifest.
Publication or compatibility failures reject and clean only an owned export;
post-rename sync failure was not accepted as an image. Nine payload writes were
then host-owned; the image assembly milestone above migrates those writes too.
Directory creation still remains an adapter and is not whole-bundle durability.
Legacy low-level serializers, signing, activation/rollback, default Rust-host
migration and clean Linux/staging acceptance remain open.
Local acceptance passes twenty native bootstrap stages, exact native manifest
emission/publication equality, 93 optimized/sanitized tool cases and relocated
compiler execution/reproduction. All 108 script tests, 367 package checks and
171-source typechecking/benchmarking (1,143,861 bytes) pass. Full release,
isolated installed execution/self-reproduction/ABI, six load requests, final
source-aware audit and formatting pass; the temporary listener is stopped.
Engine/CLI suites were not rerun for this export-adapter-only change. See
[Native Export Publication](native-image-manifest.md#native-export-publication).

The native image tool now supports explicit atomic publication of generated
`manifest.json` metadata. Validation runs before publication; write/file-sync/
rename failures preserve old bytes, while a post-rename directory-sync failure
reports a committed file without sync acknowledgement and never prints success.
Only the fixed manifest output is granted. Read-only verification and emission
remain unchanged. This is not whole-bundle installation, authenticated metadata,
rollback, live-directory race protection or default Rust-host replacement. See
[Atomic Publication](native-image-manifest.md#atomic-publication).
Local acceptance passes 93 optimized/sanitized tool cases, twenty fresh native
bootstrap stages, relocated native image execution/reproduction, 104 script
tests, 367 package checks and 171-source verification/benchmarking (1,143,861
bytes). Full release, isolated installed execution/self-reproduction/ABI, six
load requests, final source-aware audit and formatting pass. The temporary
listener is stopped. Engine/CLI suites were not rerun for this driver/adapter-only
change. Linux/staging and the wider production-readiness gates remain open.

### Language-Owned Manifest Export Accepted

`NativeImageManifest` now generates the actual format-3 image manifest from
explicit immutable snapshots after validating bootstrap-report relationships.
The native tool exposes `--emit-manifest`; failures produce no partial stdout.
Fresh bootstrap exports compile the writer with the verified native compiler
and preserve its emitted bytes rather than using JavaScript serialization.
JavaScript remains the directory/payload/compatibility-check adapter; its
low-level image API retains legacy serialization for other callers.

A fresh macOS ARM64 image passes twenty exact native bootstrap stages, native
manifest export, host verification and relocated command execution. The combined
optimized/sanitized tool suite passes 67 cases with full source/VM/native parity.
Two policy checks, 452 engine, 64 CLI and 104 script tests pass; two existing
diagnostic ignores remain. Release passes 367 package checks, 171-source
verification/benchmarking (1,143,002 bytes), exact reproduction and isolated
installed execution/self-reproduction/ABI checks. Six load requests, final audit,
formatting, shell syntax and diff checks pass; the test listener is stopped.
See [Native Image Manifest Creation](native-image-manifest.md).

Output is deterministic for fixed snapshots, not an attestation, signature or
proof that executable bytes came from bundled sources. Resource-report variation
also prevents claiming identical complete manifests across independent exports.
Signed/reproducible bundle lifecycle, default Rust-host/provider migration,
physical resources and clean Linux/staging gates remain open. Production readiness
and zero-Rust completion are not claimed.

### Standalone Native Image Verification Accepted

Image verification is now a runnable, relocatable native tool rather than only
a smoke-test application. A trusted native compiler builds the `.oox` verifier;
`oox-image-verify` requires an independently trusted manifest digest, checks
fixed OS file/execute metadata and maps immutable grants into language-owned
manifest/report policy. It clears the verifier environment, returns nonzero on
failure and never executes candidate entrypoints. Rust, Node and a C compiler
are not required at verification time. POSIX shell remains the path/provider
adapter; the default Rust package/server host has not been removed.

Optimized/ASan/UBSan testing passes 37 relocated tool cases. Three local native
builds produce identical verifier bytes; the macOS executable links only the
system library. Two policy checks, 452 engine, 64 CLI and 102 script tests pass;
two existing diagnostic ignores remain. Release passes 365 package checks,
168-source verification/benchmarking (1,137,174 bytes), exact reproduction and
isolated installed execution/self-reproduction/ABI checks. Six load requests,
final source-aware audit, formatting, shell syntax and diff checks pass; the
test listener is stopped. See [Native Image Verifier Tool](native-image-verifier-tool.md).

Signing/provenance, atomic live-directory verification, bundle creation/
activation/upgrade/rollback, remaining provider/host migration, physical resources
and clean-host Linux/staging remain open. Production readiness is not claimed.

Artifact byte-limit regression coverage now explicitly rejects both signed-64-bit
extrema in source, VM and optimized/sanitized native execution. Saturating
subtraction already handled the suspected overflow; no runtime change was needed.
The native digest suite passes 28 artifact-policy cases, 34 vectors, eight faults
and five compiler rejections. A fresh release passes 365 package checks,
168-source verification/benchmarking (1,137,040 bytes), exact reproduction and
isolated installed execution/self-reproduction/ABI checks. Six load requests,
final source-aware audit, formatting and diff checks pass; the test listener is
stopped. See [SHA-256 Byte Digests](crypto-sha256.md). This is boundary coverage,
not a provider migration or completion of any remaining production exit gate.

### Language-Owned Bootstrap Evidence Verified

`NativeImageVerification` now combines pinned nine-payload image integrity with
`.oox` bootstrap-report validation: exact schema, twenty ordered successful
stages, bounded canonical measurements, fixed claims/build boundaries, output
sizes and six bundled-payload digest relationships. The report must be granted
as text; bytecode size/header checks also reject internally inconsistent images.
No Rust or host JSON parser is invoked by the native verification path.

Local optimized/ASan/UBSan testing passes 86 cases; the image-integrity regression
passes 82. Two final source/VM policy checks, 452 engine tests, 64 CLI tests and
102 script tests pass, with two existing diagnostic ignores unchanged. Release
passes 365 package checks, 168-source typechecking/benchmarking (1,136,703 bytes),
exact compiler/package reproduction and isolated installed execution/
self-reproduction/ABI checks. Six compiled-host load requests pass and the
temporary listener is stopped. Final source-aware audit, formatting and diff
checks pass. An initially stale security digest was refreshed against final
sources before the accepted audit. See
[Language-Owned Bootstrap Evidence](native-bootstrap-evidence.md).

This verifies report consistency, not signatures, provenance, execution by its
author, physical resources or OS permissions. The compiler/backend core and
current native image remain unchanged. Default Rust-host removal, signed bundle
lifecycle, wider providers/concurrency and clean Linux/staging remain open.
Production readiness and zero-Rust completion are not claimed.

### Language-Owned Image Integrity Verified

`NativeImageIntegrity` now verifies the repository's actual version-3 native
compiler image manifest and all nine explicitly granted payload snapshots in
`.oox`. It pins the original manifest digest supplied by a separately trusted
caller, checks exact metadata/inventory/types/positive byte sizes and hashes,
and rejects duplicate/unknown/escaped ambiguous keys, unsafe/duplicate paths,
tampering and missing native grants. Existing language-owned JSON syntax/string
codecs and native object storage suffice; no host JSON parser or Rust fallback is
added. The compiler/backend core is unchanged, and the current native image stays
`build/install/native-sha256-final-2026-10-08`.

Optimized/ASan/UBSan verification passes 82 cases, including the real complete
image and same-instance reuse after malformed input. Two source/VM policy checks,
452 engine and 64 CLI tests pass; two existing diagnostic ignores remain. All
102 script tests and 363 package checks pass. Release passes 165-source
typechecking/benchmarking, exact package reproduction, isolated installed
execution/self-reproduction and host ABI checks. Six compiled-host load requests
pass with listener cleanup. Source-aware audit, formatting and diff checks pass.
See [Native Image Integrity](native-image-integrity.md) for evidence and limits.

This is manifest/payload integrity, not authenticated provenance or a replacement
for the full image verifier's OS permissions and bootstrap-evidence semantics.
The default Rust package host, signed manifests/trust roots, image creation/
installation/upgrade/rollback and wider provider/resource/Linux/staging exit
gates remain open. Production readiness and zero-Rust completion are not claimed.

### Native Artifact Integrity Verified

`Bytes.sha256` computes exact, bounded byte digests in source, bytecode and native
execution. The language-owned `ArtifactDigest` policy validates logical paths,
strict expected hashes and caller-selected byte ceilings before checking an
explicitly granted snapshot. Hashing grants no ambient file access and adds no
privileged provider capability. Matching an independently trusted digest is
integrity verification, not signing or authenticity.

The final macOS ARM64 image `build/install/native-sha256-final-2026-10-08` passes
twenty exact native bootstrap stages. Optimized/sanitized checks pass 34 digest
vectors, eight injected failures, five compiler rejections and 24 artifact-policy
cases, including exact 8 MiB input, collection ownership and installed commands.
All 452 engine and 64 CLI tests pass serially in the release profile; two existing
diagnostic ignores remain. All 102 script tests and 361 package checks pass.
Release passes 162-source typechecking/benchmarking, exact package reproduction,
isolated installed execution/self-reproduction and host ABI checks. Six final
compiled-host load requests pass with listener cleanup; source-aware audit,
formatting and diff checks pass.

Full-suite testing exposed a compiler budget regression. Exact-provider-preserving
early exits for non-provider intrinsic namespaces restore the unchanged combined
compiler gate at 49,754,298 of 50,000,000 instructions. Initial failed/superseded
runs are not acceptance evidence. See [SHA-256 Byte Digests](crypto-sha256.md) for
the final image, logs, provider boundary and artifact policy.

Signed manifests/trust roots, multi-file bundle installation/upgrade/rollback,
default Rust-host removal, broader providers/AI/databases, concurrency, physical
resource/durability acceptance and clean-host Linux/staging remain open.
This accepts a bounded artifact-integrity foundation, not production readiness.

### Native File State Verified

The opt-in language-owned `FileState` wrapper now loads an explicitly granted
startup snapshot or fallback, admits bounded replacement bytes and advances
in-memory state only on a committed publication. Failed replacement preserves
the previous bytes and sync acknowledgement. A committed replacement without
directory sync acknowledgement advances state with an explicit warning;
oversized startup snapshots are never silently discarded/overwritten.

Local normal/ASan/UBSan verification passes 24 state cases, including restart,
all octets, empty state, retry after failed rename, committed-but-unsynced state
and retained Bytes across collection, plus two installed `run` restart checks.
The unchanged native compiler image passes isolated relocation and exact C/
bytecode self-reproduction. All 450 engine, 64 CLI and 101 script tests pass;
the two existing diagnostic ignores remain. The package passes 357 harness
checks, 159-source typechecking/benchmarking and exact bytecode reproduction.
Six compiled-host load requests pass; the temporary listener is stopped.
Final release passes isolated installed execution/self-reproduction/ABI checks;
source-aware audit, formatting and diff checks pass.
See [Bounded File State](file-state.md) for the grant workflow and limitations.

This is single-writer document state, not a database, job-store/default-host
migration or physical durability acceptance. Wider providers, package lifecycle,
Linux/staging and production/zero-Rust exit gates remain open.

### Native File Publication Verified

Native-only `File.publishBytes` now requires separate fixed-destination `--output`
grants. Read grants remain read-only. Local trusted-directory replacement reports
precommit failure separately from committed replacement with unacknowledged
directory sync; physical crash durability is not claimed. Optimized/sanitized
tests cover bounds, authority, snapshots, failure cleanup and pinned directories.

The fresh `build/install/native-file-publication-2026-10-08` image passes twenty
exact native bootstrap stages and relocated installed execution/reproduction.
Compact static literals and guard-preserving instruction aliases reduce combined
C to 1,608,072 bytes under unchanged output/arena limits. Final serial checks pass
450 engine and 64 CLI tests; 101 script tests pass. Release passes 355 package
checks, exact reproduction, 157-source benchmarking and installed execution/ABI
checks. Six compiled-host load requests, final source-aware audit and existing
native HTTP/TCP/clock/resource regressions pass; the test listener is stopped.
See [Native File Publication](native-file-publication.md) for evidence and limits.
Default-host, broader provider/package, Linux/staging and production/zero-Rust
exit gates remain open.

### Native Clock And Identifiers Accepted

The native backend now implements compiler-emitted `time_random` capability
calls: epoch-millisecond `Clock.now` and fresh OS-entropy `Id.new` preserving the
32-character lowercase hexadecimal contract. Explicit
`--time-random <clock> <random>` grants select `system` or `none` independently;
missing, invalid, duplicate and undeclared authority fails closed. Provider
failures are fatal, with no insecure/random or guessed-time fallback. Native
`run`/`serve` preserve compiler/application grant separation.

The fresh macOS ARM64 image `build/install/native-time-random-2026-10-08` passes
twenty exact bootstrap stages and relocated installed execution/self-reproduction
without Rust fallback. Combined entry C is 2,063,835 bytes below the unchanged
2 MiB ceiling. Optimized/sanitized verification passes eighteen injected clock/
entropy cases, twenty-six runtime rejections, four compiler rejections and
owned identifiers across forced collection. One hundred script unit tests pass.

Final serial verification passes 449 engine and 64 CLI tests (two existing
diagnostics ignored). Release passes 353 package checks, exact bytecode
reproduction, 156-source benchmarking and isolated installed-host/ABI checks.
Six compiled-host load requests pass; the listener is stopped. Binary HTTP,
full TCP lifecycle/recovery/assets/shutdown and 8,320-request resource diagnostics
pass against the new image. Final source-aware audit, formatting and diff checks
pass. See [Native Clock And Identifiers](native-time-random.md) for scope and logs.

Default-host migration, databases/AI and wider provider work, streaming, full
physical-resource acceptance, Linux/staging and production/zero-Rust completion
criteria remain open. Early-boot entropy availability/deadline policy is also
unproven; this accepts the normal native provider contract, not overall readiness.

Earlier resource diagnostic, retained for independent evidence:

### Native Service Resource Diagnostic Accepted

The native service resource verifier now runs one language-owned `HttpServer`
through 8,320 exact-wire requests over at least 30 seconds, including healthy,
missing-route, malformed-Host and recoverable-handler-failure paths. Ordered RSS
and descriptor samples enforce fixed diagnostic ceilings without raising native
quotas. TERM shutdown, complete request accounting and port rebinding are checked.
The macOS/Linux workflow runs and uploads the verifier; remote jobs have not
been claimed as executed locally.

Local macOS ARM64 evidence passed in 38,404 ms with 2,080 recovered handler
failures. Sampled RSS grew from 19,056 to 19,520 KiB and then stayed flat; all
65 samples retained four descriptors. All 99 verification-script unit tests
pass. See [Native Service Resource Soak](native-service-soak.md).

Full release verification passes 351 package checks, exact compiler/package
bytecode reproduction, 155-source benchmarking and isolated installed-host
execution, self-reproduction and ABI checks. Final source-aware audit, formatting
and diff checks pass. Compiler/runtime sources are unchanged by this diagnostic.

This is a short, sequential, sampled resource diagnostic, not peak-memory,
concurrent-load or full physical-resource acceptance. Default-host migration,
Linux/staging, AI, streaming and overall production/zero-Rust gates remain open.

Earlier qualified-call milestone, retained for independent evidence:

### Qualified Builtin Call Resolution Accepted

The compiler no longer validates dotted builtin members as same-named global
functions. Global-call scanning ignores declarations and tokens preceded by
`dot`, while preserving qualified arity/type checks and nested global-call
validation. The generic source argument-validation pass uses the same boundary.
The punctuation guard runs only for tokens followed by `(` in the bytecode pass,
avoiding unnecessary work on other identifiers. No quotas were raised.

`fixtures/compiler-builtin-member-collision.oox` is now a passing package fixture,
covering colliding `empty`, `concat` and `length` globals, qualified builtin
output, ordinary global calls and nested mixed calls. The focused engine test
also rejects wrong qualified/global arity and types, invalid nested calls and
unknown qualified members. The fresh native image
`build/install/native-qualified-calls-2026-10-08` passes two normal/sanitized
fixture variants and six exact rejection diagnostics, then recompiles the valid
fixture unchanged. Twenty exact native bootstrap stages and relocated installed
self-reproduction pass without Rust fallback. Combined C output is 2,051,740
bytes under the unchanged 2 MiB ceiling.

Binary HTTP checks pass 26 wire requests, four budget/following-response requests
and routed 8 MiB file/HEAD/header/cookie boundaries in both variants. Existing
HTTP checks pass 728 router cases, nineteen handler-recovery assertions and
fatal handler quota exhaustion. Complete TCP regressions pass 284 service-loop
requests, sixteen failed-handler/following-healthy requests and text-asset,
framing, admission and shutdown checks in both variants.

Final serial verification passes 449 engine and 64 CLI tests (two existing
diagnostics ignored). Release passes 351 package checks, exact bytecode
reproduction, 155-source benchmarking and isolated installed-host execution/ABI
checks. Six compiled-host load requests pass; the listener is stopped.
Source-aware audit, formatting and diff checks pass. Evidence is listed in
[Qualified Call Validation](compiler-qualified-calls.md).

The previously recorded name-collision gate is closed. Default host/provider
migration, streaming, physical-resource acceptance, Linux/staging, AI and wider
production/zero-Rust completion criteria remain open. This is a compiler repair,
not overall production readiness.

Earlier native binary HTTP milestone, retained for independent evidence:

### Native Binary HTTP File Responses Accepted

The opt-in `runtime/http-file-response.oox` provider now binds `Response.file`
to granted immutable Bytes snapshots. Text-only apps retain their existing
provider/import surface without acquiring filesystem capability. Shared
`SourcePath` validation preserves the `SourceFiles` API. Missing native grants
produce 404 even if a same-named ambient file exists; unsafe paths produce a
bounded 500. Text compatibility fields remain String; binary response fields,
cookies, headers, snapshots and checked returned-handler dispatch retain Bytes.

HTTP transport now assembles the complete response as Bytes and writes it once
through `Tcp.writeBytes`. Text and binary framing share status/header validation.
HEAD reports the exact octet length without sending the body; bodyless statuses
still require an empty body. Application limits, invalid fields, mixed text/byte
state, explicit handler failures and whole-response connection budgets are
verified. Binary messages over the 8 MiB composition bound fall back to a bounded
500 before concatenation. No resource quotas were raised. See
[Native Binary File Responses](http-binary-files.md) for the API and evidence.

Final native verification passes 26 binary HTTP requests and four whole-budget
rejection/following-response requests across normal and ASan/UBSan builds, plus
two fixture variants and routed 8 MiB Response.file/HEAD/header/cookie checks.
Native compiler/backend sources are unchanged, so the matching image remains
`build/install/native-assets-2026-10-08`. Twenty native bootstrap stages and
relocated self-reproduction pass again without Rust fallback. Existing HTTP
checks pass 728 router cases, nineteen recovery assertions and fatal handler
quota exhaustion. Complete final-state TCP regressions pass 284 service-loop
requests, sixteen failed-handler/following-healthy requests and text-asset,
framing, admission and shutdown checks in both variants.

The serial suite passes 448 engine and 64 CLI tests (two existing diagnostics
ignored). Release passes 349 package checks, exact bytecode reproduction,
154-source benchmarking and isolated installed-host execution/ABI checks.
Six compiled-host load requests pass; the temporary listener is stopped.
Source-aware audit, formatting and diff checks pass. Final evidence uses
`/private/tmp/oxide-http-files-*-final.*`, with paths listed in the API document.
Initial ownership rejection, a test-only repeated-concatenation arena failure
and pre-repair TCP results are superseded, not final acceptance evidence.

Next compiler gate: `fixtures/compiler-builtin-member-collision.oox` reproduces
a qualified builtin call incorrectly resolved against a same-named global
function. Source execution prints `<Bytes 0>`; native compilation rejects
`Bytes.empty()` with `function empty expects 1 arguments, got 0`. The reproducer
is deliberately outside the package acceptance manifest until repaired, not
counted as a passing test. Evidence is
`/private/tmp/oxide-builtin-member-collision-source.log` and
`/private/tmp/oxide-builtin-member-collision-native.log`.

Streaming, default host/provider migration, physical-resource acceptance,
Linux/staging, broader AI gates and the production/zero-Rust completion criteria
remain open. This accepts bounded native file responses, not overall readiness.

Earlier binary snapshot milestone, retained for independent evidence:

### Binary Snapshots And Native Byte Writes Accepted

`File.readBytes`/`File.existsBytes` now work in source, bootstrap VM and native
execution. Native-only `Tcp.writeBytes` sends exact octets through the existing
deadline and byte-budget checks. Native application `--asset` grants admit raw
regular-file startup snapshots without relaxing compiler/text UTF-8 validation.
Text and binary grants share one safe logical namespace, 256 entries and 8 MiB;
text reads reject raw grants. There is no native ambient filesystem fallback.
Bootstrap host file reads remain ordinary bounded regular-file access, not
native grant confinement. See [Bytes](bytes.md) for the API and evidence.

The fresh image `build/install/native-assets-2026-10-08` passes twenty exact
native self-bootstrap stages and relocated installed self-reproduction without
Rust fallback. Fifty-two normal/sanitized asset cases and three compiler
rejection cases pass: all 256 wire octets, snapshot mutation/deletion, text/raw
isolation, missing grants, unsafe names, symlinks/directories/FIFOs, exact/over
shared budgets and following-connection recovery after atomic budget rejection.
The combined compiler emits 2,050,936 bytes under the unchanged 2 MiB ceiling;
no instruction, arena, output or byte-value quota was raised.

Immutable-Bytes collection and HTTP response/recovery/router sanitizer checks
pass. Complete TCP regressions pass 284 service-loop requests, sixteen
failed-handler/following-healthy requests and text-asset/framing/admission/shutdown
checks in both variants. Final serial verification passes 448 engine and 64 CLI
tests (two existing diagnostics ignored). Full release passes 347 package checks,
exact bytecode reproduction, 151-source benchmarking and isolated installed-host
execution/ABI checks. Six compiled-host load requests pass with zero failures;
the temporary listener is stopped. Source-aware audit, formatting and diff checks
pass. Final logs use `/private/tmp/oxide-assets-*-final.*`; detailed paths are
recorded in [Bytes](bytes.md).

Native `Response.file` and binary HTTP response framing remain the next
integration gate. Default host/provider migration, streaming, physical-resource
acceptance, Linux/staging and the broader production/zero-Rust criteria remain
open. This accepts binary snapshots and byte writes, not production readiness.

Earlier accepted byte-value foundation, retained for independent evidence:

### Immutable Bytes Foundation Accepted

The next binary-file-response dependency is accepted: immutable Bytes, distinct
from String, with checked octet construction, UTF-8 encoding, byte indexing,
length and bounded concatenation. Source/VM parity covers all 256 octets,
embedded NUL, UTF-8 byte lengths, immutable copies, fields and checked callbacks.
Invalid octets/indexes and exceeded byte limits remain fatal. Native tracing
retains byte storage across collection; no text coercion or raw printing occurs.
See [Immutable Bytes](bytes.md) for the API and verifier.

Twenty native normal/ASan/UBSan cases and five compiler rejection cases pass,
including exact 8 MiB composition and enough allocation to force collection.
Fresh native bootstrap passes twenty exact-regeneration stages without invoking
the Rust launcher and exports `build/install/native-bytes-2026-10-08`.
Adding the API initially exceeded the combined compiler's 2 MiB C-output budget.
Instruction/call emission now omits redundant whitespace, preserving ticks,
operations and runtime guards. Focused emission tests pass, and the combined
compiler emits 2,045,536 bytes under the unchanged 2,097,152-byte ceiling.
No instruction, arena, output or byte-value quota was raised.

Relocated installed native commands and exact self-reproduction pass. Native
HTTP response/router/recovery regressions pass in normal and sanitized builds,
including nineteen recovery assertions and fatal handler quota exhaustion.
Complete TCP regressions pass sixteen failed-handler/following-healthy wire
requests and the existing 284-request service/server-loop cases in both variants,
with response framing, admission, shutdown and granted-text-asset checks intact.
Final serial verification passes 447 engine and 64 CLI tests, with two existing
diagnostic tests ignored. Full release passes 345 package checks, exact bytecode
reproduction, the 150-source benchmark and isolated installed-host/ABI checks.
Six final-state compiled-host load requests pass with zero failures; their
temporary listener is stopped. Source-aware release audit, formatting and diff
checks pass. Earlier stale debug-line seeds, over-budget C emission and incomplete
harness expectations are superseded by the final complete runs, not acceptance.

Evidence: `/private/tmp/oxide-bytes-focused.log`,
`/private/tmp/oxide-bytes-compact.log`,
`/private/tmp/oxide-bytes-harness-accepted.log`,
`/private/tmp/oxide-bytes-bootstrap-accepted.json`,
`/private/tmp/oxide-bytes-native.log`, `/private/tmp/oxide-bytes-image.log`,
`/private/tmp/oxide-bytes-http.log`, `/private/tmp/oxide-bytes-tcp.log`,
`/private/tmp/oxide-bytes-engine-final.log`,
`/private/tmp/oxide-bytes-release-final.log`,
`/private/tmp/oxide-bytes-load-final.log`, `/private/tmp/oxide-bytes-audit.log`.

Raw asset grants, binary TCP output and native Response.file framing remain the
next integration milestone. Default host-command/provider migration, streams,
physical-resource acceptance, Linux/staging and broader production/zero-Rust
completion criteria remain open. This accepts the byte-value foundation only.

### HTTP Handler Recovery Accepted

Language dispatch now routes all three admitted handler forms through checked
explicit-failure recovery. A failed callback's partial response is replaced by
an empty 500 under the original application limits. Transport/server diagnostics
use `HTTP handler failed`, never private failure text. `handlerFailures` counts
separately from successful/failed writes and is independent per server run.
Intentional 500 responses are not handler failures; resource/contract errors stay
fatal, with no side-effect rollback or general descriptor transaction promised.

Nineteen source/bootstrap assertions pass, including GET/HEAD, nested factory
failure, partial body/header disposal, forty repeated failures with following
healthy dispatches, and failure/write accounting. The focused engine test also
proves quota exhaustion remains fatal in source and bootstrap execution.
Native verification initially exceeded the compiler quota: diagnostic-only
profiling measured 80,399,744 ticks. Function parameter lookup now indexes all
function tails once per source instead of scanning for each cold target; three
focused differential/cache tests pass, including duplicates, unknown names,
Unicode/NUL/CRLF tokens, source changes, cursor state and reduced cold-lookup work.
Production limits are unchanged. Fresh native self-bootstrap passes all twenty
stages and exports `build/install/native-http-recovery-2026-10-08` with exact
C/bytecode reproduction. Native handler recovery passes all nineteen assertions
in normal and ASan/UBSan builds, and an infinite handler proves native instruction
exhaustion remains fatal in both variants. Returned-response/router regressions,
checked callbacks, primitive recovery, fatal diagnostics and relocated installed
image self-reproduction pass. Six fresh compiled-host load requests have zero
failures and the temporary listener is stopped. Complete native TCP acceptance
passes sixteen failed-handler/following-healthy wire requests in both normal and
sanitized builds, including GET/HEAD, redaction, partial response disposal and
failure-accounting isolation across two server runs. Existing 284-request service
loop, admission, framing, shutdown and asset regressions also pass. Full release
passes 343 package checks, exact bytecode reproduction, the 149-source benchmark,
isolated installed-host execution/self-reproduction/ABI and source-aware audit.
Final full serial verification passes 444 engine and 64 CLI tests, with two
existing diagnostic tests ignored. Formatting, diff checks and a final
source-aware release audit pass. The obsolete borrowed-dispatch opcode assertion
now requires the checked recovery opcodes; the earlier failing full-suite run is
superseded by this complete rerun. Earlier verifier runs requiring a listener
grant, an updated opcode assertion or deterministic sanitizer symbolization are
not acceptance. This accepts explicit handler containment in the language-owned
HTTP path, not default host-command migration, Response.file/streams,
physical-resource/Linux/staging acceptance or overall production/zero-Rust readiness.

Evidence: `/private/tmp/oxide-http-recovery-harness-final.log`,
`/private/tmp/oxide-http-recovery-focused.log`,
`/private/tmp/oxide-http-recovery-index-tests.log`,
`/private/tmp/oxide-http-recovery-profile-cost.log` (diagnosis only),
`/private/tmp/oxide-http-recovery-bootstrap.json`,
`/private/tmp/oxide-http-recovery-native-final-accepted.log`,
`/private/tmp/oxide-http-recovery-tcp-accepted.log`,
`/private/tmp/oxide-http-recovery-image.log`,
`/private/tmp/oxide-http-recovery-callback.log`,
`/private/tmp/oxide-http-recovery-primitive.log`,
`/private/tmp/oxide-http-recovery-diagnostics.log`,
`/private/tmp/oxide-http-recovery-engine-final.log`,
`/private/tmp/oxide-http-recovery-release.log`,
`/private/tmp/oxide-http-recovery-load.log`,
`/private/tmp/oxide-http-recovery-audit-final.log`.

### Native JSON GC Bound Repair And Source Recovery Accepted

This earlier milestone's open HTTP recovery gate is superseded by the accepted
handler-containment milestone above; its wider readiness gates remain open.

Native tick profiling of a temporary diagnostic-only combined-entry executable
measured 80,154,470 ticks for self-compilation, above the production 80-million
limit. JSON mark-reset and sweep each scanned the entire 65,536-entry table on
every collection, spending 1,996,800 ticks each in that run. This diagnostic used
an expanded temporary limit and is not release acceptance.

The generated runtime now records the highest JSON entry slot ever allocated and
bounds only its mark-reset/sweep loops by that monotonic value. Slots above it
have never been allocated and remain zero-initialized. Allocation order, capacity,
identity checks, arena policy and production resource limits are unchanged.
Focused old/full-scan versus bounded-scan tests pass in normal and ASan/UBSan
builds: heap-string roots retained through aliases, 70,000 allocations, slot
wraparound, collection/reuse, success at 65,536 live entries and rejection of the
next allocation. Empty-entry collection saves exactly 131,072 ticks.

Fresh ordinary uninstrumented bootstrap passes all twenty stages at the unchanged
80-million instruction, 16 MiB arena and 2 MiB compiler-output limits. Exported
image `build/install/native-json-gc-2026-10-08` reproduces exact bytecode and C;
relocated installed commands and self-build pass without a Rust launcher.
Source recovery passes twelve normal/ASan/UBSan cases and twelve compiler
rejections, using actual source calls without verifier bytecode rewriting.
Checked callbacks, fatal diagnostics, returned HTTP responses and live TCP
regressions pass against this same fresh image. TCP coverage includes 284
same-process requests in normal/sanitized runs, deadlines, shutdown/rebinding,
response admission and granted text assets. Six fresh compiled-host load requests
have zero failures; that listener is stopped. Full serial verification passes
442 engine and 64 CLI tests, with two existing diagnostic tests ignored. Full
release passes 341 package checks, exact bytecode reproduction, the 148-source
benchmark and isolated installed-host execution/self-reproduction/host-ABI checks.
The source-aware release audit, formatting and diff checks pass. HTTP failure
containment and the wider production-readiness/zero-Rust gates remain open.

Evidence: `/private/tmp/oxide-native-json-high-water-focused.log`,
`/private/tmp/oxide-native-profile-cost.log` (diagnosis only),
`/private/tmp/oxide-native-json-high-water-bootstrap.json`,
`/private/tmp/oxide-native-json-high-water-recovery.log`,
`/private/tmp/oxide-native-json-high-water-image.log`,
`/private/tmp/oxide-native-json-high-water-callback.log`,
`/private/tmp/oxide-native-json-high-water-failure.log`,
`/private/tmp/oxide-native-json-high-water-returned.log`,
`/private/tmp/oxide-native-json-high-water-tcp.log`,
`/private/tmp/oxide-native-json-high-water-engine.log`,
`/private/tmp/oxide-native-json-high-water-release.log`,
`/private/tmp/oxide-native-json-high-water-load.log`,
`/private/tmp/oxide-native-json-high-water-audit.log`.

### Earlier Source Recovery Host Verification; Native Failure Superseded

The native quota failure and lack of an exported image recorded in this historical
section are superseded by the accepted native JSON GC repair above.

The source checker/interpreter and `.oox` compiler now admit Function.invokeAsElse
with callback, named contract, signature-matched fallback and forwarded arguments.
Known argument/result inference includes scoped locals, nominal results, Bool
conditions and implicit Unit. Host ownership checks preserve moves/reborrows;
general `.oox` ownership parity is still open. Only explicit Runtime.fail recovers;
fallback failure propagates outward, while contract and resource errors stay fatal.

Focused source/bootstrap/language-compiler parity and twelve rejection cases pass.
The packaged fixture retains prior output and mutable nominal changes. Compiler
instance reuse now clears unknownType at file entry, preventing a prior diagnostic
from poisoning the next compile. New host instruction/depth and owned-move tests
pass. Native smoke now uses real source calls, not injected IR. Native bootstrap
and installed-source recovery acceptance remain blocked by the quota gate below.
The actual CLI release executable has been explicitly rebuilt; cached executables
must not stand in for the current runtime revision. Initial unchecked-emitter and
stale-instance test failures are superseded by focused full-pipeline checks.
Native combined-entry compilation initially exceeded the existing instruction
limit. Initializer capture now gates checked calls with one shared prefix check,
and return-body scans check their local cursor directly instead of invoking a
wrapper for every token. Protocol collection uses the same direct-cursor pattern.
Differential tests preserve inference, protocol metadata, nested body
boundaries and rejection diagnostics while reducing work. Resource limits are
unchanged; fresh native acceptance is still required. Native bootstrap has reached
the first combined-entry generation but fails its self-compilation instruction
budget. A direct-string initializer-prefix experiment passed host comparisons
but worsened native bootstrap, so it was reverted. The existing cost profiler
was run for diagnosis only, not expanded-budget release acceptance.
The intermediate release
run overlapped artifact regeneration and failed installed reproduction, so only
a subsequent consistent-state release run may count as acceptance.
HTTP fallback wiring, failure accounting and failed/following requests remain open.

Final host release passes 341 package checks, exact compiler/package bytecode
reproduction, the 148-source benchmark and isolated installed-launcher artifact
execution/self-reproduction/host-ABI checks. Six fresh compiled-host requests have
zero failures; the temporary listener is stopped and the source-aware release
audit passes. Full serial verification passes 441 engine and 64 CLI tests, with
two existing diagnostic tests ignored. A final retained-code compiler rerun
passes 127 selected tests, with those same two diagnostic tests ignored; final
source-recovery and initializer-prefix checks also pass. Formatting/diff checks
pass. Intermediate release attempts overlapped code/artifact regeneration or
were stopped as obsolete; they are superseded only at the host-release boundary.
A prematurely stopped temporary listener was retried with the listener retained
until the successful load process completed. Native bootstrap still fails
first-generation combined-entry self-compilation at the unchanged instruction
budget. No new native image was exported, and current installed-native recovery
and native HTTP regressions were not run. This is host source-API progress, not
production-readiness, native acceptance or zero-Rust completion.

Evidence: `/private/tmp/oxide-source-recovery-focused-final.log`,
`/private/tmp/oxide-source-recovery-engine-final.log`,
`/private/tmp/oxide-source-recovery-compiler-final.log`,
`/private/tmp/oxide-source-recovery-prefix-final.log`,
`/private/tmp/oxide-source-recovery-protocol-scan.log`,
`/private/tmp/oxide-source-recovery-return-scan.log`,
`/private/tmp/oxide-source-recovery-build-final.log`,
`/private/tmp/oxide-source-recovery-release-final.log`,
`/private/tmp/oxide-source-recovery-load-final.log`,
`/private/tmp/oxide-source-recovery-audit-final.log`,
`/private/tmp/oxide-source-recovery-bootstrap-final.err`.

### Bootstrap VM Recovery Integration

The bootstrap VM now executes the accepted native recovery opcode with identical
callback/contract/fallback signature admission. Valid explicit Runtime.fail is
classified separately from fatal errors; host RuntimeError exposes the same
classification without parsing diagnostic messages. Nested fallback failure
propagates, successful calls clear failure state, and new calls cannot inherit
a stale explicit-failure classification. Existing call unwind restores stack
and depth, without resetting instruction, time or output quotas.

Focused tests pass for 1200 failures, nesting, successful inner calls followed by
failure, unprotected fallback failure, signature/result and metadata/arity
rejection, instruction/depth/output exhaustion, and borrowed objects/results
with retained mutation/output.
Invalid Runtime.fail calls remain fatal. At this earlier VM-only milestone,
source-language compiler emission and host source invocation were still open;
the source integration above supersedes those two boundaries. HTTP fallback
wiring and failure accounting remain open.
Full release passes 339 package checks, exact artifact reproduction, the
147-source benchmark and isolated installed-host execution/self-reproduction/ABI
verification. Six fresh compiled-host load requests have zero failures, the
temporary listener is stopped, and the final source-aware release audit passes.
The full serial suite passes 438 engine and 64 CLI tests, with two existing
diagnostic tests ignored. Finalized adversarial assertions also pass in a
separate focused rerun; formatting and diff checks pass. Native compiler/backend
sources are unchanged, so no new native bootstrap is claimed for this host-only
revision. Production-readiness and zero-Rust gates remain open.

Evidence: `/private/tmp/oxide-vm-recovery-focused-final.log`,
`/private/tmp/oxide-vm-recovery-engine.log`,
`/private/tmp/oxide-vm-recovery-release.log`, `load.log`, `audit.log` and
`format.log` captures with the same prefix. An added adversarial fixture first
hit the wrapper's parameter guard rather than opcode admission; the corrected
final test checks both boundaries. That superseded test failure is not acceptance.

### Accepted Native IR Recovery Primitive

The lowerer now admits a checked native IR invocation with a signature-matched
fallback function. Only explicit Runtime.fail unwinds to the nearest boundary;
the frame chain and depth/operand/local accounting are restored before fallback
execution. Fallback failures propagate to an enclosing boundary or remain fatal.
Contract violations and resource failures remain fatal, and quotas are not reset.
Heap arguments stay rooted; mutations, prior output and external I/O are not
rolled back. This is not yet a source-language API or HTTP recovery integration;
bootstrap-VM opcode execution was added subsequently as described above.

`scripts/native-recovery-smoke.mjs` exercises compiler-produced IR with the new
call inserted explicitly. Eleven cases pass in normal and ASan/UBSan builds,
including nested fallback propagation, signature admission, borrowed string and
object arguments, returned objects, 1200 failures with allocation/collection and
a fatal instruction quota. Fresh matching image
`build/install/native-recovery-chunked-2026-10-08` passes all twenty bootstrap
stages, exact bytecode/C regeneration and relocated self-build.

Literal scalar assembly now uses chunks of at most 1024 scalars instead of
repeatedly copying the entire growing literal. Ten differential cases produce
byte-identical C against the previous lowerer, including empty/exact chunk
boundaries, Unicode, controls and 32,769 scalars; normal/sanitized outputs match.
The compiler's 80-million instruction and 16 MiB arena limits remain unchanged.
No experimental allocator policy was merged.

The final serial engine run passes 436 tests (two ignored), plus 64 CLI tests.
Forty launcher/TCP tooling tests and installed compiler-image, checked-callback,
fatal-diagnostic, returned-response and TCP regressions pass. Full release passes
339 package checks, the 147-source benchmark, exact artifact reproduction and
isolated installed-host execution/self-reproduction/ABI verification. Six fresh
compiled-host load requests have zero failures; the temporary listener is stopped.
The final source-aware release audit passes. Earlier bootstrap timeout/quota
failures, parallel engine deadline failures and stopped release runs are
superseded diagnostics, not acceptance evidence.
HTTP failure accounting, frontend/VM parity, failed/following TCP requests and
request-wide resource failure containment remain required gates.

Evidence: `/private/tmp/oxide-native-recovery-bootstrap-chunked.{json,err}`,
`/private/tmp/oxide-native-recovery-literal-differential-final.log`,
`/private/tmp/oxide-native-recovery-installed-final.log`,
`/private/tmp/oxide-native-recovery-engine-serial.log`, and matching `image.log`,
`callback.log`, `diagnostics.log`, `response.log`, `tcp.log`, `tools-final.log`,
`release-final.log` and `load-final.log` captures. Production readiness and
zero-Rust acceptance remain open.

### Bounded Native Fatal Diagnostics

Native internal errors and explicit `Runtime.fail` now share a stack-only,
4096-byte diagnostic writer. Controls/DEL are escaped, backslashes doubled and
UTF-8 scalars preserved at truncation boundaries. The single best-effort POSIX
write temporarily makes stderr nonblocking and blocks SIGPIPE; shared descriptor
flags are restored. Failed/partial writes use `_Exit(1)` instead of running
exit handlers and flushing buffered streams. Successful writes retain normal
exit behavior. Runtime failure remains process-fatal, including HTTP callbacks.

Fresh image `build/install/native-diagnostic-exit-2026-10-07` passes twenty native
bootstrap stages and exact bytecode/C regeneration under unchanged quotas.
Normal and ASan/UBSan builds pass twelve exact message cases each, including all
C0 controls/DEL, backslash, empty/default, multibyte boundaries and a 1 MiB input.
Eight full/closed pipe cases pass with original descriptor flags preserved.
Test-only entrypoint synchronization applies pipe pressure after sanitizer
startup: a minimal ASan executable independently blocks before `main` when
started with an already-full blocking stderr pipe. Initial unsynchronized smoke
failures are not diagnostic-writer acceptance evidence. The scope is runtime
pipe backpressure, not sanitizer startup or filesystem/device latency.

Installed compiler-image, checked-callback, explicit-failure and returned-response
checks pass; the latter retains all 728 router property cases. The explicit-failure
suite checks six messages in each variant, four rejected calls, unreachable code
and preservation of prior buffered stdout when diagnostic writing succeeds.
Full/closed pipe probes verify buffered stdout is not flushed when stderr is
unavailable. All 436 engine and 64 CLI tests pass (two diagnostics ignored), as
do 40 launcher/TCP tooling tests. TCP acceptance retains 71 normal/sanitized
routing cases, twelve public Api admission assertions and installed serve signal
shutdown/rebinding. Full release passes 339 package checks, the 147-source build
and benchmark, exact artifact reproduction and isolated installed-host execution,
self-reproduction and ABI verification. Six fresh compiled-host load requests
pass without hydration; the temporary listener is stopped. Final source-aware
release audit, formatting and diff checks pass. Request-local failure containment,
default Rust-host dispatch, platform/staging, files/streams and native AI remain
open. No production-readiness or physical-resource acceptance is claimed.

Evidence: `/private/tmp/oxide-native-diagnostic-bootstrap-final.{json,err}`,
`/private/tmp/oxide-native-diagnostic-failure-handshake.log`,
`/private/tmp/oxide-native-diagnostic-engine-final.log` and matching
`image-final.log`, `callback-final.log`, `runtime-fail-final.log` and
`response-final.log`, `tcp-final.log`, `tools-final.log`, `release-final.log`,
`load-final.log`, `audit-final.log` and `format-final.log` captures.
`failure-final.log` is the superseded,
unsynchronized startup probe, not an accepted runtime test.

### Router Target Property Corpus

`runtime/http-router-properties.oox` adds 728 deterministic cases to the package
conformance/bootstrap-VM harnesses and the native returned-response verifier.
It covers all 484 pairs from the case-sensitive hex alphabet, 212 placements of
non-hex ASCII digits, six truncated path/query escapes, nine method outcomes and
17 target byte-limit cases. Assertions check raw path/parameter preservation,
the first query separator, subsequent query separators, stable Allow ordering,
and successful reuse after malformed input without router state poisoning.
The encoded slash remains one raw parameter rather than creating a new segment.

Focused source/VM execution and formatting pass. The final corpus also passes
normal and ASan/UBSan execution through the unchanged accepted native image,
with clean diagnostics. All 436 engine and 64 CLI tests pass (two diagnostics
ignored). Full release passes 339 package checks, the 147-source build/benchmark,
exact compiler/package artifact reproduction, and isolated installed-host
execution/self-reproduction/ABI verification. Six fresh compiled-host load
requests pass without hydration; the temporary listener is stopped. The final
source-aware release audit and diff checks pass.
This is deterministic router/path property coverage,
not completion of HTTP framing fuzzing, randomized mutation, concurrency/load,
fatal request containment, platform/staging or zero-Rust acceptance. Compiler
and runtime behavior are unchanged; earlier image evidence remains scoped to
the matching compiler/backend sources.

Evidence: `/private/tmp/oxide-router-properties-source.log`,
`/private/tmp/oxide-router-properties-vm.log` and
`/private/tmp/oxide-router-properties-format-final.log`,
`/private/tmp/oxide-router-properties-native-final.log` and
`/private/tmp/oxide-router-properties-engine.log`, with matching `release.log`,
`load.log` and `audit.log` captures. An initial native capture preceded formatting
and is superseded by `native-final.log`; a full package test invocation was
stopped and superseded by the completed release suite. There is no new compiler
bootstrap claim because compiler/backend sources are unchanged.

### Language-Owned Public Api

`runtime/http-api.oox` provides the public factory, route registration and
listener facade. Declaring class Api binds `Api.new()` to the exact
`httpApiNew() -> Api` provider in source, host bytecode and language-generated
bytecode; missing or incompatible providers are rejected. Unimported legacy
host Api behavior is unchanged. Registration accepts only `&Request -> Response`
callbacks, preserves sticky errors and checks admission before TCP access.
`listen:` validates ports and requires an explicit matching listener grant.
The bundled native serve entry now uses this facade.

Source/VM driver checks cover twelve assertions; compiler binding, backend
registry release/reuse and cursor regressions pass. All 436 engine and 64 CLI
tests pass (two diagnostics ignored), as do eight TCP tooling tests and language
formatting. Keyword classification defers newline rejection until a candidate
match; exact token parity across 31,345 inputs passes and measured classifier
work falls from 620,836 to 494,005 instructions against the previous table scan.
Native lowering releases transient registries before assembling final C text.
Neither production instruction nor memory quotas were increased.

Fresh image `build/install/native-public-api-2026-10-07` passes all twenty native
bootstrap stages, exact bytecode/C regeneration and combined source execution
under unchanged quotas. Installed compiler-image, checked-callback and
returned-response checks pass in normal and ASan/UBSan variants. Full release
passes 337 package checks, the 146-source build/benchmarks, exact artifact
reproduction and isolated installed-host execution/self-reproduction/ABI checks.
Six fresh compiled-host load requests pass without hydration; the temporary
listener is stopped and the finalized source-aware release audit passes.
The expanded TCP suite passes 71 routing cases in normal and ASan/UBSan builds,
twelve public Api admission assertions in each variant, explicit port-grant
mismatch rejection and three native factory-provider rejections. Relocated
installed serve uses the public Api and passes six exact wire responses per
SIGINT/SIGTERM lifecycle, service-profile execution, cleanup and rebinding.
Sanitizers cover the direct native corpus, not installed launcher compilation.
Earlier native image acceptance below applies to earlier sources, not this Api
change. Default Rust-host serve dispatch, owned-Request compatibility, fatal
request containment, files/streams, platform/staging and native AI remain open.

Evidence: `/private/tmp/oxide-api-keyword-focused-accepted.log`,
`/private/tmp/oxide-api-engine-current.log`,
`/private/tmp/oxide-api-tools-final.log`,
`/private/tmp/oxide-api-format-current.log` and
`/private/tmp/oxide-api-bootstrap-final.json`, with matching
`release-current.log`, `load-current.log`, `audit-accepted.log`,
`image-final.log`, `callback-final.log`, `response-final.log` and
`tcp-accepted.log` captures.
An earlier audit ran before release finalization and rejected the stale release
digest; it is not acceptance evidence. A bootstrap attempt captured a superseded
comparison artifact during rebuilding and was replaced by the stable final run.
The first expanded TCP attempt omitted the startup-required listener grant from
the native admission fixture; the accepted rerun supplies it explicitly. This
does not change or relax runtime capability admission.

### Native Serve Public Entry

The packaged `runtime/native-server.oox` now uses `&Request -> Response`
handlers and public Response factories rather than internal mutable replies.
Its new plain-text `/echo/:value?q=...` route exercises decoded route parameters
and query values without treating untrusted input as HTML. The existing home
and JSON health representations are unchanged.

The relocated installed native `serve` command compiles the current entry and
passes six exact wire responses per SIGINT/SIGTERM lifecycle: home, health,
health HEAD, missing route, decoded echo GET and echo HEAD. Counters report
six accepted/written requests and zero failures; cleanup and listener rebinding
pass. The full TCP corpus retains 71 normal/sanitized routing cases and its
existing failure/recovery and asset checks. The installed launcher lifecycle
checks are normal builds; sanitizer acceptance covers the direct native corpus,
not a claim of sanitized launcher compilation. Eight TCP tooling tests and all
433 engine/64 CLI tests pass (two diagnostics ignored).

Full release passes 335 package checks, 144-source build/benchmarks, exact
artifact reproduction and isolated installed-host execution/self-reproduction/
ABI checks. Six fresh compiled-host load requests pass without hydration and
the temporary listener is stopped. The source-aware release audit, language
formatting and diff checks pass.

Compiler/backend sources are unchanged, so the accepted
`build/install/native-public-lookup-2026-10-07` image compiles the updated entry;
this turn does not claim a new compiler bootstrap. The default host `serve`
command, legacy `Api` integration, fatal-error containment, files/streams,
platform/staging and native AI gates remain open.

Evidence: `/private/tmp/oxide-public-serve-tcp.log`,
`/private/tmp/oxide-public-serve-tools.log` and
`/private/tmp/oxide-public-serve-engine.log`, with matching `release.log`,
`load.log`, `audit.log` and `format.log` captures.

### Current Native Public-Handler Acceptance

Image `build/install/native-public-lookup-2026-10-07` passes all twenty native
bootstrap stages under the unchanged compiler quota, exact bytecode/C
regeneration and relocated installed self-build. Parameter-header lookup now
keeps a local alias of the shared cursor and builds the exact function-name
token once per scan. Focused coverage preserves exact names, missing/implicit
types, borrowed parameters and the shared cursor's remaining/next state.
The differential fixture was updated for the local alias; its original
cursor-state and work-reduction assertions remain enforced.

Installed native callback, compiler-image and HTTP application smokes pass.
The 81 returned-response assertions include public `&Request -> Response`
dispatch; normal and ASan/UBSan builds agree. Real TCP verification passes all
71 routing cases in each variant, including public GET parameter/query/cookie
decoding and HEAD body suppression. The suite also retains same-process server,
deadline, rejection recovery, shutdown and granted-text-asset coverage. A
duplicate JSON codec grant in the asset fixture was removed, preserving strict
duplicate-grant rejection. Seven TCP tooling tests pass.

All 433 engine and 64 CLI tests pass, with two diagnostics intentionally ignored.
Full release passes 335 package checks, the 144-source build/benchmarks, exact
artifact reproduction and isolated installed-host execution/self-reproduction/
ABI verification. Six fresh compiled-host load requests pass without model
hydration; the temporary listener is stopped. The final source-aware release
audit, language formatting and diff checks pass. The earlier audit ran before
release finished and rejected stale artifacts; it is not acceptance evidence.
The initial full run failed only the differential fixture's stale source-shape
assertion; the repaired full rerun is accepted. Earlier quota failures recorded
below are historical and superseded for this image. Production listener
migration, request-local fatal-error containment, binary/file responses,
platform/staging acceptance and native AI remain open.

Evidence: `/private/tmp/oxide-lookup-direct-bootstrap.{json,err}`,
`/private/tmp/oxide-lookup-direct-engine-final.log`,
`/private/tmp/oxide-lookup-direct-native-{image,callback,http}.log`,
`/private/tmp/oxide-lookup-direct-native-tcp-final.log` and
`/private/tmp/oxide-lookup-direct-tcp-tools-final.log`, plus
`/private/tmp/oxide-lookup-direct-release.log`,
`/private/tmp/oxide-lookup-direct-load.log`,
`/private/tmp/oxide-lookup-direct-audit-final.log` and
`/private/tmp/oxide-lookup-direct-format.log`.

### Native Lowering Work Reduction

Direct cursor exhaustion checks replace repeated negation-wrapper calls in
native instruction emission, constant/function registry scans and instruction
prefix word/tail scans. Compiler argument-boundary and known-type scans use the
same direct check. Quotas and admission policies are unchanged.

The emitted-C differential compares the previous instruction/prefix loops with
the current backend on 2,000 instructions and requires identical C. It measures
1,730,350 baseline steps versus 1,548,434 current steps. All 433 engine tests and
64 CLI tests pass (two diagnostics remain ignored). Diagnostic native lowering
of the combined entry falls from 80,738,293 to 76,991,280 steps. These higher-cap
profiles are measurements, not acceptance: ordinary native bootstrap still fails
at regenerated `compile:oox-native.oox`, before current lowering is reached.
Current-source release passes 335 package checks, the 144-source build and
benchmarks, exact artifact reproduction and isolated installed-host execution/
self-reproduction/ABI checks. Six fresh compiled-host requests pass without
model hydration; the temporary listener is stopped and the source-aware audit
passes. Public-handler TCP and fresh installed-native image acceptance remain
open. Formatting and diff checks pass.

Evidence: `/private/tmp/oxide-native-loop-focused-final.log`,
`/private/tmp/oxide-native-loop-engine-types.log`,
`/private/tmp/oxide-lowering-profile{,-current}.log`,
`/private/tmp/oxide-native-loop-bootstrap-types.{json,err}` and
`/private/tmp/oxide-native-loop-release-final.log`, with matching `load.log`,
`audit.log` and `format-final.log` captures. Failed earlier attempts are
retained and not counted as accepted gates.

### Public Request Callback Dispatch

Native HTTP routing now admits the public `&Request -> Response` signature,
retains its request kind on route lookup and invokes it through a checked
contract. Application dispatch constructs the existing `.oox` public Request
snapshot and feeds the returned Response through the existing framing limits.
Internal returned-response and mutable-reply callbacks remain supported.
Owned Request and wrong-result signatures are rejected before registration.

Twelve added response harness assertions cover registration, HEAD fallback,
decoded parameters/query, cookies/forms and rejected signatures. Source and
compiler-produced VM execution pass. Current application bytecode lowered by
the previously accepted unchanged native backend passes all 81 harness
assertions in normal and ASan/UBSan builds. This is application execution evidence, not fresh
compiler-image acceptance. Two public Request TCP wire cases and source grants
are added; seven oracle/tool tests pass, but those wire cases are not yet run.

Combining public Request and response framing exposed a compiler selector
collision: a typed Json field's `encode` was incorrectly treated as an unrelated
response selector prefix. Field-chain metadata now distinguishes Json encode
and retains its zero-argument requirement. A focused compiler regression checks
execution and invalid arity. Fresh native bootstrap currently fails later at
`lower:entry.ooxbc` under the unchanged quota. All 432 engine tests and 64 CLI
tests pass (two engine diagnostics remain ignored). Current-source release
passes 335 package checks, 144-source build/benchmarks, exact reproduction and
isolated installed-host execution/self-reproduction/ABI verification. Six fresh
compiled-host load requests and the source-aware audit pass; the temporary
listener is stopped. Language formatting and diff checks pass. This milestone
is not fully accepted until native bootstrap and public-handler wire tests pass.
Production listener migration, request-local fatal-error containment, file
responses, platform/staging acceptance and native AI remain open.

Evidence: `/private/tmp/oxide-public-handler-focused.log`,
`/private/tmp/oxide-public-handler-engine-accepted.log`,
`/private/tmp/oxide-public-handler-compiler-accepted.log`,
`/private/tmp/oxide-public-handler-release-final.log`,
`/private/tmp/oxide-public-handler-bootstrap.{json,err}`,
`/private/tmp/oxide-public-handler-app.{out,err}` and
`/private/tmp/oxide-public-handler-tcp-tools.log`, with matching `load.log`,
`audit.log` and `format.log` captures. Earlier failed compiler/test attempts are
retained and are not counted as acceptance.

### Scoped Parameter Inference

Declared parameters were missing from the `.oox` compiler's local expression
type lookup. A Number parameter could enter a checked String contract without
a compiler diagnostic. The new regression reproduces that acceptance before
the fix. When no local initializer supplies a type, cached and uncached lookup
now inspect only the current declaration header, stopping at its opening brace.
Header lookup handles owned, immutable and mutable borrowing modes;
type inference uses the underlying declared type. Message/constructor headers
also terminate parameter-list parsing at the body rather than scanning it.

Eight focused declaration cases cover valid String forwarding, isolation from
another function's same-name parameter, owned/borrowed Number mismatches,
invalid callback parameters, messages and constructors. All 431 engine and
64 CLI tests pass (two engine diagnostics remain intentionally ignored), along
with the 144-source build and language formatting check. Package checks pass
335/335. Release verification passes exact artifact reproduction, benchmarks
and isolated installed-host execution/self-reproduction/ABI checks. Six fresh
compiled-host load requests pass without model hydration; the temporary listener
is stopped and the current-source release audit passes. These host/package gates
do not close the separate native bootstrap gate below.

Fresh image `build/install/native-parameter-import-2026-10-07` now passes all
twenty native bootstrap stages, exact regeneration and relocated self-build
under the unchanged 80-million-step quota. Installed callback smoke passes six
declared-parameter rejection cases, scoped execution, twelve result-type
rejections and normal/ASan/UBSan execution without Rust. Returned-response
application checks also pass both build variants. The broad TCP wire suite was
not rerun for this compiler optimization.

The earlier compiler exceeded the quota at 80,049,397 diagnostic steps. Direct
signature/import cursor exhaustion checks and a once-built return-name token
bring diagnostic cost to 79,776,766 steps. A declaration first-character filter
increased native cost and was removed; a keyword-copy removal violated borrowed
return checking and was also removed. The focused signature regression preserves
exact-name matching, implicit Unit, missing declarations and borrowed parameter
representation. Higher-cap profiles are diagnostics only; ordinary bootstrap
provides acceptance. Repository-wide Rust formatting reports existing differences;
no unrelated formatting rewrite was made.

Evidence: `/private/tmp/oxide-compiler-parameter-engine-final.log`,
`/private/tmp/oxide-compiler-parameter-build-final.log`,
`/private/tmp/oxide-compiler-parameter-release-final.log`,
`/private/tmp/oxide-compiler-parameter-native-bootstrap-final.{json,err}`,
`/private/tmp/oxide-parameter-profile-final.log` and
`/private/tmp/oxide-compiler-parameter-format-final.log`, plus the matching
`load-final.log` and `audit-final.log` evidence.
Native recovery evidence: `/private/tmp/oxide-signature-lookup-engine-import.log`,
`/private/tmp/oxide-signature-lookup-build-import.log`,
`/private/tmp/oxide-signature-lookup-native-bootstrap-import.{json,err}`,
`/private/tmp/oxide-signature-lookup-native-{callback,image,http}.log` and
`/private/tmp/oxide-import-profile.log`. Current-source package/release acceptance
passes in `/private/tmp/oxide-signature-lookup-release.log`; fresh six-request
load capture and audit pass in the matching `load.log` and `audit.log` files.

This improves known expression typing, not ownership-mode checking or move/
alias-conflict rejection. Static ownership, general unknown expressions,
production listener migration, containment and platform/staging/AI acceptance
remain open.

### Implicit Unit Callback Results

The `.oox` compiler treated a known function without an explicit return annotation
as unknown during expression inference. A checked callback returning Unit could
therefore enter a Number argument without a compiler diagnostic. A focused
regression reproduced this hole before the fix. Known declarations now infer
Unit for an omitted annotation; missing function declarations remain unknown.
Return validation uses the same implicit Unit expectation, preserving valid
Unit-returning forwarding functions.

Focused coverage requires diagnostics through direct checked calls, locals,
returns and conditions, plus ordinary known-function calls. Positive cases retain
Unit statement execution and Unit return forwarding. All 430 engine tests and
64 CLI tests pass (two engine tests remain intentionally ignored). Full release
passes 335 package checks, 144-source build/benchmarks, exact artifact reproduction
and isolated installed-host execution/self-reproduction/ABI checks. Six fresh
compiled-host load requests pass without hydration; the listener is stopped and
the current-source audit passes. Native tooling tests pass all 66 checks.

Fresh image `build/install/native-unit-results-accepted-2026-10-07` passes all
twenty native bootstrap stages, current source hashes, exact two-generation
regeneration and relocated installed-command self-build. Expanded callback smoke
passes twelve result-type rejection cases, including five implicit Unit cases,
and positive Unit forwarding in normal and ASan/UBSan builds without Rust.
Native returned-response application regressions also pass both build variants.
The broad TCP wire suite was not rerun for this compiler inference change.

The first implementation exceeded the unchanged native 80-million-step quota.
An intermediate parser-wide default passed native bootstrap but failed eleven
package declaration-output/diagnostic checks. The final implementation preserves
that parser representation, normalizes only known function expression/return
types, and compares complete function-name tokens directly instead of copying/
normalizing each candidate. Native and package quotas were not raised. The first
release audit found stale pre-edit load evidence; refreshing the load capture
resolves that source-digest failure. Failed evidence is retained, not counted as
accepted verification.

Evidence: `/private/tmp/oxide-compiler-unit-before.log`,
`/private/tmp/oxide-compiler-unit-{engine,release}-accepted.log`,
`/private/tmp/oxide-compiler-unit-native-bootstrap-accepted.{json,err}`,
`/private/tmp/oxide-compiler-unit-native-{callback,image,http}.log`,
`/private/tmp/oxide-compiler-unit-{tooling,load-accepted,release-audit-accepted}.log`.
Earlier failed attempts are in the matching `native-bootstrap.err`,
`release-final.log` and `release-audit.log` files. Language formatting and diff
checks pass.

This closes one unknown-result inference case, not general unknown-expression
or static ownership parity. Production listener migration, containment, physical
platform/staging/AI acceptance and zero-Rust completion remain open.

### Mutable Native Checked Callbacks

The installed Rust-free compiler acceptance now compiles and executes mutable
nominal callbacks, rather than relying only on immutable String borrowing.
The fixture requires caller-visible mutation of the same object, forwarding
through a borrowed function parameter, an immutable read after mutation and a
second mutable call. Source runtime and bytecode VM require the same six values.
Immutable and owned callback signatures used against a mutable contract must
fail before printing from the target body.

Focused source/VM acceptance and expanded native smoke pass. The native smoke
checks current compiler-image source hashes and uses installed image
`build/install/native-returned-http-2026-10-07`; all new cases pass in normal and
ASan/UBSan builds without a Rust launcher. Compiler/backend/provider code is
unchanged, so the twenty-stage bootstrap is not rerun for this test-only change.
All 430 engine tests and 64 CLI tests pass (two engine tests remain intentionally
ignored). Full beta release and current-source audit pass: 335 package checks,
144-source build/benchmarks, exact artifact reproduction and isolated
installed-host execution/self-reproduction/ABI checks. Six compiled-host load
requests pass with hydration skipped; the temporary listener is stopped.
Language formatting and diff checks pass. Native HTTP wire suites were not rerun
because HTTP/compiler/provider implementations are unchanged.

Evidence: `/private/tmp/oxide-native-mutable-callback.log` and
`/private/tmp/oxide-native-mutable-callback-{focused,engine,release,release-audit,load}.log`.

This verifies these executable contract cases, not `.oox` static ownership or
unknown-expression parity, general alias-conflict rejection, physical platform
acceptance or request-local failure containment. Native production listener,
platform/staging/AI and zero-Rust exit gates remain open.

### Bounded ONNX Progress Files

The queued executor's compatibility progress-file fallback no longer reads an
unbounded file into memory. Reads stop at 4,097 bytes and reject inputs exceeding
4,096 bytes before UTF-8 decoding/parsing. Missing files, existing field defaults
and 0-100 clamping remain unchanged. File errors attempt direct-executor kill/
reap and progress-file removal before returning, rather than leaving the child
running on the newly introduced oversized-file rejection path.

Both focused progress-file tests pass, covering missing files, exact/one-byte-over
ceilings, 100 KB input, invalid UTF-8, clamping, default fields and recovery after
invalid input. The rebuilt bootstrap passes 429 engine tests and all 64 CLI
tests (two engine tests remain intentionally ignored). Full beta release and
current-source audit pass: 335 package checks, 144-source build/benchmarks, exact
artifact reproduction and isolated installed-host execution/self-reproduction/
ABI checks. Six compiled-host load requests pass with hydration skipped; the
temporary listener is stopped. Language formatting and diff checks pass. Native
wire suites were not rerun because language/compiler/native-provider code is
unchanged. Direct-executor rejection cleanup is not subprocess-integration-tested
by these file-reader tests.

Evidence: `/private/tmp/oxide-onnx-progress-file-{focused,engine,build,release,release-audit,load}.log`.

This is a Rust-host input bound, not native AI migration or real-model rendering
acceptance. Special-file read latency, synchronous generation, descendant
isolation, ONNX stability and containment/listener/platform/staging/AI gates
remain open. Production readiness is not claimed.

### Bounded ONNX Progress Output

Queued ONNX stdout previously used allocating line reads and an unbounded
channel. It now retains at most 4,096 bytes per line, discards oversized lines
through LF, ignores invalid UTF-8/non-progress noise and queues only parsed
updates. The queue holds at most 32 updates; each host poll applies at most 32
so a continuous producer cannot monopolize cancellation/deadline checks.
Full/disconnected queues drop advisory updates instead of blocking stdout.
Normal progress parsing/clamping, progress-file fallback and terminal state
remain; intermediate events are not guaranteed during a flood. Reader errors
fail the job instead of being silently swallowed.

Two focused tests cover exact/over-limit lines, 100 KB noise with a valid-looking
suffix, invalid UTF-8, newline/EOF recovery, a 10,000-update flood, clamping and
disconnected consumers. The rebuilt bootstrap passes 428 engine tests and all
64 CLI tests (two engine tests remain intentionally ignored). Full beta release
and current-source audit pass: 335 package checks, 144-source build/benchmarks,
exact artifact reproduction and isolated installed-host execution,
self-reproduction and ABI checks. Six compiled-host load requests pass with
hydration skipped; the temporary listener is stopped. Language formatting and
diff checks pass. Native wire suites were not rerun because language/compiler/
native-provider implementations are unchanged.

Evidence: `/private/tmp/oxide-onnx-progress-{focused,engine,build,release,release-audit,load}.log`.
This verifies the bounded stream reader, not real-model rendering or a complete
job resource gate. Progress-file input limits, synchronous generation,
descendant isolation, ONNX stability and existing containment/listener/platform/
staging/AI gates remain open.

### Queued ONNX Stderr Drain

Queued image generation previously left stderr unread until executor exit.
Enough warnings could fill that pipe and block the executor while the host
waited for completion, eventually timing out an otherwise progressing job.
It now drains stderr concurrently with stdout progress, using the same bounded
capture as readiness probes: 16 KiB retained plus a truncation marker, and a
one-second stderr completion bound. Image-generation failures preserve their
context and exit/signal status, with 4,096-character displayed diagnostics.
Capture errors fail closed. Existing cancellation and job deadlines are unchanged.

Seven focused tests pass, including exact empty/16 KiB/over-limit boundaries,
read failure, generation-context diagnostics and a real subprocess emitting
more stderr than pipe capacity. The final rebuilt bootstrap passes 426 engine
tests and all 64 CLI tests (two engine tests remain intentionally ignored).
Full beta release and current-source audit pass: 335 package checks,
144-source build/benchmarks, exact artifact reproduction and isolated
installed-host execution/self-reproduction/ABI checks. Six compiled-host load
requests pass with hydration skipped; the temporary listener is stopped.
Language formatting and diff checks pass. Native wire suites were not rerun
because language/compiler/native-provider implementations are unchanged.

Evidence: `/private/tmp/oxide-onnx-job-stderr-{focused,engine,build,release,release-audit,load}.log`.
Tests exercise the shared capture and subprocess behavior, not a full real-model
queued rendering. Stdout progress queue/line bounds, synchronous generation,
descendant isolation and ONNX stability remain open, alongside native listener,
runtime containment and platform/staging/AI acceptance gates.

### Single Redirect Location

Response framing now rejects a second Location field case-insensitively, using
the same bounded singleton validator as Content-Type. Returned redirects cannot
combine their owned location with a custom or raw conflicting field. The
application emits its bounded empty 500 fallback instead of ambiguous redirect
metadata. A sole custom Location and repeated Set-Cookie remain supported; this
does not validate directly assigned redirect targets or contain fatal failures.

Five added source/VM assertions cover custom/raw duplication, diagnostics,
fallback and subsequent valid redirect recovery. Four additional native
GET/HEAD wire cases cover both duplication paths in ordinary and ASan/UBSan
builds. All thirty returned-response wire cases, twelve asset cases and existing
TCP lifecycle/recovery checks pass. The initial verifier run tripped its
last-error sentinel because new failures followed the sentinel's informational
response case; placing them before that case preserves the original assertion
and the final suite passes. All six native HTTP differential corpora pass,
including incremental/raw Location rejection. Compact stored-case identifiers
keep the corpus within its unchanged ceiling.

Thirteen tooling tests, both focused source/VM checks, 423 engine tests and
64 CLI tests pass (two engine tests remain intentionally ignored). Existing
combined/compiler and HTTP application instruction-budget checks pass without
widened quotas. Full beta release and current-source audit pass: 335 package
checks, 144-source build/benchmarks, exact artifact reproduction and isolated
installed-host execution/self-reproduction/ABI checks. Six compiled-host load
requests pass with hydration skipped; the temporary listener is stopped.
Language formatting and diff checks pass.

Evidence: `/private/tmp/oxide-single-location-{harness,tooling-final,engine,load,release,release-audit}.log`,
`/private/tmp/oxide-single-location-tcp-final.json` and
`/private/tmp/oxide-single-location-framing.json`. ONNX stability, fatal runtime
containment, native listener migration and platform/staging/AI gates remain open.

### Bounded ONNX Readiness Probes

ONNX executor readiness no longer uses an unbounded blocking output capture.
The direct child has a 120-second execution deadline and is killed/reaped on
timeout, with explicit errors if stopping or reaping fails. Stdout is discarded;
a concurrent reader drains stderr while retaining at most 16 KiB plus a
truncation marker. The existing 4,096-character displayed diagnostic bound and
exit/signal classification remain. Stderr completion after child exit has a
separate one-second bound. This prevents a stalled or noisy probe from blocking
ordinary readiness indefinitely; it is not descendant process-group isolation,
an ONNX crash fix or completed AI acceptance.

Four focused tests pass, including a stalled subprocess, stderr exceeding pipe
capacity, warning-compatible success and exit/signal/malformed-output cases.
The final rebuilt implementation passes the entire engine suite: 423 passed,
zero failed, two intentionally ignored, plus all 64 CLI tests. Full beta release
and current-source audit pass: 335 package checks, 144-source build/benchmarks,
exact artifact reproduction and isolated installed-host execution,
self-reproduction and ABI checks. Six compiled-host load requests pass with
hydration skipped; the temporary listener is stopped. Language formatting and
diff checks pass. Native wire suites were not rerun; native/language compiler
implementations are unchanged.

Evidence: `/private/tmp/oxide-onnx-bounded-{focused,engine-final,build-final,release,release-audit,load}.log`.
ONNX stability, fatal runtime containment, native listener migration and platform/
staging/AI gates remain open.

### Scope Capture Differential Baseline Repair

The failing engine regression generated an eager compiler reference by removing
only ordinary-static lazy scope capture. Checked `Function.invokeAs` validation
has a second capture block, so the reference still contained `scopeReady` after
its declaration was removed. The test now requires both anchors exactly once
and removes both, preserving the assertion against leftover lazy state instead
of weakening it. Two additional checked-call cases cover valid local arguments
and Number-versus-String rejection; declaration collection supplies contracts
to both reference and current compiler. Compiler/runtime behavior is unchanged.

The focused differential passes ten diagnostic cases for both implementations
and retains measured savings: 474,929 eager versus 270,335 lazy instructions for
the unused-scope fixture. The entire engine suite is green again: 421 passed,
zero failed, two intentionally ignored; all 64 CLI tests pass. Full beta release
and current-source audit pass: 335 package checks, 144-source build/benchmarks,
exact artifact reproduction and isolated installed-host execution,
self-reproduction and ABI checks. Six compiled-host load requests pass with
hydration skipped; the temporary listener is stopped. Language formatting and
diff checks pass. Native wire suites were not rerun for this test-only repair.

Evidence: `/private/tmp/oxide-scope-baseline-{focused,engine,release,release-audit,load}.log`.
This resolves the engine failure reported in the preceding milestone; ONNX
stability, fatal runtime containment, native listener migration and platform/
staging/AI acceptance still prevent a production-readiness claim.

### ONNX Readiness Failure Diagnostics

Failed executor readiness checks now preserve subprocess exit/signal status,
including empty-stderr crashes, and limit the displayed lossy-decoded stderr to
4,096 Unicode characters with a truncation marker. Successful checks still
tolerate dependency warnings. Doctor/release remain fail-closed, without hidden
retries. This makes the observed native ONNX abort identifiable; it does not
repair the executor, bound subprocess capture/time or complete the AI gate.

Both focused diagnostic tests pass, covering ordinary exits, abort/kill signals,
empty stderr, warnings and malformed oversized stderr. The rebuilt bootstrap
passes all 64 CLI tests. The full engine suite reports 420 passed, two ignored
and one failure: `compiler_static_validation_captures_scopes_lazily_and_preserves_diagnostics`
asserts that its generated eager baseline contains no `scopeReady`, but the
current compiler leaves another occurrence outside that test's replacement
anchor. That compiler/test issue remains unresolved; the full suite is not green.

Beta package release and current-source audit pass: 335 harness checks,
144-source build/benchmarks, exact artifact reproduction and isolated installed
execution/self-reproduction/ABI checks. Six compiled-host load requests pass
with hydration skipped; the temporary listener is stopped. Language formatting
and diff checks pass. Native HTTP acceptance and instruction-budget probes were
not rerun because language/compiler/provider implementations are unchanged.

Evidence: `/private/tmp/oxide-onnx-diagnostics-{tests,engine,cli,build,release,release-audit,load}.log`.
The engine regression, ONNX stability and existing containment/listener/platform
gates prevent any production-readiness claim.

### Text Asset Grant Snapshots

Native asset acceptance now modifies the granted ASCII file and deletes the
granted UTF-8 file after listener readiness. All twelve wire cases must still
use the original startup snapshots, including GET/HEAD, byte limits and error
recovery. The working directory also contains the otherwise-missing asset with
secret contents, but it remains ungranted and must return empty 404. Ordinary
and ASan/UBSan runs pass. A third ordinary run reloads the changed file at
startup and verifies the updated body, proving restart refresh rather than
per-request OS reads. These are grant/deployment contract tests, not hot reload.

Seven tooling tests and the full native TCP suite pass. The first beta release
attempt failed doctor because the external ONNX executor aborted with a
`recursive_mutex lock failed` error. The unmodified retry passes doctor and
the full release: 335 package checks, 144-source build/benchmarks, exact artifact
reproduction and isolated installed-host execution, self-reproduction and ABI
checks. Current-source release audit and six compiled-host load requests pass;
hydration was skipped for the load check and the temporary listener stopped.
Language formatting and diff checks pass. The initial ONNX failure is retained
as evidence of an external readiness risk, not treated as a completed AI gate.
Runtime/compiler implementations are unchanged; instruction-budget probes,
broad HTTP differential corpora and the full Rust engine suite were not rerun.

Evidence: `/private/tmp/oxide-asset-snapshots-{tooling,load,release,release-retry,release-audit}.log`
and `/private/tmp/oxide-asset-snapshots-tcp.json`. Fatal runtime containment,
native production listener migration and platform/staging/AI gates remain open.

### UTF-8 Text Asset Boundaries

The explicitly packaged text-asset fixture now includes an accented letter,
supplementary-plane emoji and newline: three Unicode scalar values but seven
UTF-8 bytes. Six added source/VM assertions verify exact seven-byte admission,
six-byte rejection with a cleared body, and GET/HEAD Content-Length framing.
Native acceptance grants the asset separately at runtime and adds four wire
cases for GET, HEAD, oversized fallback and a subsequent healthy response.
This verifies personal-site text asset behavior without changing runtime policy
or implementing binary/streaming files.

All 335 package checks and seven verifier tooling tests pass. Native TCP
acceptance passes twelve asset wire cases, including the new byte boundaries,
in ordinary and ASan/UBSan builds, alongside existing response, cleanup, budget,
recovery and signal checks. Full beta release and current-source audit pass:
144-source build/benchmarks, exact artifact reproduction and isolated
installed-host execution, self-reproduction and ABI checks. Six compiled-host
load requests pass with hydration skipped; the temporary listener is stopped.
Language formatting and diff checks pass. Runtime/compiler implementations are
unchanged; instruction-budget probes, broader HTTP differential corpora and the
full Rust engine suite were not rerun.

Evidence: `/private/tmp/oxide-utf8-assets-{harness,tooling,load,release,release-audit}.log`
and `/private/tmp/oxide-utf8-assets-tcp.json`. Fatal runtime containment, native
production listener migration and platform/staging/AI gates remain open.

### Shutdown During Rejection Cleanup

Native TCP acceptance now covers SIGINT and SIGTERM during active post-rejection
discard, both normally and under ASan/UBSan. Each fixture receives the complete
empty 413 before cleanup expires, signals the service, then sends eight late
bytes without closing the peer. The process must exit successfully within the
bounded shutdown allowance and report `stopped`, ten discarded bytes (including
the trailing header terminator), one cleanup timeout, zero failed writes/accept
timeouts and the original oversized-body diagnostic. No new response may be
written during cleanup. Signals retain the active exchange deadline and limits.

All seven verifier tooling tests and the native TCP acceptance suite pass,
including the four new signal/build combinations and existing returned/borrowed
responses, assets, cleanup limits, recovery and lifecycle cases. Full beta
release and current-source audit pass: 335 harness checks, 144-source
build/benchmarks, exact artifact reproduction and isolated installed-host
execution, self-reproduction and ABI checks. Six compiled-host load requests
pass with hydration skipped; the temporary listener is stopped. Language
formatting and diff checks pass. This milestone changes tests/documentation
only; instruction-budget probes and the full Rust engine suite were not rerun.

Evidence: `/private/tmp/oxide-rejection-shutdown-{tooling,load,release,release-audit}.log`
and `/private/tmp/oxide-rejection-shutdown-tcp.json`. Fatal runtime containment,
native production listener migration and platform/staging/AI gates remain open;
this is lifecycle verification, not complete production readiness.

### Single Response Content Type

Response framing now rejects a second Content-Type case-insensitively, rather
than emitting ambiguous metadata. The same field validator is reused while
rebuilding raw fields, so returned custom headers and directly mutated framing
state cannot bypass admission. Response callers set the owned contentType
instead of appending a conflicting custom field. Repeated Set-Cookie and other
existing multi-value field behavior is unchanged.

Two new source/VM assertions cover mixed-case custom and raw Response fields.
Native response corpus cases cover incremental and stored-field rejection;
asset server GET/HEAD cases verify bounded empty 500 fallback and subsequent
healthy responses in the same process. This is a conservative singleton rule,
not general metadata policy or fatal runtime failure containment.

All six focused source/VM checks and twelve verifier tooling tests pass. Native
TCP acceptance passes eight asset wire cases (including duplicate-type GET/HEAD
recovery), existing returned/borrowed responses, cleanup, budgets, deadlines,
peer recovery and shutdown checks in normal and ASan/UBSan builds. All six
native HTTP differential corpora pass, including incremental/raw duplicate-type
rejection and repeated cookies. Shorter generated case identifiers preserve the
existing 40 KB corpus ceiling; neither test nor runtime quotas were widened.
Unchanged instruction limits admit the combined compiler at 49,439,932 steps
and expanded HTTP application at 25,179,176. Six compiled-host load requests pass
with hydration skipped; the temporary listener is stopped. Full beta release
and current-source audit pass: 335 harness checks, 144-source build/benchmarks,
exact artifact reproduction and isolated installed-host execution,
self-reproduction and ABI checks. Language formatting and diff checks pass.
The full Rust engine suite was not rerun; compiler/backend sources are unchanged.

Evidence: `/private/tmp/oxide-single-content-type-{harness,tooling-final,budget,load,release,release-audit}.log`
and `/private/tmp/oxide-single-content-type-{tcp,framing-final}.json`. Runtime
containment, native listener migration and platform/staging/AI gates remain open.

### Returned Response Custom Headers

`Response.withHeader:value:` returns a snapshot with a validated custom field,
allowing returned text assets and other handlers to set explicit security/cache
policy. Each inserted field is limited to 8,192 UTF-8 bytes and reuses existing
header-name/value/reserved-field validation. Framing revalidates all stored
fields against actual application count/head limits instead of trusting mutable
custom state. Existing content type, redirects and cookie methods are retained.

Eleven new source/VM assertions cover snapshot isolation, exact nosniff framing,
reserved headers, CR/LF injection, aggregate count overflow and raw-field
mutation. Native helper assertions and asset GET/HEAD wire cases exercise the
new method and security header in normal and sanitizer builds. Header policy is
explicit; this does not automatically choose CSP/cache policy or recover fatal
handler failures.

All six focused source/VM checks and six verifier tooling tests pass. Native
asset helper conformance, six asset wire cases including nosniff GET/HEAD and
the existing 26 returned/borrowed response cases pass normally and under
ASan/UBSan, alongside existing TCP budgets, rejection cleanup, deadline,
recovery and shutdown checks. All six native HTTP differential corpora pass.
Unchanged instruction limits admit the combined compiler at 49,439,932 steps
and expanded HTTP application at 24,944,266. Six compiled-host load requests
pass with hydration skipped; the temporary listener is stopped. Full beta
release and current-source audit pass: 335 harness checks, 144-source
build/benchmarks, exact artifact reproduction and isolated installed-host
execution/self-reproduction/ABI checks. Language formatting and diff checks pass.
The full Rust engine suite was not rerun; native checks reuse the hash-verified
image because compiler/backend sources are unchanged.

Evidence: `/private/tmp/oxide-returned-headers-{harness-final,tooling,budget,load,release,release-audit}.log`
and `/private/tmp/oxide-returned-headers-{tcp,framing}.json`. Runtime containment,
native production listener migration and platform/staging/AI gates remain open.

### Granted Text Asset Responses

The language helper `httpResponseGrantedText` returns bounded UTF-8 text from
explicit native filesystem snapshots. It reuses SourceFiles path validation
before host calls, returns an empty 404 for missing grants, clears oversized
bodies and records errors for bounded 500 recovery. Constant registered asset
routes support GET/HEAD without request-to-OS-path mapping. See
[the text asset contract](http-text-assets.md) for grants and limits.

Eleven source/VM assertions cover exact body/head encoding, byte boundaries,
missing files, unsafe paths and minimum negative limits. Native fixtures cover
the same helper plus six wire requests: GET, HEAD, missing grant, unsafe path,
oversized asset and subsequent healthy reply in one process, normally and under
ASan/UBSan. This is text snapshot serving, not binary/streaming Response.file,
automatic public listener binding or complete production readiness.

Both focused source/VM checks and six verifier tooling tests pass. Native helper
conformance and all six asset wire cases pass normal and ASan/UBSan execution,
alongside existing TCP response, rejection/discard, budgets, deadlines, recovery
and shutdown checks. Both new modules are explicit package libraries and the
text fixture is a declared asset. Final beta release and current-source audit
pass: 335 harness checks, 144-source build/benchmarks, exact compiler/package
reproduction and isolated installed-host execution/self-reproduction/ABI checks.
Six final-manifest compiled-host load requests pass with hydration skipped; the
temporary listener is stopped. Unchanged instruction ceilings admit the combined
compiler at 49,439,932 steps and HTTP application at 24,775,110. Language
formatting and diff checks pass. Full Rust engine tests and broad framing corpora
were not rerun; compiler/backend sources are unchanged.

Evidence: `/private/tmp/oxide-text-asset-{harness,tooling,budget,load-final,release-final,release-audit-final}.log`
and `/private/tmp/oxide-text-asset-tcp.json`. Runtime containment, native production
listener migration and platform/staging/AI gates remain open.

### Server Cleanup Aggregation

Server results now aggregate discarded bytes, cleanup timeouts and cleanup
limit terminations and preserve the last discard reason across healthy replies.
The server loop uses one result-recording method for exchange writes, failures,
diagnostics and cleanup. Accept timeouts remain separate, and successfully
written error replies remain successful writes. Every run has fresh counters.

Eleven new source/VM assertions cover exact totals, EOF/timeout/ceiling/grant
classification, diagnostic retention, successful error writes, failed writes,
accept-timeout separation and independent results. Native repeated-server
fixtures assert real discarded bytes, reason retention after healthy requests
and isolation across successive runs in normal and sanitizer builds.

Both focused source/VM checks and six verifier tooling tests pass. Native TCP
verification passes aggregate accounting/run isolation, all six discard
boundary fixtures, 26 repeated server wire cases, four oversized cases and
existing Expect, budgets, deadlines, peer recovery, epochs and shutdown/drain
checks in normal and ASan/UBSan builds. Unchanged instruction limits admit the
combined compiler at 49,439,932 steps and HTTP application at 24,775,110. Six
compiled-host load requests pass with hydration skipped; the listener is stopped.
Full beta release and current-source audit pass: 333 harness checks, 142-source
build/benchmarks, exact compiler/package reproduction and isolated installed-host
execution/self-reproduction/ABI checks. Language formatting and diff checks pass.
Broad framing corpora and the full Rust suite were not rerun; native checks reuse
the verified image because compiler/backend sources are unchanged.

Evidence: `/private/tmp/oxide-server-discard-{harness,tooling,budget,load,release,release-audit}.log`
and `/private/tmp/oxide-server-discard-tcp.json`. Runtime failure containment,
production listener migration and platform/staging/AI acceptance remain open.

### Rejection Discard Accounting

Transport results now expose discarded-byte count and termination reason,
separate from parsed body bytes and the original exchange error. No-discard
paths retain zero/empty defaults; cleanup preserves successful write status and
the rejection diagnostic. Termination records EOF, timeout, peer failure,
connection-byte exhaustion or the configured discard ceiling.

Focused native fixtures check exact counts for queued EOF (66), open-peer
timeout (2), discard ceiling (256) and input-grant exhaustion (3), plus zero
discard on output failure and healthy requests. The same fixtures run under
ASan/UBSan. These explicitly verify the previous cleanup's bounded behavior,
not just that an error response arrives. Beyond-ceiling reset remains allowed
only when complete expected response bytes have already arrived; arbitrary-input
graceful close is not claimed.

Four focused source/VM checks and six tooling tests pass. All six discard
accounting fixtures pass in normal and ASan/UBSan builds alongside 26 repeated
server wire cases, four oversized full-head cases and existing Expect,
budget/deadline/peer-recovery/epoch/shutdown checks. Unchanged instruction limits
admit the combined compiler at 49,439,932 steps and HTTP application at
24,775,110. Six compiled-host load requests pass with hydration skipped; the
temporary listener is stopped. Full beta release and current-source audit pass:
333 harness checks, 142-source build/benchmarks, exact artifact reproduction and
isolated installed-host execution/self-reproduction/ABI checks. Language
formatting and diff checks pass. The broad HTTP differential corpus and full
Rust suite were not rerun; compiler/backend sources are unchanged.

Evidence: `/private/tmp/oxide-discard-accounting-{harness,tooling,budget,load,release,release-audit}.log`
and `/private/tmp/oxide-discard-accounting-tcp.json`. Runtime containment,
production listener migration and platform/staging/AI acceptance remain open.

### Bounded Queued Rejection Drain

After sending a parser/Expect error response successfully, transport discards
at most `maxHead` additional bytes under the existing absolute connection
deadline and input-byte grant. No rejected bytes enter application body storage
or invoke a handler; the original rejection diagnostic remains intact. EOF,
timeout, peer failure, byte-grant exhaustion or the discard ceiling ends drain.
Successful requests and failed writes do not enter this path.

This addresses the previously observed reset from small unread header/body
tails: native 413 fixtures again send complete heads, one also queues 64 body
bytes, and the repeated server fixture queues a rejected body byte before a
healthy subsequent request. Open clients may occupy their existing deadline;
data beyond the discard ceiling can still reset on close. This is bounded
best-effort cleanup, not arbitrary-input graceful delivery or runtime isolation.

Verification passes four focused source/VM checks, six verifier tooling tests,
four complete-head/open-socket oversized admission cases (including queued body)
and 26 repeated server wire cases in normal and ASan/UBSan builds. Existing
Expect diagnostics, peer recovery, byte grants, deadlines, epochs and shutdown
drain checks pass. The combined compiler remains at 49,439,932 steps and HTTP
application at 24,775,110 under unchanged instruction ceilings. Six compiled-host
load requests pass with hydration skipped; the temporary listener is stopped.
Full beta release and current-source audit pass: 333 harness checks, 142-source
build/benchmarks, exact compiler/package reproduction and isolated installed-host
execution/self-reproduction/ABI verification. Language formatting and diff checks
pass. The broad framing corpus and full Rust suite were not rerun; native tests
reuse the hash-verified image because compiler/backend sources are unchanged.

Evidence: `/private/tmp/oxide-rejection-drain-{harness,budget,tooling-final,load,release,release-audit}.log`
and `/private/tmp/oxide-rejection-drain-tcp-final.json`. This supersedes the
prefix-only evidence in the historical oversized-body milestone for small
queued tails; runtime containment, unbounded-input graceful delivery, production
listener migration and platform/staging/AI acceptance remain open.

### Oversized Request Body Status

Application dispatch now maps the parser's `request body too large` rejection
to an empty 413 Content Too Large rather than a generic 400. Transport still
stops at the rejected Content-Length field, does not read the advertised body
or invoke a handler, and retains its diagnostic locally. Malformed lengths
remain 400; the parser itself and request ceilings are unchanged.

Six new source/VM assertions cover header-time rejection, zero body bytes, exact
413 framing, retained diagnostics and malformed-length compatibility. Native
wire cases withhold body bytes and leave sockets open for ordinary, leading-zero
and larger-than-integer advertised lengths. A repeated server fixture includes
an oversized request followed by a healthy reply in the same process.

The native admission fixtures stop at the rejected Content-Length line, before
the blank-line terminator: rejection happens at that field, not at head
completion. The initial full-head fixture exposed macOS TCP ECONNRESET when the
server closes with unread bytes queued. Reliable graceful rejection with queued
remaining headers/body is still an open transport gate; these passing-prefix
fixtures must not be interpreted as proving that behavior.

Final verification passes four focused source/VM harness checks, six verifier
tooling tests, three field-prefix/open-socket 413 cases and 26 repeated server
wire cases in normal and ASan/UBSan builds, plus the existing Expect, budget,
deadline, peer-recovery and shutdown/drain checks. Unchanged instruction limits
admit the combined compiler at 49,439,932 steps and expanded HTTP application
at 24,775,110 steps. Six compiled-host load requests pass with hydration skipped;
the temporary listener is stopped. Full beta release and current-source audit
pass: 333 harness checks, 142-source build/benchmarks, exact compiler/package
reproduction and isolated installed-host execution/self-reproduction/ABI checks.
Language formatting and diff checks pass. Full Rust engine tests and broad
framing corpora were not rerun; compiler/backend sources are unchanged.

Evidence: `/private/tmp/oxide-body-limit-status-{harness,tooling,budget,load,release,release-audit}.log`
and `/private/tmp/oxide-body-limit-status-tcp-final.json`. The initial
`oxide-body-limit-status-tcp.err` records the queued-input reset, not passing
acceptance. Runtime containment, graceful queued-input rejection, production
listener migration and platform/staging/AI gates remain open.

### Request Rejection Diagnostics

Transport results now retain request parser and Expect rejection errors after a
successful 400/417 write. Previously assigning the empty response framing error
silently discarded the request rejection, leaving server `lastError` unset.
Response encoding failures still take priority, and write failures override
both. Diagnostics stay in local result metadata, not wire response bodies.
Healthy subsequent exchanges do not clear the server's last recorded error.

Six new source/VM assertions cover clean requests, parser rejection before and
after encoding, Expect rejection and response-error precedence. Native checks
assert all four Expect diagnostics and a missing-Host rejection followed by a
healthy request in one server run, while retaining the previous response-error
checkpoint. This improves observability, not fatal runtime failure containment.

Four focused harness checks and six verifier tooling tests pass. Native TCP
verification passes 24 returned/borrowed server wire cases and four open-socket
Expect cases in normal and ASan/UBSan builds, including local diagnostics,
subsequent healthy exchanges and the existing budgets/deadlines/recovery/drain
checks. Unchanged instruction limits admit the compiler at 49,439,932 steps and
HTTP application at 24,754,317 steps. Six compiled-host load requests pass with
hydration skipped; the temporary listener is stopped. Full beta release and
current-source audit pass: 333 harness checks, 142-source build/benchmarks,
exact compiler/package reproduction and isolated installed-host execution,
self-reproduction and ABI checks. Language formatting and diff checks pass.
The broad framing differential corpus and full Rust engine suite were not rerun;
compiler/backend sources remain unchanged and native checks reuse the verified
compiler image. Production listener/platform/staging/AI gates remain open.

Evidence: `/private/tmp/oxide-request-diagnostics-{harness,tooling,budget,load,release,release-audit}.log`
and `/private/tmp/oxide-request-diagnostics-tcp.json`.

### Error Fallback Capacity Admission

Server admission now attempts to encode the empty 500 fallback using the actual
application response limits before accepting connections. Previously any
positive head ceiling was admitted, even when it could not hold an error reply.
Such profiles now fail with `HTTP response profile cannot encode error fallback`
and reason `admission`, with zero accepts and zero accept timeouts. The current
fallback fits exactly 76 bytes; zero body and custom-header allowances remain
valid. Generic framing and direct transport helpers are unchanged.

Seven additional source/VM assertions cover 75/76-byte boundaries, a one-byte
ceiling, zero body/header allowances and fail-before-accept result fields.
The native verifier also executes server admission under ASan/UBSan in both
default and service resource profiles. This validates configured capacity, not
runtime failure containment or arbitrary handler-code isolation. Production
listener migration and physical/Linux/staging/AI acceptance remain open.

Verification passes: both focused source/VM checks, six verifier tooling tests,
native server admission in default/service profiles in normal and ASan/UBSan
builds, and the full native TCP smoke (22 returned/borrowed response cases,
four body-withheld Expect cases, budgets, deadlines, peer recovery, request
epochs and shutdown/drain checks). The unchanged budget test admits the combined
compiler at 49,439,932 steps and HTTP application at 24,754,317 steps. Six
compiled-host load requests pass with hydration skipped; the listener is stopped.
Full beta release and current-source release audit pass: 333 harness checks,
142-source build/benchmarks, exact artifact reproduction and isolated installed
host execution/self-reproduction/ABI checks. Language formatting and diff
whitespace checks pass. The full Rust suite and broad HTTP differential corpora
were not rerun for this server-only change; compiler/backend sources are unchanged.

Evidence: `/private/tmp/oxide-fallback-admission-{harness,tooling,budget,load,release,release-audit}.log`
and `/private/tmp/oxide-fallback-admission-tcp-final.json`.

### Expectation Admission Before Body Reads

The native language transport checks Expect fields once when request headers
complete, before awaiting body bytes. Because 100-continue negotiation is not
implemented, any Expect field produces an empty 417 Expectation Failed instead
of waiting for a body while the client waits for an interim response. The
application does not dispatch a handler for the rejected request. Generic
request framing remains policy-neutral; the response encoder now names 417.

Eight source/VM assertions cover completed headers with no body bytes,
100-continue, mixed-case/unknown/empty/repeated expectations, exact 417 framing
and no-Expect compatibility. Native wire checks leave sockets open and withhold
all body bytes, so success requires rejection before a body-read timeout.
This is conservative Expect rejection, not 100-continue support or runtime
failure containment. Remaining native listener/platform/staging/AI gates stay open.

Four focused source/VM harness checks and twelve tooling tests pass. Native TCP
verification passes four open-socket/body-withheld expectation cases in normal
and ASan/UBSan builds, twenty-two existing returned/borrowed response cases and
the existing budgets, deadline/peer recovery, repeated-request and shutdown/drain
checks. Native server admission now derives its exact output oracle from the
conformance harness instead of a stale duplicated literal. All six native HTTP
differential corpora pass, including named 417 responses and generic request
framing compatibility. Unchanged instruction limits admit the combined entry
at 49,439,932 steps and expanded application at 24,754,317 steps. Six compiled-host
load requests pass with hydration skipped; the temporary listener is stopped.

Evidence: `/private/tmp/oxide-expectation-{harness,budget,tooling-final,load}.log`
and `/private/tmp/oxide-expectation-{tcp-final,framing}.json`.
Full beta release verification and current-source release audit pass: 333
harness checks, 142-source build/benchmarks, exact compiler/package reproduction
and isolated installed-host execution/self-reproduction/ABI checks.
Evidence: `/private/tmp/oxide-expectation-{release,release-audit}.log`.
Language package formatting and `git diff --check` pass. Full Rust engine tests
and repository-wide Rust formatting were not rerun; native checks reuse the
hash-verified image because compiler/backend sources are unchanged.

### Single Final Response Admission

The single-response transport now rejects handler statuses 100 through 199
instead of writing an informational-only response and closing the connection.
Returned and borrowed handlers use the bounded empty 500 fallback, retaining
the original admission diagnostic. There is no protocol-upgrade or interim/final
sequence implementation. Generic response framing still supports informational
frames; the restriction applies only to transport encoding.

Ten focused source/VM assertions cover 100/101/103/199, HEAD, borrowed replies,
the 200 boundary, invalid 99 status diagnostics and generic 100 encoding.
Six focused harness checks, six verifier tooling tests and normal/ASan/UBSan
native fixtures pass. Twenty-two live wire cases pass, including informational
statuses from both handler forms, a final 500 for HEAD and subsequent healthy
requests in the same process. Existing TCP connection/output budgets, peer and
deadline recovery, request epochs and shutdown/drain checks pass.
The unchanged instruction budget admits the combined compiler entry at
49,439,932 steps and expanded HTTP application at 24,714,997 steps. Six
compiled-host load requests pass with hydration skipped; the listener is stopped.
Evidence: `/private/tmp/oxide-final-status-{harness,budget,tooling,load}.log`
and `/private/tmp/oxide-final-status-{native,tcp}.json`.
Full beta release verification and current-source release audit pass: 333
harness checks, 142-source build/benchmarks, exact compiler/package reproduction
and isolated installed-host execution/self-reproduction/ABI verification.
Evidence: `/private/tmp/oxide-final-status-{release,release-audit}.log`.
Language package formatting and `git diff --check` pass. Full Rust engine tests
and repository-wide Rust formatting were not rerun; compiler/backend sources
are unchanged and native checks use the existing hash-verified image.
Runtime failure containment, native production listener migration and
physical/Linux/staging/AI acceptance remain open.

### Stored Response Field Revalidation

Transport encoding now rebuilds a fresh bounded response frame from its stored
CRLF fields before writing. It reuses `field:value:` validation for every
parsed name/value, rather than trusting mutable `fields` or `headers`. Reserved
framing headers, malformed/incomplete lines, control bytes and actual header
count overflow now produce an empty bounded HTTP 500. Byte limits are checked
before scanning; repeated fields retain order and existing canonical formatting
and value whitespace are preserved. Existing diagnostics remain sticky.

Eight source/VM assertions cover direct raw framing-header assignment, forged
header counts, incomplete fields and valid repeated cookies/value whitespace.
The native corpus adds malformed/reserved/control/obs-fold cases, count overflow
and canonicalization of valid stored fields. This closes the raw stored-field
validation boundary, not arbitrary-code isolation or runtime failure containment.

Six focused harness checks, twelve tooling tests and package typechecking pass.
Normal/ASan/UBSan native fixtures, all six HTTP differential corpora and seventeen
live wire cases pass, including raw reserved headers, forged counts, incomplete
fields and subsequent valid requests. Sixteen stored-field corpus cases cover
rejection and valid canonicalization. Existing TCP budgets, peer/deadline
recovery, request epochs and shutdown/drain checks pass. Early error exits return
fresh failed frames without consuming the accumulating result, satisfying
ownership analysis. The initial release typecheck rejection was corrected
before final acceptance; its failed log is not release evidence.

Unchanged instruction budgets admit the combined entry at 49,439,932 steps and
expanded HTTP application at 24,649,612 steps. Six compiled-host load requests
pass with hydration skipped; the temporary listener is stopped. This does not
prove AI or physical/platform acceptance.

Evidence: `/private/tmp/oxide-response-fields-{harness-final,budget-final,tooling-accepted,load}.log`
and `/private/tmp/oxide-response-fields-{native-final,tcp-final,framing-final-accepted}.json`.
Full beta release verification and current-source release audit pass: 333
harness checks, 142-source build/benchmarks, exact compiler/package artifact
reproduction and isolated installed-host execution/self-reproduction/ABI checks.
Evidence: `/private/tmp/oxide-response-fields-{release-final,release-audit}.log`.
Language package formatting and `git diff --check` pass; the full Rust engine
suite and repository-wide Rust formatting were not rerun. Compiler/backend
sources are unchanged, so native checks use the existing hash-verified image.

### Application-Owned Response Ceilings

Transport encoding now tightens the handler's response framing against the
application's configured body/header/head limits before writing. Replacing a
borrowed reply's framing with a looser profile no longer bypasses application
ceilings. Already stricter limits are retained; existing header counts are
rechecked after tightening. Failures use the empty bounded HTTP 500 fallback
and preserve diagnostics.

The head-limit regression exposed an overflow-sentinel bug in response framing:
when existing fields exceeded a newly lowered ceiling, `byteSize` returned -1
and subtracting it incorrectly increased available space. Both field insertion
and final encoding now reject that sentinel before arithmetic. Two direct
native corpus regressions cover these paths. Twelve new source/VM assertions
cover enlarged body/header/head profiles, HEAD, stricter limits, invalid limits,
diagnostic retention and a subsequent healthy response.

Six focused harness checks and twelve verifier tooling tests pass. The updated
fixtures and full native HTTP differential corpus pass normal/ASan/UBSan
execution. Thirteen live TCP cases pass, including looser handler profiles and
subsequent healthy requests; existing connection budgets, request epochs,
deadlines, peer recovery and shutdown/drain checks pass. The unchanged package
instruction budget admits the combined entry at 49,439,932 steps and expanded
HTTP application at 24,102,105 steps. Six compiled-host load requests pass with
hydration skipped; the temporary listener is stopped.

Full beta release verification and current-source release audit pass: 333
harness checks, 142-source build/benchmarks, exact compiler/package reproduction
and isolated installed-host execution/self-reproduction/ABI verification.
Language package formatting and `git diff --check` pass. The full Rust engine
suite and repository-wide Rust formatting were not rerun. Native verification
uses the existing hash-verified image; compiler/backend sources are unchanged.

Evidence: `/private/tmp/oxide-response-ceilings-{harness-accepted,budget-accepted,tooling-accepted,load}.log`
and `/private/tmp/oxide-response-ceilings-{native-accepted,tcp-accepted,framing}.json`.
Release evidence: `/private/tmp/oxide-response-ceilings-{release-accepted,release-audit}.log`.

This is configured response-limit enforcement, not a sandbox for arbitrary
handler code. Raw mutable framing state, explicit runtime failures, native
production listener migration and physical/Linux/staging/AI gates remain open.

### Bounded Response-Encoding Failure Recovery

`HttpApplicationResponse.encodeOrError:` now emits a fresh, empty HTTP 500 when
handler response encoding fails. It discards handler headers/body and retains
the original body/header/head ceilings; if those ceilings cannot hold the
fallback, no bytes are written. The transport preserves the original diagnostic
and the server records it in `lastError`, even after a successful fallback write.
Successful error responses count as `written`, not failed transport writes.
Direct `encode:` remains strict and unchanged.

Ten focused source/VM assertions cover header injection, oversized bodies,
zero header allowance, invalid status, bodyless status with a body, HEAD,
diagnostic retention, inadequate fallback head capacity and a subsequent healthy
response. This recovers ordinary response-encoding errors only: `Runtime.fail`,
quota/deadline failures and invariant violations are still process-fatal in the
native runtime. Full request-local runtime failure containment remains open.

Four focused harness checks and normal/ASan/UBSan native fixtures pass. The
native TCP suite passes nine returned/borrowed wire cases, including an empty
500 followed by a healthy request in the same process, and checks retained
server diagnostics. Existing deadline, reset, byte/output budget, repeated
request and shutdown/drain acceptance also passes. Six tooling tests pass.
The 142-source package builds; unchanged instruction limits admit the combined
entry at 49,439,932 steps and HTTP application at 23,821,387 steps. Six
compiled-host load requests pass with hydration skipped; the listener is stopped.
Full beta release verification and current-source release audit pass: 333
harness checks, exact compiler/package artifact reproduction, 142-source
benchmarks and isolated installed-host launcher/self-reproduction/ABI checks.
`git diff --check` passes. Full engine tests and repository-wide Rust formatting
were not rerun for this language-library change. Compiler sources are unchanged;
native checks use the hash-verified `native-returned-http-2026-10-07` image.

Verification evidence is recorded in
`/private/tmp/oxide-response-fallback-{harness-final,budget,build,load,release,release-audit}.log`
and `/private/tmp/oxide-response-fallback-{native-final,tcp-final}.json`.

### Returned-Response HTTP Dispatch

The shared router/application now admits a borrowed request callback returning
nominal `Response` alongside the existing borrowed request/mutable reply form.
Admission checks the complete signature before registering a route. Method
selection preserves the callback form; application dispatch uses
`Function.invokeAs` with a borrowed-request Response contract and converts its
status/body/headers/redirect/cookies through bounded response framing.
General Object assignability and erased invocation remain unchanged.

Integration exposed a compiler defect: checked calls in class methods used an
incomplete emission-time function list for contract arity. They now use the
existing complete declaration source. Fourteen complete callback inference
cases pass, including a class-method regression. All three focused callback
tests, four application/returned-response harness checks, 64 CLI tests and
92 tooling tests pass. The package builds all 142 sources. The unchanged budget
test passes: combined entry 49,439,932 steps; expanded HTTP application
23,747,430 steps. Six compiled-host load requests pass with hydration skipped;
the temporary listener is stopped. This is not AI acceptance.

Fresh image `build/install/native-returned-http-2026-10-07` passes all twenty
optimized native bootstrap stages and all five current compiler source hashes.
Returned-response and borrowed reply fixtures pass normal/ASan/UBSan native
execution. Checked-callback smoke passes all argument/result/contract/signature
rejections against the corrected image. Relocated image self-build and exact
IR/C reproduction pass. Native TCP verification passes four exact returned
HTML/HEAD/redirect-cookie/OPTIONS wire cases in normal and ASan/UBSan builds,
plus the existing routing, deadlines, peer recovery, repeated-request, byte
budget and service shutdown/drain checks. Full beta release verification and
the current-source release audit pass: 333 harness checks, exact compiler/package
artifact reproduction, 142-source benchmarks, isolated installed-host artifact
execution/self-reproduction and ABI checks. Three focused Response provider
tests also pass; `git diff --check` passes. The full engine suite was not rerun;
repository-wide Rust formatting remains the previously recorded open check.
Evidence: `/private/tmp/oxide-returned-http-{callback-tests,harness,cli,tooling-final,build,budget,load}.log`,
`/private/tmp/oxide-returned-http-{bootstrap,native,checked,image,tcp}.json`.
Final release evidence:
`/private/tmp/oxide-returned-http-{response-tests,release,release-audit}.log`.
The native TCP verifier now grants the newly imported Response provider and
includes four returned-response wire cases in normal and sanitized builds.
The existing borrowed reply fixture remains a compatibility check.

Ownership/unknown-expression parity, automatic public API/provider integration,
files/streams, native default production listener migration, security policy,
request-local runtime failure containment and physical/Linux/staging/AI
acceptance remain open. Previous native image evidence below covers previous
compiler sources, not this class-method contract lookup correction.

### Native Callback Inference Acceptance

The native budget failure recorded below is resolved without raising limits.
Initializer classification now reuses its existing four-token prefix instead
of repeating cursor queries. A differential regression compares twelve
initializer cases against the previous implementation, preserves inferred
types and saves 142 classification steps. All three focused callback tests,
64 CLI tests, 92 tooling tests and the 141-source build pass. Combined-entry
compilation uses 49,439,910 steps (560,090 headroom under 50 million); the HTTP
application uses 20,488,483. Six compiled host load requests pass with zero
failures and model hydration skipped; the listener is stopped.

Fresh image `build/install/native-prefix-check-2026-10-07` passes all twenty
optimized native bootstrap stages, exact two-generation regeneration and all
five current source hashes. Relocated-image smoke passes installed-command
self-build, exact bytecode/C reproduction and all five native commands without
a Rust launcher. Checked-callback smoke passes seven result-type rejections,
five argument-type rejections, six contract rejections, three before-body
signature rejections and string/boolean/nominal result execution in normal and
ASan/UBSan variants. Public Response smoke also passes normal/ASan/UBSan
execution, thirteen invalid factories, seven invalid provider bindings and
object-GC high-water checks; its file factory and production listener remain
unmigrated. A separate diagnostic counter measures 79,605,536 steps
(394,464 headroom under 80 million); that diagnostic is not physical resource
acceptance. The fresh optimized bootstrap is the acceptance evidence.

Evidence: `/private/tmp/oxide-prefix-check-{focused,differential,budget,cli,tooling,build,load}.log`,
`/private/tmp/oxide-prefix-check-bootstrap-final.json`,
`/private/tmp/oxide-prefix-check-{callback,image,response,counter}.json`.
Full beta release verification and the current-source release audit pass:
331 harness checks, exact compiler/package artifact reproduction, 141-source
benchmarks, isolated installed-host self-reproduction and ABI checks. Evidence:
`/private/tmp/oxide-prefix-check-{release,release-audit}.log`.
Ownership parity, unknown-expression inference, returned-response
HTTP dispatch, native production listener migration, files, request-local failure
containment and physical/Linux/staging/AI acceptance remain open. This is not
production readiness. Entries below are historical evidence for earlier sources.
`git diff --check` passes. Repository-wide `cargo fmt --check` fails with broad
formatting differences, including untouched files; no unrelated reformat was
applied. The full engine test suite was not rerun for this focused change.

### Checked Callback Result Inference

The `.oox` compiler now derives `Function.invokeAs` result types from global
contract declarations for direct calls, cached local initializers, arguments,
returns and conditions. Only checked-callback initializers retain a complete
call; ordinary initializer prefixes remain compact. Global contract lookup has
an explicit declaration source rather than depending on local lookup slices.
Function-body lookup slices now stop at their own closing brace, fixing a
regression exposed by nominal inference where a later function's local could
incorrectly determine an earlier function's return type.

Thirteen complete compiler-pipeline cases pass for strings, booleans, nominal
types, mismatches and function-scope isolation; valid output executes. All three
focused checked-callback tests pass, all 64 CLI tests and 92 tooling tests pass,
and the package builds all 141 sources. The combined entry uses 49,473,496 steps
under the unchanged 50-million limit (526,504 headroom); the HTTP application
uses 20,489,513. Six compiled host load requests pass with zero failures and
model hydration skipped; the listener is stopped. Evidence:
`/private/tmp/oxide-callback-results-{focused,combined-final,cli,tooling,build,load}.log`.

Fresh native bootstrap FAILS at first-generation combined-entry source
compilation (`scripts/native-bootstrap-verify.mjs:129`) with
`native-error: instruction budget exceeded`; no new image was exported. A
diagnostic-only combined binary reproduces exact bytecode at 80,059,306 steps,
59,306 above the unchanged 80-million native compiler ceiling. The compiler-only
diagnostic seed uses 79,959,887 steps. Diagnostic resource expansion is not
acceptance or a production limit change. Evidence:
`/private/tmp/oxide-callback-results-bootstrap.err`,
`/private/tmp/oxide-callback-results-{profile,entry-profile}.json`.

The expanded native callback verifier includes seven result-type rejections and
string/boolean/nominal execution under normal/ASan/UBSan builds, but remains
unaccepted pending native budget reduction and fresh bootstrap. The next
priority is reducing validation/lexer work under existing budgets. Full beta
release verification and the current-source audit pass: all 331 harness checks,
exact compiler/package bytecode reproduction, 141-source benchmarks, isolated
installed-host launcher self-reproduction and ABI checks. Evidence:
`/private/tmp/oxide-callback-results-{release,release-audit}.log`. This does not
override the native bootstrap failure. Previous image
fingerprints below cover their previous compiler source, not these edits.
Ownership parity and unknown-expression inference remain open, along with
production HTTP, physical resource, Linux/staging and AI acceptance gates.

### Native Lowering Grant Isolation

The installed self-build budget failure below is resolved without increasing
resource limits. Reproduction isolated it to the IR-to-C phase: lowering the
same artifact with retained import-source grants fails its instruction budget;
lowering with only its artifact grant passes and emits byte-identical C.
`build`, `run` and `serve` now remove compile-time import-source grants from the
automatic lowering invocation, preserving config/profile option values and
keeping application grants isolated. Explicit `lower` retains caller grants.

All 32 launcher tests and 32 image/instrumentation tests pass. New immutable
image `build/install/native-lower-grants-2026-10-07` contains the corrected
launcher and byte-identical compiler executable/C/IR and source snapshots from
the preceding 20-stage bootstrap. Bootstrap evidence is preserved, not rerun;
all bundled compiler sources match current files. Relocated-image smoke now
passes installed-command self-build, exact IR/C reproduction, all five native
commands and normal/ASan/UBSan callback rooting/recovery checks. Expanded checked
callback smoke again passes five type, six contract and three before-body
signature rejection cases without Rust.

Evidence: `/private/tmp/oxide-lower-grants-{launcher,image-tests}.log`,
`/private/tmp/oxide-lower-grants-{image-smoke,callback}.json`, and
`/private/tmp/oxide-self-lower-{extra,only}.err`. The source-aware beta release
audit passes again: `/private/tmp/oxide-lower-grants-release-audit.log`.
The full 331-check beta release run below was not repeated for this launcher-only
edit. Physical resource and Linux/staging acceptance remain open, as do callback
result inference/ownership parity, returned-response HTTP dispatch, files,
production listener migration and request-local failure containment.

### Checked Callback Argument Validation

The `.oox` compiler now rejects known `Function.invokeAs` argument-type
mismatches before emission using the contract's parameter types. Focused tests
cover callback values, literals, nested calls, scoped locals and same-name local
isolation through both the validation prepass and the compiler entrypoint.
Unknown expression types, callback result inference and ownership parity remain
open; this is not full host/native static parity.

Moving the lexer symbol fast path ahead of identifier classification preserves
tokens and lexer state against the previous implementation, including complete
compiler/backend sources and malformed boundaries. A long symbol input saves
1,605,632 instructions. The combined entry passes at 49,140,295 instructions
under the unchanged 50-million limit (859,705 headroom); the HTTP application
passes at 20,438,625. The package build passes 141 sources, all 64 CLI tests and
all 88 tooling tests. Both focused callback tests and both lexer regression
tests pass, including the large interpreted lexer case in 121.25 seconds under
its unchanged 180-second deadline. The full engine suite was not rerun.
Six compiled host load requests pass with zero failures and model hydration
explicitly skipped; the temporary listener is stopped. Evidence:
`/private/tmp/oxide-callback-types-load.log`. This is not AI acceptance.

Evidence: `/private/tmp/oxide-callback-types-{build,cli,tooling,focused,lexer}.log`,
`/private/tmp/oxide-callback-types-symbols.log` and
`/private/tmp/oxide-callback-types-combined-final.log`.

Fresh image `build/install/native-callback-arguments-2026-10-07` passes all 20
native bootstrap stages, exact two-generation compiler/backend/combined-entry
regeneration and all five current source fingerprints without invoking Rust.
Installed-image callback smoke passes five argument-type rejections, six contract
rejections, three before-body signature mismatches and metadata-free rejection,
with normal and ASan/UBSan execution. Public Response regression smoke passes
13 factory and seven provider-binding rejection cases. Evidence:
`/private/tmp/oxide-callback-types-{bootstrap,checked-callback,response}.json`.

Before the grant-isolation fix above, relocated-image acceptance FAILED at the installed `build` command's
self-compiler build (`scripts/native-compiler-image-smoke.mjs:159`):
`native-error: instruction budget exceeded`. Separate bytecode and lowering
regeneration do not prove this combined-command gate. That original image was
not fully accepted; its failure is superseded by the corrected launcher image above.
Evidence: `/private/tmp/oxide-callback-types-image-smoke.err`.

Full beta release verification passes all 331 package checks, exact compiler and
package bytecode reproduction, 141-source benchmarks and isolated installed
host-launcher execution/self-reproduction/ABI verification. The source-aware
release audit passes current source digests, including the six-request load
report. Evidence: `/private/tmp/oxide-callback-types-{release,release-audit}.log`.
This host beta release pass does not override the native image failure, physical
resource acceptance (still false), or remaining production gates. The prior
image/release evidence below applies to its earlier compiler revision.

### String Lexer And Checked Callback Bootstrap

The existing diagnostic profiler measured the combined entry at 50,095,696
instructions, above its unchanged 50-million-instruction package limit.
String lexing now classifies newline, quote and backslash in one special-character
test; ordinary characters no longer pay for a second escape test. A differential
test compares 690 inputs and lexer state against the prior implementation,
including escaped newlines, malformed endings, Unicode and NUL. A 32 KiB ordinary
string saves 131,068 instructions with identical tokens and state.

The unchanged-budget combined-entry test now passes at 49,828,166 instructions,
with debug metadata intact; the HTTP application passes at 20,668,241. Headroom is
only 171,834 instructions and remains a compiler-scalability concern. The complete
141-source package build, 64 CLI tests and 88 tooling tests pass. Evidence:
`/private/tmp/oxide-callback-{cost-profile,combined-budget}.log` and
`/private/tmp/oxide-string-scan-{build,cli,tooling}.log`.

The existing large interpreted lexer stress case passes in 98.6 seconds under
its unchanged 180-second deadline. Focused string boundary and native checked
callback engine tests also pass. This is not a claim that the full engine suite
was rerun. Evidence: `/private/tmp/oxide-string-scan-{lexer-child,callback-native}.log`.

Fresh image `build/install/native-checked-callbacks-2026-10-06` passes all 20
native bootstrap stages and exact two-generation compiler/backend/combined-entry
regeneration without a Rust launcher. All five source hashes match current files.
The installed-image checked callback smoke passes normal and ASan/UBSan execution,
three signature mismatches before callback bodies, six invalid static contracts,
and metadata-free contract rejection. Reports:
`/private/tmp/oxide-string-scan-{bootstrap,checked-callback}.json`.

Relocated-image smoke passes exact bytecode/C reproduction, installed-command
self-build, callback rooting/recovery and normal/ASan/UBSan checks. Public Response
regression smoke passes 13 invalid factory cases and seven provider-binding
rejections; all four response proof hashes match current sources. Reports:
`/private/tmp/oxide-string-scan-{image-smoke,response}.json`.

Full beta release verification passes all 331 package checks, exact compiler and
package bytecode reproduction, 141-source benchmarks, isolated installed-launcher
execution/self-reproduction and host ABI verification. The source-aware release
audit passes with current source digests. Six compiled host load requests pass
with zero failures and model hydration explicitly skipped; the temporary listener
is stopped. Evidence: `/private/tmp/oxide-string-scan-{release,release-audit,load}.log`.
These results supersede the prior stale release audit and instruction-budget
failure below, not the remaining production gates.

Physical resource acceptance remains false. `.oox` compiler static argument/result/ownership
parity for `invokeAs`, returned-response HTTP dispatch, production listener
migration, files, request-local failure containment and Linux/staging acceptance
remain open. Host static checking is not proof of native compiler static parity.

### Prior Checked Callback Contract Work

`Function.invokeAs(callback, contract, ...arguments)` supplies a typed dynamic
invocation boundary. The contract is an unshadowed global function identifier;
its parameter and return types govern static checking, including ownership.
Its body is not executed. Source and host bytecode execution compare the full
callback signature before running the target. Metadata-free bytecode contracts
are rejected. The native backend emits the equivalent signature guard.

The two-check `harnesses/function-invoke-as.ooxh` suite passes source and bootstrap
execution, and the focused engine test passes type, ownership, signature mismatch
and recovery cases. Compiler regression coverage also checks that a missing
contract cannot scan into the next call. Compiler-emitted bytecode executes in
the host VM and lowers through the current `.oox` native backend; generated C
passes normal and ASan/UBSan execution with the expected four output lines.
All six callback/public-response/application harness checks pass. Fresh
bootstrap-image and release verification are still required.
Returned-response HTTP dispatch is not integrated yet.

The first complete package build exceeded the unchanged 50-million-instruction
limit while compiling the combined `oox-native.oox` entry. Contract validation
now reuses the existing balanced argument scanner instead of duplicating it;
the new static dispatch cases also follow existing common intrinsic cases.
Both focused engine tests remain green after these changes. The package rebuild
still exhausts the same budget, now in `bytecodeDebugSourceLines:path:line:`
after code generation. This revision is not package/release accepted. The build
log is `/private/tmp/oxide-invoke-as-build.log`; no quota was raised and debug
metadata remains enabled. The source-aware release audit correctly
rejects nine stale/missing evidence checks after the source changes; report:
`/private/tmp/oxide-invoke-as-release-audit.log`.

### Direct Returned Response Factories

The `.oox` compiler previously treated `return Response.text(...)` as constructor
syntax when the actual `Response` class was declared. Return dispatch now checks
function/static-call forms before keyword constructors, matching local-expression
dispatch. Provider signature validation and missing-provider rejection remain
unchanged. Focused regression tests execute all six declared provider targets
(file uses a test-only provider); the public response driver exercises the five
implemented factories directly returned from typed functions.

Prior compiler image `build/install/native-returned-factories-2026-10-06` passed
all 20 native bootstrap stages, exact compiler/backend and two-generation
combined-entry regeneration without a Rust launcher. All five source hashes
matched the files at verification (`/private/tmp/oxide-returned-bootstrap.json`).
The callback compiler/backend edits above supersede those source hashes. Initial
C seeds remain explicit bootstrap inputs, not an eliminated dependency.

The attempted shared HTTP returned-response integration exposed a second gate:
dynamic `Function.invoke` has static result `Object`. General Object-to-Response
assignability was not weakened. Integration changes were removed; a checked typed
callback-result boundary must precede native public handler dispatch. Existing
borrowed handlers remain unchanged. File responses, production listener migration,
request-local error containment, physical resource acceptance and Linux/staging
verification remain incomplete.

The initial full engine run passed 411 tests but timed out the lexer child stress
test at its unchanged 180-second deadline. The same test passed alone in 97 seconds;
64 CLI tests, 88 tooling tests, the four targeted HTTP source/bootstrap checks and
the 140-source package build passed. Logs are retained as
`/private/tmp/oxide-returned-{engine,lexer-retry,cli,tooling-final,http-tests,build}.log`.

Final native response verification passes normal and ASan/UBSan variants,
including direct factory returns, 13 invalid status/redirect returns, seven
missing/mismatched provider bindings and object/root retention. All four response
proof hashes match current provider/framer/driver files. Relocated image smoke
passes exact bytecode/C reproduction, installed-command self-build, callback
rooting/rejection/recovery and normal/sanitized execution. Reports:
`/private/tmp/oxide-returned-response.json` and
`/private/tmp/oxide-returned-image-smoke.json`.

Final release verification passes 329 package checks, exact compiler/package
bytecode reproduction, 140-source benchmarks, isolated installed-launcher
execution/self-reproduction and host ABI verification. The source-aware release
audit passes. Six host load requests pass with zero failures and model hydration
explicitly skipped; the temporary listener is stopped. Evidence:
`/private/tmp/oxide-returned-{release,release-audit,load}.log`. These checks do not
prove model hydration, zero-Rust production serving or the remaining production
acceptance gates.

### Prior Native Large-Span Placement

Native string allocation now caches a preferred large free span during the
existing collection/coalescing pass, places bulk allocations at its tail, and
keeps the small-allocation cursor independent. Small splits update the preferred
descriptor; fallback remains bounded. No pointers move and no production quota,
identity contract or verifier deadline changes.

A diagnostic variant that shared the small cursor with the preferred span still
failed self-lowering and was not merged. The independent-cursor variant lowered
the exact previously failing combined entry with byte-identical C output under
the unchanged compiler profile. This isolated placement experiment is not native
image acceptance. Expanded ASan/UBSan allocator/rooting checks, full regressions,
release verification and fresh two-generation bootstrap must verify the final
backend source. Evidence: `/private/tmp/oxide-large-span-variant.err` and
`/private/tmp/oxide-large-span-independent-variant.json`.

Final-source acceptance now passes all 20 native bootstrap stages, exact
compiler/backend and combined-entry reproduction in two generations, with no
Rust launcher invoked. Accepted image:
`build/install/native-large-span-2026-10-06`. All five bootstrap source hashes
matched that accepted revision. Relocated empty-environment execution, installed-command
self-build, native compile/bytecode/lower/run/build, callback argument/object
rooting through 5,000 temporary allocations, deterministic rejection/recovery
and normal/ASan/UBSan checks pass. The enlarged callback C fixture is explicitly
rejected by the default 64 KiB compiler-output bound, then compiled under the
existing compiler profile; its application still executes under defaults.
No output/instruction/arena limit was increased.

Native public Response proof also passes normal and ASan/UBSan variants,
thirteen invalid factory calls, five rejected provider bindings and collector
root retention/reuse. All four provider/framer/driver hashes match current
files. Focused emitted-runtime sanitizer coverage, 412 engine tests, 64 CLI
tests (two engine diagnostics intentionally ignored), all 88 tooling tests and
all 329 package checks pass. Evidence: `/private/tmp/oxide-large-span-contract.log`,
`/private/tmp/oxide-large-span-engine.log`,
`/private/tmp/oxide-large-span-tooling-final.log`,
`/private/tmp/oxide-large-span-bootstrap.json`,
`/private/tmp/oxide-large-span-response.json`, and
`/private/tmp/oxide-large-span-image-smoke-final.json`.

Final beta release and source-digest-aware audit pass for the same revision:
140-source build/typechecking, exact compiler/package artifact reproduction,
benchmarks, isolated installed-launcher execution/self-reproduction and host ABI
reporting. Six fresh compiled-host load requests pass with zero failures and
the temporary listener stopped; model hydration was explicitly skipped, not
verified. Evidence: `/private/tmp/oxide-large-span-release.log`,
`/private/tmp/oxide-large-span-release-audit.log`, and
`/private/tmp/oxide-large-span-load.log`.

This supersedes the failed historical native images below, not the remaining
production requirements. Physical-resource and Linux/staging acceptance,
automatic Response providers, files/streams, returned-response server dispatch
and request-local native error containment remain open. The default production
listener is still Rust-owned; native Runtime.fail still terminates the process.

### Native Bootstrap Budget Recovery

The compiler shares its bounded six-factory map between host-only and declared
Response dispatch, and consolidates the four identical owned-String parameter
signatures through its existing exact-name lookup. Missing providers, wrong
signatures and default host-only targets retain their contracts. Focused tests
check all six targets/signatures, partial-name rejection and reused compiler
state. No production quota or verifier deadline was raised.

The signature-only intermediate revision measured 80,137,330 native instructions
and was not accepted. Its verifier stopped on a C compiler timeout while building
the regenerated compiler, before combined-entry verification; the subsequent
retry/release were stopped before dispatch revision. An interrupted final-source
release/regression run also ended mid-run and is not complete evidence.

The final dispatch diagnostic reproduces the combined-entry artifact exactly at
79,635,721 instructions against the unchanged 80,000,000 limit. This diagnostic
alone is not native acceptance; full final-source bootstrap, release and native
Response/image checks must complete. Evidence:
`/private/tmp/oxide-response-binding-dispatch-contract.log`,
`/private/tmp/oxide-response-binding-compact-bootstrap.err`, and
`/private/tmp/oxide-response-binding-dispatch-native-cost.json`.

Final-source regressions pass 412 engine tests, 64 CLI tests (two engine
diagnostics intentionally ignored), 88 tooling tests and all 329 package checks.
The real native verifier now passes combined-entry compilation at the unchanged
instruction limit, then fails `lower:entry-again.ooxbc` with string-arena
exhaustion. No accepted image was exported; accepted-image Response and relocation
proofs remain outstanding. Diagnostic-only allocation instrumentation reports
`need=2013359 live=2160437 free=14616779 largest=1815917 blocks=29177`: total space
is ample, but no contiguous free span fits the request. This is fragmentation,
not evidence that the 16 MiB arena should be enlarged. Evidence:
`/private/tmp/oxide-response-binding-dispatch-engine-final.log`,
`/private/tmp/oxide-response-binding-dispatch-tooling-final.log`,
`/private/tmp/oxide-response-binding-dispatch-bootstrap-final.err`, and
`/private/tmp/oxide-response-binding-dispatch-arena-profile.json`.

Final beta release verification and release audit pass for this source revision:
140-source build/typechecking, exact compiler/package bytecode reproduction,
benchmarks, isolated installed-launcher execution/self-reproduction and host ABI
reporting. Six fresh compiled-host load requests pass with model hydration
explicitly skipped; the temporary listener is stopped. That load check does not
prove model hydration readiness. Evidence:
`/private/tmp/oxide-response-binding-dispatch-release-final.log`,
`/private/tmp/oxide-response-binding-dispatch-release-audit-final.log`, and
`/private/tmp/oxide-response-binding-dispatch-load.log`. These host-release
results do not accept the native image or complete zero-Rust/production readiness.

### Explicit-Provider Public Factory Binding

Public `Response.text/html/json/status/redirect` calls now lower to their `.oox`
provider functions when a Response class is declared/imported. Source execution,
host bytecode emission and the language compiler agree. Without the class, host
behavior is unchanged; with it, missing factories and mismatched parameter,
borrow or return signatures fail instead of falling back to Rust. The missing
file provider is explicitly rejected. The public Response driver now uses these
spellings, not direct internal function calls.

Automatic provider loading, file/streaming implementation, returned-response
server dispatch and request-local native failure containment remain open. Native
factory failures still exit the process. These bindings alone do not make the
current production listener zero-Rust or accept a language Response object at
the host server boundary. The changed compiler requires fresh native bootstrap
acceptance; historical image results do not prove this compiler revision.

The first release/full-suite attempt exceeded the unchanged 50-million-instruction
combined-entry gate. A diagnostic-only profile measured 50,048,828 instructions;
that expanded diagnostic run is not acceptance. Reusing the existing bounded
function-token lookup and compacting the fixed factory map restores the actual
gate at 49,958,244 instructions (HTTP application: 20,697,628), with no production
quota change (`/private/tmp/oxide-response-binding-cost-profile.log` and
`/private/tmp/oxide-response-binding-budget-gate-final.log`). Focused binding and
signature-rejection tests pass after both changes. The initial native verifier
captured historical bytecode before rebuilding; its mismatch is not accepted
as reproduction evidence. Fresh snapshots and seeds are required for the retry.

The intermediate compact implementation introduced `Json.parse`, which the
native C backend cannot lower. Native verification rejected its error output;
the intermediate release/regression runs were stopped before source revision.
The final compiler uses a bounded cursor mapping and the existing structured
signature serializer instead. Focused binding checks pass and the unchanged
combined-entry gate passes at 49,953,884 instructions; HTTP application remains
20,697,628 (`/private/tmp/oxide-response-binding-contract-native.log` and
`/private/tmp/oxide-response-binding-budget-native.log`). No native Json parser
or Rust fallback was introduced to bypass this constraint.

The final native bootstrap attempt still rejected combined-entry compilation
at the unchanged 80-million-instruction native profile. Diagnostic-only exact
reproduction measured 80,266,249 instructions, then 80,236,478 after removal of
three unused debug fields. Neither result is acceptance. The backend now bounds
object reset/sweep by the highest slot ever allocated, retaining the 1,024-slot
cap, identities, roots and full-range behavior after all slots are used. A new
normal/sanitized native test retains a heap String through low-occupancy String
collection, 3,000 temporary objects and later collection. Final bootstrap and
release gates must verify this revision before accepting its image.

Final-source regression coverage passes 412 engine tests, 64 CLI tests and all
88 tooling tests (two engine diagnostics remain intentionally ignored). The
release run passes 140-source build/typechecking and all 329 package checks.
The unchanged native bootstrap gate still rejects combined-entry compilation:
diagnostic-only exact reproduction measures 80,179,114 instructions against the
80,000,000 limit. No new accepted image was exported. The collector's focused
root-retention/reuse program passes normal and ASan/UBSan builds using current
explicit C seeds; this is not accepted-image public-factory verification.
Evidence: `/private/tmp/oxide-response-binding-engine-gc.log`,
`/private/tmp/oxide-response-binding-tooling-gc.log`,
`/private/tmp/oxide-response-binding-bootstrap-gc.err`,
`/private/tmp/oxide-response-binding-native-cost-gc.json`, and
`/private/tmp/oxide-response-binding-gc-seed-test.json`. Native-image Response
proof, relocation checks and full native acceptance remain outstanding.

The final beta release and source-digest-aware release audit both pass, including
exact compiler/package bytecode reproduction, benchmarks, isolated installed
launcher execution/self-reproduction and host ABI reporting. Six fresh host load
requests pass with zero failures; the temporary listener is stopped. Evidence:
`/private/tmp/oxide-response-binding-release-gc.log`,
`/private/tmp/oxide-response-binding-release-audit-gc.log`, and
`/private/tmp/oxide-response-binding-load-gc.log`. These beta host results do not
override the failed native bootstrap budget gate or prove a zero-Rust server.

### Response Factory Failure Semantics

The language-owned status and redirect factories now call `Runtime.fail` on
invalid input instead of returning invalid Response values. Valid metadata and
wire output are preserved. Low-level constructors, cookie snapshots and framers
retain their explicit diagnostic contracts. Source and bytecode tests cover six
invalid statuses (including signed integer extremes) and seven invalid redirects,
requiring the host diagnostic and no output from subsequent code. The native
verifier runs the same thirteen failures in normal and ASan/UBSan executables,
requiring exit 1, byte-exact stderr and empty stdout.

This closes the factory-body failure mismatch, not public `Response.*` binding,
automatic provider loading or production listener migration. Native failure is
still process-fatal; request-local containment is a separate required gate.
The compiler/backend image is unchanged by these provider edits.

Focused source/VM tests and the complete regression suite pass: 411 engine tests,
64 CLI tests and two intentionally ignored diagnostics, with unchanged limits
and four test threads. Tooling passes all 88 tests. Final native normal/sanitized
proofs match all four current provider/framer/driver source hashes. Six fresh
compiled-host load requests pass with zero failures; the temporary host is
stopped (`/private/tmp/oxide-response-failure-engine.log`,
`/private/tmp/oxide-response-failure-tooling.log`,
`/private/tmp/oxide-response-failure-native-final.json`, and
`/private/tmp/oxide-response-failure-load-final.log`).

Final release verification passes 140-source build/typechecking, all 329 package
checks, exact compiler/package bytecode reproduction, benchmarks and isolated
installed-launcher execution/self-reproduction/host ABI reporting. Release audit
passes with matching current-source digests and load/security evidence
(`/private/tmp/oxide-response-failure-release-final.log` and
`/private/tmp/oxide-response-failure-release-audit.log`). The first attempt stopped
at canonical formatting; only the provider needed formatting, after which native
proof and load evidence were refreshed. No gate was bypassed. ONNX readiness
passed this run; the prior observed probe crash remains a stability concern.

### Language-Owned Runtime Failure Contract

`Runtime.fail(String)` now has compiler validation/emission, source/bytecode
error-channel support, a language-owned ScalarVm implementation and native
length-delimited diagnostic/exit support. Nonempty UTF-8/NUL messages retain
their bytes; empty diagnostics become `runtime failure`. It cannot return to
unreachable code. This is the missing failure primitive needed to bind Response
factory bodies without changing public construction failures into error-bearing
values. See `docs/runtime-fail.md` for scope and verification commands.

Native failure is process-fatal; it does not establish request-local handler
error containment or parity with the host server's caught-error responses.
Response static factory binding, automatic provider loading, files/streams and
production returned-response/listener migration remain open. The previous native
image is historical after this compiler/backend change. Fresh image
`build/install/native-runtime-fail-2026-10-05` passes all 20 native bootstrap
stages, including exact two-generation compiler/backend/combined entry
regeneration and nested execution without a Rust launcher. All five source hashes
match the final worktree (`/private/tmp/oxide-runtime-fail-bootstrap.json`).
Physical-resource acceptance and Linux/staging gates remain incomplete.

Full regressions pass 410 engine and 64 CLI tests, with two intentionally ignored
diagnostics and unchanged runtime limits (four test threads). Tooling passes all
88 tests. All 140 package sources build/typecheck. Native failure verification
passes five byte-exact diagnostic cases and four rejected-call cases in normal
and ASan/UBSan execution; relocated native image checks and the Response provider
normal/sanitized proof also pass on the fresh image
(`/private/tmp/oxide-runtime-fail-engine.log`,
`/private/tmp/oxide-runtime-fail-native.json`,
`/private/tmp/oxide-runtime-fail-image-smoke.json`, and
`/private/tmp/oxide-runtime-fail-response-native.json`).

The initial release run failed the existing ONNX image-model readiness probe
with a C++ recursive-mutex crash. Its unchanged direct retry passed; the full
release gate was rerun rather than bypassed. This observed readiness instability
remains a production-hardening concern (`/private/tmp/oxide-runtime-fail-release.log`
and `/private/tmp/oxide-runtime-fail-onnx-retry.log`). Fresh compiled-host load
passes six requests with zero failures and the temporary listener is stopped
(`/private/tmp/oxide-runtime-fail-load.log`).

The full release retry passes all 329 package checks, exact compiler/package
bytecode reproduction, 140-source benchmarks and isolated install launcher
execution, self-reproduction and host ABI verification. The final release audit
passes with matching package/source digests, zero load failures and zero failing
security checks (`/private/tmp/oxide-runtime-fail-release-retry.log` and
`/private/tmp/oxide-runtime-fail-release-audit.log`). These packaging gates do
not close the native production boundary or the observed ONNX stability concern.

### Language-Owned Response Factory Bodies

The public Response provider now contains language-owned implementations for
text, HTML, JSON, status and redirect construction. These internal function
targets preserve status/content-type/body semantics, including unparsed JSON,
and implement the host's local absolute redirect policy with 303/empty content.
The package driver executes their bodies and frames a valid redirect; invalid
redirects produce no wire output. Source/VM differential tests compare 135
redirect targets with the host helper, including all ASCII characters, and
cover status boundaries and signed integer extremes.

This advances the implementation side of factory migration, not its compiler
binding: `Response.text(...)` and the other existing public spellings still
resolve to hardcoded host behavior. Internal error-bearing values must also be
translated to public error behavior when bound. Automatic provider loading,
files/streaming, returned-response dispatch and production listener migration
remain open. Do not count these bodies as completed static-factory migration.

Verification for these bodies passes 409 engine tests and 64 CLI tests, with
two intentionally ignored diagnostics, four test threads and unchanged limits
(`/private/tmp/oxide-response-factory-engine.log`). Tooling passes all 88 tests.
Native normal and ASan/UBSan execution uses the unchanged accepted compiler
image; all four provider/framer/driver hashes match the final sources
(`/private/tmp/oxide-response-factory-native.json`). Fresh compiled-host load
passes six requests with zero failures, and the temporary listener is stopped
(`/private/tmp/oxide-response-factory-load.log`).
The final release passes all 138-source builds, 325 package checks, exact
compiler/package reproduction, benchmarks and isolated install
execution/self-reproduction/host ABI reporting. Release audit passes with
matching current-source digests (`/private/tmp/oxide-response-factory-release.log`
and `/private/tmp/oxide-response-factory-release-audit.log`). The failed initial
differential test encoded controls using unsupported JSON string escapes;
the final test uses language codepoint construction and passes without excluding
any target or changing runtime limits.

### Language-Owned Public Response Value

`runtime/http-public-response.oox` now supplies an explicitly imported `Response`
class with status, text body, content type, Location and cookie state. Snapshots
copy string fields; `withCookie:value:` preserves its receiver and matches host
cookie policy and outermost-first order. Fresh bounded framers validate all
headers and propagate failures without partial wire output. Source/VM differential
tests cover every ASCII cookie character, empty/Unicode rejection, integer
extremes and 422 HEAD framing. Native normal and ASan/UBSan execution passes
without a Rust launcher using the unchanged accepted compiler image.

See `docs/http-public-response.md` for the explicit intermediate contract.
Public factory syntax/automatic provider binding, public redirect binding, files/streams,
returned-response dispatch and the production listener remain unmigrated.
The class alone does not complete public Response migration or zero-Rust.

Verification evidence:

- Full regressions pass 408 engine tests and 64 CLI tests, with two intentionally
  ignored diagnostics, using four test threads and unchanged runtime budgets
  (`/private/tmp/oxide-public-response-engine.log`). Tooling passes all 88 tests
  (`/private/tmp/oxide-public-response-tooling.log`).
- The explicit Response driver passes native normal and ASan/UBSan execution;
  all four reported source hashes match the final worktree. Compiler image
  `build/install/native-shared-signature-2026-10-05` is unchanged
  (`/private/tmp/oxide-public-response-native.json`).
- All 138 sources typecheck. Fresh compiled-host load passes six requests with
  zero failures, and the temporary listener is stopped
  (`/private/tmp/oxide-public-response-load.log`).
- The complete release run passes all 325 package checks, 138-source build and
  benchmarks, exact compiler/package bytecode reproduction, and isolated install
  execution/self-reproduction/host ABI reporting. Final release audit passes
  with current source digests (`/private/tmp/oxide-public-response-release.log`
  and `/private/tmp/oxide-public-response-release-audit.log`). Initial provider
  and driver ownership errors were corrected before this final run; no limits
  were increased and ownership verification was not bypassed.

### Public Response Status Encoding Prerequisite

The native language-owned response framer previously accepted only nine status
codes. It now accepts the same 100-through-599 range as the public
`Response.status` factory, including 303 redirects and 422 application errors.
Known statuses have descriptive phrases; other valid codes use an empty reason
phrase while preserving the required separating space. This is permitted by
[RFC 9112 section 4](https://www.rfc-editor.org/rfc/rfc9112.html#section-4).
Existing supported-status output remains unchanged.

1xx, 204, 205, and 304 reject nonempty content, including on HEAD, with sticky
diagnostics and no partial encoded response. Content-Length is omitted for 1xx,
204, and 304; empty 205 uses Content-Length: 0. HEAD still reports the byte length
of an ordinary response while omitting content. See
[RFC 9112 section 6.3](https://www.rfc-editor.org/rfc/rfc9112.html#section-6.3) and
[RFC 9110 section 15.3.6](https://www.rfc-editor.org/rfc/rfc9110.html#section-15.3.6).
The framer cannot supply the selected-representation length for a 304, so it
does not fabricate that optional header. Encoding informational responses alone
does not implement an interim/final exchange or protocol upgrade.

The response oracle checks all 500 accepted codes with bounded loop-generated
input, descriptive/empty reason phrases, HEAD, bodyless failures, UTF-8/NUL byte
lengths, and existing transactional header/budget failures. The focused source/VM
test also rejects the signed 64-bit extremes without arithmetic overflow.
The package fixture includes redirect Location, 422 HEAD, 304, and sticky 205
rejection. Factory binding, the actual language-owned Response representation,
returned-response dispatch, and production listener migration remain open.

Verification for this prerequisite:

- The focused source/VM status test passes. The engine run passed 406 tests but
  timed out in the existing nested lexer stress test at its 180-second deadline
  during concurrent verification. An isolated retry passed in 97.71 seconds
  with unchanged limits: all 407 non-ignored engine tests have passed across
  these runs, but the initial full run was not green. Two diagnostics remain
  intentionally ignored. CLI regression tests pass all 64 cases
  (`/private/tmp/oxide-response-status-engine.log`,
  `/private/tmp/oxide-response-status-lexer-retry.log`, and
  `/private/tmp/oxide-response-status-cli.log`).
- Tooling tests pass all 88 cases. Fresh native HTTP framing passes the full
  500-code corpus, 56 known-status/HEAD cases, nine bodyless rejection cases,
  and ASan/UBSan checks. Native TCP passes routing, legacy-form wire cases,
  and normal/sanitized lifecycle checks. All seven framing source hashes and
  17 TCP source hashes match the worktree
  (`/private/tmp/oxide-response-status-native-framing.json` and
  `/private/tmp/oxide-response-status-tcp.json`).
- All 136 package sources typecheck/build and all 323 package checks pass;
  compiler and package bytecode reproduce exactly. Compiled-host load passes
  six requests with zero failures; the temporary host is stopped
  (`/private/tmp/oxide-response-status-release.log` and
  `/private/tmp/oxide-response-status-load.log`).
- Release verification finishes successfully, including 136-source benchmarks,
  isolated installed-launcher execution, self-reproduction and host ABI reporting.
  Release audit passes with matching package source digests
  (`/private/tmp/oxide-response-status-release-audit.log`). These package gates
  do not establish zero-Rust or production readiness.

### Language-Owned Public Request

`runtime/http-public-request.oox` implements the actual `Request` class and its
public String-returning selectors: `method`, `path`, `body`, `header:`, `cookie:`,
`query:`, `param:`, and `form:`. Its constructor takes a request-framing snapshot
and the router's flat String-valued, percent-encoded parameter map. It preserves
the full target including query, raw-body lossy UTF-8 normalization before form
decoding, comma-combined duplicate headers, first-match cookies/query/form fields,
missing-field empty strings, and percent-decoded parameters. Cookie part trimming
uses the existing Unicode-whitespace primitive.

The request/body adapter adds bounded `HttpBodyOctets.appendUtf8:` implemented in
the language. Source/VM differential tests compare the provider with the current
host helpers, including malformed percent escapes, literal/escaped UTF-8 mixtures,
raw invalid UTF-8 bodies, NUL, and Unicode encoding boundaries. The package
driver exercises both owned and borrowed `Request` function parameters.

`node scripts/native-public-request-smoke.mjs <native-image>` snapshots and hashes
the provider/import graph, compiles it using the unchanged compiler profile,
and verifies exact harness output in normal and ASan/UBSan executables. It passes
with `build/install/native-shared-signature-2026-10-05`
(`/private/tmp/oxide-language-request-native.json`). No Rust launcher is invoked
by that proof. The compiler image itself is unchanged.

**Migration remains incomplete:** the provider must currently be explicitly
imported and constructed; the default production listener still constructs the
Rust `RequestValue`. The unmodified public API fixture therefore remains a
failing default-provider native gate. `Response` factory binding, returned-response
dispatch, `Api` registration/listening, files/streaming and the remaining platform,
resource, AI/job and package gates are not completed by this class implementation.
Prior HTTP native reports containing the old request-framing source hash are
historical until rerun against this added UTF-8 method.

Final verification for this milestone:

- 406 engine tests and 64 CLI tests passed; two diagnostics remain intentionally
  ignored (`/private/tmp/oxide-language-request-engine.log`).
- All 136 sources typecheck/build; all 323 package checks pass. Compiler/package
  bytecode reproduces exactly, benchmarks complete, and isolated installation
  verifies launcher execution, self-reproduction, and host ABI reporting
  (`/private/tmp/oxide-language-request-release.log`).
- Native HTTP framing and native TCP checks were rerun against the new framing
  source. TCP passes 69 routing cases, 23 legacy-form wire cases and 276-request
  normal/sanitized lifecycle sequences, including shutdown/drain/rebinding
  (`/private/tmp/oxide-language-request-framing.json` and
  `/private/tmp/oxide-language-request-tcp.json`). All 17 TCP source hashes and
  all 11 Request smoke source hashes match the final worktree.
- Compiled-host load passes six requests with zero failures; the temporary host
  is stopped, and release audit passes
  (`/private/tmp/oxide-language-request-load.log` and
  `/private/tmp/oxide-language-request-release-audit.log`).
- The default public API probe still exits 1 with unsupported Request signature
  lowering (`/private/tmp/oxide-language-request-default-api-probe.json`).

These results do not constitute physical-resource or Linux/staging acceptance,
or production-provider migration. No compiler/resource quota was increased.

### Public HTTP API Migration Contract

`fixtures/runtime-conformance-http-api.oox` now records the production-facing
`Api`, `Request`, and `Response` surface, rather than the separate native
`HttpApplication` callback interface. The focused engine test
`public_http_api_contract_matches_source_and_bytecode` verifies eight registered
routes, zero-argument and single-request handlers, case-insensitive header lookup,
cookies, first-match query/form decoding, malformed percent escapes, lossy UTF-8,
response status/content types, redirects, and secure response cookies against
literal expectations in both host runtimes. Invalid status and cookie argument
types must be rejected. The package harness also checks source/VM conformance.

This exposed a host typechecker mismatch: `Response.withCookie:value:` was
implemented by both runtimes and their compiler signature table, but absent from
the ordinary typechecker's parameter and result tables. Those tables now agree.

The accepted native image's direct compilation probe still exits with status 1:
`native-c: unsupported function signature type: Request`
(`/private/tmp/oxide-public-http-native.err`). This is an unresolved migration
gate, not a successful native API check. Native handlers currently take borrowed
request/response objects and return Unit; production handlers return Response
and accept zero or one Request. Factory binding, request/response representation,
and returned-response dispatch must migrate without changing existing site code.
File responses, streaming, and live production listener integration remain
additional gates; this fixture alone does not cover or complete them.

Repeat the lowering gate with
`node scripts/native-public-http-api-probe.mjs <native-image>`.
It verifies image integrity, snapshots and hashes the fixture, invokes the native
launcher with an empty environment, and emits a JSON report. Failed lowering,
timeouts, signals, diagnostics, or empty output give a nonzero exit status.
Even successful lowering leaves execution and production-listener acceptance
explicitly unverified. The current report is
`/private/tmp/oxide-public-http-native-probe.json`.

Verification after rebuilding the release host CLI:

- Engine/CLI regressions: 405 engine tests and 64 CLI tests passed; two diagnostic
  tests remain intentionally ignored (`/private/tmp/oxide-public-http-engine.log`).
- Package release: 134 sources, four models, 321 passing checks, exact compiler
  and package bytecode reproduction, benchmarks, and isolated-install launcher
  execution/self-reproduction/host ABI verification passed
  (`/private/tmp/oxide-public-http-release-fixed.log`).
- Compiled host load check: six requests, zero failures; temporary listener
  stopped (`/private/tmp/oxide-public-http-load.log`).
- Release audit passed (`/private/tmp/oxide-public-http-release-audit.log`).

The initial release attempt used the stale prebuilt host executable and rejected
the cookie selector; rebuilding with `cargo build --locked --release` resolved
that verification failure. These are host/package results, not evidence that
native Request/Response/Api providers or remaining production gates are complete.

### Shared Function Lookup: Native Bootstrap Budget Gate Cleared

Function-token and both legacy parameter lookups now share the signature-tail
cache instead of rescanning the same source independently. Their existing
parsers, first-match behavior, missing results and snapshot invalidation remain
unchanged. The uncached scanner checks cursor exhaustion directly. Focused tests
compare all five lookup selectors with the reference scanner and compare old/new
cursor continuation. The 3,000-token cold scan drops from 63,051 to 54,050
instructions; a warm shared tail lookup takes 44
(`/private/tmp/oxide-shared-signature-tests.log`). No quota was increased.

The initial exhaustion-only change passed host tests but still failed native
combined compilation. Its diagnostic cost was 80,057,244 charged instructions.
Sharing the duplicate searches reduces that diagnostic cost to 79,236,587 with
exact output (`/private/tmp/oxide-shared-signature-native-cost.json`). Unlike that
diagnostic measurement, the fresh native verifier passes all 20 stages at the
unchanged production profiles, including exact two-generation regeneration and
nested source execution (`/private/tmp/oxide-shared-signature-native-bootstrap.json`).
It invokes no Rust launcher and exports
`build/install/native-shared-signature-2026-10-05`.

The exported image passes relocated, empty-environment commands, exact artifact
and C reproduction, isolated self-build, field/self-selector checks and
function-value/callback sanitizer regressions
(`/private/tmp/oxide-shared-signature-image-smoke.json`). All 133 sources build,
all 88 tooling tests pass, and the full suite passes 404 engine and 64 CLI tests
with two ignored diagnostics (`/private/tmp/oxide-shared-signature-engine-suite.log`).
Release passes 320 package checks, exact compiler/package reproduction,
benchmarks and isolated installed execution, self-reproduction and host ABI
checks (`/private/tmp/oxide-shared-signature-release.log`). Current-release load
passes six requests with zero failures, and release audit passes
(`/private/tmp/oxide-shared-signature-{load,release-audit}.log`). The temporary
port-3000 listener is stopped.

Fresh-image HTTP verification passes 547 compatibility cases (264 raw-body
normalization cases), 278 strict-form cases and all six HTTP corpora under
ASan/UBSan. TCP passes 69 routing cases, 23 compatibility wire cases, admission
checks and 276-request default/service sequences, including shutdown drain and
listener rebinding. Reports are
`/private/tmp/oxide-shared-signature-{legacy-url,strict-form,framing,tcp}.json`.
All 17 reported HTTP source hashes and compiler/backend/entry snapshots match
the current worktree. These native runs invoke no Rust launcher.

Physical-resource acceptance and Linux or authenticated staging evidence are
not established. Initial C seeds and the installed host CLI remain explicit
bootstrap dependencies. Rust-owned Request,
production Api/Response, AI/job providers and package execution migration remain
open; this is not production or zero-Rust readiness.

### Signature Lookup Cache: Package Budget Gate Cleared

Parameter-name and parameter-type lookup now share a language-owned signature
tail cache keyed by function name and the exact source snapshot. Source changes
and compilation reset invalidate it. Missing declarations are cached too;
first duplicate declarations retain precedence and line-breaking query keys use
the original scanner. Signature parsing and diagnostics are unchanged.

Focused parity covers truncated, parenthesized and bare signatures, mutable
references, duplicate declarations, misses, changed sources, CRLF, NUL, Unicode
and compilation reset. A warm 3,000-token lookup takes 44 instructions versus
63,051 for the scan (`/private/tmp/oxide-parameter-tail-reset-test.log`).

The full 133-source package build passes
(`/private/tmp/oxide-parameter-tail-build.log`). The fresh self-hosted regression
now checks both the combined entrypoint (49,901,898 instructions) and the full
HTTP application (21,843,638 instructions), independently under the unchanged
50-million limit (`/private/tmp/oxide-parameter-tail-both-bootstrap-gates.log`).
All 88 script unit tests pass (`/private/tmp/oxide-parameter-tail-script-tests.log`).
The full engine/CLI suite passes 403 engine tests and 64 CLI tests, with two
ignored diagnostics (`/private/tmp/oxide-parameter-tail-engine-suite.log`).
Release verification passes 320 package checks, exact compiler/package artifact
reproduction, benchmarks and isolated installed-launcher execution,
self-reproduction and host ABI checks (`/private/tmp/oxide-parameter-tail-release.log`).
The fresh compiled-host load check passes six requests with zero failures;
release audit passes after that refresh
(`/private/tmp/oxide-parameter-tail-{load,release-audit}.log`). The temporary
port-3000 listener is stopped. These host-release gates do not establish native
compiler-image, production or zero-Rust readiness.

Native bootstrap verification does **not** pass for this compiler state. After
refreshing both C seeds, it rejects combined-entry compilation at the unchanged
80-million-instruction compiler profile
(`/private/tmp/oxide-parameter-tail-native-bootstrap.err`). A separate diagnostic
binary reproduces the exact artifact at 80,047,811 charged instructions
(`/private/tmp/oxide-parameter-tail-native-combined-cost.json`). Its expanded
diagnostic budget is not acceptance and no fresh image was exported. The next
native target is removing redundant lookup-loop work; production quotas remain
unchanged. Earlier native image reports do not verify this compiler revision.

### Fresh Combined Bootstrap Budget Gate Restored

Profiling the freshly self-hosted combined entrypoint measured 50,005,508
instructions, including 2,506,815 in imported `main` stripping. Moving its
skip bookkeeping into the `fn` branch preserves nested declarations and avoids
that work on ordinary tokens. No production quota changed.

The fresh combined-entry regression now passes at **49,787,619 instructions**
(`/private/tmp/oxide-library-main-combined-gate.log`). A direct old/new scan test
passes 72 token comparisons including CRLF, truncated declarations, multiple
top-level mains and nested mains. Its 3,000-token fixture drops from 105,200 to
96,195 instructions (`/private/tmp/oxide-library-main-parity-cost.log`). Existing
normalization and arity-memo tests also pass.

The full package still exceeds the 50-million-instruction cap on the expanded
HTTP application (`/private/tmp/oxide-library-main-package-build.log`). Release
audit rejects eight stale-evidence checks
(`/private/tmp/oxide-library-main-release-audit.log`). Full release/install and
fresh native-image bootstrap acceptance have not been rerun successfully.
The next compiler target is the actual HTTP application, not another quota or
fixture change. The production-readiness and zero-Rust goal remains incomplete.

The existing ignored diagnostic profiler now accepts `OOX_COMPILER_PROFILE_INPUT`
to profile the real failing fixture. With that input it completes at 50,300,437
instructions (`/private/tmp/oxide-library-main-application-profile.log`). Parameter
name/type scans each account for 9,869,596 exclusive instructions, and their
`hasNextLookupToken` helper accounts for another 11,500,695. Reducing those
repeated scans is the next measured target. The diagnostic's expanded budget is
not production acceptance; package and release limits remain unchanged.

### Compiler Arity Lookup: Budget Gate Still Open

The language compiler now memoizes exact and transient arity lookups separately,
including misses. Each memo is checked against its bucket's current contents;
bucket mutation, transient precedence and compilation reset retain their prior
semantics. A first-record fast path avoids memo overhead for singleton buckets.
The original cursor scan remains the reference and fallback for line-breaking
keys. No compiler or runtime quota was increased.

Focused bootstrap-VM parity covers empty and unterminated records, duplicate
selectors, CRLF, embedded NUL and Unicode. A warm lookup at the end of a
300-record bucket uses 189 instructions versus 5,707 for the reference scan
(`/private/tmp/oxide-arity-first-record-test.log`). This measurement establishes
a local improvement, not whole-program compilation acceptance.

The fresh package build passes the combined native entrypoint but still exceeds
50,000,000 instructions while compiling `runtime/http-application-driver.oox`
(`/private/tmp/oxide-arity-first-record-build.log`). Release audit still rejects
eight stale-evidence checks (`/private/tmp/oxide-arity-first-record-release-audit.log`).
Full release/install and native bootstrap verification must be rerun after a
successful package build. The release and zero-Rust gates remain open.

The compiler-filtered engine regression run finishes with 116 passes, one failure
and two ignored diagnostics (`/private/tmp/oxide-arity-compiler-regressions.log`).
The failure is `compiler_combined_entry_compiles_within_package_instruction_budget`:
its freshly self-hosted compiler exceeds the same cap during debug-line mapping.
Thus the package build's combined-entry result does not establish acceptance of
that stricter bootstrap path. Both compilation gates still need work.

### Native Request Form Compatibility: Release Gate Open

`HttpApplicationRequest` now owns the legacy-shaped `form:` String selector,
alongside unchanged strict `form:bytes:`. `formValue:bytes:` exposes explicit
byte admission and zero/one presence counts. Missing fields and admission errors
collapse to an empty String only in the legacy-shaped wrapper. Compatibility
lookup ignores media metadata and keeps the first duplicate.

Inspection of Rust `read_http_request` exposed an important boundary: raw body
UTF-8 is normalized before percent decoding. `HttpLegacyUrlCodec.requestField:name:`
now reproduces that order with a detached `HttpBodyOctets.lossySnapshot`. A raw
C3 byte followed by `%A9` gives two replacements, not an accented character.
Scratch storage is bounded by three times the checked raw count, and original
body records remain unchanged. `lossyUtf8` now reuses normalization plus strict
decoding instead of duplicating its UTF-8 classifier; storage diagnostics retain
their offsets. All existing runtime/compiler quotas are unchanged.

Focused source/VM request and strict/legacy harnesses pass (six checks); the Rust
differential tests pass 264 raw-body cases and the previous URL/form corpus.
All 133 package sources typecheck and all 88 script unit tests pass. Objective
Oxide formatting and diff checks pass. The full engine/CLI suites were not rerun.
The full application source/bootstrap-VM harness also passes two checks in
`/private/tmp/oxide-request-form-application-gate.log`. Those VM tests use
host-generated bytecode; they are not proof that the persisted `.oox` compiler
can emit the same large import surface under its package-build instruction cap.

Final native evidence passes all 547 compatibility cases (including 264 raw-body
normalization cases), 278 strict-form cases, both admission harnesses and all six
HTTP regression corpora normally and under ASan/UBSan. The expanded TCP corpus
passes 23 compatibility cases, 69 routing cases and 276-request default/service
sequences, including sanitizer runs, signal drain and listener rebinding.
No Rust launcher is used for those native checks; no temporary port-3000 listener
remains. Accepted current-source reports are
`/private/tmp/oxide-request-form-corpus-accepted.json`,
`/private/tmp/oxide-request-form-tcp-shared.json`,
`/private/tmp/oxide-request-form-strict-shared.json` and
`/private/tmp/oxide-request-form-framing-shared.json`. Focused source/VM and Rust
parity logs are `/private/tmp/oxide-request-form-harness-shared.log` and
`/private/tmp/oxide-request-form-{rust-parity-final,url-parity-final}.log`.

Release is **not accepted** for this state. The initial overlapping attempt
passed 320 checks but rejected stale body-framing artifacts after the boundary
fix (`/private/tmp/oxide-request-form-release.log`). A fresh attempt then failed
at package build because the expanded `runtime/http-application-driver.oox`
exceeds the unchanged 50,000,000-instruction bootstrap compiler budget
(`/private/tmp/oxide-request-form-release-final.log`). Consolidating UTF-8 code
preserved parity but did not eliminate that build failure
(`/private/tmp/oxide-request-form-shared-build.log`).
Direct final-source `vm-artifact runtime/http-application-driver.oox` reproduces
the same 50-million-instruction failure during message-arity validation in
`/private/tmp/oxide-request-form-artifact-gate.log`. This is the persisted
language compiler path used by package build, not the host-generated VM harness.
The fresh release audit rejects old 132-source release/install/benchmark/load
evidence with eight failures
(`/private/tmp/oxide-request-form-release-audit.log`); none is current acceptance.
Next is profiling and reducing compiler work for this real expanded import
surface, then rebuilding/reverifying the full release without raising quotas or
removing its fixture. The actual Rust-owned `Request` type, production
`Api`/`Response`, package execution and AI/job provider migration remain open.

### Legacy URL Compatibility Core

The separate language-owned `HttpLegacyUrlCodec` now implements bytewise
percent decoding, literal malformed escapes, plus-to-space conversion, lossy
UTF-8 by maximal invalid subpart, and first-match form lookup. Encoded byte
budgets and storage diagnostics are checked before lookup; zero and minimum
integer budget cases are explicit. Strict native forms retain their existing
media/charset, escape, UTF-8 and duplicate rejection policies. Both codecs share
the small hex primitive in `runtime/http-url-encoding.oox`.

The focused engine differential test compares source and bootstrap VM results
directly with the existing Rust `url_decode` and `form_value` helpers. Native
verification passes 283 compatibility cases and 278 strict-form regression cases
in bounded batches, normally and under ASan/UBSan, with unchanged runtime quotas.
Both packaged admission harnesses pass in source/VM and natively. All 132 package
sources typecheck, all 87 script unit tests pass, and all six native HTTP corpora
pass normally and under sanitizers. The framing verifier now admits supported
version-3 images as well as version 2; an earlier attempt rejected version 3
before compiling, rather than finding a runtime failure.

Reports are `/private/tmp/oxide-legacy-url-native-final.json`,
`/private/tmp/oxide-legacy-url-strict-native.json`,
`/private/tmp/oxide-legacy-url-framing-final.json`, and
`/private/tmp/oxide-legacy-url-{harness-final,scripts-final,typecheck-final}.log`.
The native compiler image is `build/install/native-http-form-2026-10-05`.
Fresh TCP regression evidence in `/private/tmp/oxide-legacy-url-tcp.json`
passes 184-request default/service sequences, sanitizer checks, shutdown drain
and listener rebinding. The compiled-host load check passes six requests with
zero failures; its temporary listener is stopped and port 3000 is clear.
`/private/tmp/oxide-legacy-url-load.log` is the current load evidence.
Fresh release verification passes all 318 package checks, exact compiler and
package-bytecode reproduction, and isolated installed-launcher execution,
self-reproduction and host ABI verification. Its benchmark covers 132 sources
and 955,095 bytes. The log is `/private/tmp/oxide-legacy-url-release.log`.
The refreshed audit in `/private/tmp/oxide-legacy-url-release-audit.log` passes
with zero failures. Objective Oxide formatting and diff checks pass.
See [the compatibility contract](http-form.md#migration-boundary).
This core is not yet wired into native request handlers or the old
Rust-backed `Request.form:` surface. Existing `Api`, package execution,
AI/job providers, physical/Linux and production deployment gates remain open.
The full engine/CLI suites were not rerun. Workspace-wide Rust formatting has
existing unrelated differences; no broad formatting rewrite was applied.
Production readiness and the actual zero-Rust end state remain unproven.

### Native Form Decoding

`runtime/http-form.oox` and native request selector `form:bytes:` now own bounded
form-body decoding, with explicit media/charset admission, encoded-byte and pair
limits, strict percent/UTF-8 handling, duplicate-aware lookup and atomic failure.
Alternating raw name/value token entries preserve NUL and newline data without
serialization ambiguity or unsupported native `Json.parse`. Missing fields and
present empty fields are distinct. The contract and remaining legacy compatibility
decision are documented in [native HTTP forms](http-form.md).

The focused source/bootstrap-VM harness passes and all 129 package sources
typecheck. All 87 script tests and 20 fresh exact native bootstrap stages pass.
The 278-case native corpus covers every single percent-encoded octet, Unicode,
controls, malformed/incomplete decoding and repeated lookup under ASan/UBSan.
An initial monolithic corpus hit the unchanged compiler instruction ceiling;
nine bounded compilation batches retain all cases without raising quotas.
An early native attempt exposed unsupported `Json.parse`; that dependency was
removed instead of adding a Rust fallback. An overlapping release attempt passed
316 checks but rejected stale artifacts after the source fix; its failed log is
retained separately as `/private/tmp/oxide-http-form-release.log`.

This is the explicit strict native request contract, not migration of Rust-backed
`Request.form:` semantics: the latter still returns the first duplicate, treats
malformed percent escapes literally and uses lossy UTF-8. Existing `Api`, AI/job,
package launcher, physical/Linux and production-provider gates remain open.

Accepted evidence uses image `build/install/native-http-form-2026-10-05`.
`/private/tmp/oxide-http-form-corpus-accepted.json` also verifies the packaged
profile harness natively; the form source hash is
`3bbc991d7cda3f186a793de224dc8c1fdc783ca4946250cdd18749cc9a85b734`.
`/private/tmp/oxide-http-form-tcp-accepted.json` passes nine form wire cases,
including raw UTF-8, and 184-request sequences in default/service profiles,
normally and under ASan/UBSan. Final release passes all 316 package checks,
exact compiler/package-bytecode reproduction, isolated installed-launcher
execution/self-reproduction and host ABI verification. The benchmark covers
129 sources and 943,345 bytes. Final logs are
`/private/tmp/oxide-http-form-release-final.log` and
`/private/tmp/oxide-http-form-audit-final.log`; the audit has zero failures.
Fresh compiled-host load completes six requests with no failures; its temporary
listener is stopped and port 3000 is clear. Formatting and diff checks pass.
The full engine/CLI suites were not rerun for these library/fixture changes;
focused source/VM harnesses, native corpus/TCP checks and package/release suites
are the current-turn evidence. Full production readiness remains unproven.

### Native Source Serve Entrypoint

Version-3 native compiler images expose `serve`, which runs checked native
source-to-bytecode and bytecode-to-C stages, links a private executable and
selects the service profile for that executable only. A separate application
grant boundary requires exactly one listener and rejects profile overrides.
Compiler grants never leak into application grants. Launcher interruption sends
SIGTERM to the child, waits for exit, removes scratch, and returns 130/143 for
incoming SIGINT/SIGTERM. Normalizing cancellation avoids a POSIX background
child's inherited ignored SIGINT before native signal-handler installation.
Version-1/2 image validation remains supported without advertising `serve`.

The packaged `runtime/native-server.oox` uses `HttpServer`, callable routes,
bounded framing and explicit listener admission. This native source-serving
contract is separate from the manifest's existing Rust-owned `Api` application;
there is no Rust fallback, automatic package/import discovery or AI/job provider
migration. See [the command and explicit-grant recipe](native-c-backend.md#native-serve-command).

Image `build/install/native-serve-2026-10-05` passes all 20 exact native bootstrap
stages and relocated image command/self-build checks. All 87 script tests pass,
including compiler/application grant separation, listener preflight, service
profile selection, signal normalization, application reaping and scratch removal.
All 127 package sources typecheck. The existing compiled host's six-request
regression passes with zero failures, and the temporary listener is stopped.
Reports are `/private/tmp/oxide-native-serve-{bootstrap,image}.json`,
`/private/tmp/oxide-native-serve-scripts-final.log` and
`/private/tmp/oxide-native-serve-load.log`. Full production readiness, Linux,
physical acceptance and the remaining Rust-owned provider migration are open.

Final relocated TCP verification checks exact root/JSON health/HEAD/404 responses
through native `serve`, incoming launcher SIGINT/SIGTERM shutdown and listener
rebinding. Non-server and legacy `Api` applications fail closed without executing
their main or opening a listener; no Rust fallback is used. Existing bounded
148-request lifecycle, direct-service drain and sanitizer regressions pass.
Evidence is `/private/tmp/oxide-native-serve-tcp-final.json`; its packaged server
source hash is `8deffcda9da4fd1045638156c78d175ba5532f4d345d78d03ee2d83b9e488f28`.
Release passes all 314 package checks, exact artifact reproduction, isolated
installed-launcher execution/self-reproduction and host ABI verification. The
benchmark covers 127 sources and 932,472 bytes. Final release/audit logs are
`/private/tmp/oxide-native-serve-release.log` and
`/private/tmp/oxide-native-serve-audit-final.log`; the audit has zero failures.
Formatting and diff checks pass. Full engine/CLI suites were not rerun for these
launcher, image, example and verifier changes; package and native image/TCP
checks are the current-turn evidence. The version-3 image remains separate from
the Rust-backed installed package launcher.

### Native Service Stop And Assembly Lifetime

The explicit native service profile now handles SIGINT/SIGTERM by setting a
signal-safe flag, draining the active exchange within its original bounds, and
closing the listener at the next closed-handle accept. `HttpServer` returns
reason `stopped` without an idle-timeout increment. Default/compiler signal
dispositions remain unchanged. This is not production `serve` migration,
forced escalation, concurrency, fatal-resource recovery or indefinite acceptance.

Combined compiler lowering initially failed arena fragmentation with roughly
14 MiB free but no contiguous 2 MiB block. Returning generation fragments before
final assembly, releasing borrowed generation metadata and transferring literal
and body fragments directly avoids the intermediate flattened copies. No quota
was raised. Image `build/install/native-service-stop-fragments-2026-10-05` passes
all 20 exact native bootstrap stages, including two combined-entry generations;
the combined artifact is 748,754 bytes.

Fresh evidence in `/private/tmp/oxide-service-stop-fragments-` reports includes
`bootstrap.json`, `image.json`, `framing.json` and `tcp.json`. Real idle and active
SIGINT/SIGTERM shutdown, active draining under ASan/UBSan, exact listener rebinding
and default-profile signal exits pass. The acceptance marker is injected only
into the draining test's generated C to synchronize signal delivery after accept;
its hash is separate from the uninstrumented idle fixture and bootstrap seeds.
All six HTTP corpora pass sanitizers, the library's 148-request sequences pass,
all 81 script tests pass, and the focused native backend test passes. All 126
sources typecheck. Six compiled-host requests pass with no failures; the temporary
host is stopped and port 3000 is clear. Full production readiness is not claimed.

Final release verification passes 314 package checks, exact compiler/package
artifact reproduction, isolated installed-launcher execution, self-reproduction
and host ABI verification. The benchmark records 126 sources and 931,249 bytes.
Logs are `/private/tmp/oxide-service-stop-fragments-release.log` and
`/private/tmp/oxide-service-stop-fragments-audit-final.log`; the final audit has
zero failures. An earlier audit while installation was still running rejected
the previous release's package digest and is retained separately as `audit.log`.
Formatting and diff checks pass. The full engine/CLI suites were not rerun for
this milestone; the focused native backend test and package suites are the
current-turn evidence. Linux and physical deployment acceptance remain open.

### Language-Owned HTTP Server Lifecycle

`runtime/http-server.oox` now owns sequential accept/exchange/close, pre-accept
router and transport/response profile admission, request and consecutive-idle
limits, and independent per-run result counters. Zero disables either limit;
negative limits return an admission error before accepting. Accepted connections
are closed after both successful writes and normal transport failures. The
application/transport move into the server rather than remaining caller-owned.
See [the lifecycle contract](native-http-application.md#language-owned-server-loop).

The new source/bootstrap-VM admission harness and package typechecking pass.
Minimum signed integers in request/idle and response body/header limits return
admission errors without negation overflow. The native verifier compiles the
library through image `build/install/native-service-epoch-final-2026-10-05` and
passes admission in both profiles, 148 requests per profile normally and under
ASan/UBSan, 148 unlimited-request-count exchanges ending at an explicit idle
limit, two-idle termination and read-timeout recovery followed by a successful
exchange. Its server source fingerprint at that milestone was:
`81358c7301388f1c1a1b4f823131409eb2c02012863aa7df7425d7d5b28ef501`.
All 80 script tests, 20 exact native bootstrap stages and six compiled-host
requests pass. The temporary host is stopped and port 3000 is clear. Evidence
is in `/private/tmp/oxide-http-server-{tcp-final,bootstrap}.json` and
`/private/tmp/oxide-http-server-{scripts-final,typecheck-final,load-final}.log`.
Two in-flight release attempts rejected stale bytecode after boundary fixes;
the final immutable-source release passes all 314 package checks, exact
compiler/package artifact reproduction, isolated installed-launcher execution,
self-reproduction and host ABI verification. Its benchmark covers 126 sources
and 929,370 bytes. The refreshed release audit passes current source/artifact
digests. Final release/audit logs are
`/private/tmp/oxide-http-server-release-accepted.log` and
`/private/tmp/oxide-http-server-audit-final.log`.
At that milestone, signal-driven shutdown, production `serve` migration, concurrency,
process-fatal resource recovery and indefinite-lifetime acceptance remain open.

### Native Service Request Epochs

An explicit server-only `service` profile renews execution, stdout and TCP-byte
accounting at closed-handle accept boundaries and performs root-preserving
collection charged to the new epoch. Default/compiler profiles and all quota
sizes remain unchanged. See [the contract](native-c-backend.md#service-request-epochs).
The focused native engine regression passes unchanged-limit checks, live-root
preservation and reclamation over 32 MiB of transient allocation within the
16 MiB arena. The package build passes 124 sources and all 79 script tests pass.

Initial exact bootstrap verification failed with string arena exhaustion while
emitting the combined native entry. Releasing final fragment roots alone did not
fix it. A diagnostic build found a 1,990,195-byte allocation with 13,220,654 bytes
free but a largest free block of only 1,898,961 bytes. The emitter now releases
the normalization buffer immediately after joining it, avoiding obsolete roots
that fragment the fixed arena. No allocation or instruction quotas were raised.

Final formatted-source image `build/install/native-service-epoch-final-2026-10-05` passes all 20
exact bootstrap stages and two combined-entry generations. Its entry artifact
is 746,730 bytes. Real TCP verification passes 148 same-process requests in each
profile, normally and under ASan/UBSan. Service mode transfers 16,777,217 bytes
across three connections while default mode still rejects the third write at
its unchanged cumulative ceiling. Both profiles reject an open-handle second
accept, double close and stale handles. All six native HTTP corpora pass normally
and under sanitizers. Reports are retained in
`/private/tmp/oxide-service-epoch-{bootstrap,tcp,framing,image}-final.json`.
The backend source fingerprint is
`cd589a8705914530796b0440b17abe9d1f47aa7ce299dba96a0a7b9a01b5ae68`.
Relocated native commands and installed self-build pass with an empty environment.
The final focused native engine regression and all 79 script tests pass. The
preceding full two-thread engine run passed 398 engine and 64 CLI tests, with
two ignored; the normalization-root change is subsequently covered by the
focused test, exact bootstrap and package checks, not that earlier full run.
All 312 final package checks and the six-request compiled-host load test pass;
the temporary host is stopped and port 3000 is clear. Final package release
verification passes exact compiler/package artifact reproduction, a 124-source
benchmark totaling 923,927 bytes, isolated installed-launcher execution,
self-reproduction and host ABI checks. The refreshed release audit passes all
current digest checks. Release/load logs are retained in
`/private/tmp/oxide-service-epoch-{release,load,audit}-final.log`.
This does not prove production serving, graceful shutdown, concurrency,
resource-fault recovery or indefinite operation.

### Class-Scoped Self Selector Arity

The compiler now checks `self` message arity against the current class's complete
declarations, including later methods, rather than whichever unrelated class
published a matching selector first. The prepass reuses the existing signature
parser, streams declarations, and retains initializer tokens for subsequent
emission. Exact selectors use direct class-local lookup; missing-argument prefix
diagnostics search only that class. Calls on ordinary local/field receivers still
use the older global lookup and remain a separate compiler gate.

The old native field-inference image rejects the positive regression with
`message parse expects 1 arguments, got 0`. Source/executable-compiler harnesses
now execute forward zero-argument and labelled calls, nested initializer calls,
and separate class scopes. A negative fixture rejects a missing argument even
when another class supplies a zero-argument selector. Native installed-image
verification includes both fixtures.

Initial implementations failed the existing 50-million-instruction combined
compiler budget and class-collection cost test. The final implementation fuses
signature indexing with initializer collection and avoids eagerly indexing
selector prefixes. The class-collection ceiling remains unchanged and passes;
the final package build passes all 124 sources. On 2026-10-05, fresh image
`build/install/native-self-selector-direct-2026-10-05` passes all 20 bootstrap
stages, exact native-entry regeneration and relocated installed-command checks.
Its portable entry is 746,090 bytes. The compiler source hash in the report
matches the current source. All six native HTTP corpora pass normally and under
ASan/UBSan; TCP checks pass 57 transactions and 148 same-process requests per
build. All 79 script tests and 312 package checks pass. Reports are retained in
`/private/tmp/oxide-self-selector-{bootstrap-direct,image,framing,tcp}.json`.

The fully parallel engine suite passed 397 tests but its lexer-child check hit
the unchanged 180-second deadline while other verification was running. The
same check passed unchanged in isolation (96.92 seconds). The full rerun with
two test threads passes 398 engine tests and 64 CLI tests, with two existing
ignored diagnostics and unchanged per-test resource limits. This is not evidence
that the earlier fully parallel deadline failure has been eliminated.

Final release verification passes 124-source typechecking, exact compiler/package
artifact reproduction, benchmarks over 923,308 source bytes, and isolated
installed-launcher execution, self-reproduction and host ABI verification.
Release audit passes. Six refreshed compiled-host requests pass with hydration
skipped; the temporary host was stopped and port 3000 is clear. Logs are retained
in `/private/tmp/oxide-self-selector-{release,audit,load}.log`. This does not
complete ordinary receiver typing, production serving/provider migration,
long-lived resource reclamation or physical/Linux acceptance.

### Class-Scoped Argument Field Types

On 2026-10-05, the compiler now resolves dotted argument fields against their
declaring class rather than reporting the local receiver's class. Focused
fixtures cover function-returned objects, nested fields, same-named fields in
unrelated classes, a local field alias, and rejection of a Number passed to
`String.isEmpty`. The previous native image rejects the positive fixture; the
fresh `build/install/native-field-inference-2026-10-05` image executes it and
rejects the negative fixture with the expected type diagnostic.

All five focused checks, 309 package checks, 398 engine tests and 64 CLI tests
pass, with two existing ignored diagnostics. All 79 script tests pass. Fresh
native bootstrap passes all 20 stages, including exact regeneration of two
entry generations. Relocated installed native commands and all six native HTTP
corpora pass; normal/sanitized TCP checks also pass. Reports are retained in
`/private/tmp/oxide-field-inference-{bootstrap,image,framing,tcp}.json`.

Final release verification passes 123-source typechecking, exact compiler/package
artifact reproduction, benchmarking over 916,858 source bytes, and isolated
installed-launcher execution, self-reproduction and host ABI checks. Release
audit and diff checks pass. Six refreshed compiled-host requests pass with model
hydration skipped; the temporary host was stopped and port 3000 is clear.
The release log is `/private/tmp/oxide-field-inference-release.log`.

This covers declared field paths on inferred locals, not complete generic,
return-expression or arbitrary alias inference. Class-scoped selector arity,
production server/provider migration, long-lived resource reclamation and
physical/Linux acceptance remain open. Full production readiness is not claimed.

### Bounded Content-Type Metadata

Native requests now expose language-owned `contentType` metadata and an explicit
`utf8Error` admission helper. Type/subtype and parameter names are normalized;
quoted values are unescaped without changing their case. Duplicate header fields
and parameter names remain errors. Missing fields differ from empty fields.
Construction is bounded to 1,024 characters and 32 parameters and publishes no
partial essence/parameters on error. See
[the contract](native-http-application.md#content-type-metadata).

On 2026-10-05, source/VM fixtures pass. Normal/ASan/UBSan corpora pass 36
grammar/budget vectors and 256 quoted codepoints. Native TCP passes 57 wire
transactions, 37 routing cases, five Content-Type handler cases and 148
same-process requests per build. Reports/source hashes are retained in
`/private/tmp/oxide-media-type-{framing,tcp}-final.json`; both reports' source
hashes match current files. All 79 script tests and the full
parallel 398-engine/64-CLI suite pass, with two existing ignored diagnostics.

Integration exposed two compiler limitations. The field-argument defect is
fixed by the subsequent class-scoped milestone above, and the metadata fixture
again exercises `String.isEmpty` on result fields. Selector arity lookup can
still choose an unrelated class's `parse` signature; the internal parser uses
the distinct `parseMediaType` selector. The subsequent self-selector milestone
above fixes this for `self` sends; ordinary local/field receiver lookup remains
open.
The native verifier now gives installed-command compilation its own bounded
startup deadline, then retains the 15-second socket-test deadline. The parameter
oracle uses the language JSON encoder's canonical key order. A stale driver
artifact caused an exact-reproduction failure after a source-order edit; a fresh
release run rebuilt it and passed exact reproduction without relaxing checks.

Final release verification passes 306 package checks, 122-source typechecking,
exact compiler/package artifact reproduction, benchmarking over 913,951 source
bytes and isolated launcher/self-reproduction/host ABI checks. Release audit,
language formatting and `git diff --check` pass. Six refreshed compiled-host HTTP
requests pass with model hydration skipped; the host was stopped and port 3000
is clear. Logs are retained in
`/private/tmp/oxide-media-type-{cargo,scripts-final,release-final,audit,load}.log`.

Automatic payload policy/decompression, JSON/form/cookie parsing, production
server/provider migration, indefinite resource recovery and physical/Linux
acceptance remain open. This is not production-readiness acceptance.

### Reusable Language-Owned HTTP Transport

The one-shot native driver now uses `runtime/http-transport.oox` rather than
embedding its read/framing/dispatch/write loop. `HttpTransport.exchange` keeps
request/response state inside a call and returns an independent small result
with admitted body bytes, write outcome and transport error. The caller owns
and closes the handle; the API never retries a failed/possibly partial write.
See [the contract](native-http-application.md#reusable-connection-exchange).

On 2026-10-05, source/bootstrap VM fixtures verify profile fields and detached
results. Current native sources pass 52 wire transactions, explicit output-limit
write-failure reporting, peer-reset recovery, and 128 requests in one process,
normally and under ASan/UBSan. The report and source/C hashes are retained in
`/private/tmp/oxide-transport-api-final.json`. The full parallel suite passes
398 engine and 64 CLI tests, with two existing ignored diagnostics. All 77 script
tests pass. Release verification passes 304 package checks, 120-source
typechecking, exact compiler/package artifact reproduction, benchmarking over
904,343 source bytes and isolated installed-launcher/self-reproduction/host ABI
checks. The fresh release audit, language formatting and `git diff --check` pass.
The audit initially rejected stale load-report source identity; six refreshed
compiled-host requests pass with hydration skipped. The server was stopped and
port 3000 is clear before the successful audit rerun.
Logs are retained in `/private/tmp/oxide-transport-api-{cargo,scripts,release,audit}.log`.
This moves connection policy into reusable language code; it does
not add immediate request reclamation, reset execution budgets, replace the
production server/providers, or prove indefinite/cross-platform operation.

### Same-Process Native HTTP Regression

On 2026-10-05, the native TCP verifier passes 128 sequential requests against
one process/listener with router initialization outside the connection loop,
normally and under ASan/UBSan. Four passes over the 32-case wire corpus cover
valid requests following rejected targets, malformed UTF-8 and ambiguous
headers, alongside binary payloads, methods and routing. Every response is
byte-exact; all writes/closes and clean termination are asserted. Source and
generated C hashes are retained in `/private/tmp/oxide-repeated-http.json`.
All 77 script tests pass, including fixture-generation invariants.
Release verification also passes 302 package checks, 118-source typechecking,
exact compiler/package artifact reproduction, benchmarking and isolated
installed-launcher/self-reproduction checks. The fresh release audit and
`git diff --check` pass. Logs are retained in
`/private/tmp/oxide-repeated-http-{scripts,release,audit}.log`.

This adds lifecycle regression evidence, not a production server implementation.
The shipped transport driver is still one-shot. Per-request reclamation,
indefinite execution/resource budget policy, concurrency, shutdown and provider
migration remain open; this does not complete zero-Rust acceptance.

### Language-Owned Header Queries

Native application requests now expose duplicate-preserving `headers` queries
and ambiguity-reporting singleton `header` queries, with case-insensitive names,
OWS trimming, count-based missing/empty distinction and detached results. Raw
retained fields are unchanged. Malformed stored fields fail without partial
matches. See [the contract](native-http-application.md#header-queries).

Real native handler testing also exposed a compiler defect: nested call argument
emission preferred a global function name over an identically named local or
parameter. The emitter now delegates bare identifiers to the existing local-first
`bytecodePush` lookup. A regression covers nested static calls, parameters, local
values and constructor parameters. This fixes the actual compiler path rather
than renaming the HTTP handler to evade the collision.

On 2026-10-05, source/VM header, request-snapshot and shadowing harnesses pass.
The old native image fails the isolated shadowing regression; fresh image
`build/install/native-header-query-2026-10-05` passes it and all 20 bootstrap
stages, exact regeneration, relocation and installed command self-build. Its
portable combined entry is 735,004 bytes. Stale C seeds were detected by exact
bootstrap comparison and regenerated from fresh bytecode with the previously
verified native backend before rerunning; no reproduction assertion was relaxed.

Normal/ASan/UBSan corpora pass 33 header vectors and all 256 query codepoints,
alongside existing framing/response/routing/UTF-8 checks. Native TCP passes
51 transactions and 32 routing cases, including five header-query cases per
build. Reports are retained in `build/native-header-query-{bootstrap,image,tcp,framing}.json`;
their compiler/backend/HTTP source hashes match current files. The full parallel
suite passes 398 engine and 64 CLI tests (two existing ignored diagnostics), and
all 76 script tests pass. Release verification passes 302 package checks,
118-source typechecking, exact artifact reproduction, benchmarking over 902,878
source bytes and isolated launcher/self-reproduction/host ABI checks. Release
audit, language formatting and `git diff --check` pass. Six compiled host HTTP
requests pass with hydration skipped; the listener was stopped and port 3000 is
clear. Repository-wide Rust formatting differences remain as previously noted.

Content-type/form/cookie parsing, provider/production
server migration, resource recovery and physical/cross-platform acceptance remain
open. This is not production-readiness acceptance.

### Detached Worker Generation Fencing

Persisted bootstrap jobs now carry a private random 128-bit generation token.
Worker claim, progress and completion compare it under the existing process and
file admission locks before changing persisted state. A delayed worker cannot
claim or complete a replacement job just because cleanup reused its numeric ID;
matching creation timestamps and names are not sufficient identity. Public job
JSON remains unchanged. Older files without a token still load and round-trip;
newly admitted workers always receive a token. Persistence uses structured JSON
encoding. The shared-store async/durable example tests also take the existing
test-store lock.

A deterministic regression failed before fencing and passes afterward. It
forces same-ID, same-name, same-timestamp replacement and covers stale claim,
progress and failure completion, followed by successful current-worker updates.
This proves the stale-worker defect, not the exact cause of the historical
parallel model-provider failure. Two full parallel runs passed; the final run
includes 398 engine and 64 CLI tests with two existing ignored diagnostics and
the native compiler/sanitizer fixture. All 74 script tests pass. Legacy-file
compatibility is covered separately and in the final suite. On 2026-10-05,
release verification passes 298 package checks, 115-source typechecking, exact
artifact reproduction, benchmarking over 892,038 source bytes and isolated
launcher execution/self-reproduction/host ABI checks. Release audit and
`git diff --check` pass. Verification logs are retained as
`/private/tmp/oxide-worker-generation-{final-parallel,scripts,release,audit}.log`.
Rust formatting checks still report pre-existing
repository-wide differences; no unrelated formatting rewrite was made.
It does not migrate providers into language code, make
numeric IDs globally unique, fence external provider side effects, or complete
the zero-Rust production gate.

### Strict Native Body Text Decoding

`HttpBodyOctets.utf8` now decodes numeric payload records in language code and
returns an independent value/error/detection-offset object. It preserves NUL,
BOM and valid Unicode scalars without normalization or replacement characters,
rejects malformed/overlong/surrogate/out-of-range sequences, and never returns
partial text on failure. Payload records/counts/errors remain unchanged. The
demo native handler echoes valid text and returns 400 for explicit decode errors;
binary handlers are unaffected. See
[the decoding contract](native-http-application.md#explicit-utf-8-decoding).

Source/VM fixtures pass 26 decoding boundary/failure/repeat checks plus storage
error propagation. A separate corpus includes 37 vectors and all 256 single-byte
inputs, with vector admission cross-checked by Node's strict TextDecoder.
On 2026-10-05, native normal/ASan/UBSan checks pass all 37 vectors and 256
single-octet inputs. Native TCP passes seven text-handler cases per build,
46 transactions and 27 routing cases, retaining binary-body behavior and explicit
400 decode failures. The full serial suite passes 396 engine and 64 CLI tests
(two existing ignored diagnostics), and all 74 script tests pass. Release
verification passes 298 package checks, 115-source typechecking, exact artifact
reproduction, benchmarking over 892,038 source bytes and isolated launcher
execution/self-reproduction/host ABI checks. Release audit and six compiled host
HTTP requests pass with hydration skipped; the listener was stopped.
Reports are retained in `build/native-body-utf8-{tcp,framing}.json`;
these compile current HTTP sources with the accepted admission image, whose
compiler/backend sources are unchanged.
This does not add packed bytes, generic Result runtime parity, content-type/form
parsing, request recovery/resource scopes, production server migration or AI
providers. Physical/cross-platform acceptance and the earlier parallel model-job
fixture failure remain open. Payload/admission evidence below is historical.

### Bounded Native Request Payloads

The language-owned HTTP framing path now retains admitted body octets, and
application handlers receive detached `HttpBodyOctets` snapshots. Numeric byte
access and JSON array encoding preserve all 256 values without assuming UTF-8.
Source/VM regressions cover snapshot isolation, empty/exact limits, wrong octets,
rejected lengths, bounds and sticky/post-completion errors. On 2026-10-05,
normal/ASan/UBSan native TCP checks verify all 256 octets through a handler,
39 transactions and 20 routing cases per build. Native framing verifies exact
retained bodies at 88 splits and 87 truncated prefixes. Reports are retained in
`build/native-body-retention-{tcp,framing}.json`. These compile the current HTTP
sources using the integrity-verified admission image; compiler/backend sources
are unchanged, so the image's 20-stage regeneration evidence remains applicable.
The full serial suite passes 396 engine and 64 CLI tests (two existing ignored
diagnostics), and all 72 script tests pass. Release verification passes 298
package checks, 115-source typechecking, exact compiler/package reproduction,
benchmarking over 884,050 source bytes, isolated installed-launcher execution,
self-reproduction and host ABI checks. Release audit and the six-request compiled
host HTTP smoke pass; model hydration was skipped and the listener was stopped.
The earlier parallel model-job fixture failure remains unresolved.

Storage uses the existing TokenBuffer's numeric records; indexed access is
linear, and snapshots/JSON allocate additional storage. Existing global native
resource exhaustion is still fatal. Packed byte buffers, text/form decoding,
binary responses and long-lived request resource scopes remain open, as do
production server and AI/provider migration, physical and cross-platform gates.
The verified admission results below precede these payload edits.

### HTTP Handler Signature Admission

`Function.signature` now provides a canonical, non-executing declaration query
in source, bootstrap VM and native lowering. Void `()` stays distinct from nominal
`Unit`; borrow markers and nested type spelling survive the query. Missing
bytecode metadata returns an empty string. Ordinary class message shadowing
remains intact; the query is not a capability-authentication mechanism.

The HTTP binder now requires exactly `&HttpApplicationRequest` and
`&mut HttpApplicationResponse`, in order, with void return before attaching a
callback. Rejection preserves route count, byte accounting and the previously
admitted callback, does not run the handler, and preserves sticky error behavior.
The transport returns with its diagnostic before port publication/`Tcp.accept`
when registration fails. The explicitly granted native OS listener may already
be opened during host initialization; this is not a pre-bind guard or structured
nonzero startup failure status.

Focused source/VM and native sanitizer tests cover metadata queries and admission;
six invalid declarations cover ownership, read-only response, order, arity,
return and nominal type. Compiler admission passes at 49,469,945 of the unchanged
50,000,000 instructions, emitting 735,680 bytes with absolute source/debug paths.
On 2026-10-05, the full serial Rust suite passes 396 engine and 64 CLI tests
(two existing opt-in diagnostics ignored). The earlier parallel run had one
model-job connection-refusal failure; an isolated rerun passes, but its cause is
not established and parallel-suite reliability remains unresolved. All 72 script
tests pass. Fresh image `build/install/native-handler-admission-2026-10-05`
passes all 20 exact native regeneration stages without invoking Rust; its
portable combined-entry artifact is 735,305 bytes. Physical resource acceptance
remains false. Relocated commands/self-build and normal/ASan/UBSan framing and
TCP checks pass. TCP verifies 38 transactions and 19 routing cases per build,
including rejection of an owning handler before language-level acceptance.
Reports are retained in `build/native-handler-admission-{bootstrap,image,framing,tcp}.json`.
Release verification passes 298 package checks, 115-source typechecking and
exact compiler/package bytecode reproduction. Benchmarking covers 878,609 source
bytes; isolated installed-launcher execution, self-reproduction and host ABI
checks pass. The final release audit and six-request compiled Rust-host HTTP
smoke pass with zero failures. Model hydration was skipped and the listener was
stopped. Preceding milestone results below are historical. See
[the application contract](native-http-application.md). Static typed inference,
mutable-alias/lifetime enforcement, ScalarVm indirect execution, full HTTP API
parity, body retention, request recovery, production listener and AI/provider
migration, physical resources and cross-platform acceptance remain open.

### Native Callable HTTP Handlers

The native transport's bounded router now retains function callbacks on route
entries and invokes them with `.oox` request/response objects. Transport policy
no longer dispatches application behavior through string comparisons. Complete,
error-free requests alone reach callbacks; HEAD/OPTIONS/405, malformed targets,
unbound routes and invalid profiles preserve explicit failure behavior.
Callbacks mutate status/body and the existing bounded response encoder.

The erased consuming invocation contract initially exposed a real response
ownership error. `invokeBorrowed` now supplies a checked non-consuming path:
the source checker borrows its arguments, while source/bytecode/native execution
reject owning targets before running their bodies. Native and VM calls require
declared metadata. This is not static callback inference or full alias/lifetime
checking. Registration-time signature validation is still open.

Combined-entry admission initially failed at the unchanged 50-million limit;
diagnostic profiling measured 50,091,368 instructions. Removing redundant lexer
checks for characters already proven to be single scalars restores admission
at 49,331,367 instructions, producing 733,840 bytes with absolute source/debug
paths. General symbol lookup retains exact membership/empty/multi-character
guards. Lexer regression cases retain punctuation, comment/arrow behavior and
rejection of standalone slash, dash and unknown symbols. The limit was not raised.

See [the application contract](native-http-application.md) for the source/VM,
native sanitizer and real-wire verification paths. Final verification on
2026-10-04 passes 395 engine tests (two existing opt-in diagnostics ignored),
64 CLI tests, 72 script tests, 115-source typechecking and 298 package checks.
Release reproduces compiler/package artifacts exactly, benchmarks 875,509 source
bytes and verifies isolated installed-launcher execution, self-reproduction and
host ABI. The six-request compiled Rust-host smoke and release audit pass;
model hydration was skipped and the listener was stopped.

The fresh image `build/install/native-http-handlers-2026-10-04` passes all 20
native regeneration stages, relocated commands/self-build, framing corpora and
ASan/UBSan. Live TCP verification passes 38 transactions, including 19 routing
wire cases in both normal and sanitized builds, callable POST request snapshots,
custom 201/header responses, peer recovery, deadlines and byte budgets. Reports
are retained in `build/native-http-handlers-{image,framing,tcp}.json` and the image
manifest. The portable combined-entry artifact is 733,465 bytes. No Rust
launcher participates in those native checks; physical acceptance remains false.

Preceding milestone evidence below is historical. Production `serve`, host
`Api`/`Request`/`Response` parity, request
body retention, URI decoding, per-request recovery/resource scopes, AI/provider
removal and cross-platform/physical acceptance remain open.

### Declared Callback Signatures

Named free-function bytecode now retains canonical declared parameter and return
types in a two-field JSON `signature` record. Source callback invocation and the
bootstrap VM reject mismatched arguments before body execution and mismatched
results before returning to the caller. Native lowering emits entry and return
guards, including exact nominal class checks, and rejects unsupported native
signature types. Legacy unannotated bytecode retains its previous behavior.
ScalarVm stores, validates and accounts for metadata; indirect execution there
remains open. Static `Function` results are still erased to `Object`.
Omitted returns use `()` so a nominal class named `Unit` remains distinct;
source, bytecode and native regressions cover both valid returns and rejection
of void where the class is required. Bare Result values remain supported, and
the bootstrap guards support recursive Result payloads and string-valued Job
handles. Other parameterized class/provider guards still require reification.

The new metadata initially pushed combined-entry compilation to 50,695,096
instructions at the unchanged 50-million acceptance limit. Symbol lookup and
mutually exclusive argument dispatch were optimized without increasing
quotas. The final fixed-budget regression passes at 49,919,890 instructions,
producing 731,957 bytes with absolute source/debug paths. This leaves only
80,110 instructions of headroom. Symbol fallback, native-compatible table
initialization, declaration dispatch and string termination behavior are retained.
The diagnostic profiler now bootstraps its artifact from current source
instead of relying on a potentially stale build. Its expanded diagnostic quota
is not release acceptance. Earlier native images and release results below
predate these compiler/backend changes and are not current-source verification.

See [the signature contract](native-c-backend.md#function-values). Full native
regeneration now passes all 20 stages in the fresh image
`build/install/native-callback-signatures-2026-10-03`: compiler, driver and
combined-entry bytecode/C reproduce exactly without the Rust launcher. Relocated
commands, self-build, three installed invocation rejection cases, HTTP framing
and router corpora, live TCP/recovery/byte budgets, and ASan/UBSan checks pass on
macOS ARM64. Native decoding uses the existing language-owned JSON string codec,
not unsupported native Json.parse. A seed emitted before final artifact building
correctly failed exact C regeneration and was replaced with a fresh seed; that
failed run is not acceptance evidence.

Final verification completed on 2026-10-04: 394 engine tests and 64 CLI tests
pass, with two existing opt-in diagnostics ignored; all 72 script tests pass.
All 113 package sources typecheck, 296 package checks pass, and release verifies
exact compiler/package reproduction, benchmarks over 868,157 source bytes,
isolated installed-launcher execution/self-reproduction/host ABI and release
audit. A compiled Rust-host HTTP smoke completes six requests with zero failures
and model hydration explicitly skipped; its listener was stopped afterward.
The model-registry mock previously closed after four requests and failed in both
parallel and serial suites while passing alone. It now serves bounded readiness
checks until the required generation/embedding operations complete and asserts
their exact order; the final full suite passes without disabling tests.

Static callback signatures, ScalarVm indirect execution, generic reification,
native Api/Request/Response handlers, Rust provider removal, physical resource
acceptance and cross-platform/staging evidence remain incomplete. The narrow
compiler headroom is an ongoing risk. This is not full production readiness.

Previous accepted compiler gate (2026-10-03, before signature changes): the executable `.oox` compiler reproduces
its persisted bytecode and all package bytecode exactly under the unchanged
native VM limits. Full package/release commands, isolated installed-bundle
verification, a six-request compiled HTTP smoke, and release audit pass.
Language-owned ScalarVm self-reproduction still fails at the unchanged
500-million parent-instruction limit, now sampled during label lookup.
Standalone native self-reproduction is exact in an uninstrumented binary using
the explicit compiler resource profile and unchanged 16 MiB arena. Defaults
still do not admit the compiler workload; physical
resource acceptance remains open. Rust runtime providers and cross-platform
acceptance remain open.
Native compiler/driver bytecode and C regeneration now pass under the unchanged
compiler profile, starting from explicit C seeds; installed native CLI/provider
migration and physical-resource acceptance remain open.
This is not full production readiness or zero-Rust completion.

The bounded language-owned JSON syntax parser is implemented and packaged.
It validates structural grammar without native JSON parsing, including nesting,
number syntax, Unicode strings, aggregate item counts, and recovery. Its driver
is compiled by the executable `.oox` compiler and exercised in the scalar child
runtime. Child `Json.parse` now uses language-owned typed materialization,
transactional root allocation, sorted last-wins object fields, detached nested
snapshots, and existing mutation/getter APIs. Numeric lexemes remain exact and
integer getters are range checked; floating-point canonicalization/native numeric
parity, total temporary-memory bounds, and production timing remain open gates.
This does not remove the Rust bootstrap or establish production readiness.

JSON object ordering and child `String.compare` now share a language-owned Unicode
scalar comparison algorithm. Native cursor/codepoint storage remains, while
differential and compiler-child fixtures check ordering and operand failures.

Child `Config.get`/`Config.set` now use a language-owned bounded settings store,
explicit embedding seeds, transactional replacement, and per-execution reset.
Parent host settings are not inherited. Compiler-generated configuration
capability metadata is accepted without enabling filesystem access. Focused
tests cover missing keys, empty values, escaped keys, exact representation
limits, operand failures, clone independence, and recovery. Executable compiler
lowering also preserves nested message arguments on field receivers. Native
storage, file providers, and complete compiler-in-child execution remain open.

Read-only child file calls now use an explicit language-owned source snapshot.
Only individually granted portable relative names are visible; capability
metadata never grants ambient access. Stored representation and path limits,
transactional replacements, missing-file behavior, invalid operands, and
recovery have focused coverage. Live filesystem binding, native storage
replacement, and full compiler-in-child execution are still open gates.

The actual compiler artifact now runs inside the `.oox` runtime to compile an
explicitly granted imported program containing a class and constructor. The
runtime then executes its emitted bytecode. A packaged conformance/bootstrap
harness checks the round trip and omission of the library entry point; the
engine test seeds a fresh compiler artifact without a previous build. Bounded
function caching and indexed constant access remove repeated interpreter scans.
This uses an explicit test resource profile, not production defaults. Full
compiler self-reproduction in the child, all modes, timing/memory acceptance,
and actual Rust removal are still incomplete.

Child module loading now validates positive input and aggregate retained-table
profiles and admits constant, function, class, import, and debug records within
explicit Unicode-scalar ceilings. Exact-boundary, transactional rejection, and
reuse checks exercise both source and bytecode execution. This limits retained
program representation, not native input acquisition, temporary allocation,
cache/frame copies, total peak memory, or production timing.

A strict compiler-source self-compilation probe exposed source-cursor JSON
expansion beyond the native token-buffer ceiling. Compact language-owned
cursor-handle storage now admits compiler-sized input and preserves identity,
Unicode, limits, and reset across execution paths. Exact-size caching is bounded
and still rechecks stack/local ceilings. The full self-reproduction probe remains
outside the passing release suite because it exceeds its parent instruction
profile; it is not evidence of completed self-hosting or production readiness.

Operand stacks now retain per-value Unicode-scalar charges alongside encoded
values, including suspension/restoration across frames and reset. Pop releases
the recorded charge without a size-cache lookup or value rescan. Focused tests
bound the instruction work for uncached large-value pops and check transactional
invalid-metadata rejection. Internal size-list overhead is separate from value
character limits; total peak memory remains an open gate. The strict compiler
self-reproduction probe still exceeds its parent budget during push-time
measurement, so neither full child self-hosting nor Rust removal is complete.

Created by Barrett Breshears.

This file tracks the path from working prototype to production-ready Objective
Oxide.

## Status

Verified current status: prototype with working package commands, app server, model
registry, media APIs, harnesses, first IR artifacts, bytecode artifacts, a VM
command path, package symbol indexes, type-name validation, protocol conformance
checking, and basic body type checking with argument validation, move-after-use
checks for calls, bindings, assignments, and returns, plus same-call borrow
conflict checks.
Developer tooling now includes project scaffolding, editor metadata output, and
a newline JSON editor protocol loop with full-document and range-based sync,
diagnostics,
formatting, document symbols, workspace symbols, definition, hover, and
completion, plus workspace diagnostics, semantic tokens, typed hover details,
and completion ranking.
Package typecheck diagnostics now include file, line, column, and compiler
stage for parse failures and common typecheck symbol failures. Package
typecheck also validates duplicate core symbols across library and compiler
sources and checks those sources as one linked graph without their independent
entry points.
Package manifests can now declare library, compiler, application, and example
source roles, with linked source sets remaining explicit boundaries.
Source files can declare relative imports, which the package checker resolves
inside declared package and linked-set boundaries with cycle rejection.
The `bytecode`, `run`, and `vm` commands resolve the same import graph for a
single entry-point program.
The package server applies the declared source list as an import boundary before
it starts, so a served application cannot load undeclared local source files.
Runtime diagnostics now include Objective Oxide call stack frames for command
failures and route handler failures.
Server and media hardening now includes fixed request body limits, socket read
and write deadlines, upload payload limits, data URL MIME validation, and
media-directory confinement for file responses. HTTP request framing rejects
ambiguous length headers and unsupported transfer encodings, while responses
include default browser security headers.
The server also applies a bounded per-client fixed-window request budget before
reading a request and returns `429` when the configured budget is exhausted.
Package profiles now load plain settings and environment-backed secret
references, including request limits, media limits, and local model endpoints.

Production status: not ready yet. The checks below document verified prototype
behavior and release-preparation coverage; they are not a production approval.

Compiler call/message delimiter scans now stop at EOF with first-error
diagnostics. Regression coverage checks nested suffix preservation, 300 levels
of delimiters, and recovery on a valid compilation in source execution and the
emitted compiler artifact. This closes a malformed-token loop, not the remaining
compiler/runtime migration or deployment gates.

The language-owned runtime now supports JSON objects alongside arrays, including
typed field mutation/access, sorted encoding, detached object getter snapshots,
and a shared JSON allocation ceiling. Numeric parity, total memory accounting,
and native text/metadata utilities remain migration work; this is not a zero-Rust
runtime or a production deployment approval. JSON string quoting/decoding is
now language-owned, including surrogate validation and bounded failure recovery;
structural parsing and typed materialization are now language-owned. Native Unicode conversion/metadata helpers
remain migration work. Ordinary source objects now share field state across
nested calls, aliases, function arguments, stored fields, and delegate callbacks;
focused regressions check identity, failure visibility, and bytecode parity.
The executable compiler now lowers local `self` assignments rather than silently
dropping them. A declared example checks initializer and method rebinding with
identifier, message, constructor, and function values across source, native
bytecode, executable compiler output, and the language-owned interpreter.
Direct/chained field reads now lower in those same four paths, including field
receivers and constructor/call arguments. Borrowed scalar copies are accepted
without allowing borrowed owning fields to escape. Direct/chained writes now
lower through the existing field opcode, with four-path regressions for shared
aliases, constructor/function/message values, nested `self` fields, and
RHS-before-target evaluation. Source target resolution matches bytecode behavior.
Bare zero-argument constructors now have a declared parity regression covering
default fields, empty initializers, returns, and class-named local/parameter
precedence. Native initializer arity checks reject missing and extra arguments.
Selector-boundary regressions cover exact overload selection, prefix-sharing
names, and native cursor/buffer calls. Source dispatch now distinguishes argument
presence and validates delegate arity. Executable-compiler lookup no longer
accepts arbitrary selector prefixes, but receiver-scoped message typing remains
an open gate.
Executable-compiler missing-field/type diagnostics remain a separate hardening
gate; runtime field checks do not replace complete compiler validation.
Reference-cycle collection and total memory accounting remain open runtime
gates, as do the broader zero-Rust and deployment requirements.
The language-owned runtime now bounds retained operand-stack values and encoded
characters across active/suspended frames, with pre-insertion checks, pop/return
reclamation, and failure recovery tests. This does not bound serialized
frame copies, intermediate strings, or total allocation.
Local tables now replace stale binding records, with shared binding/encoded-
character ceilings covering suspended frames, parameters, and implicit `self`.
Regression tests verify loop storage stays bounded, rejected replacements leave
old values intact, and returns/re-execution release accounting. These are logical
storage controls, not a total physical-memory guarantee.
Source harness checks now load standalone import graphs through the shared CLI
loader, with dependency deduplication, library-entrypoint filtering, and import
error diagnostics. Declared stack/local conformance checks exercise imported
drivers through source and executable-compiler paths. Package-boundary loading
retains its separate declared-source enforcement; the loader remains native.
Standalone import input is now bounded to 128 active levels, 4096 canonical
files, 4 MiB per file, and 64 MiB combined. Reads are capped before UTF-8 decoding
and parsing, with regular-file checks and exact-boundary/alias regressions.
These limits do not cover the separate package or language-owned compiler
collectors; parser allocations and filesystem I/O deadlines remain open.
The language-owned compiler separately bounds import graphs to 128 active
levels and 4096 distinct resolved paths, with per-invocation reset and fail-closed
dependency errors. A declared source harness and executable-compiler artifact tests cover quota
boundaries and repeated invocations. Canonical identity, pre-read byte quotas,
and replacement of host-backed file reads remain open on this compiler path.
Declaration/import name membership now uses a language-owned iterative scan
with a local cursor, avoiding record-count-dependent call depth. Source tests
exercise 4097 records under an eight-frame limit, and compiler-artifact tests
cover large-list lookup and line/exact-match boundaries. General compiler
throughput and compiler-plus-driver instruction-budget exhaustion remain open.
The language-owned scalar runtime now exposes bounded, opt-in child call traces
with active/caller function identities and zero-based instruction offsets.
Source and compiled checks cover nested failures, return/reset behavior, first
error preservation, truncation, and instruction-budget exhaustion. Existing
error/output contracts stay unchanged; source mapping and complete physical
allocation accounting remain open.
Scalar traces now consume function-level compiler debug records in `.oox`, with
duplicate/invalid-record rejection, per-run reset, and bounded metadata/path
formatting. Exact record/character boundaries and source/compiled mapping checks
are covered. Locations identify declarations, not exact failing source lines;
instruction-level source maps and host primitive removal remain open.
Compiler call-argument scans now balance message brackets for arity and ignore
nested call/message commas when locating an outer second argument. Regressions
cover valid nested execution, rejection of an invalid outer argument, and deep
iterative scans in the executable compiler artifact. Full expression/type coverage
and compiler-wide performance guarantees remain open.
Chained field arguments now count once in the `.oox` compiler, and `self` chains
are consumed fully during argument lowering. A declared, installable fixture
compares local/self Number and String chains across source/native-bytecode/
executable-compiler/scalar paths. A 300-segment artifact scan verifies bounded
call depth. Receiver-specific field/type validation remains incomplete.

The zero-Rust migration now includes an initial language-owned scalar
interpreter in `runtime/scalar-vm.oox`. Compiler-produced scalar programs run
through its own stack, local bindings, and instruction dispatch, with paired
source/compiled regressions. Its restricted profile is not a production
execution engine: collections, independent memory limits,
and compiler/site execution remain open. See [the runtime contract](scalar-runtime.md).
Language-owned object-allocation and captured-output ceilings now supplement
instruction and call-depth limits, but are not total byte-level memory accounting.

## Supported Deployment Today

Objective Oxide can currently run a bootstrap-backed internal application or
prototype API on macOS or Linux. The deployment uses the installed `oox`
launcher and the checked bootstrap runtime. It is appropriate for development,
internal tools, and isolated staging work where the operator owns the host,
network boundary, database, and secrets.

Before starting a server, use a production profile with environment-backed
secrets and review its security audit:

```sh
./bin/oox security-audit
./bin/oox install
./build/install/objective-oxide-0.1.0-beta.1/bin/oox serve
```

Place TLS termination, firewall policy, backups, monitoring, and database
access controls outside the application process. Do not process raw card data
or describe a customer-facing deployment as approved until every item in
External Production Evidence has passed in isolated staging.

`./bin/oox install` now creates a runnable package payload under the install
root containing the declared `.oox` sources, harnesses, manifest, and bytecode
artifacts for every declared package source. The installed launcher enters that
payload before starting the command. `./bin/oox verify-install` executes the
installed launcher from an isolated directory and requires the bundled compiler
artifact to run `examples/hello.oox` and reproduce its own bytecode; `release`
includes that check. Declared local model assets are not copied: the current
ONNX model directory is multi-gigabyte operator-provisioned state.

The local-model application explicitly registers `.oox` operational handlers
from `examples/operational-routes.oox` for `/health` and `/jobs/summary`.
The health JSON contains `status` and `service`; job summary reports persisted
counts for all five states through `Job.summary()`. These handlers execute in
both source and compiled modes. Source route dispatch gives each request a
fresh execution budget even while the listener keeps `main()` on its stack.

The current server relies on the Rust bootstrap runtime. The self-hosted
Objective Oxide compiler artifact is still required before a zero-Rust
deployment claim is valid.

Runtime replacement work has begun with paired source/bytecode conformance
harnesses that compare captured output for initialized classes, dispatch,
scalar arithmetic, functions, strings, and conditionals. They do not remove or
replace the Rust VM; broader behavioral and resource-limit conformance remains
required before that transition. One paired failure harness also asserts the
same unavailable-tool diagnostic from source and bytecode execution.

Direct source execution and compiled bytecode execution apply instruction and
call-depth budgets. A package or harness may set smaller positive
`runtime.max_instruction_steps` and `runtime.max_call_depth` values to bound a
specific execution context. `runtime.max_execution_ms` also bounds wall-clock
execution; zero and invalid values retain the safe defaults. Compiler
invocations use a separate bounded five-minute budget so a target package's
execution limit cannot interrupt compilation.

The source evaluator charges expression and statement evaluation, while the VM
charges bytecode instructions, so they enforce the same configured boundary
without claiming identical internal step counts. The package suite verifies
bytecode loop and recursion failures, while paired conformance harnesses require
both source and bytecode execution to reject the same programs under the shared
configured limit. Source and bytecode output capture is also bounded by the
required `runtime.max_output_bytes` profile setting, which release security
audit validates before retaining program output in memory.

For a PHP-style application workflow, `./bin/oox serve path/to/app.oox` runs
the supplied `.oox` web entrypoint directly. It applies the active package
profile when an `oox.pkg` is present and otherwise uses runtime defaults, so a
standalone script can be served from its own directory. `./bin/oox serve`
continues to require a package manifest and serve its `main` entrypoint, which
remains the release deployment mode.

For the compiler-supported API subset, add `--compiled`:

```sh
./bin/oox serve path/to/app.oox --compiled --skip-model-hydration
```

That mode compiles the entrypoint with the persisted `compiler/ooxc.oox`
artifact and uses the bytecode VM for API route registration and handler
dispatch. The host retains bounded HTTP framing, rate limiting, security
headers, and socket I/O. It is a beta migration path, not a zero-Rust or
production-readiness claim.

## Next Focus

1. Expand and validate the commerce application surface. The repository now
   includes a checked webhook application with sessions, CSRF controls,
   migrations, hosted checkout, payment finalization, audit logging, and a
   route-level signed-delivery, replay, and invalid-CSRF checkout test. SQLite
   inventory reservation races are covered with concurrent competing orders.
   SQLite backup and restore are implemented and verified against a mutation
   after snapshot.
   Catalog, session-owned order, cart mutation, and cart-to-order preparation
   routes are exercised against SQLite. Checkout preparation snapshots active
   catalog pricing, reserves stock, closes the cart once, and rolls back when
   stock is unavailable. A deployment-level storefront suite still needs
   coverage.
2. Finish live payment-provider verification: hosted checkout redirects, signed
   webhook verification, idempotency, audit events, and the HTTPS checkout
   request boundary are implemented. A real provider test account and webhook
   delivery verification remain required. Objective Oxide must not accept raw
   card data.
3. Finish the AI runtime surface: executor-native progress streaming for long
   image jobs now reaches durable job state through stdout JSON snapshots, with
   file snapshots retained as a compatibility fallback. Text and embedding requests now use
   the bounded `model.retry_attempts` profile setting (default `2`, maximum
   `3`) for transient transport failures and `408`, `425`, `429`, or `5xx`
   provider responses; malformed and other `4xx` requests fail immediately.
4. Expand the multi-server runtime: richer message routing policies and
   persistent peer state.
5. Add developer tools: expand workspace diagnostic summaries and richer
   type-aware completions.
6. Harden release delivery: install packaging polish and release audit
   expansion.

## External Production Evidence

Local tests and release audits prove repository behavior only. Production
approval requires recorded evidence from an isolated staging deployment using
the intended provider, database, secrets manager, and network boundary.

- Payment sandbox: create a checkout from a real cart, verify the provider
  redirect origin, deliver a signed paid webhook once and again, confirm one
  payment event, one inventory consumption, and one audit event. Repeat for a
  signed refund event.
- PostgreSQL: apply the commerce migration, run cart mutation and checkout
  preparation, verify insufficient-stock rollback, then run concurrent checkout
  attempts against the same inventory. Preserve the command output and final
  inventory counts.
- Recovery: stop a staging process while image and reservation-expiry work is
  active, restart it, and verify durable job state, cancellation, and expired
  reservation release behavior.
- Load: run the configured load test against the staging origin with production
  request limits, then capture latency, failure counts, and resource limits for
  `/health`, storefront routes, job polling, and authenticated monitoring.
- Operations: verify secret injection, TLS termination, database backup and
  restore runbooks, alert delivery, log retention, access review, and rollback
  procedure with the deployment owner.

These checks remain required before describing Objective Oxide as production
ready.

### Evidence Audit

Record each staging gate in an isolated evidence directory, then run:

```sh
./bin/oox staging-audit staging-evidence
```

Each `*.evidence` file is UTF-8 `key=value` data tied to the exact package
source digest. Every record requires `gate`, `status=passed`, an HTTPS
`target`, UTC `captured_at`, `evidence`, and `package_sha256`. The audit also
requires gate-specific fields so a generic approval note cannot stand in for
the scenario being approved:

- `payment-sandbox.evidence`: `provider`, `checkout_redirect_origin`,
  `paid_webhook_event_id`, `replay_status`, and `refund_event_id`.
- `postgres-commerce.evidence`: `database`, `migration_version`,
  `stock_rollback`, `concurrent_orders`, and `final_inventory`.
- `recovery.evidence`: `job_id`, `restarted_at`, `cancellation_status`, and
  `reservation_release`.
- `load.evidence`: `duration_seconds`, `requests_total`, `failures_total`,
  `p95_ms`, and `resource_report`.
- `operations.evidence`: `secrets_provider`, `tls_termination`,
  `backup_restore`, `alert_delivery`, and `rollback`.

Use real identifiers, command outputs, or immutable evidence locations as
values. The auditor records each evidence-file SHA-256 in the generated
staging report. Passing local release checks does not replace these deployment
records.

The audit requires these files:

- `payment-sandbox.evidence`
- `postgres-commerce.evidence`
- `recovery.evidence`
- `load.evidence`
- `operations.evidence`

Each file is UTF-8 key-value text with its matching `gate` name, an HTTPS
`target`, non-empty `evidence`, a UTC `captured_at` timestamp in
`YYYY-MM-DDTHH:MM:SSZ` form, and `status=passed`. Record the package fingerprint
from `./bin/oox source-digest` in `package_sha256` for every declared package
file and the versioned host-ABI manifest. The command
rejects evidence from another source tree, a different production gate, or an
invalid capture record. It fingerprints every input with SHA-256 and writes a
versioned report under `build/staging/`. This is an audit trail for real
deployment evidence, not a substitute for the staging tests themselves.

The local benchmark, load, and security reports also record the package
fingerprint. `release-audit` rejects a report produced from different source
files or a different `oox.pkg`, so release evidence must be regenerated after
the package changes.
The fingerprint includes every declared package source and every linked
`typecheck_set` source, test harness, and serve harness.

Release metadata, the installed command manifest, the runtime boundary, and
editor metadata carry the same fingerprint. The release audit verifies these
artifacts against the source files and manifest that are being released.
The runtime boundary also fingerprints the versioned native host-ABI inventory
at `runtime/host-abi-v1.manifest`; release audit rejects a missing, altered, or
structurally incomplete inventory. Each native capability records its arguments,
results, failure modes, resource limits, supported platforms, accountable owner,
and removal phase. This records the Rust bootstrap surface and its planned
removal phases, but does not make that surface language-owned yet.
The install manifest also records SHA-256 fingerprints for its launcher and
compiler command. A modified installed binary or launcher fails release audit.

## Production Tracker

Use this section as the working checklist. A gate is ready only when its
acceptance check passes and the docs describe the supported behavior.

- Compiler and VM: in progress. Current bytecode, VM, diagnostics, and package
  build outputs, including package symbol indexes and core symbol validation,
  pass the project gate. The source compiler can emit bytecode for supported
  programs and `vm-bootstrap` executes that bytecode in the VM. The compiler
  can also compile itself to bytecode and execute that complete artifact through
  the bootstrap VM (`./bin/oox vm-bootstrap compiler/ooxc.oox`). A runtime
  regression then uses that artifact to compile and run `examples/hello.oox`.
  Replacing the Rust launcher and VM remains an open zero-Rust gate.
- Type safety: in progress. Current ownership, borrow, protocol, generic
  result, and async job checks pass the project gate.
- Package system: in progress. Current package profiles, model dependencies,
  harnesses, build targets, and release output pass the project gate.
- Standard library: in progress. Current HTTP, media, JSON, streams, jobs,
  cluster, security, devtools, SQLite, and PostgreSQL APIs pass the project
  gate.
- Runtime stability: in progress. Current structured logs, request limits,
  socket deadlines,
  controlled errors, durable jobs, recovery, timestamp-based retention, bounded
  job listing, job summary, durable worker-state refresh for job polling, and
  event streaming pass the project gate.
- AI runtime: in progress. Current text, vision, embedding, ONNX image status,
  model discovery, model hydration, tools, async text jobs, async embedding
  jobs, async image jobs, generated media files, and served image URLs pass the
  project gate.
- Multi-server system: in progress. Current persistent service discovery, peer
  registry inspection, cached peer health, routing policies, retries, peer
  delegates, and distributed job notifications pass the project gate.
- Developer experience: in progress. Current project templates, formatter,
  typecheck, docs, editor metadata, editor protocol diagnostics, formatting,
  document symbols, workspace symbols, definition, hover, completion, tests,
  workspace diagnostics, semantic tokens, typed hover details, completion
  ranking, package symbol indexes, examples, benchmark, and release commands
  pass the project gate.
- Production hardening: in progress. Current security controls, media controls,
  load tests, benchmark reports, release metadata, install script, and
  versioned runtime boundary pass the project gate. Security audit automation
  and install manifest generation have started. Release audit expansion now
  includes bundle consistency checks, editor metadata, install metadata, and
  package symbol index validation.
- Server platforms: in progress. Linux and macOS are declared supported server
  targets. The automated release-bootstrap build and package verification matrix
  must remain green on both targets before a portable release can be approved.

## Gate 1: Compiler And VM

- Bytecode instruction format: started for the current AST surface.
- Bytecode VM command: executes generated bytecode directly for functions,
  parameters, primitives, local bindings, calls, result construction and
  extraction, `try` propagation, branches, returns, class construction, field
  access and mutation, defaults, message dispatch, `String.concat`, and
  numeric parse and validation intrinsics, plus local JSON construction,
  mutation, parsing, typed reads, and encoding. The bootstrap contract also
  exposes `Config.get`, `Config.set`, `File.read`, and `File.exists` to
  generated bytecode. Host-runtime and asynchronous instructions remain to be
  implemented beyond the current configuration, filesystem, SQLite, generic
  job lifecycle, and declared text/embedding model-job slices. Direct bytecode
  execution also has a
  bounded call depth to reject unbounded recursion before process stack
  exhaustion and a process-wide instruction budget to reject CPU-bound loops.
- Bytecode execution parity checks: started with `hello` and typed result
  propagation.
- Diagnostics with file, line, column, and stage: started for package
  typecheck, parse failures, unknown function calls, and unknown bindings.
- Package-wide core symbol validation: started for library and compiler
  sources.
- Compiler stages owned by Objective Oxide source.
- Package symbol index: started with build, release, and compiler entrypoint
  visibility.

Acceptance check:

```sh
./bin/oox vm compiler/ooxc.oox
./bin/oox vm-bootstrap examples/hello.oox
./bin/oox vm-bootstrap examples/vm-json.oox
./bin/oox vm-bootstrap examples/results.oox
./bin/oox vm-bootstrap examples/compile-shape.oox
./bin/oox build
./bin/oox test
```

## Gate 2: Type Safety

- Unknown type rejection: done for current source files.
- Protocol conformance checking: done for declared class conformances, required
  messages, selector shape, and protocol parameter types.
- Function call checking: done for current single-file source checks.
- Constructor arity checking: done for current class initializers.
- Field access checking: done for current class fields.
- Message send checking: done for current class and host runtime message
  surfaces.
- Return type checking: done for direct return expressions.
- Argument type checking: done for functions, constructors, static host calls,
  and message sends.
- Linked source type checking: done through `typecheck-set`, manifest
  `typecheck_set`, and harness `check typecheck`.
- Core package graph type checking: started for declared library and compiler
  sources, with explicit source roles and linked-set boundaries.
- Source-level import checking: started with relative paths, declared-boundary
  enforcement for both entry points and imports, and import-cycle rejection.
- Imported graph execution: started for bytecode output and VM execution with
  a single retained entry point.
- Protocol conformance checking.
- Ownership and move checking: started with local move-after-use detection for
  by-value calls, `let` bindings, assignments, field assignments, and returns,
  plus rejection of borrowed values escaping through returns, fields, or owning
  parameters.
- Immutable and mutable borrow checking: started with same-call conflict
  detection.
- Result and error flow checking: started with `Result<T, E>` syntax,
  recursive generic validation, runtime `Result.ok` and `Result.err` values,
  typed branch extraction, `let value = try result;` propagation, and result
  return type enforcement.
- Async job type checking: started with `Job<T>` syntax, typed `result`, and
  typed `finish:` and `onComplete:` message checking.
- Conditional ownership checking: started with conservative branch merging.
  A value moved or borrowed in either branch retains that state after the
  conditional. Complete lifetime analysis across loops, closures, and
  asynchronous boundaries remains required.
- Cross-job sendability checking: started. `Job<T>` accepts only built-in
  transfer-safe result types: primitives, JSON, and nested `Result` values.
  Project-defined protocol bounds and structured peer payload types remain
  required.
- Safety and performance contract: documented in
  [Safety And Performance](safety-and-performance.md).

Acceptance check:

```sh
./bin/oox typecheck
./bin/oox test
```

## Gate 3: AI Runtime

- Text model dependency resolution.
- Vision model dependency resolution.
- ONNX image generation through the app-owned local executor, with a verified
  CPU smoke generation path and no separate image server.
- Embeddings: started with `EmbeddingModel.available`,
  `EmbeddingModel.status`, `EmbeddingModel.require`, and `[model embed:]`.
- Tool calls: started with local function-backed tools, allowlisted remote tool
  registration, tool listing, named lookup, and invocation. Compiler-produced
  bytecode preserves both local and remote handlers; remote dispatch validates
  `network.allowed_hosts`, sends bounded JSON input, and rejects non-success
  provider responses.
- Model fetching and cache: started with local dependency fetches, optional
  SHA-256 model pins, and local resolution caching.
- Startup model hydration: started with `model.fetch_on_startup` for selected
  package models.
- Durable job registry: started with persisted status, result, created time,
  updated time, and cancellation lookup by job id.
- Off-request image jobs: started with `ImageModel.enqueue:` workers and
  `Job.await(id)`.
- Off-request text jobs: started with `LocalModel.completeJob:`.
- Off-request embedding jobs: started with `EmbeddingModel.embedJob:`.
- Compiled text and embedding jobs: started with bytecode worker admission,
  persisted job state, background execution, registry-backed polling, and
  cancellation before provider execution.
- Generated image media output: started with durable `media/generated/` files
  and served `/media/generated/...` URLs in image results.
- Queue limits and recovery: started with atomic cross-process
  `jobs.max_active` admission and `jobs.recover_on_startup`.
- Image-worker deadline: started with `jobs.image_timeout_ms`, which stops a
  stalled ONNX worker and records a failed terminal job.
- Image-worker cancellation: started with `Job.cancel(id)`, which preserves
  cancellation and stops an active local ONNX executor.
- Worker job progress: started with persisted progress and stage lookup.
- Job status API: started with `GET /jobs/<id>` and `Job.json(id)` for SPA and
  peer-server polling.
- Job listing API: started with `GET /jobs`, `GET /jobs/summary`,
  `GET /jobs?status=...`, `Job.list()`, `Job.summary()`,
  `Job.listStatus(status)`, most-recently-updated ordering, and bounded list
  limits.
- Job event streaming: started with `GET /jobs/<id>/events` newline-delimited
  JSON progress snapshots, complete-snapshot heartbeats, disconnect handling, and package
  timeout settings.
- ONNX executor progress: started with progress snapshots from the local image
  executor mirrored into persisted jobs.
- Job registry retention: started with timestamp-based startup cleanup for old
  terminal job files and stale progress files.
- Job progress delegates: started with image generation job delegates for
  started, progress, and finished notifications.
- Runtime model swapping.

Acceptance check:

```sh
./bin/oox doctor
./bin/oox serve
```

## Gate 4: Server And Media Hardening

- Upload limits: done for HTTP request bodies and decoded media payloads.
- Socket deadlines: done for request reads and response writes, with package
  profile controls and release-audit limits.
- Request rate limiting: done with `server.rate_limit_requests`,
  `server.rate_limit_window_ms`, and a bounded client-bucket store.
- Request framing: done for duplicate length validation, transfer-encoding
  rejection, and bounded header size.
- Response headers: done for MIME sniffing, frame embedding, referrer, and
  cross-origin resource controls, a constrained content security policy, and
  disabled browser permissions for camera, microphone, geolocation, payment,
  and USB access.
- Outbound application HTTP: done with a fail-closed `network.allowed_hosts`
  policy. `Http.post` accepts only exact configured `host:port` entries and
  rejects schemes, credentials, paths, unlisted targets, malformed paths, and
  oversized bodies before opening a socket.
- Model and peer HTTP: started with exact host-port validation, 15-second read
  and write deadlines, and bounded eight-megabyte request and response bodies.
- Media validation: started with base64 data URL and MIME allowlist checks.
- Static media serving controls: started by confining `Response.file` to
  `media/`.
- Structured logs: started with per-request JSON logs containing the method,
  path without query data, response status, and response bytes. Request bodies,
  query values, and credentials are not logged by this boundary.
- Metrics: started with low-cardinality Prometheus-compatible `GET /metrics`
  request, status-class, byte, uptime, and active-job gauges. Metrics and peer
  diagnostics require the environment-backed `OOX_SERVER_ADMIN_TOKEN` through
  `X-Oox-Admin-Token`; without it those built-in routes are unavailable.
- Health checks: done for built-in `GET /health` fallback on served apps.
- Error boundaries: started with controlled JSON responses for malformed
  request lines, oversized request bodies, and route handler failures. Internal
  route errors use a fixed public message and do not expose implementation
  details to clients.
- Crash recovery.
- Secrets and profile configuration: started with package `profile`, `set`,
  `active_profile`, and environment-backed `secret` directives.

Acceptance check:

```sh
./bin/oox doctor
./bin/oox serve
./bin/oox test
```

## Gate 5: Multi-Server Runtime

- Service discovery: started with persisted `Service.advertise`,
  `Service.discover`, `Service.peers`, `Service.registry()`, `GET /peers`,
  and `GET /peers/health`, with validated service names and exact peer
  `host:port` addresses.
- Peer delegates: started.
- Health checks: started with `[peer health]`, `Service.check(name)`, persisted
  health cache fields, and a 30-second configurable freshness lease before a
  healthy routing policy can select a peer.
- Routing policies: started with `Service.route("first-healthy")` and
  `Service.route("first")`, plus healthy-peer `Service.route("round-robin")`.
- Retry policy: started with `[peer send:body:retries:]`.
- Message routing: started with direct peer sends.
- Distributed job notifications: started with peer job routing delegates for
  accepted, completed, and failed outcomes.

Acceptance check:

```sh
./bin/oox test
```

## Gate 6: Developer Experience

- Formatter: started with package-aware `./bin/oox fmt` and `./bin/oox fmt --check`.
- Better diagnostics: started with package file, line, column, and stage
  reporting.
- Stack traces: started with runtime call chains for command failures and route
  handler failures.
- Docs generator.
- Test runner expansion.
- Language server foundation: started with `./bin/oox lsp-info` and
  `./bin/oox lsp --stdio`, including full-document and range-based sync,
  diagnostics,
  formatting, document symbols, workspace symbols, definition, hover, and
  completion, workspace diagnostics, semantic tokens, typed hover details, and
  completion ranking.
- Project templates: started with `./bin/oox new`.

Acceptance check:

```sh
./bin/oox lsp-info
./bin/oox lsp --stdio
./bin/oox docs
./bin/oox test
```

## Gate 7: Release Hardening

- Benchmark suite: started with `./bin/oox bench` and release-attached CSV
  reports for lex, parse, typecheck, and bytecode timings.
- Load tests: started with `./bin/oox load-test`, package-configured target,
  request paths, request counts, and CSV timing report.
- Release artifacts: started with package release manifest, benchmark report,
  load-test report reference, security report reference, install manifest
  reference, and runtime boundary reference.
- Install script: started with `scripts/install-oox.sh` and `./bin/oox install`.
- Install manifest: started with installed command, launcher, package identity,
  runtime boundary, and release report paths in each install image.
- Versioned runtime boundary: started with package and command version metadata
  in `build/runtime-boundary/`.
- Security review checklist: started with `./bin/oox security-audit`, release
  gating, required limit checks, secret reference checks, media/request limit
  consistency, supported model dependency checks, and report output in
  `build/security/`.
- Release audit: started with `./bin/oox release-audit`, manifest field
  checks, report existence checks, zero-failure load report checks, security
  report checks, install manifest checks, runtime boundary checks, and editor
  metadata checks.

Acceptance check:

```sh
./bin/oox bench
./bin/oox load-test
./bin/oox security-audit
./bin/oox install
./bin/oox release
./bin/oox release-audit
```
## HTTP Framing Migration Boundary

The standalone language-owned `HttpBodyFraming` policy now has bounded field
admission and tests for duplicate/invalid lengths, transfer-encoding rejection,
UTF-8 byte ceilings, and transactional failures. Its package harness executes
compiler-produced bytecode. It does not replace the live Rust request reader or
parser; server migration and production acceptance remain incomplete. The full
contract and remaining gates are in `docs/http-body-framing.md`.

The incremental `HttpRequestFraming` library now consumes raw octets, preserves
duplicate fields, and checks CRLF, exact head/line ceilings, and body completeness
at EOF. It requires exactly one case-insensitive Host field and validates bounded
URI-host syntax in `runtime/http-host.oox`. It is not yet wired into the listener.
Target/authority routing policy, non-ASCII
header compatibility, I/O/deadlines, and full production conformance remain
gates; see `docs/http-request-framing.md`. Its implementation also closes native
carriage-return lexing and compiler selector member-chain discrepancies, with
focused regressions.

Host implementation exposed compiler omissions in borrowed function signatures,
function calls inside message arguments, and nested self-field assignments.
These now have focused fixtures. Regular code-generation errors are returned
directly, not wrapped as bytecode modules; generic sources now share this path.
Full compiler self-hosting and production acceptance remain
separate open gates.

### Generic Compiler Validation

Generic sources now share the regular `bytecodeText:` validation and emission
pipeline. The obsolete fallback was removed: it previously bypassed syntax,
static/function argument, returned-call, and condition validation and wrapped
code-generation errors as bytecode modules. Supported generic syntax still
passes the token-level support gate. The raw-character generic prefilter was
removed; a `<` inside a string or comment cannot select an unchecked path.

Three negative package fixtures require exact `compiler-error` results for a
wrong static argument type, a wrong function arity, and a wrong field-assignment
type. The compiler-artifact engine regression executes the compiler's own emitted
bytecode against those fixtures and compares complete returned diagnostics.
Existing valid generic Result/import execution remains covered. This closes a
validation-path discrepancy, not complete generic substitution, bounds checking,
monomorphization, ownership parity, full self-compilation, or native-host removal.

Enabling validation on the compiler's own source exposed an instruction-budget
regression. A per-declaration local-type cache now memoizes known and unknown
lookups, resets on scope changes, and bounds alias-cycle recursion. Its regression
compares cached and uncached inference across reused names, aliases, literals,
static initializers, and misses, and checks reduced repeated-lookup work.
Duplicate String/Number static checks were removed without removing their general
type/arity validation. Function-call scope construction is deferred until needed,
and returned-call validation reuses the signature it already found. Compiler
instruction limits are unchanged; full executable-bootstrap verification is
required, not a profiling run that isolates individual phases.

Before the lookup optimizations below, the engine suite passed 329 tests, the CLI
suite passed 64 tests, and all 81 package sources typechecked. The package
harnesses passed 249 checks, but the package
test command failed its final executable-compiler self-reproduction gate:
the compiled compiler exceeds the unchanged 50,000,000-instruction budget during
message-arity lookup while emitting its own class bodies. A selective message
cache invalidation experiment was removed after it increased compilation work
for larger runtime programs. Release acceptance remains open; these results do
not establish a new verified release or a Rust-free runtime.

Message-arity lookup now constructs its prefix once and checks cursor exhaustion
inside the scan instead of calling a helper for every entry. Exact-match cache
entries are retained across declaration publication: the catalog is append-only,
and an existing first exact match cannot change. Misses and prefix matches are
invalidated only when publication could affect their selector; both caches reset
at module start. The transient cache is checked first, so warmed builtin lookups
do not scan the growing exact cache. Regression
tests cover first duplicate precedence, exact-over-prefix precedence, unrelated
selector publication, stale misses/prefixes, and module reset. This does not
replace lookup with an unchecked result or increase either bootstrap budget.

Local-type inference now indexes the first initializer for each name during the
existing declaration-scope scan. Each index entry stores only the four-token
prefix inspected by expression-type inference, not a copy of the remaining
source. Indexed inference is compared with the original scanner for literals,
aliases, static calls, unknown names, shadowed declarations, and scope reuse.
A separate cycle regression bounds recursion. First and repeated misses in a
2,000-token scope must use less than one
tenth of the scanner's instructions. The bytecode pipeline also reuses earlier
static argument checks during condition validation; standalone semantic
validation still performs those checks itself. Named condition calls retain
their full checks, including the eight-argument ceiling. Compiled-VM comparisons
cover argument-type and arity errors, nine-parameter rejection, non-Bool
conditions, and valid conditions.

Diagnostic compiled-VM phase measurements fell from about 61.4 million to 56.3
million instructions across lexing, validation, and emission. Those measurements
reset counters between phases and exclude module/debug wrapping; they are not
continuous-bootstrap acceptance. At that stage, package self-rebuild failed at
50,000,000 instructions in cached selector lookup. Checking transient hits first
and selectively invalidating transient entries preserves warmed builtin hits
across unrelated publication. A regression grows the exact cache by 100 entries
and requires unchanged instruction cost for a warmed transient hit, then checks
retained/new record framing. The latest package self-rebuild and `oox release`
still fail at the same limit during class-body emission. Before retaining the
named-call ceiling checks, the sampled stop was
`bytecodeKnownField:field:classes:names:`; with those checks retained, both commands
stop in `skipBlock:`. These samples do not prove completion of any emission phase.
Field metadata and repeated block scans remain optimization targets. Release
acceptance remains open. The temporary profiling
test was removed; no production instruction or deadline limit was increased.

Final verification for this optimization batch (2026-10-02): the serial engine
suite passes 331 tests, the CLI suite passes 64 tests, all 81 package sources
typecheck, and formatting/diff checks pass. All 249 package harness checks pass,
but `oox test` exits unsuccessfully at the executable-compiler self-rebuild gate.
`oox release` exits unsuccessfully during compiler artifact building, and
`oox release-audit` reports six failures in release digest, benchmark/load
freshness, runtime boundary, install manifest, and editor metadata. No new
release, isolated install verification, full compiler-in-child reproduction, or
zero-Rust production acceptance is established by this batch.

### Current-Class Field Lookup

The `.oox` compiler now indexes the current class's field types and retains four
recent successful field validations. Keys include the class name; unknown fields
are never cached. Module initialization clears both the index and validation
caches. Opening a class seeds the index from the append-only field catalog,
preserving first-match precedence even when a class name or field is repeated.
The original catalog scanner remains available for other classes and as a
differential reference. Bool-condition and assignment validation use the index.

Compiled-VM regressions compare indexed results with the original catalog for
duplicates, repeated classes, missing fields, and module reset. A catalog with
300 unrelated entries requires indexed lookup to use less than one quarter of
the original scanner's instructions. Alternating between four warmed fields
must likewise use less than one quarter of cold validation instructions; a
fifth field evicts the oldest entry, and changing classes must not reuse it.
These are instruction-count checks, not total physical-memory guarantees.

The direct executable compiler self-rebuild still exceeds the unchanged
50,000,000-instruction limit, with the latest sample in `bytecodeBody:`. A change
in the sampled stop location does not prove phase completion. Full bootstrap,
release acceptance, and native-provider removal remain open.

Fresh verification on 2026-10-02: the release binary builds, all 64 CLI tests
pass, all 81 sources typecheck, and formatting/diff checks pass. All 249 package
harness checks pass, but the complete `oox test` command fails at compiler
self-rebuild. `oox release` fails during compiler artifact building at the same
budget and sampled location. The final release audit reports six failures:
release package digest, benchmark freshness, load freshness, runtime boundary,
install manifest, and editor metadata. The serial full engine suite passes
333 tests with zero failures (489.82 seconds). These results verify the field
lookup changes against the suite, not full bootstrap or production acceptance.

Next target: class and branch emission recreate cursors and call `afterBlock:`
after emitting the same bodies. Any traversal change must preserve nested-block
boundaries, trailing tokens, malformed-input diagnostics, local scope, and exact
compiler output, then pass continuous self-reproduction at the existing budget.

### Class-Message Cursor Reuse

Class-message traversal now advances its existing cursor with `skipBlock:` after
an initializer or emitted method. It no longer copies the remaining tokens into
a new cursor solely to skip that body. Message emission does not mutate this
cursor. A compiled-VM regression checks nested initializer/method bodies,
constant-pool values, multiple methods, trailing function tokens, truncated
blocks, and retention of the original token buffer. This removes repeated
cursor reconstruction; it does not remove the block scan itself.

The direct compiler self-rebuild still exceeds 50,000,000 instructions, sampled
in `skipBlock:`. No budget was increased and no native provider was added or
removed. Continuous executable bootstrap and release acceptance remain open.

Verification on 2026-10-02: all 334 serial engine tests and 64 CLI tests pass;
the native release binary builds; all 81 package sources typecheck; formatting
and diff checks pass. All 249 harness checks pass, but `oox test` fails at the
executable compiler self-rebuild. `oox release` fails during compiler artifact
building at the same instruction limit and sampled location. Release audit
still reports six failures (release digest, benchmark/load freshness, runtime
boundary, install manifest, and editor metadata). No fresh accepted release or
zero-Rust completion follows from these results.

### Statement-Scan Work

Statement emission, semicolon collection, and block collection now test cursor
exhaustion directly instead of sending a compiler helper message for every
token. Block depth and entry state are local to the collector; the two unused
compiler fields were removed. EOF and closing-brace exits still restore the
enclosing local scope. The general exhaustion helper remains for other callers.

The compiled-VM regression covers empty input, semicolon boundaries, while
blocks, nested if/else blocks, truncated blocks/statements, trailing tokens,
and local-scope restoration. A 2,000-token block scan fell from 58,147 to 50,128
VM instructions (about 14%); its regression ceiling is 52,000. This measures
scanner work, not total compilation time or successful continuous bootstrap.

Direct compiler self-rebuild still exceeds the unchanged 50,000,000-instruction
budget, sampled in `cachedBytecodeMessageArity:entries:`. An experimental exact
arity JSON index was removed: existing `Json.string` rejects missing keys,
so an unchecked read cannot preserve cache-miss behavior. No Rust-only lookup
provider was added. A miss-safe language-owned lookup remains a future target.

Verification on 2026-10-02: all 335 serial engine tests and 64 CLI tests pass;
all 81 sources typecheck; the native release binary builds; formatting and diff
checks pass. All 249 package harness checks pass, but the complete `oox test`
command fails at executable compiler self-rebuild. `oox release` fails during
compiler artifact construction at the same budget and sampled location. The
release audit reports six failures in release digest, benchmark/load freshness,
runtime boundary, install manifest, and editor metadata. These results do not
prove full bootstrap, a fresh accepted release, or zero-Rust readiness.

### Exact-Arity Buckets

Exact message-arity cache records are now grouped into `.oox`-selected buckets.
Selectors beginning with `bytecode` use the first character after that prefix;
other selectors use their first character in a separate namespace. Full selector
comparison inside each bucket preserves collisions and first-match precedence.
Bucket names are checked before reading JSON, so a missing bucket remains a
cache miss rather than a throwing `Json.string` read. Transient misses/prefix
matches retain their existing selective invalidation, and all bucket state
resets at module initialization. No native provider API was added.

A compiled-VM regression populates 250 colliding `bytecodeAlpha` selectors plus
an isolated `bytecodeZulu` selector. The isolated warm lookup fell from 4,804 to
136 instructions, with a regression ceiling of 500. Tests cover colliding
selectors with different arities, missing buckets and keys, empty selectors,
the zero-arity prefix-only selector `bytecode`, and module reset. Existing
duplicate, prefix-invalidation, and warmed transient-hit regressions still pass.
This is not a constant-time map: bucket membership and colliding records are
still scanned, and adversarial collisions retain linear worst-case work.

The direct executable compiler self-rebuild still exceeds the unchanged
50,000,000-instruction budget, sampled in `skipBlock:`. The sampled stop does
not prove completion of class emission or any later phase. Full bootstrap and
release acceptance remain open.

Verification for exact-arity buckets on 2026-10-02: all 336 serial engine tests
and 64 CLI tests pass, all 81 sources typecheck, the native release binary
builds, and formatting/diff checks pass. All 249 package harness checks pass;
the complete `oox test` command still fails at executable self-rebuild.
`oox release` fails during compiler artifact construction at the same limit
and sampled `skipBlock:` location. Release audit reports six failures in
release digest, benchmark/load freshness, runtime boundary, install manifest,
and editor metadata. No fresh accepted release or zero-Rust completion is
established.

### Emitted Body Tails

Body emission now records the tokens after its closing brace as a compiler
result. `if`, `else`, and `while` emission snapshot that result immediately
instead of rescanning the emitted body with `afterBlock:`. Each parent body
records its own tail after nested emission returns. Empty and exhausted bodies
clear the result; module initialization resets it. Raw empty-token early exits
retain a scanner fallback. Class traversal still scans method boundaries.

A compiled-VM regression executes nested if/else and loop output, checks empty,
nested, and truncated body tails, and verifies module reset. Emitting a branch
with 200 print statements fell from 110,479 to 90,837 instructions (about 18%);
the regression ceiling is 95,000. The test uses the established 64 MiB native
compiler-test stack; production VM instruction and call-depth limits are not
increased. This measures branch emission, not total compilation or peak memory.

Direct executable compiler self-rebuild still exceeds the unchanged
50,000,000-instruction limit, sampled in `hasNextLookupToken` during call-arity
scanning. A changed sampled location does not prove emission completion or
bootstrap acceptance. No native provider was added or removed.

Verification for emitted body tails on 2026-10-02: all 337 serial engine tests
and 64 CLI tests pass; all 81 sources typecheck; the native release binary
builds; formatting and diff checks pass. All 249 harness checks pass, but the
complete `oox test` command fails at executable compiler self-rebuild.
`oox release` fails during compiler artifact construction at the same limit
and sampled call-arity scanning location. Release audit reports six failures
in release digest, benchmark/load freshness, runtime boundary, install manifest,
and editor metadata. No fresh accepted release, isolated install acceptance,
full compiler-in-child self-reproduction, or zero-Rust readiness is established.

### Single-Pass Initializers

Initializer collection now owns a local class cursor. Each initializer emitter
returns only its own block, and collection resumes from the emitted body tail;
method bodies are skipped in place. Previously the emitter recursively collected
the rest of the class, and its caller collected that same remainder again.
Clearing the body tail before each initializer prevents truncated declarations
from reusing a previous result.

The compiled-VM regression checks class boundaries, nested skipped methods,
empty and truncated input, parameter metadata, and exactly-once emission. Its
raw two-initializer scanner fixture emitted three blocks before the fix and
two afterward; this is not a claim of language-level constructor overloading.
A class with one initializer and 200 skipped methods fell from 94,319 to
43,325 instructions before adding the defensive tail reset. The regression
ceiling is 46,000. No execution budget or native provider changed.

Executable compiler self-rebuild still exceeds the 50,000,000-instruction
budget, sampled in `bytecodeIf:`. All 338 serial engine tests, 64 CLI tests, 81-source
typechecking, native release build, and formatting checks pass. All 249 package
harness checks pass, but the whole test command fails during self-rebuild.
Release fails during compiler artifact construction; the subsequent release
audit reports six failures. No fresh release or Rust-free acceptance is implied.

### Call-Arity Cursor Checks

Call-arity collection and its nested message/function argument scanners now
check cursor exhaustion directly instead of calling `hasNextLookupToken` for
each token. Argument counts, member-chain handling, bounded arity saturation,
truncated-input behavior, and cursor advancement are unchanged. No native
provider, execution budget, or call-depth limit changed.

A compiled-VM regression covers 2,000 nested message brackets and function
parentheses, ordinary literals, chained fields, empty input, truncation, and
nonzero starting counts. Message scanning fell from 130,192 to 118,181
instructions; function scanning fell from 140,242 to 128,231. Regression
ceilings are 120,000 and 130,000 respectively. These are scanner measurements,
not whole-compiler throughput or peak-memory measurements.

Direct executable self-bootstrap remains over the unchanged 50-million
instruction limit, sampled in nested static-call emission. This does not
establish class-emission completion or an accepted compiler artifact.

Verification on 2026-10-02: all 81 tests selected by the `compiler_` filter
pass (258 engine tests were not rerun in this batch), all 64 CLI tests pass,
all 81 sources typecheck, the native release build succeeds, and formatting
and diff checks pass. All 249 harness checks pass; the whole package command
and release compiler-artifact construction fail at self-rebuild's unchanged
instruction limit. Release audit reports six failures. The prior full engine
run passed 338 tests before this scanner change; no fresh full-suite or release
acceptance is claimed for this batch.

### Fused Arguments And Declaration Tails

Call argument emission now iterates with a local saturated arity count and a
local output buffer. Nested calls publish their results before the parent
publishes its own count, so child arities cannot replace parent arities. Known
argument forms no longer require a second counting scan. Raw unsupported
function/member forms retain the old count scanner as a compatibility fallback.
The result fields reset at module initialization. Regression coverage checks
eight arguments, literals, function values, nested functions, unsupported raw
forms, truncation, constant and inline-string emission, and executed nested
`String.concat` output. The 20-level nested-call fixture dropped from 82,138
to about 44,567 instructions before the defensive result-copy adjustment;
its final regression ceiling is 47,000.

Method collection resumes from the emitted body tail, cleared before each
method; class collection resumes from the method collector's remaining tokens.
Missing opening braces retain the old class scanner fallback. Adjacent classes,
nested method bodies, truncated declarations, and trailing functions are
covered. A 40-method/two-class fixture fell from 48,300 to 33,123 instructions,
with a 35,000 regression ceiling.

The direct `vm-bootstrap compiler/ooxc.oox` command now exits successfully
under the unchanged 50-million-instruction limit and 256-call-depth profile.
That command executes the emitted compiler but does not compare its returned
string with the persisted artifact; exact reproduction and full release
acceptance require the stronger compiler artifact verifier. No native provider
was added or removed, and language-owned ScalarVm self-reproduction remains a
separate gate.

Verification on 2026-10-02: the complete package test command passes all 249
harness checks and executable self-rebuild. All 341 serial engine tests pass
on a fresh final run. An earlier traversal regression expected the old cursor
buffer identity; its updated tail-buffer assertion passes without removing the
emission, constants, nested/truncated-body, or remaining-token checks.
`oox release` completes, including
exact persisted compiler and package-bytecode reproduction, compiled hello and
clock/ID execution, and installed launcher execution/self-reproduction/host ABI
checks from an isolated directory. Native release build, 64 CLI tests,
81-source typechecking, formatting, and diff checks pass. A fresh compiled HTTP
smoke reports six requests and zero failures; subsequent release audit reports
zero failures. The native host still supplies runtime providers.

The separate `runtime-compiler-self-probe.ooxh` gate fails at its unchanged
500-million parent-instruction limit in `replaceRecord:records:value:` during
ScalarVm buffer-record updates. Its child limit remains 50 million and the
deadline remains 180 seconds. Host-backed compiler self-reproduction does not
prove language-owned VM self-reproduction, native-provider removal, or full
production readiness.

### Native UTF-8 Strings

The direct native backend now admits immutable UTF-8 strings, with
language-owned JSON literal decoding, static scalar data, and once-only module
constant initialization. Generated operations cover concat/equality/prefixes,
Unicode scalar ordering and conversion, scalar/line views, identifier/digit and
whitespace predicates, Number-to-String conversion, and length-aware output.
NUL does not truncate strings or output. Slices and returned/local aliases
retain stable arena bytes.

Strings use a bounded 16 MiB process-lifetime arena and an 8 MiB composition
ceiling; literals have a 1,048,576-scalar decoding ceiling. There is no arena
reclamation yet. The native operand/local banks are shared and bounded; each
function reuses one argument array and fixed binding map rather than emitting
body-sized C stack storage. The emitter consumes one body cursor and buffers
generated instructions without repeated prefix rebuilding. Runtime helpers
and backend sources use sibling imports; import confinement was not relaxed.

Address/undefined-behavior-sanitized differential tests cover 275 strings,
Unicode/control/NUL/CRLF boundaries, surviving aliases, arena/composition
failures, invalid scalars, malformed JSON strings, and exact UTF-8 output
admission followed by rejection. The standalone string example generates an
HTML fragment from an empty environment on macOS. Compiler self-reproduction,
objects/collections, memory reclamation, OS providers, native server execution,
Linux evidence, model/staging/resource acceptance, and native installation
remain open.

Local acceptance on 2026-10-02: 357 engine tests and 64 CLI tests pass (one
cost-profile diagnostic remains ignored); 96 sources typecheck and 269 package
checks pass. Fresh release, exact compiler/package bytecode reproduction,
isolated installed-bundle reproduction/host ABI, security and release audits,
format checks, and a six-request compiled HTTP smoke pass. Both native samples
are rebuilt with `cc -O2`, run from `/private/tmp` with an empty environment,
and link only `libSystem`. The HTTP smoke skips model hydration and does not
establish AI or staging acceptance. The backend differential test gives each
independent emission a fresh VM execution budget, excluding external C
compilation time without widening runtime limits.

### Native Checked Integer Parsing

The generated native profile now supports `Number.parse` and `Number.parseOr`
with checked unsigned accumulation and exact signed 64-bit endpoints. Optional
ASCII signs and leading zeros are accepted; whitespace, Unicode digits,
trailing NUL, empty/sign-only input, and overflow are rejected. `parseOr`
validates the fallback kind even for valid text, and returns that fallback only
for invalid spelling. Parsing charges scanned bytes against the native
instruction/deadline budget without allocating arena storage. The compiler-owned
backend emits this implementation directly; no Rust parser is linked into the
generated executable. Compiler/emitter execution still uses the Rust host.

Focused differential and sanitizer coverage plus the packaged string example
exercise the native operations. Memory reclamation, object/collection storage,
compiler OS adapters/self-reproduction, native server execution, and broader
production resource/staging/platform gates remain open.

Local verification on 2026-10-02: 357 engine tests and 64 CLI tests pass (one
cost-profile diagnostic ignored), 96 sources typecheck, and all 269 package
checks pass. Fresh release, exact compiler/package bytecode reproduction,
isolated installed-launcher execution/reproduction/host ABI, security and
release audits, format checks, and the six-request compiled HTTP smoke pass.
The refreshed string sample produces seven expected lines from `/private/tmp`
with an empty environment, including `-9223372036854775808` and fallback `73`;
both native samples link only `libSystem`. Model hydration was skipped, so
the HTTP smoke does not establish model, staging, or native-server acceptance.

### Native Reclaimable String Storage

The generated native profile now replaces its process-lifetime bump arena with
bounded, non-moving mark/sweep storage. Constants, active operand/local entries,
and arguments for calls in progress are roots. Views preserve backing-allocation
identity; returned values become rooted before another allocation can occur.
Unreachable blocks are reclaimed and adjacent free blocks coalesce. Allocation
and descriptor exhaustion both trigger one collection/retry. Collection and
metadata scans consume the existing instruction/deadline budget. The byte heap
remains 16 MiB, individual compositions remain capped at 8 MiB, and at most
65536 allocation/free-block descriptors exist. This supersedes the earlier
native milestone's no-reclamation limitation, not the Rust VM's object storage.

Sanitized differential coverage keeps local/returned slices, pending operand
values, and constants alive while allocating over 150 MiB cumulatively. A
70000-allocation test forces descriptor reuse before byte exhaustion, and
live-heap/composition failures remain covered. The packaged native storage
sample prints `A`, `A`, and `reclaimed` after both workloads. CI includes it
for macOS/Linux; an actual completed Linux run is still required.

Fragmentation may reject allocations despite adequate total free space;
views pin entire backing allocations. Physical-memory/performance acceptance
for compiler-scale work and the server, objects/collections, compiler OS
adapters/self-reproduction, native server/installation, and model/staging gates
remain open. A local macOS `/usr/bin/time -l` run of the optimized storage sample
reported a maximum resident-set-size field of `20627456` and peak-memory-footprint
field of `20201904`; this is machine/workload evidence, not a production limit
or platform-wide acceptance result.

Local acceptance on 2026-10-02: 357 engine tests and 64 CLI tests pass (one
cost-profile diagnostic ignored); 97 sources typecheck and 271 package checks
pass. Fresh release, exact compiler/package bytecode reproduction, isolated
installed-launcher execution/reproduction/host ABI, security/release audits,
format checks, and a six-request compiled HTTP smoke pass. All three native
samples are rebuilt with `cc -O2`, run from `/private/tmp` with an empty
environment, and link only `libSystem`. Model hydration was skipped; no AI,
staging, Linux, Rust-free compiler, or native-server acceptance is claimed.

### Native Backend Regeneration

The native backend now emits the complete compiler C within the existing
80-million instruction / 2 MiB stdout compiler profile, without changing memory,
stack, local, depth, table or deadline ceilings. An uninstrumented binary emits
1349684 bytes exactly matching the preceding compiler C. A separate diagnostic
build measures 72747298 charged instructions for that successful workload.

The measured hot paths were interpreted full-table lookup, repeatedly scanning
constants, and copying the accumulated C output. Ordered name buckets retain
first-match numbering, with the original linear semantics for CR/LF-containing
tables and empty queries. Parameter and constant initialization use one cursor;
top-level C assembly uses `TokenBuffer.text`. Regression cases compare indexed
and linear results for duplicates, misses, empty records, NUL, Unicode and CR/LF
records. Existing native sanitizer/conformance coverage exercises emitted code
and rejection behavior.

`scripts/native-bootstrap-verify.mjs` builds explicit compiler/driver C seeds
with `cc`, then uses only those native binaries to compile the current compiler
and backend sources, compare persisted bytecode, regenerate both C files exactly,
build the regenerated binaries, and repeat bytecode/C equality checks. Every
native invocation uses an empty environment, isolated temporary directory,
explicit grants and the unchanged compiler profile. The current driver artifact
is 130110 bytes; the compiler artifact remains 560122 bytes. Initial seed
generation still uses the host bootstrap path. This is native regeneration
closure, not a claim that initial seeds, native package/install/server/AI
migration, physical-resource acceptance or Linux/staging gates are complete.

Verification on 2026-10-03: the native regeneration verifier passes both
generations. The full engine suite passes 377 tests and 64 CLI tests, with one
ignored diagnostic. Focused ASan/UBSan and optimized native tests pass; both
full compiler and driver C emissions also match exactly under a sanitized
native emitter, with no diagnostics (`ASAN_OPTIONS=symbolize=0` avoids the
empty-environment symbolizer warning). Both
profiling-script tests pass. All 103 sources typecheck and 283 package checks
pass. Fresh release verifies exact compiler/package reproduction and isolated
installed-launcher execution, self-reproduction and host ABI. Security audit
reports zero warnings; final release audit, formatting and diff checks pass.
The compiled host HTTP smoke completes six requests with zero failures, with
model hydration skipped. Native driver linkage lists only libSystem. These
results do not close physical-resource, native install/server/AI or
cross-platform/staging acceptance.

### Native Function Values and Constructor Statements

Named `.oox` function values now lower through `push_function` instead of being
rejected by the native backend. Forward references resolve to checked numeric
module identities. Parameters, returns, locals and object fields retain traced
display-name storage; Unicode/escaped/long names and the 512-function boundary
have native coverage. Complete output envelopes are checked before writing,
including the exact 64-KiB boundary and the next reference's rejection.
See [the function-value contract](native-c-backend.md#function-values).

The callback collection probe exposed a compiler defect: standalone keyword
constructors were silently omitted. They now emit real initialization followed by
`pop`, reuse existing argument/arity lowering, continue correctly through loops
and conditionals, and preserve class-name shadowing by local parameters. The
5,000-object callback probe now contains checked allocation instructions; removing
function-name tracing deliberately produces incorrect output under ASan/UBSan.
Source/bytecode/native fixtures check constructor side effects, and installed
commands reject missing constructor arguments before creating artifacts.

Local verification on 2026-10-03 (macOS ARM64): 389 engine tests and 64 CLI tests
pass, with two optional diagnostics ignored; all 72 native-script tests pass.
Full release verification passes 296 package checks across 113 sources (853,406
bytes), exact compiler/package reproduction, benchmarks and isolated installation.
A fresh compiled Rust-host smoke completes six requests with zero failures and
model hydration explicitly skipped. The full engine rerun was isolated from
package execution after one concurrent mock-model test failure; that test and the
entire serial rerun pass. No runtime/model behavior was changed to hide the failure.

The unchanged combined-entry gate admits 49,860,462 instructions and 713,761 output
bytes, leaving 139,538 instructions below 50,000,000. The new compiler image is
`build/install/native-callback-values-2026-10-03`. All 20 native regeneration
stages from explicit C seeds pass, including exact combined-entry regeneration;
relocated installed commands and ordinary/sanitized function-value execution pass.
All three HTTP corpora and 35 native driver wire transactions pass against this
image, including 16 routing transactions under sanitizers and the unchanged
cumulative output ceiling. Current source/image-bound evidence is retained in
`build/native-bootstrap-verification.json`, `build/native-command-verification.json`,
`build/native-http-framing-verification.json` and `build/native-tcp-verification.json`.

This is a callback-value prerequisite, not indirect invocation or callable
`Api.get:use:` completion. Native Request/Response handler integration, long-lived
resource scopes, production `serve`, remaining AI/providers, Linux/staging and
physical-resource acceptance remain open. The installed package CLI still uses
Rust; production readiness and zero-Rust completion are not claimed.

### UTF-8 Request Decoding

The shared bootstrap request decoder now percent-decodes into octets before
converting the result to UTF-8. Previously, `%` followed by a non-ASCII character
could slice inside a UTF-8 character and panic request processing; valid raw and
percent-encoded Unicode was also corrupted by byte-to-character conversion.
The regression test reproduced the panic on `%` followed by U+20AC before the fix.

Query keys/values, form keys/values and captured route parameters share this
decoder. Valid UTF-8 is preserved, `+` retains its existing space semantics,
malformed/truncated escapes remain literal, and decoding happens once (`%252F`
becomes `%2F`, not `/`). Invalid decoded UTF-8 uses replacement characters rather
than panicking. Embedded NUL handling and route/path validation are unchanged;
decoding is not a filesystem authorization or canonicalization step.

Focused tests cover all 256 escaped octets in upper/lower-case hex, mixed Unicode
and malformed escapes, multi-octet UTF-8, invalid/truncated sequences, duplicate
keys and single-pass decoding. Source and bytecode API handlers are checked for
identical query/form/route-parameter results and successful recovery on subsequent
requests. This is bootstrap HTTP hardening, not migration of URI decoding into
the native `.oox` server. Native typed callback signatures and public
Api/Request/Response integration remain open.

Verification on 2026-10-03: 392 engine tests and 64 CLI tests pass, with two
optional diagnostics ignored; all 72 native-script tests pass. A temporary
compiled API served six regression/recovery POST requests with exact UTF-8
response bodies and byte-counted Content-Length, including the formerly crashing
input. The package's separate six-request compiled load smoke also passes with
zero failures; model hydration was skipped and both listeners were stopped.
The first release attempt failed at an ONNX executor `recursive_mutex` crash
during doctor. A fresh doctor run passed without changing or bypassing the
executor; that intermittent failure remains a reliability concern.
The complete release retry subsequently passed all 296 package checks over
113 sources (857,098 bytes), exact compiler/package-bytecode reproduction,
benchmarks and isolated installed-launcher execution/self-reproduction/host-ABI
verification. Final release audit passes. No checks, limits or model requirements
were bypassed. The existing
native image's integrity was rechecked; no new native bootstrap image was needed
or regenerated for this Rust-host-only change.

### Checked Indirect Function Invocation

Function values now execute through `invoke`, `invoke:` and repeated `with:`
messages in source, bytecode and generated native C. Native dispatch uses a
checked module-local identity and immutable function table; it verifies selector
shape, selector arity and target bounds before entering the callee's existing
arity/depth/frame path. Callback boundaries do not reset instruction or output
budgets. Arguments remain collector roots during nested allocation.
See [the invocation contract](native-c-backend.md#function-values).

The expanded fixture checks stored callbacks, zero/two-argument calls, direct
function bindings, bare function returns, reassignment, parameter shadowing, and
a dynamically allocated String retained during 5,000 allocations inside a
callback. The installed-image rejection probe exposed incorrect local loads for
direct function bindings and bare returns; both now reuse the compiler's existing
identifier resolver. Local/parameter bindings still take precedence over global
functions. A declared class named `Function` retains normal class-message typing.

The expanded combined entry initially exceeded the unchanged 50,000,000 limit.
The compiler now avoids resetting a library-main skip flag for every token and
does not test declaration keywords on identifier tokens in static-call scanning.
Existing cross-function/message/initializer diagnostic tests and a repeated-main
normalization case cover these changes. Final fixed-limit admission is 49,781,298
instructions and 718,363 output bytes (absolute-path debug metadata), leaving
218,702 instructions. The larger diagnostic run was investigation, not acceptance.

Final verification on 2026-10-03 (macOS ARM64): 390 engine tests and 64 CLI tests
pass, with two optional diagnostics ignored; all 72 native-script tests pass.
Release passes 296 package checks over 113 sources (857,098 bytes), exact
compiler/package-artifact reproduction, benchmarks and isolated installed-launcher
execution, self-reproduction and host-ABI verification. Release audit passes.
A fresh compiled Rust-host smoke completes six requests with zero failures,
model hydration explicitly skipped; the server is stopped afterward.

The final native image is
`build/install/native-callback-invocation-final-2026-10-03`. All 20 exact native
regeneration stages pass from refreshed explicit C seeds. Relocated compile,
bytecode, lower, run, build and compiler self-build checks pass, including ordinary
and ASan/UBSan callback execution and three runtime invocation rejections.
All HTTP corpora and 35 native wire transactions pass, including 16 routing
transactions under sanitizers. Rolling evidence is retained in
`build/native-bootstrap-verification.json`, `build/native-command-verification.json`,
`build/native-http-framing-verification.json` and `build/native-tcp-verification.json`;
source, seed, artifact and image fingerprints are rechecked after release.

`Function` remains erased, with static invocation result `Object`. Owning
arguments move conservatively; borrowed callback signatures, typed function
generics and whole-signature runtime validation are not implemented. Value
operations continue to check kinds dynamically. Native Api/Request/Response
wiring, actual application handlers, long-lived request scopes, remaining
AI/providers, Linux/staging and physical-resource acceptance remain open.
This does not establish production readiness or the full zero-Rust end state.

### Language-Owned HTTP Routing

On 2026-10-03, `runtime/http-router.oox` adds a bounded registry, strict origin-form
target validation, raw path/query separation and segment parameters. Selection
uses case-sensitive methods and first-registration precedence, with explicit
HEAD overrides, GET fallback, automatic OPTIONS, 405/Allow and unsupported-method
501. Registration is transactional with sticky errors; malformed request targets
do not poison later lookups. Detached results preserve parameter isolation.
See [the router contract](http-router.md) for intentionally raw URI semantics and
the remaining callable-handler, decoding and production-admission boundaries.

The actual native transport driver now selects through this policy before
response encoding. The native socket adapter contains no router or URI logic.
Three independently bounded request/response/router corpora match exact output
through relocated installed native builds and ASan/UBSan execution. Routing
coverage includes 80 lookups, 16 invalid targets, 14 invalid registrations, four
invalid profiles, explicit limits, duplicates, precedence, raw URI preservation,
recovery and mutation isolation. The native driver passes 35 ordinary wire
transactions, including 16 routing cases repeated under sanitizers. Existing
framing, peer-reset recovery, connection budgets, cumulative output, deadlines,
handles, installed build/run and UTF-8/NUL response checks remain passing.

Current HTTP/TCP reports match final source hashes and the unchanged compiler
image `build/install/native-lazy-static-scope-2026-10-03`. Compiler/backend sources
are unchanged, so the previous 20-stage regeneration is applicable, not claimed
as rerun here. The full engine/CLI suites pass 389/64 tests, with two diagnostics
ignored; all 72 native-script tests pass. The compiled Rust host smoke completes
six requests with zero failures and hydration skipped.
All 293 package checks pass across 111 sources (850,272 bytes); exact compiler
and package bytecode reproduction and benchmarks pass. The combined-entry
budget is remeasured at 49,732,107 instructions and 711,539 output bytes, leaving
267,893 instructions under the unchanged 50-million ceiling.
Full release passes isolated installed-launcher execution, self-reproduction
and host ABI checks; release audit passes and security audit has zero warnings.

This advances native server policy, not full production readiness or callable
Api/Request/Response migration. Production `serve`, strict URI decoding,
authority/application admission, long-lived CPU/memory scopes, native CLI/AI,
Linux/staging, physical-resource and release-lifecycle gates remain open.

### Language-Owned HTTP Response Framing

On 2026-10-03, `runtime/http-response-framing.oox` replaces hand-written response
strings in the native transport driver. It owns fixed status lines, reserved
framing fields, octet-accurate Content-Length, HEAD body suppression and empty
204 responses. Strict ASCII field validation rejects injection and ambiguous
caller-supplied framing. Explicit body/custom-header/complete-head limits have
sticky diagnostics and transactional field rejection. See
[the response contract](http-response-framing.md).

Separate bounded request/response corpora compile through the relocated installed
native compiler and match exact output in empty environments and ASan/UBSan
execution. Response coverage includes 16 status/HEAD combinations, 44 UTF-8/NUL
body boundaries, 12 rejected field names, 34 rejected values, reserved framing,
exact/one-short head limits, unsupported statuses, repeated encoding, duplicate
Set-Cookie preservation and sticky failure. The native driver passes 19 ordinary
wire transactions; a separate fixture delivers six exact UTF-8/NUL body bytes
with a custom field. HEAD and this binary response also pass sanitizer wire
verification. Existing reset recovery, connection budgets, cumulative output,
deadlines, checked handles and installed build/run checks remain passing.

Current native reports bind the final response/driver sources to
`build/install/native-lazy-static-scope-2026-10-03`. Compiler/backend sources
did not change; the preceding exact 20-stage compiler regeneration remains
applicable, rather than being claimed as a fresh regeneration in this milestone.
Focused packaged checks pass in both conformance and bootstrap execution.
The full engine/CLI suites pass 389/64 tests (two diagnostics remain ignored),
all 70 native-script tests pass and the package suite passes 291 checks across
109 sources (833,887 bytes). Full release verification passes exact compiler and
package artifact reproduction, benchmarks, isolated installed-launcher artifact
execution, self-reproduction and host ABI checks. Release audit passes; the
security audit reports zero warnings. The unchanged combined-entry gate still admits 49,732,107
instructions and 711,539 bytes, leaving 267,893 instructions of headroom.
The compiled Rust host smoke completes six requests with no failures and model
hydration skipped. This is response framing, not full production readiness:
production `serve`, long-lived request CPU/memory scopes, native CLI/AI,
Linux/staging, physical-resource and release-lifecycle acceptance remain open.

### Lazy Static Validation Scope Capture

On 2026-10-03, static-call validation adopts the existing lazy scope pattern
used by function/condition validation. Each declaration boundary is recorded;
the secondary cursor captures its parameters/locals at the first recognized
static call, once per declaration. Unrecognized calls and declarations without
recognized calls no longer build/reset unused local initializer caches.
Arity/type validation and first-error ordering remain intact.

Focused eager-reference comparisons pass across functions, messages,
initializers, repeated/nested calls, reused local names, malformed arity and Tool
diagnostics. A 300-declaration workload drops from 488,729 to 282,635 validation
instructions. The fixed-budget combined-entry gate drops from 49,922,425 to
49,732,107 instructions, with 711,539 emitted bytes. This restores 267,893
instructions of headroom under the unchanged 50,000,000 ceiling, but remains a
tight scalability margin. Expanded diagnostic profiling corroborates the
measurement; it is not used as release acceptance.

The current image is `build/install/native-lazy-static-scope-2026-10-03`.
Fresh 20-stage native regeneration, exact IR/C reproduction, all five installed
commands, self-build/scoped grants/rejection checks, native HTTP corpus and
TCP/recovery/byte-budget/sanitizer checks pass. Engine/CLI tests pass 389/64 with
two diagnostics ignored; all 68 native-script tests and 289 package checks pass.
Compiler/package artifact reproduction and benchmarks across 107 sources
(826,269 bytes) pass. The compiled Rust host smoke passes six requests with no
failures and hydration skipped; the security audit reports zero warnings.
Native reports at that milestone were bound to this image and source state;
the response-framing milestone above refreshes the HTTP/TCP reports.
Full release additionally passes isolated installed-launcher execution,
self-reproduction and host ABI checks. Final release audit, formatting and
diff checks pass.

This is compiler headroom work, not a server migration. Long-lived CPU/memory
request scopes, production `serve`, complete native CLI/AI, Linux/staging,
physical-resource and release-lifecycle acceptance remain open. Image sections
below are historical.

### Native Connection Byte Budgets

On 2026-10-03, `build/install/native-connection-bytes-2026-10-03` adds explicit
`--connection-bytes <input> <output>` grants. Values independently narrow each
accepted connection's successful-byte allowance to 1 through 16777216. Grants
require the server capability and are validated before listener creation.
Input exhaustion returns -4 without reading another byte; oversized writes
return false before sending any part of that call. Exhaustion stays attached
to the handle until close. A new accept starts fresh connection counters,
while cumulative process byte, instruction, output, arena and time limits
remain unchanged. The HTTP driver handles exhaustion by closing without parsing
the status or attempting a response.

Three native fixtures verify exact input, exact output and output preflight
boundaries, sticky failure, and fresh allowances on the next connection. All
three pass under ASan/UBSan with recovery disabled. A separate normal/sanitizer
wire fixture delivers exactly 16 MiB over two accepted connections, then fails
on a third connection's attempted output byte. This is executable evidence that
connection renewal does not reset the process output ceiling. The cumulative
input guard remains implemented but full 16 MiB input-exhaustion wire coverage
is not claimed. Small grants work through both the packaged HTTP driver and
installed `run`; zero-padded and inclusive-maximum values pass, and 17 invalid
grant sets fail before port output. Existing wire/peer-recovery, HTTP corpus,
checked-handle, deadline and sanitizer cases remain green.

Fresh 20-stage native bootstrap, exact IR/C regeneration, all five installed
commands and isolated self-build pass. Engine/CLI tests pass 388/64 with two
diagnostics ignored; all 68 native-script tests and 289 package checks pass.
Full release passes exact artifact reproduction, benchmarks across 107 sources
(825,827 bytes), isolated installation/self-reproduction and host ABI checks.
The six-request compiled Rust host smoke has zero failures with hydration
skipped; release/security audits, formatting and diff checks pass.
Combined compiler admission uses 49,922,425 of the unchanged 50,000,000
instructions and emits 710,984 bytes, leaving only 77,575 instructions of
headroom. Compiler scalability is an increasingly tight remaining gate.

Current native reports bind this image and source state. This is per-connection
byte accounting, not a complete keep-alive request budget or daemon profile.
Production `serve`, long-lived CPU/memory request scopes, typed transport errors,
opaque ownership, concurrency, TLS/IPv6, body storage, native CLI/AI and
Linux/staging/physical-resource acceptance remain open. The process ceiling is
still 180 seconds. Image sections below are historical.

### Native TCP Peer Recovery

On 2026-10-03, `build/install/native-peer-recovery-2026-10-03` adds recoverable
peer failures to the native transport. Connection reads return -3 for reset,
aborted, broken-pipe, disconnected and timed-out peer errors; writes return
false. The failure remains attached to that checked handle until close, and
the next accepted handle starts clean. Aborted pending accepts retry inside the
original deadline. Invalid handles, descriptor/setup/poll errors, unrelated I/O
errors and cumulative resource limits remain fatal. No budgets are reset or
increased, and EOF still permits half-close responses.

The packaged HTTP driver closes a failed peer without parsing the negative
result or attempting a response. Two real-wire recovery fixtures acknowledge
acceptance before RST, then answer a second client in the same native process:
one wraps the actual HTTP driver in a bounded two-connection loop, and one
forces send failure. Sticky read/write failure and generation advancement pass;
both fixtures also pass under ASan/UBSan with recovery disabled and no stderr.
The existing 18 ordinary wire cases and binary sanitizer transaction pass.
These tests do not replace the packaged single-connection driver with a daemon.

Fresh 20-stage native bootstrap, exact IR/C regeneration, all five installed
commands, isolated self-build and scoped grants, compiler rejection checks and
the native HTTP policy corpus pass on this image. The engine/CLI suite passes
388/64 tests (two diagnostics ignored); all 68 native-script tests and 289
package checks pass. The compiled Rust host smoke passes six requests with zero
failures and hydration skipped; the security audit reports zero warnings.
Current native reports bind this image and current source hashes; the TCP report
separately records two ordinary and two sanitizer peer-recovery cases.

The full release passes exact compiler/package artifact reproduction, benchmarks
across 107 sources (824,362 bytes), isolated installed-launcher execution,
self-reproduction and host ABI checks. Combined compiler admission measures
49,891,445 of the unchanged 50,000,000 instructions with 709,974 output bytes,
leaving only 108,555 instructions of headroom; compiler-budget scalability
remains a risk, not an excuse to increase the gate.
Final release audit, security audit, formatting and diff checks pass.

Production `serve` migration, long-lived per-request resource accounting,
complete typed transport errors, opaque ownership, concurrency, TLS/IPv6,
body storage, native CLI/AI and Linux/staging/physical-resource acceptance
remain open. Native execution still has the 180-second process ceiling.
Earlier image sections below are historical.

### Native TCP Transport

On 2026-10-03, the actual `.oox` request/body/Host policies receive raw TCP bytes
through a bounded generated-C POSIX adapter in the fresh image
`build/install/native-tcp-2026-10-03`. The packaged
`runtime/native-http-transport-driver.oox` owns admission and fixed responses;
the adapter does not parse HTTP or choose routes. Native compiler signature,
arity, capability and runtime grant checks reject unauthorized listener access.
There is one explicit IPv4 listener and at most one live checked connection,
with a shared absolute connection deadline and cumulative byte ceilings.

Native wire verification passes 18 ordinary transactions, plus a binary
ASan/UBSan transaction: nine malformed requests, two truncated half-closes,
all 256 body octets, invalid/undeclared grants, closed/stale handles, connection
admission, accept/read/write deadlines, partial-send timeout and listener rebind.
Installed `build` and isolated `run` application listener grants both pass.
Image/source/artifact-bound evidence is `build/native-tcp-verification.json`.
The Ubuntu/macOS workflow now executes and retains it; no remote Linux result
is claimed. See [the provider contract](native-tcp-provider.md).

The first full native bootstrap attempt failed at the unchanged string arena
ceiling while assembling combined-entry C. Final emission now uses the existing
TokenBuffer builder instead of nested whole-output concatenation. Fresh
20-stage native self-regeneration, exact IR/C reproduction, installed command
self-build, scoped grants and compiler rejection checks pass with unchanged
quotas. Combined compiler admission uses 49,881,144 of 50,000,000 instructions
and emits 709,641 bytes with absolute-path metadata, leaving 118,856 instructions
of headroom. Portable compiler/driver/entry artifacts are 567,704/139,540/709,266
bytes, separately reproduced rather than inferred from that host measurement.

Final verification passes 388 engine tests and 64 CLI tests (two diagnostics
ignored), all 68 native-script tests and all 289 package checks across 107 sources
(823,623 bytes). Full release passes artifact reproduction, benchmarks and
isolated installation, self-reproduction and host ABI checks. Native HTTP corpus
and sanitizer checks pass on the fresh image. Compiled host HTTP smoke completes
six requests with zero failures, with hydration skipped; release/security audits,
formatting and diff checks pass. The host smoke still exercises Rust integration.
Current native reports are `build/native-bootstrap-verification.json`,
`build/native-command-verification.json`, `build/native-http-framing-verification.json`
and `build/native-tcp-verification.json`; image sections below are historical.

This is a bounded wire driver, not production `serve` migration or a deployable
daemon. Native execution still has a 180-second process ceiling. Long-lived
request budgets, recoverable I/O errors, opaque handle ownership, IPv6/TLS, body
storage, general responses and routing, scheduling/cancellation, native CLI/AI,
physical-resource, Linux/staging and signed lifecycle gates remain open.

### Native HTTP Policy Execution

On 2026-10-03, the actual `.oox` HTTP request/body/Host policies compile and
execute through the relocated installed native image
`build/install/native-block-rejection-2026-10-03-final`, without invoking the Rust
launcher. `scripts/native-http-framing-smoke.mjs` verifies an explicit oracle
under the optimized default-profile executable and an ASan/UBSan executable with
recovery disabled. Coverage includes 88 chunk boundaries, 87 truncated prefixes,
all 256 body octets, 14 malformed requests, 41 Host authorities, 32 rejected
header controls, UTF-8 byte accounting, sticky transactional failure and exact
limits. Ordinary execution is empty-env; instrumentation uses a minimal
symbolizer environment recorded in the report. Quotas remain unchanged.

The source/image/artifact-bound report is
`build/native-http-framing-verification.json`. The Ubuntu/macOS workflow now
executes and retains this check; remote CI results remain unverified. This is
native policy execution, not migration of the live listener: raw socket access,
target/authority routing, body delivery, deadlines, scheduling and native server
integration still require implementation. Full zero-Rust and production
readiness remain open. See [the verification contract](http-request-framing.md).

Final focused verification: ten existing HTTP engine regressions and all 67
native-script tests pass. Fresh release verification passes 289 package checks
across 106 sources, exact compiler/package-artifact reproduction, benchmarks,
isolated installed-launcher execution, self-reproduction and host ABI checks.
Compiled host-server smoke completes six requests with zero failures, with model
hydration skipped; release audit, zero-warning security audit, formatting and
diff checks pass. The host-server smoke still exercises Rust listener integration.
The full engine/CLI suite was not rerun for this script/CI/documentation-only
milestone; earlier full-suite evidence is recorded separately below.

### Executable Block Rejection

A native probe confirmed that `fn main() { println("truncated");` previously
compiled successfully despite its missing closing brace. Existing `.oox` body
scanners now retain the first required opening/closing-block diagnostic and
propagate it through executable bytecode emission. Functions, unused functions,
nested control flow, classes, initializers and messages have focused rejection
coverage. Imported library `main` filtering preserves its incomplete-block
diagnostic, and a valid subsequent compilation resets the failure state.
This is executable-body EOF hardening, not complete grammar/parser parity.

The larger compiler initially exceeded the unchanged 50-million package
instruction limit during debug metadata emission. First-character declaration
prefiltering in the existing combined name scan restores admission without
raising quotas or adding another whole-source scan. Differential tests preserve
name tables, malformed declaration handling, CRLF and reset behavior; the
10,006-token workload uses 170,244 instructions versus 310,235 for the same
scanner with its prefilter replaced by an always-admitting guard. Fresh combined
compiler admission uses 49,406,054 instructions and emits 698,286 bytes with
absolute-path metadata, leaving 593,946 instructions of headroom. Portable
artifact byte counts are separately verified, not inferred from that measurement.

Full package verification caught an initial overly broad EOF check in a helper
also used for legal statement continuations. Required opening-block checks now
stay in declaration/block scanners, while continuation EOF remains legal. The
packaged object program and native constructor-in-loop execution are positive
regressions alongside the rejection corpus; no valid source fixture was weakened
to obtain a pass.

Final macOS ARM64 evidence on 2026-10-03: 387 engine tests and 64 CLI tests pass
(two diagnostics ignored), along with 64 native-script tests and all 289 package
checks across 106 sources. Full release verification passes exact compiler/package
reproduction, benchmarks and isolated installed-launcher execution,
self-reproduction and host ABI checks. Release audit, security audit (zero
warnings), formatting and diff checks pass. Fresh compiled host HTTP smoke
completes six requests with zero failures, with model hydration skipped.

The final image is `build/install/native-block-rejection-2026-10-03-final`.
Fresh 20-stage native bootstrap verification passes; relocated installed-command
self-build reproduces IR and C exactly. Ten truncated-source cases are rejected
by all four source commands with no stdout or published build destination.
Constructor continuations, bare functions, hello execution and scoped grants
also pass. Compiler IR is 564,825 bytes, combined entry IR is 697,911 bytes and
entry C is 1,751,235 bytes. Current image-bound evidence is retained in
`build/native-bootstrap-verification.json` and
`build/native-command-verification.json`; older image sections below are
historical. Native compiler/program execution uses empty environments, while
host Xcode linking requires access outside the Codex filesystem sandbox.
Complete grammar validation, full native CLI/server/AI migration, physical
resource, Linux/staging and signed bundle lifecycle gates remain open. This
is not production readiness or complete Rust removal.

### Scoped Native Application Execution

Native `run <source> [compiler options] -- [application options]` now separates
compilation from application capabilities. Compiler options are parsed by their
declared argument widths, so a literal `--` configuration value is not treated
as a separator. Argument forwarding preserves spaces, newlines and shell
metacharacters without eval or text serialization. No separator means no
application grants, preserving the previous least-privilege default. Only `run`
supports forwarding; `build` continues to create an independently invoked program.

Compiler and application configuration, file snapshots and resource profiles are
isolated. The compiler root/import files are not application grants, and an
application grant cannot resolve a compiler import. Application grant validation
stays in the generated runtime before language entry, including duplicate and
unknown-option rejection. Existing resource limits and empty environments are
unchanged. This improves native application execution, not native HTTP serving,
AI providers, full package command replacement or production acceptance.

On 2026-10-03, `build/install/native-scoped-run-2026-10-03` passes fresh
20-stage native bootstrap verification and the relocated native-image smoke,
including installed self-build with exact IR/C reproduction, configured
application execution, compiler-only import visibility, application-only import
denial, missing application grants, and duplicate/unknown application options.
The packaged native capability example also runs through `run` with explicit
application grants and produces `native`, `true`, `false`, `true`. All 64 native
script tests pass. Full release verification passes 289 package checks, exact
compiler/package reproduction, benchmarks and isolated installed-launcher
execution/self-reproduction/host ABI checks. Release audit, formatting and diff
checks pass. Security audit reports zero warnings, and compiled host HTTP
smoke completes six requests with zero failures, with hydration skipped.
Current reports are `build/native-bootstrap-verification.json` and
`build/native-command-verification.json`; their image manifest binding is verified.
Older native-image sections below are historical. Host linker access outside the
Codex filesystem sandbox remains necessary for the strict empty-environment
smoke; no Linux/staging or physical-resource acceptance is claimed.

### Staged Native Compiler Builds

Installed native `build` and `run` now use separate source-to-IR and IR-to-C
invocations before linking. Both stages validate their output envelopes and
preserve native failure status; intermediate output remains private. Neither
resource quotas nor per-invocation deadlines are increased or reset. The
stdout-only `compile` command remains combined. Compiler-scale self-builds use
the existing explicit `--resource-profile compiler` option and import grants.

The image smoke now builds the bundled compiler through the installed `build`
command from a relocated image, then compares the newly built executable's
self-emitted IR and C against the verified bundled artifacts. This is executable
self-build acceptance, not a mock launcher assertion. Focused launcher tests
also cover lower-stage diagnostic envelopes and runtime failures without partial
stdout or published build output.

On 2026-10-03, the macOS ARM64 image at
`build/install/native-staged-build-2026-10-03` passes fresh 20-stage bootstrap
verification and relocated installed-command self-build with exact IR and C
reproduction. All five installed commands, compiler failure status, and bare
function execution pass the strict empty-environment smoke. The focused native
script suite passes 60 tests, and package release checks pass 289 tests. Full
release verification passes exact package artifact reproduction, benchmarks,
isolated installed-launcher execution/self-reproduction and host ABI checks;
release audit, formatting and diff checks pass. Security
audit reports zero warnings; the compiled host HTTP smoke completes six requests
with zero failures, with hydration skipped. Current image evidence is retained
in `build/native-bootstrap-verification.json` and
`build/native-command-verification.json`; the older command image below is
historical. Host Xcode linking still requires access outside the Codex filesystem
sandbox. No remote Linux/staging, physical-resource, full native CLI/server/AI,
or signed bundle lifecycle acceptance is claimed.

### Native Compiler Commands

The version-2 compiler-only image at
`build/install/native-command-suite-2026-10-03` provides installed `bin/oox`
commands for `bytecode`, `compile`, `lower`, `build`, and `run`, with no Rust
fallback. The temporary POSIX launcher handles explicit source grants, compiler
failure envelopes, host C linking, exclusive new build directories, private
scratch cleanup, and direct-child signal cancellation. Compiler semantics remain
owned by `.oox`; this does not replace the normal Rust-backed package CLI.
See [the command contract](native-c-backend.md).

Fresh relocated-image execution verifies all five commands, exact IR and C
reproduction, hello compilation/execution, and compiler-error exit status with
no partial stdout. A compiler header diagnostic now rejects truncated
parenthesized function headers while preserving existing bare borrowed-parameter
functions, verified in both focused tests and actual native execution. This is
not complete syntax-parser parity. The image has nine manifest-bound payloads;
legacy version-1 images remain verifiable without claiming installed commands.

Final local verification on 2026-10-03 passes 385 engine tests and 64 CLI tests
(two diagnostics ignored), 56 native-script tests, 289 package checks across
106 sources, and fresh 20-stage native bootstrap reproduction. Compiler IR is
562,513 bytes, combined entry IR is 695,599 bytes, and entry C is 1,745,739 bytes.
The unchanged 50-million-instruction host compiler regression uses 49,903,584
steps, leaving only 96,416 steps of headroom; no quota was raised. Absolute-path
metadata produces 695,974 bytes in that measurement, distinct from portable IR.
Full release verification, security audit (zero warnings), release audit,
formatting and diff checks pass. Compiled host HTTP smoke completes six requests
with zero failures, with model hydration skipped.

Current evidence is retained in `build/native-bootstrap-verification.json` and
`build/native-command-verification.json`. The strict command smoke ran outside
the Codex filesystem sandbox because the host Xcode linker needs SDK/cache
access; native compiler and compiled-program execution still use empty
environments. No stderr assertion was waived. Older image sections below are
historical evidence, not the current command-image proof.

Full package CLI, server and AI provider migration, process-tree containment,
physical-resource acceptance, Linux/staging execution, and signed native bundle
install/upgrade/rollback gates remain open. The POSIX launcher and host C linker
are still platform dependencies. This is not full production readiness or
complete Rust removal.

### Native Compiler Image Export

`scripts/native-bootstrap-verify.mjs --export <new-directory>` now exports the
freshly verified second-generation native compiler, bundled compiler/backend
sources, combined IR, generated C and bootstrap report. The eight payload files
are bound by an exact-path/size/SHA-256 manifest; bootstrap evidence independently
binds source, C and IR fingerprints. Existing directories and dangling symlinks
are refused rather than overwritten. Verification rejects changed payloads,
symlink roots/directories/files, unsafe or duplicate manifest paths, failed
bootstrap stages and wrong platform/architecture. Unsigned manifest integrity
does not prove release authenticity.

The macOS ARM64 image at `build/install/native-compiler-2026-10-03` passes fresh
20-stage bootstrap verification. `scripts/native-compiler-image-smoke.mjs` then
relocates the image outside the checkout, reproduces its bundled IR and C exactly,
compiles a hello source to C and executes the linked program. Native execution
uses empty environments, isolated working directories and explicit grants; no
Rust launcher or Node runtime is needed by the native executable. Node and a
host C compiler remain producer/verification dependencies. Evidence is retained
in `build/native-bootstrap-verification.json` and
`build/native-image-verification.json`. CI now exports and smoke-verifies images
on its platform matrix, but this local run does not prove that remote matrix.

All 39 native script tests pass, including rehashed same-size IR rejection and
failed-bootstrap/no-export checks. Optimized engine/CLI tests pass 384 plus 64,
with two diagnostic tests intentionally ignored. Security audit reports zero
warnings; formatting and diff checks pass. This compiler-only installation does
not change package sources. The full release passes all 289 package checks,
exact compiler/package artifact reproduction, benchmarks and isolated installed
launcher/self-reproduction/host-ABI verification; the final release audit passes.
The image does not replace installed `bin/oox` package/server/AI commands. Native CLI/provider
migration, bundle upgrade/rollback, physical resource acceptance and
Linux/staging acceptance remain open.

### Host Compiler Admission

The combined root example now builds through the host compiler VM without
raising its 50000000-step budget. The absolute-path diagnostic falls from
55249879 to a default-budget regression at 49762015 steps (roughly 9.9% less).
The test first bootstraps the `.oox` compiler artifact under its own unchanged
host budget, then compiles the real combined graph and parses the emitted IR.
The 237985-step margin is deliberately visible and remains regression-gated.

Compiler changes batch whitespace, use exact delimiter-guarded keyword membership,
skip import scans only when `import` is absent, skip impossible syntax token
categories, and keep shared cursor aliases/previous-token state local in hot
validation loops. Previous-token publication at EOF and cursor state match the
prior per-token implementation. Differential tests retain malformed/truncated
declarations, static/tool calls, Unicode/NUL/prefix/multiline words, string escapes,
raw and escaped newlines, and Unicode whitespace coverage. Source-rewrite reference
tests retain their original state and minimum work-reduction assertions.

The fresh 560147-byte compiler and 693233-byte combined package IR pass the strict
20-stage native bootstrap verifier. Compiler/driver and two combined generations
reproduce IR and C exactly, then the regenerated combined image compiles and runs
nested source under the default profile. Initial seeds are explicit, source grants
are immutable snapshots, native executions have empty environments and isolated
directories, and no Rust launcher is invoked by that verifier. Physical resource
acceptance remains false; measured RSS does not substitute for platform/deployment
acceptance. Current native diagnostic costs are 59619517 self-compilation,
76186830 combined frontend, and 66403814 combined lowering, with 1739767 C output
bytes. Independent production executions pass unchanged native limits.

Final verification passes 384 optimized engine tests and 64 CLI tests, with two
explicit diagnostic tests ignored; all 289 package checks and 12 native script
tests pass. Full release reproduces compiler/package artifacts exactly and
verifies the installed launcher, self-reproduction and host ABI from an isolated
directory. Security audit passes with zero warnings and release audit passes.
The configured localhost smoke test completes six requests with zero failures,
with model hydration explicitly skipped. `build/oox-native` independently emits
hello C under the default native profile and its compiled executable prints the
expected greeting in an empty environment. Formatting and diff checks pass.

This supersedes the package-budget failure below. Installed native CLI/provider
migration, physical resource acceptance, Linux/staging evidence and the broader
production gates are still open.

### Combined Native Entrypoint: Package Gate Open

`oox-native.oox` now executes source-to-IR, IR-to-C, and ordinary source-to-C
through explicit bytecode/lower/compile modes. Exclusive ownership branches pass
package typechecking (106 sources). Guarded JSON numeric name indices replace
language-level bucket traversal, retaining first-match duplicates, newline/CR
fallback, empty-query cursor semantics, and strict native missing-field errors.
Focused tests compare source and VM behavior, Unicode/NUL/prefix/missing queries,
and bounded dispatch for 512 same-prefix names.

Two scratch native generations reproduce 696054 transport IR bytes and 1745691
C bytes exactly under the unchanged compiler profile, without the Rust launcher
during native execution. A nested-import source compiles through the combined
image under the default profile and its executable prints `nested import`.
Unknown modes produce the expected compiler diagnostic with explicit preflight
grants. Diagnostic frontend/lowering work is 79312951/66745900 steps. Independent
uninstrumented runs pass the 80-million ceiling; the 16 MiB arena, 8 MiB string
bound, 2 MiB compiler output limit and other quotas remain unchanged.

Optimized Rust verification passes 382 engine and 64 CLI tests (one engine test
ignored), all 289 package checks, and 12 native verifier-script tests;
formatting/typechecking and security audit pass with zero warnings.
However, `./bin/oox release` fails building the combined root example through
the existing host compiler VM at 50000000 steps. Release audit reports eight
failures against stale package-dependent artifacts. This is a real remaining
gate, not production readiness. The extended native verifier requires a fresh
packaged combined IR artifact and refuses to report success when it is missing.
Initial seeds, installed native CLI/provider migration, physical resource
acceptance, Linux/staging evidence and the broader production gates remain open.

### Native Substring Skip Search

The `.oox` native backend now emits a bounded byte-oriented skip search for
needles of at least four bytes in spans of at least 64 bytes. A fixed 256-entry
automatic `size_t` table has no arena allocation or persistent ownership.
Preprocessing, alignment probes and individual comparisons retain charged work
and periodic deadline checks. Short searches and single-byte cache behavior are
unchanged. Guarded advancement and reverse-index bounds preserve empty, longer,
NUL, Unicode-byte and overlapping/repeated-prefix behavior.

A focused generated-C ASan/UBSan test checks 17,160 deterministic byte cases,
explicit UTF-8/NUL tails, repeated prefixes, late matches and threshold boundaries
against an independent forward reference. Its 32 KiB late match costs fewer
than 20,000 steps, while a reverse-search adversarial input still fails its
20,000-step profile without output. The existing full native-backend budget
test was adjusted to the new algorithm's repeated-suffix worst case, not removed.

Native self-compilation measures 61797685 steps, down from 64495819, and its
562967-byte persisted artifact is unchanged. The actual updated combined
frontend/backend source now compiles under the unmodified 80-million profile:
79019042 diagnostic steps and 693842 stdout bytes including transport newline.
This closes combined source-to-bytecode admission, not native CLI acceptance.
The rebuilt native driver still fails combined bytecode-to-C lowering under
the unchanged profile with zero output. A separate diagnostic measures 94903214
steps and 1740320 C stdout bytes. The entrypoint remains unpackaged; lowering
cost, native install/server/AI, physical-resource policy and Linux/staging
acceptance remain open. No production limits were raised.

Verification on 2026-10-03: the full optimized suite passes 381 engine tests
and 64 CLI tests, with one ignored diagnostic. The focused generated-runtime
search test and full native-backend ASan/UBSan conformance/budget checks pass.
Fresh release passes all 285 package checks, exact compiler/package reproduction,
105-source benchmarks and isolated installed-launcher execution/self-reproduction/
host ABI. Fresh host-seed compiler C matches native emission exactly, and both
native regeneration generations plus nested-import compile/lower/execute remain
exact. The compiler artifact remains 562967 bytes; the updated driver artifact
is 130526 bytes. Sanitized native self and combined source compilation produce
exact artifacts with no diagnostics. Default 50-million self admission still
fails with zero output. All 11 Node tooling tests, security/release audits,
formatting and diff checks pass. Compiled host HTTP smoke passes six requests
with zero failures, with model hydration skipped. This does not establish native
CLI installation, native server/AI, physical-resource or Linux/staging acceptance.

### Buffered Compiler Constants And Library Scan

The frontend accumulates constant records in a `TokenBuffer` and materializes
them once with `text`, preserving literal order, duplicate records, indices and
terminal newlines. Inline emission does not mutate the constant table. Each
`bytecodeText` invocation replaces the buffer and resets the count, including
when the next module has no constants. The scalar lexer probe now admits and
asserts two fixed buffers (compiler constants and lexer tokens), rather than
one; production resource ceilings are unchanged.

Imported library tokens are normalized through `TokenCursor.remaining`. When
the normalized stream cannot contain `fn` followed by `ident main`, the frontend
returns it directly. Potential matches retain the existing depth-aware scan;
`mainHelper` false positives are safe, nested declarations remain intact, and
CRLF, blank lines, trailing newlines and truncated `main` headers retain their
previous behavior. A focused 10,000-token absence case uses fewer than 100
host-bytecode instructions instead of per-token bytecode dispatch.

On 2026-10-03, the rebuilt native compiler self-compiles in 64495819 diagnostic
steps, down from 66757606. The combined frontend/backend workload falls from
86233226 to 83374602 steps, saving 2858624, but still fails the unchanged
80-million production profile with zero output. The combined entrypoint remains
unpackaged. The current compiler artifact is 562967 persisted bytes (562968
including the native stdout transport newline); native self output matches the
fresh package artifact and generated compiler C matches fresh host-seed C.
Diagnostic builds do not change production limits or establish physical-resource,
native install/server/AI, Linux or staging acceptance.

Verification: the full optimized engine suite passes 380 tests plus 64 CLI
tests, with one ignored diagnostic. Focused debug tests cover constants,
module-reset behavior, normalized library scanning and the corrected two-buffer
scalar lexer contract; the debug native backend ASan/UBSan test also passes.
The initial debug/package attempts exposed fixture expectations for the old
buffer count and an incorrect test expectation for inline Bool printing; these
were corrected, not bypassed. Fresh release passes all 285 package checks,
exact compiler/package reproduction, 105-source benchmarks and isolated
installed-launcher execution/self-reproduction/host ABI. Two-generation native
bootstrap and nested-import execution remain exact. Sanitized native compiler
self-compilation is exact with empty diagnostics; all 11 Node tooling tests,
security and release audits, formatting and diff checks pass. Compiled host HTTP
smoke passes six requests with no failures; model hydration was skipped.

### Canonical Native Imports

The `.oox` frontend no longer rejects every slash-containing import. It now
accepts canonical relative directory components while rejecting absolute/empty
paths, empty and dot components, double-dot sequences (including the previous
conservative basename rejection), backslashes, colons, controls/DEL and paths
over 4096 Unicode scalars. Focused tests cover valid nested/Unicode/space/hidden
names, unsafe forms, recovery after rejection and exact 4096/4097-character
boundaries. Import depth/source-count limits and explicit-source grants are
unchanged; allowing a relative directory does not authorize ambient reads.

The packaged `examples/nested-import-main.oox` imports its library twice. The
frontend emits one import/module and removes the library `main`; the native
executable prints only `nested import`. The bootstrap verifier compiles this
graph with the regenerated native compiler, checks persisted bytecode equality,
lowers it with the regenerated native backend, builds it with `cc`, and executes
it under the default native profile. These three additional measured stages
and both sample source hashes join the CI evidence report. Native tests also
observe frontend diagnostics for traversal and an ungranted nested module.
Compiler diagnostics remain stdout values at the low-level entrypoint; artifact
format checks are required rather than interpreting exit zero as compilation
success.

The current compiler artifact is 562905 bytes; native self-reproduction and both
C regeneration generations remain exact under the unchanged compiler profile.
The self diagnostic charges 66757606 instructions in the 16 MiB arena; default
admission still fails with zero output. Compiler C emitted natively matches the
fresh host-seed emission exactly. The 64 MiB arena diagnostic is separate and
does not change production ceilings.

An experimental combined frontend/backend entrypoint exposed this import
restriction. With the path fix it reaches 86233226 charged instructions and
693364 transported bytecode bytes in a diagnostic build, but the uninstrumented
80-million profile still rejects it with zero output. That entrypoint was not
packaged; combining the two native tools remains a measured optimization gate,
not an accepted native CLI. Native install/server/AI, physical-resource policy,
Linux and staging acceptance remain open.

Verification on 2026-10-03: 378 engine tests and 64 CLI tests pass, with one
ignored diagnostic. Focused native ASan/UBSan and optimized tests pass, as do
the sanitized nested-import/traversal checks and all 11 Node tooling tests.
All 105 sources typecheck and 285 package checks pass. Fresh release verifies
exact compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI. Native C seed comparison and the expanded
two-generation/nested-source verifier are exact. Both audits, formatting,
workflow YAML and diff checks pass; compiled host HTTP smoke completes six
requests with zero failures and model hydration skipped. No Linux/staging,
native packaging/server/AI or physical-resource acceptance is claimed.

### Native Bootstrap Resource Evidence

The native bootstrap verifier now measures all eight native invocations across
the seed and regenerated generations with a small macOS/Linux OS probe. It
records monotonic elapsed nanoseconds, child user/system CPU microseconds,
normalized peak resident bytes, termination/timeout status and stdout bytes.
No language VM instrumentation, instruction ceiling, arena quota or deployment
limit changed. Native inputs are immutable fingerprinted snapshots; tracked
repository files must still match those snapshots before success is reported.

The probe forwards SIGINT/SIGTERM, kills and reaps children after its independent
190-second watchdog, and preserves child exit/signal status. The native deadline
remains 180 seconds. Strict decoding rejects missing/invalid measurements,
extra native diagnostics and multiple reports. Six new tests cover literal
argument/output preservation, child failures/signals, timeout cleanup, forwarded
termination, malformed arguments and contaminated measurement records; all
11 Node tests pass. CI runs them before publishing its existing bootstrap
evidence artifact, which now includes per-stage resource records, the probe
source hash and native C build flags.

Final local macOS arm64 observations: native self-compilation peaks at 47398912
resident bytes (about 45.2 MiB), and full compiler C emission at 43220992 bytes
(about 41.2 MiB). Self-compilation took about 0.42-0.48 seconds and compiler C emission
about 0.38-0.44 seconds in that sample, including fork/exec/wait. Both generations
retain byte-identical artifacts. These are host-specific samples, not guaranteed
latency/RSS limits. Measurements exclude C compilation, the Node verifier,
aggregate concurrent memory, deployment footprint and long-running server/AI
behavior. `physicalResourceAcceptance` remains false; target-host acceptance
policy, Linux execution and staging evidence remain open.

This milestone changes diagnostic tooling/CI only. The current 103-source
typecheck, security/release audits, workflow YAML validation, formatting and
diff checks pass. The prior full engine/package/release results remain separate
evidence; those suites were not rerun for the resource probe.

### Native Bootstrap CI Gate

The macOS/Linux platform workflow now generates fresh driver C after its fresh
compiler C seed, then runs the two-generation native bootstrap verifier rather
than stopping at native hello compilation. Node 22 is selected explicitly.
Successful jobs publish a platform-specific JSON evidence artifact containing
platform/architecture, compiler/driver C hashes, all four source hashes, resource
profile and exact regeneration results. The verifier still builds with the host
C toolchain environment, while every generated native invocation uses an empty
environment and isolated working directory.

Three rejection tests use deliberately invalid native seeds to verify that
stale compiler bytecode, stale driver bytecode and changed regenerated compiler
C fail without a success report. These are verifier rejection tests, not native
language-conformance substitutes; real two-generation regeneration runs in the
same job. All five Node tests pass locally, fresh host-emitted C seeds match the
verified seeds exactly, and native regeneration passes again on macOS arm64.
Workflow YAML parses; 103-source typecheck, release/security audits, formatting
and diff checks pass. No runtime or package-source changes were made in this
CI-only milestone, so the previous full engine/package/release results remain
separate evidence rather than newly rerun suites. Docker is installed locally
but its daemon is stopped; no completed Linux or remote CI run is claimed.

### Native Backend Driver Bootstrap

The native compiler now compiles `runtime/native-driver.oox` and its explicitly
granted `native-c.oox` and `json-string-codec.oox` imports under the existing
compiler resource profile. The 126752-byte bytecode artifact matches the fresh
package artifact exactly, plus its transport newline. Previously compilation
failed at 11718937 charged steps, depth 163 and all 1024 local slots occupied,
during the backend's nested instruction-dispatch chain. That chain now uses
disjoint early returns while retaining exact instruction C and diagnostic
behavior. No local, stack, depth, memory, instruction or output ceiling changed.
Lowering the compiler artifact with the modified backend produces byte-identical
C to the preceding backend, providing a full-workload emission comparison.

The driver bytecode can be lowered once through the existing host seed and
compiled with `cc`. The resulting native driver then reads only explicit
bytecode source grants, emits hello C, and that C compiles/runs to print
`Hello from Objective Oxide`. Driver and hello binaries link only libSystem;
native driver execution uses a cleared environment and isolated working
directory. The generated driver seed C also matches C generated from the fresh
persisted driver artifact exactly. `media/native-driver-emit.ooxh` is a repository
seed recipe, not a newly bundled installed CLI or a Rust-free seed-generation
claim:

```sh
./bin/oox release
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-driver-emit.ooxh > build/native-driver.c
cc -std=c11 -O2 build/native-driver.c -o build/native-driver
env -i "$PWD/build/native-driver" --resource-profile compiler \
  --config native.input hello.ooxbc \
  --source hello.ooxbc "$PWD/build/bytecode/examples__hello.oox.ooxbc"
```

Full native compiler C re-emission still rejects at 80000001 instructions with
zero output, sampled in `NativeC::stringCall:arity:` through call/instruction/
function/lower. This is a new measured gate, not completed Rust-free compiler
regeneration. The resource profile remains unchanged; backend instruction
lowering cost is the next target. Full native C closure, physical-memory/time,
Linux/staging, native packaging/server/AI acceptance remain open.

Verification: focused ASan/UBSan and optimized native lowering pass, including
instruction emission and invalid-operation checks. The full suite passes 377
engine tests and 64 CLI tests, with one ignored diagnostic; both profiling-script
tests pass. All 103 sources typecheck and 283 package harnesses pass. Fresh
release verifies exact compiler/package reproduction and isolated installed
launcher/self/ABI behavior. Both audits, formatting and diff checks pass, and six
compiled host HTTP smoke requests pass with zero failures and hydration skipped.
Compiler C and driver seed C comparisons are exact. Native driver compilation
matches the final persisted driver artifact plus its transport newline. These
checks do not establish complete native compiler C re-emission or physical
resource acceptance.

### Explicit Native Compiler Resource Contract

Generated native binaries now accept `--resource-profile default|compiler` at
any argument boundary. Omission selects the unchanged 50-million instruction,
64 KiB stdout profile. The explicit compiler profile admits 80 million charged
instructions and 2 MiB stdout, covering the measured 66.2-million-step compiler
self-workload, 560122-byte bytecode artifact and approximately 1.35 MiB generated
C. It does not enlarge the 16 MiB arena, 8 MiB per-string/source limits, descriptor
or collection quotas, stack/local/call bounds, or 180-second deadline. This is an
explicit caller resource grant, not automatic inference from a module name,
configuration setting or environment variable. It grants no filesystem or
configuration capability; source/config grants remain separately required.

Argument preflight validates profile names, duplicates and complete option
structure before opening source grants or executing code. Numeric/custom and
unlimited profiles are rejected. The selected limits commit only after preflight;
grant parsing skips the already validated profile pair. A grant key/value named
`--resource-profile` is not interpreted as a separate flag.

The freshly generated, uninstrumented native compiler now reproduces its complete
persisted bytecode exactly, plus one transport newline, with cleared environment
and an isolated working directory. No diagnostic C rewrite is needed:

```sh
./bin/oox release
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-compiler-emit.ooxh > build/native-compiler.c
cc -std=c11 -O2 build/native-compiler.c -o build/native-compiler
env -i "$PWD/build/native-compiler" --resource-profile compiler \
  --config compiler.input compiler/ooxc.oox --config compiler.mode bytecode \
  --source compiler/ooxc.oox "$PWD/compiler/ooxc.oox"
```

The profiling script now additionally runs the actual uninstrumented compiler
contract and requires successful exact output. Its diagnostic variants remain
clearly separate. Default rejection is still recorded, not treated as compiler
acceptance. Focused sanitizer tests check exact instruction/output boundaries in
both profiles, rejection before extra output, invalid/missing/duplicate names,
preflight before source access, profile placement before/between/after grants,
environment non-selection, unchanged memory admission, and separate capabilities.

This proves local fixed-profile native bytecode self-reproduction. It does not
prove physical-memory/time acceptance, Linux execution, native C re-emission by
a native backend, native packaging/server/AI, or complete removal of Rust.

Verification: the uninstrumented compiler profile exits successfully with exact
560123-byte transported output and no stderr. Omitted-profile self-compilation
still rejects with zero output; default-profile hello exactly reproduces its
persisted artifact. The four-profile report's source/C/artifact hashes match
current files; its compute/output diagnostic charges 66229571 steps (three
additional grant-preflight steps versus the preceding placement measurement).
Both profiling-script tests, focused ASan/UBSan checks and optimized native
lowering pass. The full suite passes 377 engine and 64 CLI tests, with one ignored
diagnostic. All 103 sources typecheck, 283 package harnesses pass, and release
verifies exact compiler/package reproduction plus isolated installed launcher,
self-reproduction and ABI behavior. Both audits pass with zero security warnings;
formatting and diff checks pass. Six compiled host HTTP requests pass with zero
failures and hydration skipped. The rebuilt compiler binary links only libSystem.

### Mixed-Size Native String Placement

The native nonmoving allocator now splits requests of at least 4096 bytes from
the trailing edge of its selected free block. Smaller strings retain leading-edge
placement. A large split leaves the free hint on the leading remainder, allowing
small retained strings to stay together instead of pinning holes between bulk
temporary strings. Exact-fit allocation does not split. Descriptor acquisition
still precedes mutation; unavailable descriptors trigger the existing collection
and retry path. Block offsets remain ordered and contiguous, owners and rooted
view addresses do not move, and collection uses unchanged marking/coalescing.
The arena remains 16 MiB, per-string admission 8 MiB, descriptors 65536,
instructions 50 million, stdout 64 KiB and deadline 180 seconds.

On unchanged compiler source SHA-256
`912e79c8288b353db76de32c5be1f2b4ab7e0fe350836ff1de3249c6ee3f5024`,
optimized native self-compilation now exactly reproduces the 560122-byte artifact
plus its transport newline in the unchanged 16 MiB arena. It consumes 66229568
charged instructions under diagnostic-only one-billion instruction and 8 MiB
output ceilings. Previously the same 16 MiB workload failed at 66543544 steps
on a 469072-byte allocation despite 15589754 free bytes. This is completion of
the measured arena-admission gate, not a matched speedup: the old run failed
before completing the work. Default instruction admission and an explicit
compiler-output contract still remain, as do physical memory/time acceptance.
Trailing-edge placement is a fragmentation heuristic, not proof that every
admitted workload can use all free bytes or that views cannot pin allocations.
The current three-profile script records default rejection with zero output,
exact completion at 66229568 steps for compute/output-only diagnostics, and exact
completion at 64085123 steps with the diagnostic 64 MiB arena. The latter is not
the preceding allocator's 64080305-step result. Script reports include generated
C hashes as well as compiler input/artifact hashes to distinguish these runs.

Focused ASan/UBSan checks cover 4095/4096/4097-byte placement boundaries, ordered
full-arena partitions, zero-byte admission, exact fit with no free descriptors,
transactional split failure for both size classes, retained interior views,
coalescing and descriptor reuse. A 96-round mixed-size fixture alternates discarded
256 KiB strings with rooted 16-byte strings, then admits a 1 MiB request after
collection and verifies every retained byte. Existing GC stress, immutable
identity/view, 8 MiB string, output and failure checks also pass.

Verification: 377 engine tests and 64 CLI tests pass, with one ignored diagnostic;
focused sanitizer and optimized native lowering pass. Both profiling-script
tests pass; regenerated C matches the candidate exactly and final report hashes
match current source/C/bytecode. Native hello exactly matches its persisted
artifact plus transport newline. Nine freshly lowered native examples match
their expected output under cleared environments; all ten inspected binaries
link only libSystem. All 103 sources typecheck, 283 package harnesses pass, and
fresh release verifies exact compiler/package reproduction and isolated installed
launcher/self/ABI behavior. Both audits, formatting and diff checks pass. Six
compiled host HTTP smoke requests pass with zero failures and model hydration
skipped. No native-server, AI, Linux/staging or physical-resource acceptance is
inferred from these results.

### Diagnostic Native Self-Reproduction

The preceding diagnostic-only native compiler run reproduced the entire persisted
560122-byte compiler bytecode exactly, plus its one transport newline. This is
not acceptance under the production profile: the successful run uses a
one-billion instruction ceiling, an 8 MiB output ceiling and a 64 MiB string
arena. All other limits, including the 180-second deadline, remain unchanged.
No runtime defaults or `.oox` sources were changed for this measurement.

On source SHA-256
`912e79c8288b353db76de32c5be1f2b4ab7e0fe350836ff1de3249c6ee3f5024`,
the expanded-arena run completes in 64080305 charged instructions. With only
the diagnostic instruction/output ceilings raised, the unchanged 16 MiB arena
fails at 66543544 instructions during class-message emission, with zero output.
After collection, its failed request is 469072 bytes: 1187462 bytes in 2939 live
blocks, 15589754 free bytes, and a largest free span of 269563 bytes. This
identifies fragmentation, not exhaustion of live string bytes, as the immediate
memory gate. Different arena sizes alter allocation/collection work, so their
instruction totals are not a matched optimization comparison. Arena counters
are logical storage, not physical process RSS. The local RSS probe was denied
access to `kern.clockrate`; no physical-memory or timing acceptance is claimed.

`node scripts/native-self-profile.mjs` compiles three temporary C variants and
runs each with a cleared environment, explicit source grant and isolated working
directory. It reports hashes, exit codes, diagnostic counters, output sizes and
exact artifact equality as JSON. Successful-but-different output is an error;
resource rejections are recorded rather than treated as passing production
acceptance. Temporary binaries and C files are removed even on failure. The
script refuses missing/duplicate instrumentation anchors; focused tests verify
that deadline and per-string limits are unchanged. It requires Node and `cc`.

Before profiling, refresh both artifacts from the current source:

```sh
./bin/oox release
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-compiler-emit.ooxh > build/native-compiler.c
node --test scripts/native-self-profile.test.mjs
node scripts/native-self-profile.mjs
```

The unchanged production variant still rejects at the instruction ceiling.
Its 64 KiB stdout contract also cannot admit the full artifact. At this diagnostic
milestone, next work was allocator fragmentation (the measured workload is now
resolved above) and an explicit compiler-output resource contract, followed by
fixed-profile self-reproduction and physical resource acceptance.
Rust-backed packaging/server providers, native AI/server and Linux/staging gates
remain open. Expanded-profile self-reproduction does not complete zero-Rust.

Verification for this diagnostic milestone: both Node tests pass, freshly
generated native C matches the profiled C exactly, and recorded source/C/artifact
hashes match current files. All 103 sources typecheck and 283 package harnesses
pass in a fresh release. Exact compiler/package reproduction, isolated installed
launcher/self/ABI verification, release audit, security audit, formatting and
diff checks pass. No compiler/runtime production source changed, so this run
does not claim a new engine-suite or native-server/AI acceptance result.

### Lazy Declaration Arity Index

Cold message-arity queries now build a language-owned ordered declaration index
on first use, then search the dependency-safe selector bucket. Bucket records
retain declaration order and duplicates, so the first exact declaration wins
over any earlier prefix fallback, and the first prefix remains the fallback
when no exact declaration exists. The exact-match flag is preserved, including
empty arity values. CR-bearing input tables keep a linear path: appending a
newline to a terminal lone CR would otherwise alter cursor normalization.

Both input table snapshots are compared before reuse. A changed selector or
arity table causes a rebuild; normal publication extends an active matching
index before committing the new snapshots. Unexpected table replacement marks
the index unavailable rather than partially extending it. Constructor and
compilation resets clear readiness, snapshots, names and records. Indexing is
inactive until the first cold query, so classes with only static calls retain
the existing 35000-instruction collection bound. Five compiler fields and four
helper messages are added. Index records and retained table snapshots consume
additional storage; no total peak-memory acceptance is inferred.

Focused tests compare 150 queries and exact flags with linear lookup over
duplicates, prefix/exact collisions, empty/missing arities, bare/colon boundary
cases, Unicode/NUL, CRLF and terminal CR. They also cover arity-only replacement,
incremental publication, rejection of partial index extension after replacement,
rebuild and reset. An isolated indexed lookup costs 172 host instructions with
250 unrelated declarations. The initial build still scans and indexes the full
table; this is an amortized lookup improvement, not a faster one-off build.

Paired native probes use identical modified compiler input (SHA-256
`912e79c8288b353db76de32c5be1f2b4ab7e0fe350836ff1de3249c6ee3f5024`), explicit
grants, cleared environments and bytecode-printing mode. Emission entry is
43114476 before and 43115064 after, 588 instructions later. At matched
`bytecodeAllowedDatabaseSelector:` publication, counts are 49841962 before and
49754853 after, saving 87109. The unchanged budget admits 78 publication entries
before and 83 after; these are not completed messages. The optimized compiler
enters `lexCursor:buffer:` at 49838597, then rejects at 50000001 in
`bytecodeNextStatement:` within nested else/if/body emission. The source grew,
so these figures cannot be compared directly with the preceding revision's 90
entries or phase totals. The saving on this workload is modest; full native
artifact emission and self-reproduction still fail under the unchanged ceiling.

Verification: 377 engine tests and 64 CLI tests pass, with one ignored test;
optimized native/sanitizer lowering passes. All 103 sources typecheck and 283
package harnesses pass. Exact compiler/package reproduction and isolated
installed launcher/self/ABI verification pass, as do both audits and six compiled
host-server smoke requests with zero failures and hydration skipped. Candidate
bytecode and emitted C match the final release artifacts. Native hello bytecode
matches plus its transport newline, and nine freshly rebuilt native examples
match expected output under cleared environments. All ten inspected binaries
link only libSystem. Native-server, AI, Linux/staging,
compiler output-profile and full timing/physical-memory acceptance remain open.

### Partitioned Transient Arity Cache

The `.oox` compiler's transient message-arity cache now stores framed records in
JSON-backed selector buckets instead of one global string. Exact cache records
remain separate. Lookup and publication invalidation read only the relevant
transient bucket; the existing exact-or-colon-extension invalidation filter and
first-declaration precedence remain unchanged. Bucket selection maps a colon at
the partition boundary to the bare-selector bucket, including `bytecode` and
`bytecode:`. Therefore every invalidated dependency stays in the same partition;
ordinary word prefixes such as `bytecode` and `bytecodeOther:` are unrelated.
Empty buckets remain represented, appends retain record framing, and constructor
and compilation resets recreate both caches and their bucket-name indexes.
One additional compiler field is introduced; runtime resource ceilings are not
changed, and whole-workload memory acceptance is still open.

Focused tests compare 4508 cache reads against the linear invalidation rule,
including empty/colon boundaries, Unicode, similar spellings and idempotent
publication. Existing tests cover misses, builtin fallback, prefix-to-exact
publication, duplicate declaration precedence, retained exact hits and reset.
An isolated bucket costs 138 host instructions for lookup and 172 for
invalidation both before and after adding 250 unrelated transient records.
Full-suite testing caught an empty-cache regression in class collection; an
early empty-index return restores the existing 35000-instruction bound without
relaxing the test.

Paired native probes compile the same modified compiler input, with explicit
source grants, cleared environments and bytecode-printing mode. This input has
SHA-256 `75a003e8c8940aceac4fd1b6ec45c01e44e93f5cd8e14f85a55ce0170f7aca5d`;
preceding phase samples use different compiler input and are not this baseline.
Emission entry is 42550705 before and 42550886 after (181 more instructions);
the saving occurs during message processing, not initial emission entry. The
matched `lexCursor:buffer:` publication begins at 49599666 before and 49265239
after, saving 334427 instructions. The unchanged 50000001-step budget admits
83 publication entries before and 90 after, not 83/90 completed messages.
The optimized probe enters `lexLine:` at 49990004 and then rejects in uncached
`bytecodeMessageArity:selectors:arities:` within value-message/return emission.
An uninstrumented self probe still fails without a complete artifact. Full
native self-reproduction, output-profile and timing/memory acceptance remain open.

Verification: 376 engine tests and 64 CLI tests pass, with one ignored test;
optimized native/sanitizer lowering also passes. All 103 sources typecheck and
283 package harnesses pass. Release verifies exact compiler/package reproduction
and isolated installed launcher/self/ABI execution. The diagnostic candidate
bytecode and emitted C match the freshly rebuilt package artifacts exactly.
Native hello matches its bytecode plus the transport newline; nine rebuilt
native examples match expected output under cleared environments. All ten
inspected binaries link only libSystem. Both audits pass with zero security
warnings, and six compiled host-server smoke requests pass with zero failures
and model hydration skipped. No native-server, AI, Linux/staging or full
production readiness is claimed.

### Adjacent Immutable Concatenation

Native nonempty concatenation now reuses adjacent views within one live arena
allocation or one explicitly registered immutable source snapshot. Type checks
and the unchanged 8 MiB combined-length guard precede reuse. Integer-address
range checks require the entire result to remain within that allocation;
snapshot lookup charges every examined grant. Gaps, overlaps, reversed spans,
separate owners, adjacent separate grants and unregistered external spans copy.
CR-free facts combine both operands, and arena results retain their original
owner across collection. Source snapshots already live until process exit.
No new metadata tables, grammar primitives or resource ceilings are introduced.
Arena views can pin their full source allocation; peak-memory acceptance remains
open rather than being inferred from reduced cumulative allocation requests.

Sanitizer checks exercise 4096 consecutive character appends with no allocator
work, Unicode/NUL/CR, conservative unknown facts, all copy fallbacks, registered
snapshot boundaries, collection retention and exact 8 MiB admission. Existing
wrong-type and oversized-input regressions continue to pass. An initial
arena-only probe found no compiler benefit because granted compiler input is
stored outside the arena; bounded snapshot admission is what activates reuse
for the actual lexer, without transferring grammar ownership out of `.oox`.

Matched native probes use identical unchanged compiler input, explicit grants,
empty environments, an unrelated working directory and bytecode-printing mode.
Emission entry moves from 45309894 to 42421236, saving 2888658 charged steps.
At that same phase, nonempty allocation requests fall from 227763 to 59706 and
requested bytes from 3221863 to 2068475: 168057 copies and 1153388 requested bytes
avoided. Final-budget allocation totals are not a matched-work comparison:
the optimized compiler performs more emission work before failing. Initializer
scanning starts at 42725825 and class messages at 44828743. At the unchanged
instruction ceiling, a diagnostic-only frame trace reaches
`invalidateBytecodeTransientMessageArity:` within recursive
`bytecodeClassMessageParameters:parameters:tokens:`. The uninstrumented compiler
still rejects without emitting a complete artifact. Native self-reproduction,
timing and total physical-memory acceptance remain incomplete.

Verification: 375 engine tests and 64 CLI tests pass, with one ignored test;
the final optimized native test and direct sanitizer fixture pass. All 103
sources typecheck and 283 package harnesses pass. Release verifies exact compiler
and package reproduction plus isolated installed launcher/self/ABI checks.
Native hello bytecode matches exactly plus its transport newline. Nine rebuilt
native examples match their expected output under cleared environments, and
all ten inspected binaries link only libSystem. Both audits pass, with zero
security warnings. Six compiled host-server smoke requests pass with zero
failures and model hydration skipped. This does not establish native-server,
AI, Linux/staging or production acceptance.

### Bounded Native Lookahead Offsets

Each native cursor now remembers at most two absolute token-position/byte-offset
pairs. Relative lookahead reuses an exact entry or the closest earlier cached
prefix, and charges one reuse tick before traversing any uncached remainder.
Uncached traversal retains its original per-token and per-byte charges.
Distances remain checked against the existing cursor semantics; huge distances
record the actual EOF position without adding a potentially overflowing target.
Cursor position is unchanged by lookahead. Aliases share the same metadata,
collection retains it with the rooted immutable source, and new cursor identity
initialization clears it on slot reuse. No additional string roots or ceilings.

Sanitizer regressions require an exact 4100-tick cold lookahead over a 4 KiB
first token, then 2000 ticks for 1000 repeated reads. They cover earlier/forward
lookahead, alias advancement, GC retention, INT64_MAX distances and forced slot
reuse. Existing native cursor/call-capture differential cases cover Unicode,
NUL, CRLF and malformed input. The tested cursor-layout increase is bounded by
40 bytes; whole-workload/platform physical-memory acceptance remains open.

Paired native compiler probes with unchanged compiler input, explicit source
grants, cleared environments and bytecode-printing mode enter emission at
45648991 before and 45309894 after, saving 339097 charged steps. Static-validation
entry stays at 22499455; function/condition entries are 35372053 and 40634233.
Initializer scanning begins at 45614483 and class messages at 47717401.
At the unchanged 50000001-step failure, the named frame is `bytecodeNextStatement:`
within nested if/else/body emission. Full native artifact emission and
self-reproduction remain incomplete. Fresh compiler C matches the diagnostic
candidate after instrumentation removal; the uninstrumented self probe still
rejects at the instruction ceiling.

Verification: 375 engine tests and 64 CLI tests pass, with one ignored test;
103 sources typecheck and 283 package harnesses pass. Sanitizer and optimized
native lowering pass, as do exact release reproduction and isolated installed
launcher/self/ABI verification. Nine fresh native examples pass with cleared
environments, native hello bytecode matches plus the transport newline, and all
ten inspected binaries link only libSystem. Both audits pass with zero security
warnings. Six compiled host-server smoke requests pass with zero failures and
model hydration skipped. Native-server, AI, staging, full-workload physical
memory, full native self-compilation and production acceptance remain open.

### Balanced Compiler Keyword Dispatch

A diagnostic-only native cost probe attributes charged instructions to the
nearest named compiler frame, without changing production code or ceilings.
On the prior compiler input, identifier lexing accounts for 4949758 steps,
cursor lexing for 4835981, and keyword classification for 1983756 across 24752
words. These are exclusive method costs in a failed partial self-compilation,
not inclusive phase totals or full-workload acceptance.

`tokenForWord:` now chooses a balanced first-character comparison branch before
checking exact keyword spellings. Every original keyword remains exact and
case-sensitive; arbitrary/empty strings still return the same `ident ` prefix.
No additional compiler messages, resource ceilings or primitive APIs are added.
A differential regression reconstructs the prior linear method and compares
28672 inputs, including all keywords, prefixes/suffixes, uppercase variants,
ASCII/NUL and Unicode edge cases, plus words from the current compiler source.
Host instruction work falls from 2233900 to 1108100 over that identical list.

Paired native compiler binaries, with identical current compiler input, cleared
environments, explicit source grants and `compiler.mode=bytecode`, reach emission
at 46617934 before and 45648991 after, saving 968943 charged steps. Current
static/function/condition entries are 22499455, 35635921 and 40898101;
initializer entry is 45953580 and class-message entry 48056498. The compiler
source changed, so preceding phase samples are not this paired baseline.
At the unchanged 50000001-step failure, the active named frame is
`bytecodeNextSemicolonStatement:buffer:` within nested `bytecodeIfOpen:` and
else/body emission. The constructor bytecode still matches the prior verified
6563-byte native capture; full artifact emission and self-reproduction remain
incomplete. Fresh compiled-backend C matches the diagnostic candidate after
instrumentation removal, and uninstrumented self-compilation still rejects at
the instruction ceiling.

Verification: 375 engine tests and 64 CLI tests pass, with one ignored test;
103 sources typecheck and 283 package harnesses pass. Sanitizer and optimized
native lowering pass, as do exact release reproduction and isolated installed
launcher/self/ABI verification. Nine fresh native examples pass with cleared
environments, native hello bytecode matches plus the transport newline, and all
ten inspected native binaries link only libSystem. Both audits pass with zero
security warnings. Six compiled host-server smoke requests pass with zero
failures and model hydration skipped. Native-server, AI, staging, full native
self-compilation and production acceptance remain open.

### Native Empty-String Concatenation Identity

After validating both operands and enforcing the same 8 MiB result limit,
generated native `String.concat` returns the nonempty operand when the other
operand is empty. Immutable bytes, span length, canonical owner and conservative
CR metadata are preserved. This removes whole-suffix copies from compiler
snapshot expressions without changing language values or resource ceilings.

Focused sanitizer coverage checks 2000 identities over a 4 KiB subview without
allocator work, both operand orders, unknown/CR metadata and owner-only rooting
through collection. Oversized spans still reject before either identity return;
wrong operand kinds still reject and exact 8 MiB identities remain admitted.
The existing GC-pressure test now concatenates nonempty text and requires a
collection marker, so returning an identity cannot silently remove its pressure.
Nonempty allocation still rejects at the arena ceiling.

Paired probes with identical compiler input, explicit source grants, cleared
environments and `compiler.mode=bytecode` enter emission at 46455884 steps
(118916 earlier than 46574800), initializer scanning at 46760473 and class
messages at 48857384. At the same 50000001-step exhaustion, allocation requests
fall from 279334 to 238865 and cumulative requested bytes from 7348938 to
5335285; both partial runs collect 14 times. These totals do not measure peak
memory or prove whole-workload acceptance. Generated C differs only by the
identity branch and matches freshly emitted compiled-backend C after removing
diagnostics. The latest failing frame is message-body block scanning
(`bytecodeNextBlockStatement:buffer:`), not complete self-compilation.

Verification: 374 engine tests and 64 CLI tests pass, with one ignored test;
103 sources typecheck and 283 package harnesses pass. Sanitizer and optimized
native lowering pass, as do release reproduction and isolated installed-launcher
self-reproduction/ABI verification. Nine fresh native examples pass with cleared
environments, native hello bytecode matches exactly plus the transport newline,
and all ten inspected native binaries link only libSystem. Both audits pass with
zero security warnings. Six compiled host-server smoke requests pass with zero
failures and model hydration skipped. Native-server, AI, staging, full native
self-reproduction and production acceptance remain open.

### Proven CR-Free Native Strings

Native immutable string values carry a conservative `no_cr` fact. Literal
encoding, scalar character views and number/JSON encoding establish it from
their existing work; concatenation and both copied/contiguous buffer results
combine it across all contributing spans. Raw input and arbitrary spans default
to unknown. Subviews retain only a fact valid for their source span. In particular,
buffer views cannot extend the first token's fact over CR-bearing later tokens.

Cursor joins of proven CR-free text return the existing normalized span in
constant time, retaining the original owner and enforcing the same 8 MiB limit.
Unknown or CR-bearing text retains the prior charged normalization scan/copy.
CR-presence queries also answer false in one tick when the fact is known. No
language parsing, malformed-token behavior, resource ceiling or GC-root changes.

The emitted C sanitizer tests compare a one-tick 4 KiB cursor join with the
unknown-metadata scan over identical bytes, and require a one-tick CR query.
They check CR propagation through literals/concatenation/scalar views, copied
buffers, expanding contiguous views and JSON escapes. Existing host/native
cursor parity, 70000-allocation returned-view rooting, and scaled view/copy byte
limit rejection exercise both paths. `sizeof(V)` equals the prior value layout
on the tested platform; the new flag uses existing padding there, not another
root or string allocation. Other platform ABI/total-memory acceptance remains
open.

On unchanged compiler input, this metadata advances emission entry from
47030498 to 46574800 steps and initializer entry from 48113942 to 46879411.
The compiler now completes its sole class initializer: diagnostic capture of
its 6563-byte constructor bytecode matches the persisted host artifact exactly.
Class-message emission starts at 48976961. The unchanged 50-million-step budget
still exhausts at 50000001 in message-body call-argument emission
(`bytecodeCallPushes:`). Full native artifact emission and self-reproduction
remain open; the constructor result is only a partial artifact gate.

Verification: 374 engine tests and 64 CLI tests pass, with one ignored test;
103 sources typecheck and 283 package harnesses pass. Optimized native lowering,
sanitizer coverage, full release reproduction and isolated installed-launcher
verification pass. Nine freshly generated native examples pass with cleared
environments, native hello bytecode matches, and all ten inspected binaries
link only libSystem. Release/security audits pass with zero security warnings.
The compiled host server smoke passes six requests with zero failures and model
hydration skipped; this is not native-server, AI or staging acceptance.

### Direct EOF Checks In Call Validation

Static-call and function-call validation now check their primary token cursor
directly at the top of the streaming loop instead of invoking `hasNextToken`
for every token. Both early EOF paths perform the same final local-scope cleanup;
function validation also preserves its previous-token update and lazy capture.
No method selectors or resource ceilings change.

A differential test reconstructs the prior loops and compares diagnostics,
scope/initializer caches, previous-token state and exhausted cursor position.
Inputs include empty/truncated records, invalid static/function arguments,
constructors, messages, prototypes, unused declarations and long raw token input.
Each pass saves more than 50000 host instructions on 20000 tokens while preserving
all compared state. Final acceptance passes 374 engine tests, 64 CLI tests
(one diagnostic ignored), formatting, all 103-source typechecking, optimized
native/compiler-lowering verification and 283 package checks. Release verifies
exact compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI behavior. A fresh compiled six-request HTTP smoke
passes with model hydration skipped; release audit passes and security audit has
zero warnings. Nine fresh native samples have exact output under an empty
environment, native hello matches bytecode plus one newline, and the ten binaries
link only macOS libSystem. Native server/AI, Linux and staging acceptance remain
open.

The prior and updated native compilers were both measured against the same
current compiler source, with uncharged phase/frame diagnostics and unchanged
limits. Emission starts at 47030498 versus 47373921, saving 343423 instructions.
The updated probe enters static validation at 23412984, function validation at
36910090, condition validation at 42218664, fields at 47590251 and initializer
scanning at 48113942. Both still exhaust at 50000001 inside constructor-body
emission (`bytecodeStatements:`). The uninstrumented updated binary also exhausts
without output. Full initializer completion, artifact emission, exact native
self-reproduction, total resource acceptance and Rust removal remain open.

### Native Cursor Line Bounds Reuse

Each native cursor now retains the offset, next offset and normalized length of
its most recently scanned token line. A validity flag distinguishes uninitialized
metadata. Repeated reads of that offset charge one lookup tick and reuse bounds;
cold reads retain per-byte scans. Other offsets replace the entry. The fixed
cursor table and source rooting remain unchanged, with no new string allocation
or retained reference. New cursor identities zero the metadata when slots are
reused; live cursor collection preserves valid bounds over its immutable source.

The emitted C sanitizer test requires the first read of a 4 KiB token plus CR
to retain exactly 4097 byte-scan ticks, and 1000 repeated reads to cost exactly
1000 ticks. It then checks shared alias advancement, CRLF/blank tokens,
retained source and cached bounds through collection, and reuse of the exact
collected cursor slot with a new identity and different Unicode/NUL/unterminated
CR input. Existing host/native cursor differential operations, returned-view churn
and resource rejection coverage also pass. Full engine/CLI tests pass (373/64,
one diagnostic ignored), as do formatting and package-wide typechecking.
Final optimized native/compiler-lowering verification passes. Release verifies
exact compiler/package bytecode reproduction and isolated installed-launcher,
self-reproduction and host ABI behavior. Nine freshly generated native samples
have exact output under an empty environment, native hello matches host bytecode
plus one newline, and the ten binaries link only macOS libSystem. A fresh compiled
six-request HTTP smoke passes with model hydration skipped; release audit passes
and security audit reports zero warnings. This is not native server/AI, Linux,
staging or production resource acceptance.

A first candidate added one tick to every cold read and regressed emission entry
by 340050 instructions on identical compiler input. It was rejected. The corrected
path preserves the original cold-scan charges and charges a hit once; its
diagnostic comparison reaches emission at 47347533, 409476 earlier than the
47757009 baseline. Static validation starts at 23398346, function validation at
37063430, condition validation at 42540480, fields at 47906954 and initializer
scanning at 48430645. The fresh generated compiler C matches the measured runtime
after removing diagnostics and trailing whitespace. Its uninstrumented self-probe
also exhausts the unchanged budget without output. Exhaustion at 50000001 remains
inside constructor-body emission (`bytecodeStatements:`), not completed
initializer scanning, full artifact emission or self-reproduction. Rust removal
and total production resource acceptance remain open.

### Bounded Native Character Search Cache

Native single-byte `String.contains` now caches two immutable spans for each
of the 256 byte values. The 512 fixed entries contain address, length, owner
and result metadata, without allocating or rooting strings. Collection clears
the cache before recycling any arena storage. Different-length aliases have
distinct keys; other substring queries retain the original comparison loop.
Cache probes consume ticks, and cold searches retain two ticks per compared
byte. String, instruction, time and output limits are unchanged.

The generated C sanitizer test alternates two 4096-byte spans for 2000 searches
within 4000 charged steps, checks shorter aliases, eviction, NUL/high-byte and
empty queries, and then reuses the exact reclaimed address and owner with
changed contents. It verifies cache invalidation and that keys do not pin their
allocations. Existing host/native string differential tests and pathological
multi-byte search exhaustion remain in the same test. Full engine/CLI acceptance
passes (373/64 tests, one diagnostic ignored), as do formatting, package-wide
typechecking and optimized native/compiler-lowering verification. Full release
passes exact compiler/package reproduction and isolated installed-launcher,
self-reproduction and host ABI verification. The initial release audit rejected
the prior load report's stale source digest; a fresh compiled six-request HTTP
smoke passes and the refreshed audit passes. Security audit has zero warnings.
Nine freshly generated native examples produce exact output under an empty
environment, and those binaries plus the native compiler link only libSystem.
Native hello matches host bytecode plus the expected single output newline.

The fresh native self-probe still fails at 50000001 steps without output. With
unchanged compiler input, emission starts at 47757009 (6742 earlier than 47763751),
fields at 48316430 and initializer scanning at 48840121. Exhaustion now occurs in
`bytecodeNextSemicolonStatement:buffer:` inside constructor-body emission rather
than self-field validation. This is modest phase progress, not initializer
completion or full artifact emission. Native self-reproduction, total resource
acceptance, Rust removal and production readiness remain open.

### Shared Exact-Line Name Membership

The canonical exact-line fast path now lives in `hasDeclaredName:records:` rather
than only in field-index insertion. Validation, duplicate detection, catalogs and
emission can all avoid per-record language cursor scans. The guarded fallback
retains empty-name, CR-containing and multiline-query behavior; lookup-only newline
normalization preserves unterminated final records. Field indexing delegates to
the shared method, removing its duplicated guards and keeping first-type precedence.

An exhaustive 9324-case test compares the shared lookup with an independent
line-based reference over empty, prefix-colliding, Unicode, NUL, CR/LF and
unterminated forms. Existing field-index differential tests still compare complete
type maps against the prior scan; historical cache baselines explicitly remove
the new fast path before substituting lookups, avoiding accidental recursion or
self-comparison. The historical warm-cache cost test now checks absolute bounded
work and retained insertion savings, since its cold path is also optimized; class
scope and cache-content assertions remain unchanged. No resource limit changes.

The fresh native self-probe enters static validation at 23515688 steps, function
validation at 37350199, condition validation at 42942437 and emission at 47763751.
Emission entry is 694981 earlier than the preceding 48458732, but compiler source
changed slightly, so this is not a fixed-input benchmark. Field emission starts
at 48323166 and initializer scanning at 48846229. The unchanged budget exhausts
at 50000001 inside constructor-body field validation, rather than while collecting
the initializer suffix. Initializer completion, full artifact emission and native
self-reproduction remain open. Native sanitizer checks and hello exact bytecode
parity pass.

Fresh local acceptance: 373 engine tests and 64 CLI tests pass (one diagnostic
ignored); all 103 sources typecheck and 283 package checks pass. Release verifies
exact compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI reporting. Release/security audits pass with zero
security warnings; formatting and diff checks pass. Nine rebuilt native samples
run with exact output under an empty environment from `/private/tmp`, and all ten
native binaries link only `libSystem`. Six compiled HTTP requests pass with model
hydration skipped. Native self-compilation, Linux, AI, native server and staging
acceptance remain incomplete.

### Native Normalized Cursor Views

Native token-cursor joins now return a rooted view when their existing normalized
length scan proves the source span is already canonical. A trailing LF is excluded;
CRLF normalization retains the previous allocation/copy path. Returned views keep
the source allocation owner, including subspans from an already-viewed source.
The 8 MiB join limit is checked explicitly before either path; other limits and
cursor consumption semantics are unchanged. The optimization removes the second
token/character scan and allocation/copy for canonical spans, not the first scan.

Native sanitizer differential checks cover remaining text, complete/malformed
call capture, offset capture, Unicode, embedded NUL, blank lines, empty input and
CRLF. Returned strings survive 70000 temporary allocations after the source and
cursor references are removed. Diagnostic-only markers prove canonical cases use
views and normalization cases retain copies. Diagnostic lowering of the join
threshold verifies both paths still reject oversized results.

On unchanged compiler input, the fresh native probe enters static validation at
23521266 steps, function validation at 37358011, condition validation at 43636466
and emission at 48458732. Emission entry improves by 436117 charged instructions
against the preceding 48894849. Class-field emission starts at 49018266 and
completes, reaching initializer scanning at 49541539. The probe still exhausts
at 50000001 in `bytecodeClassInitializers:`. This is a verified phase advance,
not complete native artifact emission or self-reproduction. Full compiler-scale
memory acceptance is still open; a small retained view pins its original allocation.

Current verification: 372 engine tests and 64 CLI tests pass (one diagnostic
ignored); 103 sources typecheck, formatting/diff checks pass, and optimized native
sanitizer checks pass. Native hello exact bytecode parity and all nine rebuilt
native samples pass under an empty environment from `/private/tmp`; all ten
binaries link only `libSystem`. Fresh release passes 283 package checks, exact
compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI reporting. Release/security audits pass with zero
security warnings. Six compiled HTTP requests pass with model hydration skipped.
Native self-compilation, Linux, AI, native-server and staging gates remain open.
No resource ceilings were raised.

### Exact-Line Field-Index Membership

`bytecodeIndexField:type:` now uses exact-line string membership for ordinary
field names and LF records. Appending a lookup-only newline supports an
unterminated final record without modifying the stored index. Empty names,
embedded CR/LF queries and CR-containing records retain the previous token-cursor
lookup, preserving unusual direct-call behavior. Registry insertion and the
first-type-wins policy are unchanged.

A differential test reconstructs the former lookup and compares both index names
and complete type maps after repeated registration across prefix collisions,
unterminated records, CRLF, empty names and embedded newline/carriage-return names.
A 10000-record canonical lookup costs fewer than 250 language instructions and
saves more than 100000 against the prior language scan. Existing class-scope,
catalog-precedence and reset tests remain acceptance coverage. No resource limits
change.

The native self-probe enters static validation at 23521266 steps, function
validation at 37702779, condition validation at 43990922 and emission at 48894849.
It exhausts the unchanged budget at 50000001 in `bytecodeClasses:` before entering
class-field emission. Added compiler source increases earlier phase costs; this
is a regression in the current self-probe's stopping location, not an end-to-end
performance improvement. The focused same-input lookup saving remains verified.
Full artifact emission and native self-reproduction remain incomplete. Native
cursor suffix normalization/copy cost is the next structural investigation.

Current verification: 372 engine tests and 64 CLI tests pass (one diagnostic
ignored); 103 sources typecheck. Optimized native sanitizer verification, native
hello exact bytecode parity and all nine rebuilt native samples pass. Binaries
run from `/private/tmp` under an empty environment and link only `libSystem`.
Fresh release passes 283 package checks, exact compiler/package reproduction and
isolated installed-launcher artifact execution, self-reproduction and host ABI
verification. Release/security audits pass with zero security warnings; formatting
and diff checks pass. Six compiled HTTP smoke requests pass with model hydration
skipped. Native self-compilation, Linux, AI, native server and staging acceptance
remain incomplete.

### Bounded Class-Field Capture

`bytecodeClassFields:` now retains its original cursor and collects only the
current field declaration through its first semicolon. The existing field parser
still handles type/default extraction and registry updates. Missing-semicolon
input captures through EOF, preserving the previous malformed-input behavior.
Fields no longer copy/reconstruct the remaining class body for every declaration.

A differential test reconstructs the former suffix-copy implementation and
compares emitted fields, class/name/type registries and the cursor's remaining
tokens for ordinary/defaulted fields, generic types, CRLF and malformed input.
100 fields cost 44134 host language instructions with either no unrelated suffix
or 10000 unrelated suffix tokens. The host primitive accounting does not charge
tail-copy work by token; native cost improvement requires direct probe evidence.
No resource limits change.

The fresh native probe enters condition validation at 43927575 steps and emission
at 48819277. Class-field emission begins at 49934947, then the unchanged budget
exhausts at 50000001 in `hasDeclaredName:records:`, called by field indexing.
Class-field emission still does not complete. Source changed, so phase entries
are not a fixed-input cost benchmark. Native artifact emission, output/memory
acceptance and exact self-reproduction remain open. The next cost target is field
index membership, whose canonical records currently use a language token scan.

Current verification: 371 engine tests and 64 CLI tests pass (one diagnostic
ignored); all 103 sources typecheck and 283 package checks pass. Optimized native
sanitizer verification, independent native hello bytecode parity, nine rebuilt
native exact-output samples and six compiled HTTP requests pass. Native binaries
run from `/private/tmp` under an empty environment and link only `libSystem`.
Model hydration was skipped. Fresh release verifies exact compiler/package
reproduction and isolated installed-launcher artifact execution, self-reproduction
and host ABI reporting. Release/security audits pass with zero security warnings;
formatting and diff checks pass. Full native self-compilation, Linux, AI, native
server and staging acceptance remain incomplete.

### Scope-Demand Condition Validation

`validateIfConditions:source:calls:` now captures local declaration scope only
when the current condition needs it. Standalone call validation retains eager
capture at the first condition. The bytecode path defers it for literal and
dot-member conditions, whose type checks do not read local scope; bare identifiers
and named calls still capture before validation. The final uncaptured declaration
is still captured at EOF, preserving initializer/type cache state.

Temporary generated-C profiling of the preceding self-probe attributes 1962530
exclusive charged steps to scope capture versus 65494 to condition-tail extraction
during its partial condition-validation phase. Profiling includes wrapper-frame
child accounting; these are partial-run costs, not completion evidence.

A same-input differential test compares diagnostics, local scope and cache-name
state across literals, static conditions, locals, named calls, nested declarations,
prototypes and malformed input in both call-validation modes. A 100-declaration
static-only workload falls from 254961 to 187955 language instructions, saving
67006 (over one quarter). The final declaration's initializer cache remains intact.
Existing condition-capture/exhaustion differential tests also pass. No compiler
or native resource ceiling changes.

The rebuilt native self-probe enters static validation at 23464109 steps, function
validation at 37621462 and condition validation at 43895880. It completes condition
validation and reaches `bytecodeWithNames:functions:classes:messages:` at 48783755,
then exhausts at 50000001 inside `bytecodeClassFields:`. This advances the current
probe from validation into emission; source changed, so phase entries are not a
fixed-input benchmark. Full artifact emission, output/memory resource acceptance
and native self-reproduction remain open. Native hello still exactly reproduces
its artifact plus one print transport newline and links only `libSystem`.

Current verification: 370 engine tests and 64 CLI tests pass (one diagnostic
ignored), 103 sources typecheck, formatting/diff checks and optimized native
sanitizer verification pass. Fresh release passes all 283 package checks, exact
compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI verification. Release/security audits pass with
zero security warnings. All nine native samples rebuilt from the fresh artifacts
pass exact-output checks under an empty environment from `/private/tmp`; all ten
native binaries link only `libSystem`. Six compiled HTTP requests pass with model
hydration skipped. These are not native-server, Linux, AI or staging acceptance.
The next emission target is class-field scanning, which still repeatedly
materializes the remaining class suffix for individual fields.

### Compiler Direct Condition Exhaustion Check

`validateIfConditions:source:calls:` now checks cursor exhaustion directly instead
of sending a wrapper message for every scanned token. EOF still falls through to
the final uncaptured declaration scope, and diagnostic ordering and cache cleanup
remain unchanged. Compiler/native resource ceilings are unchanged.

A same-input differential test reconstructs the prior wrapper-based loop and
compares diagnostics, local scope, type names and initializer names after 30000
body tokens followed by valid and invalid conditions. It saves more than 50000
language instructions. The existing malformed/nested condition differential test
also passes. Current verification: 369 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored), all 103 sources typecheck, formatting passes and the
release engine builds. Optimized native sanitizer verification and all nine
rebuilt native exact-output samples pass. Independent native compilation of hello
matches its bytecode plus one print transport newline; all ten binaries link only
`libSystem` and run from `/private/tmp` under an empty environment.

The fresh self-probe enters condition validation at 43864009 steps (previously
43852604); the larger compiler source changes earlier phase costs. It still fails
at 50000001 steps inside `conditionTailAt`, called by condition validation. The
fixed-input differential saving is not a completed native phase gate. Full
compiler artifact emission, memory/output acceptance and native self-reproduction
remain open.

Fresh local acceptance on 2026-10-03: 283 package checks pass; release verification
reproduces the compiler/package artifacts exactly and verifies installed-launcher
execution, self-reproduction and host ABI reporting from an isolated directory.
Six compiled HTTP smoke requests pass with model hydration skipped. This is
host-backed release/server evidence, not native server, AI or staging acceptance.
Release/security audits pass with zero security warnings; formatting and diff
checks pass. Native self-compilation, Linux, AI and staging gates remain incomplete.

### Compiler Direct Scope Exhaustion Check

`validationScopeTokenAt` now checks its cursor's exhaustion directly in the scan
loop instead of calling a language wrapper for every token. Empty/malformed scope
termination still clears the scope and returns the consumed count; brace handling,
initializer indexing, joined text and cursor position remain unchanged.

A same-input differential test against the prior wrapper-based loop compares
the captured scope, count and cursor position over 30000 body tokens and saves
more than 100000 language instructions. The existing scope, condition and malformed
input tests continue to cover the same parser behavior. No resource limit changes.

The rebuilt native probe enters static validation at 23437672 steps, function
validation at 37583488 and condition validation at 43852604, compared with the
preceding condition entry of 44093910. Entry improves by 241306 charged steps,
but the probe still exhausts 50000001 during condition validation. Compiler source
changed, so phase-entry evidence is not a fixed-input native benchmark. Native
artifact emission, resource acceptance and exact self-reproduction remain open.

Local acceptance on 2026-10-03: 368 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer checks, independent small-input bytecode parity,
nine rebuilt native exact-output samples and six compiled HTTP smoke requests
pass. Native executables run from `/private/tmp` under an empty environment and
link only `libSystem`. Fresh release, exact compiler/package reproduction,
isolated installed-launcher verification, release/security audits (zero security
warnings), formatting and diff checks pass. Model hydration was skipped; native
self-compilation, Linux, AI and staging acceptance remain incomplete.

### Native Contiguous Buffer Views

Native `TokenBuffer.join`/`text` can now return an immutable span when all entries
share one live arena allocation, are byte-adjacent, and exactly match the requested
separator layout. The span retains that allocation's owner. Canonical scope-token
joins therefore need not allocate/copy a second body string. Non-adjacent/mixed
owners, CRLF normalization and unsupported layouts retain the prior copy path;
unowned grant/constant spans are not combined across allocations. Buffer/string,
entry, instruction and output limits remain unchanged.

Sanitizer tests compare native output with the host for Unicode, embedded NUL,
blank lines, CRLF, single tokens and empty buffers. Diagnostic-only instrumentation
confirms eligible joins take the view path and CRLF/empty buffers do not. Returned
joins and text survive 70000 temporary allocations after source/cursor/buffer
references are removed, proving the joined span retains its root through collection.

The rebuilt native self-probe enters static validation at 23430495 steps, function
validation at 37826438 and condition validation at 44093910, compared with the
preceding condition entry of 44100750. It still exhausts the unchanged budget at
50000001 during condition validation. The measured entry reduction is only 6840
steps on unchanged compiler input; this is allocation/copy avoidance and rooted-view
acceptance, not a claim
of complete native self-compilation or a major instruction-cost reduction. Full
compiler-scale memory/resource acceptance and exact self-reproduction remain open.

Local acceptance on 2026-10-03: 367 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Expanded optimized sanitizer checks cover both token and character views,
copy fallbacks and collection survival. Independent small-input native bytecode
parity, nine rebuilt native exact-output samples and six compiled HTTP requests
pass. Native executables run from `/private/tmp` under an empty environment and
link only `libSystem`. Fresh release, exact compiler/package reproduction,
isolated installed-launcher verification, release/security audits (zero security
warnings), formatting and diff checks pass. Model hydration was skipped; native
self-compilation, Linux, AI and staging acceptance remain incomplete.

### Compiler Declaration Name Lookahead

The shared name collector now peeks only after declaration keywords rather than
maintaining three independent pending-name flags for every body token. Identifiers
are consumed once into their respective list. An immediately repeated identical
keyword is consumed without collecting a name; a different declaration keyword
remains available to its own collector. This preserves the independent collectors'
legacy malformed-token behavior rather than assuming all input is valid.

The exhaustive 1555 token-sequence cases still match all three independent name
collectors and reset prior lists. A same-input differential cost test against the
previous three-flag implementation saves more than 10000 language instructions
over 30000 body tokens with identical output lists.

The freshly rebuilt native probe enters static validation at 23430497 steps,
function validation at 37832933 and condition validation at 44100750, compared
with 44671940 for the preceding condition entry. This recovers 571190 steps
without changing the 50-million-step profile. Compiler source changed; phase
entry is not a fixed-input native benchmark. Self-compilation still exhausts
50000001 steps inside `validationScopeTokenAt` during condition validation.
Complete native artifact emission, compiler-scale resource acceptance and exact
self-reproduction remain unproven.

Local acceptance on 2026-10-03: 367 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, independent small-input bytecode parity,
nine rebuilt exact-output samples, and six compiled HTTP smoke requests pass.
Native executables run under an empty environment from `/private/tmp` and link
only `libSystem`. Fresh release, exact compiler/package reproduction, isolated
installed-launcher verification, release/security audits (zero security warnings),
formatting and diff checks pass. Model hydration was skipped; native self-compile,
Linux, AI and staging acceptance remain incomplete.

### Compiler Shared Emission Names

`bytecodeText` now collects function, class and message names together before
validation and explicitly passes them to `bytecodeWithNames` for emission. The
direct `bytecode` entrypoint still collects fresh names for its own input; no
hidden ready flag or stale prior-input cache authorizes reuse. Emission still
resets its constructor, message, field and local state as before.

Focused tests compare direct and explicit-name emission for functions, classes,
branches and missing-main errors, including seeded stale names. A 10000-token
case saves more than 100000 language instructions when precomputed names avoid
the second scan. The exhaustive existing combined-name collector tests retain
malformed-token parity with the independent collectors.

The current standalone native self-probe still exceeds the unchanged budget.
Moving the combined scan earlier shifts static-validation entry to 24000149
steps, function validation to 38402853 and condition validation to 44671940. It
exhausts 50000001 steps in `hasNextStatementToken` during condition validation,
before reaching the removed emission scan. This is not a native phase advance:
the preceding version reached emission name collection. The focused cost test
proves removal of a later duplicate scan, not completion or a fixed-input
native self-compilation speedup. Reducing combined collector/validation cost and
proving full native artifact emission/self-reproduction remain open.

Local acceptance on 2026-10-03: 367 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, independent small-input bytecode parity,
nine rebuilt native exact-output samples, and six compiled HTTP smoke requests
pass. Native executables run from `/private/tmp` under an empty environment and
link only `libSystem`. Fresh release, exact compiler/package reproduction,
isolated installation checks, release/security audits (zero security warnings),
formatting and diff checks pass. Model hydration was skipped; native self-compile,
Linux, AI and staging gates remain incomplete.

### Compiler Lazy Condition Scope Capture

Condition validation records declaration positions without immediately capturing
each body. It captures once at the first `if` for that declaration, using the
original-stream scope helper so a later primary cursor does not change lookup.
The final unused declaration is still captured to retain the prior local-cache
state; scope parsing, diagnostic ordering and condition-tail semantics are
unchanged. This avoids unused intermediate scope captures rather than omitting
condition checking or raising execution limits.

Differential tests compare both call-validation modes against the suffix-based
implementation for nested/consecutive scopes, prototypes, malformed input and
trailing declarations without conditions. A 100-declaration no-condition case
saves more than 10000 language instructions and retains identical final scope,
type and initializer cache records.

The rebuilt standalone native self-compile now completes condition validation
and enters bytecode generation. It still exhausts the unchanged 50-million-step
budget at 50000001 inside `bytecodeCollectNames`, reached through `bytecode` and
`bytecodeText`. Condition entry is 43351342 steps; source changed, so this is
phase-progress evidence rather than a fixed-input benchmark. The next target is
cumulative emission/name-collection cost. Native compiler resource acceptance,
complete artifact emission and exact self-reproduction remain unproven.

Local acceptance on 2026-10-03: 366 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, small-input native bytecode parity and
nine freshly rebuilt native exact-output samples pass under an empty environment;
macOS linkage is only `libSystem`. Fresh release, exact compiler/package
reproduction, isolated installed-launcher execution/self-reproduction/host ABI,
release/security audits (zero security warnings), formatting and diff checks pass.
Six compiled HTTP requests pass with model hydration skipped. Native self-compile,
Linux, AI and staging acceptance remain incomplete.

### Compiler Overlapping Scope Restart

Static-call, lazy function-call and condition validation now pass their original
token stream to scope capture. If a prior capture has advanced beyond the next
declaration, a separate cursor restarts over that immutable stream and advances
only to the saved declaration position. This removes the remaining-suffix copy
without changing the legacy scope parser or moving either existing cursor. Lazy
function validation no longer saves a complete suffix at overlapping declarations.
The five-argument compatibility helper remains available; an inconsistent source
stream that ends before the requested position falls back to its old behavior.

Focused tests compare scope and local-cache records for prototypes and malformed
bodies, preserve the later primary cursor position used by lazy validation, and
bound short overlapping-scope work below 1000 language instructions with 100000
unrelated trailing tokens. Existing condition differential tests still compare
against the prior suffix-based implementation.

The rebuilt native probe enters static validation at 22676474 charged steps,
function validation at 37052097 and condition validation at 43304417. The prior
condition entry was 49852258; this leaves 6695583 steps rather than 147742 in the
unchanged 50-million-step profile. Source changed, so this is phase-entry evidence,
not a fixed-input benchmark. Self-compilation still fails at 50000001 steps inside
`validationScopeTokenAt`, reached through the normal forward helper during
condition validation, rather than the overlapping suffix-copy branch.
The failing forward capture has declaration position 54536 and previous captured
position 54535, confirming it is no longer the early overlapping prototype.
Further cumulative scope/validation cost reduction and native resource/self-reproduction
acceptance remain open.

Local engine verification on 2026-10-03: 366 engine tests and 64 CLI tests pass
(one opt-in diagnostic ignored); optimized native sanitizer verification passes,
103 sources typecheck and 283 package checks pass. The freshly rebuilt standalone
compiler emits the small hello artifact from `/private/tmp` with an empty
environment and links only `libSystem`.

Fresh release and security audits pass with zero security warnings, including
exact compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI checks. Nine native samples rebuilt from current
artifacts pass exact-output checks under an empty environment and link only
`libSystem`. Six compiled HTTP requests pass with model hydration skipped.
Formatting and diff checks pass. Native self-compilation, Linux, AI and staging
acceptance are not complete.

### Compiler Bounded Condition Capture

Condition validation now aligns an independent forward cursor with declaration
starts and captures only the current scope. Ordinary scopes avoid constructing
a token cursor over the complete remaining source suffix; overlapping/nested
declarations retain the original fallback. The main cursor's position accounts
for the separately consumed condition token.

Condition tails now use non-consuming balanced call capture or a fixed header
lookahead rather than complete suffix text. Incomplete/unbalanced call capture
retains the cursor primitive's existing behavior. Differential tests compare
diagnostics and local cache records with the prior implementation for both call
validation modes, literals/locals, static/function calls, nested and consecutive
scopes, prototypes and malformed input. A valid condition followed by 100000
unrelated tokens captures fewer than 250 language steps without consuming the
main cursor.

At this milestone, the rebuilt native self-compilation probe still exceeded the unchanged instruction
budget during condition validation. Phase entry is 49852258 charged steps, leaving
147742 of the 50-million-step profile. Diagnostic instrumentation places the
failure in `validationScopeFor` with primary position 11 and captured position
1225: the overlapping-scope compatibility branch still materializes the remaining
suffix. This is not a native phase-completion or fixed-input speedup claim; the
compiler source grew. Removing that fallback copy while preserving its semantics
is the next target. Native resource acceptance and self-reproduction remain open.

Local acceptance on 2026-10-03: 365 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, nine rebuilt standalone samples and
small-input native compiler bytecode parity pass. Executables run from
`/private/tmp` with an empty environment and link only `libSystem`. Fresh release,
exact compiler/package reproduction, isolated installed-launcher verification,
security/release audits, format/diff checks and a six-request compiled HTTP smoke
pass. Model hydration was skipped; full native compiler/server, Linux, AI and
staging acceptance remain incomplete.

### Compiler Returned-Call Name Reuse

The bytecode compiler now passes its current lexical stream's already-collected
function names directly to returned-call validation. It no longer repeats a
complete function-name scan before looking up return signatures. Standalone
returned-call validation and artifact analysis retain their independent scan;
neither trusts possibly stale compiler cache state.

Focused differential tests cover valid returns, return mismatches, first-error
ordering, nested blocks and local values. On a 10000-token fixture, reusing the
name list removes more than 100000 charged language steps while preserving
diagnostics. The rebuilt native compiler enters function validation at 43475778
charged steps, returned-call validation at 47998209, and condition validation at
49701009. Returned-call validation costs 1702800 steps; only 298991 remain when
condition validation starts. The self-compilation probe now passes returned-call
validation and exhausts the unchanged 50-million-step budget in
`validateIfConditions:source:calls:`. Native self-reproduction and resource
acceptance remain incomplete; this optimization does not raise execution limits.
The next source target is condition validation's remaining declaration and `if`
suffix materialization, with diagnostic parity and unchanged budgets required.

Local acceptance on 2026-10-03: 364 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and all 283 package checks
pass. Optimized native sanitizer verification, nine freshly rebuilt standalone
samples and small-input native compiler parity pass. Executables run from
`/private/tmp` with an empty environment and link only `libSystem`. Fresh release,
exact compiler/package reproduction, isolated installed-launcher verification,
security/release audits, format/diff checks and a six-request compiled HTTP smoke
pass. Model hydration was skipped; full native compiler/server, Linux, AI and
staging acceptance remain open.

### Compiler Cache Membership

Local type and initializer cache membership now searches exact newline-delimited
records without constructing/scanning a TokenCursor for each lookup. This helper
is restricted to canonical nonempty identifier records with trailing newlines;
general declaration parsing keeps its original semantics. Focused differential
tests preserve prefix boundaries, repeated/absent keys, unknown-type caching,
cyclic initializers and the cache-name records themselves. A 10000-record
lookup uses fewer than 150 language bytecode instructions; substring comparison
work remains charged separately by the native provider.

`String.contains` is now a typed, borrowed, two-String-to-Bool core primitive
with source-host, host bytecode, scalar dispatch and direct native C support.
It handles empty needles, exact UTF-8 substrings and embedded NUL without Unicode
normalization. Native search allocates nothing and charges candidate/comparison
work against the existing execution budget. Scalar dispatch delegates search
to this primitive after operand checks. Source/bytecode parity, scalar/native
Unicode/NUL cases, bad operands/arity and compiler condition validation are
covered; an adversarial native search fails at the unchanged instruction limit.

The native self-compilation probe records 22578542 charged steps at static
validation entry and 43473820 at function-validation entry: static validation
costs 20895278 steps. Function-validation entry is 1348897 steps earlier than
the previous compiler-source probe, leaving 6526180 of the 50-million-step
budget. The source changed, so this is not a fixed-input benchmark. The probe
now gets past function-call validation and exhausts its budget in
`validateReturnedCallTypesForNames` through `functionTokensFor`/`hasNextLookupToken`.
Native self-reproduction and compiler resource acceptance remain incomplete.

Local final-source acceptance on 2026-10-03: 363 engine tests and 64 CLI tests
pass (one opt-in diagnostic ignored); 103 sources typecheck and 283 package
checks pass. Optimized native sanitizer tests, nine rebuilt standalone samples,
small-input native compiler parity and a separately native-compiled substring
condition pass. Executables run from `/private/tmp` with an empty environment
and link only `libSystem`. Fresh final-source release, exact compiler/package
reproduction, isolated installed-launcher verification, security/release audits,
format/diff checks and a six-request compiled HTTP smoke pass. Model hydration
was skipped; full native compiler/server, Linux, AI and staging acceptance remain
open. The superseded release run correctly rejected its stale compiler artifact
after the condition-validator source fix; only the final-source run is accepted.

### Compiler Static Lookahead

Static-call validation now reads member/open tokens only after the preceding
identifier/dot shape matches. The Tool-specific validator also defers its member
lookahead until a dot is present. This leaves call typing, declaration scope
capture and first-error ordering unchanged. Focused tests cover local argument
types, arity errors, incomplete token tails and a 10000-identifier scan compared
against the previous eager-lookahead implementation; that scan saves at least
100000 charged steps.

A fresh native compiler probe measures 22505911 steps at static-validation
entry and 44822717 at function-validation entry. Static validation therefore
costs 22316806 steps, down from 23152125 in the preceding probe. The input is
the updated compiler source, so the whole-program comparison is not a fixed-input
microbenchmark. Function-validation entry is reached 834816 steps earlier,
leaving 5177283 of the unchanged 50-million-step budget. Self-compilation still
fails with instruction-budget exhaustion; resource acceptance and exact native
self-reproduction remain open.

Local acceptance on 2026-10-03: 362 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, all nine freshly rebuilt standalone
samples and small-input native compiler parity pass. The samples and compiler
run from `/private/tmp` with an empty environment and link only `libSystem`.
Fresh release, exact compiler/package reproduction, isolated installed-launcher
verification, security/release audits, format/diff checks and a six-request
compiled HTTP smoke pass. Model hydration was skipped; native server, full
native compiler resource acceptance, Linux, AI and staging remain unproven.

### Compiler Lazy Function Scope

Function-call validation now captures declaration scopes only when a known
function call needs local type lookup. An independent forward cursor avoids
copying the remaining source suffix for ordinary declarations. Overlapping
declarations retain the original fallback, and declarations without known calls
leave initializer caches untouched. Focused tests cover repeated calls, separate
local types, first-error ordering, lazy caches and a large trailing token stream.

The native self-compilation probe still exceeds the unchanged 50-million-step
budget in `bytecodeValidateFunctionCalls`. Diagnostic-only instrumentation
measures 22505408 charged steps at static-call validation entry and 45657533 at
function-call validation entry: static validation costs 23152125 steps, leaving
4342467 for subsequent work. At exhaustion, the main cursor position is 53837
and the captured scope position is zero; no lazy scope capture was needed yet.
These are runtime budget ticks, not CPU instructions. Reducing cumulative
validation cost is the next target; native self-reproduction remains unproven.

Local acceptance on 2026-10-03: 361 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and all 283 package checks
pass. Optimized native sanitizer tests, nine rebuilt standalone samples and
small-input native compiler bytecode parity pass. Samples run from `/private/tmp`
with an empty environment and link only `libSystem`. Fresh release, exact
compiler/package reproduction, isolated installed-launcher verification,
release/security audits and a six-request compiled HTTP smoke pass. Model
hydration was skipped. Full native compiler/server, Linux, AI and staging
acceptance remain open.

### Compiler Declaration Scope Capture

Static-call validation now keeps an independent forward scope cursor over the
original token stream. Token counts align it with each declaration without
copying the complete remaining suffix. The existing scope parser consumes only
that declaration and returns its captured token count; the main cursor remains
unchanged. Overlapping/nested declarations retain the original suffix fallback.
The legacy wrapper retains its declaration guard before cursor allocation.

Focused tests compare scope text and initializer caches across functions,
messages, initializers and nested braces, preserve main/secondary positions,
cover incomplete/prototype bodies and overlapping fallback, and bound capture
work below 3000 VM instructions with 100000 trailing tokens.

A rebuilt native compiler probe advances past static-call validation and now
exhausts the unchanged 50-million-instruction budget in
`bytecodeValidateFunctionCalls`, through `bytecodeText`/`emitBytecode`.
Function-call validation still saves full declaration suffixes and is the next
bounded-scope target. This trace identifies the failure site, not the entire
cumulative cost. Native self-reproduction and production readiness remain unproven.

Local guarded-source acceptance on 2026-10-03: 360 engine tests and 64 CLI tests
pass (one opt-in diagnostic ignored); 103 sources typecheck and all 283 package
checks pass. Optimized native sanitizer tests, nine independently rebuilt
standalone samples and small-input native compiler bytecode parity pass.
Samples run from `/private/tmp` with an empty environment and link only
`libSystem`. Fresh final-source release, exact compiler/package reproduction,
isolated installed-launcher execution/reproduction/host ABI, security/release
audits, format/diff checks and a six-request compiled HTTP smoke pass. Model
hydration was skipped. Linux/AI/staging and full native compiler resource
acceptance remain open.

### Compiler Field Lookahead Cost

`syntaxDiagnostic` and `validTopLevel` now inspect a field's colon/type tokens
through non-consuming cursor lookahead rather than materializing the complete
remaining token suffix at every `var`. Nonstandard headers retain the original
`fieldTypeFrom` parser fallback, preserving diagnostic behavior.

Focused differential tests cover empty/malformed headers, generic type names,
CRLF, fallback boundaries and unchanged cursor position. A field followed by
100000 unrelated tokens resolves in fewer than 200 VM instructions.

The rebuilt native compiler gets past the prior `syntaxDiagnostic` failure and
now reaches `bytecodeValidateStaticCalls` before exhausting the unchanged
50-million-instruction ceiling. A diagnostic-only generated C call trace
confirms the new failure site through `bytecodeText`/`emitBytecode`. That
validator still captures a complete remaining suffix for each declaration;
bounded scope capture and cumulative phase measurement are the next targets.
Native self-reproduction remains unproven.

Local acceptance on 2026-10-03: 359 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer tests, all nine independently rebuilt standalone
samples, and native compiler small-input bytecode parity pass. Samples run
from `/private/tmp` with an empty environment and link only `libSystem`.
Fresh release, exact compiler/package reproduction, isolated installed-launcher
execution/reproduction/host ABI, security/release audits, format/diff checks
and a six-request compiled HTTP smoke pass. Model hydration was skipped.
Linux, AI/staging, native self-reproduction and full resource acceptance remain
open; this does not establish production readiness.

### Native Compiler Capability Providers

Generated programs now enforce configuration/filesystem declarations and take
explicit `--config KEY VALUE` / `--source LOGICAL_PATH HOST_FILE` grants. File
providers operate on bounded, immutable snapshots, never language-controlled
OS paths or ambient environment. Unsupported/duplicate declarations, missing or
duplicate grants, unsafe logical paths, symlink leaves, non-regular files and
invalid UTF-8 fail closed before language execution. Each provider admits 256
grants; config bytes and source content each have an 8 MiB aggregate ceiling.
The final-component no-follow check does not promise parent root confinement
or an atomic snapshot under concurrent same-size writes.

The actual compiler artifact emits compilable C and native execution of
`hello.oox` produces matching bytecode plus its print transport newline.
Native self-compilation still fails at the unchanged 50-million-instruction
limit. A diagnostic-only generated C stack places the failing call in
`syntaxDiagnostic` through `bytecodeText`/`emitBytecode`; cumulative phase cost
still needs measurement. Optimized full-compiler tests retain the host's existing deadline;
debug emission of that compiler exceeds it.

Local acceptance on 2026-10-03: 358 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer tests also pass, including small-input native
compiler reproduction and grant count/byte rejection boundaries. All nine
packaged native examples independently rebuild with `cc -O2`, run from
`/private/tmp` with an empty environment and link only `libSystem`. The actual
native compiler independently rebuilds and runs with the same linkage and
small-input bytecode parity. Fresh final-manifest release, exact compiler/package
reproduction, isolated installed-launcher execution/reproduction/host ABI,
security/release audits, format/diff checks and a six-request compiled HTTP
smoke pass. Model hydration was skipped. Linux/AI/staging, compiler-scale
resource acceptance and native self-reproduction remain open; this is not
production-readiness acceptance.

### Native Compiler Program Tables

Program function/selector tables now admit 512 entries, including builtin
selectors, while local/label/class/field tables remain at 256. Arguments,
frames, execution, storage and output ceilings are unchanged. Focused sanitized
tests accept exactly 512 functions/selectors, reject the 513th, and retain
257-local/label/field rejection. A packaged 309-method class plus initializer
and entry function exercises the compiler's current 311-function shape.

The real compiler artifact passes the name-table gate but still fails closed
at `native-c: unsupported module record: capability configuration`. Native
capability declaration/grant validation and Config/File providers are the next
gate; native compiler execution and self-reproduction remain unproven.

Local acceptance on 2026-10-03: 358 engine tests and 64 CLI tests pass (one
opt-in cost diagnostic ignored); 102 sources typecheck and all 281 package
checks pass. Fresh release, exact compiler/package reproduction, isolated
installed-launcher execution/self-reproduction/host ABI, security/release
audits and format checks pass. All eight native samples rebuild with `cc -O2`,
run from `/private/tmp` with an empty environment, and link only `libSystem`.
The program-table sample additionally passes AddressSanitizer and
UndefinedBehaviorSanitizer execution. The compiled HTTP smoke completes six
requests with zero failures, with model hydration skipped. Linux, AI/staging,
full native compiler resource acceptance and native self-reproduction remain
open; this is not production-readiness acceptance.

### Native Compiler JSON Containers

The generated backend now supports `Json.object`/`Json.array`, typed object
setters and getters, array appends, copied object extraction, encoded array
extraction and compact encoding/display. Aliases share top-level mutations;
nested insertion/extraction preserves host deep-copy semantics, including
self-insertion snapshots. Objects encode in sorted UTF-8 key order. JSON
null/floating-point values and parsing are not implemented by this profile.

Storage admits 1024 live containers, 65536 live entries, 128 nested containers,
and 8 MiB of escaped encoding bytes. Container/entry/string storage participates
in collection; partial deep copies root source and destination. Replacement
reuses existing entries. Lookup/insertion still scan keys, and recursive copy
stack usage, fragmentation and compiler-scale memory/cost acceptance remain
open. No interpreter or Rust fallback is emitted.

The JSON differential test exposed a bootstrap dispatch inconsistency: local
JSON sends accepted only mutations, while general sends already supported
reads/encoding. Local sends now use the general dispatch path. A focused test
guards Number/Bool reads, encoding and self-insertion snapshot behavior; full
package/compiler reproduction is included in the acceptance checks below.

Sanitized differential tests cover aliases, key/control/NUL/Unicode encoding,
typed fields, nested snapshots, extracted copies, arrays, self-insertion,
field-only roots, returned string views, temporary storage reuse, collection
during deep copying, exact depth admission and depth/live-container/live-entry
failures, escaped output bounds, missing/wrong fields, kinds/arities/selectors.
The package and CI include a compiler-produced JSON example. Local acceptance
on 2026-10-03: 358 engine and 64 CLI tests pass (one diagnostic ignored), 101
sources typecheck and 279 package checks pass. Fresh release, exact compiler
and package reproduction, benchmarks, isolated installed-launcher execution,
self-reproduction and host ABI, security/release audits, formatting and diff
checks pass. All seven native samples are rebuilt with `cc -O2`, checked from
`/private/tmp` with an empty environment and link only `libSystem`; the JSON
sample also passes address/undefined-behavior sanitizers. Compiled HTTP smoke
passes six requests with hydration skipped. The built compiler's 309 messages plus its
initializer and entry exceed native 256-name function/selector tables;
an actual native-emitter probe fails with `native-c: name table limit exceeded`.
Compiler-sized lowering/emission is the next prerequisite. Config/File, native self-reproduction,
native server/install, JSON parsing, Linux/resource/AI/staging acceptance and
production readiness remain open.

### Native Compiler Cursors

The direct backend now supports the compiler's full `SourceCursor` and
`TokenCursor` message contracts. Source traversal advances by Unicode scalar
and yields a NUL scalar at EOF. Token traversal normalizes CRLF, preserves
blank lines and lone CR, omits a trailing delimiter, and yields empty text at
EOF. Relative lookahead clamps negative offsets to zero and stops safely at
EOF for signed-endpoint offsets. Remaining text and balanced call capture do
not mutate position; unclosed calls return the available suffix.

Both cursor kinds share 1024 non-moving, collectable slots. Input strings are
rooted through retained cursors, including cursors reachable only from object
fields; returned spans independently retain their input block. Cursor state
contains byte/logical offsets rather than copied token or character arrays.
Repeated distant lookahead still rescans, and views pin full input blocks;
native compiler-scale memory/cost acceptance remains open. All scans and
materialization loops consume the existing instruction budget.

Sanitized host/native differential tests cover EOF and Unicode positions,
CRLF/blank/trailing/lone-CR lines, aliases, lookahead endpoints, nested and
unclosed call capture, field-only roots, returned spans after reclamation,
temporary slot reuse, exact live-slot exhaustion, wrong kinds/arities and
unsupported selectors. The new compiler-produced package example and CI step
cover both cursors. Local verification on 2026-10-03: 357 engine and 64 CLI
tests pass (one opt-in diagnostic ignored), 100 sources typecheck, and 277
package checks pass. Fresh release, exact compiler/package reproduction,
benchmarks, isolated installed-launcher execution/reproduction/host ABI,
security and release audits, formatting and diff checks pass. All six native
samples are rebuilt with `cc -O2`, checked from `/private/tmp` with an empty
environment, and link only `libSystem`; the cursor sample also passes sanitizers.
Compiled HTTP smoke passes six requests with hydration skipped. Compiler JSON
lookup/AST containers remain the next native prerequisite, followed by Config/File.
No completed Linux run, native compiler reproduction, OS boundary removal,
native server/install, resource/AI/staging acceptance, or production readiness
is claimed.

### Native Token Buffer Storage

The generated C backend now implements `TokenBuffer.new` and append, next,
reset, count, isEmpty, join, and text without host dispatch. Shared references
observe the same cursor and retained tokens. `isEmpty` means cursor exhaustion,
not absence of retained tokens; append after exhaustion makes new tokens
readable. The public contract documentation has been corrected accordingly.

Storage is bounded to 1024 live buffers and 65536 live token entries, with an
8 MiB aggregate UTF-8 byte bound per buffer including join separators.
Unreachable buffer/entry slots are reclaimed. Object fields root buffers,
retained entries root immutable strings, and returned strings remain independent
roots. Exhausted reads produce ownerless empty strings rather than inheriting
the last allocation owner. This profile still needs compiler-scale acceptance.

Address/undefined-behavior-sanitized differential coverage verifies cursor and
alias semantics, Unicode/NUL, join/text/display, field-only roots, returned
strings, 70000 temporary buffers and subsequent string allocations, exact live
entry admission/exhaustion, exact byte admission, and kind/arity failures.
The packaged buffer sample and both source/bytecode harnesses pass, and CI
now builds/runs that sample on its platform matrix. Local macOS execution from
`/private/tmp` with an empty environment links only `libSystem`. Added CI
coverage is not proof of a completed Linux run.

Local verification on 2026-10-03: 357 engine and 64 CLI tests pass, one opt-in
diagnostic is ignored, 99 sources typecheck, and 275 package checks pass. All
five native samples are freshly emitted, compiled with `cc -O2`, and checked
against exact output. A six-request compiled HTTP smoke passes with hydration
skipped. Fresh release, exact compiler/package reproduction, benchmarks,
isolated installed-launcher execution/reproduction/host ABI, security audit,
release audit, formatting and diff checks pass. Source/TokenCursor support,
remaining collections, Config/File and
other OS adapters, exact native compiler self-reproduction, native server and
install integration, Linux/resource/AI/staging acceptance remain open. No
zero-Rust or production-ready claim is made.

### Native Classes And Object Graphs

The direct native backend now normalizes class members to direct functions with
an explicit receiver, generates numeric class/field/selector dispatch tables,
and supports constructors, scalar/implicit Unit field defaults, shared field
mutation, nested receivers, and returned object references. Unsupported
collections, protocols/function values, capabilities, and host calls still
fail closed; no interpreter or Rust runtime is linked into emitted executables.

Object storage admits 1024 stable slots with 256 field slots each. Identity is
separate and monotonic across storage reuse. A bounded worklist traces reachable
object fields and strings, preserving shared references and live cycles while
reclaiming unreachable cycles. Constructor/message receivers and arguments are
rooted during initialization and nested calls. Live-slot exhaustion collects
and retries once before failing. This is bounded prototype storage, not
compiler-scale or server physical-memory acceptance.

Sanitized differential tests cover real compiler-emitted nested message/borrowed
arguments, scalar/implicit Unit defaults, class-specific selectors, shared
mutation, dynamic strings held only in object fields, reachable/unreachable
cycles, monotonic identity retention, invalid receivers, missing fields/selectors,
arity failures, malformed/duplicate metadata, and a fully live over-capacity
graph. The packaged, fully typechecked object sample creates 5000 discarded
self-cycles and preserves aliased mutation and nested message results. It uses
owned values returned by messages to form stored aliases; move/borrow checks
were not weakened. Both source/bytecode harness checks and sanitized native
execution produce `changed!`, `second`, `2`, `2`, and `1`.

Object display still follows bytecode's identity spelling, while the source
runtime prints class names; that existing parity gap is explicitly tracked.
Collections, protocols/function values, source mappings, OS adapters, native
compiler self-reproduction/server/install integration, Linux evidence, resource
acceptance, and model/staging gates remain open.

Local acceptance on 2026-10-03: 357 engine tests and 64 CLI tests pass (one
cost-profile diagnostic ignored); 98 sources typecheck and 273 package checks
pass. Fresh release, exact compiler/package bytecode reproduction, isolated
installed-launcher execution/reproduction/host ABI, security/release audits,
format checks, and a six-request compiled HTTP smoke pass. All four native
samples are rebuilt with `cc -O2`, run from `/private/tmp` with an empty
environment, and link only `libSystem`. The final ownership-valid object sample
also passes address/undefined-behavior-sanitized execution. Model hydration was
skipped; no AI, staging, Linux, full object-display parity, Rust-free compiler,
or native-server acceptance is claimed.

### Mutable Buffer Entries

ScalarVm buffer updates now replace only the target language-owned entry's
encoded record. A linked list follows the existing source-cursor storage
pattern, with a fresh sentinel on each execution. Allocation and Unicode
content limits, alias sharing, cursor state, failed-update recovery, missing
identity behavior, and empty-record diagnostics remain covered. Older-entry
lookup remains linear; record encoding and native object storage remain.

Updating the newest of 64 buffers fell from 2,083 to 54 host-VM instructions,
with an 80-instruction regression ceiling. Focused tests also update the oldest
entry and verify that unrelated records remain unchanged. A packaged driver
checks source and executable-compiler-produced VM behavior with exact content
and allocation boundaries and reuse after failures. This is not whole-runtime
throughput or peak-memory evidence, and no instruction/resource budget or
native host capability changed.

Verification on 2026-10-02: the full engine run passes 343 tests; both focused
buffer tests pass again after the final empty-record compatibility adjustment.
All 64 CLI tests and 83-source typechecking pass. The fresh release run passes
all 251 harness checks, exact compiler/package-bytecode reproduction, and
installed launcher execution/self-reproduction/host-ABI checks from an isolated
directory. A compiled HTTP smoke completes six requests with zero failures;
the subsequent release audit passes with zero failures. Formatting and diff
checks pass.
The first release attempt correctly rejected artifacts built before the final
source adjustment; a fresh run rebuilds and verifies those artifacts.

The strict language-owned VM self probe still fails at its unchanged
500-million parent-instruction limit, sampled in `not:` called by `tail:`
during instruction dispatch. Its child budget and deadline remain unchanged.
A changed sampled stop is not proof of a completed phase or self-reproduction.
Native provider removal and full production readiness remain open.

### Validated Opcode Prefix Skips

ScalarVm dispatch now skips already-validated ASCII opcode prefixes directly
instead of rescanning them through generic `tail:`. All 14 affected prefixes
have differential empty, whitespace, quoted, newline, and Unicode operand
coverage. Generic parsing and execution/resource budgets remain unchanged.
One hundred jump dispatches fall from 18,700 to 8,700 host-VM instructions,
with a 9,500-instruction regression ceiling. This is a narrow overhead
measurement, not whole-runtime throughput or peak-memory acceptance.

The strict language-owned compiler self probe still fails at the unchanged
500-million parent-instruction limit, sampled in `bufferStorage:` while saving
a buffer record. The sampled call stack is not evidence that a compiler phase
completed. Its child limit and deadline remain unchanged; Rust provider
removal and full production acceptance remain open.

Opcode-prefix verification on 2026-10-02: all 344 engine tests and 64 CLI tests
pass; 83 sources typecheck. The fresh release passes all 251 package checks,
exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures (model hydration skipped);
release audit passes. Formatting and diff checks pass. The initial release
attempt stopped at formatting; the corrected source passed the fresh run.

### Balanced Buffer Identity Index

ScalarVm buffer identities now resolve through a language-owned skew-binary
forest, replacing the linear newest-to-oldest list. Sequential allocations
prepend one tree or merge the first two equal-sized complete trees under the
new record. Range lookup skips trees and descends a balanced tree; mutable
entry objects preserve aliases without rewriting unrelated encoded records.
The newest identity retains its direct lookup path. Execution creates a fresh
index, and missing identities, empty records, content/allocation guards, and
failed-operation recovery retain their previous behavior.

Focused checks cover all identities around merge boundaries through 1,024
allocations, signed integer endpoint and invalid identities, old/middle/new
record mutation, and reset. The largest measured lookup is 470 host-VM
instructions, with a 600-instruction regression ceiling. The existing newest
buffer update ceiling of 80 remains passing. A packaged driver covers all 128
identities, shared mutation, and invalid identities in source and compiled
modes. This does not establish whole-runtime throughput or peak-memory
acceptance; encoded record costs and native object storage remain.

The unchanged strict self probe now returns a child runtime diagnostic:
`scalar buffer allocation budget exceeded`, at
`OxCompiler::msg::lexCursor:buffer:` pc 54 after 384,740 child steps. The lexer
allocates a scratch TokenBuffer for each identifier, number, and string; those
allocations exhaust the existing 1,024-buffer ceiling. This is not successful
self-reproduction. The parent/child instruction budgets and deadline were not
widened, and no native provider was added or removed.

Indexed-buffer verification on 2026-10-02: all 346 engine tests and 64 CLI
tests pass; 84 sources typecheck. The fresh release passes all 253 package
checks, exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. The
compiled HTTP smoke completes six requests with zero failures, with model
hydration skipped; release audit, formatting, and diff checks pass. The strict
probe's buffer-allocation diagnostic above remains a failing migration gate.

### Lexer Scratch Allocation

Cursor lexing no longer allocates a TokenBuffer for each identifier, number,
or string. Local strings accumulate those values; the final token stream uses
one buffer. The executable compiler's `lex-value` mode reads `compiler.input`
and returns raw tokens without printing or validating a program. Existing
filesystem grants, lexical diagnostics, escape spelling, and cursor boundaries
are retained. No native provider or runtime budget changed.

Focused token tests include comments/CRLF, keywords, leading-zero numbers,
empty/escaped/Unicode strings, unterminated strings, unexpected symbols,
4,096-character tokens, and recovery across repeated calls. A child-runtime
test lexes 1,050 mixed tokens with a one-buffer ceiling, verifies the exact
stream/allocation count, and repeats execution after changing the source to
malformed input. The packaged harness exercises the rebuilt executable
compiler artifact under that same one-buffer ceiling in source and compiled
driver modes. Concatenation and encoded-value measurement still have costs;
this is not peak-memory acceptance or successful compiler self-reproduction.

The unchanged full self probe still exhausts 500 million parent instructions,
sampled in `measure:ceiling:` through `localStorageCharacters:value:` and
`storeLocal:value:`. It no longer reports the lexer buffer-allocation error in
this run. That sampled location does not establish a completed compiler phase.

Exploratory regression attempts exposed separate performance gaps: an
alternate entrypoint importing the entire compiler exceeded the unchanged
50-million host artifact-compilation budget, and a larger 3,300-token native
summary child fixture exceeded the unchanged 180-second deadline. The accepted
1,050-token harness uses the shipped executable compiler's `lex-value` mode;
it does not claim those larger/alternate-entrypoint cases pass.

Lexer-scratch verification on 2026-10-02: all 348 engine tests and 64 CLI tests
pass; 85 sources typecheck. The fresh release passes all 255 package checks,
exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. The full strict child
compiler probe remains failing at its unchanged parent instruction limit.

### Local Entry Storage And Size Transfer

ScalarVm now stores locals in mutable language-owned entries and links suspended
scopes instead of serializing the local table into each caller frame. Replacing
a value no longer rewrites unrelated bindings. A per-scope most-recent-entry
cache accelerates hot-name access; other lookups remain linear. Local stores,
loads, and parameter admission transfer validated Unicode size metadata instead
of rescanning retained values. Generic direct stores still measure their input.
No native provider or runtime budget changed.

Focused coverage checks a cold size cache with 64 bindings and a
5,000-character replacement, Unicode exact boundaries, signed-endpoint metadata
corruption, transactional rejection, lowered-limit compatibility, suspended
caller isolation, return reclamation, and execution reset. The replacement
fixture drops from 246,110 to 1,689 native VM instructions; loading that value
takes 1,569. Both have a 2,200-instruction regression ceiling. The packaged
`runtime-local-records` harness exercises scope isolation and recovery in source
and compiled modes. These checks do not establish total physical-memory bounds
or production timing, and the objects still depend on native storage.

The unchanged strict self probe still exhausts 500 million parent instructions,
sampled at `instructionAfterTen:` through `instructionAfterEleven:`. This is
not proof that a compiler phase completed, nor full language-owned compiler
self-reproduction. Rust removal and the remaining migration gates stay open.

Local-entry verification on 2026-10-02: all 351 engine tests and 64 CLI tests
pass; 87 sources typecheck. The fresh release passes all 257 package checks,
exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. The strict child
compiler probe remains failing at its unchanged parent instruction ceiling.

### Typed Caller Frames

Caller suspension, restoration, and diagnostic traversal now use a linked
`ScalarCallFrame` implemented in `.oox`, not JSON records embedded in a growing
serialized frame list. The original code cursor is retained and restored,
avoiding remaining-code serialization and cursor reconstruction on each call.
Stacks, checked size metadata, local counters, labels, return overrides, and
function/PC diagnostics preserve their existing contracts. Depth and aggregate
stack/local limits are unchanged. A missing caller frame fails before releasing
callee state, and execution clears abandoned payloads and resets the chain after
failure. Returned frames clear their payloads into a per-execution reusable pool,
avoiding one retained host object per sequential call. Native frame-object reuse
is checked over 100 calls, along with payload clearing after normal return and
error reset. Process-lifetime object identity reclamation remains open.

A packaged source/compiled harness checks restoration, accounting, missing
frame rejection, and recovery. Focused engine checks retain pointer identity
for a 30,000-character code cursor and preserve nested/deep trace and stack
budget behavior. This removes JSON-provider use for caller frames, not native
object/string storage or the Rust host VM. Full resource acceptance and actual
language-owned compiler self-reproduction remain open.

The final pooled-frame strict self probe still exhausts 500 million parent instructions,
sampled in `measure:ceiling:` through `call:` and `push:`. This sampled stack does not prove
completion of any compiler phase. No safety ceiling was raised, and this
failing migration probe remains separate from the passing package suite.

Typed pooled-frame verification on 2026-10-02: all 352 engine tests and 64 CLI
tests pass; 89 sources typecheck. The fresh release passes all 259 package
checks, exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. Earlier pre-pooling
full-suite/release runs were interrupted and superseded by these fresh runs.
Full language-owned compiler self-reproduction and actual Rust removal remain
incomplete; this is not full production readiness.

### Canonical String Concat Size Transfer

Child `String.concat` now derives its stack charge from checked input sizes
when both records match canonical string encoding. The additive JSON escape
profile makes the charge exact, including controls, quotes, backslashes, and
supplementary Unicode. Valid noncanonical JSON descriptors retain generic
measurement, preserving alternate escapes, field order, whitespace, and extra
fields. Operand pops reject corrupt metadata before arithmetic, and output
admission preserves exact stack limits without raising any safety ceiling.

The source/compiled harness checks Unicode encoding, exact and one-short
limits, noncanonical fallback, and recovery. Engine differential coverage
includes all codepoints 0..255, additional Unicode boundaries, empty strings,
both noncanonical operand positions, and signed-minimum metadata. A cold-cache
concat of two 5,000-character strings drops from 241,285 to 584 host-VM
instructions with a 1,000-instruction regression ceiling. Encoding/comparison
and copying still use native providers; this does not establish end-to-end
timing, total physical-memory bounds, or successful compiler self-reproduction.

The fresh strict self probe still exhausts the unchanged 500-million parent
instruction ceiling, sampled in `push:` through `finish:`. This is not proof of
a completed compiler phase. Return-value admission and other generic size
measurement paths remain, as do full self-reproduction and native-provider
removal gates.

Canonical-concat verification on 2026-10-02: all 354 engine tests and 64 CLI
tests pass; 90 sources typecheck. The fresh release passes all 261 package
checks, exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. The strict child
compiler probe remains failing at its unchanged parent instruction ceiling.
Native encoding/storage, total physical-memory and staging acceptance, and
actual Rust removal remain open; this is not full production readiness.

### Checked Return Size Transfer

Bytecode value returns carry the popped value's checked stack charge through
caller restoration, avoiding another encoded-text scan. Explicit Unit and
fall-through returns use their known charge. Callee leftovers are released
before result admission, and exact shared stack/local limits remain unchanged.
Raw noncanonical records retain their original spelling. Generic `finish:` and
constructor overrides keep measured admission, using the override's charge
rather than the discarded initializer value's charge. Nested caller overrides
are restored independently.

Underflow or corrupt size metadata aborts value return before frame/accounting
release, preserving the faulting callee trace. The source/compiled harness
checks Unicode/escape spelling, caller retention, underflow diagnostics, and
reset. Engine tests cover exact/one-short boundaries, Unit/fall-through returns,
noncanonical records, override replacement/restoration, leftover reclamation,
and invalid/signed-minimum metadata. A cold-cache 10,000-character Unicode
return drops from 241,295 to 546 host-VM instructions, guarded below 1,000.
Native storage/copying, generic measurement paths, full compiler-in-ScalarVm
self-reproduction, and actual Rust removal remain open.

The fresh checked-return strict self probe still exceeds the unchanged
500-million parent instruction ceiling, sampled in `not:` through
`instruction:` and `labelIndex:`. This sampled location does not establish
completion of a compiler phase. Full compiler-in-ScalarVm self-reproduction,
resource acceptance, and actual Rust removal remain failing or incomplete gates.

Checked-return verification on 2026-10-02: all 356 engine tests and 64 CLI tests
pass; 91 sources typecheck. The fresh release passes all 263 package checks,
exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. Full compiler-in-
ScalarVm self-reproduction still exceeds its unchanged parent instruction
ceiling; native storage, resource/staging acceptance, and actual Rust removal
remain open. This is not full production readiness.

### Compiler Execution Cost Diagnostic

The ignored engine test `compiler_self_execution_cost_profile` reads the
persisted compiler artifact and measures host self-compilation, then runs the
existing strict child driver at its unchanged 500-million-instruction,
180-second parent profile. After parent failure it inspects the retained child
fields directly, without executing more child code or changing production
runtime behavior. Run `./bin/oox verify-compiler-artifact` first, then:

```sh
cargo test --manifest-path bootstrap/engine/Cargo.toml compiler_self_execution_cost_profile -- --ignored --nocapture
```

On 2026-10-02, host emission took 48,993,716 instructions and produced 535,502
bytes using an absolute source path. The child used the portable source path
and stopped at the parent 180-second deadline: 296,925,728 parent instructions,
256,734 child instructions, child function `OxCompiler::msg::tokenForWord:`,
PC 69, depth 9. The child diagnostic field was empty because this was a parent
deadline, not a child-reported error. Path-dependent module/debug metadata means
the emitted host byte count is not the portable artifact's reproduction result.
The roughly 1,157 parent instructions per child instruction observed here must
not be extrapolated into a completion-time estimate or compiler-phase claim.

This establishes an execution-architecture problem to investigate before more
isolated hot-path optimizations. It does not close child self-reproduction,
native backend, provider removal, resource acceptance, or staging gates. The
opt-in diagnostic completed successfully as an observation test, while its
child workload failed. Fresh exact compiler/package-artifact verification and
release audit passed. The full engine/package/release suites were not rerun for
this test-only instrumentation and documentation change; their previous results
remain separate evidence.

### First Generated Native Execution

`runtime/native-c.oox` owns lowering of the compiler's bytecode into direct
C11 functions and branches. `runtime/native-driver.oox` emits through stdout;
no new native filesystem-write provider was introduced. The packaged
`examples/native-numbers.oox` exercises locals, loops, calls, saturated arithmetic,
and Bool output. The native backend rejects unsupported operations rather than
falling back to the Rust VM. This is an initial native profile, not the final
language runtime or full compiler backend.

The focused engine test compiles the backend through `.oox` compiler code,
compiles its generated C with undefined-behavior sanitization, compares output
against the host VM, and checks instruction/depth/stack/local/output exhaustion,
underflow, wrong kinds, unbound locals, integer endpoints, invalid inputs, and
recovery. Two declared source/executable-compiler harnesses cover emission and
sample conformance. The existing platform CI matrix now also compiles and runs
the packaged native example; no completed Linux run is claimed locally.

On this macOS host, the executable-compiler-produced emitter generated the
sample C, which compiled with `cc -std=c11 -O2`. Running the absolute executable
path from `/private/tmp` with an empty environment produced exactly `55`,
`9223372036854775807`, and `false`. `otool -L` lists only
`/usr/lib/libSystem.B.dylib`. The sample therefore runs without the Rust VM;
initial compiler/emitter execution still uses that VM. Native strings, objects,
collections, compiler self-reproduction, provider migration, server execution,
resource acceptance, native release/install integration, and Linux/staging
evidence remain open. See [the native profile](native-c-backend.md) for its
fixed limits and usage.

Final native-backend verification on 2026-10-02: 357 engine tests and 64 CLI
tests pass; the opt-in compiler-cost diagnostic remains ignored in the normal
suite. All 95 package sources typecheck. The fresh release passes 267 package
checks, exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Final
compiled HTTP smoke completes six requests with zero failures, with model
hydration skipped; release audit, formatting, and diff checks pass. Native
sample execution is verified on macOS only. This does not establish native
compiler self-reproduction, model acceptance, staging acceptance, or full
production readiness.
