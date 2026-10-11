# Compiler Budget Optimization

## Latest Verified Snapshot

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
