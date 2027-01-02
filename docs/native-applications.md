# Native application checks (OOX-70)

The [audit](../scripts/native-application-audit.mjs) covers all **146**
applications and examples in `oox.pkg`. Every entry has an explicit
execution fixture. The [entry policy
sweep](next-chats-todo.md#interpreted-lexer) separately checks
the compiler's 80,000,000 instruction budget on the import graph of each
entry. A refused admission or missing positive execution fails the audit.
The JSON report preserves both sets of results.

## Verified run

On macOS arm64 all 146 entries were admitted, reproduced byte for byte,
lowered, linked and executed with matching fixture outputs. All 16 provider
denials passed. The three [nested workloads](#nested-compiler-limits)
passed. Only self-compilation still reaches the instruction limit in the
interpreter. The [build and report hashes](next-chats-todo.md#interpreted-lexer)
identify the local run. Its entry inventory SHA-256 was
`1837e24904f6d6a331cd7ac461475f19f9a88c259333a8320b445b4192e55c22`.

## What each row checks

The audit checks the manifest and 245 source snapshots against the sweep,
uses the same staged compiler to reproduce the compiler seed and each
application, and compares the bytecode with a fresh reference package
build. It removes exactly one CLI newline before comparison. It lowers and
links only matching bytecode. The second pass can use the freshly linked
compiler stages and child binaries from the first pass. Each application
runs in a private directory with an empty environment and explicit grants.

- [Execution fixtures](../scripts/native-application-fixtures.mjs) compare
  exit status, stderr and complete stdout, including blank lines. A named
  `.ooxh` refers to the corresponding [harness](../harnesses). For structured
  receipts the audit checks all fields, referenced file bytes or digests,
  and ranges for variable process statistics. HTTP checks use actual
  loopback requests, response bytes and orderly shutdown.
- The 16 [local provider fixtures](providers/README.md#native-application-fixtures)
  first require an exact refusal without the fixture grant. Then they run
  the application with bounded local inputs. Examples using an API handler
  receive an in-process request. No external services, downloads, payments
  or persistent databases are involved.
- Three entry points (A111, A112, A125) only print their contract name and
  A134 has an empty main. These rows cover those entry points alone.
  A062–A066, A114, A120 and A127 exercise the actual compiler stages,
  package coordinator and C backend.

## Nested compiler limits

Each driver runs a small fixture inside `ScalarVm`, then interprets the
full compiler artifact from the verified package. The audit records the
second result in `verification.fullCompiler`. A077 and A078 must succeed
in the interpreter. A078 and A079 also require a separate compiled run of
the same artifact, recorded in `verification.compiledChild`.

| Task | Workload and required result | Full compiler in ScalarVm | Compiled child |
| --- | --- | --- | --- |
| A077 | Compile an imported Banner and execute its bytecode to print `owned`. | Passed | Not needed |
| A078 | Lex 350 records and compare all 1,050 tokens and the two allocated buffers. | Passed | Passed |
| A079 | Compile `compiler/ooxc.oox` and compare every byte with the original artifact. | Instruction limit | Passed |

The full compiler and the [small import](../scripts/fixtures/native-child-import.oox),
[lexer](../scripts/fixtures/native-child-lexer.oox) and
[assembler](../scripts/fixtures/native-child-assembler.txt) must produce
identical harness output. The assembler also has to report a mismatch on
a changed constant.

The [staged backend](../runtime/native-staged-backend.oox) verifies the
module digest before lowering it. With `native.value_limit` it emits a
child executable that returns a string with the module digest, instruction
count and buffer count. The executable can only reduce the active instruction
limit. The lexer gets 1,000,000 instructions and self-compilation gets
50,000,000. Both use the same 80,000,000 instruction parent profile.
The driver needs an explicit `compiler.child.engine=native` setting, a
granted executable, an isolated work directory and a new input file.
It checks the child status, diagnostics, artifact identity and instruction
count before using the result. The audit tests a mismatched artifact and
a one-instruction budget for each driver.

On macOS arm64, instrumentation of the generated driver counted
76,523,614 parent instructions for the full lexer, down from 332,528,498.
The audit also ran the unmodified driver with the 80 million limit.

The compiled lexer used 104,093 instructions and two
buffers. The compiled self-check used 32,487,357 instructions and
reproduced the 764,411-byte compiler artifact. These counts measure
the child. The interpreter also pays for decoding and executing each
child instruction inside the parent.

The interpreter still reports `native-error: instruction budget exceeded`
for A079. A clean refusal requires status 1, empty stdout and the
exact diagnostic with a final LF. The audit rejects other failures, partial
output and missing compiled evidence. A refusal on the lexer or import case fails
the audit even if the compiled output matches.

## Reproduce

Use Node 22, a system C compiler and the SQLite development headers and
library. Linux also needs OpenSSL development files. Keep generated
evidence outside Git. For an existing [staged build](compiler-contracts.md#execution-checks)
on the same inputs, reuse its pipeline and bootstrap reports.

```sh
cargo build --locked --release --manifest-path bootstrap/engine/Cargo.toml
./bin/oox build
out=build/verification/native-applications
mkdir -p "$out"
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-compiler-emit.ooxh > build/native-compiler.c
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-driver-emit.ooxh > build/native-driver.c
node scripts/native-compiler-pipeline-smoke.mjs --retain-local-build > "$out/pipeline.json"
build=$(node -p 'require("./" + process.argv[1]).localBuildArtifacts.directory' "$out/pipeline.json")
receipt=$(node -p 'require("./" + process.argv[1]).localBuildArtifacts.receiptSha256' "$out/pipeline.json")
node scripts/native-local-entry-sweep.mjs --local-build "$build" "$receipt" > "$out/sweep.json"
node scripts/native-bootstrap-verify.mjs > "$out/full-bootstrap.json"
node scripts/native-application-audit.mjs --local-build "$build" "$receipt" \
  "$out/sweep.json" build/bytecode "$out/full-bootstrap.json" > "$out/applications.json"
node --test scripts/native-application-audit.test.mjs scripts/native-provider-fixtures.test.mjs scripts/native-tcp-smoke.test.mjs
```

The default bootstrap report is `full-bootstrap.json` beside the sweep.
Image checks use the verified report, source, bytecode, C and linked
`oox-native.oox` binary. This binary uses the bootstrap optimization level
(`-O2` or Linux `-O1`). Other rows use C11 and `-O0`. The JSON report
records the platform, architecture, receipt, report and inventory hashes,
per-entry evidence and separate counts for positive matches and full
compiler refusals. Installation, production provider support and other
platforms require independent qualification.

The package manifest has SHA-256
`03c9d2b69c4096876ac3be12ff1cb13acefe87911656981ac5769581a2bc9a67`.

## Entry checks

| Task | Entry | Required execution check |
| --- | --- | --- |
| A001 | `compiler-import-lexer-driver.oox` | `compiler-import-lexer.ooxh` |
| A002 | `compiler-lexer-chunks-driver.oox` | 16,385 identifier tokens across the chunk boundary |
| A003 | `compiler-linked-policy-driver.oox` | `compiler-linked-policy.ooxh` |
| A004 | `compiler-return-scan-driver.oox` | `compiler-return-scan.ooxh` |
| A005 | `examples/ai-first.oox` | Local provider, configured model registry and core.ooxh output |
| A006 | `examples/api.oox` | `compiler-bootstrap-vm-api.ooxh` |
| A007 | `examples/async-job.oox` | Local provider, in-memory job and core.ooxh output |
| A008 | `examples/cluster-runtime.oox` | Local provider, peer callbacks and core.ooxh output |
| A009 | `examples/commerce-webhook.oox` | Local provider, in-memory SQLite migration and GET /catalog |
| A010 | `examples/compile-shape.oox` | `clicked` |
| A011 | `examples/compiler-scan.oox` | `core.ooxh` scanner output including blank lines |
| A012 | `examples/database.oox` | Local provider, in-memory SQLite statements and core.ooxh output |
| A013 | `examples/delegates.oox` | Local provider, decoded upload and core.ooxh output |
| A014 | `examples/durable-jobs.oox` | Local provider, in-memory jobs and core.ooxh output |
| A015 | `examples/embeddings.oox` | Local provider, embedding registry and core.ooxh output |
| A016 | `examples/hello.oox` | `Hello from Objective Oxide` |
| A017 | `examples/image-job.oox` | Local provider, image job and core.ooxh output |
| A018 | `examples/image-worker-job.oox` | Local provider, offline image worker and core.ooxh output |
| A019 | `examples/local-llm.oox` | Local provider, imported GET /health handler |
| A020 | `examples/media.oox` | Local provider, POST /upload and decoded upload bytes |
| A021 | `examples/messaging.oox` | `clicked` |
| A022 | `examples/model-jobs.oox` | Local provider, pending text and embedding jobs |
| A023 | `examples/native-buffers.oox` | `native-buffers.ooxh` |
| A024 | `examples/native-capabilities.oox` | `native-capabilities.ooxh` |
| A025 | `examples/native-constructor-statements.oox` | `native-constructor-statements.ooxh` |
| A026 | `examples/native-cursors.oox` | `native-cursors.ooxh` |
| A027 | `examples/native-functions.oox` | `native-functions.ooxh` |
| A028 | `examples/native-json.oox` | `native-json.ooxh` |
| A029 | `examples/native-numbers.oox` | `native-numbers.ooxh` |
| A030 | `examples/native-objects.oox` | `native-objects.ooxh` |
| A031 | `examples/native-program-tables.oox` | `native-program-tables.ooxh` |
| A032 | `examples/native-storage.oox` | `native-storage.ooxh` |
| A033 | `examples/native-strings.oox` | `native-strings.ooxh` |
| A034 | `examples/nested-import-main.oox` | `nested import` |
| A035 | `examples/results.oox` | `catalog-title` followed by `missing` |
| A036 | `examples/server.oox` | Local provider, GET /health handler |
| A037 | `examples/tools.oox` | Local provider, tool registry and core.ooxh output |
| A038 | `examples/typed-jobs.oox` | Local provider, typed job callback prints `done` |
| A039 | `examples/vm-json.oox` | `compiler-bootstrap-vm-json.ooxh` |
| A040 | `fixtures/compiler-bootstrap-borrowed-message-arguments.oox` | `compiler-bootstrap-borrowed-message-arguments.ooxh` |
| A041 | `fixtures/compiler-bootstrap-nested-argument-scan.oox` | `compiler-bootstrap-nested-argument-scan.ooxh` |
| A042 | `fixtures/compiler-bootstrap-selector-member-chain.oox` | `compiler-bootstrap-selector-member-chain.ooxh` |
| A043 | `fixtures/compiler-field-argument-type.oox` | `compiler-field-argument-type.ooxh` |
| A044 | `fixtures/compiler-function-local-shadow.oox` | `compiler-function-local-shadow.ooxh` |
| A045 | `fixtures/compiler-local-shadow.oox` | `compiler-local-shadow.ooxh` |
| A046 | `fixtures/compiler-nested-receiver.oox` | `compiler-nested-receiver.ooxh` |
| A047 | `fixtures/compiler-self-selector-scope.oox` | `compiler-self-selector-scope.ooxh` |
| A048 | `fixtures/crypto-sha256.oox` | `crypto-sha256.ooxh` |
| A049 | `fixtures/file-publication.oox` | Published bytes 0 through 255 and success count |
| A050 | `fixtures/runtime-bare-constructor-program.oox` | `runtime-bare-constructor.ooxh` |
| A051 | `fixtures/runtime-call-field-chain-program.oox` | `runtime-call-field-chain.ooxh` |
| A052 | `fixtures/runtime-configuration-program.oox` | Reads before and after setting a value, then an empty line |
| A053 | `fixtures/runtime-json-parse-program.oox` | Exact JSON including signed minimum, sorted keys and nested values |
| A054 | `fixtures/runtime-member-read-program.oox` | `runtime-member-read.ooxh` |
| A055 | `fixtures/runtime-member-write-program.oox` | `runtime-member-write.ooxh` |
| A056 | `fixtures/runtime-object-program.oox` | `runtime-scalar-vm.ooxh` |
| A057 | `fixtures/runtime-object-state-program.oox` | `runtime-object-state.ooxh` |
| A058 | `fixtures/runtime-selector-boundary-program.oox` | `runtime-selector-boundary.ooxh` |
| A059 | `fixtures/runtime-self-rebinding-program.oox` | `runtime-self-rebinding.ooxh` |
| A060 | `fixtures/runtime-source-files-program.oox` | Granted source content and missing source |
| A061 | `fixtures/time-random.oox` | `time-random.ooxh` |
| A062 | `oox-compiler-body.oox` | Hello World bytecode from a verified capture receipt |
| A063 | `oox-compiler-capture.oox` | Source graph, lexical, discovery and debug file hashes |
| A064 | `oox-compiler-pipeline.oox` | Hello World bytecode from the capture and body child processes |
| A065 | `oox-native.oox` | Hello World bytecode from the native compiler |
| A066 | `oox-staged-compiler.oox` | Hello World bytecode from the staged compiler |
| A067 | `runtime/artifact-digest-driver.oox` | `runtime-artifact-digest.ooxh` |
| A068 | `runtime/auth-envelope-driver.oox` | `runtime-auth-envelope.ooxh` |
| A069 | `runtime/auth-json-number-driver.oox` | `runtime-auth-json-number.ooxh` |
| A070 | `runtime/auth-json-syntax-driver.oox` | `runtime-auth-json-syntax.ooxh` |
| A071 | `runtime/auth-signature-driver.oox` | `runtime-auth-signature.ooxh` |
| A072 | `runtime/auth-text-driver.oox` | `runtime-auth-text.ooxh` |
| A073 | `runtime/buffer-index-driver.oox` | `runtime-buffer-index.ooxh` |
| A074 | `runtime/buffer-records-driver.oox` | `runtime-buffer-records.ooxh` |
| A075 | `runtime/call-frames-driver.oox` | `runtime-call-frames.ooxh` |
| A076 | `runtime/compact-source-cursor-driver.oox` | `runtime-compact-source-cursor.ooxh` |
| A077 | `runtime/compiler-child-driver.oox` | Import fixture and full compiler executed in ScalarVm |
| A078 | `runtime/compiler-lexer-driver.oox` | Full lexer executed in ScalarVm and as a compiled child |
| A079 | `runtime/compiler-self-driver.oox` | Assembler fixture and compiled self-reproduction, with separate interpreter probe |
| A080 | `runtime/configuration-driver.oox` | `runtime-configuration.ooxh` |
| A081 | `runtime/debug-trace-driver.oox` | `runtime-debug-trace.ooxh` |
| A082 | `runtime/file-state-driver.oox` | `runtime-file-state.ooxh` |
| A083 | `runtime/http-application-driver.oox` | `runtime-http-application.ooxh` |
| A084 | `runtime/http-body-framing-driver.oox` | `runtime-http-body-framing.ooxh` |
| A085 | `runtime/http-form-driver.oox` | `runtime-http-form.ooxh` |
| A086 | `runtime/http-handler-recovery-driver.oox` | `runtime-http-handler-recovery.ooxh` |
| A087 | `runtime/http-header-fields-driver.oox` | `runtime-http-header-fields.ooxh` |
| A088 | `runtime/http-host-driver.oox` | `runtime-http-host.ooxh` |
| A089 | `runtime/http-legacy-url-driver.oox` | `runtime-http-legacy-url.ooxh` |
| A090 | `runtime/http-media-type-driver.oox` | `runtime-http-media-type.ooxh` |
| A091 | `runtime/http-request-form-driver.oox` | `runtime-http-request-form.ooxh` |
| A092 | `runtime/http-request-framing-driver.oox` | `runtime-http-request-framing.ooxh` |
| A093 | `runtime/http-response-framing-driver.oox` | `runtime-http-response-framing.ooxh` |
| A094 | `runtime/http-returned-response-driver.oox` | `runtime-http-returned-response.ooxh` |
| A095 | `runtime/http-router-driver.oox` | `runtime-http-router.ooxh` |
| A096 | `runtime/http-router-properties.oox` | `runtime-http-router-properties.ooxh` |
| A097 | `runtime/http-server-driver.oox` | `runtime-http-server.ooxh` |
| A098 | `runtime/http-transport-driver.oox` | `runtime-http-transport.ooxh` |
| A099 | `runtime/job-list-driver.oox` | `runtime-job-list.ooxh` |
| A100 | `runtime/job-summary-driver.oox` | `runtime-job-summary.ooxh` |
| A101 | `runtime/json-object-driver.oox` | `runtime-json-object.ooxh` |
| A102 | `runtime/json-parse-driver.oox` | `runtime-json-parse.ooxh` |
| A103 | `runtime/json-string-codec-driver.oox` | `runtime-json-string-codec.ooxh` |
| A104 | `runtime/json-syntax-parser-driver.oox` | `runtime-json-syntax-parser.ooxh` |
| A105 | `runtime/json-tree-parser-driver.oox` | `runtime-json-tree-parser.ooxh` |
| A106 | `runtime/local-budget-driver.oox` | `runtime-local-budget.ooxh` |
| A107 | `runtime/local-records-driver.oox` | `runtime-local-records.ooxh` |
| A108 | `runtime/native-bootstrap-evidence-driver.oox` | Nine verified image snapshots |
| A109 | `runtime/native-bootstrap-evidence-policy-driver.oox` | `runtime-native-bootstrap-evidence.ooxh` |
| A110 | `runtime/native-bootstrap-process-driver.oox` | Stage 10 resource receipt and nested import child output |
| A111 | `runtime/native-compiler-backend.oox` | `native compiler backend contract` |
| A112 | `runtime/native-compiler-pipeline.oox` | `native compiler pipeline contract` |
| A113 | `runtime/native-conformance.oox` | `compiler-native-c.ooxh` |
| A114 | `runtime/native-driver.oox` | Exact C for Hello World |
| A115 | `runtime/native-http-transport-driver.oox` | HTTP response bytes and closed loopback transport |
| A116 | `runtime/native-image-integrity-driver.oox` | Nine verified image snapshots |
| A117 | `runtime/native-image-integrity-policy-driver.oox` | `runtime-native-image-integrity.ooxh` |
| A118 | `runtime/native-image-manifest-policy-driver.oox` | `runtime-native-image-manifest.ooxh` |
| A119 | `runtime/native-image-tool-driver.oox` | Bootstrap seed image inspection |
| A120 | `runtime/native-package-compiler.oox` | Package artifact and completion receipts |
| A121 | `runtime/native-package-manifest-driver.oox` | Exact manifest graph |
| A122 | `runtime/native-package-manifest-policy-driver.oox` | `runtime-native-package-manifest.ooxh` |
| A123 | `runtime/native-package-sources-driver.oox` | Source hashes and inventory |
| A124 | `runtime/native-package-sources-policy-driver.oox` | `runtime-native-package-sources.ooxh` |
| A125 | `runtime/native-pipeline-build.oox` | `native pipeline build contract` |
| A126 | `runtime/native-server.oox` | Six loopback responses, shutdown counts and port reuse |
| A127 | `runtime/native-staged-backend.oox` | Exact C for Hello World using the bytecode digest |
| A128 | `runtime/private-secrets-driver.oox` | `runtime-private-secrets.ooxh` |
| A129 | `runtime/program-limits-driver.oox` | `runtime-program-limits.ooxh` |
| A130 | `runtime/return-values-driver.oox` | `runtime-return-values.ooxh` |
| A131 | `runtime/scalar-configured-vm.oox` | Hello World bytecode in the configured VM |
| A132 | `runtime/scalar-driver.oox` | `runtime-scalar-vm.ooxh` |
| A133 | `runtime/scalar-system-host.oox` | Hello World bytecode in the system host VM |
| A134 | `runtime/scalar-system-time-random.oox` | Empty main, clock and entropy denied |
| A135 | `runtime/scalar-time-random-driver.oox` | `scalar-time-random.ooxh` |
| A136 | `runtime/session-authority-driver.oox` | `runtime-session-authority.ooxh` |
| A137 | `runtime/session-claim-policy-driver.oox` | `runtime-session-claim-policy.ooxh` |
| A138 | `runtime/source-files-driver.oox` | `runtime-source-files.ooxh` |
| A139 | `runtime/stack-budget-driver.oox` | `runtime-stack-budget.ooxh` |
| A140 | `runtime/stack-trace-driver.oox` | `runtime-stack-trace.ooxh` |
| A141 | `runtime/staged-image-tool-driver.oox` | Staged compiler evidence bound to the receipt and inventory |
| A142 | `runtime/string-concat-driver.oox` | `runtime-string-concat.ooxh` |
| A143 | `runtime/string-order-driver.oox` | `runtime-string-order.ooxh` |
| A144 | `runtime/verified-csrf-driver.oox` | `runtime-verified-csrf.ooxh` |
| A145 | `runtime/verified-session-claims-driver.oox` | `runtime-verified-session-claims.ooxh` |
| A146 | `runtime/webhook-signature-driver.oox` | `runtime-webhook-signature.ooxh` |
