# Zero-Rust Migration Plan

### Bounded Protocol Claim Traversal

Claims now iterate over aligned claim/container cursors, preserving first unknown
protocol errors and validation of every known claim. Thirteen differential
fixtures with and without existing diagnostics retain duplicates, empty/short
container columns, blank rows, CRLF, missing methods and error order.
A late unknown claim after 128 known rows succeeds at default depth where
recursion fails. Shared host/bootstrap/native policies assert container alignment.
Claim, requirement and metadata inventory passes no longer grow depth per row;
other compiler passes and complete type/ownership parity remain separate gates.

Six selected Rust regressions, 385 package checks, 650 tooling tests, typing and
formatting pass. macOS/offline Linux ARM64 each pass 76 optimized/sanitized linked
checks plus 24 graph, 118 compiler, 40 binding and 18 merge cases with exact
current self-bytecode reproduction. Full optimized inventories match at
86/119 accepted and 33 pending, all outcomes unchanged; all four final stderr
files are empty. Initial Linux attempts could not connect to Docker's daemon;
after starting Docker Desktop, the offline reruns pass.
Evidence: `/private/tmp/oxide-claim-rows-{linked,entries}-mac.{json,err}` and
`oxide-claim-rows-{linked,entries}-linux-restored.{json,err}`.
Release audit retains eight failures. Full-sweep sanitizer, authenticated images,
native lifecycle, complete type/ownership parity and production acceptance
remain open; Rust is not removed.

### Bounded Protocol Requirement Traversal

Requirement validation now iterates through five aligned TokenCursors, preserving
blank/short columns and first diagnostics in each conformance category.
Thirteen differential fixtures with and without prior diagnostics cover wildcard
returns, unrelated protocols, missing methods, all mismatch categories, CRLF
and row alignment. A late requirement after 128 unrelated rows succeeds at
default call depth where recursion fails. Shared host/bootstrap/native policies
assert the resulting diagnostic after blank message rows.

Four selected Rust regressions, 385 package checks, 650 tooling tests, typing and
formatting pass. macOS/offline Linux ARM64 each pass 76 optimized/sanitized linked
checks plus 24 graph, 118 compiler, 40 binding and 18 merge cases with exact
current self-bytecode reproduction. All four stderr files are empty.
Full optimized inventories match at 86/119 accepted and 33 pending, all outcomes
unchanged. Evidence:
`/private/tmp/oxide-requirement-rows-{linked,entries}-{mac,linux}.{json,err}`.
Release audit retains eight failures. Recursive protocol claims, complete
type/ownership parity, full-sweep sanitizer coverage, authenticated images,
native lifecycle and production acceptance remain open; Rust is not removed.

### Bounded Parameter-Name Extraction

The extractor now walks prefix and list TokenCursors instead of recursing per
token. Twelve differential fixtures through both entry points preserve exact
names, trailing newlines, empty/duplicate rows, CRLF, delimiters, borrowed/generic
tails and malformed/truncated behavior. Default-depth tests prove 128-row
extraction, 128-token prefix search and the existing nine-parameter rejection;
the recursive baseline exhausts depth. A shared policy asserts exact 128-row
output in host/bootstrap and optimized/sanitized native execution.

An initial early-return ownership error was repaired using the existing
String.concat copy convention. Only final-suffixed evidence applies to the
retained source. Six selected compiler-parameter Rust regressions, 385 package
checks, 650 tooling tests, typing and formatting pass. macOS/offline Linux ARM64
each pass 76 optimized/sanitized linked checks plus 24 graph, 118 compiler,
40 binding and 18 merge cases with exact current self-bytecode reproduction.
All four final stderr files are empty. Full optimized inventories match at
86/119 accepted and 33 pending, all outcomes unchanged. Evidence:
`/private/tmp/oxide-parameter-extraction-{linked,entries}-{mac,linux}-final.{json,err}`.
Release audit still fails eight gates. Full-sweep sanitizer, authenticated images,
other traversal limits, complete type/ownership parity, native lifecycle and
production acceptance remain open; Rust is not removed.

### Bounded Declaration Parameter-Limit Traversal

Function parameter-limit validation now loops over names without growing call
depth per declaration. Nine differential diagnostic cases preserve order, prior
errors, empty/blank rows, CRLF, duplicate/missing names and the eight-parameter
limit. Those cases use depth 64 to isolate unchanged recursive parameter
extraction. A separate 128-distinct-zero-parameter-function test succeeds at
default depth where the former traversal fails. The shared policy driver
checks 128 repeated names against a real zero-parameter declaration.

Five selected compiler-parameter Rust regressions, 385 package checks, 650
tooling tests, typing and formatting pass. macOS/offline Linux ARM64 each pass
76 optimized/sanitized linked checks and 24 graph, 118 compiler, 40 binding
and 18 merge cases with exact current self-bytecode reproduction. All four
stderr files are empty. Full optimized inventories match at 86/119 accepted,
one rejection and 32 instruction-budget failures, with no outcomes changed.
Evidence: `/private/tmp/oxide-declaration-limits-{linked,entries}-{mac,linux}.{json,err}`.
Release audit retains eight failures. Other recursive traversal limits,
full-sweep sanitizer coverage, authenticated images, native lifecycle,
type/ownership parity and production acceptance remain open.

### Bounded Parameter Arity Counting

Parameter/argument counts now walk a TokenCursor, preserving prefix counts,
blank rows, CRLF and saturation at nine. Twelve differential cases match the
former helper; a 128-row list succeeds at default call depth where recursion
fails. Shared host/bootstrap and optimized/sanitized native policies assert
long-table saturation. This bounds this helper only, not all signature or
declaration traversals; the eight-argument limit remains unchanged.

Verification passes 16 arity Rust regressions, 385 package checks, 650 tooling
tests, typechecking and formatting. macOS/offline Linux ARM64 each pass 76
optimized/sanitized linked cases, 24 graph, 118 compiler, 40 binding and 18 merge
checks, with exact current self-bytecode reproduction. Full optimized inventories
match at 86/119 accepted and 33 pending, all outcomes unchanged; release audit
retains eight failures. Evidence:
`/private/tmp/oxide-arity-{linked,entries}-{mac,linux}.{json,err}`.
Full-sweep sanitizer, authenticated images, native lifecycle, type/ownership
parity and Rust removal remain open.

### Bounded Protocol Metadata Lookup

Class-message metadata lookup now walks paired record/value TokenCursors rather
than recursing per record. Empty value rows remain aligned, including unspecified
return types and empty parameter/label columns. Twelve differential cases cover
exact selectors, prefixes, first duplicate matches, short/missing columns, blank
rows, CRLF, full generic/borrow identities and label text. A hit after 128 preceding
records succeeds under the unchanged default call-depth cap, while the recursive
baseline exhausts it. Shared host/bootstrap policies add long-table hit/miss
checks. This bounds lookup depth only; other protocol traversals and full source
typechecker/ownership parity remain separate gates. Exploratory string-loop
implementations exceeded native linked instruction budgets and are not retained.
Final macOS/offline Linux ARM64 paired-cursor smokes pass 76 optimized/sanitized
linked checks and 24 graph, 118 compiler, 40 binding and 18 merge cases per
platform with exact current self-bytecode reproduction. Full optimized inventories
match at 86/119 accepted and 33 pending, with no changed outcomes. All 385 package
checks, 650 tooling tests and three selected Rust regressions pass; release audit
retains eight failures. Evidence:
`/private/tmp/oxide-protocol-rows-{linked,entries}-{mac,linux}-cursors.{json,err}`.

### Declaration Delimiter Scan Cost

Opening-block search and declaration-end search now advance their existing
string cursor directly rather than invoking token helper methods and copying
temporary tokens. Twenty differential cases preserve cursor remainder, parser
flags, body depth and retained diagnostic state across empty, nested, truncated,
LF/CRLF, semicolon and delimiter-prefix inputs. On the long-header fixture,
consumeBlockStart uses 102,436 instead of 155,697 VM instructions; skipDeclarationEnd
uses 127,141 instead of 180,402. These are local scan costs, not overall compiler
speed or readiness estimates. Ordinary token helpers, resource caps, retained
releases and default Rust dispatch are unchanged.
Final macOS/offline Linux ARM64 smokes pass 76 optimized/sanitized linked
checks and 24 graph, 118 compiler, 40 binding and 18 merge cases per platform,
including exact current self-bytecode reproduction. Full optimized inventories
remain identical at 86/119 accepted and 33 pending, with no changed outcomes.
All 385 package checks, 650 tooling tests and six selected Rust regressions pass;
release audit retains eight failures. Evidence:
`/private/tmp/oxide-parser-delimiters-{linked,entries}-{mac,linux}.{json,err}`.

### Declaration Body Skip Cost

The no-argument declaration-body skipper now advances its existing string cursor
in place, removing per-token helper calls and a temporary token copy. Differential
fixtures preserve cursor remainder, nesting depth and retained diagnostic state
for empty, nested, truncated, LF/CRLF and brace-prefix inputs. In the 4,096-token
fixture, VM instruction work falls from 180,283 to 127,022 (about 29.5%). This is
a local scan measurement, not an overall compiler throughput or readiness claim.
The cursor-taking skipper and ordinary token helper are unchanged; native caps,
retained releases and default Rust dispatch remain unchanged.
Final macOS/offline Linux ARM64 smokes each pass 76 optimized/sanitized linked
checks and 24 graph, 118 compiler, 40 binding and 18 merge cases with exact
current self-bytecode reproduction. Full optimized inventories match at
86/119 accepted and 33 pending, with no changed outcomes. All 385 package checks,
650 tooling tests and five selected Rust regressions pass. Release audit still
has eight failures. Evidence:
`/private/tmp/oxide-parser-skip-{linked,entries}-{mac,linux}.{json,err}`.

### Iterative Return Header Scanning

Return-header type discovery now uses an iterative bounded scan instead of
recursive token-by-token calls. Differential fixtures preserve empty, malformed,
LF/CRLF, first-arrow and body/semicolon-stop behavior. A header with 128 prefix tokens succeeds
under the unchanged default call-depth allowance while the former recursive
scanner exhausts it. The existing borrowed-parameter signature regression now
passes. A stale return-scan test uses the current bounded-scope API rather than
the previously removed functionBodyTokens collector; its diagnostic and savings
assertions remain active. The explored return-index fast path was discarded
because native linked verification exceeded the unchanged instruction cap.
No warmed-index performance gain is claimed for the retained code.
Final macOS/offline Linux ARM64 smokes each pass 76 optimized/sanitized linked
checks and 24 graph, 118 compiler, 40 binding and 18 merge cases, including exact
current compiler self-bytecode reproduction. Full optimized inventories match
at 86/119 accepted and 33 pending, with no changed outcomes. All 385 package
checks and 650 tooling tests pass; read-only release audit retains eight failures.
Evidence: `/private/tmp/oxide-return-header-{linked,entries}-{mac,linux}.{json,err}`;
the detailed proof records the discarded index candidate separately.

### Function-Call Local Return Inference

Return-only expression inference resolves function-call initializers against
the existing current full-source declaration context. Ordinary initialized
locals and aliases can now expose return mismatches, including nested returns
and forward-declared callees. This replaces the prior same-name special case;
the per-scope cache still bounds self-reference and alias cycles. Five shared
policies cover two mismatches, matching aliases, Object acceptance and a nested
forward-declared call. The pre-fix host/bootstrap harness reproduces false
acceptance and the final focused harness passes. Ordinary argument inference,
resource limits and default Rust dispatch are unchanged. Complete lexical,
generic, method-body and ownership typing remain separate gates.
Final macOS/offline Linux ARM64 runs each pass 76 optimized/sanitized linked
checks and 24 graph, 118 compiler, 40 binding and 18 merge checks, including
exact current self-bytecode reproduction. Full optimized inventories match
at 86/119 accepted with all 33 pending outcomes unchanged. All 385 package
checks and 650 tooling tests pass; release audit still has eight failures.
Evidence uses `/private/tmp/oxide-call-alias-{linked,entries}-{mac,linux}.{json,err}`;
detailed logs and remaining gates are recorded in `docs/production-readiness.md`.

### Exact Entry Evidence Schemas

The Node entry-result verifier now rejects checker reports and inventories
whose fields differ from the exact version-1 native producer schema. Correct
digests cannot admit extra readiness claims or unknown fields, including false
extra claims and prototype-named JSON fields. Six resealed regressions reproduce
the old permissive behavior; the focused 66-test entry suites and all 650 tooling
tests pass with the stricter gate. This is evidence-contract hardening, not
authenticated provenance or migration of Node/Rust dispatch. Full entry coverage,
native lifecycle, fresh images and production acceptance remain open.
Final macOS/offline Linux ARM64 entry verification passes 24 graph, 118 compiler,
40 binding and 18 merge cases per platform, with optimized/sanitized samples
and exact current compiler self-bytecode reproduction. Full optimized inventories
remain identical at 86/119 accepted and 33 pending. All 385 package checks pass;
read-only release audit retains eight failures. Detailed evidence is recorded in
`docs/production-readiness.md` under Exact Entry Evidence Schemas.

### Same-Named Initializer Inference

Indexed local inference no longer discards labeled constructors solely because
their class name matches the new local. Explicit same-named function calls use
the current full-source declaration context for their result type. The existing
per-scope cache continues to bound bare self-reference and alias cycles.
Four shared policies cover matching and mismatched call/constructor returns;
three direct assertions keep self-reference and both sides of an alias cycle
unresolved. This does not implement complete lexical shadow resolution, bare
same-name nullary construction, assignment inference or method-body typing.
Default Rust dispatch and production acceptance remain unchanged.
Final macOS/offline Linux ARM64 linked smokes each pass 76 optimized/sanitized
checks and exact current self-bytecode reproduction. Entry verification passes
24 graph, 118 compiler, 40 binding and 18 merge cases per platform; full optimized
inventories match at 86/119 accepted and 33 pending with no changed outcomes.
All 385 package checks and 644 tooling tests pass; release audit retains eight
failures. Evidence uses `/private/tmp/oxide-same-name-*-scoped.*`; detailed proof
and candidate failures are recorded in `docs/production-readiness.md`.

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

Recursive declaration validation now requires two Result arguments, one Job
argument and zero arguments for other known method/protocol parameter types.
Twelve shared policies cover bare, nested, borrowed and later invalid arities,
valid nested Job/Result parameters and preservation of unknown-name errors.
Related selector/parameter-label scans reuse exact terminal membership and
deduplicate label handling to keep compilation within existing native budgets.
Ordinary signature emission remains non-validating. Generic compatibility,
Job transfer safety, ownership and other declaration positions remain open.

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

An explicit recursive signature-parser mode now validates nested generic type
names in method/protocol parameters against the existing known-type registry.
Ordinary signature emission remains non-validating; no mutable mode flag is added.
Eight shared policies cover unknown/nested/borrowed/later arguments and known or
forward-declared controls. Generic arity/identity/compatibility, other declaration
positions and ownership/typechecker parity remain open. Native caps, providers
and default Rust dispatch are unchanged.

Both ARM64 platforms pass the 76 linked/24 graph/118 compiler/40 binding/18 merge
optimized/sanitized samples, including eight new parameter-name policies, with
exact standalone compiler reproduction and empty stderr. Full optimized outcomes
remain 86/119 accepted, two compiler rejections and 31 instruction failures: all
33 pending outcomes unchanged. The focused harness and all 385 package checks,
643 tooling tests, 189-source typing and formatting/diff checks pass. Evidence uses
`/private/tmp/oxide-generic-type-names-*`. Eight release-audit failures and all
remaining full generic/ownership, authenticated image, native lifecycle and
production gates remain open.

### Generic Selector Type Boundaries

Selector construction now delegates complete parameter-type consumption to the
existing signature parser, keeping generic argument names out of following labels.
Six shared policies cover ordinary/borrowed/nested generics, distinct labels,
missing requirements and duplicate selectors. This removes a selector-boundary
limitation without claiming full generic argument validation/compatibility or
borrow/ownership parity. AST message names, native caps and default Rust dispatch
remain unchanged.

Final optimized full inventories agree at 86/119 accepted, two compiler rejections
and 31 instruction failures, with all 33 pending outcomes unchanged. Both ARM64
platforms pass 76 linked/24 graph/118 compiler/40 binding/18 merge optimized/
sanitized samples, including six new generic selector policies, with exact
standalone compiler reproduction and empty stderr. The focused host/bootstrap
harness and all 385 package checks, 643 tooling tests, 189-source typing and
formatting/diff checks pass. Evidence uses `/private/tmp/oxide-generic-selectors-*`.
Eight release-audit failures, full sweep sanitizer/authenticated image, full
generic/ownership/typechecker, native lifecycle and production gates remain open.

### Exact Protocol Selector Lookup

Conformance records now use the existing complete selector rather than a base
name, making overload selection independent of declaration order and excluding
wrong-label/arity siblings. Eight shared policies cover valid overloads, missing
selectors and matched methods with wrong parameter/return types. Exact diagnostic
contracts now include selector colons/labels, while AST names stay unchanged.
This resolves selector identity for the supported cases, not borrow/mutability,
generic comparison or complete ownership/typechecker parity. No caps, providers
or default Rust dispatch changed.

Final optimized sweep inventories agree at 86/119 accepted, two compiler
rejections and 31 instruction failures, with all 33 pending outcomes unchanged.
Both ARM64 platforms pass 76 linked/24 graph/118 compiler/40 binding/18 merge
optimized/sanitized samples, including eight new selector policies, with exact
standalone compiler reproduction and empty stderr. Generic-header construction
and full sweep sanitizer/authenticated image acceptance remain open.
Both focused diagnostic harnesses and all 385 package checks, 643 tooling tests,
189-source typing and formatting/diff checks pass. Evidence uses
`/private/tmp/oxide-protocol-selectors-*`; eight release-audit failures and the
remaining full signature/ownership, native lifecycle and production gates persist.

### Borrowed Declaration Base Types

An iterative cursor now retains borrowed method/protocol parameter base types
instead of skipping them, so unknown `&Missing`/`&mut Missing` declarations reject
and existing protocol base-type comparisons can detect mismatches. Eight shared
policies cover classes/protocols, later parameters and known/mismatched base types.
The comma-separated metadata still erases borrow/mutability and generic argument
identity; this does not establish ownership or complete protocol signature parity.
No native caps, capability policy or default Rust dispatch changed.

Final optimized sweep inventories match at 86/119 accepted, two compiler
rejections and 31 instruction failures, with all 33 pending entries unchanged.
Both ARM64 platforms pass 76 linked/24 graph/118 compiler/40 binding/18 merge
optimized/sanitized sample cases, including the eight shared declaration policies,
with exact standalone compiler reproduction and empty stderr. The initial recursive
patch exceeded native compilation budgets; the cursor scan passes without raising
caps. Acceptance has not increased and no throughput/ownership parity is claimed.
All 385 package checks, 643 tooling tests, 189-source typing and formatting/diff
checks pass. Evidence uses `/private/tmp/oxide-borrowed-declarations-*-final-*` and
matching final logs. Eight release-audit failures and all remaining authenticated
image, full semantic/borrow, native lifecycle and production gates remain open.

### Missing Static Emitters Reject

The static emitter's final fallback now rejects instead of silently dropping
signature-validated but unimplemented calls. Commerce's missing-local diagnostic
was caused by omitted `Session.subject` declaration code, not lost block scope.
The constant unsupported-emission error uses the existing first-error helper;
linked and ordinary bytecode generation reject partial IR. Nine shared policies
cover statement/declaration/return/condition/class paths, prior-error preservation
and a supported String control. This does not implement missing providers or
establish native capability/security, lifecycle or full semantic parity.

Final optimized sweep inventories match at 86/119 accepted, two compiler
rejections and 31 instruction failures: 33 pending and no accepted-entry regression.
Commerce now explicitly rejects missing static emission rather than losing locals.
Both ARM64 platforms pass 76 linked/24 graph/118 compiler/40 binding/18 merge
optimized/sanitized samples, with exact standalone compiler reproduction and empty
stderr. Native evidence uses `/private/tmp/oxide-static-emission-*-verified-*`.
Full sweep sanitizer and authenticated image acceptance remain open.

The commerce harness no longer expects successful bootstrap execution of partially
emitted code: it preserves bounded host typechecking and asserts the compiler's
unsupported-emission output. This does not make commerce runnable in bootstrap.
All 385 package checks, 643 tooling tests, 189-source typing and formatting/diff
checks pass; final package evidence is `oxide-static-emission-package-accepted.log`.
The constant first-error diagnostic fits native compilation budgets where named
diagnostics did not; no caps changed. Eight release-audit failures and all native
provider/security/lifecycle/production gates remain unresolved. Rust is still default.

### Nested Function Return Presence

Native declaration return-presence scanning now recognizes nested branch/loop
returns without scanning into subsequent functions. A single iterative numeric
depth state replaces block skipping; no recursion, extra body buffers or native
cap increase is introduced. Seven shared semantic policies cover valid nested
returns and missing/boundary/wrong-type rejection. The old nested-only presence
assertion is updated while literal-type inference remains unchanged. All-path
returns, reachability, full type/ownership parity and native lifecycle remain open.

Final optimized sweep inventories agree on both ARM64 platforms: 86/119 accepted,
two compiler rejections and 31 instruction failures, with 33 pending and no
accepted-entry regression. The two false no-return errors now expose instruction
limits in `oox-native.oox` and a local-scope diagnostic in commerce. Acceptance
has not increased. Both platforms pass 76 linked/24 graph/118 compiler/40 binding/
18 merge optimized/sanitized samples with exact standalone compiler reproduction
and empty stderr; full sweep sanitizer and authenticated image gates remain open.
The compact scanner passes where the initial two-state scanner exhausted native
compilation; the obsolete nested-only presence assertion is intentionally updated.
All 384 package checks, 643 tooling tests, 189-source typing and formatting/diff
checks pass. Evidence uses `/private/tmp/oxide-nested-return-*-verified-*`.
Eight release-audit failures and the remaining Rust-removal/production gates persist.

### Omitted Protocol Return Compatibility

Native protocol conformance now accepts typed implementations of requirements
whose return annotation is omitted. This normalizes only the local comparison
value; explicit return constraints and parameter/label/missing-method/unknown-type
checks remain active. Ten shared policies cover positive and negative cases.
Overloaded protocol lookup, complete host grammar/type/borrow parity, native
lifecycle and authenticated fresh-image acceptance remain open. No resource caps
or default Rust dispatch changed.

Final macOS/offline Linux ARM64 sweep inventories match at 86/119 accepted,
three compiler rejections and 30 instruction-budget failures: 33 entries remain
pending, with no accepted-entry regression or increase in acceptance. Four compiler
drivers get past false protocol return mismatch and now stop at the instruction
budget. Both platforms pass 76 linked/24 graph/118 compiler/40 binding/18 merge
optimized/sanitized sample cases, with exact standalone compiler reproduction and
empty stderr. Full sweep sanitizer coverage and authenticated image acceptance
remain open. The final three-line fix passes where larger helper/inline attempts
exhausted native compilation budgets; no caps were raised.
All 384 package/643 tooling tests, 189-source typing and formatting/diff checks pass.
Evidence uses `/private/tmp/oxide-protocol-return-entries-final-*` and
`/private/tmp/oxide-protocol-return-linked-verified-*`; eight release-audit failures
and the remaining native lifecycle/semantic/production gates remain unresolved.

### Complete Selector Duplicate Identity

The declaration pass now distinguishes complete selectors, including first-argument
colons and subsequent labels. Parameter names/types/borrow modifiers still cannot
make identical selectors into valid overloads. Ten shared policies cover classes,
protocols, named/shorthand parameters and true duplicate rejection, while AST names
and field/initializer identity are unchanged. Protocol conformance's existing
base-name lookup is a separate unresolved parity gate. No native ceiling or
default Rust dispatch changed.

Final optimized full entry sweeps agree at 86/119 accepted (up one), seven
compiler rejections and 26 instruction-budget failures; 33 roots remain pending.
Previously accepted entries do not regress. Four compiler-driver false duplicates
now expose protocol return-type mismatch; seven HTTP false duplicates now reach
instruction limits. Both ARM64 platforms pass the 76 linked/24 graph/118 compiler/
40 binding/18 merge optimized/sanitized sample cases with empty stderr and exact
standalone compiler reproduction. Full-repository sanitizer acceptance remains open.
All 384 package/643 tooling tests, 189-source typing and formatting/diff checks
pass. Evidence uses `/private/tmp/oxide-selector-{entries,linked}-{mac,linux}.*`.
Release audit still has eight failures. Rust-removal/production gates remain open.

### Linked Declaration Output Allocation Reduced

The linked declaration pass now avoids unused member/function JSON nodes while
retaining semantic registration and checks. Normal AST output and mode recovery
after success/rejection are covered by shared host/bootstrap and native policies.
No native caps, default dispatch or full typechecker claims changed.

Both ARM64 platforms pass 76 optimized/sanitized linked cases and the existing
24 graph/118 compiler/40 binding/18 merge cases. Optimized full sweeps agree
exactly at 85 accepted, 15 compiler rejections and 19 instruction-budget failures
out of 119 roots. Five JSON-container failures now expose four duplicate compiler
selector diagnostics and one missing String return diagnostic. Acceptance remains
85/119, with 34 pending; these diagnostics still require parity fixes.
All 384 package checks, 643 tooling tests, 189-source typechecking and formatting
pass. Evidence uses `/private/tmp/oxide-metadata-final-*` and
`/private/tmp/oxide-metadata-linked-final-*`. Eight release-audit failures, fresh
authenticated image acceptance and native lifecycle/semantic gates remain open.
Rust has not been removed and production readiness is not established.

### Aggregate Entry Tokens Chunked

Native entry merging now uses 16,384-row buffers and exact normalized String
chunks rather than one aggregate buffer. This removes a known merge-stage
65,536-row representation limit without increasing native caps or skipping
analysis. Stress policies exercise boundaries through 65,537 distinct rows,
while compiler/source budgets and imported-main filtering stay unchanged.
A reserved diagnostic grant returns a non-compiler policy report; the existing
ordinary checker contract is preserved. Later semantic/resource and production
gates remain open, and default Rust dispatch is unchanged.

Both ARM64 platforms pass 18 exact optimized/sanitized merge cases through
65,537 tokens, plus 24 graph/118 compiler/40 binding cases. Full sweep acceptance
remains 85/119: the five former buffer failures now reach a JSON-container limit,
alongside 19 instruction failures and ten compiler rejections. No ceiling was
raised. All 384 package checks, 643 tooling tests, 189-source typechecking and
formatting/diff checks pass. Evidence uses `/private/tmp/oxide-token-merge-verified-*`;
release audit remains at eight failures and no native production/Rust-removal
acceptance is claimed.

### Object Recognition And Compatibility Added

Object is now recognized with the host's directional universal compatibility:
expected Object accepts any inferred value, while an inferred Object-valued call
cannot satisfy a narrower String context. Argument, return and field validators
share that rule without skipping missing-return or unknown-type checks. Focused
host/bootstrap policies retain negative cases. Parameter-expression inference
remains incomplete and is not included in this parity claim. Resource limits,
default Rust dispatch and production acceptance remain unchanged.

Final ARM64 sweeps match at 85/119 accepted/evidence-bound (previously 84), with
ten compiler rejections and 24 unchanged resource failures leaving 34 pending.
Optimized/sanitized sample checks pass 24 graph/118 compiler/40 binding cases,
with exact standalone compiler reproduction. All 384 package checks, 643 tooling
tests, 189-source typechecking and formatting/diff checks pass. Evidence uses
`/private/tmp/oxide-object-final-*` plus the supported policy log; earlier failed
parameter-expression tests are retained as evidence of the unresolved inference
gap. Release audit remains at eight failures; no Rust removal or retained release
regeneration occurred.

### TokenCursor And Request Added

Two more audited host builtin types, `TokenCursor` and `Request`, are now recognized
by the supported compiler, with acceptance and rejection policies retained.
Object was explicitly deferred: host Object accepts arbitrary values, while
native type comparisons remain exact. Recognition alone would not establish
Object assignability parity. No validation bypass, runtime cap increase, default
Rust removal or production acceptance is implied by this catalog change.

Final ARM64 sweeps match at 84/119 accepted (previously 81), leaving 35 pending:
11 compiler rejections, five buffer failures and 19 instruction-budget failures.
The TokenCursor roots now get past type recognition but are not accepted; limits
remain unchanged. Both optimized/sanitized sample suites pass 24 graph/102 compiler/
32 binding cases, with exact standalone compiler reproduction. All 384 package
checks, 643 tooling tests, 189-source typechecking and formatting/diff checks pass.
Evidence uses `/private/tmp/oxide-cursor-request-*`; release audit remains at eight
failures and Rust remains the default host. Object assignability is explicitly
deferred, not included in these final results.

### Four Native Builtin Types Recognized

`SourceCursor`, `TokenBuffer`, `Function` and `Response` now belong to the supported
compiler's known types, as they already do in the host catalog. Focused policies
accept parameters/returns and borrowed method arguments while still rejecting
wrong argument types and similar but undeclared names. No runtime ceiling or
validator was bypassed. This removes a known first-diagnostic gap, not all builtin
API behavior, ownership/typechecker parity, Rust removal or production readiness.

Both ARM64 optimized sweeps now accept/evidence-bind 81 of 119 roots (previously
69), with 33 compiler rejections and five unchanged buffer-budget failures leaving
38 pending. Later type/selector/return diagnostics are retained rather than skipped.
Optimized/sanitized samples pass 24 graph/86 compiler/24 binding cases on both
platforms, with exact standalone compiler reproduction. All 384 package checks,
643 tooling tests, 189-source typechecking and formatting/diff checks pass.
Evidence is `/private/tmp/oxide-builtin-types-*`; release audit still has eight
failures, and the default Rust host and retained release artifacts are unchanged.

### Repository Entry Sweep Added

`--repository-sweep` now attempts every admitted application/example closure with
the optimized native entry checker and binds accepted results to captured source
evidence. It preserves per-root structured compiler rejection, process/resource
failure, timeout, invalid output and evidence rejection as different outcomes.
A 20-second/two-MiB host bound complements unchanged native limits. Attempting a
root is not accepting it; pending roots and aggregate coverage stay explicit.
This diagnostic remains Node-orchestrated and optimized-only, with separate
sanitizer sample checks. It does not remove Rust or establish full typechecker,
package lifecycle, authenticated bootstrap or production acceptance.

Both ARM64 optimized sweeps now attempt all 119 entries with identical outcomes:
69 accepted/evidence-bound, 45 compiler rejections and five native buffer-budget
failures. Fifty roots remain pending native acceptance. The rejection inventory
pinpoints missing builtin-type parity (`SourceCursor`, `TokenBuffer`, `Function`,
`Response`) and one selector-member duplicate diagnostic; large aggregate token
merging is the separate resource gap. No timeout/output/evidence failure occurred.
Existing optimized/sanitized sample checks remain green, all 643 tooling tests
pass, and read-only release audit remains at eight failures. Evidence uses
`/private/tmp/oxide-entry-sweep-*`; these counts are not overall production completion.

### Entry Evidence Binding Added

The native graph component exposes existing source/import reports, and a strict
Node verifier binds their digests and captured source bytes through entry graph
and compiler reports. Complete coverage of the supplied native declaration plan
is required by default; partial diagnostics list pending roots and do not claim
aggregate compiler coverage. Canonical UTF-8 hashing handles numeric keys without
JavaScript object-order drift. This is host-side evidence verification, not native
package lifecycle ownership or authenticated bootstrap. Native checker flags,
full typechecker parity, default Rust removal and production acceptance remain
unchanged and open.

Both ARM64 platforms pass eight optimized/sanitized evidence-binding cases plus
24 graph/54 compiler cases. The 38 verifier regressions, all 621 tooling tests,
384 package checks, 189-source typechecking and formatting/diff checks pass.
Repository evidence for three of 119 roots rejects under default complete coverage;
partial mode explicitly lists 116 pending roots. Release audit remains at eight
failures. Evidence uses `/private/tmp/oxide-entry-binding-final-*`.

### Isolated Entry Compiler Stage Added

`oox-package-entry-check.oox` now performs supported compiler checks over one
explicit dependency-first entry closure, filtering only imported top-level mains.
It preserves the actual root main and class main methods, rejects missing root
mains, and hashes the source bytes checked. The native graph-to-check smoke binds
orders and hashes across the two stages with optimized/sanitized executables.
Combining them in one component exceeded the compiler instruction ceiling; split
stages retain that ceiling and all existing checks. Evidence starts with
`/private/tmp/oxide-entry-check-*` and includes intermediate rejected attempts.

