# Compiler dictionary presence

Function-parameter lookup/indexing and local-initializer collection now query
their existing JSON dictionaries for key presence instead of scanning parallel
newline-delimited name tables. The tables are still maintained, so observable
compiler metadata is unchanged. Missing function results remain cached, empty
values count as present, the first function declaration wins, and repeated local
declarations retain the existing ambiguous-initializer behavior. Parameter
lookup keeps its newline/carriage-return fallback before consulting the cache.

A frozen name-scan oracle compares 723 outputs and metadata snapshots across
64 declarations, duplicate functions, nested local shadowing, prefix-confusable
names, missing/empty signatures, malformed query names, repeated lookup and
three source generations on reused compiler objects. The fixture uses 1,881,510
VM instructions versus 1,895,706 for the former scans. All 268 active compiler
tests pass (23 ignored). Compiler/backend bytecode and C reproduce exactly;
the executable pipeline passes 112 checks plus eight retained executions.

The current-source native compiler-body diagnostic measures 119,469,953
instructions, down 202,280 from the private-secret checkpoint. It remains
39,469,953 over the unchanged ordinary limit. Entry acceptance remains 134/142
with eight budget failures. Entry policy checks are not full typechecking.
This improvement does not establish production readiness or migrate the
default Rust-backed command path.

Package verification passes all 411 tests and 434 native message checks. Both
optimized and sanitizer native package profiles reproduce 238 artifacts, with
ten refusal checks. Build, benchmarks, security, editor metadata and six local
server requests pass. Release audit remains 21/29; formatting reports 18 files.
Source-bound reports and snapshots are retained in
`build/verification/compiler-scope-presence/`. No installation, deployment,
live-provider call or persistent image export was performed.
