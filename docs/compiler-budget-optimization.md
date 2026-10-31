# Compiler Budget Optimization

## Rejected multi-class field-position cache

The bounded candidate retained up to 128 class-boundary token positions across
alternating field queries for an exact source snapshot. It preserved first-class
precedence, lazily parsed only the requested field, and fell back at capacity.
Its 2,112 alternating-query/source-reuse comparisons passed, together with all
15 field tests and 271 active compiler tests (23 ignored). Compiler/backend
bytecode and C reproduced exactly; executable bootstrap passed 112 checks plus
eight retained executions.

The focused fixture improved from 43,364,098 to 15,217,324 VM instructions, but
the actual native compiler-body workload regressed from 116,285,505 to
116,666,194 instructions, adding 380,689. Entry acceptance stayed 134/142 with
eight budget failures. The candidate is rejected. The qualified compiler source
and both native seeds are restored exactly; candidate source, tests, bootstrap
and native measurement remain in `build/verification/compiler-class-positions/`.
Do not reuse the fixture savings as evidence for accepting this cache. Further
work should target repeated validation passes rather than this class-boundary
memo. No package/release qualification is claimed for the rejected candidate.

## Rejected bounded scope-metadata memo

Source and comparison evidence are saved under
`build/verification/rejected-scope-memo/`. The candidate introduced an explicit
source session shared by linked-token and message-return validation. It stored
scope text, initializer names, serialized initializer objects and consumed token
counts in a flat table, with 512-entry, 2-MiB total, 64-KiB scope and 16-KiB raw
initializer eligibility bounds. Misses and ineligible records used the original
scanner; restored initializers were detached and type-inference tables reset.

Ten scope tests pass, including 26 linked/message diagnostic comparisons,
source replacement, poisoned active metadata and per-record size fallbacks.
Both generated seeds reproduce bytecode and C exactly. The full native workload
regresses from 153,870,284 to 155,236,111 steps despite reducing scope-capture
attribution from 7,296,839 to 2,933,613. All 142 candidate probes retain the same
134 passes and eight budget failures. The candidate is removed and qualified
source/seeds restored exactly. Further work should reduce repeated validation
passes rather than retain this cache from its isolated capture savings.

## Deferred bounded flow projection

The prototype and differential tests are saved in
`build/verification/deferred-flow-projection/`. It excludes instructions that
cannot change initialization from the flow graph, preserving reads, stores,
labels, jumps and returns. Unknown-local scanning and the original 4096-row
limit remain intact. Compression is restricted to frames whose full graph has
at most 16,384 possible state updates: each of N instruction states can acquire
an initial value and then lose at most L local names, giving N * (L + 1).
Larger frames and leading-whitespace records retain the full graph.

Twelve flow tests pass, including 391 comparisons with the original caller,
loops, branch joins, unreachable reads, malformed frames and resource fallback.
Exact compiler/backend reproduction and two compiler generations pass normal
limits. The complete native compiler-body diagnostic drops from 153,870,284 to
146,478,120 steps, but all eight compiler entry failures remain. Reducing flow
work by 14,156,156 steps yields only 7,392,164 net savings after other work.
The candidate is saved for combined work; qualified source and generated seeds
are restored exactly. Further use should avoid adding a second projection pass
to the caller and address the larger compiler-phase costs. This prototype has
not undergone package/release qualification and is not the current compiler.

## Preserve type tables across empty scopes (2026-10-31)

Opening a lexical block adds an empty binding list, so it does not invalidate
the existing type table. Closing an empty block likewise preserves the cache;
closing a block with bindings, or an unknown scope record, still invalidates
it. Binding updates and compiler-name changes retain their existing fallback
rules. This also preserves shadow restoration when leaving a nonempty block.

A full-rebuild reference agrees on 538 diagnostics and type-table/name
snapshots, including nested empty blocks, shadowing, helper misses and repeated
checker reuse. The real unchanged-limit entry sweep improves from 133/142 to
**134/142** with no regressions: `runtime/scalar-driver.oox` now passes policy.
The complete compiler-body diagnostic falls from 161,155,630 to **153,747,196**
steps, still 73,747,196 over ordinary admission. Full compiler semantics,
native application execution and production readiness remain separate gates.

## Incremental message-local type refresh (2026-10-31)

`NativeMessageReturnCheck` records at most one pending binding after a valid
cached type table. Refresh updates that binding directly when the compiler's
local-name list is unchanged. A new name appends in the same lexical order;
rebinding updates its existing entry. Scope entry/exit, multiple pending binds,
helper-added names and CR/LF-bearing names use the full rebuild. Constructor
initialization makes cache flags valid before the first bind. Pending name/type
roots are cleared when applied or invalidated.

This uses the existing compiler invariant that a local-type inference miss
appends its name before storing its inferred type. The name-list guard detects
those changes and discards the delta. It does not skip expression or diagnostic
validation. A full-rebuild reference checks 530 diagnostics and type-table/name
snapshots across repeated checker use, with extra rebinding, batched-bind,
helper-miss and malformed-name cases. The hot full-rebuild fixture charges
353,898 steps versus 169,390 for the candidate.

The unchanged-limit sweep improves from 132/142 to **133/142** with no
regressions: `runtime/http-server-driver.oox` now passes entry policy.
The complete compiler-body diagnostic falls from 163,262,618 to **161,155,630**
steps, still 81,155,630 over ordinary admission. This is partial-policy progress,
not production readiness. The compiler core/backend are unchanged, so the
existing source-bound executable compiler remains valid. Final qualification
and remaining gates are recorded in `docs/finish-plan.md`.

## Reuse instruction cursors (2026-10-31)

The compiler reuses one SourceCursor per instruction-scanning pass through
`resetTo:` instead of allocating one for each line. This covers local-flow
parsing, both linked-name passes and lexical instruction checks. The operation
keeps identity/aliases, resets scan state and releases the previous source root
without invalidating retained String views. Host, bytecode, SourceScalarVm and
native providers implement it with matching type/borrow metadata.

At the unchanged 80-million admission limit, entry-policy acceptance rises from
110/142 to **132/142**, with 22 new passes and no regressions. The ordinary
buffer-records check now succeeds; its complete diagnostic falls from
86,534,924 to **79,337,210** steps. The three-loop intermediate result was
80,840,927 with 112 accepted entries; lexical-loop reuse closes that target.
This establishes partial-policy admission, not a complete native typechecker.

