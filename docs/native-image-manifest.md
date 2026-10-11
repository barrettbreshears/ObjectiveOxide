# Language-Owned Image Manifest Creation

`NativeImageManifest` creates the actual format-3 native compiler image manifest
from nine explicitly granted payload snapshots. It uses the existing JSON object/
array encoder and SHA-256 provider, not a host JSON parser or a handwritten JSON
serializer. Fixed metadata, command inventory and sorted payload inventory live
in `.oox`. It returns a Json object with `error` and `manifest` String fields;
failure returns a diagnostic and an empty manifest.

Before constructing records, it requires a text bootstrap-report grant and checks
the existing `NativeBootstrapEvidence` schema, twenty ordered successful stages,
claims, byte counts, artifact header and six bundled-payload relationships. Every
payload must be present, nonempty and at most 8 MiB. Sizes and lowercase SHA-256
are derived from exact bytes, including raw binary payloads. The emitted object
is checked against `NativeImageIntegrity` before being returned. This final
self-digest check proves internal policy consistency, not external trust.

The native tool exposes this operation without changing its verify invocation:

```sh
sh scripts/build-native-image-verifier.sh /absolute/path/to/trusted-native-image /absolute/path/to/new-tool-directory
/absolute/path/to/new-tool-directory/oox-image-verify --emit-manifest /absolute/path/to/candidate-image > /tmp/image-manifest.json
```

The emitter neither requires nor reads `manifest.json` in the candidate directory.
An existing manifest is ignored, even if malformed. It prints one complete
compact JSON document followed by a newline only after all checks pass. Failure
has nonzero status, a stderr diagnostic and no partial manifest on stdout.
The library's manifest String does not include the command's transport newline;
hash the exact bytes of the document distributed to consumers, including any
newline. Verification continues to require a separately trusted digest:

```sh
/absolute/path/to/new-tool-directory/oox-image-verify /absolute/path/to/candidate-image TRUSTED_MANIFEST_SHA256
```

Do not emit a manifest for an untrusted image, hash that result and describe the
image as authenticated. Generation records supplied bytes; it does not establish
their provenance. In particular, executable payload bytes are hashed but not
proven to have been built from the bundled C or source code. Neither operation
executes candidate entrypoints. The existing Rust-replacement flag remains false.

## Atomic Publication

The native adapter also accepts an explicit write operation:

```sh
/absolute/path/to/new-tool-directory/oox-image-verify --publish-manifest /absolute/path/to/candidate-image
```

It generates and validates metadata from the same nine snapshots, then publishes
exactly the emission bytes (including the final newline) to `manifest.json`.
The adapter grants only that output locator; the language driver invokes
`File.publishBytes` only after validation succeeds. An absent destination is
created and an existing regular manifest, even malformed, is atomically replaced
with mode 0600. Existing hard-link aliases retain the old inode and contents.
Symlink and non-regular destinations are rejected by output admission.

Success prints `native image manifest published` only after file sync, rename and
directory-sync acknowledgement. Failures before rename preserve the destination
and report `image manifest publication not committed`. A directory-sync failure
after rename reports `image manifest committed without directory sync acknowledgement`
with nonzero status and no success stdout: the new manifest is already visible,
so this outcome must not be treated as a rollback or an uncommitted write.
Validation failures also leave the manifest unchanged. Temporary publication
files are cleaned on the tested error paths.

This is a single-file operation on admitted snapshots, not a multi-file image
transaction. It does not freeze the live payload directory, authenticate the
image, establish a trust pin, or provide compare-and-swap/concurrent-writer
ordering. Do not publish into a shared or concurrently modified image directory.
Fresh bootstrap exports now use the broader `publish-image` operation to publish
the nine payloads and then the manifest. Neither operation implements installation.
See [Native Image Assembly](native-image-assembly.md).
Source and bootstrap-VM execution intentionally reject publication because their
host does not implement native output grants; they retain the old file. Manifest
generation still has source/VM/native semantic parity. Publication acceptance is
native optimized/sanitized execution, not source/VM write support.

## Boundary

Fresh `native-bootstrap-verify.mjs --export` runs compile the `.oox` tool
with the verified regenerated native compiler and invoke `publish-image` with
ten fixed output grants. The native process validates snapshots, generates the
document and publishes nine payloads followed by `manifest.json`; it must exit
zero with exactly the assembly acknowledgement before the exporter accepts it.
JavaScript stages input snapshots, serializes the bootstrap report, creates
directories, transports the two fixed executable grants, checks metadata
against the compatibility schema and performs host verification. It writes none
of the ten image files and does not serialize the manifest on this export path.
`NativeImageManifest.executable` chooses the two executable roles. Native
publication sets mode 0755 before file sync/rename; the adapter verifies those
modes and never calls chmod. All other image files remain mode 0600.

