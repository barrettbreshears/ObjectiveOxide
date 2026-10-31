# Local native entry sweep

The native scalar-storage checkpoint remains at 107/142 accepted entries and
35 instruction-budget failures. Both graph-policy profiles pass eleven checks.
Current evidence: `build/verification/native-json-scalars/`.

The compiler string-span checkpoint remains at 107/142 accepted entries and
35 instruction-budget failures. Both graph-policy profiles pass eleven checks.
Current source-bound evidence: `build/verification/compiler-string-spans/`.

The JSON key-presence checkpoint still accepts 107/142 entries, with the same
35 instruction-budget failures. Both graph-policy profiles pass eleven checks.
Current source-bound evidence: `build/verification/json-key-presence/`.

The flow membership checkpoint still accepts 107/142 entries, with the same
35 instruction-budget failures. Both graph-policy profiles pass eleven checks.
Current source-bound evidence: `build/verification/native-flow-membership/`.

The message-parameter index checkpoint still accepts 107/142 entries, with the
same 35 instruction-budget failures. A paired sampled trace reaches argument
checking; original status, stdout and fatal diagnostic remain identical.
Source-bound evidence: `build/verification/native-message-parameter-index/`.

The native JSON/flow indexing checkpoint remains at 107 accepted entries and
35 instruction-budget failures out of 142 attempts. Both graph-policy profiles
pass eleven checks each. Primitive JSON speedups do not count as additional
accepted entries. Current source-bound evidence:
`build/verification/native-json-flow-indexing/`.

`scripts/native-local-entry-sweep.mjs --local-build DIRECTORY RECEIPT_SHA256`
uses a verified saved staged compiler build without exporting or activating a
persistent compiler image. It compiles the actual package entry graph and
semantic checking tools into private native executables. It does not execute
package applications or call providers.

The native manifest planner determines source membership. Source bytes, the
manifest and verification helpers are captured and checked for changes before
and after native execution. Native source, import and entry graph admissions
must pass before individual entries are checked. Each accepted entry is bound
to the captured source hashes and independently reconstructed dependency order
by the existing entry-results verifier. Duplicate JSON keys are rejected.
Entry processes have a 20-second timeout; resource limits are unchanged.

Failures before entry checking produce `native-local-entry-sweep-failure`, a
nonzero exit status, the failing stage, bounded diagnostic and captured input
hashes. A failure cannot imply entry coverage or full typechecking. Successful
sweeps also retain false full-typechecking and production-acceptance flags.
Temporary executables and source copies are removed on completion or failure.

The first repository run on 2026-10-30 passed manifest planning, source admission
and import admission, then exhausted the compiler instruction budget in
`entry-graph-admission`. It captured 251 inputs. No entry check was reached.
This exposes a package-wide native gate that the 402 focused message checks do
not establish. That result motivated the graph-admission reductions below;
the instruction limit was not increased.
There is no installation, deployment or compiler-image export in this workflow.

Graph admission now reuses the package membership set produced by successful
import admission. Entry roots are selected from that already validated source
order using manifest roles, rather than parsing both source arrays again. Each
entry gets an empty visited membership set while retaining the bounded path-hash
cache. Import scanning constructs each delimiter candidate once, tests closing
delimiters only when the token is not an opening delimiter, and removes an
unreachable negative-depth check after the guarded decrement. Scope, cycle,
depth, source and instruction limits remain enforced.

The updated repository run passes graph admission at the unchanged native
80,000,000-instruction limit and attempts all 142 entry roots: 64 accepted,
43 compiler rejections and 35 process failures. This is complete attempt
coverage, not complete accepted coverage or full typechecking. Native graph
regressions pass 11 checks in each of optimized and address/undefined-behavior
sanitizer builds. They cover diamond imports, deduplication, independent entry
orders, role filtering, cycles, scope violations, malformed delimiters and
same-process recovery after rejection.

After correcting variable/selector argument boundaries in the message checker,
the subsequent sweep accepts 107 entries, has zero compiler rejections, and
retains 35 instruction-budget failures. All original 64 accepted entries remain
accepted. Neither run executes entry applications; these are compiler checks.

Optional `--profile-graph` runs the same graph operation in an instrumented
native executable and verifies identical status, stdout and fatal diagnostic.
On failure it records named frame and instruction counts; instrumentation does
not increase the resource limit or supply acceptance evidence.
`--profile-entry ENTRY` applies the same paired diagnostic to one admitted entry
while retaining the complete repository sweep. It records named frame and tick
counts on failure, verifies identical normal/instrumented results and cannot
select an entry outside the admitted root inventory.

Fresh verification passes all 411 package tests and 935 tooling tests (including
167 focused entry evidence tests). The release audit still has eight failures;
compiler self-reproduction and all 238 package bytecode reproductions pass.
The original failure evidence is under
`build/verification/native-local-entry-sweep/`. Current sweep, graph regressions,
semantic checks, native package publication proof, test logs, release audit and
input-binding rechecks for the graph/selector milestone are under
`build/verification/native-entry-graph/`. After local-flow normalization and a
fresh staged bootstrap, the current results remain 107 accepted and 35
instruction-budget failures. Current source-bound results and paired entry
profiles are under `build/verification/native-flow-normalization/`.
The subsequent bounded frame-word change retains the same 107/35 split; its
fresh bootstrap, sweep, artifact proofs and host-only cost diagnostic are under
`build/verification/native-frame-word-parsing/`. The larger-budget host
diagnostic cannot establish native entry acceptance.