Four reset regressions cover shared positions, Unicode/NUL/EOF, wrong
arity/type, scalar resource limits, retained views and reclamation under
optimized/ASan/UBSan builds. The native arena test replaces 80 MiB through one
cursor within the existing arena. Parser/diagnostic differential tests, ten
flow tests, seven staged budget tests, exact bootstrap, 434 native message
checks and 411 package tests pass. Both packaging profiles reproduce all 238
artifacts; release audit remains 21/29. Evidence is retained under
`build/verification/compiler-cursor-reuse/`; the remaining production gates
are in `docs/finish-plan.md`.

## ASCII spans in full string lexing (2026-10-30)

The full string lexer consumes runs of printable ASCII other than quote and
backslash through the existing cursor span operation. Newlines, escapes,
Unicode, controls and the import-projection path retain their original handling.
It preserves token bytes, cursor position and remaining input, borrowed initial
text and lexer flags. Focused differential tests compare 308 snapshots, and the
full-lexer regression compares 1,776 snapshots. Ten lexer-suite tests pass.
Explicit optimized/sanitizer native verification matches 9,183 output bytes
across eight interleaved fixtures. The native fixture is semantic evidence;
its diagnostic emission setup is not production generation-budget acceptance.

The large focused VM fixture drops from 430,129 to 62 instructions; the full
lexer long-string fixture drops from 1,573,504 to 652. Native provider scanning
still performs work, so these VM counts are not native instruction counts.
All seven compiler generation tests pass at the unchanged 50-million VM limit.
The native-backend generation case drops from 49,879,429 to 47,078,448; core
generation costs 36,943,030 and staged compiler generation 47,723,726.

Exact seed bytecode/C reproduction and a fresh 112-check bootstrap plus eight
retained executions pass. This supplies additional compiler-generation headroom
for [native JSON materialization](native-json-materialization-plan.md), which
remains unimplemented. It does not close an entry/typechecking or runtime parity
gate by itself. Source-bound evidence:
`build/verification/compiler-string-spans/`.

## Flow membership prefix without copying the record list (2026-10-30)

`CompilerLocalFlow.has` now checks the first row with `String.startsWith` and
later rows with a newline-delimited `String.contains`. It no longer constructs
a newline-prefixed copy of the whole record list on each query. For any byte
strings, a match in `"\n" + entries` begins either at its first byte or inside
`entries`; these are the two checked cases. Unterminated rows retain their
original behavior, including empty names, embedded NUL, CR and Unicode.

The differential VM regression covers 24,344 comparisons, including 4,096-row
lists. Existing membership and flow-model tests also pass. A separate test
lowers the exact production helper body and the previous body through NativeC,
then executes optimized and address/undefined-behavior sanitizer binaries.
Both profiles preserve 64 small byte-string combinations and the large-list
results. The 128-query native fixture costs 988,830 instructions compared with
989,941 previously. This is a small instruction improvement, not evidence that
an entry budget gate is closed. VM first-row cost remains ten instructions;
interior/missing lookup cost rises from ten to fifteen. These VM counts do not
measure native allocation or copying.

All nine flow tests and seven compiler generation-budget tests pass at
unchanged limits. Exact seed bytecode/C reproduction and the fresh 112-check
bootstrap proof plus eight retained executions pass. Full package/entry results
are recorded separately; this focused test alone does not establish production
readiness.

Full verification for this checkpoint remains 107/142 native entries accepted
with 35 budget failures, 411 passing package tests, 418 passing native semantic
checks and 238 reproduced artifacts in both publication profiles. Release audit
passes 21/29 checks. Evidence: `build/verification/native-flow-membership/`.

## Bounded Frame Word Spans

At this historical checkpoint, linked frame checks used `packagePlanFrameWord:bounded:` to consume ASCII
letters, digits and underscores through the existing `SourceCursor.takeAsciiWhile:`
operation, then delegate any remaining suffix to the original word parser.
Leading whitespace, punctuation, Unicode and embedded NUL behavior stay with
the existing parser. The fast path is enabled only when the complete instruction
line is at most 16,384 UTF-8 bytes. Longer lines use the original path entirely;
this threshold is not a new input limit. The original generic word parser and
the native runtime resource limits are unchanged.

Fifteen differential cases compare returned words, cursor positions and next
characters, including mixed ASCII/Unicode words, CRLF, malformed opcode names,
NUL, long operands and lengths 16,383/16,384/16,385. A representative whole-frame
check preserves the result while dropping from 487,553 to 424,629 instructions.
All seven compiler tail/budget tests pass, including complete artifact generation
for `compiler/ooxc.oox`, `oox-native.oox` and `oox-staged-compiler.oox` under the
unchanged stage limit. The generic parser remains the differential baseline.

Fresh bootstrap, package and native artifact/publication proofs pass; evidence
is under `build/verification/native-frame-word-parsing/`. Native entry coverage
still has 107 accepted roots and 35 instruction-budget failures, with no lost
acceptance. The word-span change does not close that gate. A host-only,
larger-budget diagnostic completes existing checks and attributes 16,375,626
instructions to field-type lookup; it is profiling evidence, not native
acceptance or a change to production limits.

The current compiler supersedes those four wrapper calls with the generic
`packagePlanWord:` scanner. Both generic word scanners return a complete
printable ASCII span without allocating a temporary TokenBuffer; mixed words
retain the original fallback. The local-flow initialization pass also skips
unused `load_const` operands. This does not remove literal validation from
other compiler phases. Differential tests cover 274 inputs, repeated reads,
Unicode, NUL and cursor state, and typecheck both reference and current
programs. The short-word fixture falls from 4,864 to 3,712 steps; the linked
frame fixture falls from 347,298 to 342,668 and the constant fixture from
736,672 to 703,904. Independent flow-state comparisons and all seven staged
budget regressions pass. These component results do not establish native
entry acceptance.

## Cached Local-Flow Normalization