The adapter checks the published path is a regular file, has mode 0600 and has
1..16384 bytes before reading it; it then verifies metadata and payloads without
rewriting the published bytes or inode. Failed native execution, a missing file,
bad permissions/size/metadata or changed payloads reject the export and clean
only the directory with the originally captured device/inode identity. A
directory-sync failure after manifest rename rejects the whole still-owned
export, rather than publishing an accepted image with a durability warning.
Directory creation and export-parent cleanup are not newly synchronized,
so this does not establish durable whole-bundle publication.

The low-level `writeCompilerImage` API retains legacy serialization and the
earlier byte-writer callback for other callers and synthetic fixtures. The
native bootstrap path exclusively supplies an image publisher callback; ambiguous or
non-function adapters are rejected before directory creation. Callbacks are
trusted host adapters, not an authenticity or sync-proof mechanism for arbitrary
callers. Native success acknowledgement is checked by the production adapter.
The native command can generate a manifest without Rust or Node, but the default
package/server CLI is unchanged. POSIX shell adapts fixed paths/grants and OS
metadata, including executable permissions. Snapshot admission retains existing
8 MiB aggregate limits. The creation library has no ambient native reads or
writes. The explicit publication command adds one output-file grant through the
existing native publication provider; it adds no directory creation, signing or
activation. Neither shell redirection nor single-file publication is
transactional image installation.

The fixed twenty resource records describe compiler bootstrap stages, not the
subsequent manifest-helper compilation/packaging work. That work has existing
native profile and child timeout/output bounds, but no new physical CPU/RSS
acceptance claim. Linux links the helper to the existing OpenSSL provider.

Signed provenance/trust roots, atomic live-directory identities, bundle creation/
installation/upgrade/rollback, provider/default-host migration, physical resource
acceptance and clean Linux/staging remain open. Generation's successful evidence
checks do not prove the report author actually ran its claimed bootstrap stages.

## Verification

```sh
./bin/oox harness harnesses/runtime-native-image-manifest.ooxh
node scripts/native-image-verifier-tool-smoke.mjs /absolute/path/to/trusted-native-image
```

The tool suite covers verification and emission in optimized and ASan/UBSan
variants, deterministic repeated output, semantic equivalence with the original
image manifest, no-manifest/malformed-existing-manifest operation, a verification
round trip, tampered evidence/source, failed stages, empty payloads, raw-only
report grants, nonzero failures with empty stdout and no candidate execution.
When the release bootstrap engine is present, two additional full-image runs
compare source and bootstrap-VM output semantically with native output. These
test-only Rust executions are parity evidence, not native command dependencies.
CI already builds that engine before the tool suite.

## Local Evidence

### Native Export Publication

The fresh macOS ARM64 image
`build/install/native-published-manifest-export-2026-10-08` passes twenty exact
native bootstrap stages and exports through the native publisher callback.
Its format-3 manifest is a regular mode-0600 file of 1,426 bytes and matches the
accepted native emitter's bytes exactly. The separately installed native tool
verifies the resulting image using the captured test digest. That digest is test
evidence, not an externally authenticated production trust pin.

All 108 script tests pass. New adapter cases prove that accepted publication
preserves exact bytes and inode, rejects missing/empty/oversized/non-regular or
badly permissioned metadata, detects JSON/schema/payload inconsistencies and
refuses ambiguous/invalid callbacks. Before- and after-commit callback failures
clean the owned export; a replacement directory with a different identity is
retained. Synthetic publisher callbacks test adapter behavior, while actual
native export and native tool tests establish the executable publication path.
The compiler/backend/publication provider and language sources were not changed.
The fresh image also passes the complete 93-case optimized/ASan/UBSan native tool
suite, including publication fault paths and source/VM emission parity/rejection
checks, and isolated relocated compiler commands with exact bytecode/C
reproduction. Six compiled-host load requests pass with zero failures; the
temporary listener is stopped. Engine/CLI suites were not rerun for this
export-adapter-only change.
Full release passes 367 package checks, 171-source typechecking/benchmarking
(1,143,861 bytes), exact compiler/package-bytecode reproduction and isolated
installed launcher execution/self-reproduction/host ABI verification. The final
source-aware release audit, formatting, JavaScript syntax and diff checks pass.
These results do not establish signing, durable whole-bundle transactions,
default Rust-host removal or Linux/staging acceptance.

