# Canonical name lookup views

Canonical declaration-name lookup now compares the first logical row directly.
For remaining lookups, it inspects the final UTF-8 byte through the existing Bytes
view. LF-terminated records go directly to the existing framed substring search;
unterminated records still receive the appended LF used by the former algorithm.
Empty/multiline names and CR-containing names or records retain the cursor fallback.

This avoids copying an already-terminated record list. Its original pointer/owner
also lets the native String search cache reuse repeated interior/missing results.
No new host primitive, cache, capability or resource limit was introduced.

The compiler-artifact roundtrip also exposed missing language-owned ScalarVm
dispatch for the existing `Bytes.fromUtf8`, `Bytes.length` and `Bytes.at`
operations. ScalarVm now retains UTF-8 bytes as a tagged immutable string and
validates operand types and byte-index bounds before access. This representation
currently covers UTF-8-derived bytes only; it does not establish complete Bytes
or runtime conformance. Focused tests exercise both reference execution paths,
including NUL, CR/LF, multibyte Unicode and signed index extremes.

Two less effective candidates were measured before promotion. Exact-row cursor
lookup regressed compiler-body work to 113,337,902 instructions and was rejected.
An initial buffer-preserving variant reached 99,343,768. The selected first-row
variant measured 99,059,341 versus the accepted 99,883,181 baseline, saving 823,840
(0.82%), including its own source-analysis cost. This pilot is recorded separately
from the final measurement with the fresh producer below.

The fresh self-reproduced producer measures 99,061,418 instructions: 821,763
fewer than the prior checkpoint (0.82%), still 19,061,418 over the ordinary
80,000,000 limit. Its 2,077-instruction difference from the virtual pilot is
retained explicitly rather than treating pilot output as final evidence.
Entry acceptance remains 138/146. All 285 active compiler tests pass (23 ignored),
including the repaired compiler-artifact roundtrip; 434 native message checks
and nine profiling-tool tests pass. Exact bootstrap passes 112 checks and eight
retained executions. These results do not close the production gates.

Package verification passes 413 tests. Both optimized and sanitizer native package
profiles reproduce all 242 artifacts (29,505,047 bytes) and pass ten refusal
checks. Build, benchmarks, security/editor checks and six local server requests
pass. This verifies artifact reproduction, not native execution of every
application or migration of the default CLI.

The final release audit remains 21/29: six release metadata fields, runtime
boundary evidence and installation consistency fail. Formatting retains 19
existing failures. Installation/deployment were not performed. These remain open
qualification requirements, not waived checks.

The frozen former implementation and independent row model agree across 24,360
cases, including blank rows, CRLF, final bare CR, NUL, Unicode, duplicate records,
prefix confusables and unterminated final rows. Optimized and sanitizer native
tests compare 144 boundary pairs each. After warm-up, 192 repeated first/last/
missing queries use 40,613 candidate instructions versus 1,501,312 reference
instructions in each native profile. That focused workload does not establish the
full compiler saving. Historical wrapper tests retain their prior implementation;
these new tests exercise the production lookup.

Evidence is retained in `build/verification/compiler-name-view/`. All four
[production gates](finish-plan.md) remain the definition of finished.