The checker does not independently re-admit manifests/imports and reports that
limitation explicitly. Full source typechecker parity, all repository entry semantic
acceptance, core libraries and native package dispatcher ownership remain open.
The ordinary Rust-backed package command is unchanged; this is not zero-Rust or
production acceptance.

Both macOS and offline Linux ARM64 optimized/sanitized runs pass 54 entry compiler
cases and 24 graph cases, resolving all 119 repository closures but checking only
three real repository roots semantically. Full package/tooling checks remain
384/583 passing, with 189 source files typechecked. Read-only release audit remains
at eight failures. No retained release image was regenerated or default host removed.

### Per-Entry Package Import Closures Added

The new language-owned `oox-package-entries.oox` component resolves separate
dependency-first closures for application/example roots after full import/source
admission. Unrelated entries, unused libraries and linked-only members do not
leak into a root's graph. Reports bind parent inventory, normalized edges, roles
and counts, but deliberately keep entry/compiler/package semantic coverage false.

Repository-scale budget failure required removing repeated manifest parsing and
adding a bounded 256-key bucket memo while preserving collision checks and
uncached fallback. Source declarations reset on rejection and are committed only
after successful snapshot admission. No native limit was raised. Both ARM64
optimized/sanitized entry smokes pass 24 cases and all 119 repository closures;
self-bytecode reproduction remains exact. The macOS manifest/linked regressions
pass 96/76 cases. All 384 package checks, 583 tooling tests and 188-source
typechecking pass. Logs use `/private/tmp/oxide-entry-graphs-*`; release audit
still has eight failures. Next are per-entry semantics/imported-main filtering,
core-library checks and native package execution. Default Rust removal and
production readiness remain incomplete.

### Bootstrap Bytecode And Lowered C Join Integrity Chain

The standalone staged builder now exclusively creates bytecode/C outputs and
checks their exact bytes after downstream stages, not only current-source and
seed snapshots. Persistent artifact mutation or existing evidence rejects;
`loweredCSha256` adds the compiled C input to the reported digest chain. Mocked
stage tests exercise bytecode/C changes, creation refusal and digest correctness.
Both ARM64 native optimized/sanitized builds retain exact self-reproduction and
matching source/seed/bytecode/C digests. All 583 tooling tests, 187-source package
typechecking and three focused execution checks pass. Logs use
`/private/tmp/oxide-bootstrap-artifact-chain-*`; release audit remains at eight
failures. Checkpoint integrity is not immutable storage, hostile-process race
protection or authenticated full-image/cold-bootstrap acceptance. Production
readiness and default Rust removal remain open.

### Standalone Bootstrap Binds Captured Source Bytes

Both native compiler emission stages now consume one exclusively created source
snapshot rather than rereading a mutable repository file. The transformed seed
also has exclusive creation and stage-by-stage integrity checks. Invalid UTF-8,
changed snapshots, pre-existing evidence and differing self-bytecode reject.
Reports bind current source, transformed seed and emitted bytecode with SHA-256.
Unit tests distinguish stable captured input from repository changes and verify
source/seed tampering refusal; these are orchestration tests, not hostile-process
isolation or signed provenance proofs.

Both ARM64 optimized/sanitized native gates pass with exact self-reproduction and
matching source/seed/bytecode digests across platforms. All 581 tooling tests,
187-source typechecking and three focused package execution checks pass. Final
logs use `/private/tmp/oxide-bootstrap-snapshot-*`. Read-only release audit still
has eight failures. Full image/cold-bootstrap authentication, language-owned
package lifecycle, semantic parity and default Rust removal remain incomplete.

### Bootstrap Source Replacement Guards Hardened

Known-layout seed transformations now reject unexpected intervening methods and
duplicate boundary markers instead of silently replacing unrelated implementation.
Tests include a newer seed's import lexer, unrelated helpers, alternate indentation,
ambiguous end markers and byte-identical reapplication to an already scoped seed.
These guards do not establish generic source parsing or authenticated provenance.
Both ARM64 native bootstrap/execution gates retain exact self-bytecode reproduction
and optimized/sanitized output. Focused package checks pass 3/3, 187-source
typechecking passes, and all 577 tooling tests pass. Retained release audit remains
at eight failures; no image/release refresh or default Rust removal is claimed.

### Executable Shadowing Regression Corrected

The `.oox` emitter now saves visible bindings into compiler-only locals before
shadowing declarations and restores them in reverse order at block exit. Host
interpretation snapshots at each executed declaration and restores bindings on
normal exit, return and error; assignments preceding the declaration and to other
inherited locals persist. The staged seed receives the
complete current statement emitter/checker as well as bounded lexing, so exact
self-bytecode reproduction verifies corrected emission without analyzer stubs.
This seed transition is not a refreshed full image or signed provenance.

macOS/Linux ARM64 optimized/sanitized shadowing gates pass with exact expected
output, empty stderr and exact current compiler self-bytecode reproduction.
The macOS native linked suite passes 76 cases; all 384 package checks, 576 script unit tests and
187-source package typechecking pass. A registered host/conformance/bootstrap
regression keeps the shared fixture executable in the package suite. Final evidence uses
`/private/tmp/oxide-local-shadow-{final,fixed,complete}-*`. Release audit now reports eight failures
after typechecking refreshed the ordinary symbol index; no retained release
regeneration or Rust-default removal is claimed. Broader ownership/type parity,
native package execution, full bootstrap acceptance and production gates remain.

### Runtime Shadowing Gate Is Failing

The registered local-shadow fixture and `native-local-shadow-smoke.mjs` make
shadow-slot isolation an executable correctness requirement. Then/else, nested
blocks, outer-binding initialization, inner assignment and loop shadowing must
preserve outer values. Current macOS/Linux ARM64 optimized/sanitized native execution
and the host run instead overwrite them. Exact compiler self-bytecode reproduction
still passes, demonstrating that reproducibility alone is insufficient.

The new native gate deliberately exits nonzero on the wrong output. Next is
scope-aware local storage/emission plus a bootstrap transition that reproduces
the corrected compiler, not weakening the regression or rejecting valid shadowing.
187-source package typechecking and 575 script unit tests pass. Retained release
audit now has nine failures, including the symbol index made stale by the new
fixture. Rust removal, runtime shadowing and production readiness remain open.

### Linked Declaration Visibility Advanced

Linked compiler checks now enforce declaration visibility before each supported
statement: new `let` names are unavailable to their own initializer unless an
outer declaration exists, assignments require a visible declaration, and child
branch/loop names do not escape their block. Conditions use the outer scope and
child bodies are checked recursively. Same-instance tests assert that the
linked-only mode resets after acceptance and rejection.

Final macOS/Linux ARM64 optimized/sanitized native checks each pass 76 cases
with empty stderr. Package checks pass 381/381 and
script tests 575/575; package typechecking covers 186 sources. Exact current
compiler self-bytecode reproduction and nested-receiver execution remain green.
Runtime shadow-slot isolation, ownership/typechecker parity, per-entry/core
semantic graphs, native package execution and full authenticated bootstrap/image
acceptance remain open. Rust is still the default host. The retained release
audit has eight failures; no release regeneration is claimed.

### Generated-Frame Definite Assignment Added

The compiler's linked checks now propagate initialized locals over emitted
branches, joins and loop backedges and reject reachable uninitialized reads and
message receivers after convergence. Source use-before-store, self-initialization
and branch/loop-only stores reject. This advances generated-IR definite assignment,
not lexical scope/declaration, ownership or field initialization; full typecheck
and Rust-removal flags remain false.

The growing compiler crossed the retained lexer's fixed token-entry ceiling.
Normal lexing/main stripping now use exact 16K-token chunks, with no increased
native limits. A temporary compiler derived from the trusted image's source gains
only the bounded lexer, then builds the complete unchanged current compiler and
verifies self-bytecode reproduction. No analyzer is stubbed. Per-entry/core
semantic graphs, lexical/ownership parity, native package execution and full
source-bound image/bootstrap/release acceptance remain open.
Final native macOS/Linux ARM64 runs each pass 62 linked/control-flow cases and
30 lexer boundary cases under optimized/sanitized builds. All 381 package and
575 script tests pass; typechecking covers 186 sources/one linked set/191 core
symbols. Current unified compiler self-bytecode reproduction is exact. The
retained release audit still has eight failures; no artifact regeneration is claimed.

### Linked Local Names And Library Body Validation Advanced

Linked compiler checks now reject local reads/message receivers absent from the
current emitted frame's parameters/stores, with implicit `self` only for methods
and initializers. Cross-function/message leakage is covered by regressions.
Explicit library body generation checks sets without `main` without adding a
synthetic symbol or altering ordinary compilation's entry requirement. This fixes
a previously ignored no-entry error sentinel that skipped those body checks.
Message-tail scanning is iterative; the existing native-entry and depth-16
500-token tail harnesses pass without increased limits.

These checks do not prove definite assignment, lexical block scope, ownership or
complete typechecker parity. All stores count as frame names; control-flow and
source-declaration analysis remain required. Full typecheck/Rust-removal flags
remain false, and per-entry/core graphs and native package execution remain next.
Final native macOS/Linux ARM64 optimized/sanitized runs each pass 54 cases,
including the real repository linked set. All 381 package and 573 script checks
pass; typechecking covers 185 sources/one linked set/190 core symbols. The current
macOS standalone compiler again reproduces its own bytecode exactly. Read-only
release audit still reports eight failures; no retained artifact was regenerated.

### Nested Message Receiver Stack Underflow Fixed

The compiler now emits inner message results before outer sends in expression
and statement contexts, and rejects unsupported inner receivers before runtime.
Fresh current-source native compiler builds on macOS/Linux ARM64 pass optimized
and sanitized execution across seven contexts, with receiver count/order checks
and two rejection cases. Both current standalone compilers reproduce their own
bytecode exactly. All 381 package and 573 script checks pass; 185-source package
typechecking and formatting pass.

This clears the supported nested-message receiver failure exposed by linked
reporting, not arbitrary receiver-expression/type-inference parity. Full semantic
parity, per-entry/core validation, native package execution, fresh source-bound
image/bootstrap verification and default Rust removal remain open. Retained
release evidence was not regenerated; its read-only audit still has eight failures.

### Language-Owned Linked Compiler Checks Added

The new `oox-package-linked.oox` component merges admitted dependencies per
explicit linked set and runs the compiler's declaration/call/return/condition and
bytecode-body checks. It adds unknown function-parameter type rejection and direct
unqualified-call resolution, preserves entry points and keeps sets isolated.
Fresh native macOS/Linux ARM64 optimized/sanitized execution passes cross-file declarations,
protocol contracts, rejection/recovery and the actual repository linked set.
The standalone current compiler again reproduces its own bytecode exactly.
Return scanners are iterative; a separate 500-token regression passes the default
VM depth 16, while the full compiler-check harness uses the native compiler's
existing depth 128 profile. Native ceilings are unchanged.
All 379 package checks and 573 script tests pass; current package typechecking
passes 184 sources, one linked set and 190 core symbols with no duplicates.

This advances explicit linked checks, not full package typechecking or Rust
semantic parity. Reports explicitly keep `linkedTypecheckExecuted` and
`packageTypecheckExecuted` false. Next is local-variable/control-flow/ownership
acceptance, the per-entry/core semantic graphs and native package execution.
The discovered native nested message-receiver stack underflow is addressed by
the newer verification above; broader expression-receiver parity remains open.
Current-source full-bootstrap references and release evidence
still need refresh/verification; default Rust dispatch remains intact.

### ARM64 Whole-Package Import Gate Passed

The compiler now supplies an import-oriented projection of its existing lexer,
without materializing unrelated identifiers, numbers or string payloads. It
preserves lexical errors, delimiters and immediate import continuations; normal
lexing and reuse are covered by a registered differential policy. Fresh macOS
and offline Linux ARM64 optimized/sanitized native execution each pass all 68 cases including the
real 181-source package, within unchanged instruction limits. Import admission
is no longer limited to focused fixtures on these platforms.

Current-source bootstrap verification still lacks acceptance: the retained
reference artifact differs at stage 0 after this compiler source change and
does not contain the new projection. No release regeneration or Rust-default
replacement is claimed. A fresh native staged standalone compiler build emits
its own bytecode exactly, within unchanged limits; that is separate from full
image/bootstrap verification. All 375 package and 573 script checks pass.
Next is linked semantic validation/native package
execution, alongside refreshing and verifying source-bound bootstrap evidence.

### Repository Import Cost Located

Import scanning now consumes the compiler's token buffer directly, avoiding a
serialized-token round trip. The full repository gate still exceeds its unchanged
budget. Bounded macOS/Linux ARM64 optimized/sanitized prefix probes locate exhaustion at
source 60 (`runtime/native-c.oox`), after 59 sources scan within budget; the
boundary source fits alone. Diagnostics do not prove package admission or a
performance gain. Next is reducing cumulative scanner cost, then clearing full
repository admission and advancing linked semantic validation/package execution.

### Import Validation Implementation; Repository Budget Gate Still Open

The new root-level `oox-package-imports.oox` library consumes source admission,
extracts imports through the existing compiler lexer, validates logical paths
and per-link-scope membership, rejects cycles and binds dependency orders into
a canonical inventory. Focused native macOS/Linux ARM64 optimized/sanitized tests pass,
including delimiter matching and parser reuse. Native staged compilation works;
combined compilation and full-repository import execution exceed their existing
instruction budgets. Neither limit was increased. Next is reducing scanner cost
and passing the default repository-scale smoke, then linked semantic validation
and native package build/test. This is not default Rust removal.

### Native Package Sources Bound To Snapshots

The new language-owned source-admission component requires explicit text grants
for the declared/linked source union and binds original manifest bytes, ordered
logical paths, per-source lengths/hashes and total bytes into a versioned
inventory digest. It returns no inventory on rejection, never admits a raw asset
as source text and does not consult ambient files. Fresh macOS/Linux native
optimized/sanitized runs each pass 40 cases, including all 179 repository sources,
independent hash recomputation, exact source-count/size bounds and parser reuse.

This advances source availability/content binding, not import/link semantics or
authenticated provenance. Next is checking imports against the admitted scope,
then language-owned linked typechecking and package execution. Native install/
upgrade/rollback, default Rust dispatch removal, cold-bootstrap provenance and
production/deployment gates remain unfinished. Package System documents the
reporting driver and explicit grant limits.

### Native Package Manifest Admission

The new `.oox` validator admits the full package DSL into a structured,
versioned source/link/configuration graph. It rejects duplicate declarations,
unsafe logical paths, malformed tokens, unknown active profiles and scoped
configuration conflicts without returning a partial graph. Fresh macOS/Linux
optimized and sanitized execution passes all 94 fixtures, including the real
repository manifest, exact input/container boundaries, hash collisions and
same-instance recovery. No Rust engine executes the native admission.

This is declaration/link-boundary admission, not actual linked typechecking,
source-file verification, native package build/test or installed lifecycle.
The old compiler package-plan projection remains unchanged. Next is consuming
the admitted graph in language-owned import and linked-source validation,
then package typecheck/build and harness execution. Direct `Json.array:` access
is now verified as String text on all execution paths; the earlier mismatch
diagnosis was an invalid `encode` call on a String, not a backend mismatch.
General native `Json.parse` materialization is still unsupported, while the
existing `.oox` syntax parser can consume serialized array values. Default Rust dispatch,
signed install/upgrade/rollback, trusted provenance and deployment remain open.
See Package System for the contract and explicit source-grant driver command.

### Default Package Lifecycle Is Still Rust-Owned

The current launcher inventory is explicit: `bin/oox` selects the Rust engine
when native trust settings are absent. Native selection supports file-oriented
`bytecode`, `compile`, `lower`, `build`, `run` and `serve`, but rejects package
lifecycle commands rather than falling back. Native file `build` is not the
package-wide `build` command. Successful bootstrap/site/soak verification does
not change this default boundary.

The Rust command dispatcher still owns package `new`, `typecheck`, `test`,
`doctor`, `docs`, `symbols`, `lsp-info`, `fmt`, `release`, `install` and
`security-audit`. The `.oox` compiler's existing `package-plan` projects source
paths; it is not a complete package manifest validator or linked-core admission
contract. It cannot substitute for unique roles, main membership, assets,
profiles/secrets, model declarations or explicit typecheck-set boundaries.

The manifest admission contract above now supplies the declaration graph.
Default removal still requires language-owned import/linked-source validation,
native package typecheck/build and harness execution. Native install/verify/upgrade/rollback,
trusted provenance and release/deployment verification remain required. Keep
the existing package path runnable until its replacements pass, then remove
Rust dispatch deliberately; do not treat more optional-path checks as default
host removal. Current native verification is in Production Readiness.

### Completion Requires Measured Latency Samples

Version-8 native completion requires all raw request latencies and recomputed
percentile/tail summaries for both soaks; summary-only evidence no longer passes.
The prior fresh ARM64 run already contains the required samples and revalidates
in runner and CI layouts without changing any report hash. Stripping either
soak's samples refuses publication. This does not rerun the native workloads,
establish a latency SLO or remove the default Rust host. Hosted x64, independent
cold bootstrap and the broader production acceptance gates remain open.

### Fresh Full ARM64 Native Verification Completed

A new offline Linux ARM64 runner completes the current native gate sequence,
not reused-report validation: both bootstrap/export stages, verifier build,
process/admission/TCP, selected commands/site/cancellation and both measured
8,320-request soaks. All fourteen journaled stages pass; the nine-report
version-7 receipt binds the new image and report bytes while retaining false
hosted/production acceptance. All 463 script tests and 369 package checks pass,
as does existing-release audit. Evidence:
`/private/tmp/oxide-native-journal-linux-evidence/run/`.
Hosted x64, independent cold bootstrap, default Rust-host removal,
resource/SLO enforcement, executable authority and production gates remain open.
See [Linux Native Verification](linux-native-verification.md).

### Soak Reports Bound To The Native Image

Version-7 completion also requires compiler image manifest digests in concurrent
and queued-shutdown soak reports. Both fresh Linux ARM64 soaks pass 8,320
requests; both receipt layouts reject unbound/mixed-image soak reports and
revalidate the new reports with seven retained gates. All 460 script tests pass.
This does not constitute fresh full native/hosted acceptance, immutable execution
authority, resource/SLO acceptance or Rust-host removal. See
[Linux Native Verification](linux-native-verification.md).

### Process And Selection Reports Bound To The Native Image

Completion now requires process, admission and launcher-selection report digests
to match the compiler image manifest, and checks selection platform/architecture.
Fresh Linux ARM64 runs pass the three affected gates; both report layouts reject
older unbound and mixed-image evidence. Version-6 receipts revalidate those three
fresh reports with six retained gates, not a fresh full runner. All 459 script
tests pass. Default Rust-host removal, hosted x64 acceptance, immutable executable
authority and production gates remain open. See
[Linux Native Verification](linux-native-verification.md) for the new contract.

### Expanded Linux Runner Completed

Fresh ARM64 execution now verifies bootstrap, trusted verifier, optimized and
sanitized general-process/admission/TCP suites, native site/cancellation and
concurrent soak together. A final validator checks required reports and emits
a scoped completion receipt, never hosted or production acceptance. All 384
final script tests, 369 package checks and existing-artifact release audit pass.
Evidence: `/private/tmp/oxide-completion-linux-evidence/run/`. Remaining gates
include real hosted x64 execution, default Rust-host removal, physical/SLO
acceptance, escaped-child containment and executable/authenticity hardening.

### Architecture Verification Is Explicit

The Linux CI path now fails early unless its actual runtime is x64 and retains
the observed platform, architecture and Node version as evidence. The shared
Linux runner can require x64 or ARM64 without an environment override. This
preflight does not establish hosted acceptance, trusted provenance, or remove
the Rust default host. Next acceptance work remains a real hosted Ubuntu/x64
run, then the outstanding default-host and physical/security migration gates.

### Linux ARM64 Native Bootstrap Gate Cleared

Scoped local-binding/frame-finalization/argument-transfer helper boundaries
reduce C build cost without changing semantics, C flags or resource ceilings.
Native differential/sanitizer coverage, deterministic deadline sampling and 353
script tests pass. Fresh VM lowering and macOS cold/image bootstrap/export,
image integrity and native launcher checks pass.

The full pinned Linux ARM64 container runner now passes cold-reference and
image-backed twenty-stage bootstrap/export, trusted verifier construction,
selected native commands/static-site/cancellation checks and concurrent soak
without a Rust launcher invocation. The previous image-backed deadline failure
is cleared for this environment, not by increasing or resetting its deadline.
Evidence: `/private/tmp/oxide-frame-linux-evidence/run/`.

Next gates remain hosted Ubuntu/x64 and independent cold compiler bootstrap,
default Rust-host/package lifecycle removal, physical resource and latency
acceptance, staging/model verification and authority/authenticity/race hardening.
The soak has eight concurrent clients, not parallel handlers or a production SLO.
Production readiness is not claimed. Historical failure/projection sections below
are superseded for the verified local ARM64 container; see
[Linux Native Verification](linux-native-verification.md).

Fresh package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source benchmark and installed self-reproduction/host ABI.
Six fresh compiled-host load requests pass with no failures; no model hydration
was run and the owned listener is stopped. Format/diff checks pass for the
package; existing repository-wide Rust formatting differences remain untouched.
Accepted release evidence: `/private/tmp/oxide-frame-release.log` and
`/private/tmp/oxide-frame-release-audit.log`.

### Pop And Load Build-Cost Reduction

The generated backend now keeps `pop` and local `load` out of line alongside
`push`. Native differential/sanitizer tests and 353 script regressions pass;
helper semantics, fixed build flags and all resource ceilings are unchanged.
Fresh cold-reference macOS twenty-stage bootstrap/export, image integrity and
four real native launcher build/run cases pass without Rust fallback.
Fresh-image macOS twenty-stage bootstrap/export and final-image integrity also
pass exact regeneration. The older push-only image cannot be treated as a
matching-backend seed for tool regeneration; its rejected attempt is retained.

Fresh Linux ARM64 C build samples reduce the weighted image-backed compilation
projection from about 250 to 201 seconds. This is still above the unchanged
180-second aggregate deadline before other costs. Default Rust-host removal,
Linux second-generation/verifier/site/soak and production gates remain open.
Build-time samples are not runtime throughput acceptance. Evidence:
`/private/tmp/oxide-pop-load-*`; see
[Linux Native Verification](linux-native-verification.md).

Fresh package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source benchmark and installed self-reproduction/host ABI.
Six fresh compiled-host load requests pass; no model hydration was run and the
owned listener is stopped. Package formatting/diff checks pass; repository-wide
Rust formatting remains non-clean and unrelated formatting was left untouched.
Final audit evidence: `/private/tmp/oxide-pop-load-release-audit-final.log`.

### Bootstrap C Compilation Cost

The new image-bound diagnostic measures compiler/backend/entry C using fixed
platform flags and empty environments, verifies actual snapshot digests and
projects the current six/eight build schedules. Diagnostic binaries are cleaned
up without admission/execution. All 353 script tests pass on macOS and Linux
ARM64, including thirteen cost/snapshot regressions.

Linux samples project about 250 seconds of C compilation for image-backed
bootstrap, versus about 126 seconds on macOS. Projections exclude other work,
overlapped package verification and are not bootstrap or capacity acceptance.
The actual second-generation deadline failure remains open. Next is reducing
C compilation cost without raising ceilings or resetting budgets to bypass the
gate. No fresh native bootstrap/export is claimed; default Rust removal and
production gates remain incomplete. See
[Linux Native Verification](linux-native-verification.md). Evidence:
`/private/tmp/oxide-bootstrap-cost-*`.

Fresh package release/audit pass 369 checks, exact compiler/package reproduction,
173-source benchmark and installed execution/self-reproduction/host ABI.
Existing source-matching load evidence passes audit; no fresh load or AI hydration
is claimed. Logs: `/private/tmp/oxide-bootstrap-cost-release.log` and
`/private/tmp/oxide-bootstrap-cost-release-audit.log`.

### Linux Export Strip Grant

Linux bootstrap export now grants the canonical fixed strip executable, retaining
native symlink refusal, mode checks, environment isolation and resource ceilings.
macOS selection is unchanged. All 340 script tests pass on both platforms; 190
normal/sanitized native process checks pass on macOS, including strip-symlink
refusal preserving the entry binary. Fresh macOS twenty-stage export, image
verification and four launcher checks pass.

Actual Linux reference-seeded twenty-stage bootstrap/export now passes exact
regeneration without Rust invocation and produces the seed image. Reference
artifacts originated on macOS; independent cold bootstrap and default Rust
removal remain open. Further image-backed/verifier/site/soak outcomes are recorded
separately. See [Linux Native Verification](linux-native-verification.md).
Evidence: `/private/tmp/oxide-strip-grant-*`.

Linux image-backed second-generation bootstrap fails with `execution deadline
exceeded` inside the combined seed-build/bootstrap executor. Report/export and
later verifier/site/soak gates are not completed. No ceiling is raised. Reducing
that operation's cost and rerunning the remaining gates is next; first-generation
export does not close full Linux acceptance or default Rust removal.

Separate Linux seed-image integrity, four actual launcher cases and 190 normal/
sanitized native process cases pass, including strip execution and symlink
refusal. The second bootstrap and verifier/site/soak gates remain incomplete.
Log: `/private/tmp/oxide-strip-grant-linux-smoke.log`.

Fresh package release/audit pass 369 checks, exact compiler/package reproduction,
173-source benchmark and installed execution/self-reproduction/host ABI.
Existing source-matching load evidence passes audit; no fresh load or AI hydration
is claimed. Logs: `/private/tmp/oxide-strip-grant-release.log` and
`/private/tmp/oxide-strip-grant-release-audit.log`.

### Bootstrap Linux Tool Lookup

The bootstrap stage/seed/loop/setup-tool builders and native/Node report validators
now agree on fixed platform flags: C11/O2 on macOS, plus `-B/usr/bin/` on Linux.
No inherited child environment, arbitrary flags or increased ceiling is added.
All 320 script tests pass on macOS and Linux ARM64; 188 normal/sanitized native
process checks, 94 native evidence checks and twenty macOS bootstrap stages pass.

The Linux runner passes preflight, tests, twenty stages and report construction,
then fails export because `/usr/bin/strip` is a symlink rejected by admission.
Next: canonical fixed strip grants, then Linux export/image/site/soak acceptance.
Independent cold bootstrap and default Rust removal are not complete. See
[Linux Native Verification](linux-native-verification.md). Evidence:
`/private/tmp/oxide-bootstrap-prefix-*`.

Actual Linux report-only bootstrap also passes all twenty stages with exact
regeneration, matching Linux flags and no Rust invocation; no image is exported
and physical resource acceptance remains false. Fresh local package load checks
pass six requests with zero failures using skipped model hydration; the temporary
service is stopped. No AI or staging acceptance is claimed.

Fresh package release/audit pass 369 checks, exact compiler/package reproduction,
the 173-source benchmark and installed execution/self-reproduction/host ABI.
The refreshed source-matching load report passes audit. Logs:
`/private/tmp/oxide-bootstrap-prefix-release.log` and
`/private/tmp/oxide-bootstrap-prefix-release-audit.log`.

### Bootstrap System Compiler Grants

The bootstrap adapter and native setup-tool builder now resolve Linux's fixed
compiler alias to a regular non-symlink, non-set-id executable directly under
`/usr/bin`. macOS selection, native admission, stage flags and ceilings remain
unchanged. All 316 script tests pass on macOS and Linux ARM64; twenty image-backed
macOS bootstrap stages pass exact regeneration without Rust invocation.
No new image is exported, and full Linux bootstrap/report-policy integration
and default Rust removal remain incomplete. Evidence:
`/private/tmp/oxide-bootstrap-alias-*`; see
[Linux Native Verification](linux-native-verification.md).

Actual Linux reference-seeded bootstrap now reaches native stage compilation,
then fails to locate `ld` with the unchanged C11/O2 flags and empty environment.
No Linux image is accepted or exported. Next is coordinated native stage/tool
flag and manifest/report-policy migration, without increasing ceilings.

Fresh package release/audit pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source benchmark and installed self-reproduction/host ABI.
Existing source-matching load evidence passes audit; no fresh load or AI hydration
is claimed. Logs: `/private/tmp/oxide-bootstrap-alias-release.log` and
`/private/tmp/oxide-bootstrap-alias-release-audit.log`.

### Linux Launcher Alias Grant Selection

The native launcher resolves Linux's fixed `/usr/bin/cc` alias to a regular system
executable before granting it. Strict native symlink admission, empty environments
and macOS selection are preserved. Eight resolver tests and private-umask fixture
coverage bring the complete suite to 295, passing on macOS and Linux ARM64.
Four real launcher run/build/publication/preservation cases pass on both platforms.
Test images are not accepted exports. Bootstrap grants/flags/report policy and
full Linux acceptance remain next; default Rust removal is not complete.
See [Linux Native Verification](linux-native-verification.md).

Fresh macOS twenty-stage image-backed bootstrap/export and manifest verification
pass, followed by all four launcher checks against that exported image at
`/private/tmp/oxide-linux-alias-export`. CI includes the focused smoke and retained
report; full Linux bootstrap/image and hosted CI are not yet accepted.

Fresh package release/audit pass 369 checks, exact reproduction, 173-source
benchmark and installed self-reproduction/host ABI. Source-matching existing load
evidence passes audit; no fresh load or AI hydration is claimed. Logs:
`/private/tmp/oxide-linux-alias-release.log` and
`/private/tmp/oxide-linux-alias-release-audit.log`.

### Linux Application Build Lookup Integrated

`NativeCompilerBuild` now uses fixed `-B/usr/bin/` lookup on Linux for source and
bytecode builds, with empty compiler-child environments and unchanged grants,
admission and ceilings. macOS argv and Linux crypto marker behavior are retained.
All 286 script tests pass on macOS and actual Linux ARM64; 72 optimized/sanitized
native build cases pass on both platforms with explicit canonical compiler grants
on Linux. This fixes the application's linker lookup
policy, not the separate bootstrap stage builders or image report contract.
Full Linux bootstrap/site/soak acceptance and default Rust removal are still open.
See [Linux Native Verification](linux-native-verification.md).

Twenty macOS image-backed bootstrap stages pass exact current entry regeneration
without Rust invocation. Linux native build additionally rejects the symlink
`/usr/bin/cc`; explicit canonical-compiler tests preserve symlink refusal while
the installed-launcher compiler alias remains unaccepted. No new image is exported.

Fresh host release passes 369 package checks, exact reproduction, benchmark and
installed self-reproduction/host ABI. Audit initially refused a stale load digest;
six fresh compiled-host requests pass with zero failures and repeated audit passes.
Model hydration was skipped and the owned server stopped. Logs:
`/private/tmp/oxide-linux-builder-*`. These host checks are not Linux package or
AI/staging/production acceptance.

### Linux Lookup Candidate Established

The opt-in Linux build profiler compiles both generated compiler/backend C
references using fixed `-B/usr/bin/` lookup with an empty child environment and
unchanged limits. The baseline remains failed. Sixteen focused tests pass on
macOS and Linux and all 286 host script tests pass. This establishes a candidate
for explicit platform-specific build policy, not an accepted native image.
See [Linux Native Verification](linux-native-verification.md) for reports and
required builder/manifest/fixture integration. Default Rust removal and all
remaining platform/production gates are still open.

Fresh host release/audit pass 369 package checks, exact bytecode reproduction,
the 173-source benchmark and installed self-reproduction/host ABI. Verification
logs and diagnostic reports are retained at `/private/tmp/oxide-linux-prefix-*`.

### Linux Execution Available; GCC Gate Fails

The local Docker daemon is now running and an isolated Linux ARM64 attempt found
a concrete portability failure: 18 of the initial 277 script cases cannot link
with GCC 12.2 in an empty environment (`cannot find 'ld'`). A minimal C probe
reproduces it. Added a repeatable Linux gate with early toolchain preflight,
preserved diagnostics and six argument/destination guard tests. The failed
containers were removed after saving evidence. See
[Linux Native Verification](linux-native-verification.md).

All 283 host script tests, 369 package checks and fresh host release/audit pass,
including exact reproduction and installed self-reproduction/host ABI. Evidence:
`/private/tmp/oxide-linux-gate-*`, `/private/tmp/oxide-linux-native-evidence/` and
`/private/tmp/oxide-linux-toolchain-evidence/`.

Next is explicit compiler/linker resolution preserving the empty-environment
contract, followed by all Linux bootstrap/image/site/soak gates. No Linux image
is accepted; VM-generated C remains a seed dependency. Production/staging,
physical/security, independent cold bootstrap and default Rust removal remain
incomplete. No source compiler/runtime change or raised limit bypasses this failure.

