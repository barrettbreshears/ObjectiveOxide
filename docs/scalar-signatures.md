# Language VM signature validation

`ScalarVm` validates canonical function signature type text before running the
module entry. `ScalarSignatureTypes` implements the grammar in Objective Oxide
using an iterative cursor, preserving the existing call-depth limit.

Types use ASCII identifiers, optional `&` or `&mut ` qualifiers and nested generic
arguments separated by exactly `, `. Keywords, extra whitespace, empty generic
arguments and trailing text refuse. Types are limited to 4,096 UTF-8 bytes and
32 generic nesting levels. Metadata is limited to 32,768 UTF-8 bytes and 256
parameters. Empty parameter rows, a trailing newline and carriage returns refuse.
The result `()` denotes no result; it is not a parameter type.

Focused tests compare 659 type strings with the reference parser and exercise
28 module loader cases, reusing the VM on a valid module after every case.
Source, bytecode, optimized native and sanitizer profiles pass. Native builds
retain the existing 80-million instruction budget.

The current-source compiler pipeline also passes 112 checks across optimized
and sanitizer profiles, plus eight retained-tool executions. Retained producer:
`build/verified-pipeline-QjZg5q`, receipt
`d68058aa73fe6f3e8ad8cf8dba36645b8b327069020ee8f39f805ab8d105584c`.
Local package build passes for 243 sources and four models. Three existing Bytes
regression tests and 30 diagnostic/profiler tests pass.
All 413 package tests pass with zero failures.
Native package verification reproduces all 243 bytecode artifacts, totaling
30,834,734 bytes per profile. Both optimized and sanitizer coordinator/publication
checks and ten refusal checks pass. This check does not lower and execute every
application artifact. Evidence is under `build/verification/scalar-signatures/`.
Fresh admission remains 138/146 with the same eight budget failures. The read-only
release audit is 19/29: seven existing failures plus three stale release inventory
counts after adding the helper (242 recorded versus 243 built). No production
gate closes, and the release metadata has not been refreshed.

This validates type syntax, not value compatibility or generic arity.
`Function.invokeAs`, `Function.invokeAsElse`, argument/result value guards and
explicit-failure-only recovery remain open. Default CLI migration and supported
platform release qualification also remain open.
