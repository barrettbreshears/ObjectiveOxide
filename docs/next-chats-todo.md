# Small-chat execution TODO

Goal: finish the existing zero-Rust product contract without expanding features.
Use one numbered task per chat. Tasks explicitly marked as repeatable must be
split into one named compiler entry, contract, command, or platform per chat.
Do not attempt the entire list in one conversation.

## Starting checkpoint

Start with the [four delivery gates](finish-plan.md#critical-path-and-exit-criteria)
and [source hashes](finish-plan.md#admission-evidence). All four gates remain
open. Use the [December sweep](#task-2-on-the-december-compiler) for the
next task 3 experiment.
Preserve local changes. See [Result and try coverage](native-result-gap.md)
for the remaining inference gaps.

## Chat-sized queue

- [x] **1. Freeze a trustworthy baseline for the latest checker.** Run its focused
  parity tests, source-matched native self-reproduction and compiler-body cost
  diagnostic. Record source digests, producer/receipt, commands and outcomes in
  the handoff below. Stop after qualification; do not optimize in this chat.
- [x] **2. Identify the exact admission failures.** Run the current-source entry
  sweep once; list the failing entry names and costs, then select one shared
  cost center using existing profiles. Stop with one concrete optimization
  hypothesis. Do not regenerate release metadata.
- [x] **3. Test one compiler optimization (repeatable).** Name the target entry
  and hypothesis before editing. Consult experiment history for that approach.
  Run focused semantic/resource regressions and compare the same workload and
  source-bound baseline. Retain a meaningful improvement or remove only this
  chat's candidate edits. Stop after one candidate; do not chain experiments.
- [ ] **4. Qualify a frozen optimization (repeatable after task 3).** Run native
  bootstrap/self-reproduction, the affected entry and admission sweep, then
  package reproduction in normal/sanitizer profiles. Record regressions and
  remaining failures. Repeat tasks 2–4 until all 146 entries pass unchanged
  limits; do not count diagnostic runs with raised limits as admission.
- [x] **5. Close one Result/try semantic gap (repeatable).** Local constructors
  with literal payloads now retain the error type for `try`. See the
  [issue #3 cases](native-result-gap.md). Nonliteral payloads remain open.
- [x] **6. Inventory remaining compiler conformance gaps.** Produce explicit rows
  for required semantic, ownership and diagnostic contracts and missing native
  application execution. Track follow-ups in the [compiler worklist](compiler-contracts.md)
  and [application matrix](native-applications.md).
- [ ] **7. Close one compiler conformance row (repeatable).** Select one row from
  task 6, implement it and run its meaningful reference/native tests. Requalify
  changed compiler sources through task 4 before declaring the compiler gate done.
  [Ten execution checks](compiler-contracts.md#execution-checks) now pass.
  Continue with an open row, such as S02 or B04.
- [x] **8. Create the [runtime operation checklist](providers/README.md).** Start from
  `runtime/host-abi-v1.manifest` and existing contract docs. Record public
  operations, implementation owner, Rust dependencies, named tests and missing
  platform evidence. Stop after the inventory; no provider implementation.
- [ ] **9. Close one runtime/provider contract (repeatable).** Pick one operation
  row from task 8. Implement and verify success, refusal, recovery/cancellation
  and resource behavior as applicable. Use fixtures under existing authority.
  Stop after that row; do not expand to another ABI family.
- [ ] **10. Migrate one normal command (repeatable).** After its dependencies
  pass, move one of build/run/test/serve or an existing package/provider lifecycle
  onto the verified native path. Demonstrate it in isolation without the Rust
  engine and verify its applicable failure paths. Stop after one command.
- [ ] **11. Qualify one platform bundle (repeatable).** Prepare a current-source
  Linux or macOS bundle and test it in a disposable clean-host environment.
  Split service/load/soak, fault recovery and upgrade/rollback into separate chats
  when needed. Record missing evidence explicitly. No live deployment.
- [ ] **12. Refresh final release evidence.** Once code and bundle inputs are
  stable, regenerate matching reports, inventories, provenance/SBOM and release
  audit evidence together. Stop with an exact list of remaining failures or a
  reviewable passing local bundle. Production installation/deployment and live
  provider actions require their existing separate authorization.

## Paste this into a new chat

> Read `docs/next-chats-todo.md`. Work only on task [NUMBER], scoped to
> [ENTRY / CONTRACT / COMMAND / PLATFORM]. Preserve existing uncommitted work.
> Read only relevant sections of supporting docs and reuse valid source-bound
> evidence. Do not run broad qualification during speculative iteration. Stop
> at this task's exit condition, update the checklist and handoff, and report
> the exact next task. If the scope is larger than one chat, finish one bounded
> subtask and record the rest.

## Handoff — replace this block after each chat

### Task 2 on the December compiler

After the string emission fix, the macOS arm64 sweep still accepts **138 of
146** entries at 80,000,000 instructions. The same eight entries exceed the
budget. Each normal and sanitizer run passed eleven graph policy checks.
The higher 400,000,000 limit is only for measuring the rejected entries.
All eight completed diagnostic reports. The delta compares those costs
with the `9fa6f45` sweep in `build/verification/december-entry-admission-9fa6f45`.
Only `compiler/ooxc.oox` changed among the 259 diagnostic inputs.

| Entry | Diagnostic instructions | Increase | Over budget | Call validation ticks |
| --- | ---: | ---: | ---: | ---: |
| `compiler-import-lexer-driver.oox` | 82,583,579 | 450,082 | 2,583,579 | 4,718,385 |
| `compiler-lexer-chunks-driver.oox` | 82,113,976 | 408,326 | 2,113,976 | 4,691,495 |
| `compiler-linked-policy-driver.oox` | 91,532,691 | 355,987 | 11,532,691 | 5,283,158 |
| `compiler-return-scan-driver.oox` | 82,270,861 | 394,799 | 2,270,861 | 4,703,293 |
| `oox-compiler-body.oox` | 88,007,972 | 369,973 | 8,007,972 | 5,049,965 |
| `oox-compiler-capture.oox` | 96,043,652 | 317,523 | 16,043,652 | 5,411,449 |
| `oox-native.oox` | 101,876,525 | 703,263 | 21,876,525 | 6,048,427 |
| `oox-staged-compiler.oox` | 96,573,463 | 394,410 | 16,573,463 | 5,440,876 |

**Next task 3** targets `compiler-lexer-chunks-driver.oox`. In
`OxCompiler.bytecodeValidateCalls`, the combined static and function path
reads the next token with `tokenAt: 0` and then `peek` on the same identifier.
Test whether sharing that lookahead when the cursor is unchanged reduces the
82,113,976 baseline. Preserve function-only mode, cursor state, nested calls
and diagnostic priority. The last column measures exclusive ticks for the
whole method. It cannot predict savings. [Earlier experiments](compiler-experiment-history.md)
found regressions from punctuation scanning and reusing argument boundaries.

### Reproduction and local evidence

Use Node 22.16.0 and the source-matched local producer below. A fresh
checkout needs its own [pipeline build](compiler-contracts.md#execution-checks).
The sweep and all eight diagnostic runs agreed on their 256 shared inputs.
All 265 distinct input hashes across the producer, sweep and diagnostics
matched local files. The staged compiler reproduced bytecode and C for
two generations. The native package coordinator reproduced all 243
artifacts in both profiles and passed ten refusal checks.

```sh
build=build/verified-pipeline-95sLI5
receipt=713b6f4a103efd8779734ab42ee705ff15b7189449be841c01aee20a1a39d5d3
out=build/verification/compiler-execution-01eda37d
mkdir -p "$out"
node scripts/native-local-entry-sweep.mjs --local-build "$build" "$receipt" > "$out/sweep.json" 2> "$out/sweep.err"
node scripts/native-entry-cost-diagnostic.mjs --local-build "$build" "$receipt" \
  compiler-import-lexer-driver.oox --also-entry compiler-lexer-chunks-driver.oox \
  --also-entry compiler-linked-policy-driver.oox --also-entry compiler-return-scan-driver.oox \
  --also-entry oox-compiler-body.oox --also-entry oox-compiler-capture.oox \
  --also-entry oox-native.oox --also-entry oox-staged-compiler.oox > "$out/costs.json" 2> "$out/costs.err"
node --test scripts/native-entry-{cost-diagnostic,cost-profile,source-snapshot}.test.mjs scripts/native-frame-profile.test.mjs
```

| Local file | SHA-256 |
| --- | --- |
| `compiler/ooxc.oox` | `01eda37d217b6f04a09410513614ea899602c6dcc75a8f9c8cb1aed7c06073a8` |
| `build/verified-pipeline-95sLI5/build-receipt.json` | `713b6f4a103efd8779734ab42ee705ff15b7189449be841c01aee20a1a39d5d3` |
| `oox.pkg` | `03c9d2b69c4096876ac3be12ff1cb13acefe87911656981ac5769581a2bc9a67` |
| `scripts/native-entry-cost-diagnostic.mjs` | `317b4ba9483faf17a365cc0a4a9f32c2f2687e4a6019e53c8e44ec2f7f1743ba` |
| `sweep.json` | `e45ae53c13a49bfb6e438d834940696a9d7e38166b76dc1fdccb5555897acf04` |
| `costs.json` | `805f91751239c0dc33c728a620f68c0b7b997830424744676eaf5506c976c17f` |