### Descriptor-Bound Bootstrap C Admission Accepted

Setup C now opens non-following/non-blocking, admits the descriptor against
preflight identity, reads a reference-sized bound and rechecks descriptor/path
metadata before exact C comparison. Eight deterministic race/read regressions
bring focused tests to 29 and the script suite to 277, all passing. Full twenty-
stage image-backed bootstrap passes exact regeneration/nested-import execution
with no Rust launcher invocation. Fresh release/audit pass 369 package checks,
exact reproduction and installed self-reproduction/host ABI. Evidence:
`/private/tmp/oxide-tool-bound-read-*`. See
[Native Bootstrap Stage Execution](native-bootstrap-process.md).

This binds the read to its admitted descriptor, not later executable invocation.
Concurrent-write freezing, directory reservations, executable leases, independent
cold bootstrap, Linux/staging, production gates and default Rust removal remain
open. Compiler/runtime sources and quotas are unchanged; no new image exported.

### Bootstrap Tool Artifact Preflight Accepted

Generated setup-tool C must now be regular, single-linked, non-set-id and exactly
sized before any read. This prevents FIFO blocking and rejects symlink/linked/
mis-sized snapshots; setup executables also reject hard links. Eight added tests
include a bounded FIFO subprocess and equal-size byte-mismatch negative control.
All 21 focused and 269 script tests pass. The full twenty-stage image-backed
bootstrap passes exact regeneration/source/nested-import execution with no Rust
launcher invocation. Fresh release/audit pass all 369 package checks, exact
reproduction and installed self-reproduction/host ABI. Evidence:
`/private/tmp/oxide-tool-snapshot-*`. See
[Native Bootstrap Stage Execution](native-bootstrap-process.md).

Compiler/runtime sources and ceilings are unchanged, with no new exported image.
Check/read/exec races, executable leases, physical/security, Linux/staging,
independent cold bootstrap and default Rust-host removal remain incomplete.

### Native Request Latency Evidence Added