Logs use `/private/tmp/oxide-native-export-publication-` with suffixes
`bootstrap.log`, `scripts.log`, `emitted.json`, `verify.log`, `native.log`,
`image-smoke.log`, `load.log`, `format.log`, `typecheck.log`, `release.log` and
`audit.log`.

### Publication Evidence

The macOS ARM64 publication tool is
`build/install/native-manifest-publication-2026-10-08/oox-image-verify` with its
adjacent `program`. The fresh
`build/install/native-manifest-publication-export-2026-10-08` image passes twenty
native bootstrap stages and relocated compiler command execution/reproduction.
The final optimized/ASan/UBSan combined tool suite passes 93 cases against that
image. Publication tests cover absent/malformed destinations, repeatable exact
bytes, 0600 mode, old hard-link retention, symlink refusal, invalid evidence and
payloads without writes, missing output grant, write/file-sync/rename fault
preservation, and committed-but-unacknowledged directory-sync failure. The fault
and hard-link tests use different old bytes so they cannot pass merely because
old metadata already equals the emitted result. Source/VM checks cover emission
parity and native-only publication rejection.

All 104 script regression tests and 171-source typechecking pass. Six
compiled-host load requests pass with zero failures; the temporary listener is
stopped. Full engine/CLI suites were not rerun for this driver/adapter-only
change; neither the compiler/backend nor the publication provider was modified.
Full release passes 367 package checks, exact compiler/package-bytecode
reproduction, 171-source benchmarking (1,143,861 bytes) and isolated installed
launcher execution/self-reproduction/host ABI verification. The final source-aware
release audit, formatting, shell/JavaScript syntax and diff checks pass.

Logs use `/private/tmp/oxide-manifest-publication-` with suffixes
`native-accepted.log`, `bootstrap.log`, `image-smoke.log`, `build.log`,
`scripts.log`, `typecheck.log`, `load.log`, `format.log`, `release.log` and
`audit.log`.
These are local results, not Linux/staging or whole-bundle lifecycle acceptance.

### Creation Evidence

The fresh macOS ARM64 image
`build/install/native-image-manifest-export-2026-10-08` passes twenty exact native
bootstrap stages and was exported with a manifest emitted by the newly compiled
`.oox` writer. The final image passes host verification and relocated command
execution. The standalone tool is
`build/install/native-image-manifest-accepted-2026-10-08/oox-image-verify` with its
adjacent `program`.

The combined optimized/ASan/UBSan tool suite passes 67 cases against both the
previous and fresh images, including full source/VM/native semantic parity.
Two source/VM policy checks pass. All 452 engine, 64 CLI and 104 script tests
pass; two existing diagnostic ignores remain. The new export-adapter tests cover
preserving native bytes exactly and cleanup after failed, empty or inconsistent
native output. Initial missing-grant/bootstrap-fixture failures were corrected
before final acceptance and are not evidence of a production defect.

Full release passes 367 package checks, 171-source typechecking/benchmarking
(1,143,002 bytes), exact compiler/package reproduction and isolated installed
execution/self-reproduction/ABI checks. Six compiled-host load requests have zero
failures; the temporary listener is stopped. Final source-aware audit, formatting,
shell syntax and diff checks pass. No compiler/backend core change or new
resource-limit allowance was required.

Determinism is for identical payload snapshots. Fresh bootstrap runs record
different resource measurements in the report payload, so independent exports
are not claimed to have identical complete manifest hashes. Reproducible release
packaging/provenance remains a wider gate.

Accepted logs: `/private/tmp/oxide-image-manifest-bootstrap.log`,
`/private/tmp/oxide-image-manifest-export-verify.log`,
`/private/tmp/oxide-image-manifest-export-smoke.log`,
`/private/tmp/oxide-image-manifest-native-export-accepted.log`,
`/private/tmp/oxide-image-manifest-parity-final.log`,
`/private/tmp/oxide-image-manifest-build-accepted.log`,
`/private/tmp/oxide-image-manifest-policy.log`,
`/private/tmp/oxide-image-manifest-typecheck.log`,
`/private/tmp/oxide-image-manifest-engine.log`,
`/private/tmp/oxide-image-manifest-scripts-final.log`,
`/private/tmp/oxide-image-manifest-release.log`,
`/private/tmp/oxide-image-manifest-load.log`,
`/private/tmp/oxide-image-manifest-audit-final.log` and
`/private/tmp/oxide-image-manifest-format-final.log`.
Linux CI wiring is present; these local results do not establish Linux/staging
acceptance or signing/authenticity.
