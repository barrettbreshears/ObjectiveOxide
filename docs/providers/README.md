# Runtime and provider operation inventories

The [host ABI](../../runtime/host-abi-v1.manifest) assigns phases 1 and 2 to
`compiler-runtime`, 3 to `server-runtime`, 4 to `platform-providers` and 5 to
`release-engineering`. The Rust bootstrap still owns the
default commands. For each family, compare the public protocol with the
interpreter, bytecode VM, language `ScalarVm` and generated C. A protocol
can describe a message with no matching host dispatch. A native helper can
work in isolation while the command still uses Rust.

| Family | What to check next |
| --- | --- |
| [Compiler](../compiler-contracts.md) | Resolve front-end differences and verify each application artifact. |
| [Runtime](runtime.md) | Qualify value semantics, execution, memory and provider boundaries. |
| [HTTP server](server.md) | Qualify listener policy, framing, handlers, deadlines, metrics and streaming. |
| [Filesystem](filesystem.md) | Compare ambient reads, child snapshots and descriptor-bound publication. |
| [Configuration](configuration.md) | Select profiles and private grants on ordinary commands. |
| [Database](database.md) | Qualify driver and transaction behavior, then checkout and inventory transitions. |
| [Time and identifiers](time_random.md) | Repeat grant and OS fault tests through ordinary commands. |
| [Models and tools](models.md) | Qualify registry, generation, streaming, embeddings and tool calls with fixtures. |
| [Jobs](jobs.md) | Preserve list and summary policy while migrating storage, workers and events. |
| [Media](media.md) | Exercise upload publication and binary responses through the service. |
| [Cluster](cluster.md) | Reconcile peer sends, qualify routing and test delegate delivery. |
| [Packaging](packaging.md) | Qualify source plans, artifacts, editor operations, installation and release checks. |

Each row points to an OOX follow-up or a local task for integration or qualification.
Keep working implementations and test them through the relevant entry point.
A named test identifies coverage to inspect. Each platform section lists the checks
run for that family. Shared checks appear below. The [finish plan](../finish-plan.md)
tracks the broader release gates.

## Native application fixtures

The [application audit](../native-applications.md) exercises 16 examples that
need local adapters. The [C backend](../../runtime/native-c.oox) checks
declared capabilities and static call arities, emits typed handles and keeps
ordinary object messages on the usual dispatch path. Without a linked adapter,
these executables exit before entering the program. The
[audit adapter](../../scripts/fixtures/native-providers.h) requires both a
compiler-supplied header and an explicit process input. Each
[fixture](../../scripts/native-provider-fixtures.mjs) verifies refusal without
that input, then checks exit status, empty stderr and the entire output stream.
The report includes the adapter digest for each application.

| Examples | What the fixture executes | What remains open |
| --- | --- | --- |
| `async-job`, `durable-jobs`, `typed-jobs` | An in-memory job table, completion callbacks, ID lookups and cancellation | Persistence, concurrent workers and restart recovery |
| `ai-first`, `embeddings`, `image-job`, `image-worker-job`, `model-jobs`, `tools` | Registry lookup, application functions, held jobs and an offline image worker failure with delegate delivery | Live inference, provider supervision, streaming and remote tools |
| `cluster-runtime`, `delegates` | Peer discovery, accepted and failed routing callbacks, base64 decoding and upload callbacks | Remote peers and durable media publication |
| `database`, `commerce-webhook` | [SQLite](../../scripts/fixtures/native-provider-sqlite.h) executes the statements, bound parameters, migration and catalog query in memory | Persistent stores, checkout, payments and PostgreSQL |
| `server`, `local-llm`, `media`, `commerce-webhook` | One registered handler per application, invoked in process with a controlled request and checked status, content type and body | Other routes, real HTTP traffic and service lifecycle |

The server fixtures use an ephemeral loopback listener and close it before
dispatch. No external request, model download or payment is made. SQLite uses
the locator as a grant identity and always opens a private in-memory database.
An authorizer restricts SQL operations. Uploads go to a bounded memory buffer.
These checks cover application execution only. The platform inventories below
describe the earlier comparison, and production provider qualification remains
separate.

After building the bootstrap engine, run the focused denial and data checks
with `node --test scripts/native-provider-fixtures.test.mjs`. Linux builds
need the SQLite development headers and library (`libsqlite3-dev` on Ubuntu).

