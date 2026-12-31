# Files, directories and persistence (OOX-75)

[Platform providers, phase 4](README.md) · [Snapshot rules](../scalar-byte-files.md)
· [Publication](../native-file-publication.md) · [Directory capture](../native-source-imports.md)

The public API here consists of typed static calls in `runtime.rs`. The Rust
interpreter and bytecode VM read live paths for the first four operations.
They refuse the remaining native-only calls. The C emitter in `native-c.oox`
requires the filesystem capability and explicit grants. The manifest's
`harnesses/runtime-conformance-host-capabilities.ooxh` covers only a sample.

| Call | Semantic owner, behavior and limit | Coverage to run | Next |
| --- | --- | --- | --- |
| `File.read` | Rust requires a regular UTF-8 file up to 8 MiB. ScalarVm reads granted text. Native reads a startup source snapshot. | `runtime-source-files.ooxh` | OOX-91 |
| `File.exists` | Rust tests path existence, which can include a directory. ScalarVm checks text bindings. Qualify the native result on raw-only grants. | `file_exists_reports_available_paths` | OOX-91 |
| `File.readBytes` | Rust requires a regular file up to 8 MiB. ScalarVm preserves octets and encodes text as UTF-8. Native accepts source and asset snapshots. | `bytes-files.ooxh` | OOX-91 |
| `File.existsBytes` | Rust checks for a regular file. ScalarVm includes empty raw and text bindings. Test missing native grants separately. | `scalar_byte_file_snapshots_native_profiles` | OOX-91 |
| `File.snapshotMode` | Startup descriptor metadata, mask 07777. Up to 256 source and asset grants share 8 MiB. | `native-snapshot-mode-smoke.mjs` | OOX-91 |
| `File.readArtifact` | Dedicated immutable UTF-8 inputs, four grants of 8 MiB each. ScalarVm explicitly refuses. | `native_artifact_snapshots_have_explicit_bounded_read_only_authority` | OOX-91 |
| `File.publishBytes` | Replace through a pinned parent under an output grant. Outputs share 64 slots and each write permits 8 MiB. | `file-publication.ooxh`, `native-file-publication-smoke.mjs` | OOX-91 |
| `File.publishNewBytes` | Same ordinary grant, exclusive creation. Preserve existing targets. | `native_exclusive_publication_preserves_targets_and_classifies_commit_faults` | OOX-91 |
| `File.publishExecutableBytes` | Separate executable grant, mode 0755. Reject substitution of an ordinary grant. | `native-file-publication-smoke.mjs` | OOX-91 |
| `Directory.snapshotMode` | Read-only directory grant, 32 slots. Return permission and special bits. | `directory_snapshot_mode_is_typed_and_native_only` | OOX-91 |
| `Directory.snapshotIdentity` | Same metadata snapshot. Retain device and inode as decimal strings. | `native-directory-snapshot-smoke.mjs` | OOX-91 |
| `Directory.captureSource` | Descriptor-relative regular UTF-8 file. Up to 32 roots and 4,096 captures share the source byte budget. | `native_source_directory_authority_confinement_and_resource_boundaries` | OOX-91 |
| `Directory.captureSourceBounded` | Constrain the capture by both the caller's 0–8 MiB allowance and remaining bytes before reading. | `native_source_directory_bounded_observes_pre_read_refusal_and_growth_probe` | OOX-91 |
| `Directory.tryCaptureSourceBounded` | Same grant and limits. Report a missing component or invalid UTF-8 without returning file data. Charge one capture slot and all bytes read for either result. | `native_source_directory_bounded_enforces_byte_allowances_and_remaining_budget`, `native-compiler-capture-smoke.mjs` | OOX-91 |
| `Directory.createNew` | Up to 16 new roots, mode 0700, require absent destination. | `native-directory-smoke.mjs` | OOX-91 |
| `Directory.createChild` | Parent must be an owned root or acknowledged child. Limit of 64 retained child descriptors. | `native-directory-smoke.mjs` | OOX-91 |
| `Directory.identity` | Read created root identity before further writes or cleanup. | `directory_creation_is_typed_and_rejects_bootstrap_execution` | OOX-91 |
| `Directory.publishNew` | Exclusive rename of owned tree. Both keys require new-directory grants. | `native_directory_commit_preserves_owned_trees_and_rejects_replacement` | OOX-91 |

## Consumers

- **OOX-91** covers discovery from `oox.pkg`, root-relative import collection
  and forwarding authority. Test `native-source-collector-smoke.mjs` and
  `native-source-transfer-smoke.mjs` alongside OOX-89. Language
  [SourceFiles](../../runtime/source-files.oox) validates logical paths,
  grants, looks up and reads text within configured binding and character
  limits. ScalarVm defaults to 64 shared names with an independent 8 MiB
  raw payload budget. Check duplicate modes and recovery.
- **OOX-90** covers [FileState](../file-state.md). Initialization picks a
  snapshot or fallback under the caller's 0–8 MiB ceiling. Check `available`,
  `hasSnapshot`, `read`, `replace:`, `diagnostic` and `syncAcknowledged`
  with `runtime-file-state.ooxh` and `native-file-state-smoke.mjs`. A negative
  result preserves state. Zero publishes without directory sync acknowledgement.
  One acknowledges sync. Do not retry a committed write on zero.
- **OOX-125 and OOX-128** cover the distinct Rust [media root](media.md),
  uploads and file responses. The native HTTP file helper uses granted
  snapshots. Compare the 12 MiB reference response ceiling with the 8 MiB
  native composition bound in `runtime-http-file-response.ooxh`.

## Platform evidence

At `9fa6f45` with the [shared inputs](README.md), 11 harness checks and
seven focused release-mode Rust tests passed on macOS arm64. These include native
artifact and child snapshot tests. The unoptimized
Rust build hit the 30-second VM deadline lowering the child snapshot fixture.
The other named checks are follow-ups.
Linux and integration with ordinary commands remain open.

```sh
./bin/oox harness harnesses/runtime-source-files.ooxh harnesses/bytes-files.ooxh harnesses/runtime-file-state.ooxh harnesses/file-publication.ooxh harnesses/runtime-http-file-response.ooxh harnesses/runtime-conformance-host-capabilities.ooxh
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- file_exists_reports_available_paths native_artifact_ scalar_byte_file_snapshot
```
