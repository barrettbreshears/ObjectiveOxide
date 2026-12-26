# Compiler conformance worklist

These are observations on the compiler and reference engine at `9fa6f45` on
macOS arm64. Use the [December producer and compiler hashes](finish-plan.md#admission-evidence).
Each row names an independent follow-up. The [comparison script](../scripts/compiler-contracts.mjs)
contains the paired probes. Boundary rows name separate tests. Keep each open until the named evidence exists.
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
git diff --exit-code 9fa6f45 -- compiler runtime bootstrap/engine/src oox.pkg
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