## Reproduce the comparison

These inventories use the source tree from `526dd3c` on macOS arm64. The
documentation and inventory tests can change independently of the runtime.
Compare the shared inputs with the digests below and check each family's
additional files against that commit before reusing observations. The
comparison excludes the packaging regression test updated in OOX-83.

```sh
git diff --exit-code 526dd3c -- runtime stdlib bootstrap/engine/src harnesses compiler examples fixtures ':!bootstrap/engine/src/package_admission_tests.rs'
shasum -a 256 runtime/host-abi-v1.manifest bootstrap/engine/src/runtime.rs runtime/scalar-vm.oox runtime/native-c.oox
node --test scripts/provider-inventory.test.mjs
```

| Shared input | SHA-256 |
| --- | --- |
| ABI manifest | `986a14a47d7b1a5142147f1fd39946fd07d164fc59dadec471c751f7b6a1c0a4` |
| Reference dispatch | `3587701b0b5570b379d2b67ccdf48b47ec3e1df627410b60c26412c238bcfb21` |
| Scalar VM | `33bcbb73ad235c7ec2202ca2844b0099398296d1c7016a010148a8be240dd821` |
| Native backend | `d3a29e7f9d487f9ec44ade69f59b67f73571492b85050427b995bc9553677c08` |

The Node test compares the listed selectors with the selected standard library
protocols. It also checks static names in `infer_static_call_type` and the
typed database, model, tool and peer selectors in `infer_message_type`.
Review new protocols and namespaces explicitly. The test cannot establish
dispatch parity, authority, limits or execution. For those, follow the source
and run the focused checks in each inventory.

## Cross-platform evidence

The [Ubuntu Core language run](https://github.com/barrettbreshears/ObjectiveOxide/actions/runs/51864494196)
on `0f1eee1` passed all 46 checks on the same tree as `526dd3c`. The
macOS arm64 core run matched. Both included the registry and tool examples,
harness switching, SQLite, manual and durable jobs, upload notifications and
the cluster loopback refusal. These cover the bootstrap path. The per-family
Linux gaps concern tests outside this core run and native execution.

```sh
git diff --exit-code 526dd3c 0f1eee1
./bin/oox harness harnesses/core.ooxh
```

On macOS arm64 the same [retained compiler](../finish-plan.md#admission-evidence)
also passed four optimized and sanitized configuration profiles. The staged
serve fixture handled a loopback request and refused missing and unsafe secret
files. Reproduction requires the local build.

```sh
node scripts/native-configuration-vm-smoke.mjs --local-build build/verified-pipeline-Nnby6A 37995f009dc9a35544dd1ee74f819fd6f91c682e6f3e444d52872a4c2d15bf3c
node scripts/native-serve-secret-smoke.mjs build/verified-pipeline-Nnby6A 37995f009dc9a35544dd1ee74f819fd6f91c682e6f3e444d52872a4c2d15bf3c
```

## Reproduce the dispatch gaps

These small programs isolate the call from server setup. Run them after
the Cargo build from the repository root. The last program deliberately uses
the protocol name instead of the implemented `Job.start` call.

```sh
mkdir -p build
probes=$(mktemp -d build/provider-probes.XXXXXXXX) || exit 1
for call in 'Media.mime("media/a.png")' 'Service.peers()' 'Model.active()' 'Job.submit("test")'
do
  printf 'fn main() { println(%s); }\n' "$call" > "$probes/main.oox"
  ./bin/oox run "$probes/main.oox" || echo "source refused $call"
  ./bin/oox vm-bootstrap "$probes/main.oox" || echo "VM path refused $call"
done
rm "$probes/main.oox"
rmdir "$probes"
```

| Call | Source interpreter on macOS arm64 | Bootstrap VM path | Follow-up |
| --- | --- | --- | --- |
| `Media.mime` | Printed `image/png` | Unknown bytecode function | OOX-125 |
| `Service.peers` | Printed the registered names, which depend on the local registry | Unknown bytecode function | OOX-129 |
| `Model.active` | Printed the active name, `vision` with defaults | Unknown bytecode function | OOX-113 |
| `Job.submit` | Unknown static call | Compiler rejected the unsupported static call before execution | OOX-121 |