Sequential and eight-client native soaks now retain per-case monotonic latency
summaries with exact counts and tested nearest-rank percentiles. Both final local
runs pass 8,320 requests, resource-retention gates, clean shutdown and port rebinding.
Healthy p50/p99 measure 0.604/2.420 ms sequential and 4.861/10.350 ms concurrent.
All 261 script tests, 369 package checks, fresh release/exact reproduction,
installed self-reproduction/host ABI and release audit pass. Evidence:
`/private/tmp/oxide-soak-latency-*`. See
[Native Service Resource Soak](native-service-soak.md#per-request-latency-evidence).

No compiler/runtime change, quota increase or new bootstrap. Diagnostic client
latencies do not establish production SLOs, parallel handlers or hostile capacity.
Linux/staging, physical/security, independent cold bootstrap and default Rust-host
removal remain open.

### Full Platform Script Gate And Failed-Run Evidence

The configured macOS/Linux gate now runs the complete script test glob, locally
passing all 258 tests. Native evidence upload runs even after failure/cancellation
and includes all 25 generated JSON reports, adding missing seed-bootstrap,
process-admission and compiler-build evidence. Successful preceding checks still
require evidence; missing files on unsuccessful runs warn without masking failure.
Structured workflow checks and fresh package/release/audit acceptance pass,
including 369 package checks, exact reproduction and installed self-reproduction/
host ABI. Evidence: `/private/tmp/oxide-platform-evidence-*`.

This is CI coverage/evidence configuration, not an observed hosted/Linux pass.
The local Docker daemon is unavailable. Compiler/runtime sources are unchanged;
default Rust removal, independent cold bootstrap and production exit gates remain
open.

### Trusted Verifier Destination Preservation Accepted

The native verifier build helper refuses preexisting output files/directories/
symlinks before compiler execution instead of accidentally reusing an installation.
Six focused regressions preserve installed bytes/inodes/modes and permit new paths
with spaces. A real native verifier build and reuse rejection pass; the new tool
also passes repository native command, source failure, signal and site checks.
All 258 script tests, 369 package checks, fresh release/exact reproduction,
installed self-reproduction/host ABI and release audit pass. Evidence:
`/private/tmp/oxide-verifier-destination-*`. See
[Standalone Native Image Verifier](native-image-verifier-tool.md).

The compiler image is unchanged. Destination reservation races, atomic two-file
installation, independent trust/cold bootstrap, Linux/staging, production gates
and default Rust-host removal remain open.

### Native Source-Mode Site Workflow Accepted

Verified repository selection now exercises real HTTP source-mode serving with
explicit dependency and HTML/CSS asset grants. Five requests verify exact page
and stylesheet bytes, HEAD framing, ambient-file denial and following healthy
recovery; the native service exits cleanly. CI retains the bounded site result.
All 252 script tests, 369 package checks, fresh release/exact reproduction,
installed self-reproduction/host ABI and release audit pass. Evidence:
`/private/tmp/oxide-native-site-*`. See
[Native Backend Selection](native-backend-selection.md#source-mode-static-site).

The accepted compiler image is unchanged. This does not migrate the default
production listener, delete Rust, prove independent cold bootstrap, implement
PHP/hot reload or establish deployment, Linux/staging and security/capacity gates.

### Selected Native Failure Recovery Accepted

Repository-selected native `compile`, `run` and `build` now have real-image
source-rejection coverage: all three preserve direct native exit status and
diagnostics, leave an existing executable's bytes/inode/mode and output directory
entries intact, and recover to successful execution and exact valid compilation.
The existing CI smoke report retains these results. All 252 script tests, 369
package checks, fresh release/exact reproduction/installed self-reproduction/host
ABI and release audit pass. Evidence: `/private/tmp/oxide-native-failure-*`.
See [Native Backend Selection](native-backend-selection.md#rejected-source-and-recovery).

Verification only; the accepted compiler image is unchanged. Default Rust-host
removal, independent cold bootstrap, publication crash durability, executable
leases/check-exec races and remaining production gates are not complete.

### Real Native Service Signal Lifecycle Accepted

Verified repository selection passes SIGINT/SIGTERM with both idle services and
accepted partial requests. Four real native cases require exact healthy response,
correct 130/143 launcher exit, clean diagnostics and immediate port rebinding.
Partial acceptance is acknowledged before signalling; EOF retains only the interim
response, not final success. Idle shutdown measures about 3 ms; active shutdown
about 1,003 ms, including cleanup after the unchanged 1,000 ms connection deadline.

All 252 script tests, 369 package checks, fresh release/exact reproduction,
installed self-reproduction/host ABI and six default compiled-host requests pass.
CI uploads the four signal/timing/rebind records through the existing selection
smoke. No compiler/runtime changes or new bootstrap; default Rust-host removal,
crash durability, capacity, race/physical/security/platform/AI gates remain open.
See [Native Backend Selection](native-backend-selection.md#real-service-cancellation).
Evidence: `/private/tmp/oxide-native-signal-*`.
Final release audit passes; all owned verification processes have exited.

### Empty Backend Selection Rejected Without Fallback

Native selection is now based on variable presence, not nonempty concatenated
values. Exporting even one empty native setting cannot silently invoke Rust;
only unsetting all three selection variables restores the existing engine path.
Seven added marker-engine regression cases pass, as do all 26 focused tests and
252 script tests. Real accepted-image bytecode/compile/lower/run/build/serve and
exact TCP/clean-exit checks pass, including empty-selection rejection.

Fresh release/audit, 369 package checks, exact reproduction, installed
self-reproduction/host ABI and six default compiled-host requests pass. The owned
listener is stopped. No compiler/runtime changes or new image/bootstrap claim.
Default Rust-host removal and broader race/physical/security/platform/capacity/AI
gates stay open. See [Native Backend Selection](native-backend-selection.md).
Evidence: `/private/tmp/oxide-native-empty-selection-*`.

### Repository Native Backend Opt-In Accepted

`bin/oox` can select the accepted native image with an explicit independently
trusted verifier and manifest digest. Verification precedes candidate execution;
failed trust/configuration or unsupported commands never fall back to Rust.
Literal argv/caller cwd, empty child environments, exit status and verifier
cancellation are covered by 19 focused tests; all 245 script tests pass.

Real native bytecode/compile/lower/run/build/serve checks pass, including exact
TCP response/clean exit, wrong-digest and tampered-launcher rejection. Fresh release
passes 369 package checks, exact reproduction, installed self-reproduction/host ABI
and six default compiled-host load requests. CI configures the same smoke on
macOS/Linux, not an observed Linux acceptance claim. See
[Native Backend Selection](native-backend-selection.md).
Final release audit passes; all owned verification processes have exited.
Evidence: `/private/tmp/oxide-native-select-*`.

This reuses the accepted arity-tail compiler image without compiler/runtime changes
or a new bootstrap. Default Rust selection, package lifecycle commands, executable
leases/check-exec races, cold independence and broader physical/security/platform/
capacity/AI gates remain open. This is opt-in progress, not zero-Rust completion.

### Compiler Argument Scanner Margin Improved

Shared identifier argument handling saves 34,933 combined-entry VM instructions:
49,909,875 of the unchanged 50-million ceiling, with 90,125 left (about 0.18%).
Thirty-three differential comparisons preserve cursor/arity behavior. All 139
compiler tests pass (two diagnostics ignored), as do 226 script tests and fresh
release's 369 package checks, exact reproduction, installed self-reproduction/
host ABI, six load requests and final audit.

Source-current macOS ARM64 image `build/install/native-arity-tail-2026-10-09`
passes twenty image-backed stages, exact regeneration, 66 optimized/sanitized
publication cases, relocation, installed self-build and 1,033 optimized/sanitized
image-verifier cases without a Rust launcher.
Cold references still use the bootstrap VM. Compiler scalability, physical/
security acceptance, Linux/staging and default Rust-host removal remain open.
See [Compiler Budget Optimization](compiler-budget-optimization.md).
Evidence: `/private/tmp/oxide-arity-tail-*`.

### Mixed-Client Recovery Regression Accepted Locally

The full native TCP suite passes four optimized/sanitized default/service cases
with a healthy request queued during an active trickled header. Slow-peer absolute
deadlines remain unchanged; healthy responses and server counters match exactly.
Raw connection/closure timings are retained, and all 226 script tests pass.
Fresh release, all 369 package checks, exact artifact reproduction, installed
self-reproduction/host ABI and final audit pass. All owned verification processes
have exited.
This reuses `build/install/native-receipt-2026-10-09` without runtime/compiler
changes or a new bootstrap claim. It does not implement parallel handlers,
establish hostile-load capacity/latency SLOs or remove the default Rust host.
Linux/staging and the broader migration gates remain open. See
[Native Service Resource Soak](native-service-soak.md#mixed-slow-and-healthy-clients).

### Bounded Concurrent-Client Resource Regression Accepted Locally

The accepted receipt image passes 8,320 native HTTP requests with eight clients
in flight, 2,080 recovered handler failures, stable four-descriptor samples and
464 KiB post-warmup RSS growth. The sequential regression also passes; all 225
script tests pass. Fresh release, all 369 package checks, exact artifact
reproduction, installed self-reproduction/host ABI and final audit pass.
All owned verification processes have exited. Both modes shut down cleanly and immediately rebind their
ports. CI runs both and preserves separate reports. This is verification-only,
not new bootstrap acceptance, parallel-handler implementation, default Rust-host
removal or production capacity. Linux/staging, hostile slow-client load, physical
enforcement and remaining migration gates stay open. See
[Native Service Resource Soak](native-service-soak.md#bounded-concurrent-clients).

### Slow-Client Recovery Regression Accepted Locally

Four optimized/sanitized default/service scenarios pass in the full native TCP
suite using `build/install/native-receipt-2026-10-09`: trickled incomplete headers
cannot renew the absolute connection deadline, and a subsequent healthy request
succeeds in the same server process with exact wire bytes and correct counters.
All 222 script tests, 369 package checks, fresh release/exact artifact reproduction,
installed self-reproduction/host ABI and final release audit pass. All owned
verification children have exited. This adds verification and CI coverage, not a runtime
change, new bootstrap or default Rust-host migration. Linux and concurrent-load
acceptance remain open, as do the broader production gates. See
[Native Service Resource Soak](native-service-soak.md#slow-client-deadline-recovery).

### Native Publication Receipt Integrity Accepted

The new macOS ARM64 image `build/install/native-receipt-2026-10-09` rejects
noncanonical whole receipts before publication and preserves existing executable
bytes/inodes on rejection. Thirty component and 66 full-entrypoint optimized/
sanitized cases, twenty image-backed bootstrap stages with exact regeneration,
relocation/native commands/self-build and 1,033 image-verifier cases pass.
Bootstrap reports no Rust launcher invocation; ceilings remain unchanged.

The combined entrypoint passes at 49,944,808 VM instructions (55,192 spare).
All 221 script tests, 369 package checks, fresh release/audit, exact package
reproduction and six compiled-host load requests pass. Model hydration was skipped
and the listener is stopped. Default Rust-host removal, cold-bootstrap independence,
physical enforcement, signatures, race protection, Linux/staging and AI gates
remain open. No new cold bootstrap was run. See
[Native Publication Receipt Integrity](native-publication-receipts.md).
Earlier snapshots below are historical, not zero-Rust completion claims.

### Native Bootstrap And Publication Gates Reopened Successfully

The macOS ARM64 image `build/install/native-push-2026-10-09` passes cold and
image-backed twenty-stage bootstrap with exact regeneration and unchanged
deadlines. Fifty optimized/sanitized full-entrypoint build/publication cases,
relocation, installed native commands/self-build and 1,033 optimized/sanitized
image-verifier cases pass. Only the operand push helper has an inlining boundary;
runtime guards, instruction charging and fixed C flags are unchanged.

Sixteen native-focused unit tests, 221 script tests, 369 package checks, fresh
release/audit and six compiled-host load requests pass. The combined entrypoint
fits the unchanged VM ceiling at 49,942,485 instructions, with only 57,515 spare.
Cold seed references used existing VM harnesses explicitly; image-backed bootstrap
reports no Rust launcher invocation. Default Rust-host removal, cold-bootstrap
independence, physical enforcement, signatures, directory-race protection,
Linux/staging and AI acceptance remain open. See
[Generated Native Execution](native-c-backend.md). Historical failed drafts below
do not supersede these verified native image results.

### Native Build-Time Diagnosis

An isolated diagnostic-only profiler now fingerprints C inputs and measures
fixed-flag, bounded builds without admitting or exporting executables. Thirteen
focused tests and the full 221-test script suite pass. The entrypoint C build
takes 37.34 seconds, the largest measured cost; the six large bootstrap builds
extrapolate to roughly 123 seconds before remaining work. Reduce generated-C
build cost without relaxing the 180-second native deadline or exact regeneration.
No new image is accepted. See [Native Build Profiling](native-build-profiling.md).

### Compiler Budget Gate Reopened

The current combined entrypoint passes the unchanged 50-million VM gate at
49,941,939 instructions after exact signature-table and scan-prefilter work.
The margin remains narrow; native bootstrap/image and release verification are
still separate gates. Fresh package release, exact artifact reproduction and
final release audit pass, with 138 compiler unit tests, 369 package checks,
208 script tests and six compiled-host load requests passing. The native
bootstrap retry failed the unchanged 180-second deadline after a stale C reference
was refreshed through the accepted native backend. No image was exported; all
owned children are stopped. Next: reduce native bootstrap build time without
raising ceilings, then verify image/publication/relocation gates. See
[Compiler Budget Optimization](compiler-budget-optimization.md).
Historical failed drafts below do not supersede this fresh budget-test result.

### Frontend Budget Progress

An updated standalone native frontend now compiles the full current entrypoint
within unchanged native limits after statement-buffer, iterative-header and
arity-cache optimizations. Focused source/bootstrap VM regression checks pass.
This diagnostic seed bridge does not replace the twenty-stage image acceptance
gate. Fresh package release still fails self-compilation at the unchanged
50-million VM budget; no new image is accepted. Quantitative phase diagnostics
show significant lexing/static-validation costs as well as body emission. Next:
reduce total frontend cost, then repeat native bootstrap and release gates.
See [Native Build Publication](native-build-publication.md).

### Native Build Publication Draft

Destination creation and executable publication now have native mode implementations
and launcher delegation, with exclusive native directory authority, snapshot
identity/mode checks and executable-only publication grants. Fourteen optimized/
sanitized component cases pass against the exact production dispatch prefix; all
208 script tests pass, including three fail-closed acknowledgement cases.
Typecheck and formatting pass. See [Native Build Publication](native-build-publication.md).

This ownership transfer is **not accepted**: full native self-compilation of the
expanded entrypoint exceeds the existing instruction budget. The unchanged
accepted source compiles under the same grants, and a phase probe reaches body
emission before failure. No ceiling was raised, host fallback introduced, or new
native image accepted. Guard consolidation and fewer message declarations did
not remove the bottleneck. Last accepted image:
`build/install/native-report-2026-10-09`. Evidence:
`/private/tmp/oxide-native-build-publication-*.log` and
`/private/tmp/oxide-publication-phase.log`.

Next: improve native frontend body-emission efficiency, then rerun full compiler
build, isolated bootstrap, relocation/installed commands and source-matching
release checks. Keep startup, cold bootstrap, default Rust-host replacement and
all remaining hardening/platform/AI gates in scope. Component tests do not prove
this transfer complete or establish production readiness.

Package release fails building `oox-native.oox` at the bootstrap artifact VM's
50-million-instruction budget in `bytecodeBodyStatement:`. Release audit rejects
six stale/incomplete evidence gates. Security passes with zero warnings, but no
fresh release/image or load evidence is accepted for the draft. This is a frontend
body-emission bottleneck in both VM and native execution, not proof that physical
limits should be raised.

### Native Bootstrap Report Construction

`NativeImageManifest.bootstrapReport` now owns report fields, artifact sizes,
fingerprints, fixed claims and final evidence validation. The Node adapter binds
snapshots and raw receipts, invokes the native operation and transports accepted
JSON. Duplicate receipt fields reject before emission. The thirty-field schema,
twenty measured rows, resource ceilings and false physical-resource claim remain
unchanged. See [Native Bootstrap Report](native-bootstrap-report.md).

The macOS ARM64 image `build/install/native-report-2026-10-09` passes the isolated
twenty-stage bootstrap from `build/install/native-launcher-build-accepted-2026-10-09`,
including exact native tool regeneration. All 26 native optimized/sanitized report
cases pass on the exported image. Fresh compiled-host load passes six requests
with zero failures; hydration was skipped and the temporary listener stopped.
CI runs and retains the new report check. Logs:
`/private/tmp/oxide-native-report-*.log`.

Relocation, exact IR/C reproduction, installed commands and compiler self-build
pass. All 205 final script tests, 86 native evidence cases and 1,033 standalone
verifier cases pass, with optimized/sanitized checks and source/VM parity.
Formatting and diff checks pass. Host engine/provider unit suites and TCP
integration are not rerun for this report-only ownership change.

Fresh 172-source/four-model package build and full release pass all 367 checks,
exact compiler/package reproduction, benchmarking (1,224,473 source bytes),
installed execution/self-reproduction and host ABI. Final source-aware release
audit passes with matching benchmark/security/load digests and zero security
warnings. The first implementation exceeded the instruction budget; retaining
fingerprints and replacing repeated JSON-prefix copying with an encoded suffix
fixed it under unchanged ceilings. Only the accepted/final verification logs
establish this milestone, not the earlier diagnostic runs.

Next: migrate startup/publication and remaining bootstrap orchestration, then
replace the default Rust-host path. Receipt transport and cold bootstrap remain
host-owned. Report validation is not measurement-producer authentication.
Executable races/sandboxing, physical limits, signing/rollback, durability and
Linux/staging/AI gates remain. Actual zero-Rust completion and production
readiness are not claimed. Older sections retain their historical acceptance
state rather than the current report-construction ownership.

### Native Command Build Ownership

The installed launcher no longer constructs C-compiler flags or directly invokes
`cc` for `build`, `run` or `serve`. A source-to-bytecode stage preserves compiler
diagnostics and its existing budget. Native `compiler.mode=build-bytecode` then
lowers the IR, validates the C envelope, publishes C, constructs fixed compiler
argv, checks the child and admits the executable. Only generated IR and config/
profile options reach that stage; application grants remain separate. Missing
build support, contaminated receipts or missing executables fail without host
fallback. No instruction/output/capture/deadline ceiling was raised.

Accepted image on macOS ARM64:
`build/install/native-launcher-build-accepted-2026-10-09`, starting from
`build/install/native-tool-setup-2026-10-09`. Twenty bootstrap stages, exact
executor/tool regeneration, relocation and exact bytecode/C reproduction pass.
Real compiler self-build and exact IR/C reproduction pass. All 205 script tests,
48 launcher cases and 36 native optimized/sanitized build cases pass. Real TCP
build/run/serve, public API and signal cleanup pass, including 71 normal and 71
sanitized routing cases. Fresh compiled-host load passes six requests with zero
failures; hydration was skipped and the temporary listener stopped. Malformed IR
now rejects before publication or compiler execution. The overlapping bootstrap
deadline failure and initial single-stage launcher draft are diagnostic, not
acceptance evidence. Logs: `/private/tmp/oxide-native-launcher-build-*.log`.

Fresh 172-source/four-model build and full release pass all 367 package checks,
exact compiler/package reproduction, benchmarking (1,220,116 source bytes),
installed execution/self-reproduction and host ABI. Final source-aware audit
passes with matching benchmark/security/load evidence and zero security warnings.
Formatting, JavaScript/shell syntax and diff checks pass. Previous engine/provider
unit suites are not rerun; this milestone changes the `.oox` compiler entrypoint
and launcher, not the host runtime or native provider implementation.

Next: move command startup/publication and bootstrap startup/report transport
into `.oox`, then replace the default Rust-host path. Cold bootstrap, executable
races/sandboxing, physical limits, signing/rollback, durability and Linux/staging/AI
gates remain. Actual zero-Rust completion and production readiness are not claimed.

### Native Bootstrap Tool Setup

The image-backed bootstrap no longer directly invokes `cc` from Node. The initial
process executor and seed-policy tool now use the native compiler's build mode;
the other nine C builds already run through the native bootstrap executor.
The adapter supplies fixed source/compiler/publication/directory grants and
checks exact acknowledgement, independently emitted C and executable metadata.
Old images without build mode fail explicitly without a host-build fallback.
Cold first-image creation retains host compilation; startup/report transport and
shell launcher build commands are not migrated by this change.

Accepted macOS ARM64 image: `build/install/native-tool-setup-2026-10-09`, starting
from `build/install/native-compiler-build-2026-10-09`. All twenty stages, exact
executor/tool regeneration, relocation, bytecode/C reproduction and installed
command checks pass. All 195 script tests pass, including thirteen setup-helper
cases. Logs: `/private/tmp/oxide-native-tool-setup-*.log`.
Fresh release verification passes the 172-source/four-model build, all 367
package checks, exact compiler/package reproduction, benchmarking (1,219,724
source bytes), installed execution/self-reproduction and host ABI. Final
source-aware audit passes with zero security warnings and existing matching
six-request/zero-failure load evidence; live load and the preceding native/engine
suites are not rerun for this adapter-only change. Formatting/syntax/diff checks pass.
The report schema and resource ceilings are unchanged; setup C-build receipts
are not additional measured stage rows. This remains a trusted-image bootstrap,
not compiler authentication or physical-resource acceptance.

Next: migrate remaining startup/report ownership, then replace the default
Rust-host path. Cold bootstrap, executable races/sandboxing, signing/rollback,
durability and Linux/staging/AI gates remain. Actual zero-Rust completion and
production readiness are not claimed. Older milestone sections below describe
their acceptance state at the time, not remaining setup-tool ownership today.

### Native Compiler Build Mode

The combined `.oox` compiler entrypoint now owns capability-granted
source-to-executable construction through `compiler.mode=build`: compilation,
lowering, C publication, fixed platform-specific compiler arguments, child result
checks and executable admission. This enables migration of initial executor/tool
construction without inventing another host compiler wrapper. The adapter and
shell launcher have not yet switched their initial build calls to this mode.
See [Native Compiler Build](native-compiler-build.md). Existing resource ceilings,
trust roots, physical-limit and executable-race restrictions are unchanged.

The compatible macOS ARM64 cold image is
`build/install/native-compiler-build-seed-2026-10-09`. Relocation and exact
bytecode/C reproduction pass. Native optimized/sanitized suites pass 26 compiler
build, 64 Process, 56 admission, 178 executor and 1,033 tool-policy checks with
source/VM parity. All 182 script, 462 engine and 64 CLI tests pass; two existing
runtime diagnostics remain ignored. Final-source package build, 367-check
release, exact compiler/package reproduction, installed self-reproduction/ABI
and source-aware audit pass. Benchmark: 1,219,724 source bytes; security has zero
warnings and six load requests have zero failures. Hydration was skipped and the
temporary host stopped. Export now uses native symbol stripping plus exact
post-strip bytecode reproduction to remain below the 8 MiB payload-grant limit.
Cold C seeds were regenerated after the backend change; incompatible old-image
and deadline-failed attempts are diagnostic rather than accepted evidence.
An isolated image-backed run from the compatible cold image passes with unchanged
limits and exports `build/install/native-compiler-build-2026-10-09`.
The final image passes relocation and exact bytecode/C reproduction. Concurrent
load can still consume the outer bootstrap deadline; this is not physical-budget
acceptance.
Next: use the new build mode for initial executor/policy-tool construction, then
move remaining startup/report transport and replace the default Rust-host path.
Logs: `/private/tmp/oxide-compiler-build-*`. Actual zero-Rust completion and
production readiness are not claimed.

### Regenerated Image Tool Build

The regenerated image-verification/publishing tool no longer uses a direct Node
C-compiler call. A separate native `build-image-tool` operation independently
checks exact seed/regenerated C equality, publishes that C, constructs fixed
platform-specific build arguments, admits the compiler receipt and executable,
then acknowledges success. The adapter still transports C and starts the tool;
this is not yet full language-owned startup or packaging orchestration. Initial
process-executor and seed-policy-tool builds still use Node, as does cold seed
construction. See [Native Bootstrap Stage Execution](native-bootstrap-process.md).

The macOS ARM64 image `build/install/native-tool-build-2026-10-09` bootstraps from
`build/install/native-seed-builds-2026-10-09`. Its twenty-stage loop and exact
executor/tool regeneration pass with two native initial seed builds, six native
stage builds and the separate native regenerated-tool build. All 166 optimized/
sanitized executor cases, 1,033 native tool-policy cases with source/VM parity and
182 script tests pass, as does the 172-source,
four-model package build and full 367-check release. Exact compiler/package
artifact reproduction, installed execution/self-reproduction/ABI and the final
source-aware release audit pass. Benchmarking covers 1,215,701 source bytes;
security has zero warnings and six compiled-host load requests have zero failures.
Hydration was skipped and the temporary host stopped. The image relocates and
exactly reproduces bytecode/C. Acceptance logs: `/private/tmp/oxide-native-tool-build-*.log`.
Remaining default Rust-host, physical-limit, sandbox,
signing/rollback, durability and Linux/staging/AI gates are unchanged. Actual
zero-Rust completion and production readiness are not claimed.

### Native Initial Seed Builds

The image-backed `--from-image` bootstrap path now builds and admits the initial
compiler and backend seeds inside `.oox`, then continues its twenty-stage loop
and six generated C builds in the same invocation. Node no longer invokes the
C compiler for those two initial seeds on that path. Before starting seed
construction, the native tool policy checks the starting image's manifest,
payload hashes/relationships and bootstrap evidence. The supplied format-3 image
is still a trusted root; this is not cryptographic compiler authentication.

Accepted locally on macOS ARM64: `build/install/native-seed-builds-2026-10-09`,
starting from `build/install/native-bootstrap-loop-final-2026-10-09`. Two initial
and six generated native C builds, twenty stages, exact executor/tool regeneration,
relocation and exact bytecode/C reproduction pass. The build receipts remain
outside the twenty measured stage rows. All 148 optimized/sanitized executor
cases, 1,033 tool-policy cases with source/VM parity and 182 script tests pass.
The 172-source/four-model package and full 367-check release pass, including exact
artifact reproduction and installed self-reproduction/ABI verification. Benchmark:
1,214,049 source bytes. Security has zero warnings; six compiled-host load requests
have zero failures, hydration was skipped and the temporary host stopped. The
source-aware release audit passes with matching evidence digests. Engine/CLI
suites were not rerun; core compiler/provider code is unchanged. Acceptance logs
use `/private/tmp/oxide-native-seeds-*.log`.

The cold C-seed path remains the first-image setup. CI now explicitly performs
a cold bootstrap followed by an image-backed bootstrap for its tested image.
The adapter still compiles/builds the process executor and auxiliary tools,
supplies paths/grants, rechecks evidence and transports report/export. Next:
move those remaining executor/tool builds and startup/report transport into the
native toolchain, then replace the default Rust host. Physical limits, races,
sandboxing, Linux/staging/AI acceptance and signing/rollback remain open.
Actual zero-Rust completion and production readiness are not claimed.

### Single-Process Native Bootstrap

The `.oox` executor now owns the twenty-stage loop, six generated C builds,
output admission/publication and generated-executable binding in one invocation.
Node no longer iterates the execution program or restarts the executor for each
new binary. It transports logical path/grant bindings, sets up initial seeds
and auxiliary tools, rechecks completed evidence and assembles the report.

`Process.admitExecutable` requires an explicit `--execute-directory` grant;
ordinary working-directory grants cannot admit binaries. Admission and launch
check file kind, execute mode and identity; dynamically admitted binaries must
use their granting directory. This is not content authentication or sandboxing.
The loop streams its own program once and reuses parsed rows for argv generation,
remaining within existing resource ceilings. See
[Native Bootstrap Stage Execution](native-bootstrap-process.md) and
[Native Process Execution](native-process.md).

Accepted locally: `build/install/native-bootstrap-loop-final-2026-10-09` on
macOS ARM64. Twenty stages, six builds and exact executor regeneration pass;
the image relocates and exactly reproduces bytecode/C. Optimized/sanitized
admission/process/executor suites pass 56/56/134 checks, alongside 86 evidence
and 1,025 tool-policy checks with source/VM parity. Engine/CLI tests pass 462/64,
all 178 script tests pass, and the 172-source/four-model build and 367-check
full release pass, including exact artifact reproduction and installed ABI.
The benchmark covers 1,211,763 source bytes. Security has zero warnings and six
compiled-host load requests have zero failures; hydration was skipped and the
temporary host stopped. Resource ceilings remain unchanged.
The final source-aware release audit passes with matching evidence digests.

Next: move initial seed/auxiliary tool builds and the remaining startup/path/report
transport into the native toolchain, then replace the default Rust-host path.
Physical enforcement, check/exec races, sandboxing, Linux/staging/AI acceptance,
signing/rollback and durability remain open. Actual zero-Rust completion and
production readiness are not claimed.

### Native Output Admission Before Publication

Captured stage stdout now passes shared `.oox` stage-output admission before
publication, not only the later staged-file recheck. Wrong stdout and missing
reference grants cannot become staged output or accepted receipts. Existing
exact comparison and C capture-prefix/later regeneration rules are unchanged.
See [Native Bootstrap Stage Execution](native-bootstrap-process.md).

`build/install/native-stage-output-2026-10-09` passes twenty stages, six native C
builds, exact executor regeneration, relocation/exact reproduction, 130
optimized/sanitized executor cases and 1,025 native policy/source-VM parity cases.
All 178 script tests, the 172-source/four-model build, full 367-check release and
source-aware audit pass. Benchmark output is 1,203,397 bytes; installed execution/
self-reproduction/ABI pass, security has zero warnings and six load requests
have zero failures. Engine/CLI unit suites were not rerun for this milestone.

Next: language-owned iteration, dependency state, executable/path binding and
remaining seed/tool setup. Node still owns those pieces and report transport.
Physical enforcement, executable identity races, sandboxing, Linux/staging/AI,
signing/rollback, durability and default Rust-host replacement remain open.
Actual zero-Rust completion is not claimed.

### Native Stage Command Semantics

Stage argv is now derived by `.oox` from its own executable bootstrap program:
resource profile, config flags/values and source names are no longer assembled
by Node. The transport supplies logical absolute input/output path bindings.
Missing/relative bindings fail before child execution; host argument/config
overrides cannot change the command. Build-name checks use the same program,
removing the separate build table. See
[Native Bootstrap Stage Execution](native-bootstrap-process.md).

`build/install/native-stage-argv-2026-10-09` passes twenty stages, six native C
builds, exact executor regeneration, relocation/exact reproduction, 86
optimized/sanitized executor cases and 1,025 native policy cases. All 178 script
tests, the 172-source/four-model build and full 367-check release pass, including
exact reproduction and installed ABI checks. Final source-aware audit passes with
matching benchmark/security/load digests. Benchmark output is 1,203,104 bytes;
security has zero warnings and six load requests have zero failures. Engine/CLI
unit suites were not rerun for this milestone.

Next: move remaining seed/tool setup, dependency iteration and executable/path
binding into the language. Node still owns those pieces and report transport.
Physical enforcement, executable identity races, child sandboxing,
Linux/staging/AI, signing/rollback, durability and default Rust-host replacement
remain open. Actual zero-Rust completion is not claimed.

### Native Generated C Builds

The six generated-stage C builds now execute in `.oox`, with native stage/build
name and source admission before publication, fixed compiler argv, empty
environment and child-result rejection before dependent execution. Node no
longer directly invokes the C compiler for those six steps. Initial seeds,
executor and auxiliary tools still use the host build path. See
[Generated C Builds](native-bootstrap-process.md#generated-c-builds).

`build/install/native-stage-build-2026-10-09` passes twenty stages with all six
native C builds, exact executor regeneration, relocation/self-reproduction,
44 optimized/sanitized executor cases and 1,025 native policy cases. All 178
script tests, the 172-source/four-model build and full 367-check release pass,
including exact reproduction and installed ABI checks. Final source-aware release
audit passes with matching security/benchmark/load digests. Benchmark output is
1,200,617 bytes; security has zero warnings and six load requests have zero
failures. Engine/CLI unit suites were not rerun for this milestone.

Next: move remaining seed/tool builds and orchestration into the language,
including safe binding of freshly generated executables. Node still launches
executors, prepares seeds/tools and transports argv/paths/counters/reports.
Physical enforcement, executable identity races, child sandboxing,
Linux/staging/AI, signing/rollback, durability and default Rust-host replacement
remain open. Actual zero-Rust completion is not claimed.

### Native Bootstrap Stage Executor

Actual measured stages now use `.oox` `Process.runText`, with metadata rejection
before child execution and receipt admission before stdout publication. Node's
direct stage spawning/C resource probe path is removed. Exact executor C
regeneration is required before export, and the evidence schema binds the
process-driver source. See [Native Bootstrap Stage Execution](native-bootstrap-process.md).

`build/install/native-stage-executor-verified-2026-10-09` passes twenty exact
stages, relocation/self-reproduction, 28 optimized/sanitized executor cases and
1,025 native policy cases. All 178 script tests, the 172-source/four-model build,
367-check full release and source-aware release audit pass. Benchmark output is
1,198,384 bytes; security has zero warnings and six load requests have zero
failures. Engine/CLI suites were not rerun for this milestone.

Next: move C-build execution and remaining orchestration into the language.
Node still starts the executor, binds argv/paths, prepares seeds/tools, invokes
the C compiler and transports counters/references/reports. Physical enforcement,
executable identity races, child sandboxing, Linux/staging/AI, signing/rollback,
durability and default Rust-host replacement remain open. This is local stage
execution acceptance, not actual zero-Rust completion.

### Native Process Provider

The native backend now implements [Process.runText](native-process.md) rather
than delegating spawning to Rust: granted existing executable/cwd keys, literal
arguments, empty environment, bounded text capture and process-group cleanup.
Cancellation preserves the service shutdown handler. The compiler types this
native-only builtin; AST/VM execution fails closed. Process-only setup is omitted
for other capabilities, with no resource-ceiling increases.

`build/install/native-process-isolated-2026-10-09` passes twenty exact bootstrap
stages, relocation/self-reproduction, 56 optimized/sanitized native process cases
(including invoking the C compiler) and 1,025 native policy/source/VM cases.
All 178 script, 461 engine and 64 CLI tests pass, with two existing engine tests
ignored. The 171-source/four-model build and full 367-check release pass, including
exact reproduction, benchmarking (1,195,783 bytes), installed execution/ABI and
the final source-aware audit. Six compiled-host load requests have zero failures;
hydration was skipped, the listener is stopped, and security has zero warnings.
Language formatting, syntax and diff checks pass; the repository-wide Rust
formatting check remains unclean and was not bulk-fixed.

Next: migrate Node's bootstrap stage execution onto this provider and retain
mandatory native output/child/completion admission. Existing grants bind at
startup; freshly generated executables need fresh binding or explicit scoped
admission. Node still owns spawning/orchestration transport today. Executable
identity races, physical enforcement, escaped descendants, Linux/staging/AI,
signing/rollback, durability and default Rust-host replacement remain open.
This is accepted local provider progress, not actual zero-Rust completion.

### Language-Owned Child-Result Admission

`.oox` now admits the raw probe receipt for every bootstrap command before its
stdout can be accepted, staged, built or used by a dependent command. It owns
stage metadata, outer probe status/signal, exact single-record framing, bounded
JSON/schema validation, exact-integer resource representation and child
exit/signal/timeout policy. Node's bootstrap resource parser and child-success
checks are removed without fallback; it only decodes the accepted receipt for
report transport. See [Child-Result Admission](native-bootstrap-evidence.md#child-result-admission).

The fresh macOS ARM64 `build/install/native-child-result-2026-10-09` image passes
twenty exact stages with mandatory child-result admission and completion,
relocated compiler reproduction and 1,025 optimized/sanitized native policy
cases with source/VM parity. All 178 script tests and the 171-source/four-model
package build pass. Refreshed compiled-host load evidence has six requests and
zero failures; hydration was explicitly skipped and the temporary listener is
stopped. Security audit passes with zero warnings.
Full release passes 367 package checks, exact compiler/package reproduction,
benchmarking (1,183,811 bytes), and isolated installed execution/self-reproduction/
ABI checks. Final source-aware audit passes with matching benchmark/security/load
digests. Formatting, syntax and diff checks pass; engine/CLI unit suites were not
rerun because compiler/provider code and resource ceilings are unchanged.
Evidence: `/private/tmp/oxide-child-result-*.log`.

Next: replace Node spawning with a capability-scoped native process provider and
language-owned orchestration. Path binding, setup, spawning/C compilation,
counters, accepted-receipt/report transport and cleanup remain host-owned.
Receipts do not authenticate process identities or prove physical resource
budgets. Signing/rollback, durability, Linux/staging/AI acceptance and default
Rust-host replacement stay open. Actual zero-Rust completion is not claimed.

### Native Process-Group Cleanup Accepted Locally

The resource probe now establishes a dedicated process group before execution,
forwards cancellation and deadlines to that group, and kills residual workers
before reaping its leader. An exited leader remains waitable during cleanup so
its PID cannot be reused. Background children retaining output pipes and
TERM-ignoring descendants are covered by focused regressions. See
[Process Lifecycle Boundary](native-bootstrap-evidence.md#process-lifecycle-boundary).

All 177 script tests, the 171-source/four-model build and full release pass,
including 367 package checks, exact artifact reproduction, benchmarking and
isolated installed execution/self-reproduction/ABI checks. The fresh macOS ARM64
`build/install/native-process-cleanup-2026-10-09` image passes twenty exact native
stages and completion without Rust launcher use, relocation/reproduction and 837
optimized/sanitized policy cases. Final source-aware audit, formatting, syntax
and diff checks pass. Existing matching load evidence was reused; engine/CLI unit
suites were not rerun. Evidence: `/private/tmp/oxide-process-cleanup-*.log`.

This is an OS-boundary prerequisite, not language-owned spawning. Node child-result
admission, process transport and orchestration still remain; detached sessions,
forced probe termination, host crashes and Linux acceptance are not covered by
the local macOS checks. Next: language-owned child-result admission, then an
explicitly capability-scoped native process provider. All existing signing,
rollback, durability, default Rust-host and platform acceptance gates stay open.

### Language-Owned Executable Bootstrap Program Accepted

The twenty-stage bootstrap is now an executable JSON program emitted in `.oox`,
not a sequence encoded in Node. Language records select binaries, profiles,
compiler modes/configuration, source/artifact grants, output names and C build
points. The generic transport can execute only registered seeds or previously
accepted/built binaries; all dependency bindings are checked before execution.
Native stage preflight/output admission remain mandatory, and native completion
rejects shortened programs before report/export. See
[Language-Owned Bootstrap Evidence](native-bootstrap-evidence.md).

The final macOS ARM64 image is
`build/install/native-bootstrap-program-final-2026-10-09`. Fresh export and
verification-only runs pass twenty stages and native completion without Rust
launcher use. Relocation and 837 optimized/sanitized/source/VM tool cases pass
with deterministic emission, independent command expectations and completion
parity. All 175 script tests pass, including 50 transport regressions and
truncated-program rejection. The 171-source package build and full release pass
367 package checks, exact compiler/package reproduction, benchmarking (1,180,172
bytes), and isolated installed execution/self-reproduction/ABI checks. Final
source-aware audit passes with matching benchmark/security/load digests and zero
failing checks. Six refreshed compiled-host load requests have zero failures;
hydration was skipped and the temporary listeners are stopped. Formatting,
syntax and diff checks pass; engine/CLI unit suites were not rerun because
compiler/provider code and resource ceilings are unchanged.
Evidence: `/private/tmp/oxide-bootstrap-program-*.log`.

This moves command/dependency/build decisions into the language, not the process
provider itself. Explicit seed/tool setup, spawning/C compilation, path transport,
counters, resource/report handling and cleanup remain host-owned. Signing/rollback,
physical durability, Linux/staging and AI acceptance, and default Rust-host
replacement remain open. Actual zero-Rust completion remains unproven.

### Native Bootstrap Stage Authority Accepted

Executable acceptance now lives in `.oox`: a seed-built native policy tool
approves the fixed twenty-stage metadata contract before execution and compares
stdout before generated artifacts are built or used. It owns reference selection,
the exact bytecode transport newline, fixed execution/rejection outputs, and
admission/capture of first nested and entry C outputs. Node no longer compares
stage output bytes. The regenerated combined compiler must reproduce the policy
tool's C exactly, with native approval before its build. See
[Language-Owned Bootstrap Evidence](native-bootstrap-evidence.md).

The 171-source package build, 124 script tests, twenty-stage fresh export and
final verification-only bootstrap pass. The current image is
`build/install/native-stage-authority-2026-10-09`; relocated execution/reproduction
and 773 optimized/sanitized tool cases pass with source/VM acceptance/tamper
parity. Six compiled-host load requests have zero failures, hydration was skipped,
and the temporary listener is stopped. Full release passes all 367 package checks,
exact compiler/package artifact reproduction, 171-source benchmarking (1,171,676
bytes), and isolated installed execution/self-reproduction/ABI checks. Final
source-aware audit passes with matching benchmark/security/load digests and zero
failing security/load checks. Formatting, syntax and diff checks pass; engine/CLI
unit suites were not rerun because compiler/provider code is unchanged.
Evidence: `/private/tmp/oxide-stage-authority-*.log`.

The host still owns stage sequencing/index tracking, spawning, resource-report
transport, input staging and cleanup. Tool bootstrap/admission is outside the
twenty resource rows. Seed trust and independent snapshots are not signatures
or hostile-host protection. Process migration, signing/rollback, physical
durability, Linux/staging and AI acceptance, and default Rust-host replacement
remain open. Actual zero-Rust completion remains unproven.

### Bootstrap Compiler Headroom Accepted

Before extending native bootstrap acceptance, the combined compiler had only
41,101 instructions left under its unchanged 50-million budget. A profiled
block-scanner prefilter now avoids redundant exact comparisons for non-brace
tokens while preserving nesting, diagnostics, cursor position and buffered output.
The production-budget test uses 49,165,876 instructions instead of 49,958,899,
restoring 834,124 instructions of headroom. HTTP compilation uses 26,459,182.
No resource ceiling, token admission rule or runtime provider changed.

Focused exact-token/Unicode/control/substrings/cursor-exhaustion tests and all
124 script tests pass. The 171-source package build and fresh macOS ARM64
`build/install/native-bootstrap-headroom-2026-10-09` image pass twenty exact
bootstrap stages without Rust launcher use. Relocated CLI/bytecode/C reproduction
and 409 optimized/sanitized image-tool cases pass. Combined C output is 1,640,779
bytes under the unchanged 2 MiB ceiling. Six compiled-host load requests have
zero failures; hydration was skipped and the listener is stopped. Full serial
verification passes 460 engine and 64 CLI tests with two existing diagnostics
ignored. Full release passes 367 package checks, exact compiler/package
reproduction, 171-source benchmarking (1,166,084 bytes), and isolated installed
execution/self-reproduction/ABI checks. Final source-aware audit passes with
matching benchmark/security/load digests and zero failing security/load checks.
Formatting and diff checks pass.
Evidence: `/private/tmp/oxide-bootstrap-headroom-*.log`.
Stage orchestration and exact output comparison remain host adapters; native
stage acceptance, signing/rollback, physical durability, Linux/staging and AI
acceptance, and default Rust-host removal remain open. Actual zero-Rust completion
is unproven.

### Native Bootstrap Input Authority Accepted

Both export and verification-only bootstrap now require native
`inspect-bootstrap-inputs` before the success report. `.oox` owns the fixed
fourteen-input inventory and compares raw snapshots with hashes pinned before
the first stage. Missing inputs/configuration cannot shrink it, and the Node
original-input byte comparison loop is removed without fallback. Tool-source
checks bracket inspection. See [Native Image Assembly](native-image-assembly.md).

The 171-source package build, 124 script tests and 409 optimized/sanitized
image-tool cases pass, including source/VM acceptance/tamper parity and rejection
of each required input's changed/missing bytes or absent digest. Six compiled-host
load requests pass with zero failures; hydration was skipped and the listener is
stopped. The fresh macOS ARM64
`build/install/native-bootstrap-input-authority-2026-10-08` export and verification-only
run pass twenty exact bootstrap stages without Rust launcher use. Relocated
CLI/bytecode/C reproduction and all 409 fresh-image tool cases pass. Full release
passes 367 package checks, exact compiler/package reproduction, 171-source
benchmarking (1,165,836 bytes), and isolated installed execution/self-reproduction/
ABI checks. Final source-aware audit passes with matching benchmark/security/load
digests and zero failing security/load checks. Formatting, JavaScript syntax and
diff checks pass. Compiler/provider code and resource ceilings are unchanged;
engine/CLI suites were not rerun.
Evidence: `/private/tmp/oxide-bootstrap-input-*.log`.

Stage orchestration and exact output comparison, initial input staging,
receipt/report handling and recursive cleanup remain adapters. This is not source
authentication or a live-tree lease. Signing/rollback, physical durability,
Linux/staging and AI acceptance, and default Rust-host removal remain open.
Actual zero-Rust completion is unproven.

### Native Snapshot Close Admission Accepted

The generated native provider now rejects a read grant when descriptor close
fails, before its snapshot or mode metadata is admitted. It frees the pending
allocation, does not retry interrupted closes and releases prior snapshots on
later failure. No host fallback or resource ceiling was added.
See [Native Snapshot Permission Metadata](native-snapshot-metadata.md).

The fresh macOS ARM64 `build/install/native-snapshot-close-2026-10-08` export
passes twenty exact bootstrap stages and relocated CLI/bytecode/C reproduction
without Rust launcher use. Snapshot checks pass 51 optimized/sanitized cases
(16 faults, five compiler rejections); 52 asset cases, 307 image-tool cases and
publication checks (42 runtime rejections, eight compiler rejections, 30 faults)
pass. Engine/CLI tests pass 459/64 cases with two existing diagnostic ignores;
124 script tests and six zero-failure compiled-host load requests pass. Hydration
was skipped and the listener is stopped. Combined compilation takes 49,958,899
instructions and emits 1,640,295 C bytes under unchanged limits. Full release
passes all 367 package checks, exact compiler/package reproduction, 171-source
benchmarking (1,164,223 bytes), and isolated installed execution/self-reproduction/
ABI checks. Final source-aware audit passes with matching benchmark/security/load
digests and zero failing security/load checks. Formatting, JavaScript syntax
and diff checks pass.
Evidence: `/private/tmp/oxide-snapshot-close-*.log`.

Input staging, receipt/report handling and recursive cleanup remain adapters.
Signing/rollback, physical durability, Linux/staging and AI acceptance, and
default Rust-host removal remain open. Actual zero-Rust completion is unproven.

### Native Tool Source Authority Accepted

Native `inspect-tool-sources` replaces repeated Node source comparisons around
fresh image export. `.oox` owns the eight required modules and verifies raw
snapshots against hashes captured before compilation, before and after each
packaging operation. Missing/changed sources or malformed digests never fall
back to host policy. Independent snapshots are not source authentication or
hostile live-tree protection. See [Native Image Assembly](native-image-assembly.md).

The 171-source package build, all 124 script tests, 307 optimized/sanitized
image-tool cases and six zero-failure compiled-host load requests pass. Source/VM
parity covers acceptance and tamper rejection. Hydration was skipped and the
listener is stopped. The macOS ARM64
`build/install/native-tool-source-authority-2026-10-08` export passes twenty exact
bootstrap stages and all native source-check acknowledgements without Rust
launcher use. Relocated CLI/bytecode/C reproduction and all 307 fresh-image
optimized/sanitized tool cases pass. Full release passes all 367 package checks,
exact compiler/package reproduction, 171-source benchmarking (1,164,173 bytes),
and isolated installed execution/self-reproduction/ABI checks. Final source-aware
audit passes, including matching benchmark/security/load digests and zero failing
security/load checks. Formatting, JavaScript syntax and diff checks pass.
No compiler/provider or resource ceiling changed; engine/CLI suites were not
rerun. Evidence: `/private/tmp/oxide-tool-source-authority-*.log`.
Input staging, report serialization, receipt handling and recursive cleanup
remain adapters. Signing/rollback, physical durability, Linux/staging acceptance
and default Rust-host removal remain open. Actual zero-Rust completion is unproven.

### Native Evidence Preflight Authority Accepted

Fresh exports replace duplicate Node evidence policy with the existing native
`.oox` manifest/evidence validator before directory creation. Read-only preflight
pins the intended manifest digest once; publication inputs cannot replace it.
Native preparation/publication repeat validation, and final verification checks
that original digest. Compatibility callers retain host checks. Input staging,
report serialization, source-change guards, receipt parsing and recursive cleanup
remain adapters. See [Native Image Assembly](native-image-assembly.md).

All 124 script tests and 255 optimized/sanitized image-tool cases pass on the fresh
macOS ARM64 `build/install/native-evidence-authority-2026-10-08` image. Twenty
exact bootstrap stages and relocated CLI/bytecode/C reproduction pass without
Rust launcher use. Full release passes 367 package checks, exact compiler/package
reproduction, 171-source benchmarking (1,162,818 bytes), and isolated installed
execution/self-reproduction/ABI checks. Final source-aware audit passes, including
matching benchmark/security/load digests and zero failing security/load checks.
Formatting, JavaScript syntax and diff checks pass; resource ceilings are unchanged.
No compiler/runtime provider changed; engine/CLI and load suites were not rerun.
Evidence: `/private/tmp/oxide-native-evidence-authority-*.log`.
Signing/rollback, cleanup migration, physical durability, Linux/staging acceptance
and default Rust-host removal remain open. This is not production readiness or
actual zero-Rust completion.

### Native Directory Verification Authority Accepted

Native snapshot identity and `.oox` receipt comparison now replace duplicate
Node directory preparation and post-publication checks on fresh exports.
The trusted native tool runs `inspect-directories` before writes and
`verify-owned` afterward, both pinned to the original creation receipt.
Verification failure never falls back. Compatibility callers retain checks;
receipt parsing, input staging/evidence preflight and ownership-aware cleanup
remain adapters. See [Native Directory Snapshots](native-directory-snapshots.md).

`build/install/native-directory-identity-authority-2026-10-08` passes twenty exact
bootstrap stages and relocated native reproduction without Rust launcher use.
All 61 optimized/sanitized provider cases, fourteen injected faults, eleven
compiler rejections and 237 image-tool cases pass. All 459 engine, 64 CLI and
121 script tests pass (two diagnostic ignores remain), as do the 171-source
package build and six zero-failure compiled-host load requests; the listener
is stopped. Combined C is 1,640,197 bytes and compilation uses 49,957,853
instructions under unchanged ceilings. Full release passes all 367 package
checks, exact compiler/package reproduction, 171-source benchmarking (1,162,818
bytes), and isolated installed execution/self-reproduction/ABI checks. Final
source-aware release audit passes, including matching benchmark, load and security
source digests. Evidence: `/private/tmp/oxide-directory-identity-*.log`.
Identity snapshots are not retained inode leases or live-tree transactions.
Cleanup migration, signed activation/rollback, physical durability,
Linux/staging acceptance and default Rust-host removal remain open. This is not
production readiness or actual zero-Rust completion.

### Native Directory Snapshot Policy Accepted

Native read-only directory admission and `.oox` exact 0700 policy now replace
the standalone shell directory-type checks. The verifier and actual fresh native
export bind six explicit `--directory-read` grants. The provider retains no read
descriptors and cannot read file bytes, publish outputs or create directories.
Pre-publication ownership/mode checks, the final host directory-type guard and
ownership-aware cleanup are still adapters, not eliminated.
See [Native Directory Snapshots](native-directory-snapshots.md).

`build/install/native-directory-snapshots-declared-2026-10-08` passes twenty exact
bootstrap stages and relocated native reproduction without Rust launcher use.
All 49 optimized/sanitized provider cases, eight injected faults, five compiler
rejections and 207 image-tool cases pass without candidate entrypoint execution.
Creation, publication and file snapshot regressions pass. All 458 engine, 64 CLI
and 118 script tests pass, with two existing diagnostic ignores. The package
build covers 171 sources; six compiled-host load requests pass and the listener
is stopped. Full release passes all 367 package checks, exact compiler/package
reproduction, 171-source benchmarking (1,161,039 bytes), and isolated installed
execution/self-reproduction/ABI checks. Final source-aware release audit,
formatting, JavaScript/shell syntax and diff checks pass.
Combined C is 1,640,582 bytes; compilation uses 49,924,144 instructions under
unchanged ceilings. Declared-only emission preserves default application output
limits; source/VM parity covers the compiler's local-cursor/message-tail savings.
Evidence: `/private/tmp/oxide-directory-snapshot-*.log`.
Cleanup migration, signed transactional activation/rollback, physical durability,
Linux/staging acceptance and default Rust-host removal remain open. Independent
directory snapshots are not hostile live-tree race protection. Production
readiness and actual zero-Rust completion remain unproven.

### Previous Native Export Verification Authority

Fresh native exports now require the `.oox` verifier alone for file-policy
acceptance, pinned to the native-generated intended manifest before publication.
Node output-manifest construction/parsing, payload hash/mode checks and redundant
compatibility verification are removed from this path; failures do not fall
back. Legacy callers retain their verifier and manifest return. Input evidence
preflight, staging, directory checks and ownership-aware cleanup remain adapters.
See [Native Image Assembly](native-image-assembly.md).

`build/install/native-verifier-authority-pinned-2026-10-08` passes twenty exact
native bootstrap stages and relocated exact native reproduction. All 118 script
tests and 159 optimized/sanitized image-tool cases pass, including paired payload/
manifest tampering against a pinned intended digest without candidate execution.
Full release passes 367 package checks, exact compiler/package reproduction,
171-source benchmarking (1,158,239 bytes), and isolated installed execution/
self-reproduction/ABI checks. Final source-aware audit, formatting and syntax/
diff checks pass; existing source-matching six-request load evidence is audited.
Load and engine/CLI suites were not rerun; no compiler/runtime/provider or
resource ceiling changed. Evidence: `/private/tmp/oxide-native-authority-*.log`.
Directory metadata/type validation and cleanup migration, signed transactional
activation/rollback, physical durability, Linux/staging acceptance and default
Rust-host removal remain open. Production readiness is still unproven.

### Previous Native Snapshot Permission Milestone

Native `File.snapshotMode` returns descriptor-captured permission/special bits
associated with admitted immutable read snapshots. The language-owned image
policy rejects anything other than exact 0755 executable roles and 0600 ordinary
payloads/manifest. The standalone shell adapter no longer decides candidate
executable permissions. Actual native bootstrap exports run native verification
after publication; Node compatibility verification remains redundant.
See [Native Snapshot Permission Metadata](native-snapshot-metadata.md).

The fresh `build/install/native-snapshot-metadata-2026-10-08` image passes twenty
exact bootstrap stages, 41 optimized/sanitized metadata cases, six injected
faults and five compiler rejections, plus 157 image-tool cases without candidate
execution. Modes/bytes remain immutable across chmod, replacement and collection.
Directory/publication/persistence and relocated exact native reproduction
regressions pass. Combined C is 1,634,092 bytes; combined compilation takes
49,921,265 instructions under unchanged limits. All 456 engine, 64 CLI and
115 script tests pass (two existing diagnostic ignores). Full release passes
367 package checks, exact compiler/package reproduction, 171-source benchmarking
(1,158,239 bytes), and isolated installed execution/self-reproduction/ABI checks.
Six load requests, final source-aware audit, formatting and syntax/diff checks
pass; the temporary listener is stopped.
Evidence: `/private/tmp/oxide-snapshot-mode-*.log`.
Directory metadata/type checks and recursive cleanup remain host-owned.
Signed/versioned transactional activation/rollback, default Rust-host removal,
physical durability and Linux/staging acceptance remain open. This is not
production readiness or zero-Rust completion.

### Previous Native Directory Creation Milestone

Native bootstrap export now delegates private directory creation to `.oox`
`prepare-image` and explicit `--directory-new` grants. Input/evidence validation
precedes creation; the language owns the ordered five-directory inventory and
emits the root's exact device/inode identity before child creation. Native
descriptors acknowledge mode 0700 and directory/parent sync. The adapter checks
identity/modes without mkdir or repair, and cleans only a matching receipted root.
Unreceipted failures can leave an orphan requiring operator cleanup.

The fresh `build/install/native-directory-creation-2026-10-08` image passes twenty
exact bootstrap stages and 43 optimized/sanitized directory cases, 12 injected
failures and eight compiler rejections. Combined C is 1,632,421 bytes. Compiler
Tool-call validation now skips non-identifiers, restoring combined compilation
below the unchanged 50-million-step limit (49,894,104 steps). All 115 script,
455 engine and 64 CLI tests pass (two existing diagnostic ignores). Publication
and file-state regressions, 127 optimized/sanitized image-tool cases, relocated
native compiler reproduction and six load requests pass; the listener is stopped.
Full release passes 367 package checks, 171-source benchmarking (1,156,037 bytes),
exact compiler/package reproduction and isolated installed execution/
self-reproduction/ABI checks. Source-aware release audit, formatting and syntax/
diff checks pass. Evidence: `/private/tmp/oxide-native-directory-*.log`.
This is not signed/transactional
activation, physical durability, Linux/staging acceptance or default Rust-host
removal. See [Native Directory Creation](native-directory-creation.md).

### Previous Executable Publication Milestone

Actual native bootstrap exports now publish executable roles through native
`File.publishExecutableBytes` and separate `--output-executable` grants, not host
chmod. `.oox` owns the fixed two-role decision; the provider sets mode 0755 after
the complete write and before sync/rename. Ordinary and executable output
authority are mutually exclusive. The host adapter verifies exact modes and
rejects missing/extra execution permission without repair.

The fresh `build/install/native-executable-publication-2026-10-08` image passes
twenty native bootstrap stages and optimized/sanitized publication checks:
42 runtime rejections, eight compiler rejections and 30 injected faults.
All 111 script, 453 engine and 64 CLI tests pass (two existing ignores).
Twenty-four file-state cases and six compiled-host load requests pass.
The native image-tool suite passes 121 optimized/sanitized cases; relocated
commands and exact bytecode/C reproduction pass. Full release passes 367 package
checks, 171-source verification/benchmarking (1,146,885 bytes), exact package
reproduction and isolated installed execution/self-reproduction/ABI checks.
Final source-aware audit, formatting and syntax/diff checks pass. Resource
ceilings are unchanged and the temporary listener is stopped. Evidence:
`/private/tmp/oxide-executable-publication-*.log`.
Native directory creation, signed/versioned transactional bundles, default
Rust-host removal, physical resources and Linux/staging acceptance remain open.
See [Native File Publication](native-file-publication.md).

### Previous Permission Normalization Milestone

The native publication provider now binds owner-only mode 0600 directly to the
temporary file descriptor before publication, independently of the process
umask. A permission failure is precommit and preserves the prior bytes and mode.
The fresh `build/install/native-publication-mode-2026-10-08` image passes twenty
bootstrap stages, optimized/sanitized permission and failure checks, 113 native
image-tool cases, 24 file-state cases and relocated compiler reproduction.
All 110 script, 452 engine and 64 CLI tests pass (two existing ignores).
Full release passes 367 package checks, 171-source verification/benchmarking
(1,145,217 bytes), exact bytecode reproduction and isolated installed execution/
self-reproduction/ABI checks. Six load requests and the final source-aware audit
pass; the temporary listener is stopped. Resource ceilings remain unchanged.
This is prerequisite permission hardening, not migration of the host's fixed
executable-role chmod. Native executable/directory grants, signed transactional
bundles, default Rust-host removal and Linux/staging acceptance remain open.
See [Native File Publication](native-file-publication.md).

Native bootstrap exports now delegate all ten image-file writes to `.oox`, using
nine immutable input snapshots and ten explicit output grants. The language-owned
fixed inventory is shared by generation and payload publication; the manifest is
published last. The host creates the directory tree, stages input/report bytes,
binds only the two fixed executable roles and checks the result without rewriting
published files. Partial or unacknowledged publication is rejected and cleaned
only within the owned export. This is not atomic/durable directory activation,
signing or default Rust-host removal. See
[Native Image Assembly](native-image-assembly.md).
The accepted new image passes twenty native bootstrap stages, 113 optimized/
sanitized tool cases and relocated compiler reproduction. All 110 script tests,
367 package checks and 171-source typechecking/benchmarking (1,145,163 bytes)
pass. Full release, isolated installed execution/self-reproduction/ABI, six load
requests, final source-aware audit and formatting pass with listener cleanup.
Engine/CLI suites were not rerun; compiler/backend/OS provider code and resource
ceilings were not changed. Native directory/permission providers, signing,
transactional bundle lifecycle and default Rust-host migration remain open.

The preceding manifest-only export milestone used language-owned publication,
not just language-owned generation followed by a Node manifest write. The
verified native compiler builds the publisher, which receives nine read grants
and one fixed output grant. The host validates the published file without
rewriting it, and rejects/cleans an owned export on publication or validation
failure. Image assembly above now also delegates the nine payload writes.
Directory creation/permission binding, compatibility verification, legacy
low-level callers and default Rust-host migration remain separate work. Whole-bundle
durability/activation, signing and Linux/staging acceptance are still open.
The accepted fresh image passes twenty native bootstrap stages, exact native
manifest emission/publication equality, 93 optimized/sanitized tool cases and
relocated compiler reproduction. All 108 script tests, 367 package checks and
171-source verification pass. Full release, installed launcher execution/
self-reproduction/ABI, six load requests, final source-aware audit and formatting
pass with listener cleanup. Engine/CLI suites were not rerun for this adapter-only
change; no compiler/backend/provider or language source was changed at that milestone.

The native image tool now exposes explicit `--publish-manifest` single-file
publication. `.oox` validates and generates metadata before calling the existing
native output provider; pre-commit failures retain old bytes and directory-sync
failure after rename reports committed-but-unacknowledged publication. The
read-only verification/emission modes retain their original interfaces. This
does not make payload directories immutable or implement signing, bundle
installation/activation/rollback, or default Rust-host removal. The bootstrap
export adapter now delegates that file write to the native publication operation.
See [Atomic Publication](native-image-manifest.md#atomic-publication).
Local acceptance passes 93 optimized/sanitized tool cases, twenty fresh native
bootstrap stages and relocated image reproduction, 104 script tests, 367 package
checks and 171-source verification. Full release, isolated installed execution/
self-reproduction/ABI checks, six load requests, final audit and formatting pass.
Source/VM manifest emission retains semantic parity; publication is native-only
and its source/VM rejection preserves the existing file. Linux/staging, signing
and the broader zero-Rust exit gates remain open.

Image manifest creation now has a language-owned execution path and is integrated
into fresh native bootstrap exports. `NativeImageManifest` checks supplied
bootstrap evidence, hashes nine snapshots, constructs the format-3 JSON object
and verifies its own policy consistency. The native tool exposes `--emit-manifest`
without reading an existing manifest or executing candidate entrypoints. The
exporter uses the verified native compiler to build the writer and preserves its
output bytes. Node still adapts directory/payload writes and compatibility checks;
the low-level legacy serialization API and default Rust host are not removed.

The fresh image passes twenty exact native bootstrap stages and relocated command
execution. Optimized/sanitized tests pass 67 tool cases with full source/VM/native
parity. Two policy checks, 452 engine, 64 CLI, 104 script and 367 package checks
pass; two existing diagnostic ignores remain. Release passes 171-source
verification, exact reproduction and isolated installed execution/self-reproduction/
ABI checks. Six load requests, final source-aware audit, formatting, shell syntax
and diff checks pass with listener cleanup. See
[Native Manifest Creation](native-image-manifest.md).
Deterministic emission is for fixed snapshots, not signature/provenance or
independently reproducible full exports with changing resource reports. Signing,
bundle transactions, provider/default-host migration, physical resources and
clean Linux/staging remain open; actual Rust deletion is not complete.

The language-owned image verifier now has a standalone native build and command
adapter. `oox-image-verify` checks fixed OS metadata and explicitly granted
snapshots using a separately trusted manifest digest, with an empty environment
and nonzero failure status. It never executes candidate image entrypoints.
Neither build nor verification invokes Rust/Node; verification needs no C
compiler. The two-file tool relocates independently of the repository. This
moves image verification into a usable native execution path, but POSIX shell
still adapts host paths and the default Rust CLI is unchanged.

Local optimized/sanitized tests pass 37 tool cases; three native builds yield
identical executable bytes. All 452 engine, 64 CLI, 102 script and 365 package
checks pass, with two existing diagnostic ignores. Release passes 168-source
verification, exact reproduction and isolated installed execution/self-reproduction/
ABI checks. Six load requests pass with listener cleanup; final source-aware
audit, formatting, shell syntax and diff checks pass. See
[Standalone Native Image Verifier](native-image-verifier-tool.md).
Signatures, atomic directory/bundle lifecycle, broader providers/default-host
migration, physical resource/concurrency and clean Linux/staging acceptance
remain open; actual Rust deletion is not complete.

Bootstrap-report semantics and bundled-payload relationships are now owned by
`.oox` through `NativeBootstrapEvidence` and the pinned `NativeImageVerification`
wrapper. Exact schema, twenty ordered stages, success/boundary claims, canonical
measurements, output sizes and six digest relationships are checked against
explicit immutable snapshots. Native validation invokes neither Rust nor a host
JSON parser; the compiler/backend core and existing native image are unchanged.
Optimized/sanitized testing passes 86 cases plus 82 image-integrity regressions.
Final source/VM policy checks, 452 engine, 64 CLI, 102 script and 365 package
checks pass; two existing diagnostic ignores remain. Release passes 168-source
verification, exact reproduction and isolated installed execution/self-reproduction/
ABI checks. Six compiled-host load requests pass with listener cleanup. Final
source-aware audit passes after refreshing a pre-edit security digest; formatting
and diff checks pass. See [Bootstrap Evidence](native-bootstrap-evidence.md).

This is report consistency, not authenticated provenance or proof of the author's
execution. OS permissions, signing/trust roots, bundle transactions, default
Rust-host migration, broader providers/concurrency/physical resources and clean
Linux/staging acceptance remain open. Actual Rust deletion is not complete.

Manifest and payload integrity for the actual format-3 native compiler image is
now owned by `.oox`. `NativeImageIntegrity` verifies a caller-pinned manifest,
exact metadata and nine immutable explicit snapshots with strict keys, path and
size policies. Existing language-owned JSON syntax/string codecs work with native
JSON objects; no host JSON parser is added. The compiler/backend core and current
native image remain unchanged. Both optimized/sanitized variants pass 82 cases
including the complete real image and reuse after malformed input. Source/VM
policy checks, 452 engine, 64 CLI, 102 script and 363 package checks pass; two
existing diagnostic ignores remain. Release passes 165-source verification,
exact reproduction, isolated installed execution/self-reproduction and host ABI
checks. Six compiled-host load requests pass with listener cleanup; source-aware
audit, formatting and diff checks pass. See
[Native Image Integrity](native-image-integrity.md).

This component does not replace OS executable-permission or bootstrap-evidence
checks, authenticate an untrusted manifest, implement bundle transactions or
remove the default Rust host. Signing/trust roots, lifecycle operations, remaining
providers/server/jobs/AI/databases, physical resources/concurrency/durability,
clean-host Linux/staging and actual Rust deletion remain open.

Native byte hashing and language-owned single-artifact integrity checks are now
locally verified. `Bytes.sha256` borrows exact bytes; `ArtifactDigest` checks safe
logical paths, strict expected hashes and bounded explicit snapshots without
ambient native file access. The final image
`build/install/native-sha256-final-2026-10-08` passes twenty exact native bootstrap
stages; optimized/sanitized checks pass 34 vectors, eight faults, five compiler
rejections and 24 artifact-policy cases. Serial release-profile suites pass 452
engine and 64 CLI tests, with two existing diagnostic ignores; 102 script and 361
package checks pass. Final release passes 162-source verification/benchmarking,
exact reproduction, isolated installed execution and host ABI checks. Six final
load requests pass with listener cleanup, and source-aware audit, formatting and
diff checks pass. The unchanged combined-compiler instruction gate passes at
49,754,298 after capability-recording fast paths preserve exact provider metadata.
See [SHA-256 Byte Digests](crypto-sha256.md) for evidence and limitations.

This does not authenticate an unsigned manifest or migrate the default Rust
host. Signing/trust roots, full bundle lifecycle, remaining runtime/server/jobs/
AI/database providers, concurrency, physical resources/durability, clean-host
Linux/staging and actual Rust deletion remain open. Earlier milestones follow.

The native persistence foundation now has a language-owned `FileState` wrapper:
bounded startup snapshot/fallback admission, immutable retained values and
commit-aware in-memory replacement. Local optimized/sanitized tests pass 24
state cases plus two installed `run` restart checks. Failed replacement keeps
the last committed state; directory-sync failure after commit advances state
with a warning rather than incorrectly rolling back memory. Oversized snapshots
remain unavailable and cannot be automatically overwritten. The compiler core
is unchanged; installed native relocation and exact C/bytecode reproduction
pass again. Package verification passes 357 checks, 159-source typechecking/
benchmarking and exact bytecode reproduction; serial suites pass 450 engine,
64 CLI and 101 script tests. Six compiled-host load requests pass with listener
cleanup. See [Bounded File State](file-state.md).
Final release also passes isolated installed execution/self-reproduction/ABI
checks and source-aware audit; formatting and diff checks pass. Default-host/job/
database migration, concurrency, physical durability, wider providers/package lifecycle,
Linux/staging and the production/zero-Rust completion gates remain open.

Native file publication is locally verified through explicit fixed-destination
output grants, atomic local replacement and distinct sync-acknowledgment status.
Read snapshots remain immutable and never gain write authority. The fresh
`build/install/native-file-publication-2026-10-08` image passes twenty exact native
bootstrap stages and relocated installed commands/reproduction. Compact literal
storage and instruction aliases preserve runtime guards while reducing combined
C to 1,608,072 bytes without increasing resource limits. Publication fault/boundary,
literal ownership and existing provider regressions pass; serial tests pass 450
engine and 64 CLI checks. Release passes 355 package checks, exact reproduction,
157-source benchmarking and installed execution/ABI checks; compiled-host load,
final source-aware audit and native HTTP/TCP/clock/resource regressions pass.
See [Native File Publication](native-file-publication.md). This is a persistence
foundation, not default-host migration, physical durability or production/zero-Rust
completion. Earlier independently accepted milestones follow.

The native `time_random` provider is locally accepted: `Clock.now` reads epoch
milliseconds and `Id.new` uses fresh OS entropy for the existing 32-hex format.
Independent explicit clock/random authority, fatal provider failures, grant
separation and identifier ownership across collection are verified. The fresh
`build/install/native-time-random-2026-10-08` image passes twenty exact bootstrap
stages and installed reproduction with no Rust fallback; combined C remains
2,063,835 bytes under the unchanged 2 MiB ceiling. Final serial/release checks
pass 449 engine, 64 CLI and 353 package checks, plus 100 script unit tests and
native fault/HTTP/TCP/resource regressions. See
[Native Clock And Identifiers](native-time-random.md). Default-host, broader
provider/AI/package, Linux/staging, full physical-resource and zero-Rust exit
gates remain open; early-boot entropy availability is not accepted.

Native service resource evidence now includes a repeatable 8,320-request,
minimum-30-second sequential workload with 65 RSS/descriptor samples, exact
healthy/error wire responses and clean shutdown/rebinding. Local macOS ARM64
passed in 38,404 ms with 2,080 recovered handler failures, 464 KiB post-warmup
RSS growth (then flat) and four descriptors throughout. CI is wired to retain
macOS/Linux results, not assumed to have passed. See
[Native Service Resource Soak](native-service-soak.md). Full physical-resource,
concurrent-load, default-host, Linux/staging and wider completion gates remain open.

Created by Barrett Breshears.

## Goal

Ship Objective Oxide as a self-hosted executable whose compiler, application
runtime, HTTP server, standard library, and package execution are implemented
in Objective Oxide. Native code may remain only where an operating system ABI
requires it, and must be a replaceable, documented bootstrap rather than the
language runtime.

This is separate from the beta goal. The beta may be used to build and serve
sites on macOS and Linux while this plan is in progress. It must not be called
zero-Rust or production-ready until the completion criteria below are met.

## Current Boundary

Qualified builtin/global-name separation is accepted. `Bytes.empty()` and other
dotted builtin calls no longer resolve against unrelated same-named global
functions; static and nested global validation remain active. The reproducer is
now a passing package fixture, with focused negative arity/type/unknown-member
coverage. The current image is
`build/install/native-qualified-calls-2026-10-08`. Two normal/sanitized native
fixture variants, six exact rejection diagnostics, twenty exact bootstrap stages
and relocated installed reproduction pass without Rust fallback. Combined C
output is 2,051,740 bytes under the unchanged 2 MiB limit.

Binary HTTP/8 MiB file-boundary, HTTP recovery/router and complete TCP/service
regressions pass in both variants. Final serial verification passes 449 engine
and 64 CLI tests (two existing diagnostics ignored), 351 package checks,
155-source benchmarking, exact bytecode reproduction and isolated installed-host
execution/ABI checks. Six compiled-host load requests pass; the listener is
stopped. Source-aware release audit, formatting and diff checks pass. See
[Qualified Call Validation](compiler-qualified-calls.md) for concrete evidence.

The recorded builtin-name collision is repaired. Default host/provider migration,
streaming, physical-resource/Linux/staging, AI and the broader completion criteria
remain open. This is not overall zero-Rust or production acceptance.

Earlier native binary HTTP milestone, retained for independent evidence:

Bounded native binary HTTP responses are accepted via the opt-in
`runtime/http-file-response.oox` provider. `Response.file` validates safe logical
paths and retains granted startup Bytes; the language-owned transport encodes
and writes the entire message as Bytes. GET/HEAD octet fidelity, bodyless rules,
application limits, stored-field rejection, handler-failure recovery, snapshot
deletion, cookies/headers and whole-message byte-budget rejection are verified.
Normal/sanitized native checks pass 26 binary HTTP wire requests, four
budget/following-response requests and routed 8 MiB boundary cases. See
[Native Binary File Responses](http-binary-files.md) for API and evidence.

Compiler/backend sources are unchanged; `build/install/native-assets-2026-10-08`
remains the matching image. Twenty exact native bootstrap stages and relocated
installed self-reproduction pass again. HTTP recovery/router and full TCP/service
regressions pass in both variants. Final serial verification passes 448 engine
and 64 CLI tests (two existing diagnostics ignored), 349 package checks,
154-source benchmarking, exact bytecode reproduction and isolated installed-host
execution/ABI checks. Six compiled-host load requests pass; the listener is
stopped. Source-aware audit, formatting and diff checks pass.

Next is repairing qualified builtin/global function name collisions, reproduced
by `fixtures/compiler-builtin-member-collision.oox`: an unrelated global `empty`
function causes native compilation of `Bytes.empty()` to fail while source
execution succeeds. This is not counted as a passing package fixture.
Streaming, default host/provider migration, physical-resource/Linux/staging,
AI and the broader completion criteria remain open. This is not overall
zero-Rust or production acceptance.

Earlier binary snapshot milestone, retained for independent evidence:

Binary snapshots and native byte writes are accepted in
`build/install/native-assets-2026-10-08`: `File.readBytes`/`File.existsBytes`,
explicit raw `--asset` grants and native-only `Tcp.writeBytes`. Text/raw grants
share 256 entries and 8 MiB, preserve compiler UTF-8 validation, reject unsafe
names/special files, and never fall back to the native ambient filesystem.
Fifty-two normal/sanitized native cases and three compiler rejection cases pass,
including all wire octets, snapshot deletion and following-connection recovery.
Twenty exact native bootstrap stages and relocated installed reproduction pass.
Combined C output is 2,050,936 bytes under the unchanged 2 MiB ceiling.
Immutable-Bytes, HTTP recovery/router and complete TCP regressions pass.
Final serial verification passes 448 engine and 64 CLI tests (two existing
diagnostics ignored), 347 package checks, 151-source benchmarking, exact bytecode
reproduction and isolated installed-host/ABI checks. Six compiled-host load
requests pass; the temporary listener is stopped. Source-aware release audit,
formatting and diff checks pass. See [Bytes](bytes.md) for concrete evidence.
Native `Response.file` and binary HTTP framing are next. Default host/provider
migration, streams, physical-resource/Linux/staging acceptance and the broader
completion criteria are still open; this is not overall zero-Rust acceptance.

Earlier accepted byte-value foundation, retained for independent evidence:

Immutable Bytes is accepted across source, bootstrap VM and native execution.
All octets, NUL, UTF-8 byte lengths, immutable copies, checked callbacks,
fatal bounds and exact 8 MiB composition are verified; normal/sanitized native
tests retain byte storage across forced collection. Twenty native cases and
five compiler rejection cases pass. Compact instruction/call C emission keeps
the combined compiler at 2,045,536 bytes under its unchanged 2 MiB output limit.
The current image is `build/install/native-bytes-2026-10-08`, with twenty-stage
exact native self-bootstrap and relocated installed self-reproduction passing.
HTTP recovery and full TCP/service-loop regressions pass in both variants.
Final verification passes 447 engine and 64 CLI tests (two existing diagnostics
ignored), 345 package checks, 150-source benchmarking, exact bytecode reproduction,
isolated installed-host/ABI checks and source-aware release audit. Six final-state
compiled-host load requests pass and their listener is stopped.
Raw asset grants, binary TCP output and native Response.file framing are next;
default host migration, streams, physical-resource/Linux/staging and the wider
completion criteria remain open. See [Immutable Bytes](bytes.md).

Earlier accepted HTTP recovery milestone, retained for its independent evidence:

HTTP explicit-handler recovery is accepted for the language-owned HTTP path. All three
language handler forms use checked recovery; partial responses are replaced by
empty bounded 500 responses with redacted diagnostics and independent
`handlerFailures` accounting. Source/bootstrap assertions and fatal-quota tests
pass. A native compilation quota regression prompted one-pass parameter-tail
indexing, with focused differential/source-change/cursor/cost tests passing.
Fresh native bootstrap passes twenty stages; matching image
`build/install/native-http-recovery-2026-10-08` passes normal/sanitized HTTP
recovery assertions and fatal-handler instruction exhaustion. Checked callbacks,
primitive recovery, fatal diagnostics and relocated installed self-reproduction
also pass. Six fresh compiled-host load requests pass and the listener is stopped.
Complete TCP passes sixteen failed-handler/following-healthy requests in both
normal and sanitized builds, with redaction, partial response disposal and
per-run failure accounting; existing 284-request service regressions pass too.
Full release passes 343 package checks, exact bytecode reproduction, the
149-source benchmark, isolated installed-host checks and source-aware audit.
Final full serial verification passes 444 engine and 64 CLI tests, with two
existing diagnostic tests ignored; formatting/diff checks and final source-aware
release audit pass. Earlier listener-grant, sanitizer-symbolizer and obsolete
opcode-assertion failures are superseded by complete retained-state runs.
Default host command/provider migration, Response.file/streams, physical-resource,
Linux/staging and the remaining completion criteria below remain open. No
production or zero-Rust completion is claimed.

Earlier native quota/source-recovery milestone, superseded by HTTP recovery above:

Native quota repair and source-level native recovery are accepted. Diagnostic native profiling measured
80,154,470 ticks for combined-entry self-compilation; repeated full JSON entry
mark-reset/sweep scans are now bounded by a monotonic allocated-slot high-water
mark. Focused normal/sanitized tests retain heap roots through 70,000 allocations,
wraparound and collection/reuse, and preserve the exact 65,536-entry capacity.
Production quotas and allocation policy are unchanged. Fresh uninstrumented
bootstrap passes twenty stages and exports
`build/install/native-json-gc-2026-10-08`, with exact bytecode/C regeneration and
relocated installed self-build. Source recovery passes twelve normal/sanitized
cases and twelve rejection cases without rewriting bytecode. Checked callbacks,
fatal diagnostics, returned HTTP responses and live TCP regressions also pass
against this image, including 284 same-process normal/sanitized requests.
Six fresh compiled-host load requests pass and the listener is stopped. Full
serial verification passes 442 engine and 64 CLI tests (two existing diagnostic
tests ignored). Full release passes 341 package checks, exact bytecode
reproduction, the 148-source benchmark and isolated installed-host execution,
self-reproduction and ABI checks; the source-aware audit also passes.
HTTP handler fallback wiring,
failure accounting and failed/following request tests remain the next gate.
This supersedes the native failure below, not broader production/zero-Rust gates.

Earlier source-recovery host milestone (native failure superseded above):

Source recovery admission, host invocation and `.oox` opcode emission are now
implemented. Focused parity/rejection, ownership and fatal-budget tests pass;
the packaged fixture covers nested recovery and retained nominal mutation/output.
File compiler entry clears stale argument diagnostics when an instance is reused.
Native bootstrap currently fails first-generation combined-entry self-compilation
at the unchanged instruction budget. No new native image or installed-source
recovery acceptance is claimed. Scanner optimizations have differential coverage;
an initializer allocation experiment that worsened native bootstrap was reverted.
Native cost/headroom must be fixed before HTTP wiring/accounting and failed/following
TCP acceptance. Host verification passes 341 package checks, exact bytecode
reproduction, the 148-source benchmark and isolated installed-host execution,
self-reproduction and ABI checks. Six fresh compiled-host load requests and the
source-aware audit pass. Full serial tests pass 441 engine and 64 CLI tests (two
existing diagnostic tests ignored); the final retained-code compiler subset
passes 127 tests with those same two ignored. Focused source recovery, formatting
and diff checks pass. Native recovery/HTTP regressions have not been run against
a new matching image because none was exported. No production-readiness or
zero-Rust claim is made.

Bootstrap-VM recovery now executes the existing native IR opcode, with checked
signatures, explicit-failure classification, nested fallback propagation and
unchanged resource accounting. Focused tests cover repeated failure, borrowed
objects/results, retained effects, stale-state reuse and fatal quotas/contracts.
Host RuntimeError now classifies valid explicit failure without matching text.
At that earlier VM-only milestone, source compiler emission and host source
invocation were the next gate; the source integration above supersedes this
boundary. Public HTTP failure accounting and failed/following TCP tests remain open.
Full release passes 339 package checks, exact reproduction, the 147-source
benchmark and isolated installed-host checks; six fresh load requests and the
source-aware audit pass. Full serial verification passes 438 engine and 64 CLI
tests, with two existing diagnostic tests ignored. Final focused assertions,
formatting and diff checks pass. This is VM opcode integration, not source API
or HTTP containment acceptance, and does not complete zero-Rust migration.

A native IR recovery primitive is accepted at the native-backend boundary. It catches
only explicit Runtime.fail through checked callback/contract/fallback signatures
and restores unwind accounting without resetting resource quotas. The native
frontend and public HTTP dispatch do not yet expose or use it. Eleven normal
and ASan/UBSan cases pass, including repeated/nested failure, signature admission,
borrowed string/object arguments, returned objects and fatal resource exhaustion.
Bounded 1024-scalar literal assembly restores combined-entry lowering under the
unchanged 80-million instruction/16 MiB arena limits; ten literal cases preserve
exact generated C and runtime output. Fresh image
`build/install/native-recovery-chunked-2026-10-08` passes twenty bootstrap stages
and exact regeneration. Final serial verification passes 436 engine and 64 CLI
tests (two engine tests ignored); full release passes 339 package checks,
147-source benchmark, exact reproduction and isolated installed-host checks.
Native HTTP regressions, six fresh load requests and source-aware release audit
pass. Earlier timeout/quota failures are superseded, with no quota increase or
allocator policy change. This is groundwork for request-local failure containment,
not completion of it. The next gate is source compiler/VM parity and public HTTP
fallback wiring with failure accounting and failed/following TCP request tests.

The native backend now emits bounded, escaped fatal diagnostics without heap
allocation. Full/closed stderr pipes are best-effort: failed writes immediately
exit with status 1, and inherited descriptor flags are preserved. Fresh image
`build/install/native-diagnostic-exit-2026-10-07` passes twenty bootstrap stages,
exact regeneration and native compiler/callback/returned-response checks under
unchanged quotas. Twelve message cases in normal/sanitized builds and eight
pipe cases pass; pipe pressure is applied after sanitizer startup through a
test-only entrypoint handshake. This does not cover ASan pre-main blocking,
filesystem/device latency, or request-local failure containment. Runtime.fail
still terminates the process outside the new explicit native IR boundary. All 436 engine/64 CLI tests and 40 tooling tests
pass. TCP acceptance retains 71 normal/sanitized routing cases, public Api
admission and installed serve signal cleanup/rebinding. Full release passes
339 package checks, 147-source build/benchmarks, exact artifact reproduction and
isolated installed-host verification. Fresh six-request compiled-host load and
the finalized source-aware audit pass; the temporary listener is stopped.
Production readiness and zero-Rust gates remain open, including request-local
failure containment, default Rust-host dispatch, platform/staging and native AI.

A packaged deterministic router/path property driver now checks 728 cases:
484 valid percent pairs, 212 invalid-digit placements, six truncations, nine
method outcomes and 17 target-size boundaries. Source/VM execution preserves
raw encoded segments, query separation, Allow ordering and recovery without
poisoning shared router state. The final corpus passes normal and ASan/UBSan
execution through the unchanged accepted native image, and all 436 engine/64
CLI tests pass. Full release passes 339 package checks, the 147-source build and
benchmark, exact artifact reproduction and isolated installed-host verification.
Six fresh compiled-host load requests and the final source-aware audit pass;
the temporary listener is stopped. No new compiler bootstrap is claimed for
this unchanged compiler/backend revision.
This advances the Phase 3 property-test deliverable; malformed framing fuzzing,
randomized mutation, production resource/load and platform gates remain open.

The public Api factory/registration/listen facade now lives in
`runtime/http-api.oox`, and the bundled native serve entry uses it. A declared
Api requires the exact `.oox` factory provider; borrowed public handlers and an
explicit listener grant are required. Source/VM and compiler regressions pass,
including all 436 engine/64 CLI tests. Fresh image
`build/install/native-public-api-2026-10-07` passes all twenty native bootstrap
stages with exact bytecode/C regeneration under unchanged quotas. Installed
compiler/callback/returned-response checks and full release acceptance pass,
including 337 package checks, 146 sources, fresh six-request load verification
and the finalized source-aware audit. Expanded TCP acceptance passes 71 routing
cases in normal and ASan/UBSan builds, twelve public Api admission assertions,
port-grant mismatch rejection and three factory-provider rejections. Installed
serve passes public Api wire responses and SIGINT/SIGTERM cleanup/rebinding.
Older image evidence below applies only to earlier sources.
Keyword parity and measured dispatch savings preserve existing native quotas.
Default Rust-host command dispatch and the other production gates remain open.

The packaged native `serve` entry now uses public Request/Response callbacks.
Relocated installed-command checks pass home/health, decoded parameter/query
echo GET and exact HEAD responses, plus SIGINT/SIGTERM cleanup and listener
rebinding. This is accepted entry-point integration, not migration of the
default Rust-host `serve` command or legacy `Api` listener. Fatal-error
containment, file/stream, platform/staging and native AI gates remain open.

Native lowering now avoids per-character/per-instruction negation-wrapper
dispatch in its cursor scans. A C-output differential passes; diagnostic combined
lowering cost is 76,991,280 steps versus 80,738,293 before prefix optimization.
Production quotas are unchanged. Local cursor aliasing and a once-built exact
parameter-header name token now recover regenerated self-compilation. Current
image `build/install/native-public-lookup-2026-10-07` passes all twenty bootstrap
stages, exact bytecode/C regeneration and relocated installed self-build.

Public `&Request -> Response` callbacks now connect to `.oox` native application
dispatch through checked contracts. Existing public Request decoding and
returned-response framing are reused; internal callback signatures remain
supported. Source/VM and fresh installed native application checks pass all 81
returned-response assertions. The real TCP suite passes 71 routing cases in
normal and ASan/UBSan builds, including public GET and HEAD callbacks. Installed
compiler-image and checked-callback smokes also pass without a Rust launcher.
The shared cursor-state differential and all 433 engine/64 CLI tests pass (two
diagnostics ignored). Production listener migration and fatal-error containment
remain unaccepted. Earlier image results below cover earlier revisions.

Current-source release passes 335 package checks, 144-source build/benchmarks,
exact artifact reproduction and isolated installed-host verification. Six fresh
compiled-host load requests and the final source-aware release audit pass.
These host-beta checks do not close production listener, platform/staging or
native AI acceptance. Current evidence is recorded at the top of
`docs/production-readiness.md`.

The `.oox` compiler's scoped expression lookup now uses declared parameter types
when no local initializer provides a type. Function/message/constructor headers
are bounded by the opening body brace, and cached/uncached inference agrees.
This rejects typed parameter mismatches in checked calls; it does not implement
static ownership modes, move tracking or alias-conflict rejection. Fresh native
acceptance now passes in `build/install/native-parameter-import-2026-10-07`,
including all twenty bootstrap stages and installed parameter/callback and
returned-response tests without Rust. Direct signature/import cursor checks
recover the unchanged native instruction budget; diagnostic profiling measures
79,776,766 steps. Exact regeneration and relocated self-build pass. This does not
close production listener migration, failure containment or platform/AI gates.

The `.oox` compiler now distinguishes a known function's implicit Unit result
from an unknown declaration during expression inference. This rejects checked
Unit callbacks used as Number arguments or Bool conditions and preserves valid
Unit forwarding. Fresh image `build/install/native-unit-results-accepted-2026-10-07`
passes twenty native bootstrap stages, exact regeneration, relocated self-build,
expanded callback checks and returned-response application checks. Package and
native quotas remain unchanged. Declaration JSON and diagnostic precedence are
preserved. This is a compiler behavior change, not complete static ownership or
unknown-expression parity, physical acceptance or production listener migration.

Installed native checked-callback acceptance now includes mutable nominal object
identity, borrowed forwarding and sequential mutable/immutable/mutable calls,
with immutable/owned signature mismatches rejected before callback execution.
Normal and ASan/UBSan native execution agree with source/VM results. This adds
real executable compiler-contract evidence without a Rust launcher; it does not
implement the still-open `.oox` static ownership and unknown-expression parity.

Queued ONNX image jobs now share bounded concurrent stderr draining with
readiness probes, preventing warning output from filling the unread stderr pipe.
Generation failures retain exit/signal context. This is Rust-host reliability
work, not native AI migration. Stdout progress now has 4,096-byte lines, a
32-update queue and 32-update per-poll limit, with nonblocking advisory delivery
and oversized/noisy-line recovery. Progress-file fallback also has a 4,096-byte
input ceiling enforced by a capped read, with strict UTF-8 and direct-executor
cleanup attempted on rejection. This does not bound special-file read latency
or isolate descendants. Synchronous generation and real-model/
platform acceptance remain open.

Response framing rejects duplicate Location case-insensitively, including
custom fields on returned redirects and raw mutations. Native GET/HEAD cases
require empty 500 fallback followed by healthy response/redirect recovery.
Repeated cookies remain supported; this does not add redirect-target validation
to directly set fields or recover fatal handler failures.

Bootstrap ONNX readiness errors retain subprocess exit/signal status and bounded
display diagnostics. Probes now stop/reap a stalled executor after 120 seconds
and drain stderr with bounded retained output; descendant process-group
isolation is not provided. This is an explicit Rust-host lifecycle change, not
native AI migration or an executor stability fix. The scope-capture differential
baseline now removes both ordinary-static and checked-invocation lazy capture
blocks, with positive/negative checked-local cases retaining diagnostic parity.
The focused fixture verifies 474,929 eager versus 270,335 lazy instructions;
production completion remains blocked by open containment/listener/platform/AI
gates, not decided by this compiler-test repair.

Native text-asset acceptance now checks process-lifetime grant snapshots after
underlying files are modified/deleted, denial of an existing ungranted file,
and refreshed contents after restart. This verifies the current confinement and
deployment behavior; it does not add hot reload or arbitrary filesystem access.

Granted text-asset acceptance covers multi-byte UTF-8 at exact byte ceilings,
including a supplementary-plane character, GET/HEAD framing and a healthy
request after oversized-asset fallback. This extends the personal-site text
asset evidence without changing the runtime or adding binary/file streaming.

Native TCP acceptance now exercises service SIGINT/SIGTERM while a rejected
request is still being discarded, in ordinary and sanitizer builds. The fixture
requires the complete 413 before signaling, sends late peer bytes, and checks
bounded shutdown plus independent cleanup metrics and the original diagnostic.
This extends lifecycle evidence; it does not add fatal handler containment or
close native listener migration and platform/staging gates.

Response framing rejects duplicate Content-Type case-insensitively, including
returned custom headers and raw stored-field mutations. Existing repeated
cookies remain supported. This closes a response metadata ambiguity, not fatal
runtime containment or complete native listener migration.

Returned Response values support validated snapshot custom headers, with final
count/head revalidation at framing. Native text-asset GET/HEAD fixtures can set
nosniff without switching to borrowed handlers. This adds language response
functionality; no host ABI change or complete Rust elimination is claimed.

Explicit native handlers can return bounded granted UTF-8 assets through
`httpResponseGrantedText`, reusing existing path validation and startup
snapshots. Missing grants return 404; unsafe paths and oversized assets become
bounded errors. Binary files, streaming and public Response.file factory binding
remain open; no new host ABI capability or Rust removal is claimed.

Server run results aggregate bounded cleanup bytes/timeouts/limit terminations
and retain the last discard reason independently of accept timeouts and original
exchange errors. Counters reset per run. This supports operational inspection;
runtime containment and native production listener migration remain open.

Language transport exposes post-rejection discarded bytes and termination
reason independently of parsed body bytes. Native fixtures verify exact EOF,
timeout, discard-ceiling and input-grant boundaries, plus no discard after
failed output or a healthy request. This is bounded cleanup evidence, not fatal
runtime recovery or complete production readiness.

Rejected native HTTP exchanges now discard at most `maxHead` queued bytes after
successfully sending the error, using the same connection deadline/input grant.
Small queued header/body tails no longer require prefix-only rejection fixtures.
Unlimited graceful draining and fatal runtime containment remain unimplemented.

Oversized advertised request bodies now produce an empty 413 at application
dispatch, before transport reads body bytes. Malformed lengths keep 400 and
generic parser limits/diagnostics are unchanged. This does not close runtime
failure containment or the native production-listener migration.

Language transport results retain parser and expectation rejection diagnostics
after successful error writes; the server records them without treating a
written 400/417 as a failed transport write. Response encoding and write errors
keep higher precedence. This does not isolate fatal native handler failures.

Server admission now rejects response ceilings that cannot encode the empty
500 fallback before the first accept. The 76-byte boundary admits zero body
and custom-header allowances; 75 bytes fails without waiting on a connection.
This is profile validation, not native runtime failure containment.

The language transport now rejects Expect headers with a final 417 after the
request head and before reading body bytes. It checks once per exchange and
does not implement 100-continue negotiation. Generic request framing remains
policy-neutral, and normal requests without Expect keep existing body handling.

Single-response transport admission now rejects informational-only handler
responses (100 through 199), producing a bounded empty final 500 instead of
closing after a nonfinal response. Generic frame encoding remains unchanged;
interim/final sequences and protocol upgrades are not implemented.

Stored response fields are now rebuilt through bounded `field:value:` validation
before the transport writes them. Direct raw-field assignments and forged header
counts cannot bypass reserved-header, syntax, value-byte or actual-count checks.
Repeated fields and canonical value whitespace retain their wire representation.
This is a response serialization boundary, not isolation of arbitrary handler
code or recovery from explicit/fatal runtime failures.

The transport now enforces application-owned response ceilings even when a
borrowed handler replaces its framing with a larger profile. A lowered head
ceiling also rejects `byteSize`'s overflow sentinel before subtraction, both
when inserting fields and encoding. Thirteen live wire cases and the native
HTTP differential corpus pass normal/ASan/UBSan execution, including looser
handler profiles and subsequent healthy requests. This does not contain fatal
runtime errors or complete the production listener migration.

The native HTTP transport now recovers response-encoding errors with an empty,
bounded HTTP 500, without copying handler headers/body. Nine exact wire cases
pass in normal and ASan/UBSan builds, including invalid returned and borrowed
replies, an oversized returned body, HEAD and a healthy request after failures
in the same process. Original diagnostics survive in `HttpServerResult.lastError`.
This is not containment of `Runtime.fail` or fatal quotas: those remain open.

The shared HTTP router/application now supports `(&HttpApplicationRequest) ->
Response` callbacks through checked typed invocation while preserving borrowed
request/reply callbacks. Returned values use bounded response framing, including
HEAD, redirects and cookies. Class-method checked-call arity now uses complete
global declarations rather than an incomplete function-emission list.
Fourteen callback inference cases, four HTTP harness checks, 64 CLI tests,
92 tooling tests and the 142-source build pass. Combined-entry compilation uses
49,439,932 steps; the expanded application uses 23,747,430 under unchanged limits.
Fresh image `build/install/native-returned-http-2026-10-07` passes twenty native
bootstrap stages and current source hashes. Returned-response and borrowed reply
fixtures pass normal/ASan/UBSan native execution; checked-callback rejection
checks also pass. Relocated image self-build passes; native TCP verification
passes four returned-response wire cases in normal and ASan/UBSan builds plus
existing lifecycle/routing/recovery checks. Full beta release verification and
the current-source audit pass: 333 harness checks, exact artifact reproduction,
142-source benchmarks and isolated installed-host self-reproduction/ABI checks.
Ownership/unknown-expression parity,
public API/provider wiring, files/streams, native production listener migration,
request-local failure containment and physical/Linux/staging/AI gates remain
open. See production-readiness notes for current evidence.

The following native callback acceptance describes the preceding compiler revision.

The `.oox` compiler infers checked-callback contract results through calls,
locals, returns and conditions, including nominal types. Return lookup is bounded
to the current function. Reusing the initializer prefix clears the native budget
overrun without raising limits: fresh image
`build/install/native-prefix-check-2026-10-07` passes twenty optimized bootstrap
stages, exact two-generation regeneration and all five current source hashes.
Relocated-image smoke passes installed native self-build and exact IR/C
reproduction without Rust. Callback smoke passes seven result-type rejection
cases and string/boolean/nominal execution in normal and ASan/UBSan variants.
Thirteen compiler-pipeline cases, three focused callback tests, a twelve-case
differential initializer test, 64 CLI tests, 92 tooling tests and the 141-source
build pass. Combined-entry compilation uses 49,439,910 of the unchanged
50-million-step limit. A separate native diagnostic measures 79,605,536 of
80 million steps; it is not physical resource acceptance. Full beta release
verification and its current-source audit pass, including 331 checks, exact
artifact reproduction, benchmarks and isolated installed-host self-reproduction.
Next work is ownership and
unknown-expression parity plus production HTTP integration. Physical resource,
Linux/staging and AI acceptance remain open. Older image fingerprints below do
not prove this revision; see production-readiness notes for current evidence.

The following launcher evidence describes the preceding compiler revision.

Installed native self-build now passes under unchanged budgets after isolating
lowering from compile-time import-source grants. New image
`build/install/native-lower-grants-2026-10-07` uses the corrected launcher and
the byte-identical, current-source-matched compiler payload from the 20-stage
bootstrap below; that bootstrap was not rerun for this launcher-only change.
All 32 launcher and 32 image/instrumentation tests pass. Relocated-image smoke
passes native self-build and exact IR/C reproduction; expanded callback checks
pass normal/ASan/UBSan execution. The beta release audit passes again. Callback
result inference and ownership parity are the next compiler milestones; native
production HTTP integration and physical/Linux/staging acceptance remain open.

The following argument-validation evidence precedes that launcher correction.

The `.oox` compiler now validates known checked-callback argument types before
emission, including local variables and nested calls. Focused compiler pipeline
tests pass; result inference, ownership parity and unknown-expression parity
remain open. Lexer symbol dispatch restores combined-entry headroom to 859,705
steps: compilation passes at 49,140,295 under the unchanged 50-million limit.
All 141 package sources, 64 CLI tests, 88 tooling tests and both lexer regressions
pass. Full beta release verification and the current-source release audit pass.
Fresh image `build/install/native-callback-arguments-2026-10-07` passes 20 native
bootstrap stages, exact regeneration, all five source hashes and five installed
compiler argument-type rejections without Rust. Normal/ASan/UBSan callback and
public Response checks pass. Relocated-image acceptance nevertheless fails at
the installed-command self-build with `instruction budget exceeded`; separate
compile/lower proof does not cover that combined-command gate. Native
self-compilation cost under the unchanged compiler profile is now the next
priority. The image is not fully accepted and physical resource acceptance
remains false. See the latest production-readiness entry for evidence.

The following lexer/image/release evidence describes the prior verified compiler
revision. Its source fingerprints do not cover the current argument-validation
and symbol-dispatch edits.

String lexing now combines delimiter/escape classification on its ordinary-character
path. Differential coverage preserves tokens and lexer state across 690 inputs.
The combined compiler/backend entry again passes the unchanged 50-million-step
limit at 49,828,166 steps, with debug metadata preserved. The complete 141-source
package build passes; headroom is only 171,834 steps and remains narrow.

Current image `build/install/native-checked-callbacks-2026-10-06` passes all 20
exact native bootstrap stages and two-generation regeneration without a Rust
launcher, with all five source fingerprints matching. Installed-image callback
checks pass normal/ASan/UBSan execution and before-body signature rejection.
Relocated-image and public Response regression smoke pass. Full beta release
verification and the source-aware audit pass all 331 package checks, exact
reproduction, 141-source benchmarks and isolated installed-launcher verification.
Six compiled host load requests pass with hydration skipped; the temporary
listener is stopped. Physical resource
acceptance and `.oox` compiler static argument/result/ownership parity for checked
callbacks remain open, as do returned-response HTTP integration and production
listener migration. See the latest production-readiness entry for evidence.

The following direct-return evidence describes the prior verified revision;
its compiler/backend source hashes do not cover the callback edits above.

The compiler now lowers direct dotted factory returns before class constructor
syntax: `return Response.text("ok");` works with a declared/imported provider.
Prior image `build/install/native-returned-factories-2026-10-06` passed all 20
native bootstrap stages, exact two-generation regeneration and then-current-source
hash checks without invoking a Rust launcher. Evidence:
`/private/tmp/oxide-returned-bootstrap.json`. This image supersedes the earlier
large-span image for that compiler revision; physical-resource acceptance
remains false.

Native response direct-return/rejection proofs and relocated compiler-image
smoke pass normal/ASan/UBSan execution. Release verification and its source-aware
audit pass 329 package checks, exact reproduction, benchmarks and installed
launcher checks. Six host load requests pass with hydration skipped. The initial
full engine run had one 180-second lexer deadline failure; that test passed alone
in 97 seconds without changing its limit. See the current production-readiness
entry for proof paths and the uncompleted gates.

Returned-response server integration exposed a separate type-system boundary:
`Function.invoke` is statically `Object`, which cannot safely be consumed as
nominal `Response`. A checked typed callback-result mechanism is required before
extending the shared application's handler admission and dispatch. The attempted
integration was removed; borrowed request/reply callbacks remain the actual
implemented HTTP application contract. Do not count direct factory returns as
returned-response dispatch or production listener migration.

The prior independent small/bulk string placement restored native acceptance
without moving pointers or changing quotas. Image
`build/install/native-large-span-2026-10-06` passes all 20 exact native bootstrap
stages, two-generation combined-entry regeneration and relocated self-build
without a Rust launcher. Native public Response and callback/rooting checks
passed normal/ASan/UBSan builds; proof hashes matched that accepted revision.
The larger callback compiler fixture uses the existing compiler profile and
explicitly verifies default output-bound rejection; applications keep defaults.
Current regressions pass 412 engine tests, 64 CLI tests, 88 tooling tests and
329 package checks. These accepted results supersede historical budget and
fragmentation failures below. Physical-resource/Linux/staging acceptance and
the remaining Response/file/returned-response/server/error-containment
migration requirements are not complete.
Final beta release and source-aware audit also pass: 140-source build/typechecking,
exact reproduction, benchmarks, isolated installed-launcher verification and
six zero-failure host load requests with model hydration skipped. The temporary
listener is stopped. See the latest production-readiness section for evidence.

The prior dispatch-only compiler consolidated Response signature lookup and
static dispatch
without changing public behavior or production quotas. Expanded focused checks
cover all six host-only targets/signatures and partial-name rejection. Final
regressions pass 412 engine tests, 64 CLI tests, 88 tooling tests and 329 package
checks. Actual native combined-entry compilation passed the unchanged
80-million-instruction gate (79,635,721 in the diagnostic profile), but native
self-lowering failed from arena fragmentation: a 2,013,359-byte request could not
fit the largest 1,815,917-byte free span despite 14,616,779 free bytes. No
native image was accepted for that revision. The large-span acceptance above
supersedes this failure.
For that revision, beta release and source-aware audit passed, including exact reproduction,
benchmarks and isolated installation checks. Six compiled-host load requests
passed with model hydration skipped and the listener stopped; native fragmentation
and accepted-image checks remained open until the large-span acceptance above.

Public text/HTML/JSON/status/redirect factories bind to language-owned functions
when Response is explicitly declared/imported, in source, host bytecode and the
language compiler. Missing providers (including file) and wrong signatures are
rejected; programs without the class retain host behavior. Automatic loading,
files/streams, returned-response server dispatch and request-local containment
remain open. A changed compiler requires fresh native bootstrap acceptance.

Current binding revision passes 412 engine tests, 64 CLI tests and 88 tooling
tests. Native bootstrap remains unaccepted: combined-entry compilation exceeds
the unchanged 80-million-instruction limit (80,179,114 in a diagnostic-only exact
reproduction). Native collector root-retention/reuse checks pass normal and
ASan/UBSan builds from explicit seeds, not an accepted compiler image. Historical
native acceptance below does not apply to this revision.

Current beta release verification and its final audit pass: 140 sources, 329
package checks, exact reproduction, benchmarks and isolated installed-launcher
checks. Six fresh host load requests pass. These are host-release results, not
acceptance of the changed native image or completion of the zero-Rust goal.

Language-owned status/redirect factories now raise `Runtime.fail` on invalid
input, preserving the public diagnostic and preventing invalid returned values.
Source/VM and native normal/ASan/UBSan checks cover thirteen failure cases.
The low-level Response value still retains constructor/cookie/framing diagnostics.
Public factory binding and request-local error containment remain open; native
failure currently terminates the process. This provider change does not alter
the accepted native compiler/backend image.

Verification passes 411 engine tests, 64 CLI tests (two engine diagnostics
ignored), 88 tooling tests, 140-source builds/typechecks and 329 package checks.
Final-source native proof, six zero-failure host load requests, exact artifact
reproduction, benchmarks, isolated installation and release audit all pass.
The temporary listener is stopped. See the latest production-readiness section
for evidence paths and remaining production boundaries.

Runtime.fail supplies the execution-failure primitive needed by public factory
binding, with compiler, source/VM, language ScalarVm and native support. It does
not itself bind public Response calls or complete listener migration. Compiler
and native backend changes invalidate historical native compiler acceptance;
fresh image `build/install/native-runtime-fail-2026-10-05` now passes all 20
exact native bootstrap stages without a Rust launcher, relocated image checks,
and normal/ASan/UBSan diagnostic tests. Physical-resource and Linux/staging
acceptance remain open. See `docs/runtime-fail.md`.

This milestone passes 410 engine and 64 CLI tests (two ignored diagnostics),
88 tooling tests, all 140 source builds/typechecks and 329 package checks.
Exact artifact reproduction, benchmarks, isolated installation and final release
audit pass. The initial ONNX readiness probe crashed; an unchanged direct retry
and full release retry passed, but readiness stability remains an open concern.
Native failure is process-fatal, not request-local error containment.

Text/HTML/JSON/status/redirect factory bodies now exist as internal `.oox`
functions in the Response provider. Redirect construction matches the host's
local absolute path/CRLF policy, with differential coverage for 135 targets.
The native driver executes these bodies and frames redirects without Rust.
Public factory spelling, compiler binding, provider loading and conversion of
error-bearing values to public errors remain open. This is factory-body progress,
not completion of the static factory or production listener migration.
Current evidence passes 409 engine and 64 CLI tests (two intentionally ignored
diagnostics, four test threads), 88 tooling tests, 138-source build/typechecking,
325 package checks, exact reproduction, benchmarks, isolated install and release
audit. Native normal/ASan/UBSan proofs match the four final provider/driver source
hashes; six compiled-host load requests pass and the temporary host is stopped.

An actual explicitly imported `Response` class now owns text values, independent
cookie snapshots and conversion to bounded language-owned HTTP framers. Strict
host/source/VM tests match ASCII cookie policy, and native normal/sanitized
execution passes without a Rust launcher. Factory syntax/provider loading,
public redirect binding, files/streams, returned-response dispatch and production
listener migration remain open; see `docs/http-public-response.md`.
This value milestone passes 408 engine and 64 CLI tests (two intentionally
ignored diagnostics, four test threads), 88 tooling tests, all 138 source
typechecks/builds and 325 package checks, exact bytecode reproduction, benchmarks,
isolated installation and release audit. Six fresh compiled-host load requests
pass, and the temporary host is stopped. Final native proof hashes match all
four Response provider/driver sources; the compiler image is unchanged.

The native response encoder's nine-code restriction is removed: it accepts
100 through 599, supports redirects/application statuses, and enforces bodyless
1xx/204/205/304 plus HEAD framing. Source/VM and native response oracles cover
the full 500-code range. This is a prerequisite for public Response migration,
not factory binding or returned-response/listener integration. See the latest
production-readiness section for verification and standards references.
The current prerequisite passes 323 package checks, exact bytecode reproduction,
64 CLI tests, 88 tooling tests, native framing/TCP sanitizer checks and six
compiled-host load requests. All 407 non-ignored engine tests passed across the
concurrent run and an isolated unchanged-limit lexer retry; the first full run
had a lexer execution-deadline failure and must not be described as green.
Release verification, isolated install execution/self-reproduction/host ABI,
and the source-digest-aware release audit also pass for this prerequisite.

The actual language-owned `Request` class now exists in
`runtime/http-public-request.oox`, with all eight public String-returning
selectors. Source/VM differential checks match the host helpers, and a native
owned/borrowed Request driver passes normal and ASan/UBSan execution without a
Rust launcher. This uses explicit imports and framing construction: the default
production listener still constructs Rust RequestValue, and public Response/Api
factories and dispatch remain unmigrated. See the latest production-readiness
section for current evidence; older HTTP source-hash reports are historical.
Current verification passes 406 engine tests, 64 CLI tests, 136-source
typechecking/build, 323 package checks, exact compiler/package reproduction,
isolated install execution/self-reproduction/host ABI, six load requests and
release audit. Fresh native framing and TCP sanitizer reports cover the changed
body-octet class; all 17 TCP source hashes match the worktree. Default public API
lowering still fails without provider imports; the temporary host is stopped.

Native request handlers now have the legacy-shaped `form:` String selector plus
typed `formValue:bytes:` diagnostics, while strict `form:bytes:` remains unchanged.
The request adapter normalizes raw UTF-8 before percent decoding, matching Rust's
HTTP reader. Focused Rust/source/VM parity and 133-source typechecking pass.
This implements native request form compatibility; it does not migrate the
Rust-owned `Request` type or production `Api`/`Response` providers.

**Package compilation budget gate is cleared:** arity memoization, imported-main
scan simplification and source-snapshot signature-tail caching preserve lookup
semantics without raising quotas or removing fixtures. All 133 sources build.
The fresh self-hosted regression compiles both the combined native entrypoint
and full HTTP application under the unchanged 50-million limit. Signature cache
parity and reset tests and all 88 tooling tests pass. Full engine/CLI verification
passes 404 engine tests
and 64 CLI tests, with two ignored diagnostics. Fresh release passes 320 package
checks, exact artifact reproduction and isolated install execution,
self-reproduction and host ABI checks. Current load (six requests, zero failures)
and release audit pass; the temporary host is stopped.
After consolidating all five identical signature searches, fresh native
bootstrap passes all 20 stages at the unchanged profiles and exports
`build/install/native-shared-signature-2026-10-05`. Relocated empty-environment
CLI and callback/function-value sanitizer checks pass. The diagnostic combined
cost is 79,236,587 charged instructions; acceptance comes from the separate
unmodified production-profile verifier, not its diagnostic budget. Final-state
release/install, current load and audit pass. The fresh image passes 547
compatibility cases, 278 strict-form cases, all six HTTP corpora, and TCP
69-case routing/23-case compatibility/276-request lifecycle checks under
sanitizers. Reported source hashes match the worktree and the temporary host is
stopped. Physical-resource, Linux/staging and provider migration gates stay open.
Final native evidence passes 547 compatibility cases, 278 strict-form cases,
all six HTTP corpora and 23 compatibility wire cases under sanitizers. The
69-case TCP corpus passes 276-request lifecycle sequences and shutdown/rebinding.

The bounded `HttpLegacyUrlCodec` compatibility core is implemented in `.oox`:
literal malformed escapes, lossy UTF-8 and first-match form fields match the
current Rust helper in source/VM differential tests. All 283 native compatibility
cases and 278 strict-form regressions pass with sanitizers; admission harnesses
pass natively and in source/VM. The strict request contract remains unchanged.
At that earlier core milestone, next was native request integration and migration of the actual legacy
`Request.form:`/`Api` surface, not a claim that introducing a separate codec
has removed those Rust providers. See [the migration boundary](http-form.md#migration-boundary).
The fresh 132-source release passes 318 package checks, exact artifact
reproduction and isolated installed-launcher execution/self-reproduction/host
ABI verification. Native TCP lifecycle regressions and the six-request
compiled-host load check also pass; no temporary listener remains.

Native `HttpForm` and request `form:bytes:` provide bounded, strict form decoding,
media/charset admission, atomic failure and duplicate-aware typed lookups.
Source/bootstrap-VM admission, 129-source typechecking, 87 script tests, 20 exact
native bootstrap stages and all 278 native/sanitized corpus cases pass. This
does not replace permissive Rust-backed `Request.form:`; its compatibility
adapter/policy, old `Api` and AI/job provider migration remain required work.
See [the form contract](http-form.md) for the explicit difference and limits.
Final native profile admission and nine live form cases pass, as do 184-request
default/service sequences under sanitizers. Final release passes 316 package
checks, exact artifact reproduction and isolated install/self-reproduction/host
ABI verification. The refreshed release audit passes. These are bounded native
form proofs, not completion of legacy `Api` or production provider migration.

Version-3 native images add source `serve` with separate compiler/application
grants, an explicit listener, service-only application resource selection and
interruption cleanup. The packaged `runtime/native-server.oox` exercises the
language-owned lifecycle. The image passes 20 exact bootstrap stages and
relocated command/self-build verification; all 87 script tests and 127-source
typechecking pass. This does not migrate the existing manifest `Api` application
or its AI/job providers; those remain non-negotiable zero-Rust requirements.
Real native `serve` root/health/HEAD/404 responses, launcher cancellation and
listener rebinding pass; non-server/legacy `Api` sources fail closed. The final
package release passes 314 checks and isolated install/self-reproduction/host
ABI verification, and final release audit passes. The native image is still
separate from the Rust-backed package launcher, not a production replacement.

Explicit native service executables now drain an active bounded exchange on
SIGINT/SIGTERM and close the listener before accepting another connection.
The language-owned server returns `stopped`; default/compiler signal dispositions
are preserved. Real idle/drain/rebind and sanitizer checks pass. A fragment-based
final C assembly fix restores all 20 exact native bootstrap stages without
raising quotas, including two combined-compiler generations. All 81 script
tests, six native HTTP sanitizer corpora and focused native backend tests pass.
Final release passes 314 package checks, exact artifact reproduction and isolated
installation/self-reproduction/host ABI verification; final release audit passes.
See the latest evidence in [production readiness](production-readiness.md).
Production `serve`, AI/CLI/provider migration, escalation, concurrency and
physical/indefinite-lifetime acceptance remain open; the full goal is unchanged.

The reusable `.oox` `HttpServer` now owns sequential accept/exchange/close and
pre-accept application/transport admission, with independently optional request
and consecutive-idle limits. It closes connections on normal exchange failures
and returns per-run counters. Source/bootstrap-VM admission and package typecheck
pass, including minimum-integer request/idle and response-limit rejection.
Native wire verification passes 148 requests per profile normally and under
sanitizers, unlimited-request-count serving with idle termination and read-timeout
recovery. Eighty script tests, 20 exact native bootstrap stages, 314 final package
checks and six compiled host requests pass. Final package release verification
passes exact artifact reproduction, isolated installation, self-reproduction and
host ABI checks; the refreshed release audit passes current digests. This is
not a Rust `serve` replacement; the later signal milestone above is separate.

Native server applications now have an explicit `service` profile for bounded
accept epochs rather than cumulative process-wide instruction/time/stdout/TCP
ceilings. It performs root-preserving collection and retains all quota sizes,
capability/listener admission, connection byte grants and handle generations.
Two bootstrap attempts exposed final-emission arena fragmentation, not a total
live-byte overflow. Releasing the normalization buffer after its join resolves
the failure under unchanged limits. Image
`build/install/native-service-epoch-final-2026-10-05` passes 20 exact native
bootstrap stages and two combined-entry generations. TCP checks pass 148
same-process requests in both profiles and service transfers beyond the default
cumulative ceiling; all six HTTP corpora pass normally and under sanitizers.
The final formatted-source fingerprint matches the bootstrap report; relocated
native commands, self-build, focused backend tests, 79 script tests, 312 package
checks and six compiled-host requests pass. Final package release verification
passes exact artifact reproduction, isolated installation and host ABI checks;
the refreshed release audit passes current source/artifact digests.
This is not production `serve` migration, resource-fault recovery, concurrency,
shutdown or indefinite-lifetime acceptance. See
[the epoch contract](native-c-backend.md#service-request-epochs).

Current-class `self` sends now have declaration-order-independent selector arity
checking, with source/compiler regressions for forward methods, labelled calls,
initializer bodies and unrelated-class signatures. Signature indexing shares
the initializer scan and uses direct exact lookup to preserve fixed resource
limits. Fresh image `build/install/native-self-selector-direct-2026-10-05`
passes all 20 native bootstrap stages, relocated native command checks, six
normal/sanitized HTTP corpora and 148 same-process TCP requests per build. Its
portable entry is 746,090 bytes. The package build passes 124 sources and all
312 package checks pass. Final release, isolated install verification and release
audit pass, as do six refreshed compiled-host HTTP requests with hydration
skipped and the listener stopped. The full engine/CLI rerun with two test threads
passes 398/64 tests with two existing ignored diagnostics. A prior fully parallel
lexer-child deadline failure remains recorded separately; its isolated rerun
also passed without changing limits. Ordinary
local/field receiver selector lookup remains global, so this is not a claim of
complete receiver-specific dispatch validation. See
[the self-selector milestone](production-readiness.md#class-scoped-self-selector-arity).

Declared dotted argument fields now resolve against their owning class,
including nested paths on function-returned locals and a local field alias.
Positive/negative regression fixtures and the restored Content-Type integration
pass. Fresh image `build/install/native-field-inference-2026-10-05` passes
20-stage executable bootstrap regeneration and relocated native command checks;
its portable entry is 738,228 bytes. All six native HTTP corpora and normal/
sanitized TCP checks pass. Package checks total 309; 398 engine and 64 CLI tests
pass with two existing ignored diagnostics, alongside 79 script tests.
This does not close general inference, selector arity, production serving,
provider migration or long-lived resource acceptance. See
[the compiler milestone](production-readiness.md#class-scoped-argument-field-types).
The header/bootstrap snapshot below is historical.

Native request Content-Type metadata now has a language-owned bounded parser and
an explicit UTF-8 charset admission helper. Normal/ASan/UBSan verification covers
36 grammar/resource vectors, all 256 quoted codepoints, five real handler cases
and 148 same-process requests. The reusable connection exchange remains the
transport boundary. This does not migrate production serving/providers, implement
automatic body policy or forms, or establish indefinite request reclamation.
See [the metadata contract](native-http-application.md#content-type-metadata).
The header/bootstrap evidence below predates these application additions.

Language-owned request header queries now preserve duplicate order and distinguish
missing, empty and ambiguous singleton values. A real native integration failure
also exposed and fixed global-function precedence over local bare identifiers in
nested call arguments. Fresh image `build/install/native-header-query-2026-10-05`
passes 20-stage executable bootstrap regeneration, native command/self-build and
the isolated shadowing regression; the portable entry is 735,004 bytes. Normal
and sanitized HTTP corpora pass 33 header vectors and 256 query codepoints; TCP
passes 51 transactions, 32 routing cases and five header-query cases per build.
Current-source hash checks and reports are retained in
`build/native-header-query-{bootstrap,image,tcp,framing}.json`.
The full parallel suite passes 398 engine and 64 CLI tests with two existing
ignored diagnostics; 76 script tests and 302 package checks pass. Release
verification includes 118-source typechecking, exact artifact reproduction and
isolated launcher/self-reproduction/host ABI checks; release audit and six
compiled host requests pass, with hydration skipped and the listener stopped.
Header lookup does not parse content types/forms/cookies or replace the production
server/providers. Physical/cross-platform acceptance and request resource scopes
remain open. See [header queries](production-readiness.md#language-owned-header-queries).
The evidence below predates this compiler and header milestone.

Bootstrap persisted workers now use generation tokens to fence claim, progress
and completion against numeric job-ID reuse. A forced same-ID/timestamp
regression demonstrates the previous defect; the final parallel suite passes
398 engine and 64 CLI tests (two existing ignored diagnostics), including legacy
state compatibility and the native compiler fixture. All 74 script tests pass.
Release verification passes 298 package checks, exact artifact reproduction and
isolated launcher/self-reproduction/host ABI checks; release audit passes.
This is transitional hardening, not AI/provider migration or proof of the exact
historical model-job failure cause. See
[worker fencing](production-readiness.md#detached-worker-generation-fencing).

Body payloads now have explicit strict UTF-8 decoding with independent
value/error/offset results, no partial text on failure and no raw-payload mutation.
Source/VM decoding regressions, 396 engine and 64 CLI tests serially (two existing
ignored diagnostics), and all 74 script tests pass. Native normal/sanitized
corpora cover 37 vectors and 256 single-octet inputs; TCP verifies seven text
cases per build, 46 transactions and 27 routing cases. Release verification
passes 298 package checks, 115-source typechecking, exact artifact reproduction,
benchmarking over 892,038 source bytes and isolated launcher/self-reproduction
and host ABI checks. Release audit and six compiled HTTP requests pass with
hydration skipped; the listener was stopped. Content-Type/form handling,
packed bytes, generic Result parity and request resource scopes remain open.
See [the text milestone](production-readiness.md#strict-native-body-text-decoding).
The retained-payload evidence below precedes these text-decoding edits.

Native HTTP framing now retains bounded numeric body octets and gives handlers
detached payload snapshots, with lossless byte access and numeric JSON encoding.
Source/VM payload regressions and the full serial suite (396 engine, 64 CLI,
two existing ignored diagnostics) pass, as do all 72 script tests. Native TCP
checks retain all 256 payload octets in normal/sanitized handlers across 39
transactions and 20 routing cases per build; framing checks verify payloads at
88 splits and 87 truncated prefixes. These use the integrity-verified admission
image with unchanged compiler/backend sources. Release verification passes
298 package checks, 115-source typechecking, exact artifact reproduction,
benchmarking over 884,050 source bytes and isolated launcher/self-reproduction
and host ABI checks. Release audit and six compiled HTTP requests pass with
hydration skipped; the listener was stopped. The earlier parallel model-job
fixture failure remains unresolved. Storage/indexing remains record-based and linear; packed buffers,
text/form decoding, binary responses and request resource scopes remain open.
See [the payload milestone](production-readiness.md#bounded-native-request-payloads).
The admission evidence below precedes these payload edits.

The HTTP binder now queries declared function signatures without executing
callbacks and rejects wrong request/response/void contracts before mutation.
The transport stops before publishing a port or calling `Tcp.accept` on admission
failure; native grant initialization may already bind the OS listener. Combined
entry admission uses 49,469,945 of 50,000,000 instructions (530,055 headroom).
On 2026-10-05, source/VM/native sanitizer regressions, 396 engine and 64 CLI
tests (serial; two existing ignored diagnostics), and 72 script tests pass.
An earlier parallel model-job connection-refusal failure passes in isolation;
its cause and parallel-suite reliability remain unresolved. Fresh image
`build/install/native-handler-admission-2026-10-05` passes 20-stage exact
regeneration, relocated commands/self-build and normal/sanitized HTTP/TCP checks,
including invalid-handler rejection before acceptance. Its portable entry
artifact is 735,305 bytes. Release verification passes 298 checks, 115-source
typechecking, exact compiler/package artifact reproduction, benchmarking over
878,609 source bytes, isolated installation/launcher self-reproduction and host
ABI checks. The final release audit and six-request compiled host HTTP smoke
pass; model hydration was skipped and the listener was stopped. See
[the admission milestone](production-readiness.md#http-handler-signature-admission).
The image and release results below describe the preceding milestone.

The native transport now dispatches retained function callbacks through
language-owned request/response objects instead of hard-coded string-handler
branches. Its borrowed invocation path rejects owning/unannotated targets before
body execution and preserves caller ownership in source checking. See
[the application contract](native-http-application.md). Registration-time
signature admission was open at this preceding milestone; full host API parity,
request body retention and production listener migration remain open. Historical image
`build/install/native-http-handlers-2026-10-04` passes 20-stage exact regeneration,
relocated commands/self-build, framing/TCP and sanitizer checks. Its wire suite
passes 38 transactions and 19 normal/sanitized routing cases. Verification passes
395 engine and 64 CLI tests, 72 script tests, 115-source typechecking, 298 package
checks, exact reproduction, isolated installation, six compiled HTTP requests
with hydration skipped, and release audit. Combined-entry admission is
49,331,367 of 50,000,000 instructions, leaving 668,633 headroom after eliminating
redundant lexer checks without weakening general symbol validation. See
[the milestone evidence](production-readiness.md#native-callable-http-handlers).
The signature image/results below describe the preceding milestone, not these
edits. Full zero-Rust and physical/cross-platform acceptance remain incomplete.

Declared callback metadata now preserves named free-function types
and adds pre-body argument and return validation in native lowering and the
bootstrap VM. Static `Function` return types remain erased. ScalarVm admits the
metadata but still lacks function-reference execution. The fresh native image is
`build/install/native-callback-signatures-2026-10-03`, with 20-stage exact
regeneration, relocated commands/self-build, HTTP/TCP and sanitizer checks.
Final verification on 2026-10-04 passes 394 engine and 64 CLI tests, 72 script
tests, 113-source typechecking, 296 package checks, exact reproduction, isolated
installation and release audit. The compiled Rust-host smoke passes six requests
with hydration skipped. Compiler admission uses 49,919,890 of 50,000,000
instructions, leaving only 80,110 headroom. Earlier image/release results below
are historical. Static callback typing, generic reification, native application
handlers, provider removal and physical/cross-platform acceptance remain open.
See [the signature milestone](production-readiness.md#declared-callback-signatures).

The bootstrap HTTP decoder now preserves UTF-8 and avoids character-boundary
panics on malformed percent escapes in query/form/route parameters. Its source
and bytecode handler behavior is covered by regression tests; this fix does not
move URI decoding or application handlers into the native server. See
[request-decoding hardening](production-readiness.md#utf-8-request-decoding).

Native named function values now lower from the compiler's existing
`push_function` contract. They retain checked module-local identities and traced
display names through parameters, returns, locals and object fields. The
callback-retention probe also required fixing standalone constructor statements:
initializers are now actually emitted, with arity checks and class-name shadowing
preserved. See [the native function-value contract](native-c-backend.md#function-values).
Checked `invoke` messages now execute references through existing call frames and
budgets, including argument roots during collection. Direct bindings and bare
function returns now use the correct identifier resolution, preserving parameter
shadowing. `Function` is still erased, returning `Object`; static typed signatures and
native callable Api/Request/Response wiring remain open. This is not application
handler execution or zero-Rust completion.

Last verified native image before signature changes: `build/install/native-callback-invocation-final-2026-10-03`, with fresh
20-stage exact regeneration, relocated command/self-build, native HTTP/TCP and
sanitizer evidence, including three installed runtime invocation rejection cases.
The unchanged package compiler gate now uses 49,781,298 of 50,000,000 instructions,
leaving 218,702 after removing redundant source-scan work. The latest local engine
run passes 392 engine tests and 64 CLI tests; all 72 native-script tests pass.
Fresh release verification passes 296 package checks over 113 sources (857,098
bytes), exact reproduction, benchmarks, isolated installation and release audit;
the compiled Rust-host smoke completes six requests with no failures, with model
hydration skipped.
See [the invocation milestone](production-readiness.md#checked-indirect-function-invocation)
for package/release evidence. Physical acceptance and the remaining completion
gates are still open.

The native driver selects through a bounded `.oox` route table: path/query
separation, raw parameters, method-aware dispatch keys, explicit HEAD precedence
and automatic OPTIONS/405/Allow. Native corpus and wire/sanitizer checks exercise
the real policy. See [the router contract](http-router.md). Callable Api/Request
wiring, URI decoding, production `serve` and long-lived request resource scopes
remain open. That routing milestone did not change compiler/backend sources;
the function-value and constructor work above does.

HTTP response framing now belongs to a bounded `.oox` encoder, not hand-written
transport-driver strings. It owns octet lengths, reserved fields, HEAD and empty
204 responses. Native corpus and TCP/sanitizer verification cover the library;
that milestone's compiler image was `build/install/native-lazy-static-scope-2026-10-03`
because compiler/backend sources are unchanged. See
[the response contract](http-response-framing.md). Production `serve` and
long-lived request-resource scopes remain open.

Lazy static-call scope capture restores some compiler headroom (2026-10-03,
macOS ARM64). Combined-entry admission now uses 49,732,107 instructions under
the unchanged 50,000,000 limit, down from 49,922,425; only 267,893 instructions
remain. That milestone's native image was
`build/install/native-lazy-static-scope-2026-10-03`, with fresh exact regeneration,
installed-command, native HTTP and TCP/recovery/budget/sanitizer evidence.
This optimization preserves validation and does not close server or AI gates.

Native per-connection byte accounting now passes real-wire and sanitizer checks
(2026-10-03, macOS ARM64). Explicit `--connection-bytes` grants narrow read/write
allowances; exhaustion is recoverable and the next handle starts with fresh
connection counters. The unchanged 16 MiB process output ceiling is verified
across multiple connections and remains fatal. That milestone's image was
`build/install/native-connection-bytes-2026-10-03`; current reports use the
optimized compiler image above. This is a connection
budget, not a long-lived CPU/memory request profile or production `serve` switch.

Native TCP peer recovery now passes real-wire and sanitizer checks (2026-10-03,
macOS ARM64). A reset while reading or failure while sending is recoverable;
the same native process closes that handle and answers the next client with
fresh state. That milestone's image was
`build/install/native-peer-recovery-2026-10-03`; current reports have since moved
to the connection-byte image above. This does not add a long-lived server profile or reset
resource budgets. Complete typed errors and production integration remain open.

The native boundary also includes executable TCP transport (2026-10-03, macOS
ARM64). A fresh installed image builds/runs the actual `.oox` framing policies
over a granted listener, with raw binary reads, checked handles, connection
deadlines and language-owned fixed responses. Wire, sanitizer, self-regeneration
and release evidence is retained for `build/install/native-tcp-2026-10-03`.
This is a bounded conformance driver, not the production server: `serve` still
uses Rust, and native execution still has a 180-second process ceiling. See
[the provider contract and remaining gates](native-tcp-provider.md).

Native HTTP policy execution is now verified on macOS ARM64 (2026-10-03): the
installed Rust-free compiler builds the actual request/body/Host policies, and
an optimized default-profile executable plus ASan/UBSan execution match the
framing corpus oracle. The retained report is
`build/native-http-framing-verification.json`; the platform workflow now retains
the same evidence, with remote Linux acceptance still open. This establishes the
parser's native backend compatibility, not native socket transport or a server
switchover. Rust still owns live listener integration. See
[the native HTTP checks](http-request-framing.md#rust-free-native-policy-execution).

As of 2026-10-02, the executable `.oox` compiler passes exact persisted
self-reproduction and package-bytecode reproduction on the native host VM.
Package/release commands and isolated installation verification pass. The
language-owned ScalarVm self probe still exceeds its unchanged 500-million
parent-instruction ceiling, now in label lookup; the Rust-free runtime and the
remaining migration exit criteria are not complete.

An opt-in execution-cost diagnostic now distinguishes parent work from child
work. Its 2026-10-02 run reached the 180-second parent deadline after 296,925,728
parent instructions and 256,734 child instructions, in
`OxCompiler::msg::tokenForWord:`. Host self-compilation used 48,993,716
instructions. Host input used an absolute path and child input used the portable
path, so these are workload measurements, not an identical-stream comparison
or a reproduction proof. The observed parent/child overhead is about 1,157
instructions per child instruction across this partial run; it is not a
prediction of full-run cost or elapsed time. The diagnostic passing means it
collected evidence, not that child self-compilation passed.

The next execution milestone must address the nested-interpreter architecture:
establish a compiler-generated Rust-free execution path and its primitive/OS
boundary, with fail-closed unsupported operations and differential tests, before
treating more local instruction-count reductions as a route to full
self-hosting. A handwritten native language VM would merely replace Rust with
another native runtime and would not satisfy Phase 6. Existing resource ceilings
and exact-reproduction gates stay unchanged.

The first generated native path now exists in `runtime/native-c.oox`: direct
scalar C11 functions and branches, with no bytecode interpreter in the emitted
executable. The packaged numeric example runs on macOS from an unrelated
working directory with an empty environment and links only the system library.
The backend itself compiles through `.oox` compiler code, and its native output
has differential and undefined-behavior-sanitized tests. This starts the native
backend; initial emission still uses Rust, and the fixed scalar profile does
not yet compile the full compiler or server. Classes, field defaults,
aliased mutation and selector dispatch now lower to direct native functions.
Object cycles and string fields participate in bounded collection; object
display parity and compiler/server resource acceptance remain open. UTF-8 strings now
have differential sanitizer coverage and a bounded non-moving collector with
explicit roots and descriptor reuse. Fragmentation, view pinning, and physical
memory acceptance remain open. Native `Number.parse`/`parseOr` now use checked, locale-independent
byte-span accumulation rather than a Rust provider. The CI string sample
also covers parsing. Linux CI
execution has been added but remains unverified until an actual run completes.
Native `TokenBuffer` storage now supports bounded append/read/reset/join/text
and participates in collection through retained token strings and object fields.
Native source/token cursors now support Unicode/line traversal, relative
lookahead, normalized remaining text and balanced call capture. They retain
bounded cursor state and root immutable input spans; resource acceptance remains
open. Inspection of the built compiler's call targets confirms that `Json.object`
and `Json.array` remain required, including dictionaries used during bytecode
validation and emission, not only optional AST reporting. Constructed JSON
containers now have bounded native storage, snapshot semantics, typed access
and encoding. JSON parsing/null/floating-point values remain separate gaps.
The built compiler artifact currently contains 316 messages, one initializer,
and one top-level entry function. The backend now admits 512 program functions
and selectors without widening per-function or execution budgets. A real-artifact
emitter produces compilable C with enforced configuration/filesystem declarations.
Explicit config/source grants support `Config.get`, `File.exists`/`File.read`.
Native compiler execution produces bytecode for a small input; self-compilation
still fails at the unchanged 50-million-instruction budget. Non-consuming field
lookahead advances the native probe past syntax diagnostics. Forward scope
capture in static-call validation advances it to function-call validation.
Function-call scope capture is now lazy and avoids ordinary suffix copies.
Deferring static lookahead and exact-delimited cache membership reduce measured
cost to 43607334 charged steps before that phase, including 20964426 in static
validation. Reusing current function names also advances it past returned-call
validation to condition validation. Overlapping scope capture now restarts over
the original token stream without copying the suffix or moving existing cursors.
Lazy condition capture skips unused intermediate scopes while retaining final
cache state. The preceding probe completed condition validation and reached
emission name collection. A single explicit combined scan now supplies validation
and emission; direct calls still scan their own input. Declaration lookahead
replaces per-token pending flags while preserving malformed-token behavior.
Native buffer joins now reuse exact contiguous owned spans with collection-safe
rooting and copy fallbacks. Direct scope exhaustion checks now avoid per-token
wrapper calls. Direct condition exhaustion checks preserve final cache capture
and save more than 50000 instructions in a same-input differential test. Current
condition entry is 40634233 steps (previously 40898101). Native normalized cursor
views previously saved 436117 instructions on unchanged input. Shared exact-line
lookup reached emission at 47763751 (preceding 48458732), with slightly changed
compiler source, so this comparison is phase evidence. Class fields complete and
the bounded native character-search cache reached emission at 47757009,
saving 6742 steps on unchanged compiler input. Non-owning cache keys are
invalidated before collection recycles strings. Per-cursor line bounds reuse
reached emission at 47347533, saving another 409476 steps on unchanged input;
initializer scanning starts at 48430645. Cold byte-scan charges remain exact and
cached reads charge one tick. Metadata resets with new cursor identities and
does not add string roots.
Direct EOF checks in static/function call validation now reach emission at
47030498, saving 343423 steps versus 47373921 for the prior binary on identical
current compiler input; initializer scanning starts at 48113942. Differential
tests retain cleanup, previous-token state, diagnostics and cursor exhaustion.
Conservative native CR-free metadata advances emission entry to 46574800
(455698 earlier on unchanged compiler input) and initializer entry to 46879411
(1234531 earlier). The sole class initializer completes; its diagnostic-captured
6563-byte constructor bytecode matches the persisted host artifact exactly.
Class-message emission starts at 48976961. The unchanged budget still exhausts
at 50000001 in message-body call-argument emission (`bytecodeCallPushes:`).
Empty-concat identity then reaches emission at 46455884 (118916 earlier on
identical input), initializer scanning at 46760473 and class messages at 48857384.
At the unchanged 50000001-step failure, cumulative allocation requests fall by
40469 and requested bytes by 2013653; both partial probes collect 14 times.
This is not peak-memory or full-workload acceptance. That failing frame was
message-body block scanning (`bytecodeNextBlockStatement:buffer:`).
Balanced first-character keyword dispatch halves host classification cost over
28672 differential inputs while retaining exact spellings and identifier fallback.
Matched native probes with identical current compiler input reach emission at
46617934 before and 45648991 after, saving 968943 steps. Initializer scanning
starts at 45953580 and class messages at 48056498. The unchanged 50000001-step
failure is now inside nested if/else emission, in
`bytecodeNextSemicolonStatement:buffer:`. Preceding phase samples use different
compiler input and are not this paired benchmark's baseline.
Two-entry native lookahead offset reuse then saves 339097 emission-entry steps
on unchanged input (45648991 to 45309894), preserving cold byte/token charges,
rooted source ownership and slot-reuse invalidation. Initializer scanning starts
at 45614483 and class messages at 47717401. At the unchanged 50000001-step
failure, the named frame is `bytecodeNextStatement:` within nested if/else/body
emission. Added bounded cursor metadata does not prove full memory acceptance.
Adjacent immutable concatenation now reuses one bounded live arena allocation
or an explicitly registered source snapshot. Snapshot membership is charged;
unregistered pointers, separate grants, gaps, overlaps and reversed views copy.
On unchanged compiler input, emission entry moves from 45309894 to 42421236,
saving 2888658 steps. At that matched phase, nonempty allocation requests fall
from 227763 to 59706 and requested bytes from 3221863 to 2068475: 168057 copies
and 1153388 requested bytes avoided. Later final-budget totals are not comparable
because the optimized compiler executes more emission work before rejection.
Class messages start at 44828743; full native self-compilation still exceeds
the unchanged instruction ceiling. No timing or total physical-memory acceptance.
Partitioned transient arity records now preserve exact/colon-extension
dependencies while limiting lookups and publication invalidation to one bucket.
Colon-boundary normalization keeps bare selectors with their extensions; exact
records and first-declaration precedence remain separate and unchanged. Empty
indexes return early, and both indexes reset between compilations. On identical
modified compiler input, initial emission costs 181 more instructions, but the
matched `lexCursor:buffer:` publication moves from 49599666 to 49265239 (334427
earlier). The unchanged budget admits 90 publication entries instead of 83;
these are entries, not completed messages. The optimized failure is now uncached
message-arity lookup during value-message/return emission. Full native artifact
emission and self-reproduction remain incomplete; no ceiling was raised.
Cold arity queries now use a lazy ordered declaration index, extended only when
active table snapshots match publication state. Table replacement rebuilds it;
CR-bearing tables preserve the linear path and reset clears readiness. Exact and
prefix precedence, duplicates and empty arities remain unchanged. Five fields
and four helper messages add storage and compiler source; whole-workload memory
acceptance is still open. Matched native probes on identical modified input
save 87109 instructions by `bytecodeAllowedDatabaseSelector:` publication and
admit 83 entries instead of 78 before rejection. Initial emission costs 588 more
instructions. This modest fixed-input gain is not comparable with earlier
revision totals: the larger compiler source itself requires more compilation
work. Full native self-reproduction still fails at the unchanged instruction
ceiling, now in nested else/if statement emission.
Native self-reproduction now exactly emits the full 560122-byte artifact in an
uninstrumented binary with explicit `--resource-profile compiler` (80 million
charged instructions, 2 MiB stdout) and the unchanged 16 MiB arena. Large
allocation splits use trailing edges, avoiding the measured compiler-workload
fragmentation failure while preserving nonmoving ownership and GC roots. The
diagnostic run charges about 66.2 million instructions; the default 50-million instruction
and 64 KiB stdout contracts still do not admit it. Fixed-profile compute/output
admission is now implemented explicitly; physical-memory/time evidence and
native backend re-emission remain the next compiler gates.
Native compilation of the backend driver and its imports now exactly matches
the package artifact after flattening its nested instruction dispatch, with no
raised local/call or other limits. The seeded native driver emits executable
hello C. Full compiler and driver C emission now succeed under the unchanged
compiler profile after ordered name lookup, single-pass initialization and buffered
output assembly. The native regeneration verifier builds both explicit C seeds,
checks source-to-package bytecode equality, regenerates both C files exactly, and
repeats the chain with regenerated binaries without invoking the Rust launcher.
Initial seed provisioning, native packaging/provider migration, physical-resource
acceptance and Linux/staging evidence remain incomplete.
Canonical relative subdirectory imports now allow explicitly granted nested
module graphs. The regenerated native compiler/backend compile, lower and run
the packaged nested-import example without Rust, while deduplicating imports
and excluding a library entrypoint. The revised 560147-byte compiler still
reproduces exactly under the unchanged compiler profile. A combined
frontend/backend entrypoint now exists at `oox-native.oox`. Its current native
source-to-bytecode and bytecode-to-C costs are 76186830 and 66403814 diagnostic
steps under the unchanged 80-million ceiling. Both stages independently pass
uninstrumented admission and reproduce exactly across two native generations.
Guarded JSON name indices removed the earlier 94903214-step lowering failure.
Package build now admits this entrypoint at the host compiler VM's unchanged
50000000-step ceiling; the absolute-path self-hosted regression measures 49762015
steps. Fresh package artifacts pass all 20 native bootstrap verification stages,
including exact combined regeneration and nested source execution. This closes
package/native bootstrap admission, not installed native CLI/provider migration.
Lexical whitespace batching, exact keyword membership, syntax/import prefilters
and local validation state remove the preceding host admission failure.
Buffered constant emission, normalized library-main absence scanning
and bounded native substring skip search reduced the former frontend cost
without raising production limits. The scalar lexer fixture explicitly allows its
two fixed buffers. The original zero-Rust and
production exit criteria remain unchanged.
Per-function frame/argument, execution and memory
budgets must not be silently raised to bypass failures. Full migration and production
acceptance criteria below remain intact.

The compiler entrypoint and its executable bytecode artifact are `.oox`.
Compiled web applications own route registration and route-handler execution.
Rust still owns these responsibilities:

- process startup and command dispatch;
- the bytecode VM and object representation;
- TCP listening, HTTP parsing, response framing, and request concurrency;
- filesystem, environment, clock, random, database, and model host bridges;
- package installation, artifact verification, and release metadata.

The migration must reduce that boundary in dependency order. Rewriting native
code without first defining language-level runtime contracts only moves hidden
behavior and makes the result harder to verify.

## Principles

- Keep the beta runnable after every milestone.
- Replace contracts before implementations: specify the `.oox` interface,
  provide a conformance suite, then move the implementation.
- Preserve security limits during migration. A replacement cannot silently
  relax request budgets, path confinement, deadlines, header rules, or package
  boundaries.
- Require Linux and macOS evidence for every executable/runtime milestone.
- Prefer one supported execution path at a time. A compatibility adapter may
  be temporary, but it needs an owner and removal gate.
- Treat performance and operational behavior as compatibility requirements,
  not post-migration polish.

## Phase 0: Freeze the Bootstrap ABI

**Purpose:** Make the remaining Rust surface measurable and prevent it growing
while the compiler and runtime migrate.

Deliverables:

- A versioned host-ABI manifest naming every native capability exposed to
  `.oox`, its arguments, results, failure modes, limits, and platform support.
- Contract tests that run the same capability cases through source execution
  and compiled bytecode execution.
- Runtime-boundary release metadata generated from the manifest rather than
  free-form documentation.
- A removal owner and target phase for every Rust host entrypoint.

Exit criteria:

- No new Rust-exposed capability is accepted without an ABI entry and tests.
- `release-audit` verifies the ABI manifest fingerprint.
- The remaining native boundary can be listed by a checked command.

Current Phase 0 inventory: [`runtime/host-abi-v1.manifest`](../runtime/host-abi-v1.manifest).
It is fingerprinted into the generated runtime-boundary artifact, and release
audit rejects an altered, missing, or structurally incomplete inventory.
Every declared capability records its arguments, results, failure modes,
resource limits, supported platforms, accountable owner, removal phase, and a
package-confined contract harness. The manifest validator rejects a missing,
unsafe, or nonexistent harness path. Run `./bin/oox host-abi` to inspect the
checked contract.

## Phase 1: Compiler and Deterministic Artifact

**Purpose:** Make `.oox` own the compiler completely before it owns a native
executable.

Deliverables:

- Expand `compiler/ooxc.oox` from its current supported subset to the language
  required by the standard library and server runtime.
- Define a versioned bytecode/module format, including imports, constants,
  debug locations, capability requirements, and deterministic serialization.
- Make the compiler artifact reproduce itself and compile a multi-module site
  without invoking a Rust compiler path.
- Move package source resolution and compilation planning into the compiler
  artifact; keep package extraction as a temporary host adapter only.

Exit criteria:

- A clean Linux and macOS checkout produces byte-identical compiler and sample
  application artifacts from the same inputs.
- The artifact compiles itself plus the standard library and a representative
  web application.
- Compiler diagnostics retain source locations across imported modules.

Current progress: oox-bytecode 1 provides a validated module identity,
deterministic resolved-import metadata, and compiler-derived capability
requirements for compiler-produced artifacts. Deployments can set
`runtime.allowed_capabilities` to a comma-separated allowlist; artifacts that
request anything else fail before execution. String, number, and Boolean
literals emitted through the compiler lowering path are serialized as ordered
module constants and loaded with `load_const`, which the VM validates before
execution. The compiler records each emitted top-level function's resolved
source path and declaration line; the VM includes that location in failures when
`runtime.debug_locations=true`. Instruction-level locations remain open Phase
1 format work. Bytecode execution defaults to a bounded instruction budget;
deployments can set smaller positive `runtime.max_instruction_steps` and
`runtime.max_call_depth` limits for individual execution contexts. The
compiler-artifact harnesses cover a compiled loop and recursion under a
three-step deployment limit and assert the resulting budget diagnostics.
Source and bytecode execution also apply a shared output-capture budget:
`runtime.max_output_bytes` bounds accumulated program output before it is
retained or printed.
The compiler's `TokenBuffer` uses a shared 8 MiB aggregate token budget in
both runtimes, including separators materialized by `join()`.
`compiler-bootstrap-vm-import-debug-location` also proves that a bytecode
failure raised by an imported function reports that imported declaration before
the importing caller frame.

The normal `oox bytecode <source>` command now invokes the persisted compiler
artifact after the initial `oox build` seed. Rust continues to own the bytecode
VM that runs that artifact, but normal bytecode emission no longer needs the
Rust source interpreter. The normal `oox compile <source>` report path uses the
same artifact. `oox verify-compiler-artifact` recompiles the compiler and every
declared package source through that persisted artifact, requiring exact matches
with the build outputs before release proceeds.

Package planning now runs an iterative `.oox` cursor scan for `source`,
`library`, `compiler`, `example`, and `application` directives. It accepts
indented directives, tabs, quoted or unquoted paths, and preserves the first
occurrence of each source in declaration order. Non-source directives do not
enter the compilation plan. The compiler-artifact regression compares source
and compiled planning for a manifest with more than 1,000 lines, including
the `source` form emitted by project creation. Native manifest validation and
package extraction remain migration work.

Build summaries under `build/oox-ir/` now use `oox-artifact-summary 1`: the
source identity followed by the exact bytecode emitted by the persisted `.oox`
compiler. The former isolated Rust compilation used only to generate these
reports has been removed; imported modules therefore share the executable
compiler's resolution path. Native typechecking remains a release validation
gate and the initial compiler seed still uses the bootstrap.
Benchmark typechecking uses the declared import graph, while its `bytecode_us`
column measures persisted `.oox` compiler emission instead of a second isolated
Rust bytecode compiler. Lexing and parsing columns still measure the bootstrap
frontend and must not be presented as fully migrated compiler benchmarks.

The scalar runtime implementation exposed two additional Phase 1 gaps that are
now covered: local reassignment emits a `store_local` instead of being silently
discarded, and argument validation skips balanced nested call/message tokens
before advancing to the next outer parameter. The nested-argument harness
checks a decrementing local loop, nested static calls, and the formatter's
implicit `value` message-parameter syntax.
Function return-type and parameter-type lookup, plus conditional validation,
now scan token cursors iteratively. The larger branch-capable runtime is a
regression input for both source compiler execution and compiler-artifact
execution without increasing their call-depth allowances.

## Phase 2: Objective Oxide Runtime Core

Unicode scalar ordering now lives in `runtime/string-order.oox`. Both JSON object
insertion and parsed-object ordering use it, removing their native `String.compare`
calls. Child `String.compare` also dispatches through this shared algorithm.
Differential coverage includes 132 comparisons across ASCII, NUL, combining
sequences, supplementary characters, maximum scalars, and deterministic varied
Unicode strings, plus operand/arity failures. An executable-compiler fixture
exercises the helper and public operation inside the child interpreter. Native
cursor/codepoint storage remains a dependency; this is not a Rust-free string
backend or completion of compiler-in-child execution.

Child decimal formatting now uses fixed negative powers, preserving the signed
integer minimum while removing repeated power construction. A differential
regression compares 47 values with the previous algorithm, enforces identical
output, and checks at least a threefold parent instruction reduction. The JSON
parser also avoids numeric formatting in whitespace checks. Its host-seeded
comparison retains the bounded 120-second test profile because repeated full-suite
concurrency can still exceed 30 seconds. Production defaults, broader performance
acceptance, and zero-Rust completion remain unchanged or open.

Structural JSON parsing now has a language-owned implementation in
`runtime/json-syntax-parser.oox`. It validates the full JSON grammar with bounded
input scalars, aggregate member/element counts, and container depth, and compacts
text using the existing language-owned string codec. Source/native-bytecode
corpus tests and executable-compiler-produced scalar child execution cover valid
syntax, failures, recovery, and limits. Numeric lexemes, duplicate keys, and
member order are preserved by the syntax layer. `runtime/json-tree-parser.oox`
now materializes child `Json.parse` into typed heap records, sorting decoded keys
and keeping the last duplicate. Parsing commits one root identity only after
validation; nested snapshots stay detached. Existing getters and mutation work,
and root scalars encode and insert into JSON containers. Numeric lexemes remain
exact; integer getters use checked signed-64-bit conversion. Floating-point
canonicalization/native numeric parity (including overflow exponents), total
temporary-memory accounting, and production timing acceptance remain open.
Focused and packaged tests cover allocation rollback, recovery, limits, keys,
snapshots, and compiler-produced child execution. Internal materialization records
have a 65,536-scalar ceiling to stop nested snapshot escaping before root commit.
Expanding the runtime exposed a compiler validation bottleneck: scope discovery
now reads the remaining cursor text only at `fn`/`msg`/`init` declarations, rather
than at every token in three validation passes. A direct regression verifies
scope preservation and non-consuming cursor behavior; validation is not skipped.
Multi-parameter initializer scanning now recognizes the
comma-separated declarations emitted by formatting, exercised by this parser's
three-limit constructor.
Import flattening also omits top-level dependency `main` functions, preserving
only the entry source's `main`. The child runtime validates bounded informational
import records without loading files; its duplicate-function rejection remains
intact. This removes two blockers discovered by parser child execution without
introducing a new filesystem host operation.

**Purpose:** Replace the Rust VM with a runtime implemented in `.oox` and
executed by the compiler-produced artifact model.

Deliverables:

- Specify language-level value layout, dispatch, collections, strings, errors,
  stack traces, modules, task scheduling, and memory/resource ownership.
- Implement the runtime core and standard library in `.oox`.
- Build a differential conformance suite comparing the existing VM and the new
  runtime for supported programs, failures, and resource limits.
- Establish bounded execution controls: instruction/time budgets, recursion,
  allocation, file handles, and cancellation.

The first language-owned interpreter now lives in `runtime/scalar-vm.oox`.
It executes a scalar function bytecode profile with typed values,
constants, stack operations, locals, arithmetic/string calls, captured output,
and a child instruction budget. Its `.oox` program counter now handles labels,
unconditional branches, Bool conditional branches, and compiled `while`/`if`
programs. Duplicate/empty labels and unresolved targets are rejected before
execution; backward jumps remain instruction-budgeted. Unsupported calls and instructions fail
without handing the child module to Rust execution. The runtime artifact still
runs on the bootstrap VM and uses native primitive providers. This starts the
replacement implementation; it does not yet execute the compiler or a site.
The runtime also owns explicit function frames, argument binding, return values,
caller restoration, and a configurable child call-depth ceiling. Its function
and branch state is isolated per invocation, while the instruction budget is
shared across frames. Compiler-produced nested/recursive scalar programs are
compared against the existing VM. Class declarations, scalar field defaults,
identity-bearing object allocation, initialization, field mutation, and selector
dispatch are now handled by the same `.oox` heap/frame implementation. Constructor
results survive nested calls; aliases share mutations while instances remain
isolated. Providers, collections, total allocation accounting, and compiler/site
execution remain open gates.

The runtime now bounds owned object allocations and captured output independently
of instruction/call-depth limits. Defaults are 1024 objects and 65536 Unicode
scalar values of output (including newlines), with configurable positive
ceilings. Checks occur before heap insertion/output append, are shared across
child frames, and reset between executions. Module/field/intermediate-string
byte accounting and a total allocation budget are still required; these bounded
counts do not establish untrusted-program safety.
Operand stacks now have `.oox`-owned value and encoded-character budgets, shared
across active and suspended frames. Checks precede insertion, pops and returns
release accounting, and subsequent executions reset it. Defaults are 1024 values
and 262144 encoded Unicode scalars including separators. A declared driver and
source/artifact tests cover boundaries, suspended stacks, discarded callee
values, failure recovery, Unicode counting, and configuration. Serialized frame
copies and byte-level allocation accounting remain open.
Local tables now replace bindings by key, eliminating retained assignment
history in loops. `.oox`-owned binding/encoded-character budgets are shared
across active and suspended frames and include parameters and implicit `self`.
Checks precede table replacement, smaller replacements reclaim capacity,
returns release callee accounting, and execution resets after failures.
Declared and source/artifact regressions cover those invariants and Unicode
configuration boundaries. Physical serialized copies and total allocation
accounting remain open gates.
Source harness checks now resolve standalone imports through the shared CLI
loader. Declared stack/local driver conformance checks compare source execution
with executable-compiler bytecode, rather than relying only on hand-assembled
engine tests. Nested/diamond imports, library entrypoint filtering, missing
dependencies, cycles, and source-location errors have focused loader tests.
The shared loader remains native, and scalar child-module imports remain open.
The native standalone loader now enforces 128 active levels, 4096 canonical
sources, 4 MiB per source, and 64 MiB total source bytes. Tests cover exact quota
boundaries, long acyclic graphs, canonical aliases, nonregular inputs, and byte
rejection before UTF-8 decoding. The package-boundary collector and `.oox`
compiler traversal are separate; parser allocation and I/O deadline controls
remain incomplete.
Compiler import graph depth/count checks now live in `.oox`: defaults are 128
active levels and 4096 distinct resolved paths, entry included. Exhaustion
preserves the first diagnostic and returns no tokens; the next invocation resets
accounting. A source harness and executable-compiler artifact tests exercise
exact boundaries, duplicate paths, rejected limits, and recovery. This does not
canonicalize filesystem aliases or bound host `File.read` allocations; those
remain separate migration/hardening gates.
The shared `.oox` name-membership helper now iterates a local cursor rather than
recursing over copied suffixes. Source harness coverage checks 4097-record late
matches and misses under an eight-frame ceiling; executable-compiler artifact
tests check the same large-list behavior plus empty/CRLF/exact-match boundaries
and recovery. This removes record-count-dependent call depth without widening
host ABI or runtime limits. Compiler-wide allocation and throughput gates remain.
Child-runtime `stackTrace` diagnostics now retain function identities and calling
instruction offsets in `.oox` frame records. Formatting caps frames at 32 and
names at 128 Unicode scalar values, without changing child errors/output.
Source/native-bytecode/executable-compiler checks cover failure/recovery,
caller restoration, truncation, and instruction-budget offsets. Source mapping
and replacement of frame-record JSON/string host primitives remain open.
The scalar loader now parses and validates function-level `debug` records in
`.oox`, retaining at most 1024 records, 4096 payload characters per record, and
65536 payload characters per execution.
Trace formatting adds bounded declaration paths/lines, resets mappings between
runs, and rejects duplicate/invalid metadata before invocation. Exact-boundary
source/native-bytecode tests and executable-compiler mapping checks pass as
required verification gates. Instruction-level location emission and replacement
of the internal location-record JSON/string primitives remain open.
Call argument-boundary logic now lives in iterative `.oox` scans: nested message
brackets are balanced for arity and nested parentheses/brackets are skipped when
finding an outer argument separator. Source/executable-compiler conformance and
invalid-second-argument diagnostics supplement direct artifact tests with 300
nested brackets. Complete expression parsing and receiver-specific typing remain
compiler migration gates.
The compiler now consumes complete dotted chains when counting call arguments,
and fully advances `self` field arguments after lowering. A declared package
fixture compares local/self Number/String chains on source, native-bytecode,
executable-compiler, and scalar paths, with a direct 300-segment artifact scanner
check. Receiver-specific field/type validation remains open.

Token buffers are the first language-owned compiler collection. Their allocation,
encoded token storage, shared alias/cursor mutation, rewind, count, exhaustion,
and join/text operations now live in `.oox`; child messages are not delegated to
the native buffer provider. Separate positive allocation/content ceilings bound
buffers and include join separators even for empty tokens. Compiler-produced
buffer programs are compared against native and source/compiled runtime paths.
Source/token cursors now also have `.oox`-owned contents, shared positions,
lookahead, EOF behavior, remaining-token joins, and balanced call extraction.
Unicode scalar traversal and CRLF line normalization are compared against the
existing VM, with independent allocation/input ceilings. String first-character,
suffix, first-line, emptiness, and prefix operations now have `.oox` dispatch and
traversal logic, differentially checked for Unicode, NUL, CRLF, empty inputs, and
argument failures. They still use host cursor/buffer utilities; replacing those
lower-level providers remains necessary for an actually Rust-free backend.
Digit/identifier classification and nonempty all-whitespace checks are now
implemented in `.oox` as well. ASCII and the full native Unicode whitespace
set are compared across native/source/compiled paths, including neighboring
non-whitespace scalars and multicharacter rejection.
Signed decimal parse/format algorithms now live in `.oox`, including exact
64-bit overflow rejection and minimum-integer formatting. Native arithmetic and
typed-record serialization remain underneath them; these are not yet a complete
Rust-free numeric backend. Differential cases cover extrema, decimal powers,
leading zeros, invalid syntax, type/arity errors, and failure recovery.
That runtime code exposed premature closing-bracket consumption in nested
message arguments. The compiler now scans to the matching closing bracket
iteratively, retaining multipart selector tails; the nested-argument harness
checks three levels of messages and a subsequent selector argument.
Call-tail scanning now uses a local token cursor and balanced-parenthesis depth
instead of shared compiler scratch fields. Missing opening parentheses and
unterminated calls/messages return a first-error diagnostic at EOF rather than
looping on an empty token stream. Source execution and direct calls through the
emitted compiler artifact cover nested suffix preservation, 300 delimiter
levels, sticky first errors, and diagnostic reset on a subsequent valid compile.
The source driver is `compiler/bootstrap-delimiter-scan.oox`; the artifact test
invokes the emitted helpers directly rather than recompiling an imported full
compiler driver beyond the existing compilation budget.
JSON arrays now have `.oox`-owned construction, typed append dispatch, compact
framing, nested snapshots, and per-value item/content/depth limits. Native JSON
utilities still escape strings and serialize internal records. JSON aliases and
mutable parameters now share updates consistently in source, bootstrap bytecode,
and `.oox` array execution. Object-field array sends share that identity as well.
The bootstrap VM stages mutation to preserve snapshot insertion and avoid
self-insertion borrow conflicts. The `.oox` array heap has an independent
allocation ceiling and resets identities after success/failure. Native object
and parsed-value alias tests plus the four-path array fixture verify these
contracts. JSON object construction, sorted typed fields, replacement, mixed
array/object snapshots, and typed getters now also live in `.oox`. Detached
object getters consume the shared JSON allocation budget; replacement recomputes
per-value size/depth before commit. Text ordering now uses the shared `.oox`
`compareUnicodeStrings` algorithm, while field storage/framing and mutation remain
language-owned. JSON string quoting/decoding now also live in the dedicated
`runtime/json-string-codec.oox` codec: control/Unicode escapes, surrogate pairs,
exact literal/output limits, streaming cursor consumption, and first-error
recovery. Arrays/objects use its quoting path atomically. Unicode scalar-number
conversion remains an explicit native primitive alongside internal metadata
serialization. General JSON syntax and typed materialization now run in `.oox`,
but numeric backend parity and additional primitive calls remain necessary before the compiler can execute
entirely inside this interpreter.

The native source interpreter now uses shared ordinary-object field handles,
removing stale receiver write-back after nested calls. Aliases, function
arguments, stored fields, and delegate callbacks retain mutations; local `self`
rebinding does not replace the caller's receiver. The object-state fixture is
checked across source execution, native bytecode, the executable compiler, and
the language-owned interpreter. Local `self` rebinding now uses the executable
compiler's local-assignment lowering, with a declared example covering method
and initializer rebinding and identifier/message/constructor/function RHS forms
across all four execution paths. Direct/chained non-`self` reads now lower through
the field opcodes in local/return/condition/call/constructor/message contexts,
with a declared four-path regression. Direct/chained writes now lower through
`store_field`, including constructor/function/message RHS values and nested
`self` targets. A second declared four-path regression verifies alias visibility
and RHS-before-target evaluation when a parent field is replaced. Source target
resolution was extended to match the existing bytecode object semantics.
Bare zero-argument constructor resolution now extends to source and native seed
execution, with explicit `construct` lowering rather than new VM opcodes.
The executable compiler keeps a per-frame bound-name ledger for local and
parameter precedence. A declared regression covers defaults, empty initializers,
returned instances, and borrowed class-named parameters; native arity failures
have focused tests. Broader lexical-scope validation remains open.
Selector lookup now gives exact matches priority over a colon-boundary fallback
instead of accepting arbitrary textual prefixes. A declared regression covers
`next`/`next:` overloads, prefix-sharing selectors, and native cursor/buffer calls
across four paths. Native source dispatch matches argument presence, and delegate
delivery rejects missing/extra values. Receiver-scoped message typing in the
executable compiler remains open; global declaration records are not sufficient
for a complete static contract.
Missing-field diagnostics still rely on runtime lookup for non-`self` targets,
not complete compiler field typing.
Native ownership checks now distinguish copied scalars from borrowed owning
fields, retaining owning-value escape restrictions. Identity equality and nonrecursive debug
formatting tolerate cyclic fields, but cycle collection and total allocation
accounting remain open. This bootstrap correction does not remove Rust or
establish deployment readiness.

The longer cursor program exposed another compiler bootstrap recursion bound:
returned-expression validation recursed once per body token. That scan and its
function-name traversal now use cursors iteratively, retaining nested-block
boundaries and return-type diagnostics without increasing call-depth limits.
The long nested-return harness asserts a mismatch after more than 256 tokens.
See [the scalar runtime contract](scalar-runtime.md) for its current limits,
differential tests, and required next gates.

Object-runtime compilation also exposed compiler contract gaps now covered by
regressions: local type inference in static-call/conditional validation is
bounded to the current function, initializer, or method rather than finding a
same-named binding elsewhere in the module. Multipart method declarations accept
formatter-produced shorthand labels, and returned constructors can consume
`self` fields as arguments. These changes keep the expanding runtime compilable
through the executable `.oox` compiler without delegating emission to Rust.

Initial conformance coverage lives in
`harnesses/runtime-conformance-core.ooxh` and
`harnesses/runtime-conformance-control-flow.ooxh`. They execute initialized
classes, message dispatch, scalar arithmetic, functions, strings, and
conditionals through both the source runtime and compiler-produced bytecode
VM, then compare captured outputs directly. This is an early comparison slice,
not evidence that the Rust VM can yet be removed. The paired
`harnesses/runtime-conformance-missing-tool.ooxh` also asserts an identical
failure for unavailable tool lookups. The
`harnesses/runtime-conformance-host-capabilities.ooxh` slice compares the same
filesystem, configuration, clock/identifier, and SQLite capability case across
source and bytecode execution. The
`harnesses/runtime-conformance-jobs.ooxh` case compares a generic `Job<String>`
callback lifecycle across both paths. The
`harnesses/runtime-conformance-durable-jobs.ooxh` case adds static job-registry
status, result, and cancellation behavior.

Both runtime paths now honor `runtime.max_call_depth` and
`runtime.max_instruction_steps`, plus a `runtime.max_execution_ms` wall-clock
deadline. The source evaluator accounts for statements and expressions while
bytecode accounts for VM instructions; both expose deterministic configured-limit
diagnostics. Compiler invocation has its own bounded five-minute execution
budget, rather than inheriting the target package's deadline. This establishes
a shared resource control surface, but does not yet prove
operation-for-instruction parity. The
paired `runtime-conformance-call-depth` and
`runtime-conformance-instruction-budget` harnesses require both paths to reject
the same recursive and unbounded-loop programs under a shared configured limit.
`runtime-conformance-deadline` adds the same paired proof for the wall-clock
budget. Each retains route-specific diagnostics.

The compiled `examples/model-jobs.oox` artifact also has a deterministic
bytecode-VM regression with a local mock Ollama registry. It verifies declared
text and embedding dependency readiness before `completeJob:` and `embedJob:`
create their respective persisted pending jobs. The bytecode VM admits them
through the durable worker queue and performs model execution off the calling
path; static and instance job reads refresh from the registry, and `Job.await`
observes the native-compatible complete, failed, or canceled terminal state and
structured result. This covers durable background execution and cancellation,
plus bounded retry of transient model-provider failures. Broader provider
fault-parity policy remains open.

Exit criteria:

- The `.oox` runtime executes the compiler, core harnesses, and representative
  site bytecode without the Rust VM.
- Differential tests pass before the Rust implementation is removed for each
  capability.
- Resource-limit failures are deterministic and diagnostic-rich.

## Phase 3: Server Runtime and Portable I/O

**Purpose:** Move web-server policy and request handling into `.oox`; narrow
native code to portable OS I/O primitives.

The native `Tcp` provider now connects the actual request/body/Host policies to
real TCP bytes in `runtime/native-http-transport-driver.oox`, through the installed
Rust-free compiler and a narrow POSIX adapter. Explicit listener grants,
accept/read/write deadlines, partial-send failure, stale/closed handle rejection
and cleanup have native wire checks. The adapter contains no HTTP policy.
Production listener integration, long-lived request budgets, typed recoverable
transport errors, body storage, general responses, routing/security policy,
scheduling and cross-platform/physical-resource acceptance remain open.

The first standalone framing policy is `runtime/http-body-framing.oox`: bounded
header-field admission, ASCII token/name validation, UTF-8 byte accounting,
duplicate content-length policy, transfer-encoding rejection, and overflow-safe
body limits. It is checked in source and compiler-produced bytecode, but is not
connected to the native listener. Raw-byte listener integration, response framing, scheduling,
and cross-platform server verification remain open. See
`docs/http-body-framing.md` for the precise contract and intentional stricter
decimal grammar.

`runtime/http-request-framing.oox` now layers incremental octet admission,
strict CRLF transitions, request-line validation, duplicate-preserving field
retention, exact head/line limits, and body/EOF completeness on that policy.
It now requires exactly one Host field and validates bounded URI-host syntax
in `.oox`, with IPv6, IPvFuture, registered-name, port, and rejection regressions.
Tests cover chunk boundaries and binary bodies; listener integration, target and
authority routing semantics, non-ASCII header compatibility, deadlines, and platform parity remain
open. See `docs/http-request-framing.md` for the bounded prototype contract.

Generic programs now use the same `.oox` bytecode compiler validation/emission
path as non-generic programs. A generic return annotation no longer bypasses
argument/arity validation or turns code-generation diagnostics into malformed
bytecode. Negative fixtures and the executable compiler-artifact regression cover
these failures alongside valid generic imports. This is not full generic
typechecking or completion of the self-compilation/native-provider gates.

Bootstrap lookup work now retains append-only exact selector results while
selectively invalidating affected misses/prefix matches, indexes four-token local initializer prefixes
per declaration, and avoids duplicate static-call checks in the bytecode condition pass.
Standalone semantic condition validation keeps its own call checks, and named
condition calls retain the eight-argument ceiling. Focused
compiled-VM tests compare inference/diagnostics with the original scans and bound
repeated lookup work. Package and release compiler self-reproduction still exceed
the unchanged 50,000,000-instruction limit. Transient hits are checked before the
growing exact cache. Current-class field metadata now has a first-match index
and a four-entry class-scoped positive validation cache. Compiled-VM regressions
cover duplicate precedence, repeated classes, eviction, missing fields, and
module reset, and compare instruction counts against the original scans.
The direct executable self-rebuild still exceeds the unchanged instruction
limit during class-body emission. Class-message traversal now skips initializer
and method bodies on its existing cursor rather than reconstructing cursors from
token tails; nested bodies, truncated blocks, constant pools, and trailing
declarations have a compiled-VM regression. The block scan itself remains, and
self-reproduction still exceeds the budget. Block scanning and emission remain
targets. Statement collectors now check exhaustion directly and keep block
depth in local state; a compiled-VM regression preserves token boundaries and
scope restoration and bounds a 2,000-token scan below 52,000 instructions
(50,128 measured versus 58,147 before). Continuous self-rebuild still exceeds
50,000,000 instructions. An unchecked exact-arity JSON index was rejected
because missing-key reads throw; replacing it requires a miss-safe language-owned
lookup, not a new Rust-only provider. The exact cache now uses guarded JSON
buckets with full selector matching: compiler-style names are grouped after
the `bytecode` prefix, and other names use a separate first-character namespace.
A regression preserves collisions, zero arity, misses, and reset, and bounds
an isolated warm lookup below 500 instructions (136 measured versus 4,804 in
the flat cache). This is not a constant-time map; collisions remain linear.
Continuous compiler self-reproduction still exceeds the unchanged budget.
Branch/loop emission now reuses the emitted body's trailing tokens instead of
rescanning its block. A compiled-VM regression covers nested execution, empty
and truncated tails, scope boundaries, and module reset, and bounds a
200-statement branch below 95,000 instructions (90,837 measured versus 110,479
before). Class boundary scans remain. Continuous compiler self-rebuild still
exceeds 50,000,000 instructions; this is not executable-bootstrap acceptance or
native-provider removal.
No native provider has been removed by these optimizations.

The local-model application now imports `examples/operational-routes.oox` and
explicitly registers `/health` and `/jobs/summary`. These `.oox` handlers own
the JSON response and route policy in both execution modes. Health reports
`status` and `service`; it does not depend on the source server's automatic
route-count response. The existing `Job.summary()` provider is available to
compiler-produced bytecode, with zero-argument compiler validation. A persisted
five-state job regression compares source and bytecode response bodies, status,
and content type. This closes one operational-route gap; remaining server
fallbacks, streaming, metrics, and scheduling still require migration and
cross-platform verification.

Local macOS verification on 2026-10-01: the configured six-request load profile
passed in source and compiled modes, with three 200 responses from each route.
The source check ran after the listener had exceeded the 30-second execution
deadline. Separate evidence is retained under `build/load/` as
`objective-oxide-0.1.0-beta.1.source.load.csv` and
`objective-oxide-0.1.0-beta.1.compiled.load.csv`. These short diagnostic checks
do not establish full server, concurrency, or Linux parity.

Deliverables:

- Define `.oox` interfaces for listeners, streams, request parsing, responses,
  deadlines, cancellation, and structured logging.
- Implement HTTP/1.1 parsing and response framing in Objective Oxide with the
  existing body/header/deadline/rate-limit security properties preserved.
- Implement a bounded event loop/task scheduler and connection lifecycle
  accounting in `.oox`.
- Move `Response.file`, media confinement, cookie policy, route matching, and
  static serving entirely into the language runtime.

Exit criteria:

- A compiled `.oox` site handles the standard server, security, and load suites
  through the new runtime on Linux and macOS.
- Fuzz/property tests cover malformed HTTP framing and route/path boundaries.
- Operational metrics demonstrate stable resource ceilings under the configured
  load profile.

## Phase 4: Capability Providers

**Purpose:** Convert host bridges into explicitly permissioned providers that
can be implemented natively or remotely without defining application behavior.

Deliverables:

- Provider contracts for filesystem, environment/secrets, clock, randomness,
  SQLite/PostgreSQL, TLS, process signals, model execution, and cluster
  transport.
- Package-declared capabilities with least-privilege defaults and audit output.
- Provider conformance tests and fault-injection suites for timeouts,
  unavailable dependencies, permission denial, and partial writes.
- A portable provider set for macOS and Linux, plus deployment guidance for
  TLS, databases, secrets, and backups.

Exit criteria:

- A site declares every privileged capability it uses.
- The application/runtime has no direct dependency on Rust-specific types or
  command behavior.
- Provider test results are recorded in release evidence on both platforms.

## Phase 5: Self-Contained Executable and Packaging

The native compiler image exporter and relocated-image smoke verifier are now
implemented in `scripts/native-bootstrap-verify.mjs --export`,
`scripts/native-compiler-image.mjs`, and `scripts/native-compiler-image-smoke.mjs`.
They cover compiler-only export, integrity verification and isolated execution,
not replacement of the installed package/server/AI CLI. See the standalone image
instructions in `docs/native-c-backend.md`. Existing destinations are never
overwritten; image manifests are unsigned integrity records, not release
authenticity evidence. The broader bundle lifecycle gates below remain open.

Version-2 images add a compiler-only `bin/oox` command interface for bytecode,
compile-to-C, lowering, build and run. Compiler behavior stays in the `.oox`
entrypoint; POSIX shell translates explicit grants and orchestrates the host C
linker/child lifecycle, with no Rust fallback. The shell is a temporary
release-engineering boundary, removed when language-owned process/filesystem
providers and the full native CLI lifecycle are verified. Normal package/server/
AI command migration and cross-platform/physical/staging acceptance remain open.

Native `run` now has an explicit `--` compiler/application option boundary.
Configuration, read-only file snapshots and resource profiles are independently
granted to each execution; compiler imports do not become application files,
and application grants cannot satisfy imports. The existing native runtime owns
application-grant validation before language entry. This makes configured native
applications runnable through the compiler-only command, not a replacement for
server/AI/package orchestration or the remaining platform providers.

**Purpose:** Remove the Rust launcher and package tooling from the product
execution path.

Deliverables:

- Define a signed, versioned Objective Oxide application bundle containing the
  compiler/runtime artifact, modules, declared assets, configuration schema,
  and capability manifest.
- Implement bundle build, install, verify, upgrade, rollback, and offline
  verification in Objective Oxide.
- Provide platform launch adapters that only start the bundle and connect its
  declared providers; they may not parse `.oox`, interpret bytecode, or decide
  application behavior.
- Produce reproducible Linux and macOS release artifacts and SBOM/provenance
  records.

Exit criteria:

- A fresh supported host installs and runs a bundle without Rust tooling,
  Cargo, or the bootstrap engine in its execution path.
- Tampering with code, assets, launcher metadata, or capability manifest fails
  verification.
- Upgrade and rollback are proven in isolated staging.

## Phase 6: Native Bootstrap Elimination

**Purpose:** Remove the last native runtime dependency or formally reduce it to
an OS loader with no language semantics.

Deliverables:

- Delete the Rust VM, compiler launcher, HTTP implementation, and package
  execution logic after each has a passing replacement.
- Retain only audited platform adapters where the operating system requires a
  native ABI. Their contract is limited to process launch and provider binding.
- Publish a runtime-boundary report showing no Rust code executes compiler,
  language, package, or server semantics.

Exit criteria:

- The complete compiler-to-server path runs without a Rust binary or Rust
  library loaded for language execution.
- Linux and macOS clean-host verification, security audit, package audit, and
  staging evidence all pass.
- The release notes and architecture documentation can truthfully state the
  remaining native boundary, if any.

## Work Sequencing

The immediate sequence is intentionally narrow:

1. Complete Phase 0 by creating the checked host-ABI inventory and release
   audit input.
2. Continue Phase 1 compiler coverage only for runtime and standard-library
   features needed by real sites; avoid speculative language breadth.
3. Build Phase 2 runtime conformance cases alongside every new compiler
   feature, so Rust behavior is not re-created from memory later.
4. Start Phase 3 only after the runtime can run multi-module compiler output.
5. Introduce Phase 4 providers one capability at a time, beginning with files,
   environment, clock, randomness, and database access.
6. Treat Phases 5 and 6 as release-engineering projects with clean-host and
   staging evidence, not a final refactor.

## Progress Reporting

The full compiler-source self-compilation probe now exists and requires
byte-identical output. It exposed per-character JSON expansion in child source
cursors; compact language-owned handle storage now passes a compiler-sized
source regression without raising cursor limits or adding a native operation.
Bounded exact-value size caching avoids repeated accounting scans for large
stack/local values. The diagnostic probe still exceeds its explicit parent
instruction profile and is not part of the passing release suite. Compiler
self-reproduction in the child remains unproven, not complete.

The child loader now has independent module-input and aggregate retained-table
admission ceilings, with exact-boundary and recovery coverage. This bounds the
language-owned program representation without claiming total temporary-memory
protection or replacement of native cursor/string storage. Production resource
acceptance remains required before the zero-Rust exit criteria can close.

The actual compiler can now execute inside `ScalarVm` and emit an imported
class/constructor program from explicitly granted sources; `ScalarVm` also
executes the output. The packaged `runtime-compiler-child` harness compares
source and executable-compiler-produced parent execution under an explicit
bounded test profile. Fresh-artifact engine coverage avoids depending on a
prior release build. Bounded function-record caching and cursor-indexed constant
access support this workload without raising its test instruction budget.
Complete self-reproduction in the child, all compiler modes, production resource
acceptance, native storage replacement, and the Rust-free backend remain open.

The first child file provider is a language-owned read-only source snapshot.
`File.read` and `File.exists` see only explicit embedding grants; unsafe paths
and absent grants never reach host filesystem APIs. The snapshot has file,
encoded-character, and path ceilings, with transactional replacement and
pre-execution profile validation. Compiler-produced file-call fixtures and an
installed packaged isolation driver verify this boundary. Real-file acquisition,
other I/O operations, portable provider binding, and native storage removal
remain required; a source snapshot does not establish a Rust-free compiler.

Scoped child configuration now executes through `StringSettings` in `.oox`,
with explicit embedding seeds, transactional bounded writes, and per-execution
reset. It does not inherit native host settings. Compiler-produced configuration
programs and the packaged isolation/recovery driver are verification gates.
Nested message arguments on field receivers are lowered without dropping their
instructions. Native storage, file providers, and full compiler-in-child
execution are still required before removing the Rust runtime.

Report migration progress by completed exit criteria, not a percentage. Each
change should name the boundary it shrinks, the behavior it preserves, the
tests that prove it, and any remaining native dependency. Beta release notes
should say that the compiler/runtime migration is active and identify the
current bootstrap boundary.

The compiler's initializer collector now scans each class once, using a local
cursor and emitted body tails. The initializer emitter no longer recursively
collects declarations that its caller will collect again. Focused compiled-VM
coverage checks exactly-once emission, metadata, class boundaries, and truncated
input; the 200-method scanner fixture drops from 94,319 to about 43,325
instructions. This is compiler work reduction, not native provider removal.
The executable self-rebuild remains over its unchanged 50-million-instruction
limit, so the first self-bootstrap exit criterion remains open.

Call-arity and nested-argument scanners use direct cursor-exhaustion checks,
removing a language wrapper invocation per scanned token. Compiled-VM
regressions bound 2,000-level message/function argument scanning at 120,000 /
130,000 instructions (measured 118,181 / 128,231, previously 130,192 / 140,242).
Counts, member chains, truncation, and starting-count saturation are covered.
Executable self-bootstrap still exceeds 50 million instructions during nested
static-call emission. No native dependency was removed, and the executable
self-reproduction gate remains open.

Fused call-argument emission removes the second arity pass for supported forms,
while preserving a scanner fallback for unsupported raw forms. Parent counts
are local across nested emission. Declaration collectors reuse emitted method
tails and the consumed class cursor. Compiled-VM regression ceilings are 47,000
instructions for 20 nested static calls and 35,000 for the two-class/40-method
fixture, with bytecode and execution parity checks. The direct executable
bootstrap command now completes within the unchanged host VM budget. Exact
persisted compiler/package reproduction is a stronger separate check; this
does not establish language-owned ScalarVm self-reproduction or remove any
Rust runtime provider.

The stronger compiler artifact verifier now passes exact self-reproduction
and package artifact reproduction. The complete package test and release
commands pass; installed verification runs from an isolated directory, and a
fresh six-request compiled HTTP smoke and release audit pass. These establish
an executable, reproducible language-owned compiler on the native host VM.
They do not establish a Rust-free runtime. The strict language-owned ScalarVm
self probe still fails at 500 million parent instructions in buffer-record
replacement (`replaceRecord:records:value:`); reducing that runtime overhead
without widening limits is the next evidence-backed migration gate.

Buffer-record replacement now uses mutable language-owned linked entries,
following source-cursor storage, instead of rebuilding the complete serialized
heap. Aliases, execution reset, missing/empty records, and unchanged content
and allocation budgets have focused and packaged source/compiled coverage.
The newest-entry update in a 64-buffer fixture drops from 2,083 to 54
instructions (regression ceiling 80). Older-entry lookup, per-record encoding,
native object storage, and total temporary-memory acceptance remain open;
this does not remove a Rust provider or establish child self-reproduction.

The fresh buffer-entry release passes all 251 harness checks, exact compiler
and package reproduction, and isolated installation verification; 83 sources
typecheck and 64 CLI tests pass. The 343-test full engine run passes, with both
buffer tests rerun after the final empty-record compatibility adjustment.
The unchanged strict child-self probe still fails at 500 million parent
instructions, now sampled in `tail:` / `not:` during instruction dispatch.
That location does not prove any phase completed. Dispatcher parsing and
remaining encoded-record costs need evidence-backed optimization, while native
storage/backend removal and production acceptance remain required.

Known opcode operand extraction now uses fixed-width skips after exact prefix
validation, without changing generic parsing or resource budgets. All 14
affected prefixes have differential empty/whitespace/quoted/newline/Unicode
operand coverage. The 100-jump dispatch fixture falls from 18,700 to 8,700
host-VM instructions (ceiling 9,500). This is interpreter overhead reduction,
not removal of a native provider or proof of language-owned self-reproduction.

The strict probe still exhausts its unchanged 500-million parent-instruction
budget in `bufferStorage:` during a buffer-record save. Older-buffer traversal
remains linear. This sampled location does not establish a completed phase;
language-owned self-reproduction remains an open migration gate.

The opcode-prefix release passes 251 package checks, exact compiler/package
reproduction, and isolated install verification. All 344 engine tests, 64 CLI
tests, and 83-source typechecking pass. Compiled HTTP smoke reports six requests
and zero failures; release audit passes. The strict child-self probe above is
still a failing gate, not part of those passing beta release claims.

Buffer identity lookup now uses a language-owned skew-binary forest instead of
linear traversal. Sequential allocation performs at most one tree merge and
lookup traverses logarithmically many nodes; mutable records still preserve
aliases and the newest entry has a direct path. Exhaustive lookup at tested
merge boundaries through 1,024 allocations measures at most 470 host-VM
instructions (regression ceiling 600). Missing identities, signed endpoints,
record updates, reset, and source/compiled parity have focused coverage. No
native provider or instruction/resource budget changed; total temporary-memory
and full self-reproduction acceptance still require separate evidence.

With indexed lookup the unchanged strict probe returns a child buffer-allocation
error in `OxCompiler::msg::lexCursor:buffer:` pc 54 after 384,740 child steps,
rather than stopping at the parent instruction limit. The lexer allocates a
scratch TokenBuffer per identifier/number/string. Removing that allocation
pattern without widening the 1,024-buffer ceiling is the next concrete gate;
this result does not prove self-reproduction or native-provider removal.

The fresh indexed-buffer release passes all 253 package checks, exact compiler
and package reproduction, and isolated install verification. All 346 engine
tests, 64 CLI tests, and 84-source typechecking pass. Compiled HTTP smoke
reports six requests and zero failures; release audit passes. The strict
compiler probe remains failing at the unchanged buffer-allocation ceiling.

Cursor lexer scratch values now use local strings instead of allocating one
TokenBuffer per identifier/number/string. The executable compiler adds a
`lex-value` entrypoint returning raw tokens from `compiler.input`. A focused
child test and packaged compiler-artifact harness verify 1,050 mixed tokens
using exactly one buffer, with token/error boundaries and repeat-execution
recovery covered. Runtime/resource budgets and native providers are unchanged.

The full strict probe still fails at 500 million parent instructions, sampled
in `measure:ceiling:` while charging a stored local value. That is not proof
that lexing or another compiler phase completed; full language-owned
self-reproduction, encoded-value/resource acceptance, and native-provider
removal remain required.

The lexer-scratch release passes all 255 package checks, exact compiler/package
reproduction, and isolated installation verification. All 348 engine tests,
64 CLI tests, and 85-source typechecking pass. Compiled HTTP smoke reports six
requests and zero failures; release audit passes. The full strict compiler
probe remains a failing migration gate; no Rust provider was removed.

ScalarVm locals now use mutable `.oox` entries and linked suspended scopes,
avoiding whole-table replacement and caller-local serialization. Checked size
metadata passes from stack to locals, from locals to stack, and into function
parameters. A per-scope most-recent-entry cache accelerates hot-name access;
other names still require linear lookup. Logical accounting, rejection
precedence, caller isolation, and fresh-execution behavior have focused tests
and a packaged source/compiled harness. A cold-cache 64-binding fixture reduces
a 5,000-character replacement from 246,110 to 1,689 native VM instructions;
loading it takes 1,569, with both guarded below 2,200. Native object storage,
peak-memory acceptance, and production timing are not replaced by these counts.

The strict self probe still exceeds the unchanged 500-million parent ceiling,
now sampled in `instructionAfterTen:` during opcode-prefix decoding. The sampled
location is not proof of a completed compiler phase. Full language-owned
self-reproduction and actual Rust removal remain required.

The local-entry release passes all 257 package checks, exact compiler/package
reproduction, benchmarks, and isolated installation verification. All 351
engine tests, 64 CLI tests, and 87-source typechecking pass. Compiled HTTP smoke
reports six requests and zero failures with model hydration skipped; release
audit, formatting, and diff checks pass. This completes the bounded local-store
milestone, not the full compiler self-reproduction or zero-Rust gates.

Caller frames now use typed linked `.oox` records rather than JSON strings.
Suspension and return retain the original code cursor, preserve checked stack
metadata and local counters, and restore caller labels, PC, and return overrides.
Stack traces walk the bounded frame chain without JSON parsing. Missing-frame
rejection is checked before accounting release; repeat execution resets the
chain. A per-execution pool reuses returned frames after clearing their payloads;
100 sequential calls allocate no additional frame objects after warm-up. Error
reset clears abandoned payloads. Native process-lifetime identity reclamation
remains open. The source/compiled fixture and engine pointer-identity test cover this
boundary alongside existing nested/deep-call regressions. This removes frame
serialization and cursor rebuilding, but native object/string storage, full
compiler self-reproduction, and actual Rust removal remain required.

The final pooled-frame strict probe still hits the unchanged 500-million parent
instruction ceiling, sampled in `measure:ceiling:` through `call:` and `push:`. That sampled
location is not proof of a completed compiler phase, and no resource ceiling
was raised to make the migration probe pass.

The final typed pooled-frame release passes all 259 package checks, exact
compiler/package reproduction, benchmarks, and isolated installation
verification. All 352 engine tests, 64 CLI tests, and 89-source typechecking
pass. Compiled HTTP smoke reports six requests and zero failures with model
hydration skipped; release audit, formatting, and diff checks pass. Native
object/string storage and process-lifetime reclamation, full language-owned
compiler self-reproduction, and the remaining zero-Rust exit gates remain open.

Canonical child string concatenation now transfers validated encoded sizes
rather than rescanning the result. Both operands must match canonical string
records; valid alternative JSON spelling falls back to generic measurement.
The exact charge is the sum of operand charges minus the 29-character empty
record/separator overhead. Unicode/escape differential tests, exact and
one-short budget checks, malformed metadata, fallback in both operand
positions, and a packaged source/compiled recovery harness cover the contract.
A cold-cache 10,000-character output fixture drops from 241,285 to 584 host-VM
instructions, guarded below 1,000. This narrows an interpreter cost; canonical
encoding/comparison, native string/object storage, full self-reproduction, and
the actual Rust removal gates remain open.

The fresh canonical-concat strict probe still exceeds the unchanged
500-million parent instruction ceiling, sampled in `push:` through `finish:`.
The sampled stack is not proof of a completed compiler phase; return-value
admission and other generic measurement costs remain alongside the full
self-reproduction and Rust removal gates.

The canonical-concat release passes all 261 package checks, exact compiler/
package-bytecode reproduction, benchmarks, and isolated installation
verification. All 354 engine tests, 64 CLI tests, and 90-source typechecking
pass. Compiled HTTP smoke reports six requests and zero failures with model
hydration skipped; release audit, formatting, and diff checks pass. The strict
compiler-in-ScalarVm probe remains failing, and no Rust provider was removed.

Bytecode returns now transfer checked encoded charges through caller restoration,
including known Unit/fall-through charges. Constructor overrides and generic
direct finishes retain measured admission, preserving the override's independent
size and nested caller override state. Failed pops stop before frame release so
the faulting callee trace survives. Source/compiled recovery and engine boundary
tests cover Unicode, noncanonical spelling, exact/one-short limits, leftover
reclamation, and malformed/signed-minimum metadata. A cold-cache
10,000-character Unicode return drops from 241,295 to 546 host-VM instructions,
guarded below 1,000. Native storage, remaining generic measurement, full
language-owned self-reproduction, and actual Rust removal remain open.

The fresh checked-return strict probe still fails at the unchanged
500-million parent instruction ceiling, sampled through `instruction:` and
`labelIndex:` in `not:`. The sample does not prove a completed compiler phase;
full language-owned self-reproduction and the remaining migration gates stay open.

The checked-return release passes all 263 package checks, exact compiler/
package-bytecode reproduction, benchmarks, and isolated installation
verification. All 356 engine tests, 64 CLI tests, and 91-source typechecking
pass. Compiled HTTP smoke reports six requests and zero failures with model
hydration skipped; release audit, formatting, and diff checks pass. The full
compiler-in-ScalarVm probe remains failing, and no Rust provider was removed.
