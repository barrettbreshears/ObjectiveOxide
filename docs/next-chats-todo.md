# Small-chat execution TODO

Goal: finish the existing zero-Rust product contract without expanding features.
Use one numbered task per chat. Tasks explicitly marked as repeatable must be
split into one named compiler entry, contract, command, or platform per chat.
Do not attempt the entire list in one conversation.

## Starting checkpoint

Recorded November 5, 2026; inspected existing evidence, not freshly rerun:

- Working tree contains uncommitted compiler, runtime, tests and tooling work.
  Preserve it. Do not reset it or treat all changes as belonging to a new task.
- Latest measured compiler body: 88,350,662 instructions; limit: 80,000,000.
- Last recorded entry sweep: 138/146 accepted, eight budget failures. That sweep
  predates the latest checker changes and needs a source-matched refresh.
- Latest measured candidate reproduces the compiler and all 243 package artifacts
  in normal and sanitizer profiles. Artifact reproduction is not linked
  typechecking or native application execution.
- Latest static-call initializer inference has focused parity coverage, but
  native/resource qualification is outstanding. Result constructor payload error
  inference remains incomplete.
- Latest recorded release audit: 19/29. All four production delivery gates remain
  open; default `bin/oox` still uses Rust.

Details: [finish plan](finish-plan.md), [Result gap](native-result-gap.md).
The finish plan contains chronological and stale checkpoints; match evidence to
source digests instead of choosing the most favorable historical number.

## Chat-sized queue

- [x] **1. Freeze a trustworthy baseline for the latest checker.** Run its focused
  parity tests, source-matched native self-reproduction and compiler-body cost
  diagnostic. Record source digests, producer/receipt, commands and outcomes in
  the handoff below. Stop after qualification; do not optimize in this chat.
- [x] **2. Identify the exact admission failures.** Run the current-source entry
  sweep once; list the failing entry names and costs, then select one shared
  cost center using existing profiles. Stop with one concrete optimization
  hypothesis. Do not regenerate release metadata.
- [ ] **3. Test one compiler optimization (repeatable).** Name the target entry
  and hypothesis before editing. Consult experiment history for that approach.
  Run focused semantic/resource regressions and compare the same workload and
  source-bound baseline. Retain a meaningful improvement or remove only this
  chat's candidate edits. Stop after one candidate; do not chain experiments.
- [ ] **4. Qualify a frozen optimization (repeatable after task 3).** Run native
  bootstrap/self-reproduction, the affected entry and admission sweep, then
  package reproduction in normal/sanitizer profiles. Record regressions and
  remaining failures. Repeat tasks 2–4 until all 146 entries pass unchanged
  limits; do not count diagnostic runs with raised limits as admission.
- [ ] **5. Close one Result/try semantic gap (repeatable).** Start with static
  Result constructor payload/error inference. Compare reference and native
  behavior for one precise contract, including refusal and scope cases. Stop
  after that contract and focused tests; queue source requalification separately.
- [ ] **6. Inventory remaining compiler conformance gaps.** Produce explicit rows
  for required semantic, ownership and diagnostic contracts and missing native
  application execution. Stop with individually actionable tasks, not fixes.
- [ ] **7. Close one compiler conformance row (repeatable).** Select one row from
  task 6, implement it and run its meaningful reference/native tests. Requalify
  changed compiler sources through task 4 before declaring the compiler gate done.
- [ ] **8. Create the runtime operation checklist.** Start from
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

- Completed task: task 2, current-source admission failures (November 5, 2026).
- Source unchanged: uncommitted worktree on `b3e6bd4`; compiler SHA-256
  `7c3100a2f3dbcf315f91cdc2ffb4a839a957a419955038f0ebdcbc6fcd71b0f5`; native backend SHA-256
  `d3a29e7f9d487f9ec44ade69f59b67f73571492b85050427b995bc9553677c08`.
- Producer: `build/verified-pipeline-zjiKv2`; receipt SHA-256
  `281348edcd82d61aa64586839de299be8fb99a7c4e52174830df33f54976aea1` (task 1's qualified producer).
- Exactly one admission sweep: **138/146 accepted**, eight instruction-budget
  failures, no other failures; 11 graph-policy checks in each normal/sanitizer
  profile. Entry checks use the normal 80,000,000 instruction limit.
- Completed costs below are separate **diagnostic-only** measurements at the
  400,000,000 limit, not admission passes. All eight complete valid policy reports;
  common input digests match the sweep. Compiler-body cost and both generated C
  digests exactly reproduce task 1.

| Failing entry | Completed instructions | Over 80,000,000 |
| --- | ---: | ---: |
| `compiler-import-lexer-driver.oox` | 82,979,113 | 2,979,113 |
| `compiler-lexer-chunks-driver.oox` | 82,491,640 | 2,491,640 |
| `compiler-linked-policy-driver.oox` | 91,953,520 | 11,953,520 |
| `compiler-return-scan-driver.oox` | 82,657,439 | 2,657,439 |
| `oox-compiler-body.oox` | 88,412,912 | 8,412,912 |
| `oox-compiler-capture.oox` | 96,508,210 | 16,508,210 |
| `oox-native.oox` | 101,951,810 | 21,951,810 |
| `oox-staged-compiler.oox` | 96,960,635 | 16,960,635 |

- One shared cost center: `OxCompiler.bytecodeValidateCalls` and repeated argument
  traversal. Task 1's matching profile attributes 5,047,209 exclusive ticks to
  that walker, 1,088,060 to `bytecodeCallArity`, 382,388 to
  `bytecodeAfterFirstArgument`, and 350,772 to static argument validation.
  These are function totals, not per-call attribution or predicted savings.
- One hypothesis: On oox-compiler-body.oox, record top-level argument boundaries during the existing bytecodeCallArity walk and reuse them in bytecodeValidateStaticArguments, removing bytecodeAfterFirstArgument rescans. Preserve arity-before-type diagnostic priority, nested calls/messages, scope state and fixed signature tables.
- History consulted: `compiler-experiment-history.md` and `finish-plan.md`'s
  static-arity experiments. Receiver/member memo and direct signature comparisons
  regressed; the outer shared call walk is already integrated. This hypothesis
  targets argument traversal inside that walk; it is untested.
- Evidence and exact commands: `build/verification/task2-entry-admission/summary.json`,
  adjacent `sweep.json`/log, `costs.json`/log and evidence-only `batch-cost.mjs`.
  Existing profile: `build/verification/task1-checker-baseline/cost.json`.
- Files changed this chat: this checklist and `finish-plan.md`; generated evidence
  only under `build/verification/task2-entry-admission/`. No compiler optimization,
  package/release refresh, installation or deployment.
- Next exact task: **task 3**, one argument-boundary reuse candidate on
  `oox-compiler-body.oox`, compared against **88,412,912** source-bound instructions.
  Consult history and run focused semantic/resource regressions; retain a
  meaningful improvement or remove only that chat's edits. Do not chain candidates.

Keep this file short and current. Put detailed evidence in the appropriate
contract document or verification report, not an accumulating chat transcript.
