# Native application worklist (OOX-70)

The package has **146 entries** and 97 additional compiler or library sources.
The reference build produced 243 bytecode files. On macOS arm64 all 146
application artifacts matched byte for byte. **130** lowered to C and linked.
**57** ran in isolated processes with exact output, **73** linked without
running and **16** stopped in the backend. A separate [entry policy
sweep](next-chats-todo.md#task-2-on-the-december-compiler) refused eight
entries for cost. All eight nevertheless linked through the staged compiler.
Neither result establishes the other.

## Test and follow-up per row

Every A-number identifies one package entry and one scoped qualification or
repair. The reference comparison is the persisted compiler's `./bin/oox build`
artifact for that path. The paired test is the corresponding iteration of
[native-application-audit.mjs](../scripts/native-application-audit.mjs).
It emits bytecode, removes precisely one CLI newline, compares the artifact,
lowers those bytes, and links C11 with the system compiler at `-O0`.
The test only runs the explicitly listed programs without provider grants.
For runtime drivers and native examples it checks the matching bootstrap VM
harness output. Hello, messaging, nested imports and Results use fixed output.

- **Matched** means exact output on this host. Repeat that row on Linux.
- **Linked** leaves execution open. Run the named entry once with only its
  declared fixture inputs and compare with the reference output or refusal.
  Use isolated storage, local provider fixtures and loopback listeners.
- **Blocked** gives the first diagnostic from the digest-bound backend on
  the identical bytecode. The launcher itself returned a generic error.
  Qualify that dependency for just the row's entry, then retry lowering.
  Additional failures may appear behind the first one.
- **Budget** in the policy column refers to the unchanged 80,000,000 limit.
  Resolve that row's cost separately before claiming admission. No
  sanitizer, installation or Linux acceptance follows from this table.

## Reproduce

Run on a clean checkout with the retained [December build](finish-plan.md#admission-evidence)
and matching [sweep](next-chats-todo.md#reproduction-and-local-evidence).
The reference artifacts were built in a fresh tree at `9fa6f45` with these
production sources. The audit checks all 245 source and linked snapshot
hashes before invoking the staged compiler. Keep the output outside Git.

```sh
cargo build --locked --release --manifest-path bootstrap/engine/Cargo.toml
./bin/oox build
out=build/verification/december-entry-admission-9fa6f45
node scripts/native-application-audit.mjs --local-build build/verified-pipeline-Nnby6A 37995f009dc9a35544dd1ee74f819fd6f91c682e6f3e444d52872a4c2d15bf3c "$out/sweep.json" build/bytecode > "$out/applications.json"
node --test scripts/native-application-audit.test.mjs
```

| SHA-256 input or report | Digest |
| --- | --- |
| Package manifest | `03c9d2b69c4096876ac3be12ff1cb13acefe87911656981ac5769581a2bc9a67` |
| Entry policy inventory | `ca6401d6c5e4fc779170fbc27a82abaee127b6a719918a931980e737b3263aa2` |
| Application audit script | `1df26cec634d945d1b9c366ad090653be1365cacb32d52dffcfcc7abe2e890f6` |
| Application report | `50c5f878a2f6ede85d0b584e7c8c2ba0e7aa2043e81a5b725ad164bf0ca0779c` |

## Entry results

| Task | Entry | Policy | Native stage | Next check or first blocker |
| --- | --- | --- | --- | --- |
| A001 | `compiler-import-lexer-driver.oox` | Budget | Linked | Run with fixture grants for filesystem |
| A002 | `compiler-lexer-chunks-driver.oox` | Budget | Linked | Run with fixture grants for configuration, filesystem |
| A003 | `compiler-linked-policy-driver.oox` | Budget | Linked | Run with fixture grants for filesystem |
| A004 | `compiler-return-scan-driver.oox` | Budget | Linked | Run with fixture grants for filesystem |
| A005 | `examples/ai-first.oox` | Pass | Blocked | models capability (OOX-113) |
| A006 | `examples/api.oox` | Pass | Linked | Run with fixture input |
| A007 | `examples/async-job.oox` | Pass | Blocked | jobs capability (OOX-121) |
| A008 | `examples/cluster-runtime.oox` | Pass | Blocked | cluster capability (OOX-129) |
| A009 | `examples/commerce-webhook.oox` | Pass | Blocked | database capability (OOX-102) |
| A010 | `examples/compile-shape.oox` | Pass | Linked | Run with fixture input |
| A011 | `examples/compiler-scan.oox` | Pass | Linked | Run with fixture input |
| A012 | `examples/database.oox` | Pass | Blocked | database capability (OOX-102) |
| A013 | `examples/delegates.oox` | Pass | Blocked | media capability (OOX-125) |
| A014 | `examples/durable-jobs.oox` | Pass | Blocked | jobs capability (OOX-121) |
| A015 | `examples/embeddings.oox` | Pass | Blocked | models capability (OOX-113) |
| A016 | `examples/hello.oox` | Pass | Matched | Linux output |
| A017 | `examples/image-job.oox` | Pass | Blocked | models capability (OOX-113) |
| A018 | `examples/image-worker-job.oox` | Pass | Blocked | jobs capability (OOX-121) |
| A019 | `examples/local-llm.oox` | Pass | Blocked | jobs capability (OOX-121) |
| A020 | `examples/media.oox` | Pass | Blocked | media capability (OOX-125) |
| A021 | `examples/messaging.oox` | Pass | Matched | Linux output |
| A022 | `examples/model-jobs.oox` | Pass | Blocked | models capability (OOX-113) |
| A023 | `examples/native-buffers.oox` | Pass | Matched | Linux output |
| A024 | `examples/native-capabilities.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A025 | `examples/native-constructor-statements.oox` | Pass | Matched | Linux output |
| A026 | `examples/native-cursors.oox` | Pass | Matched | Linux output |
| A027 | `examples/native-functions.oox` | Pass | Matched | Linux output |
| A028 | `examples/native-json.oox` | Pass | Matched | Linux output |
| A029 | `examples/native-numbers.oox` | Pass | Matched | Linux output |
| A030 | `examples/native-objects.oox` | Pass | Matched | Linux output |
| A031 | `examples/native-program-tables.oox` | Pass | Matched | Linux output |
| A032 | `examples/native-storage.oox` | Pass | Matched | Linux output |
| A033 | `examples/native-strings.oox` | Pass | Matched | Linux output |
| A034 | `examples/nested-import-main.oox` | Pass | Matched | Linux output |
| A035 | `examples/results.oox` | Pass | Matched | Linux output |
| A036 | `examples/server.oox` | Pass | Blocked | Request signature (OOX-97) |
| A037 | `examples/tools.oox` | Pass | Blocked | models capability (OOX-113) |
| A038 | `examples/typed-jobs.oox` | Pass | Blocked | jobs capability (OOX-121) |
| A039 | `examples/vm-json.oox` | Pass | Linked | Run with fixture input |
| A040 | `fixtures/compiler-bootstrap-borrowed-message-arguments.oox` | Pass | Linked | Run with fixture input |
| A041 | `fixtures/compiler-bootstrap-nested-argument-scan.oox` | Pass | Linked | Run with fixture input |
| A042 | `fixtures/compiler-bootstrap-selector-member-chain.oox` | Pass | Linked | Run with fixture input |
| A043 | `fixtures/compiler-field-argument-type.oox` | Pass | Linked | Run with fixture input |
| A044 | `fixtures/compiler-function-local-shadow.oox` | Pass | Linked | Run with fixture input |
| A045 | `fixtures/compiler-local-shadow.oox` | Pass | Linked | Run with fixture input |
| A046 | `fixtures/compiler-nested-receiver.oox` | Pass | Linked | Run with fixture input |
| A047 | `fixtures/compiler-self-selector-scope.oox` | Pass | Linked | Run with fixture input |
| A048 | `fixtures/crypto-sha256.oox` | Pass | Linked | Run with fixture input |
| A049 | `fixtures/file-publication.oox` | Pass | Linked | Run with fixture grants for filesystem |
| A050 | `fixtures/runtime-bare-constructor-program.oox` | Pass | Linked | Run with fixture input |
| A051 | `fixtures/runtime-call-field-chain-program.oox` | Pass | Linked | Run with fixture input |
| A052 | `fixtures/runtime-configuration-program.oox` | Pass | Linked | Run with fixture grants for configuration |
| A053 | `fixtures/runtime-json-parse-program.oox` | Pass | Linked | Run with fixture input |
| A054 | `fixtures/runtime-member-read-program.oox` | Pass | Linked | Run with fixture input |
| A055 | `fixtures/runtime-member-write-program.oox` | Pass | Linked | Run with fixture input |
| A056 | `fixtures/runtime-object-program.oox` | Pass | Linked | Run with fixture input |
| A057 | `fixtures/runtime-object-state-program.oox` | Pass | Linked | Run with fixture input |
| A058 | `fixtures/runtime-selector-boundary-program.oox` | Pass | Linked | Run with fixture input |
| A059 | `fixtures/runtime-self-rebinding-program.oox` | Pass | Linked | Run with fixture input |
| A060 | `fixtures/runtime-source-files-program.oox` | Pass | Linked | Run with fixture grants for filesystem |
| A061 | `fixtures/time-random.oox` | Pass | Linked | Run with fixture grants for time_random |
| A062 | `oox-compiler-body.oox` | Budget | Linked | Run with fixture grants for configuration, filesystem |
| A063 | `oox-compiler-capture.oox` | Budget | Linked | Run with fixture grants for configuration, filesystem |
| A064 | `oox-compiler-pipeline.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem, process |
| A065 | `oox-native.oox` | Budget | Linked | Run with fixture grants for configuration, filesystem, process |
| A066 | `oox-staged-compiler.oox` | Budget | Linked | Run with fixture grants for configuration, filesystem, process |
| A067 | `runtime/artifact-digest-driver.oox` | Pass | Linked | Run with fixture grants for filesystem |
| A068 | `runtime/auth-envelope-driver.oox` | Pass | Matched | Linux output |
| A069 | `runtime/auth-json-number-driver.oox` | Pass | Matched | Linux output |
| A070 | `runtime/auth-json-syntax-driver.oox` | Pass | Matched | Linux output |
| A071 | `runtime/auth-signature-driver.oox` | Pass | Matched | Linux output |
| A072 | `runtime/auth-text-driver.oox` | Pass | Matched | Linux output |
| A073 | `runtime/buffer-index-driver.oox` | Pass | Matched | Linux output |
| A074 | `runtime/buffer-records-driver.oox` | Pass | Matched | Linux output |
| A075 | `runtime/call-frames-driver.oox` | Pass | Matched | Linux output |
| A076 | `runtime/compact-source-cursor-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A077 | `runtime/compiler-child-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A078 | `runtime/compiler-lexer-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A079 | `runtime/compiler-self-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A080 | `runtime/configuration-driver.oox` | Pass | Matched | Linux output |
| A081 | `runtime/debug-trace-driver.oox` | Pass | Matched | Linux output |
| A082 | `runtime/file-state-driver.oox` | Pass | Linked | Run with fixture grants for filesystem |
| A083 | `runtime/http-application-driver.oox` | Pass | Matched | Linux output |
| A084 | `runtime/http-body-framing-driver.oox` | Pass | Matched | Linux output |
| A085 | `runtime/http-form-driver.oox` | Pass | Matched | Linux output |
| A086 | `runtime/http-handler-recovery-driver.oox` | Pass | Linked | Run with fixture grants for server |
| A087 | `runtime/http-header-fields-driver.oox` | Pass | Matched | Linux output |
| A088 | `runtime/http-host-driver.oox` | Pass | Matched | Linux output |
| A089 | `runtime/http-legacy-url-driver.oox` | Pass | Matched | Linux output |
| A090 | `runtime/http-media-type-driver.oox` | Pass | Matched | Linux output |
| A091 | `runtime/http-request-form-driver.oox` | Pass | Matched | Linux output |
| A092 | `runtime/http-request-framing-driver.oox` | Pass | Matched | Linux output |
| A093 | `runtime/http-response-framing-driver.oox` | Pass | Matched | Linux output |
| A094 | `runtime/http-returned-response-driver.oox` | Pass | Matched | Linux output |
| A095 | `runtime/http-router-driver.oox` | Pass | Matched | Linux output |
| A096 | `runtime/http-router-properties.oox` | Pass | Linked | Run with fixture input |
| A097 | `runtime/http-server-driver.oox` | Pass | Linked | Run with fixture grants for server |
| A098 | `runtime/http-transport-driver.oox` | Pass | Linked | Run with fixture grants for server |
| A099 | `runtime/job-list-driver.oox` | Pass | Matched | Linux output |
| A100 | `runtime/job-summary-driver.oox` | Pass | Matched | Linux output |
| A101 | `runtime/json-object-driver.oox` | Pass | Matched | Linux output |
| A102 | `runtime/json-parse-driver.oox` | Pass | Matched | Linux output |
| A103 | `runtime/json-string-codec-driver.oox` | Pass | Matched | Linux output |
| A104 | `runtime/json-syntax-parser-driver.oox` | Pass | Matched | Linux output |
| A105 | `runtime/json-tree-parser-driver.oox` | Pass | Matched | Linux output |
| A106 | `runtime/local-budget-driver.oox` | Pass | Matched | Linux output |
| A107 | `runtime/local-records-driver.oox` | Pass | Matched | Linux output |
| A108 | `runtime/native-bootstrap-evidence-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A109 | `runtime/native-bootstrap-evidence-policy-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A110 | `runtime/native-bootstrap-process-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem, process |
| A111 | `runtime/native-compiler-backend.oox` | Pass | Linked | Run with fixture grants for filesystem, process |
| A112 | `runtime/native-compiler-pipeline.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem, process |
| A113 | `runtime/native-conformance.oox` | Pass | Linked | Run with fixture input |
| A114 | `runtime/native-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A115 | `runtime/native-http-transport-driver.oox` | Pass | Linked | Run with fixture grants for server |
| A116 | `runtime/native-image-integrity-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A117 | `runtime/native-image-integrity-policy-driver.oox` | Pass | Linked | Run with fixture grants for filesystem |
| A118 | `runtime/native-image-manifest-policy-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A119 | `runtime/native-image-tool-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A120 | `runtime/native-package-compiler.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem, process |
| A121 | `runtime/native-package-manifest-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A122 | `runtime/native-package-manifest-policy-driver.oox` | Pass | Matched | Linux output |
| A123 | `runtime/native-package-sources-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A124 | `runtime/native-package-sources-policy-driver.oox` | Pass | Linked | Run with fixture grants for filesystem |
| A125 | `runtime/native-pipeline-build.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem, process |
| A126 | `runtime/native-server.oox` | Pass | Linked | Run with fixture grants for server |
| A127 | `runtime/native-staged-backend.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A128 | `runtime/private-secrets-driver.oox` | Pass | Linked | Run with fixture grants for configuration |
| A129 | `runtime/program-limits-driver.oox` | Pass | Matched | Linux output |
| A130 | `runtime/return-values-driver.oox` | Pass | Matched | Linux output |
| A131 | `runtime/scalar-configured-vm.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A132 | `runtime/scalar-driver.oox` | Pass | Linked | Run with fixture input |
| A133 | `runtime/scalar-system-host.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem, time_random |
| A134 | `runtime/scalar-system-time-random.oox` | Pass | Linked | Run with fixture grants for time_random |
| A135 | `runtime/scalar-time-random-driver.oox` | Pass | Matched | Linux output |
| A136 | `runtime/session-authority-driver.oox` | Pass | Linked | Run with fixture grants for configuration, time_random |
| A137 | `runtime/session-claim-policy-driver.oox` | Pass | Matched | Linux output |
| A138 | `runtime/source-files-driver.oox` | Pass | Matched | Linux output |
| A139 | `runtime/stack-budget-driver.oox` | Pass | Matched | Linux output |
| A140 | `runtime/stack-trace-driver.oox` | Pass | Matched | Linux output |
| A141 | `runtime/staged-image-tool-driver.oox` | Pass | Linked | Run with fixture grants for configuration, filesystem |
| A142 | `runtime/string-concat-driver.oox` | Pass | Matched | Linux output |
| A143 | `runtime/string-order-driver.oox` | Pass | Matched | Linux output |
| A144 | `runtime/verified-csrf-driver.oox` | Pass | Matched | Linux output |
| A145 | `runtime/verified-session-claims-driver.oox` | Pass | Matched | Linux output |
| A146 | `runtime/webhook-signature-driver.oox` | Pass | Linked | Run with fixture grants for configuration, time_random |