An additional whole-intersection result memo was tested and rejected after the
field-position checkpoint. It preserved raw-state and fixed-point comparisons,
passed optimized/sanitized collection probes, reproduced the compiler exactly,
and retained 110/142 entry acceptance. Nevertheless the complete buffer-records
workload rose from 87,975,566 to 88,245,695 instructions (+270,129), against the
unchanged 80,000,000 limit. Its repeated-pair microbenchmark savings did not
transfer to this workload. The memo and its experimental test module were
removed; the compiler source was restored to SHA-256
`173fc7f90cadb7d0b719d5ccf923e38e7e1c22ef9e219ee9fe39fc0b6ba34bc4`.
Evidence and the rejected source/test snapshots are retained in
`build/verification/rejected-flow-meet/`. The existing normalization cache below
remains in place.

`CompilerLocalFlow.offer:state:` now retains the most recently normalized state
and its exact declaration order. An unseen instruction receiving that same
state/order pair can reuse it; other inputs still run the original intersection.
Revisited instructions retain their existing meet behavior. The cache resets
for each frame, and initialization also supports direct `offer:state:` calls.
Changing the order invalidates a previous cached state. Resource limits and
flow update counts are unchanged.

A native failure profile for `runtime/buffer-records-driver.oox` reached the
80-million-instruction limit inside local-flow intersection, after spending
substantial work on repeated set membership and normalization. The targeted
differential regression compares diagnostics, states, reachability and update
counts across branches, loops, unknown names, duplicate declaration rows and
reused checker frames. Its linear case drops from 1,413,588 instructions to
474,717 with identical results. All seven flow tests pass, including 6,192
independent fixed-point model cases. The six compiler tail/budget tests pass;
complete `oox-native.oox` artifact emission remains below its unchanged
50-million-instruction stage limit.

Fresh optimized/sanitizer bootstrap proof passes 112 checks and eight retained
executions. The updated full entry sweep still accepts 107 of 142 roots and
retains 35 instruction-budget failures. A second native profile shows less
intersection work before the limit, while instruction-word parsing remains a
major cost. This is a verified reduction, not closure of the native entry gate.
Current evidence is under `build/verification/native-flow-normalization/`.

## Tail Scans And Symbol Alias

The current compiler checks completion of call/message tail scans only after
the matching close token decreases nesting depth. It retains exact opener,
EOF and prior-error behavior. `lexCursor:buffer:` aliases the existing Json
symbol map once per invocation, avoiding repeated field lookup for punctuation;
the map is neither copied nor cached across calls.

Two differential regressions cover 166 scanner observations and 27 lexer
scenarios, including nesting depth 64, embedded NUL/Unicode, CRLF, chunking,
projection and symbol-map replacement. An 8,192-token scan saves 8,196
instructions for each scanner. The 57,344-punctuation workload saves 57,332.
Existing classification-order and statement-cursor tests remain unchanged.

All three full historical comparisons now pass, with eight exact paired outputs,
at the original 50-million/30-second limits. Exact self-reproduction uses
38,335,840/37,690,565 instructions. Current combined-entry host execution uses
49,953,751 (46,249 headroom); the worst counterfactual uses 49,972,280.
The native diagnostic uses 79,476,464/80,000,000 (523,536 headroom).
These are budget regressions, not production or physical-resource acceptance.
Current scoped evidence: `build/verification/compiler-tail-symbol.json`.

Two tested linked-local filters were discarded: they do not run on the failing
bytecode-text path. A proposed keyword first-character filter was rejected by
frequency analysis before implementation. A temporary counterfactual profiler
was removed; it was VM-budget-bound, not OS-watchdog-bound acceptance evidence.
No new ignored test or relaxed quota/assertion was retained. Counts in the
older sections below describe earlier sources.

## Static ASCII Constant Storage

The native emitter now reuses its existing safe static-ASCII representation for
short as well as long decoded constants. It preserves decoding and all previous
eligibility exclusions; non-ASCII/escaped exclusions retain scalar initialization.
The generated spans carry exact carriage-return metadata, preserving existing
token-cursor fast paths. Root traversal and mark calls are not filtered or
removed. Resource ceilings remain unchanged.

The first bounded-capture candidate exceeded the combined native-entry budget.
An initial all-length static candidate with conservative CR metadata also
exhausted the native compiler seed budget. These failures are retained, not
treated as admission. The paired literal/ownership/CR tests compare actual
normal and sanitized execution through real collector activity; current full
bootstrap admission must be established independently. Counts below describe
earlier sources.

## Earlier Module Copy Reduction

The module prefix now absorbs constant metadata before joining debug locations
and the body. This avoids another large-body copy while preserving the same
fragment order, exact bytes, 8 MiB admission and overflow errors in all 72 paired
scenarios. Current exact compiler reproduction uses 38,347,616/37,703,055
instructions under the existing 50-million/30-second limits. With the current
native process gate, diagnostic combined-entry execution uses 79,730,266 of
80,000,000 instructions (269,734 headroom). Diagnostic instrumentation is not
production or physical-resource acceptance. Earlier counts below are historical;
current scoped evidence is `build/verification/process-exec-gate.json`.

## Balanced Module Assembly

`OxCompiler.bytecodeModule:imports:capabilities:constants:debug:body:` now
assembles its small header/dependency/capability prefix before concatenating the
large constant/debug/body suffix. The earlier right-associated expression copied
the complete large suffix repeatedly while adding small prefix fragments. The
balanced expression preserves fragment order, bytes and `String.concat`'s existing
8 MiB admission/error behavior; it adds no host primitive or resource allowance.

Three paired regressions compare against the prior expression across 64 repeated
fragment combinations, a large artifact, exact 8 MiB outputs, one-byte overflow
and oversized path/constant/debug inputs. Empty strings, CRLF, embedded NUL,
Unicode and metadata framing remain exact. A `TokenBuffer.text` candidate was
discarded because native buffer accounting includes separator bytes even when
text emission omits them. A separate keyword-guard candidate did not restore
the combined native budget and was also removed.

The final diagnostic combined entry emits exact output at 79,900,142 instructions
under the unchanged 80,000,000 ceiling: only 99,858 instructions of headroom.
This is diagnostic evidence, not full bootstrap or production acceptance. Exact
compiler self-reproduction independently passes at 38,348,203/37,703,642
instructions under the unchanged 50-million/30-second limits. Current unmodified
bootstrap and release admission are recorded separately in the readiness report;
old passing receipts must not certify newly changed compiler sources.

