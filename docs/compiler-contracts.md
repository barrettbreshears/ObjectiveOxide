# Compiler conformance worklist

These are observations on the compiler and reference engine at `9fa6f45` on
macOS arm64. Use the [December producer and compiler hashes](finish-plan.md#admission-evidence).
Each row names an independent follow-up. The [comparison script](../scripts/compiler-contracts.mjs)
contains the paired probes. Boundary rows name separate tests. Keep each open until the named evidence exists.
The phase 1 ABI harness is `harnesses/compiler-bootstrap-package-plan.ooxh`.
The script reports differences even when all its assertions pass. It checks
the expected reference decision and records native output without treating a
known gap as the desired behavior.

## Reproducing the comparison

Build the reference executable first. Each case runs Rust `typecheck-set`
on an explicit list and the verified pipeline's `bytecode` command on an
entry rooted in a fresh directory. It records fixture and reference executable
hashes, refusal text and emitted functions. The two commands have different
scopes. They cannot establish run-time parity, package admission, C lowering
or Linux support.

```sh
cargo build --locked --release --manifest-path bootstrap/engine/Cargo.toml
git diff --exit-code 9fa6f45 -- compiler runtime bootstrap/engine/src oox.pkg ':!bootstrap/engine/src/package_admission_tests.rs'
shasum -a 256 compiler/ooxc.oox runtime/source-syntax.oox bootstrap/engine/src/{lexer,parser,imports,runtime}.rs
node scripts/compiler-contracts.mjs --local-build build/verified-pipeline-Nnby6A 37995f009dc9a35544dd1ee74f819fd6f91c682e6f3e444d52872a4c2d15bf3c syntax
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- lexer::tests:: parser::tests:: imports::tests:: source_syntax_tests:: compiler_typechecks_import_graph compiler_typechecks_linked_sources compiler_rejects_unlinked_source_symbol
```

## Syntax, imports and linked sets (OOX-67)

The 36 Rust tests passed, including the language-owned SourceSyntax and import
graph comparisons. The syntax report for these 19 cases had SHA-256
`1b8852ddc24b1de7f1aacf3bc8fee1377374ad6687873b124c5483b05b86b1c6`.
**Capture** means the only native diagnostic was
`native-error: compiler pipeline stage failed: capture`. No path, reason or
location survived. **Both** means both commands admitted the input.

| Test | Reference and native observation | Follow-up for this test |
| --- | --- | --- |
| S01 | Unicode and escaped controls, both | Compare emitted UTF-8 bytes with the decoded literal. |
| S02 | Unexpected character at 1:13, capture | Carry the offending token and its position through capture. |
| S03 | Signed maximum, both | Check the exact emitted integer. |
| S04 | One above signed maximum rejected at 1:21, capture | Preserve the overflow diagnostic at the literal. |
| S05 | Unterminated string at 1:21, capture | Surface the opening quote location. |
| S06 | Missing semicolon at 1:24, capture | Preserve the expected delimiter. |
| S07 | Truncated block at 1:24, capture | Qualify the first expression failure at EOF. |
| S08 | Missing import, capture | Return both logical importer and missing path. |
| S09 | Two-file cycle, capture | Distinguish an active edge from an already visited source. |
| S10 | Direct import, both, one emitted answer function | Run the linked result and require 42. |
| S11 | Undeclared sibling refused by Rust, directory grant admitted it natively | Check the same exclusion under the package manifest before comparing the two policies. |
| S12 | Diamond, both, one shared definition | Verify deterministic postorder with swapped parent edges. |
| S13 | Imported lexical error at lib.oox 1:16, capture | Retain the imported file location. |
| S14 | Malformed parent after missing import, capture | Show the malformed suffix wins before the first child read. |
| S15 | Explicit set resolves an unimported helper, native emits only main | Require the helper definition in a native linked-set artifact before execution. |
| S16 | Invalid UTF-8 refused, capture | Preserve byte offset and validation order. |
| S17 | Parent escape outside the declared set refused, capture | Qualify root confinement without disclosing the physical parent. |
| S18 | Unknown escape admitted by both | Compare the decoded escape against the reference. |
| S19 | Duplicate main in a Rust set, native import retains one main | Test separate set and library-entry policies with the same two files. |

The following boundary checks passed in the reference suite. Repeat each on
the native path before closing its row.

| Test | Reference test | Native test and remaining check |
| --- | --- | --- |
| S20 | `source_syntax_enforces_own_limits_and_recovers` | Extend `native-source-collector-smoke.mjs` with the 128-frame nesting boundary and recovery. |
| S21 | `depth_and_source_count_limits_accept_exact_boundaries` | Repeat the depth boundary in `native-source-collector-smoke.mjs`. |
| S22 | `canonical_aliases_do_not_consume_extra_source_slots` | Check alias slot accounting in `native-package-imports-smoke.mjs`. |
| S23 | `total_byte_budget_counts_deduplicated_sources_once` | Repeat the one-byte excess probe in `native-source-collector-smoke.mjs`. |
| S24 | `compiler_typechecks_linked_sources` | Compile `examples/cross-file-main.oox` with its shared file. Native bytecode contained SharedButton and makeTitle. Verify linked-set execution. |
| S25 | `source_syntax_matches_rust_grammar_and_publishes_imports_atomically` | Run the same grammar truncations in `native-source-collector-smoke.mjs` and check that no partial imports escape. |
| S26 | `source_syntax_enforces_own_limits_and_recovers` | Repeat token capacity and one-over on the native collector independently of nesting. |

## Types, signatures and dispatch (OOX-68)

On the [same inputs](#reproducing-the-comparison), all 24 selected Rust tests
passed. The dispatch report SHA-256 was
`4c6c1e877323fadc15dc6936a7e67cca9e468eb0f67fe38e1ebac8c848d7b7cb`.
The native command emitted bytecode for 17 reference refusals. These are
front-end differences. Some calls can still fail when lowering or running.
**Reject/emit** means Rust refused and the native command emitted bytecode.
**Refuse** means both refused with different diagnostic text. **Emit** means
Rust admitted the input and the native command produced bytecode.

```sh
node scripts/compiler-contracts.mjs --local-build build/verified-pipeline-Nnby6A 37995f009dc9a35544dd1ee74f819fd6f91c682e6f3e444d52872a4c2d15bf3c dispatch
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- compiler_rejects_constructor_argument_type compiler_rejects_function_argument_type compiler_rejects_message_argument_type compiler_rejects_missing_protocol compiler_rejects_protocol_message compiler_rejects_result_with_wrong_arity compiler_rejects_type_arguments compiler_rejects_unknown_ compiler_typechecks_typed_message_return compiler_accepts_matching_protocol compiler_typechecks_result_ compiler_rejects_return_type_mismatch compiler_rejects_untyped_job compiler_rejects_job_callback_ compiler_linked_message_return_types_and_recovery
```

| Test | Contract and outcome | Single follow-up |
| --- | --- | --- |
| T01 | Generic Result success, emit | Compare the returned payload through OOX-71. |
| T02 | Result arity one, reject/emit | Diagnose the missing error parameter before emission. |
| T03 | Parameterized String, reject/emit | Reject type arguments on a non-generic type. |
| T04 | Unknown field type, reject/emit | Resolve declared field types before storing the class. |
| T05 | Missing function, reject/emit | Diagnose the unresolved callee before output. |
| T06 | Missing function argument, refuse | Match expected and actual counts and spelling. |
| T07 | Wrong function argument kind, refuse | Normalize the expected and actual type diagnostic. |
| T08 | Wrong second static argument, refuse | Qualify the second String.concat argument location. |
| T09 | Extra Clock.now argument, refuse | Align zero-arity static diagnostics before capability checks. |
| T10 | Constructor given a number for a string, reject/emit | Apply initializer parameter types at construction. |
| T11 | Unknown message, reject/emit | Require the selector on the receiver class. |
| T12 | Incorrect message argument kind, reject/emit | Check the selected method's parameter. |
| T13 | Typed message result, emit | Run the receiver and require the expected string. |
| T14 | Wrong function return type, refuse | Match the expected and actual return diagnostic. |
| T15 | Missing protocol requirement, reject/emit | Check presence of the required method. |
| T16 | Wrong protocol parameter type, reject/emit | Compare parameter types after matching the selector. |
| T17 | Matching protocol, emit | Run a call on the conforming class. |
| T18 | Unknown protocol, reject/emit | Reject a missing protocol declaration. |
| T19 | Zero-argument completion callback, reject/emit | Validate callback arity before job creation. |
| T20 | Unsupported lambda syntax, refuse | Preserve the unsupported token and position through capture. |
| T21 | Nested static Number calls, emit | Execute and require 6. |
| T22 | Wrong second message label, reject/emit | Resolve the complete selector including the second label. |
| T23 | Local Result literal, emit | Track both payload and error types through a consumer in OOX-71. |
| T24 | Unknown static operation, refuse | Include the requested function in the unsupported-call diagnostic. |
| T25 | Field on a Number, reject/emit | Refuse field reads on scalar receivers. |
| T26 | Borrowed argument returning an owned copy, emit | Verify the result survives release of the input. |
| T27 | Unknown function parameter type, reject/emit | Validate the signature even on an uncalled function. |
| T28 | Extra protocol label, reject/emit | Require exact protocol selector arity. |
| T29 | Numeric condition, refuse | Align the condition type diagnostic with Rust. |
| T30 | Empty non-Unit function, emit | Reconcile the unused function with `compiler-missing-return.ooxh` for main. |
| T31 | Wrong field assignment type, reject/emit | Check assigned values against declared field types. |
| T32 | Job without a type argument, reject/emit | Enforce the single payload type. |

See [Result and try](native-result-gap.md) for propagation and nonliteral
inference. None of these probes exercises a live job or provider.

## Ownership and control flow (OOX-69)

The [ownership rules](language/types-and-ownership.md) describe moves of
owned values and aliasing constraints for borrowed ones. On the same source
snapshot, 15 selected Rust tests passed. The 24 paired probes produced
report SHA-256 `186e8a7fe25f85ed5bdccb02e5d8eb76f4bfcb5e325489cf4e06552a8c7b4fac`.
The native entry emitted bytecode in all 15 move, borrow and scope refusals.
Eight cases were admitted by both. The lambda syntax failed in both.
These observations concern admission, independent of whether executing
the resulting program would trap.

```sh
node scripts/compiler-contracts.mjs --local-build build/verified-pipeline-Nnby6A 37995f009dc9a35544dd1ee74f819fd6f91c682e6f3e444d52872a4c2d15bf3c ownership
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- compiler_rejects_a_borrow compiler_rejects_field_assignment_move compiler_rejects_let_assignment_move compiler_rejects_move_after_use compiler_rejects_mutable_borrow compiler_rejects_passing_a_borrowed compiler_rejects_return_move compiler_rejects_returning_a_borrowed compiler_rejects_storing_a_borrowed compiler_rejects_value_used_after compiler_allows_immutable_borrow borrowed_callbacks_preserve_owners borrowed_owning_fields borrowed_scalars_can_be_copied checked_callbacks_preserve_mutable
```

| Test | Ownership or flow rule and outcome | Single follow-up |
| --- | --- | --- |
| B01 | Owning call moves String, reject/emit | Reject the first read after the owning call. |
| B02 | Local assignment moves String, reject/emit | Mark the original local moved. |
| B03 | Storing in a field consumes ownership, reject/emit | Propagate the store to the local move state. |
| B04 | Shared borrow preserves owner, emit | Execute and check the owner after return. |
| B05 | Shared and exclusive argument alias, reject/emit | Reject the mutable argument while the shared borrow is active. |
| B06 | Two exclusive aliases, reject/emit | Detect duplicate mutable arguments in one call. |
| B07 | Two shared aliases, emit | Call with both aliases and verify both reads. |
| B08 | Returned borrowed string, reject/emit | Prevent the return from outliving the owner. |
| B09 | Borrow forwarded to owner, reject/emit | Reject the transfer at argument binding. |
| B10 | Borrow stored in object, reject/emit | Refuse the escaping field write. |
| B11 | Conditional borrow escape, reject/emit | Preserve borrow origin when joining the conditional assignments. |
| B12 | Move on true path, reject/emit | Track a possible move across an implicit empty else. |
| B13 | Move on false path, reject/emit | Track the else-only move after the join. |
| B14 | Read after returning a moved string, reject/emit | Preserve Rust's diagnostic in unreachable code. |
| B15 | Number copied, emit | Read both values and compare them. |
| B16 | Borrowed Number returned by value, emit | Verify the copied number after the call ends. |
| B17 | Shadowing inside a branch, emit | Check that the outer value is restored after scope exit. |
| B18 | Move in a zero-trip loop, reject/emit | Match the conservative reference check on loop exit. |
| B19 | Reinitializing a moved binding, emit | Execute and require the replacement value. |
| B20 | Sequential mutable borrows, emit | Confirm the first borrow ends at the call boundary. |
| B21 | Branch local read outside block, reject/emit | Drop branch declarations on exit. |
| B22 | Named function accesses caller local, reject/emit | Reject implicit capture of a caller binding. |
| B23 | Return from loop body, emit | Verify the generated jump does not re-enter the loop. |
| B24 | Unsupported closure with free variable, refuse | Keep the syntax refusal and position. This case supplies no closure lifetime evidence. |

For callbacks, `borrowed_callbacks_preserve_owners_and_reject_owning_targets_before_body`
and `checked_callbacks_preserve_mutable_nominal_identity_and_reborrow` passed
in the reference suite. Under OOX-86, repeat the owning-target refusal before
the callback body and independently check mutable receiver identity across
a reborrow. Keep both native qualifications open.

## Package applications (OOX-70)

The [application worklist](native-applications.md) covers all 146 entries.
The verified pipeline reproduced all 146 bytecode artifacts. Of those,
130 lowered to C and linked, including the eight that exceeded the separate
entry admission budget. The 57 programs executed with fixed expectations
all matched. Each of the remaining entries has its own execution or lowering
task. A source check or successful link alone cannot close an execution task.
