# Small-chat execution TODO

Goal: finish the existing zero-Rust product contract without expanding features.
Use one numbered task per chat. Tasks explicitly marked as repeatable must be
split into one named compiler entry, contract, command, or platform per chat.
Do not attempt the entire list in one conversation.

## Starting checkpoint

Start with the [four delivery gates](finish-plan.md#critical-path-and-exit-criteria)
and [source hashes](finish-plan.md#admission-evidence). All four gates remain
open. The [qualification run](#reproduction-and-local-evidence) admitted all
146 entries and checked a positive execution for each. Continue with task 7
for a remaining compiler contract or task 9 for a provider operation.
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
- [x] **4. Qualify a frozen optimization (repeatable after task 3).** Run native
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

### Entry admission and application execution

The staged compiler admitted **146/146** entries under the unchanged
80,000,000 instruction limit on macOS arm64. All eleven graph checks passed
both normally and with sanitizers. A separate Linux arm64 check used GCC 12
at `-O0` on C generated from the reference bytecode. It produced the same
entry inventory and report hashes and passed the same graph checks.

The [forward pass for local reads](compiler-experiment-history.md#definite-local-reads-on-emitted-bytecode)
and [short-line cache](native-c-backend.md) removed the eight admission failures.
The table compares compiler source SHA-256 prefixes `01eda37d` and
`47c111f2`. The new measurements include the backend provider declarations
and Linux tool lookup changes. The counts come from diagnostic runs. Each
entry also passed the uninstrumented production check separately.

| Entry | Previous instructions | Current instructions | Saved | Below limit |
| --- | ---: | ---: | ---: | ---: |
| `compiler-import-lexer-driver.oox` | 82,583,579 | 61,074,744 | 21,508,835 | 18,925,256 |
| `compiler-lexer-chunks-driver.oox` | 82,113,976 | 60,713,384 | 21,400,592 | 19,286,616 |
| `compiler-linked-policy-driver.oox` | 91,532,691 | 68,194,282 | 23,338,409 | 11,805,718 |
| `compiler-return-scan-driver.oox` | 82,270,861 | 60,811,929 | 21,458,932 | 19,188,071 |
| `oox-compiler-body.oox` | 88,007,972 | 65,059,584 | 22,948,388 | 14,940,416 |
| `oox-compiler-capture.oox` | 96,043,652 | 70,375,057 | 25,668,595 | 9,624,943 |
| `oox-native.oox` | 101,876,525 | 76,744,241 | 25,132,284 | 3,255,759 |
| `oox-staged-compiler.oox` | 96,573,463 | 70,662,931 | 25,910,532 | 9,337,069 |

All [146 application fixtures](native-applications.md) reproduced the reference
bytecode, lowered to C, linked and matched their outputs. The 16 applications
using local providers also refused execution without an explicit fixture grant.
The three nested compiler drivers passed with smaller child programs. Their
full compiler probes still hit two instruction limits and one buffer entry limit.

The ten execution contracts passed and all 75 syntax, dispatch and ownership
comparisons were unchanged, including the open conformance gaps. The next
compiler task can address S02 in the [compiler worklist](compiler-contracts.md).
The default commands still use Rust. No bundle, installation, production
provider or deployment is qualified by these checks.

### Platform test results

The optimized Rust suite passed all 1,409 active tests on Linux arm64 and
1,408 on macOS arm64. Three macOS compiler tests reached the 30-second
deadline under contention and passed when rerun serially on the same binary.
Each platform kept 56 opt-in tests disabled. The macOS package suite passed
414 checks and the Node suite passed 994. The Unicode fixtures produced
identical output across `run`, `vm-bootstrap` and `vm` on both platforms.

Release checks remain open. The local formatter lists 23 files and
`doctor` reports a stale runtime boundary record. Refresh the release
evidence together in task 12.

### Reproduction and local evidence

Use Node 22 and follow the [application audit instructions](native-applications.md#reproduce)
for a fresh build and sweep. The run below used Node 22.17.1 on macOS arm64.
All 265 distinct inputs in the producer, sweep and eight diagnostics
matched their recorded SHA-256 digests. Both generations reproduced the
compiler bytecode and C. The package coordinator reproduced all 243 artifacts
in the ordinary and sanitizer runs and passed ten refusal checks.

```sh
build=build/verified-pipeline-uLl3Iq
receipt=9e828e5d692cc31dd6b933ad832f9fd2500533206c6db62803bf9ec202c1410f
out=build/verification/dec27/r2
mkdir -p "$out"
node scripts/native-local-entry-sweep.mjs --local-build "$build" "$receipt" > "$out/sweep.json"
node scripts/native-entry-cost-diagnostic.mjs --local-build "$build" "$receipt" \
  compiler-import-lexer-driver.oox --also-entry compiler-lexer-chunks-driver.oox \
  --also-entry compiler-linked-policy-driver.oox --also-entry compiler-return-scan-driver.oox \
  --also-entry oox-compiler-body.oox --also-entry oox-compiler-capture.oox \
  --also-entry oox-native.oox --also-entry oox-staged-compiler.oox > "$out/costs.json"
node scripts/native-pipeline-package-smoke.mjs --local-build "$build" "$receipt" > "$out/pkg-native.json"
node scripts/compiler-contracts.mjs --local-build "$build" "$receipt" execution > "$out/execution.json"
```

| Local file | SHA-256 |
| --- | --- |
| `compiler/ooxc.oox` | `47c111f2a28da05e7967c8240670b5fe258e6bf8d04a78335e9248d8a586ce58` |
| `runtime/native-c.oox` | `6bcff6366a9fa7eb18d4eb05cc88da8b197e539595569f3cefeb9bd2af3853f6` |
| `oox.pkg` | `03c9d2b69c4096876ac3be12ff1cb13acefe87911656981ac5769581a2bc9a67` |
| `scripts/native-entry-cost-diagnostic.mjs` | `7b7ff647d9f1c5bd13ca52bd3c742493c2aba1b4bd4ad074121df3d01745f9b5` |
| `build/verified-pipeline-uLl3Iq/build-receipt.json` | `9e828e5d692cc31dd6b933ad832f9fd2500533206c6db62803bf9ec202c1410f` |
| `sweep.json` | `2c407353284f994f819d68a7163e9e79721e06c06276b290a9384adeb460e1c2` |
| `costs.json` | `424738166172a5df227055ecd352df4af637f2bf9df1c8451d30794db39e1279` |
| `full-bootstrap.json` | `e044317e0fad090a28e9a5dfc03fd0b1d6d74471edc9b0952488fb4660b1b95a` |
| `applications.json` | `42579597511d6725111e8a438ce7058607329afd88f3ab33eee8573dedacc6da` |
| `pipeline.json` | `f05258cc3bf81e8885a69e9af5d81a8d1a7d7f134aafd89cb55ee5d4f87bd46f` |
| `pkg-native.json` | `693251e7fe72701cd0c2d8717559284a2da732fc460f627962000089d6fffbb4` |
| `execution.json` | `16c73ea781cfc05f9a311c08e2652a239d51dfc078806046b08d95be4e52e1c1` |