## Library Scope Skipping

Library-main stripping now silently skips balanced non-main bodies at depth
zero instead of applying top-level `fn main` dispatch to every nested token.
Tokens remain retained through the existing cursor-prefix publication. Negative
depth from unmatched closing braces still uses the old scan, and unterminated
retained scopes stay silent rather than introducing a new diagnostic. The
parser and boundary decisions remain `.oox` code; no host grammar primitive or
provider capability was added.

All 902 differential output/error observations match the immediate previous
compiler, including nested main declarations, malformed/negative depth, CRLF,
partial brace names, Unicode/NUL and prior diagnostics. The long nested-library
fixture falls from 138,340 to 102,346 host instructions. Paired language-emitted
compilers preserve complete frozen outputs. Compiler-only work is unchanged
at 37,643,555 instructions; the combined frozen input falls from 50,056,545 to
49,573,186. The paired measurement allows diagnostic headroom for the old
compiler; it is not proof that the old compiler admits this larger frozen input
under its production ceiling.

Actual candidate combined admission passes at 49,573,186 instructions / 901,706
bytes under unchanged 50-million/30-second limits. Its emitted hello executes
at 11,679 instructions / 364 bytes. HTTP admission is 25,163,579 / 242,298.
Exact own-source reproduction passes at 38,284,631 seed / 37,641,176 reproduce
instructions. Source growth makes that own-source work higher than the prior
compiler, despite lower combined work.

Complete native combined measurements with identical source-grant paths fall
from 87,359,653 to 86,533,285 ticks (826,368 saved). Only temporary diagnostic C
uses a 200-million ceiling to count complete work; production remains at
80 million. Initial full-token-prefilter candidates measured 87,722,460 and
87,670,622 ticks and were not retained. The final helper keeps the native
single-character-cache-friendly prefilter and checks completion only when a
closing brace changes depth. The remaining approximately 6.53-million excess
still prevents native bootstrap acceptance. Logs:
`/private/tmp/oxide-library-scope-*`.

Compiler source SHA-256:
`fc92620a45b880b7652dc857f3efa1c1279933167a1602f6842d509091bf6787`.

## Exact Scope Entry Dispatch

Scope capture now compares its borrowed token directly with `fn`, `msg` and
`init`, instead of constructing/searching a newline-delimited name record.
Exact equality also rejects newline-bearing names, so the separate newline
scan is unnecessary. Cursor movement, cache reset and declaration capture are
unchanged. The differential baseline reconstructs the immediately preceding
newline/name-record dispatch, not an older, slower lookup.

All 182 scope/cursor/cache observations match, including malformed declarations,
newlines/CRLF, Unicode, NUL, partial names, repeated locals and prefilled caches.
The 4,000-call rejection workload falls from 112,000 to 68,000 host instructions.
Paired language-emitted compilers produce identical complete frozen outputs:
compiler input costs 37,567,585 -> 37,562,323 and combined input costs
49,978,108 -> 49,972,033. Actual combined admission is 49,972,033 instructions
and 900,326 bytes; its hello output executes. HTTP admission is 25,299,016
instructions / 242,298 bytes. The 50-million/30-second limits are unchanged.

Exact current-source self-reproduction passes at 38,201,731 seed / 37,559,944
reproduction instructions. These own-source counts are slightly higher than
the previous compiler because its source changed; frozen-input savings must
not be presented as a reduction in every workload.

Complete native combined-entry measurements fall from 87,372,862 to 87,359,667
ticks for the corresponding before/candidate sources. Only temporary generated
C uses a 200-million diagnostic ceiling to count complete work; no production
limit was changed. The 13,195-tick saving is small and the candidate remains
7,359,667 ticks above the real 80-million compiler budget. This does not close
native bootstrap acceptance. Logs: `/private/tmp/oxide-scope-exact-*`.

Compiler source SHA-256:
`3137038f2c002f5e78801ceb160f21111e035918fe5ba9b2a38c12ee22b268d2`.

## Borrowed Static Receiver

`bytecodeStaticCall:tokens:` now compares its borrowed receiver directly instead
of first copying it with `String.concat(receiver, "")`. The method only reads the
receiver; dispatch order, target construction, typed checks, failure precedence
and argument parsing are unchanged. No capability or provider was admitted.

The reconstructed baseline exactly matches the previous compiler SHA-256
`fe323659318d5fb4eef31221fa91488662de2f39b54d07d132d3b89c875910b7`.
All 2,480 differential cases preserve return values, block/message diagnostics,
raw capabilities, argument arity/validity and receiver/tail reuse. Cases include
all static receiver families, unknown/empty/Unicode/NUL/newline names, missing
members, malformed calls, field-read tails and prior errors. Aggregate helper
work falls from 638,428 to 628,508 instructions.

Both language-generated compilers emit identical complete frozen outputs.
Frozen current compiler work is 37,557,977 -> 37,543,089 instructions; combined
entry is 49,970,944 -> 49,952,720; HTTP application is
25,307,115 -> 25,301,631. These paired fixed-input comparisons are distinct from
the prior-source admission checkpoint.

Actual combined admission improves from the preceding 49,978,878 to 49,952,720
instructions, with 899,883 emitted bytes and 47,280 headroom under the unchanged
50-million/30-second limits. Exact self-reproduction uses 38,182,069 seed and
37,540,710 reproduce instructions. HTTP admission is 25,301,631 / 242,298;
combined hello is unchanged at 11,711 / 364. This remains a narrow margin, not
scalability or production acceptance.

Compiler source SHA-256:
`bb282797126dbdde2cddd5581d77ebee63f3c9c419af0aa8d381b669636d55a4`.
Logs: `/private/tmp/oxide-static-receiver-*.log`. See the newest readiness
checkpoint for package, native, artifact and release results.

## Target-Specific Refusal Diagnostics

Unsupported static-call emission now identifies the rejected namespace/member,
without emitting argument contents or admitting the call. Combined admission is
49,978,878 instructions / 900,116 bytes, leaving 21,122 below the unchanged
50-million/30-second limit. Exact self-reproduction uses 38,204,684 seed and
37,563,243 reproduce instructions. HTTP admission remains 25,307,115 / 242,298;
combined hello remains 11,711 / 364.

