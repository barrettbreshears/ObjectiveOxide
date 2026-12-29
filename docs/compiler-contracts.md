# Compiler conformance worklist

Each row tracks one contract. **Passed** marks an execution check with the
[pinned compiler and producer](next-chats-todo.md#dispatch-and-fields).
**Diagnostic matched** requires matching text after removing the command's
error prefix. **Refusal checked** requires the specific native reason when
wording differs. **Boundary checked** covers the indicated limit or policy.
The [comparison script](../scripts/compiler-contracts.mjs) also records
open differences in the syntax, dispatch and ownership suites.

The two commands agree on 72 of 75 admission decisions. Both admit 20
programs and reject 52. Of the 52 refusals, 35 have matching reasons,
seven require a specific native reason and ten still have differing
diagnostics. S11, S15 and S19 differ because the two commands select
sources differently.

The phase 1 ABI harness is `harnesses/compiler-bootstrap-package-plan.ooxh`.
The script reports differences even when all its assertions pass. It checks
the expected reference decision and records native output without treating a
known gap as the desired behavior.

## Reproducing the comparison

Build the reference executable and regenerate the seed compiler and driver C
as in the [platform workflow](../.github/workflows/server-platforms.yml).
Each comparison runs Rust `typecheck-set`
on an explicit list and the verified pipeline's `bytecode` command on an
entry rooted in a fresh directory. It records fixture and reference executable
hashes, refusal text and emitted functions. The two commands have different
scopes. They cannot establish run-time parity, package admission, C lowering
or Linux support.

```sh
cargo build --locked --release --manifest-path bootstrap/engine/Cargo.toml
node scripts/native-compiler-pipeline-smoke.mjs --retain-local-build > build/native-compiler-pipeline-verification.json
build=$(node -p "require('./build/native-compiler-pipeline-verification.json').localBuildArtifacts.directory")
receipt=$(node -p "require('./build/native-compiler-pipeline-verification.json').localBuildArtifacts.receiptSha256")
shasum -a 256 compiler/ooxc.oox runtime/source-syntax.oox bootstrap/engine/src/{lexer,parser,imports,runtime}.rs
node scripts/compiler-contracts.mjs --local-build "$build" "$receipt" diagnostics
node scripts/compiler-contracts.mjs --local-build "$build" "$receipt" semantics
node scripts/compiler-contracts.mjs --local-build "$build" "$receipt" syntax
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- lexer::tests:: parser::tests:: imports::tests:: source_syntax_tests:: compiler_typechecks_import_graph compiler_typechecks_linked_sources compiler_rejects_unlinked_source_symbol
```

## Capture refusals

The `diagnostics` suite requires ten specific refusals. Each command must
exit 1 with empty stdout. The comparison removes the temporary directory
from the reference path and checks the native stderr byte for byte against
the remaining diagnostic with its `native-error: ` prefix and a final LF.
The larger suites enforce the same assertions for these rows. All ten
refusals matched. The diagnostic report has SHA-256
`e148806022898065108ecf21b9aeb9e321ee73bd27ff9eb525d06773232a4c31`.

The [capture worker](native-source-imports.md#capture-diagnostics) reports a
logical path and a one-based line and column for syntax errors. An import
cycle identifies the active source. A refused capture publishes no artifacts.
The launcher tests cover `bytecode`, `compile`, `build`, `run` and `serve` with
a malformed nested import. File open and UTF-8 errors remain open.

## Semantic refusals

The `semantics` suite requires 32 specific refusals before publication.
The native command must exit 1, write nothing to stdout and print
`compiler-error`, LF, the expected reason and a final LF on stderr.
Twenty-five reasons match Rust exactly. The other seven use the native wording
for the function, protocol or local that caused the failure. The dispatch
and ownership suites enforce the same assertions. The semantic report
has SHA-256
`82a9c37af7c73ab67e27354aa6ef3ed90192155fab9a5170744860269cf58822`.

The [captured body tests](../bootstrap/engine/src/compiler_capture_tests.rs)
also exercise forward declarations, nested types, imported signatures,
reversed borrow order, nested calls and field roots. Two fields on one
owner conflict when a borrow is exclusive. Distinct owners can be borrowed
in the same call. Tests also cover message sends and initializers, typed
receivers, aliases, field assignments and completion callbacks.

## Execution checks

Use the same local build and receipt as above. For a fresh build, follow
the [native regeneration workflow](../.github/workflows/server-platforms.yml)
and use the directory and receipt printed by
`native-compiler-pipeline-smoke.mjs --retain-local-build`.

```sh
node --test scripts/compiler-execution.test.mjs
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib compiler_bytecode_strings_decode_escapes_like_the_reference_lexer
node scripts/compiler-contracts.mjs --local-build "$build" "$receipt" execution
```

All 20 cases passed. The [runner](../scripts/compiler-execution.mjs) checks
the explicit source set, emitted constants, definitions or calls and exact
stdout from `run`, `vm`, `vm-bootstrap` and two native builds. It lowers the
same bytecode it inspects and compiles the resulting C at `-O2` and at `-O1`
with AddressSanitizer and UndefinedBehaviorSanitizer. Both executables run
without grants. A nonzero exit, signal, stderr or changed output byte fails
the check. The report includes both S12 orders and has SHA-256
`b2175274d7c01bd812a66dbe97d0efbcdc147b7136794bd27ec1eea4ff6b65a5`.

Eight of the cases exercise ownership and control flow. B17 exposed a
reference VM bug. Its single local map per call let the branch value
replace the outer binding. Bytecode now saves a shadowed binding at the
declaration and restores it at block exit. The branch prints `y` and the
next statement prints `x`.

The original S18 fixture contained two backslashes. A single backslash
before `q` exposed a lowering failure. Objective Oxide decodes an unknown
escape to the character after the backslash. Bytecode stores JSON strings,
so passing the spelling through could also silently change `\b`, `\f` or
`\u0041`. The compiler now handles escape pairs when emitting inline
strings and pooled constants. Lexical tokens and import handling stay
unchanged.

## Syntax, imports and linked sets (OOX-67)

The 36 Rust tests passed, including the language-owned SourceSyntax and import
graph comparisons. The syntax report for these 19 cases had SHA-256
`d1a2d4ed733e5faa408e3054c7d486a470a12ff7903883a0cff5d18695b84221`.
**Capture** means the only native diagnostic was
`native-error: compiler pipeline stage failed: capture`. No path, reason or
location survived. **Both** means both commands admitted the input.

| Test | Reference and native observation | Follow-up for this test |
| --- | --- | --- |
| S01 | Unicode and escaped controls, both | **Passed**. The string constant and UTF-8 output match `雪`, LF, CR and the final LF (`e99baa0a0d0a`). |
| S02 | Unexpected character at 1:13 | **Diagnostic matched** for `@` in main.oox. |
| S03 | Signed maximum, both | **Passed**. Both the constant and output contain exactly `9223372036854775807`. |
| S04 | One above signed maximum rejected at 1:21 | **Diagnostic matched** for `9223372036854775808`. |
| S05 | Unterminated string at 1:21 | **Diagnostic matched** at the opening quote. |
| S06 | Missing semicolon at 1:24 | **Diagnostic matched** with the expected delimiter. |
| S07 | Truncated block at 1:24 | **Diagnostic matched** for the missing expression at EOF. |
| S08 | Missing import, capture | Return both logical importer and missing path. |
| S09 | Two-file cycle | **Diagnostic matched** at the active source `main.oox`. |
| S10 | Direct import, both, one emitted answer function | **Passed**. The linked call prints `42`. |
| S11 | Undeclared sibling refused by Rust, directory grant admitted it natively | Check the same exclusion under the package manifest before comparing the two policies. |
| S12 | Diamond, both, one shared definition | **Passed**. Both orders reproduce identical bytes on repeat. Definitions follow shared, left, right, main or shared, right, left, main. Each prints `once`. |
| S13 | Imported lexical error at lib.oox 1:16 | **Diagnostic matched** in the imported file. |
| S14 | Malformed parent after missing import | **Diagnostic matched** at main.oox 1:35 before any child read. |
| S15 | Explicit set resolves an unimported helper, rooted command refuses | **Boundary checked**. The native compiler reports `unknown linked function helper`. Explicit linked-set support remains open. |
| S16 | Invalid UTF-8 refused, capture | Preserve byte offset and validation order. |
| S17 | Parent escape outside the declared set refused, capture | **Boundary checked** with an existing parent library. The generic native refusal hides the physical parent. Package wording still differs. |
| S18 | Unknown escape admitted by both | **Passed**. `a\q` prints `aq`, `a\\q` prints `a\q` and `\b\f\/\u0041\雪` prints `bf/u0041雪`. |
| S19 | Duplicate main in a Rust set, native import retains one main | Test separate set and library-entry policies with the same two files. |

The following boundary checks passed in the reference suite. The native
[collector tests](../scripts/native-source-collector-smoke.mjs) exercise the
limits below under the standard compiler profile.

| Test | Reference test | Native test and remaining check |
| --- | --- | --- |
| S20 | `source_syntax_enforces_own_limits_and_recovers` | **Boundary checked** for 128 nested type names and refusal at 129. Block and message nesting can hit the host call limit earlier. |
| S21 | `depth_and_source_count_limits_accept_exact_boundaries` | **Boundary checked** for a 128-file chain in dependency order and refusal at 129 files. |
| S22 | `canonical_aliases_do_not_consume_extra_source_slots` | Check alias slot accounting in `native-package-imports-smoke.mjs`. |
| S23 | `total_byte_budget_counts_deduplicated_sources_once` | **Boundary checked** for a diamond admitted at 159 bytes and refused at 158. |
| S24 | `compiler_typechecks_linked_sources` | **Passed**. The two `examples/cross-file-*.oox` sources produce a linked `SharedButton` and `makeTitle`. Rendering prints `Shared`. |
| S25 | `source_syntax_matches_rust_grammar_and_publishes_imports_atomically` | **Boundary checked** at every prefix of the same program. All incomplete declarations returned an empty source list. |
| S26 | `source_syntax_enforces_own_limits_and_recovers` | **Boundary checked** with a flat stream of semicolons. At 262,144 tokens parsing reports a grammar error. Token 262,145 triggers the limit. |

## Types, signatures and dispatch (OOX-68)

On the [same inputs](#reproducing-the-comparison), all 24 selected Rust tests
passed. The dispatch report SHA-256 was
`ee8cbfb6d7d04fd415c77a592de5f8039ba9be2a07bc39cadf4fcd9ea08d7d47`.
All 32 dispatch decisions agree. **Refuse** means both commands rejected
the input. **Emit** means Rust accepted the input and the native command
produced bytecode. Seven programs were admitted. Of the 25 refusals,
13 diagnostics match Rust, five use the expected native wording and seven
have other differences. Execution is checked separately.

```sh
node scripts/compiler-contracts.mjs --local-build "$build" "$receipt" dispatch
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- compiler_rejects_constructor_argument_type compiler_rejects_function_argument_type compiler_rejects_message_argument_type compiler_rejects_missing_protocol compiler_rejects_protocol_message compiler_rejects_result_with_wrong_arity compiler_rejects_type_arguments compiler_rejects_unknown_ compiler_typechecks_typed_message_return compiler_accepts_matching_protocol compiler_typechecks_result_ compiler_rejects_return_type_mismatch compiler_rejects_untyped_job compiler_rejects_job_callback_ compiler_linked_message_return_types_and_recovery
```

| Test | Contract and outcome | Single follow-up |
| --- | --- | --- |
| T01 | Generic Result success, emit | **Passed**. The caller reads `ok` from a typed result instead of the fallback. |
| T02 | Result arity one, refuse | **Diagnostic matched** for the missing error type. |
| T03 | Parameterized String, refuse | **Diagnostic matched** for the non-generic type. |
| T04 | Unknown field type, refuse | **Diagnostic matched** for the undeclared type. |
| T05 | Missing function, refuse | **Refusal checked** for an unresolved named call. |
| T06 | Missing function argument, refuse | Match expected and actual counts and spelling. |
| T07 | Wrong function argument kind, refuse | Normalize the expected and actual type diagnostic. |
| T08 | Wrong second static argument, refuse | Qualify the second String.concat argument location. |
| T09 | Extra Clock.now argument, refuse | Align zero-arity static diagnostics before capability checks. |
| T10 | Constructor given a number for a string, refuse | **Diagnostic matched** for the positional initializer parameter. |
| T11 | Unknown message, refuse | **Diagnostic matched** for a selector missing from the receiver class. |
| T12 | Incorrect message argument kind, refuse | **Diagnostic matched** for the selected method's parameter. |
| T13 | Typed message result, emit | **Passed**. Sending `title` to the receiver returns `ok`. |
| T14 | Wrong function return type, refuse | Match the expected and actual return diagnostic. |
| T15 | Missing protocol requirement, refuse | **Refusal checked** for the missing method. |
| T16 | Wrong protocol parameter type, refuse | **Refusal checked** for incompatible parameters on `set:`. |
| T17 | Matching protocol, emit | **Passed**. The conforming class receives `set:` and prints the supplied `received` argument. |
| T18 | Unknown protocol, refuse | **Refusal checked** for the missing protocol and claiming class. |
| T19 | Zero-argument completion callback, refuse | **Diagnostic matched** for a named callback with no job parameter. |
| T20 | Unsupported lambda syntax | **Diagnostic matched** for the vertical bar at 1:21. |
| T21 | Nested static Number calls, emit | **Passed**. The two nested `Number.add` calls print `6`. |
| T22 | Wrong second message label, refuse | **Diagnostic matched** for `draw:z:` on a class implementing `draw:y:`. |
| T23 | Local Result literals, emit | **Passed**. The same typed consumer prints `1` on success and `missing` on error. |
| T24 | Unknown static operation, refuse | Include the requested function in the unsupported-call diagnostic. |
| T25 | Field on a Number, refuse | **Diagnostic matched** for the field name and scalar type. |
| T26 | Borrowed argument returning an owned copy, emit | **Passed**. The result prints `borrowed-value` after the owner returns and 66,000 temporary concatenations force collection. |
| T27 | Unknown function parameter type, refuse | **Diagnostic matched** even on an uncalled function. |
| T28 | Extra protocol label, refuse | **Refusal checked** for the missing exact selector `set:`. |
| T29 | Numeric condition, refuse | Align the condition type diagnostic with Rust. |
| T30 | Empty non-Unit function, emit | Reconcile the unused function with `compiler-missing-return.ooxh` for main. |
| T31 | Wrong field assignment type, refuse | **Diagnostic matched** for a string assigned to a numeric field. |
| T32 | Job without a type argument, refuse | **Diagnostic matched** for the missing payload. |

See [Result and try](native-result-gap.md) for propagation and nonliteral
inference. None of these probes exercises a live job or provider.

## Ownership and control flow (OOX-69)

The [ownership rules](language/types-and-ownership.md) describe moves of
owned values and aliasing constraints for borrowed ones. On the same source
snapshot, 15 selected Rust tests passed. The 24 paired probes produced
report SHA-256 `d62e6fdbcd22e0f1ef18e54fc128b485525c580c61c7e1d02ec82210560b6c91`.
The commands agree on all 24 decisions. Thirteen ownership diagnostics
match Rust. The two scope errors retain native wording. Both commands
rejected the lambda syntax, and all eight admitted programs passed the
execution checks.

The [ownership pass](native-source-imports.md#preparation-handoff) covers
direct bindings, field roots, branch joins and reassignment. Named calls,
resolved message sends and initializers now use the same checks for moves
and overlapping borrows. A local assigned a known message result retains
its type for subsequent moves. Arbitrary field projections, indirect calls
and operations whose return types cannot be inferred remain open.

```sh
node scripts/compiler-contracts.mjs --local-build "$build" "$receipt" ownership
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- compiler_rejects_a_borrow compiler_rejects_field_assignment_move compiler_rejects_let_assignment_move compiler_rejects_move_after_use compiler_rejects_mutable_borrow compiler_rejects_passing_a_borrowed compiler_rejects_return_move compiler_rejects_returning_a_borrowed compiler_rejects_storing_a_borrowed compiler_rejects_value_used_after compiler_allows_immutable_borrow borrowed_callbacks_preserve_owners borrowed_owning_fields borrowed_scalars_can_be_copied checked_callbacks_preserve_mutable
```

| Test | Ownership or flow rule and outcome | Single follow-up |
| --- | --- | --- |
| B01 | Owning call moves String, refuse | **Diagnostic matched** on the first read after the call. |
| B02 | Local assignment moves String, refuse | **Diagnostic matched** on the original local. |
| B03 | Storing in a field consumes ownership, refuse | **Diagnostic matched** after the field store. |
| B04 | Shared borrow preserves owner, emit | **Passed**. The callee and owner both print `owner`. |
| B05 | Shared and exclusive argument alias, refuse | **Diagnostic matched** for an exclusive borrow after a shared one. |
| B06 | Two exclusive aliases, refuse | **Diagnostic matched** for the second exclusive borrow. |
| B07 | Two shared aliases, emit | **Passed**. Both shared arguments print `x`. |
| B08 | Returned borrowed string, refuse | **Diagnostic matched** on the borrowed return. |
| B09 | Borrow forwarded to owner, refuse | **Diagnostic matched** at the owning parameter. |
| B10 | Borrow stored in object, refuse | **Diagnostic matched** on the escaping field write. |
| B11 | Conditional borrow escape, refuse | **Diagnostic matched** when returning a potentially borrowed local. |
| B12 | Move on true path, refuse | **Diagnostic matched** despite the implicit empty else. |
| B13 | Move on false path, refuse | **Diagnostic matched** after an else-only move. |
| B14 | Read after returning a moved string, refuse | **Diagnostic matched** on the unreachable read. |
| B15 | Number copied, emit | **Passed**. Original and copy both print `1`. |
| B16 | Borrowed Number returned by value, emit | **Passed**. The returned copy prints `7` after the original changes to `8`. |
| B17 | Shadowing inside a branch, emit | **Passed**. The inner and restored outer bindings print `y` then `x`. |
| B18 | Move in a zero-trip loop, refuse | **Diagnostic matched** on the read after the loop. |
| B19 | Reinitializing a moved binding, emit | **Passed**. The replacement prints `new` and the moved value prints `x`. |
| B20 | Sequential mutable borrows, emit | **Passed**. Each call and the owner print `x`. |
| B21 | Branch local read outside block, refuse | **Refusal checked** for the out-of-scope binding. |
| B22 | Named function accesses caller local, refuse | **Refusal checked** for an implicit capture. |
| B23 | Return from loop body, emit | **Passed**. Output contains `inside` then `returned` with no fallthrough. |
| B24 | Unsupported closure with free variable | **Diagnostic matched** for the vertical bar at 1:34. This case supplies no closure lifetime evidence. |

For callbacks, `borrowed_callbacks_preserve_owners_and_reject_owning_targets_before_body`
and `checked_callbacks_preserve_mutable_nominal_identity_and_reborrow` passed
in the reference suite. Under OOX-86, repeat the owning-target refusal before
the callback body and independently check mutable receiver identity across
a reborrow. Keep both native qualifications open.

## Package applications (OOX-70)

The [application audit](native-applications.md) requires compiler admission,
byte-for-byte reproduction, C lowering, linking and a positive execution
fixture for all 146 entries. The [16 provider examples](providers/README.md#native-application-fixtures)
also check refusal without a fixture grant. Three [nested compiler
drivers](native-applications.md#nested-compiler-limits) exercise bounded
children successfully and separately probe the complete compiler inside
`ScalarVm`. Those full compiler runs hit resource limits.
