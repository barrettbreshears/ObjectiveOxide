# Small-chat execution TODO

Goal: finish the existing zero-Rust product contract without expanding features.
Use one numbered task per chat. Tasks explicitly marked as repeatable must be
split into one named compiler entry, contract, command, or platform per chat.
Do not attempt the entire list in one conversation.

## Starting checkpoint

Start with the [four delivery gates](finish-plan.md#critical-path-and-exit-criteria)
and [source hashes](finish-plan.md#admission-evidence). All four gates remain
open. The [staged compiler](#interpreted-lexer) admitted and executed all
146 entries with matching outputs.
Continue with task 7 for interpreted self-compilation or task 9
for one provider operation. The [latest measurements](#interpreted-lexer)
separate child execution costs from parent interpreter costs.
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
  The [execution checks](compiler-contracts.md#execution-checks) pass.
  [Thirteen capture refusals](compiler-contracts.md#capture-refusals) match the
  reference. All [42 semantic refusals](compiler-contracts.md#semantic-refusals)
  also match. See [nested execution](native-applications.md#nested-compiler-limits).
  - [x] T33–T35. Match nested error priority, handler types and ten-argument counts.
  - [x] A077. Run the full import compiler in ScalarVm and execute its output.
  - [x] A078 and A079. Verify the full lexer and exact self-reproduction in
    compiled children with explicit grants and unchanged instruction ceilings.
  - [x] Restore the JSON parse and native image integrity harnesses under
    the existing 16-frame bootstrap call limit.
  - [x] A078. Interpret the full lexer under the parent limit. Require
    all 1,050 tokens and exactly two buffers in both execution modes.
  - [ ] A079. Complete interpreted self-reproduction under the 80 million
    parent and 50 million child limits. The compiler fits the buffer limit.
    Profile the remaining interpreter work after the buffer and dispatch
    changes. Keep the byte-for-byte compiled check and the refusal probe.
  - [ ] Complete linked type checking and execution, then recheck nonliteral
    Result and try inference.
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

## Latest handoff

### Interpreted lexer

A078 passes under the original compiler profile. The audit now requires
the entire lexer output in `ScalarVm` and in the explicitly granted compiled
child. Both returned all 1,050 expected tokens in exactly two buffers.
Only A079 may still report an instruction refusal. Its compiled child
reproduced the original compiler artifact byte for byte.

| Full compiler workload | Previous parent instructions | Current parent instructions | Remaining under 80 million |
| --- | ---: | ---: | ---: |
| A077 import and execution | 66,354,915 | 51,616,346 | 28,383,654 |
| A078 lexer | 332,528,498 | 76,523,614 | 3,476,386 |
| A079 self-compilation | Over limit | Over limit | None |

These counts come from instrumented copies of the generated C drivers.
The earlier lexer measurement required a higher diagnostic ceiling.
The [application audit](native-applications.md#nested-compiler-limits)
ran the unmodified drivers under production limits. All 146 entries
passed admission and matched their expected output. All 16 missing
provider grants were refused.

The largest cost in the lexer was serializing the growing buffer and
parsing it again on every append. The VM now stores the active fields in
the buffer entry. It also batches ASCII size checks, reuses up to eight
decoded declarations and caches up to 256 branch targets and 256 message
splits per run. Tests cover Unicode boundaries, cache saturation, labels
shared across functions, rejected appends and reuse after failure.

The [previous platform run](https://github.com/barrettbreshears/ObjectiveOxide/actions/runs/53041905068)
hit the bootstrap call depth limit in the JSON parser and image integrity
harnesses. Both parsers now call the shared cursor decoder directly with
batching disabled. The two harnesses pass in both modes at 16 frames.

On macOS arm64, all 243 sources built and typechecked. All 414 package
checks, 91 focused Rust tests, four compiler test groups and 1,004 Node
tests passed. The formatter reported the same 23 files as before.
Both compiler profiles passed 65 capture and 56 pipeline checks each.
The compiler reproduced its bytecode and C across two generations.
All eight retained program checks passed. The highest of eight measured
entry costs was 77,331,711 instructions for `oox-native.oox`.

The [comparison](compiler-contracts.md) still has 55 exact shared refusals,
20 shared admissions and three source-selection differences. Linux arm64
with GCC reproduced all 78 decisions, seven rooted checks, 16 explicit
linked sets, four execution cases and all three nested compiler outcomes.
The full application matrix ran on macOS.

The [reproduction commands](compiler-contracts.md#reproducing-the-comparison)
produced `build/verified-pipeline-HF2TRI` with receipt
`1d8b78e2e2e01d489cf6874b1365a7432e89134508c458ef3886abd4d3823ad4`. Local reports and measurement scripts are under
`build/verification/package-gates/`.

| Source or report | SHA-256 |
| --- | --- |
| `compiler/ooxc.oox` | `d0ba9c3df8596cc50c92da131445f7b3c81cd4f78d6a9bd6fa9a2db08a01564a` |
| `runtime/json-syntax-parser.oox` | `8056dc0260bb576c62068e874d5b543eb1a18cf27bc91ca704fd0297faf6f8c0` |
| `runtime/json-tree-parser.oox` | `91d0b543132acd5c065156cb8d552754f189f5bb35d5e2dea7642e79c27f9d4c` |
| `runtime/scalar-vm.oox` | `e61efa179ab2afe926c65d9a7497063426a669158ca461fb7d7313e0dbd62a4c` |
| `runtime/value-sizes.oox` | `014e2eb6d699cb98c9673adf945dc2352f23c6084c6381f52330c4a28e3456d5` |
| `runtime/buffer-records.oox` | `dc95a627efca7f691a853ad963ce3d51608490a8e5a3fb2369fc61567b812dce` |
| `runtime/compiler-lexer-driver.oox` | `597bc249bbee81dfec2cb07ea78bb89b763d0efa6e89210b83a69d48a885810a` |
| `scripts/native-application-fixtures.mjs` | `26d1a1f4c44dd0c29749e92491386bda07bf2a07fc659f81db68f84bc9fc597a` |
| `scripts/compiler-contracts.mjs` | `732aa3c1372ef237581e902a2ba04afd5de4ea4f2f4f8667de7fc48ce9e89d43` |
| `bootstrap-verified.json` | `920f6115890ec22ad6be9508d8d1828679e4c7eb4c0a1bf9a3b370cb748f1091` |
| `pipeline.json` | `6c78703f9a34495452283ce4a853197308f9382af9a7ad468597510b26ffdde4` |
| `capture.json` | `152c4383ad994e401896aa8581529d17b1c539f7b6bcf2134437270a062bc2f8` |
| `scopes.json` | `dcb3d50651d5f53346a0b86dbdea783463a337623055ce3d887de88858b64dde` |
| `sweep.json` | `fb3843f18eca40d7f6d95e42fde348c9066506d451da761b89d5c7aaf940d681` |
| `costs.json` | `c93011da8f0999688231dd9d845c5de2791699ce7de4591c9d4f23be2bab4871` |
| `applications.json` | `bb76668549006b1c5145a6d6791ddf3b3964477cf14ab4baa9407e25a584d8c7` |

## Earlier checkpoints

### Nested compiler execution

All three [call diagnostic cases](compiler-contracts.md#semantic-refusals)
match Rust. The comparison covers 78 decisions. Both commands admit 20
programs and reject 55 with the same reasons. The three source selection
differences are unchanged. Seven rooted cases, 16 explicit sets and four
corresponding executions passed separately.

The [application audit](native-applications.md#nested-compiler-limits) now
requires full compiler output for all three nested workloads. ScalarVm
executes A077 under the original 80 million instruction ceiling. A078 and
A079 pass with explicit compiled children. The interpreter probes for
those two still report the instruction limit. Production limits are unchanged.

An instrumented copy of the generated C counted 66,354,915 parent
instructions for A077. A separate diagnostic run with a higher limit
needed 332,528,498 parent instructions for the full lexer. It produced
the correct tokens and buffer count, but does not qualify for admission.
The lexer would need to use about 76% fewer instructions. During the
first 80 million instructions of self-compilation, measuring strings and
creating cursors accounted for over 23 million instructions together.
In the lexer run, size measurement accounted for 17.6 million instructions.
Even removing that entire cost would leave the lexer above budget.

Functions, constants and object fields use indexed lookups. Loading a
module resets those indexes. Batched ASCII runs keep large compiler
sources within the JSON string buffer limit. The shared cursor decoder
still stops at the exact failing position.

On macOS arm64 all 243 sources built and typechecked. The run passed
46 core checks, 28 additional harness checks and both reference compiler
harnesses. The 167 focused Rust tests include both repaired fixtures from
the previous hosted failure. Both opt-in compiler comparisons, 11 field
and package tests and all four Rust suites in the worklist passed.
The expanded run passed 277 tests with one child timeout during host
sleep. That test passed on rerun. All 1,004 Node tests passed on rerun.
The formatter reported the same 23 files as before.

Each profile passed 223 collector, 65 capture, 56 pipeline and 217
message return checks.
The compiler reproduced its bytecode and C across two generations.
All eight retained program checks, 76 package import checks, 76 linked
checks and 20 execution cases passed. Linux arm64 with GCC at `-O0`
reproduced the 78 front-end results, seven rooted decisions, four
executions and 16 explicit set results. All three nested compiler
checks also passed on Linux, including the digest and budget checks for both
compiled children. The Linux run did not cover the full application matrix.

All 146 entries passed the unmodified production instruction limit.
The separate instrumented run measured 70,627,669 instructions for
`oox-compiler-body.oox`, compared with 69,896,922 previously. Of the
eight measured entries, `oox-native.oox` used the most at 77,327,557, leaving
2,672,443 under the 80 million limit.

Both optimized and sanitized builds reproduced and published 243
artifacts totaling 31,773,122 bytes per profile. Ten package refusal
checks passed. All 146 application outputs matched and all 16 provider
fixtures refused missing grants. The two compiled children also rejected
a mismatched bytecode artifact and a one-instruction budget. Direct
backend probes refused negative, zero, noncanonical, nonnumeric and
overflowing instruction limits.

The [reproduction commands](compiler-contracts.md#reproducing-the-comparison)
produced `build/verified-pipeline-CY6Unu` with receipt
`36ec6487c5204f2a3de09fff480c94d5fbf699284b3cd2c8709045d53add7f86`.
Local reports are under `build/verification/nested-compiler/`.

| Source or report | SHA-256 |
| --- | --- |
| `compiler/ooxc.oox` | `d0ba9c3df8596cc50c92da131445f7b3c81cd4f78d6a9bd6fa9a2db08a01564a` |
| `oox-captured-bytecode.oox` | `5fa1bb387e2b6106c97a8ed2d0014883ab474a75e172242e52e14069a39ae480` |
| `runtime/scalar-vm.oox` | `40a249b1c889094be996ede4f980f2a24ee01e9581201b102cb3385d66a63b4f` |
| `runtime/json-string-codec.oox` | `0a83000cd99446478aa04afc53e67238a46b5aaf10de3128bef7225f2d3c23a4` |
| `runtime/string-settings.oox` | `75e7a7403e0729ddb6c4a23e6982a6c2f9c4089a29ad92bb95a53a28a8b940fd` |
| `runtime/compiler-lexer-driver.oox` | `597bc249bbee81dfec2cb07ea78bb89b763d0efa6e89210b83a69d48a885810a` |
| `runtime/compiler-self-driver.oox` | `37958c55e738136255658f8581cd4005f47223402f191be2bd175170fc645c19` |
| `runtime/native-c.oox` | `8ce003f895a3d22cd8b947edaf345136ce321137e56b09e5622fcfe082ca769c` |
| `runtime/native-staged-backend.oox` | `b94f5e2fdea155891b83630e55de76c5db5f08e0583ccf8579cbd27e3d2efb92` |
| `runtime/native-compiler-pipeline.oox` | `b51252f5093873fee87c52fb8497aa625d791474a7ec762aaacb502a848c72f5` |
| `oox-source-collector.oox` | `ffa907cabc67dd1557de0ac05392ada7d2eeba0a31f6150090a7c4dfab70bc3b` |
| `runtime/source-path.oox` | `d2957357fddab8a0ed144ae64572e57940a44915fa17ed1519202567662a3655` |
| `scripts/native-application-fixtures.mjs` | `69e60d77050486e0ba2e2d788cfb90c2b876c5591bfc89f1defd47b7091dd3f4` |
| `scripts/compiler-contracts.mjs` | `732aa3c1372ef237581e902a2ba04afd5de4ea4f2f4f8667de7fc48ce9e89d43` |
| `bootstrap-verified.json` | `73121b45440b64f32b343a262e2f58c8b7591b9330c8ba6cf807f96b017f45c2` |
| `pipeline.json` | `b3d82b1d3a323f38a5ea44168d89add5e92be1143cf03394bf8e759a7ff6dae1` |
| `scopes.json` | `5a59994dea8375ad0eca98b00e94771d2bf5866ba329d4144bdfc7b156fdb042` |
| `imports.json` | `5ab63e97465aef0eee68b97f3a34cfb34ae6b9da8bf247dd4dcf8345264825a8` |
| `package-linked.json` | `606518008dc47db92e5dd9a5f4f67f76b5485efeac893f07f6b4f1b8f08513d8` |
| `message-returns.json` | `61f1fc8be9100cc727a9e654c22aa06d630d1ada9257946049c90303934cec8c` |
| `inventory.json` | `e62c42d11c1e004e7e8e7bda12c15701ec7c9a4d9c8ea004ae906fe9fb5c04f8` |
| `sweep.json` | `240d6545e577fb82d2585e03f6735cfe6c7a79527498f893f01ffa19301c7213` |
| `costs.json` | `7f7fd30eb838243f17e739f75b00484da4dcfba8bae9ce01557cc412fc5f32b9` |
| `package.json` | `cee9f363f57364df0ecde8b75e22988998c069d30020ffe5a7d926819d534408` |
| `applications.json` | `c9fecb7ae411663478d4589e3b484a83e24a04899dc1d872f5f068ef8436c263` |

### Call and binding diagnostics

The [compiler comparison](compiler-contracts.md) now matches Rust on all
52 shared refusals, up from 38. The 39 semantic checks and 13 capture
checks each require exit 1, empty stdout and the exact diagnostic on
stderr. Unknown calls name their target and omit argument values. Twelve
host operations unavailable to bootstrap compilation keep a distinct
unsupported-call diagnostic. The seed and explicit linked reporter retain
their previous wording.

The commands still agree on 72 of 75 admission decisions. The
[source selection checks](compiler-contracts.md#source-selection) passed
for seven rooted entries, four executions and 16 explicit sets. A separate
probe found different error ordering for `Unknown.call(missing())`.
Both compilers rejected it. The next check should cover failures in nested
arguments alongside the existing first-error and cursor tests.

On macOS arm64 all 243 sources built and typechecked. The run passed 46
core checks, 28 additional harness checks, 1,004 Node tests, 75 focused
Rust tests, two opt-in compiler comparisons and 11 field and package
tests. The compiler test filter passed 199 tests with 20 ignored.
The four Rust suites in the worklist passed. The formatter reported the
same 23 files as before.

Both profiles passed 223 collector, 65 capture and 56 pipeline checks.
The staged compiler reproduced its bytecode and C twice. All eight
retained program checks, 76 package import checks and 20 execution cases
passed. Linux arm64 with GCC at `-O0` reproduced all 75 front-end results,
the seven rooted decisions, four executions and 16 explicit set results.
The Linux run covered only these cases.

The whole-repository linked check exceeded the instruction limit on
`e560391` and on the first build of this change. Reusing the graph from
import admission removed a second manifest parse. The linked check
passed 76 cases across both profiles. The message return suite passed
434 checks. A separate run that printed the final instruction count
measured 72,471,497 for repository admission.

All 146 entries passed the unmodified production instruction limit.
The separate instrumented run measured 69,896,922 instructions for
`oox-compiler-body.oox`, compared with 69,637,005 previously. Of the eight measured entries,
`oox-native.oox` used the most at 77,002,544, leaving
2,997,456 under the 80 million limit.

Both optimized and sanitized builds reproduced and published 243
artifacts totaling 31,653,414 bytes per profile. Ten package refusal
checks passed. All 146 application outputs matched and all 16 provider
fixtures refused missing grants. The three nested compiler probes reached
the [same limits](native-applications.md#nested-compiler-limits).

The [reproduction commands](compiler-contracts.md#reproducing-the-comparison)
produced `build/verified-pipeline-lCfTo0` with receipt
`e10ed98eccc468bd0145b78371c0f90d95d91e8a66091826e3f05fb180fe4d26`.
Local reports are under `build/verification/call-diagnostics-final/`.

| Source or report | SHA-256 |
| --- | --- |
| `compiler/ooxc.oox` | `443f97a11edf83a4d44b8b62106f173cc76d037645ccb6ef3eed868287475bf0` |
| `oox-captured-bytecode.oox` | `4a79188dcf9469033aba3959c6f1222d7b9e585f33cc4ef0e612682f815bb4a0` |
| `oox-package-linked.oox` | `9ecb2d10a95c9b8a02f9a2c215b91e07802d1f16e568ae7549bb08c85be921c4` |
| `runtime/native-c.oox` | `cd2426d47f8ccb1844e6de143ef1f842996d1a8291c21039e453f421ac5fb23d` |
| `runtime/native-compiler-pipeline.oox` | `b51252f5093873fee87c52fb8497aa625d791474a7ec762aaacb502a848c72f5` |
| `oox-source-collector.oox` | `ffa907cabc67dd1557de0ac05392ada7d2eeba0a31f6150090a7c4dfab70bc3b` |
| `runtime/source-path.oox` | `d2957357fddab8a0ed144ae64572e57940a44915fa17ed1519202567662a3655` |
| `bootstrap-verified.json` | `3c5d1c74a798ffe95d67c94fda8d1228a74d74967afec829f5b0b691b1eb2798` |
| `pipeline.json` | `cb9faf2663842f43732b622977df9815b9b13fde2b29b17d439212ac2a8c31d9` |
| `scopes.json` | `ec6f845c8b895a7cf02a633bbc32bb83478ee3ddbf89ac6e3d25f9a965f8740d` |
| `imports.json` | `5ab63e97465aef0eee68b97f3a34cfb34ae6b9da8bf247dd4dcf8345264825a8` |
| `package-linked.json` | `606518008dc47db92e5dd9a5f4f67f76b5485efeac893f07f6b4f1b8f08513d8` |
| `message-returns.json` | `4e324b0c141c87520afcab5c2ff9b7ff13605d0df7385428acd4671f7ac48f97` |
| `inventory.json` | `1deac918c25bb72fd13ce0501942d5f828acfd53b4021c0383fffd0ab4db3cba` |
| `sweep.json` | `438ef9c0b6153847fbf3102d7c7714ccc4a16b8c382246f1b38301fcf14f34fa` |
| `costs.json` | `35ea7185aa9167dc8d6b1fbb5199090b55bf4c66843e97a97b04a4b6b20a6eb9` |
| `package.json` | `76e3163b656422b611fc081fd6c5d0e156b6607b9383085d9d5a71a50df431cc` |
| `applications.json` | `36bca4373e319cb563b75d12ff450b60cd4be9029ea209f36c9eb7b9b6d3827d` |

### Source selection and diagnostics

The [scope checks](compiler-contracts.md#source-selection) passed seven
rooted cases, four executions and 16 explicit sets. Keeping the same grants
and changing the manifest explains S11. S15 requires an import for a
rooted call, while a linked set can supply the helper. In S19 only the
entry main runs. A linked set rejects two mains. The compiler now also
rejects duplicate top-level definitions after removing library mains.
The linked reporter checks admission. Full native linked type checking
and execution remain open.

The original comparison still has **72 matching decisions out of 75**.
Of 52 shared refusals, 38 have matching reasons, up from 35 in the
[previous build](#dispatch-and-fields). S08 reports the logical importer
and missing path. S16 preserves the UTF-8 byte offset and S17 reports the
refused relative path without opening it. Thirteen other refusals have
specific native wording. For T24 the compiler still needs to name the
unknown static operation. Keep the existing checks for unsupported calls
and error precedence when changing this diagnostic.

On macOS arm64 the run passed 46 core checks, 28 other harness checks,
1,004 Node tests, 64 focused Rust tests, two opt-in compiler comparisons
and 11 field and package tests. The four Rust suites in the worklist
passed. The formatter reported the same 23 files as before. Both profiles
passed 223 collector, 65 capture and 56 pipeline checks. The package import
smoke passed all 76 checks across both profiles, including the 255-source
limit. The compiler stages reproduced their bytecode and C twice and the
retained programs passed eight execution checks.

All 20 execution contracts passed. A local Linux arm64 run with GCC at
`-O0` reproduced all 75 native front-end results, the seven rooted
decisions, four program outputs and 16 explicit set results. The Linux
run did not cover the full application matrix.

The regenerated image passed 52 asset checks, 72 compiler build checks
and 30 injected file publication faults. The queued shutdown soak ran
8,320 requests. All 12 queued clients closed without receiving response
bytes and the listener rebound. The earlier hosted reset did not recur
locally. Its cause remains unknown.

All 146 entries passed the unmodified production instruction limit.
The separate instrumented run measured 69,637,005 instructions for
`oox-compiler-body.oox`, down from 69,838,249. Of the eight measured entries,
`oox-native.oox` used the most at 76,542,837, leaving
3,457,163 under the 80 million limit.

Both optimized and sanitized builds reproduced and published 243
artifacts totaling 31,555,657 bytes per profile. Ten package refusal
checks passed. All 146 application outputs matched and all 16 provider
fixtures refused missing grants. The three nested compiler probes reached
the [same limits](native-applications.md#nested-compiler-limits).

The [reproduction commands](compiler-contracts.md#reproducing-the-comparison)
produced `build/verified-pipeline-R5E2Mu` with receipt
`44ded55ff91bf65efda7f5b267200e628577617bf5dd8f369a03bd463f0b90fc`.
Local reports are under `build/verification/bounded-diagnostics/`. All 279
recorded source inputs matched the working tree.

| Source or report | SHA-256 |
| --- | --- |
| `compiler/ooxc.oox` | `35d968e28165ed464db663ee0824dccf89cb08d0243127232c2c571e769b6068` |
| `runtime/native-c.oox` | `cd2426d47f8ccb1844e6de143ef1f842996d1a8291c21039e453f421ac5fb23d` |
| `runtime/native-compiler-pipeline.oox` | `b51252f5093873fee87c52fb8497aa625d791474a7ec762aaacb502a848c72f5` |
| `oox-source-collector.oox` | `ffa907cabc67dd1557de0ac05392ada7d2eeba0a31f6150090a7c4dfab70bc3b` |
| `runtime/source-path.oox` | `d2957357fddab8a0ed144ae64572e57940a44915fa17ed1519202567662a3655` |
| `bootstrap-verified.json` | `f05fd807f90d3f1a88f4832ed2d237bcb8988f37176146851b043485cf9b72c2` |
| `pipeline.json` | `22eed15d428c0bc588babb68facf5562db55f53b9af31378af319389bab616a7` |
| `scopes.json` | `d3fc589d224ea28cb66748df2e0e1c8c995d1ddd908438d575499d202b65cbd2` |
| `imports.json` | `5ab63e97465aef0eee68b97f3a34cfb34ae6b9da8bf247dd4dcf8345264825a8` |
| `inventory.json` | `907ee8f7db0743a4a6cffc0912fa65f429b82e592fa0cce89ead978dd69ccd3e` |
| `sweep.json` | `bd672b9331e2f9ce9d4edee3ab75c1a9544d7e7f4c110c127064d4bb638b9da1` |
| `costs.json` | `12cf656b2576efe6cf4f2d5051eaea2d193e6b4d80c59f14fb5f959d09253a9b` |
| `package.json` | `d247468083bc718d19c0fd3cb625b9ba814258e9ae859257ca8dd9b0e990a25d` |
| `applications.json` | `28c9ecc58a64b97d5926e1b5909f2e3ad601997301ac5eb8abcadc5807bb3ab4` |

### Dispatch and fields

[All 32 dispatch decisions](compiler-contracts.md#types-signatures-and-dispatch-oox-68)
now agree with Rust. T10, T11, T12, T19, T22, T25 and T31 reject before
publication with the reference reason. All 24 ownership decisions still
agree. The compiler comparison now has **72 matching decisions out of 75**.
S11, S15 and S19 compare explicit source sets with rooted imports.
Seventeen shared refusals still differ in wording or reason.

The captured compiler checks initializer arguments by position and
messages by receiver and full selector. It checks field access, assigned
types and named job completion callbacks. Ownership checks use the
resolved parameter type and retain the result of a typed message when
it is assigned to a local. Nonliteral inference and indirect calls
remain incomplete. The [next build](#source-selection-and-diagnostics)
adds missing-import diagnostics and source selection checks.

The macOS arm64 run passed 46 core checks, 28 other harness checks, 1,000
Node tests, 45 focused Rust tests and 11 field and package tests. Both
opt-in compiler comparisons and the four Rust suites in the worklist
passed. The formatter reported the same 23 files as the previous run.
Local comparisons agreed with Rust on
admission for 134 ownership and argument cases, 18 callback cases and
13 extra method and initializer cases. Seven diagnostics differed.

All 20 execution contracts passed. The four compiler stages reproduced
their bytecode and C across two generations. Each profile passed 52
capture and 56 pipeline checks. The retained programs passed eight more
checks. The same generated C built with GCC at `-O0` on Linux arm64
matched all 75 native front-end outcomes. This comparison excludes Linux
application execution.

All 146 entries passed the production budget. The instrumented compiler
body used 69,838,249 instructions, compared with 67,828,508 in the
[previous build](#ownership-flow). Of the eight instrumented entries,
`oox-native.oox` used the most at 76,791,941 instructions,
leaving 3,208,059 under the 80 million limit. The production
checks ran separately with instrumentation off.

Both optimized and sanitized builds reproduced and published all 243
artifacts totaling 31,478,159 bytes per profile. Ten package refusal
checks passed. All 146 application outputs matched, and 16 provider
fixtures refused missing grants. The three nested compiler probes reached
the same resource limits. Only `oox-compiler-body.oox` changed bytecode
among the 146 application entries.

The [reproduction commands](compiler-contracts.md#reproducing-the-comparison)
produced `build/verified-pipeline-GWIKsx` with receipt
`35491d40d733d4e90b9124add0c2069abe28d33c61be61d0651b133986570720`.
Local reports are under `build/verification/dispatch-checks/`. The audit
reused the [bootstrap evidence](#capture-diagnostics) after checking
all 12 inputs. The 279 distinct files in the current reports matched
the working tree.

| Source or report | SHA-256 |
| --- | --- |
| `oox-captured-bytecode.oox` | `4aa6841b5aa664f890e292cb0dee237d4a76b3a7d333b015d70ccbd814990730` |
| `pipeline.json` | `a3cda83be92bdae409a3e9862b8c1d64c0b6b6c859b46bbd3b626e92f6d06442` |
| `inventory.json` | `07118fef5357572c2042ffda0d714157dba634904bd84a35a8ee6813a2d4e172` |
| `sweep.json` | `3b10fb4c1f035cff93e47d0a9be2ef4cc95fe58b7a957709ccb15abf1d25bb6f` |
| `costs.json` | `3cd534d76f12b894f7bcd9055ca16b41bbfc95597c1732139059e3ea66593f7c` |
| `package.json` | `abf71430008792c96b0e2e3f7e301a81fc8c2b021f8af344ef2f78da5ad4270e` |
| `applications.json` | `fe624ecad33014dba78c24cf5444da1cc200a950d4a71a0778c05109c972f74e` |

### Ownership flow

At `14dc884`, [all 24 ownership decisions](compiler-contracts.md#ownership-and-control-flow-oox-69)
agreed with Rust. B01–B03, B08–B14 and B18 failed before publication
and matched the reference reason. The 75-case comparison had **65 matching
decisions**, with seven type and dispatch differences and three source
scope differences. Of 45 shared refusals, 28 reasons match, seven
use the expected native wording and ten have other differences.

The checker records where a named call takes ownership, then checks
each body with fresh local bindings. The field tests include a borrowed
field passed through a local variable. Branches start from separate
copies of the same incoming bindings. The compiler body retains its
existing restriction on parsing JSON.

The staged compiler matched all 122 additional named-call and control
examples in a local comparison, including 48 valid programs. Separate
probes found four invalid transfers into message and initializer
parameters that still compiled. Five additional type errors were rejected
with different diagnostics. The [next build](#dispatch-and-fields) covered
the four transfers and one of the five type diagnostics.

The macOS arm64 build passed 46 core and 28 additional harness checks,
1,000 Node tests, focused Rust tests and both opt-in compiler comparisons.
The formatter still reports the same 23 files. All 20 execution contracts
passed. The same generated C at `-O0` on Linux arm64 matched the 75 native
front-end outcomes. This check excludes Linux application execution.

Both optimized and sanitizer runs passed 52 capture checks and 56
pipeline checks per profile, plus eight retained program checks. The
production sweep admitted all 146 entries under the unchanged instruction
limit. The instrumented compiler body used 67,828,508 instructions, up from
66,191,655, leaving 12,171,492 under 80 million. The eight individual
measurements are in `costs.json`.

The bootstrap package build hit its 30-second deadline on
`oox-captured-compiler.oox` under load. A rerun with the original deadline
built all 243 sources and four models.

Both native profiles reproduced and published 243 artifacts totaling
31,453,017 bytes per profile. The package suite also passed ten refusal
checks. All 146 application fixtures matched, with 16 grant refusals and
three nested compiler probes still at their existing limits. Only `oox-compiler-body.oox`
changed bytecode against the [previous build](#types-calls-and-borrows).

The [reproduction commands](compiler-contracts.md#reproducing-the-comparison)
produced `build/verified-pipeline-KnDEXq` with receipt
`7508bc5960d13589c6c89128c42868a284f9d0810bb214e9f11ba97dfda8858b`.
Local reports are under `build/verification/ownership-flow/`. The audit
reused the [bootstrap evidence](#capture-diagnostics) after verifying all
12 inputs. The 279 distinct input files across the current reports matched
the working tree.

| Source or report | SHA-256 |
| --- | --- |
| `oox-captured-bytecode.oox` | `8fb756becaa0bf3ec291977684acfdbe8c66791b302dfa362708c30a356642aa` |
| `pipeline.json` | `f03702121c2397c24a94a569804a530fc1457227ddb17845ec0ea30800329d41` |
| `inventory.json` | `607acf889ce930068da0bb8cc7c985a2a37ae61c4771de90b8854237e4fe8f81` |
| `sweep.json` | `ab47e5950d99f26c1811fb5b207cf10bc248c66eca82b2de51d2864b8b241d1d` |
| `costs.json` | `608f44279a2f4855dc7be98f80c9e2748e9927dfe500696e9aacf6a13ecc8289` |
| `package.json` | `a41a6990faebc179737fbf2c21c68aee0ad6b334c79327edae17c042309dd83c` |
| `applications.json` | `46e714d4076615eeefbc650e142c14dfccad238b9cf0d459c66b4149249a4c55` |

### Types, calls and borrows

At `ec56d2f`, the captured compiler rejected 14 more invalid programs
before publishing bytecode. That build checked declared types and protocol
requirements, unknown named calls, local scope and overlapping borrows in
named calls. Seven reasons matched Rust exactly. The other seven have
[specific native diagnostics](compiler-contracts.md#semantic-refusals).

Of 75 front-end comparisons, **54 admission decisions agreed**. Seven
type and dispatch cases and eleven ownership cases still admitted invalid
programs. S11, S15 and S19 compare explicit source sets with rooted
imports. S15 refused an unimported helper before emitting a call.

All 20 [execution checks](compiler-contracts.md#execution-checks) passed on
macOS arm64, including two `Result` cases and eight ownership cases. B17
also required a fix to the Rust bytecode generator so a branch-local
declaration preserves the outer binding. The native compiler treats
`println` as a builtin even when a function has the same name.

The four generated C files were compiled with GCC at `-O0` on Linux arm64.
All 75 native decisions, refusal bytes and emitted function lists matched
macOS. This comparison covers the front end only. Linux optimized and
sanitized application qualification remains open.

The macOS build passed typechecking, 46 core harness checks, 28 additional
compiler harness checks and all 1,000 Node tests. It compiled 243 sources
and four models. The focused Rust
tests passed, including both opt-in compiler comparisons and the four
suites in the worklist. The formatter still flags the same 23 files.

The macOS pipeline reproduced all four stages across two generations
with 56 optimized checks, 56 sanitizer checks and eight runs of retained
programs. The capture stage passed 52 checks per profile. The launcher
passed 18 local checks and 17 through a selected image. The inventory
test now counts the seven source refusals added in the capture build.

Every entry passed the production 80,000,000 instruction limit. Each
profile reproduced and published 243 package artifacts totaling
31,432,440 bytes and the package suite passed ten refusal checks.
The [application audit](native-applications.md) matched all 146 outputs
and checked 16 provider denials. Only `oox-compiler-body.oox` changed
bytecode from the capture build. Three additional full compiler probes
still hit two instruction limits and one buffer limit in `ScalarVm`.

The table compares the instrumented runs with the earlier capture
build. The production checks ran separately with instrumentation off.

| Entry | Earlier instructions | Current instructions | Remaining under 80M |
| --- | ---: | ---: | ---: |
| `compiler-import-lexer-driver.oox` | 61,082,628 | 61,092,775 | 18,907,225 |
| `compiler-lexer-chunks-driver.oox` | 60,721,268 | 60,731,415 | 19,268,585 |
| `compiler-linked-policy-driver.oox` | 68,202,166 | 68,212,313 | 11,787,687 |
| `compiler-return-scan-driver.oox` | 60,819,813 | 60,829,960 | 19,170,040 |
| `oox-compiler-body.oox` | 65,067,468 | 66,191,655 | 13,808,345 |
| `oox-compiler-capture.oox` | 70,812,290 | 70,822,437 | 9,177,563 |
| `oox-native.oox` | 76,752,125 | 76,762,272 | 3,237,728 |
| `oox-staged-compiler.oox` | 71,025,346 | 71,035,493 | 8,964,507 |

The [reproduction commands](compiler-contracts.md#reproducing-the-comparison)
produced `build/verified-pipeline-15W97W` with receipt
`eacb8080eb81045e198cdc72e031fb7aaaa84a78bd8f830f78df38bd147c1dfd`.
The reports below live in `build/verification/parallel-checker-final/`.
The audit reused the [previous bootstrap](#capture-diagnostics) after
verifying all 12 input hashes. The staged compiler was rebuilt from source.
All 279 distinct files recorded in the current input manifests matched
their working tree hashes.

| Source or report | SHA-256 |
| --- | --- |
| `oox-captured-bytecode.oox` | `4c2f2849c717d380d611a6b62eb2cf7313d921f9dfca5c4a5611802aae72163f` |
| `bootstrap/engine/src/runtime.rs` | `4b6ead6289a32201fdd74a9d2c7c99a9b0fe47b7be54a474d316089970f3a4b2` |
| `bootstrap/engine/target/release/objective-oxide` | `75a6161fc599d2ee3a0bf08d5bb6d760061c53746d6a5c06d7c337036c92fb4e` |
| `pipeline.json` | `78339b5e5c02872ff649b8f47f0d61179ec0a8bbb6096c8d2d6e3038807e15d2` |
| `inventory.json` | `c8a977126f40756cb6c1b10cdfa05fd6d543c67b5b35237bf599c63594d86d96` |
| `sweep.json` | `569c42a70f2b3b0e82f94b746c1cf5d66deb5079d5bb7d034551f59918f20d47` |
| `costs.json` | `682b6f121983791fc06c7a06e90dbb9905e8f8dcad4ea1d7de7befe0aca10c50` |
| `package.json` | `0b2e8e4dfc4a23a742ed4ffd7d223d359593e6a0b856a97512ca0a7609beb1ef` |
| `applications.json` | `6f1a13643d9290f568f6abeeabd89ff5c4cbc54534b25b5ee66eaeca338d741c` |

Outside the matrix, duplicate parameters and some
duplicate declarations still pass the captured checker. The language
compiler deliberately rejects repeated protocol claims as specified in
[`compiler-duplicate-protocol.ooxh`](../harnesses/compiler-duplicate-protocol.ooxh).
Rust accepts that particular input.

### Capture diagnostics

The staged launcher now preserves the logical path, reason and source
location for lexical and grammar failures. Import cycles name the active
file. The worker sends a bounded, canonical report before publishing any
capture artifacts. Provider refusals still use a generic capture error.

The optimized macOS arm64 compiler changed exactly ten of 75 comparisons.
S02, S04–S07, S09, S13, S14, T20 and B24 now match the release Rust
executable. Linux arm64 returned the expected text on all ten. The ten
positive execution cases reproduced the baseline results, including both
import orders for S12. The staged launcher passed 18 checks. The collector
passed 223 checks per profile on both platforms, including S20, S21, S23,
S25 and S26. The capture worker passed 52 checks each in the optimized
and ASan/UBSan builds on macOS.

The standard package build compiled 243 source files and four models.
The linked set typechecked and all 46 core harness checks passed. The
focused Rust tests and the four suites listed in the [compiler
worklist](compiler-contracts.md) passed. All 995 Node tests passed in a
serial run. The formatter reported the same 23 files as the baseline.

The Linux bootstrap alias fixture now links the crypto library required
by its generated C. HTTP fixtures construct control characters with
`String.fromCodepoint` when JSON and Objective Oxide escape syntax differ.
The macOS image passed the framing and form suites with sanitizers.
The same six framing corpora and 278 form cases matched under staged
compilation at `-O0` on Linux arm64. The native alias test passed on both
platforms. Remote CI still needs a fresh run.

The macOS C-seeded bootstrap completed 20 stages at `-O2`. Both generations
of the staged compiler reproduced all four bytecode and C units. They
passed 112 checks across ordinary and sanitizer runs and eight more
checks on the retained executables. Earlier local builds hit deadlines
under load and during sleep. The successful reruns kept the same limits.
The optimized entry checker admitted **146 of 146** entries under the
80,000,000 instruction limit. Both ordinary and sanitized graph policy
runs passed all eleven cases. Both package coordinator builds reproduced
all 243 artifacts and passed the ten refusal checks.

The [application audit](native-applications.md) reproduced the bytecode,
lowered it to C, linked and ran all **146 applications** with matching
outputs. All 16 provider examples also refused to run without their grants.
The three full compiler probes inside `ScalarVm` still reached two
instruction limits and one buffer entry limit.

All 265 distinct input hashes across the producer, entry sweep and eight
cost reports matched the working tree. The instrumented counts below
measure the change from the previous qualified build. Each entry also
passed independently with the production limits and instrumentation off.

| Entry | Previous instructions | Current instructions | Remaining under 80M |
| --- | ---: | ---: | ---: |
| `compiler-import-lexer-driver.oox` | 61,074,744 | 61,082,628 | 18,917,372 |
| `compiler-lexer-chunks-driver.oox` | 60,713,384 | 60,721,268 | 19,278,732 |
| `compiler-linked-policy-driver.oox` | 68,194,282 | 68,202,166 | 11,797,834 |
| `compiler-return-scan-driver.oox` | 60,811,929 | 60,819,813 | 19,180,187 |
| `oox-compiler-body.oox` | 65,059,584 | 65,067,468 | 14,932,532 |
| `oox-compiler-capture.oox` | 70,375,057 | 70,812,290 | 9,187,710 |
| `oox-native.oox` | 76,744,241 | 76,752,125 | 3,247,875 |
| `oox-staged-compiler.oox` | 70,662,931 | 71,025,346 | 8,974,654 |

| Changed compiler input | SHA-256 |
| --- | --- |
| `runtime/source-syntax.oox` | `3e2ce75c8a0fa300a450fc7f0708bb18b4dd1511d4ea110f9e4f3ce730174563` |
| `oox-source-collector.oox` | `e4d009a09cfd3874f7fe6423256cabfda10a3d728c42108d1547d5b6f9d9a985` |
| `oox-compiler-capture.oox` | `9f197e2e1f79cc3d5a30fee1edb5938c6daff260af044c3b964e0c36397451be` |
| `runtime/native-compiler-pipeline.oox` | `3d2545cc930accda4d29410d987829c15caf40aac53c6ef5b1b9fc9212dc2b82` |

The earlier capture producer was `build/verified-pipeline-KfqNLh` with receipt
`c112e17399274a5bcc84123c5c04fe5465c99e853e0a53701125a918af98c25a`.
Reports are under `build/verification/capture-diagnostics/`. Use the
[reproduction steps](compiler-contracts.md#reproducing-the-comparison) to
generate a new producer on another host, then follow the [application
audit](native-applications.md#reproduce). The older build below predates
these changes.

| Local report | SHA-256 |
| --- | --- |
| `bootstrap-verified.json` | `c6eaecdb445df46ad349397b7b9342791e06cea346344f67e53bae44378a54dc` |
| `pipeline-verified.json` | `85a5b775316b0d75166b9743d11a627bea8c5a9171a2f0fabcec9ba968636246` |
| `sweep.json` | `d70fdcbf7f7825dceb390c420dc5a8e7de8e5e99df5cd6f1025b27b05e1473e1` |
| `costs.json` | `252b5b244a1da1c6f332421eba427c4d9af3ed10d0943d3332034c3bd3d8356c` |
| `package.json` | `3d0e47a1858d2e6b9b38daf920243ada856dae5469876824f7146cd2005c08af` |
| `applications.json` | `92b077f5ed0ab2cb13f42fd38fd565df19f097fd9e124faab80ed4a329bd65c2` |

The [source selection checks](#source-selection-and-diagnostics) now cover
S08 and retain the logical importer and missing path.

### Baseline entry admission and application execution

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
comparisons were unchanged in that run, including open conformance gaps.
The default commands still use Rust. No bundle, installation, production
provider or deployment is qualified by these checks.

### Baseline platform test results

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