The diagnostic costs 17,238 combined-admission instructions against the preceding
49,961,640 checkpoint. It is an observability improvement, not an optimization,
scalability result or production acceptance; budget headroom remains very thin.
Compiler source SHA-256:
`fe323659318d5fb4eef31221fa91488662de2f39b54d07d132d3b89c875910b7`.
Focused tests preserve first-error precedence, omit argument payloads, emit no
partial call/effect and recover for a valid compilation. Checkout admission
remains closed pending explicit authorization. Logs:
`/private/tmp/oxide-static-target-*.log`.

## Capability Classification Experiment Rejected

A dotless-target early return preserved raw effect append state and reduced a
4,000-call helper workload from 448,000 to 68,000 instructions. It was not
retained: actual combined compiler admission increased from 49,961,640 to
49,972,456 instructions and from 899,934 to 900,138 bytes. The extra compiler
source outweighed the helper saving. A preceding namespace-extraction candidate
also failed self-compilation because its string intrinsic was unsupported.
Neither experiment changes the accepted compiler or its limits.

The retained regression uses an independent Rust effect oracle against the
actual compiler classifier. It checks raw append state after each call,
including duplicate effects and prefilled state, exact Session/Payment members,
all effect-family prefixes, dotless and misleading names, empty names, Unicode,
NUL and newline boundaries, return values, target reuse and repeated calls.
Canonical metadata is checked in its existing order, with process last, without
mutating the raw state. Unknown Payment calls, including createCheckout, still
add no capability; this is classifier behavior, not provider admission.

The compiler source was restored byte-for-byte to SHA-256
`45596ecfe6c76dc26d7d338f3f27db9055d9f075e001cc38f2523f13cc27d51c`.
No helper-only saving is claimed as production improvement.
Rejected experiment logs: `/private/tmp/oxide-capability-dotless-*.log` and
`/private/tmp/oxide-capability-namespace-budget.log`.
Retained verification: `/private/tmp/oxide-capability-boundaries-*.log`.
The newest checkpoint in `production-readiness.md` supersedes older budget
figures in this file.

## Current Source Status

The attempted discarded-import-string specialization was not adopted. Its
standalone helper matrix preserved 2,224 observations and reduced long discarded
string work, but the frozen compiler workload did not use the optimized path
(37,521,639 instructions for both generations). Added source increased actual
combined admission to 49,931,565, versus the accepted 49,840,229 checkpoint.
The exact previous compiler source and persisted artifact are retained; current
headroom remains 159,771 under the unchanged limit. No microbenchmark saving is
claimed as production progress. The retained change is expanded native lexer
boundary verification, documented in the newest readiness checkpoint.
Rejected experiment logs: `/private/tmp/oxide-discard-string-*.log`.
Final retained-test verification: `/private/tmp/oxide-lexer-boundary-*.log`.

`lexCursor` snapshots its initial active state, then returns immediately after
publishing `lexing = false` at its four existing stop points. Its callees do not
assign `lexing`; mutable string/comment/import flags remain live. An initially
inactive scan still does nothing, and a full chunk returns without consuming
input or changing the active state. Whitespace scanning and EOF/NUL distinction
are unchanged. The classification-only baseline retains the same loop snapshot
and stop behavior so it continues to isolate classification order.

The reconstructed field-loop baseline matches all 960 observations of return
values, cursor contents/position, output tokens/byte counts and seven lexer flags
across active/inactive, chunking/projection, pending state and prefilled-buffer
boundaries (0, 16,383 and 16,384 tokens). Inputs include empty/whitespace-only,
Unicode, NUL, malformed, escaped, import and 17,000-token streams. Aggregate work
is 25,357,146 -> 25,067,586 instructions. Separate language-generated compilers
emit identical frozen compiler and combined outputs, with work 37,502,785 ->
37,434,144 and 49,924,422 -> 49,840,229. Those paired diagnostics are not admission.

Actual combined production admission passes at 49,840,229 instructions/897,420
bytes, saving 76,088 against the preceding source checkpoint and leaving 159,771
under the unchanged 50-million/30-second ceiling. Exact self-reproduction uses
38,071,426 seed and 37,431,765 reproduce instructions. HTTP admission is
25,304,465 instructions/242,298 bytes; combined hello is 11,711/364. Headroom is
still limited, not backend scalability or production acceptance.

A read-before-whitespace experiment preserved state but increased instructions;
it was rejected. The final implementation retains the original read order.
Compiler source SHA-256:
`0f4c4e93559d44ab98cbbd566d202268697c7ffb4cd3ffb39f0ac4932497bb5d`.
Final logs: `/private/tmp/oxide-lexer-loop-*.log`; rejected read-order logs:
`/private/tmp/oxide-lexer-read-*.log`. Package/release results are recorded in the
newest readiness checkpoint.

## Previous Scope-Entry Snapshot

Scope-entry matching now uses the existing exact newline-delimited membership
helper against the fixed `fn`/`msg`/`init` table, with explicit multiline-token
rejection. General declaration-name normalization remains unchanged elsewhere.
Empty, partial, CR-containing, NUL, Unicode and multiline candidates preserve
the prior matcher results. All 182 reconstructed-baseline observations preserve
cursor consumption, returned counts, scope text, initializer/type caches and
compiler reuse. Ordinary rejection work falls from 212,000 to 112,000 instructions.

Both language-generated compiler generations emit identical frozen outputs:
compiler work is 37,503,709 -> 37,494,934 and combined work is 49,926,467 ->
49,916,317. These paired diagnostics do not replace production acceptance.
Final current-source combined admission uses 49,916,317 instructions (897,331
bytes), only 2,303 fewer than the preceding checkpoint after accounting for
source growth. Headroom is 83,683 under the unchanged 50-million/30-second gate.
Exact self-reproduction uses 38,131,921 seed and 37,492,555 reproduce instructions;
HTTP uses 25,330,837 instructions/242,298 bytes; combined hello uses 11,727/364.

A preliminary substring guard increased whole-input work and was discarded.
Nested equality dispatch preserved frozen outputs but increased current-source
admission cost after source growth; it was discarded too. The compact table's
microbenchmark reduction is not presented as an equivalent whole-build saving.
No native provider or production gate was completed by this modest optimization.

