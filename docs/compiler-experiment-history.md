# Earlier compiler experiments

## Definite local reads on emitted bytecode

Entry admission now tries a forward pass on one emitted function, message
or initializer at a time. It gives each declared local one bit, including
`self` when present. Parameters and stores set bits. A load or local send
requires its bit to be set. A label intersects the fallthrough state with
every forward jump to that label. The pass conservatively includes
fallthrough even after a return or unconditional jump. A back edge must
preserve all bits required at its target. Otherwise the existing worklist
solver checks the frame.

The pass proves success only. Potential errors, unresolved or duplicate
labels, unusual operands and frames exceeding the bit or flow bounds go
to the original checker. That checker still chooses the diagnostic in
source order. The shortcut uses at most 62 locals and requires at most
4,096 instructions with `instructions × (locals + 1) ≤ 16,384`.

The [parity test](../bootstrap/engine/src/compiler_local_reads_tests.rs)
compares 492 frames, including branch joins, loops, unknown locals, name
limits and malformed input. Valid cases used 1,160,236 VM instructions
against 1,982,005 for the original check. These figures isolate the
checker. The [entry measurements](next-chats-todo.md#reproduction-and-local-evidence)
also include the [native token cache](native-c-backend.md), changes in
the compiler input itself and the added provider support.

## Reusing the first static argument boundary (December 24, 2026)

The arity walk saved the suffix after the first comma for static argument
validation. Calls containing brackets kept the original delimiter walk.
The candidate matched 3,330 diagnostic and cursor comparisons, including prior
errors, malformed arguments and nested calls. That sample fell from 7,259,433
to 7,164,827 VM instructions.

On the full `oox-compiler-body.oox` workload, the candidate **added 482,150
instructions** (87,637,999 to 88,120,149). The suffix scan saved 361,554
exclusive ticks, but call validation added 323,875 and arity counting added
130,251. Both versions exceeded 80,000,000 instructions in production mode.
The completed counts come from diagnostic runs. The candidate was rejected.

The baseline compiler at `877f8d3` has SHA-256
`6820e304495e5b8bb6ee055f34addd5f42563c3ea17bf83ae4338c631f4ec5e0`.
Both runs used the same producer, flags and entry, with only the effective
compiler source changed to SHA-256
`f7ac3a0cabd41cd3c66da042eff0465f12b8b48aeb282886f7b06cd532b65edd`
for the candidate. Local commands, receipt and measurements are in
`build/verification/result-argument-walk/summary.json`.

## Framed flow membership

An isolated candidate replaced the two boundary checks in
`CompilerLocalFlow.has:entries:` with a single search on a prefixed copy. It
measured 86,987,873 instructions versus the current 86,733,067 baseline, a
254,806-instruction regression. It was not promoted or semantically/resource
qualified (`/tmp/oxide-flow-framed-cost.json`).

## Reusing the local-flow worker

An isolated candidate reuses one `CompilerLocalFlow` object across bytecode
frames. It measured 86,717,951 instructions versus the matching 86,733,067
baseline, saving 15,116 while remaining 6,717,951 over budget. It was not
promoted or checked for resource and semantic equivalence; evidence is
`/tmp/oxide-reuse-flow-cost.json` and `/tmp/oxide-reuse-flow.oox`.

## Conditional `try` scan stops

An isolated candidate selects a shorter call-validation stop set when the
token stream contains no `try` token. The current compiler-body diagnostic
increased from 86,731,629 to 87,272,586 instructions, a regression of 540,957;
both exceed the unchanged 80 million limit. The candidate was not promoted or
semantically qualified. Evidence: `/tmp/oxide-try-stops-cost.json` and
`/tmp/oxide-try-stops-candidate.oox`.

## Early flow-row projection

Discarding rows beginning `p`, `c`, `g`, `n` or `b` before parsing their operation
preserves 1,788 bytecode graph/diagnostic comparisons and reduces the isolated
4,096-row pressure case from 278,647 to 159,863 instructions. Full compiler-body
measurement instead increases to 86,853,516, a 293,768 regression against the
86,559,748 control with identical build settings. It is rejected and unpromoted.
Native-profile test scaffolding was drafted but not run; it is not qualification.
Evidence: `build/verification/rejected-early-flow-projection/`.

These are historical measurements, not the current release work queue.

## Larger JSON buckets and a direct flow input loop

A disposable native JSON index expansion from 64 to 256 buckets completes the
full target at 86,356,534 instructions, saving 203,214 against the qualified
86,559,748 control. It adds roughly 769 KiB of static container storage. It was
not promoted or semantically qualified; the small gain does not justify that
memory cost by itself.

Replacing the flow parser's per-row negation-method call with a local scanning
flag passes 1,580 graph/diagnostic comparisons and 36 comparisons in each native
profile. The isolated interpreter pressure case drops from 248,189 to 236,195
instructions, but the full target saves only 73,332 (86,486,416 total). It remains
unpromoted; the compiler source is unchanged. Candidate sources, tests and
diagnostics are retained in `build/verification/deferred-small-index-and-loop/`.
Do not repeat either experiment from isolated cost assumptions.

## Member registration indexes

A per-record JSON index raises the complete native entry workload from
87,523,798 to 87,751,000 instructions (227,202 worse). It is rejected and
not promoted. A subsequent source-coherence correction was not measured;
the measured result must not be attributed to that corrected variant.

A length-bucket variant could not be measured: compiling its instrumented
diagnostic C exceeded the existing 600-second native build deadline. This is
an inconclusive experiment, not an admission failure or a performance result.
Neither candidate received semantic/native conformance qualification. The
qualified compiler remains unchanged at SHA-256
`247aa4d544e51bcf57ee83b2ef6b0b9204c5c7f6e6c7312b301b1876e362a1c1`.
Do not repeat these index constructions without a materially different design.
Candidate sources, measurement and timeout evidence are retained under
`build/verification/rejected-member-index/`. The diagnostic/profile test suite
passes all 26 tests. No package or release qualification is claimed for these
unpromoted experiments.

## Early row-prefix filtering in flow graph parsing

Adding an opcode-first-character filter before parsing projected instruction
rows preserves 1,580 graph comparisons and optimized/sanitizer native results.
It nevertheless raises full native work from the direct-condition/queue
candidate's 89,160,850 to 89,664,357 instructions, a 503,507 regression.
This extra filter is rejected and not promoted. The existing local-name scan's
separate prefix filter is unchanged. Evidence:
`build/verification/rejected-flow-row-prefix/`.

## Punctuation-driven call scanning

Scanning call punctuation instead of all identifiers preserves 3,456 observations
across diagnostic flags, scope state, cursor positions and predecessors. Full
native work nevertheless increases from 89,443,352 to 90,958,666 instructions,
a 1,515,314 regression. The extra cursor tracking outweighs skipped identifiers.
This candidate is rejected and not promoted. Evidence:
`build/verification/rejected-punctuation-scan/`.

## Straight-line local-flow specialization

A separate path for branch-free frames increased the full workload from
90,043,319 to 90,488,885 instructions. An independent comparison first caught a
missing JSON-key guard for unknown local reads. The corrected path passes 2,360
diagnostic/resource-boundary comparisons; it has not been measured in native
profiles or promoted. The initial regression does not justify adding this path
to the compiler. Evidence: `build/verification/rejected-linear-flow/`.

## Always append a terminator for canonical name lookup

Removing the existing trailing-LF byte-view check simplifies the lookup but
increases full native work from 90,043,319 to 90,570,050 instructions, a
526,731-instruction regression. The isolated candidate completed successfully
but is rejected and was not promoted. Evidence:
`build/verification/rejected-name-framing/`.

## Linked-call policy consolidation

A look-ahead/offset version of combined unknown-function and unsupported-call
scanning matches 588 diagnostic/cursor comparisons but raises native work from
93,936,921 to 94,519,239 instructions (582,318 worse). It is rejected; evidence:
`build/verification/rejected-linked-policy-lookahead/`.

A single-cursor version consumes dotted members directly: those identifiers
are excluded from unknown-function detection by their preceding dot. It retains
unknown-function diagnostic priority and restores the original unsupported-pass
cursor endpoint. All 588 comparisons match, including simultaneous failures,
malformed members, predecessor keywords, CRLF and NUL/Unicode tokens. Complete
native work falls to 93,735,099 (201,822 fewer), still 13,735,099 over admission.
This candidate is deferred for combined work, not promoted or self-reproduction
qualified. Its focused test and frozen two-pass oracle remain available;
evidence is in `build/verification/deferred-linked-policy-fusion/`.
The current compiler's `linkedCallPolicy` method is byte-for-byte identical to
the archived candidate method; do not reapply it as a separate optimization.
This method comparison alone does not qualify the archived candidate as a whole.

## Scope span instead of collection

Replacing whole-scope TokenBuffer collection with an immutable TokenCursor view,
`advanceUntil` and a final consumed-prefix capture preserves all 468 scope,
cursor and initializer-cache comparisons. It nevertheless raises the complete
native workload from 93,936,921 to 95,023,772 instructions (1,086,851 worse).
The extra cursor/prefix work outweighs removed collection work. The candidate
and test were removed from active sources. Evidence:
`build/verification/rejected-scope-span/`. Do not retry this scope-span design
based on the lower isolated host-instruction count; current compiler source
remains at the qualified release-focus checkpoint.

The earlier isolated initializer-preview experiment was rejected. A fresh
unchanged compiler measures 98,729,754 instructions against the ordinary
80-million limit. Replacing four initializer lookups and a buffer with a
cursor-prefix preview raises the complete workload to 98,878,304 (148,550 worse).
Both still fail ordinary admission. The working-tree compiler and producer are
unchanged; candidate self-reproduction and semantic qualification were not
claimed. Evidence is in `build/verification/rejected-scope-preview/`. Do not
repeat this preview construction from an isolated helper-cost assumption.

Removing eager false entries from the flow visited map was also rejected:
the actual native entry fails with `JSON field missing` before reaching the
instruction budget. JSON Bool reads require a present, correctly typed field;
absence cannot stand for false. The mutation and refusal log are retained in
`build/verification/rejected-sparse-flow-seen/`. Keep eager initialization unless
all reads are deliberately changed and the resulting full workload is measured.

The complete presence-set variant was subsequently measured: removing false
initialization and changing every visited Bool read to `has:` preserves all 92
graph/state comparisons, including both state modes and instruction boundaries.
It nevertheless raises complete native work to 99,223,020 instructions, 493,266
worse than the fresh 98,729,754 baseline. It is rejected; the compiler remains
unchanged. Evidence: `build/verification/rejected-flow-presence-set/`. Do not
retry sparse visited storage without a different measured dispatch design.

An earlier first-row name comparison is retained for combined work in
`build/verification/deferred-early-name-row/`. All 1,800 differential cases match;
the complete candidate workload drops from 98,729,754 to 98,517,070 instructions
(212,684 fewer, 0.22%). Ordinary admission still fails. This modest isolated
saving does not justify a broad qualification cycle: the working-tree compiler
and producer remain unchanged, and candidate self-reproduction is unverified.
The current `hasDeclaredName` method is byte-for-byte identical to that
candidate's method, so it must not be reapplied as a separate optimization.
Reuse the candidate when combining a larger measured lookup/pass reduction.
# Additional deferred compiler probes

Unpromoted diagnostic-only probes also tested a known-prefix local-read filter
(86,377,646 instructions, saving 182,102) and marking only declared native object
fields during tracing (86,522,214, saving 37,534). Neither cleared the unchanged
80-million admission limit, and neither received semantic qualification or was
promoted into product sources. Their inputs and reports are retained under
`build/verification/deferred-small-index-and-loop/`.

# Empty local-flow membership shortcut

An isolated candidate returned `false` immediately from `CompilerLocalFlow.has`
when the entries string was empty. The source-bound compiler-body diagnostic
measured 87,779,807 instructions versus the 87,608,659 baseline, an increase of
171,148. Both exceeded the unchanged 80,000,000 instruction limit and produced
valid diagnostic reports. The candidate was not retained. Evidence:
`/tmp/oxide-empty-flow-cost.json` and `/tmp/oxide-literal-result-cost.json`.

# Return validation caller attribution

The source-bound caller profile attributes all 3,280,970 instrumented ticks in
`NativeMessageReturnCheck.validate` to `NativeMessageReturnCheck.check`. This
does not distinguish individual messages or internal operations and therefore
does not identify a specific safe optimization. The profile is diagnostic only:
`/tmp/oxide-return-validation-caller.json`.

# Skip class lookup for known linked functions

An isolated candidate skipped the class-name scan when linked call validation
had already found a function. The source-bound compiler-body diagnostic took
88,293,820 instructions versus 88,284,687 for the current source, an increase
of 9,133; both failed the 80 million instruction budget. The candidate was not
retained (`/tmp/oxide-linked-call-skip-cost.json`).

