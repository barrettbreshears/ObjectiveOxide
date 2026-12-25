# Provider operation inventories

The [host ABI](../../runtime/host-abi-v1.manifest) assigns these families to
`platform-providers` in removal phase 4. The Rust bootstrap still owns the
default commands. For each family, compare the public protocol with the
interpreter, bytecode VM, language `ScalarVm` and generated C. A protocol
can describe a message with no matching host dispatch. A native helper can
work in isolation while the command still uses Rust.

| Family | What to check next |
| --- | --- |
| [Configuration](configuration.md) | Select profiles and private grants on ordinary commands. |
| [Database](database.md) | Qualify driver and transaction behavior, then checkout and inventory transitions. |
| [Time and identifiers](time_random.md) | Repeat grant and OS fault tests through ordinary commands. |
| [Models and tools](models.md) | Qualify registry, generation, streaming, embeddings and tool calls with fixtures. |
| [Jobs](jobs.md) | Preserve list and summary policy while migrating storage, workers and events. |
| [Media](media.md) | Exercise upload publication and binary responses through the service. |

Each row points to the existing OOX follow-up for integration or qualification.
Keep working implementations and test them through the relevant entry point.
A named test identifies coverage to inspect. Only commands with results in the
platform section were run for that inventory. The [finish plan](../finish-plan.md)
tracks the broader release gates.

## Reproduce the comparison

These inventories use the source tree from `526dd3c` on macOS arm64. The
documentation and inventory tests can change independently of the runtime.
Compare the shared inputs with the digests below and check each family's
additional files against that commit before reusing observations.

```sh
git diff --exit-code 526dd3c -- runtime stdlib bootstrap/engine/src harnesses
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
protocols and checks coverage of static names in `infer_static_call_type`.
Review new protocols and namespaces explicitly. The test cannot establish
dispatch parity, authority, limits or execution. For those, follow the source
and run the focused checks in each inventory.