Compiler source SHA-256:
`a779c4fec0ae4020446ef3201d194a5bee3bf6479f045a8f518a8e784ac77fa9`.
Final verification logs: `/private/tmp/oxide-scope-table-*.log`; discarded
experiments are in `/private/tmp/oxide-scope-entry-*.log` and
`/private/tmp/oxide-scope-dispatch-*.log`. See the newest readiness checkpoint for
package and release results.

## Previous Lexer Projection Snapshot

`lexCursor` now retains import-projection mode locally for one scan. Only lexer
entry/exit setup assigns that mode; scan helpers still update the live import
path/terminator and lexing flags. Chunk sizes, ownership copies and all resource
limits are unchanged. The classification baseline retains both invariant mode
snapshots so it continues to isolate classification order.

A reconstructed pre-change implementation matches 64 state observations across
chunking/projection modes, pending import state, long punctuation/arrow input,
Unicode, NUL, malformed strings/comments and compiler reuse. Tokens, cursor
position/peek/exhaustion, return values and seven lexer flags match. Aggregate
matrix work falls from 31,885,880 to 31,431,286 instructions. Separately generated
compiler generations emit identical complete frozen compiler and combined-entry
outputs, reducing work from 37,531,555 to 37,496,182 and from 49,962,286 to
49,918,620 respectively. That paired diagnostic is separate from acceptance.

Ordinary production admission passes at 49,918,620 instructions (897,161 bytes),
leaving 81,380 under the unchanged 50-million/30-second gate. This saves 43,318
against the previous source checkpoint, but remains thin headroom. Combined hello
uses 11,777 instructions; HTTP admission uses 25,335,287 instructions (242,298
bytes). Exact self-reproduction passes at 38,133,050 seed and 37,493,803 reproduce
instructions. No expanded diagnostic budget is used for either acceptance gate.

Compiler source SHA-256:
`65e873011c73f68a8ce52e6cfb10348744ae2ffa64764c2f5404b5154df5911f`.
Native backend is unchanged. Current package/release results and remaining gates
are recorded in the newest readiness checkpoint. Logs:
`/private/tmp/oxide-projection-*.log`.

## Previous Configuration Presence Snapshot

Guarded `Config.has` adds public-setting presence metadata and native execution.
The initial straightforward implementation exceeded production admission. Exact
configuration member/arity/parameter dispatch and the native get/has privacy guard
were consolidated; an existing expanded diagnostic profile measured the remaining
overrun at 50,006,579 instructions. That diagnostic is not acceptance.

`lexChunking` is assigned only by lexer entry/exit setup, never by `lexCursor` or
its callees. Retaining its value locally for one scan avoids a repeated field
load per lexer iteration. Other lexer flags remain live fields, including the
mutable lexing/import state. No chunk size, token-buffer bound, instruction/time
limit or resource profile changed. The existing lexer classification baseline
also retains the new invariant snapshot so its classification-only comparison
continues to measure the intended path.

Ordinary production admission passes at 49,925,240 instructions (896,448 bytes),
leaving 74,760 under the unchanged 50-million/30-second gate. Combined hello
emission is 11,781 instructions; HTTP admission is 25,347,491 instructions
(242,298 bytes). Exact self-reproduction passes at 38,133,281 seed and 37,494,503
reproduce instructions. The complete native compiler/backend sanitizer harness
passes. Headroom is still thin, not scalability or production acceptance.

Compiler source SHA-256:
`583fe495f064ba927faed012749c694eeb67d2c8257e9639757937a417e66cf1`.
Native backend SHA-256:
`a7e2b8208d8400328ee676230aa3be7ddb5732d5022bc1004362f263d563648c`.
Current focused/package/release verification is recorded in the newest readiness
checkpoint. Logs: `/private/tmp/oxide-config-has-*.log`.

## Previous Nested Argument Snapshot

Nested message/static argument skipping retains a local reference to the same
published lookup cursor instead of reloading the field for every token. Both
helpers still mutate that shared cursor, and static-call depth remains published
at the original points. No parsing, diagnostics, ownership copies or limits were
changed. The 592-observation reconstructed-baseline matrix preserves return values,
depth/arity/diagnostic state, saved/published cursor positions, remaining tokens,
peeks and subsequent reads, including reuse, malformed/truncated streams and
4,096-level nested inputs. Aggregate work falls from 1,325,243 to 1,226,504
instructions.

Combined emission uses 49,969,888 instructions (895,693 bytes), saving 15,762
against the preceding source and leaving 30,112 under the unchanged
50-million/30-second gate. HTTP admission uses 25,373,758 instructions (242,298
bytes), and emitted combined hello remains 11,790. Exact current self-reproduction
passes at 38,194,254 seed and 37,555,512 reproduce instructions. This is still thin
headroom, not scalability or production acceptance.

Separate baseline/current language-emitted compiler generations produce identical
complete outputs for frozen current compiler, combined entry and HTTP application
inputs. Work is respectively 37,569,412 -> 37,557,891; 49,988,309 -> 49,969,888;
and 23,354,712 -> 23,351,834. These fixed-input differential measurements are
distinct from admission and exact self-reproduction. Every generation and frozen
run keeps the production 50-million/30-second limits; no expanded profile is used.

Compiler source SHA-256:
`9fd607f012e860d4e966e76a65892f6e2dc751fe53d1e1e84bd02fe009e8c301`.
Native backend remains unchanged at
`202aa3a99fc5b67d8ea8eb6f420bd055fbfd70ea5f9694d45607c48d301757f4`.
Current package/release results and remaining gates are recorded in the newest
readiness checkpoint. Logs: `/private/tmp/oxide-nested-*.log`.

## Previous Raw HMAC Snapshot

The raw HMAC signing primitive adds compiler metadata and native provider code.
Combined emission is now 49,985,650 instructions (895,673 bytes), leaving 14,350
under unchanged 50-million/30-second admission. HTTP emission is 25,377,094
instructions (242,298 bytes), and combined hello remains 11,790. Exact current
self-reproduction uses 38,203,190 seed and 37,564,494 reproduce instructions. No
instruction/deadline or native resource profile was raised; further growth still
requires measured headroom recovery, not relaxed limits.

Compiler source SHA-256:
`6baa0b41d03276a69bcce1f31622154ea302bc65e3d1173f4457280c552a664e`.
Native backend SHA-256:
`202aa3a99fc5b67d8ea8eb6f420bd055fbfd70ea5f9694d45607c48d301757f4`.

## Previous Argument Cursor Snapshot

Retaining the shared call-arity cursor locally reduces combined emission to
49,960,904 instructions (894,775 bytes), leaving 39,096 under the unchanged
50-million/30-second gate. This saves 38,224 instructions against the native
credential checkpoint. HTTP emission is 25,376,792 instructions (242,298 bytes);
combined hello emission is unchanged at 11,790. Exact self-reproduction is
38,202,783 seed and 37,564,090 reproduce instructions.

The 1,804-call reconstructed-baseline matrix preserves arity, prior diagnostics,
position, remaining tokens and subsequent reads while dropping aggregate work
from 803,815 to 782,947 instructions. Separate baseline/current language-emitted
compilers produce identical complete frozen compiler and HTTP bytecode outputs.
The nested argument helpers retain their shared cursor, and all ownership copies
remain intact. No instruction/deadline or native resource profile was raised.
Compiler source SHA-256:
`9b1ab03efb7d7bf180c7849c857c9016ba3c34c3b3f13440e6a11d61e14ff641`.
Further growth still needs headroom recovery; these counts are not scalability
or production acceptance.

## Previous Native Credential Snapshot

The native private credential provider consumes most previously recovered
headroom. Final combined entry admission is 49,999,128 instructions and 894,964
bytes, leaving only 872 under the unchanged 50-million limit; the unchanged
30-second deadline also passes. The emitted combined compiler still emits
runnable hello in 11,790 instructions. HTTP application emission remains
25,384,990 instructions and 242,298 bytes. Exact compiler self-reproduction uses
38,235,520 seed and 37,596,619 reproduce instructions.

The initial provider experiment exceeded the limit at 50,007,637. Capability
checks and platform timestamp comparison were consolidated and generated-C stat
snapshot names shortened, retaining all file/provider checks. Expanded profiling
was diagnostic only; final acceptance uses the ordinary production-budget test.
No compiler source, instruction ceiling, deadline or native resource profile was
changed for this provider. Further backend growth requires measured compiler
headroom recovery first; current admission is not scalability acceptance.

Native backend SHA-256:
`eaf8fb6a8687766d6bbcd03df23a88b17188e59f32909afd0570ce4d30981f09`.

## Previous Terminal-Tail Snapshot

Argument-push scanning now defers `String.afterFirstLine` until after the closing
parenthesis check. The terminal path never uses that suffix. Existing owned
String copies remain intact. The 145-case reconstructed-baseline comparison
preserves pushed bytecode, arity, validity, diagnostics and capability metadata,
and reduces the matrix from 1,846,278 to 1,845,849 instructions. Separate
language-emitted baseline/current compiler generations produce identical whole
outputs for frozen current compiler and combined-entry inputs.

Actual current combined emission uses 49,916,624 instructions (891,682 bytes),
leaving 83,376 under the unchanged 50-million ceiling: 13,599 fewer instructions
than the preceding source. The combined artifact still compiles runnable hello
in 11,790 instructions. HTTP emission uses 25,384,990 instructions. Exact current
self-reproduction passes at 38,235,520 seed and 37,596,619 reproduce instructions.
No instruction/time ceiling was raised. This is still thin headroom, not
scalability, native credential-provider acceptance or production readiness.

An attempted removal of three empty-string copies was rejected by ownership
checking (`use of moved value arity`) and discarded, despite passing the combined
emission probe. It is not part of production source or accepted evidence.
Broader verification also exposed stale regression fixtures: the symbol lexer
baseline omitted current chunking/projection work, and the native selector
boundary assumed 25 builtins. The lexer baseline now preserves those features
and compares additional state while retaining its original 500,000-instruction
savings requirement (actual savings 1,605,632). The selector fixture derives the
actual builtin count before backend cleanup and still tests exact 512-entry
acceptance plus one-entry overflow rejection. Production table limits are unchanged.

Current package/release results and remaining gates are recorded in the latest
`production-readiness.md` checkpoint. Logs: `/private/tmp/oxide-call-tail-*.log`.

## Preceding Private-Secret Snapshot

With the private-secret API and native refusal guards, current combined emission
uses 49,930,223 VM instructions (891,682 bytes), leaving 69,777 instructions
under the unchanged 50-million ceiling. The resulting artifact executes to
compile runnable hello bytecode in 11,790 instructions; HTTP application emission
uses 25,388,566 instructions. Current-source exact self-reproduction passes at
38,246,638 seed and 37,607,737 reproduction instructions (5,050/4,724 ms locally).
This remains thin headroom, not scalability or Rust-removal acceptance.

Function-call validation now handles declarations only in the non-identifier
branch. An `ident ` record cannot be `fn`, `msg` or `init`, so declaration state
and pending scope capture are unchanged. Sixty-eight state snapshots preserve
diagnostics, cursor suffixes, previous-token state and local inference caches.
Actual language-emitted compiler generations produce identical complete outputs
for the same current-source compiler and combined-entry inputs. On those frozen
inputs, work falls from 37,665,606 to 37,500,166 and from 49,967,927 to 49,766,805
instructions respectively. Compared with the preceding accepted source state,
the net combined-entry reduction is 197,428 instructions, including source growth.

Two micro-optimizations were rejected rather than counted as headroom gains.
Exact return-type terminator comparisons reduced a 4,096-token local scan from
286,762 to 118,826 instructions, passing 513 oracle cases and native sanitizer
checks. But they saved only 82 instructions on full compiler execution while
source growth raised admission to 49,972,460. Inlining parameter-name exhaustion
then raised the combined candidate to 49,981,849. Both changes were removed from
production source; the return-scan experiment remains in-memory diagnostic code.
Evidence: `/private/tmp/oxide-return-scan-*.log`,
`/private/tmp/oxide-parameter-scan-combined.log` and
`/private/tmp/oxide-declaration-branch-*.log`.

These measurements prove compiler admission and output equivalence, not complete
package, release or installed-image acceptance. The current verification outcomes
and remaining commerce/security gates are recorded in `production-readiness.md`.
Current Linux, installed-image, full compiled security and release evidence gates
remain open. See `/private/tmp/oxide-declaration-branch-*.log`.
The earlier green release/native snapshots below apply only to their historical
source/image identities, not to current-source production readiness.

## Historical Arity-Tail Snapshot

The identifier argument scanner now shares its arity increment and nested-call
skip after optional qualified-member consumption. Differential tests reconstruct
the previous duplicated branches and compare returned arity, stored arity and
remaining cursor across 33 cases, including truncated chains/calls, CRLF and long
mixed argument lists. All 139 compiler tests pass (two diagnostics ignored),
including compiler-produced native C execution; all 226 script tests pass.

The unchanged 50-million VM ceiling admits the combined entrypoint at 49,909,875
instructions, saving 34,933 against the receipt baseline and leaving 90,125
(about 0.18%). HTTP compilation uses 26,448,826 instructions. This remains thin
headroom, not compiler scalability acceptance. Fresh package release passes all
369 checks, exact compiler/package reproduction, installed self-reproduction and
host ABI checks. Six compiled-host load requests pass with zero failures; model
hydration was skipped and the owned listener is stopped. Final release audit and
format checks pass.

The fresh macOS ARM64 image `build/install/native-arity-tail-2026-10-09` passes
twenty image-backed bootstrap stages from the accepted receipt seed, exact
compiler/driver/entrypoint regeneration, 66 optimized/sanitized build-publication
cases, relocation, installed self-build, exact bytecode/C reproduction and the
1,033-case optimized/sanitized image-verifier corpus. No
Rust launcher was invoked during native acceptance. Cold C references were
generated with the bootstrap VM; this does not establish Rust-independent cold
bootstrap. Native limits and deadlines are unchanged. Physical-resource,
Linux/staging, security and default Rust-host removal gates remain open.
The qualified-call native regression also passes optimized/sanitized execution,
six compiler rejection cases and recovery after rejection. All owned verification
processes have exited.
Evidence: `/private/tmp/oxide-arity-tail-*`.

## Previous Receipt Snapshot

After whole-snapshot publication receipt hardening, the combined entrypoint passes
the unchanged VM ceiling at 49,944,808 instructions, leaving 55,192 (about 0.11%).
The HTTP application remains at 26,450,019. The native deadline gate remains
closed on macOS ARM64: `build/install/native-receipt-2026-10-09` passes
image-backed twenty-stage bootstrap, exact regeneration, 66 full native
build/publication cases, relocation/installed self-build and the 1,033-case image
verifier corpus. Fresh package release/audit and six load requests pass. See
[Native Publication Receipt Integrity](native-publication-receipts.md). No new
cold bootstrap was run for this receipt-only change. Production readiness and
default Rust-host removal remain open; the earlier results below describe the
compiler-budget milestone before this backend change.

## Compiler-Budget Milestone

The compiler keeps its existing production ceilings: 50 million instructions
for package artifact execution and 80 million for the native compiler profile.
VM instruction counts and native counts are not interchangeable: native String
searches also charge their internal scan work.

String and Number builtin signatures use grouped, newline-delimited exact-name
tables rather than repeated equality chains. A candidate containing a newline
rejects before table matching, so adjacent records cannot become a selector.
Unknown, partial, differently cased, CR-bearing and NUL-bearing names retain
their previous empty result. Frequent two-argument String operations are listed
first to avoid repeated native scans of unrelated one-argument names. These are
pure builtin signature lookups; user-message arity indexing is unchanged.

Block extraction and imported-library main removal prefilter the first token
character against `lr`, then compare the complete token before changing depth.
This skips unrelated equality checks without treating a substring or prefix as
a brace. A short character prefilter is important in native execution: a longer
whole-token substring prefilter passed VM tests but consumed native scan work.
Statement extraction still fills a caller-owned buffer and serializes once.

Differential VM tests retain the prior implementations and compare results,
cursor boundaries and diagnostics. Coverage includes unknown/multiline builtin
names, malformed/truncated blocks, nested braces, non-brace substrings, CRLF,
library main declarations at different depths and trailing tokens. Long fixtures
require at least 10% less block/library scan work; signature lookups require at
least 40% less work. The executable `.oox` driver additionally covers fixed
signatures and multiline collisions in source and bootstrap VM execution.

The dedicated production-budget test passes with the combined `oox-native.oox`
entrypoint at 49,941,939 VM instructions and the HTTP application at 26,450,019.
The entrypoint has only 58,061 instructions of headroom (about 0.12%); this is
not sufficient margin to assume future compiler growth will fit. An earlier
expanded-budget diagnostic profile is not release acceptance. It exposed costs
in lexing, validation and body scanning rather than proving a sole body-emission
bottleneck.

Package release, isolated native bootstrap, exact artifact regeneration and
installed-command checks remain distinct acceptance gates. Passing the budget
test alone does not establish a fresh native image or production readiness.
Verification logs use `/private/tmp/oxide-signature-tables-*.log`.

Fresh package release and final release audit pass: 173 sources/four models,
369 package checks, exact compiler/package artifact reproduction, benchmarking,
installed execution/self-reproduction and host ABI. All 138 compiler unit tests
pass (two diagnostics ignored), as do 208 script tests and seventeen native
driver assertions. Security has zero warnings. Fresh compiled-host load passes
six requests with zero failures; model hydration was skipped and the listener
is stopped. These package results do not waive native image acceptance.

The isolated image-backed bootstrap initially rejected a stale generated compiler
C reference at stage 2. The accepted native backend source matches the current
backend exactly, so it regenerated `build/native-compiler.c` from the verified
current package artifact; the driver C reference already matched. No host
fallback or equality-check relaxation was introduced. The stale reference and
failed log are retained under the verification prefix.

The fresh-reference retry reached full entrypoint generation but exceeded the
unchanged 180-second native execution deadline and exported no image. The last
accepted native image remains `build/install/native-report-2026-10-09`; native
publication acceptance and fresh-image full-entrypoint/relocation checks remain
open. All owned bootstrap processes are stopped, and the post-bootstrap package
release audit still passes. Next work must reduce bootstrap build time rather
than treating a passing instruction gate as deadline acceptance.
