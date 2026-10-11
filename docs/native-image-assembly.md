# Language-Owned Native Image Assembly

Fresh `native-bootstrap-verify.mjs --export` runs delegate all nine payload writes
and the final manifest write to the compiled `.oox` image tool. The verified
regenerated compiler builds this tool without invoking Rust. JavaScript stages
input snapshots, serializes the bootstrap report and binds grants. Native
`emit-manifest` validates evidence and pins the intended manifest digest before
directory creation. Native `prepare-image` creates the private
directory tree under explicit new-directory authority; `.oox` checks exact
identity/modes before and after publication. JavaScript only cleans a matching
receipted root. It no longer creates
the export tree, chmods payloads or writes any of the ten image files on this path.
See [Native Directory Creation](native-directory-creation.md) for acknowledgement
and orphan-failure boundaries. Legacy low-level adapter callers remain separate.

## Operation

After the twenty compiler stages, both export and verification-only runs invoke
`inspect-bootstrap-inputs`. `NativeImageManifest.bootstrapInputs` owns the fixed
fourteen-input inventory: seven source files, the resource probe, two C seeds and
four reference bytecode artifacts. Each input uses a `bootstrap/<repository-path>`
raw-byte grant and a configuration key of the same name containing its original
lowercase SHA-256. The adapter pins these hashes before building the resource
probe or running any stage, then binds current physical locators for inspection.
It never replaces an expected hash with a later read. All fourteen checks must
pass before the success report or export; missing inputs/settings cannot shrink
the inventory. The tool requires no output or directory authority for this gate.
Its own source checks run before and after input inspection.

Node no longer performs the final original-input byte comparisons. It still
owns process invocation, exact stage-output comparisons, resource-report
transport, report serialization and initial snapshot staging. Verification-only
runs now build and invoke the same language-owned tool as exports. The fixed
twenty resource rows continue to describe compiler bootstrap, not these additional
validation operations. Independent read snapshots are not a live-tree lease,
source authentication or proof that a seed binary came from its stated source.

Before and after each export operation, `inspect-tool-sources` verifies the eight
image-tool modules against SHA-256 values pinned from the original compiler input
snapshots. `NativeImageManifest.toolSources` owns the fixed inventory. Each source
uses a `tool/<module>.oox` raw-byte grant and a configuration key of the same name
containing its intended lowercase digest. The operation needs no output or
directory grants, does not execute candidate code, and acknowledges only after
all eight comparisons pass. Missing grants/digests, malformed hashes, changed
bytes and nonregular/symlink locators reject without fallback. Extra grants do
not replace or shrink the language-owned inventory.

Node stages the initial compiler inputs and transports the expected hashes; it
no longer rereads and comparatively validates the live source files itself.
Initial hashes are fixed before compilation, never derived from later source
reads. These independent snapshots detect changes at operation boundaries, not
hostile concurrent editing between snapshots or changes that are reverted before
inspection. They are neither signatures nor binary-to-source attestations.

`runtime/native-image-tool-driver.oox` accepts `operation=publish-image` with
platform/architecture settings, the same nine read snapshots as manifest
generation, and ten explicit output grants. The report is a text grant; the
other eight inputs are raw-byte grants. Outputs use the corresponding logical
payload paths plus `manifest.json`. Logical read/output keys may match, but their
physical input and output locators are distinct in the export adapter.

`NativeImageManifest.paths` owns the fixed sorted inventory. Manifest generation
validates every snapshot, bootstrap-report relationship and manifest policy
before the first output write. Assembly then publishes each exact snapshot with
`File.publishBytes` or `File.publishExecutableBytes`, requiring file/rename/directory-sync acknowledgement for
every payload. It publishes the generated manifest last and prints
`native image payloads and manifest published` only after all ten acknowledgements.
It never executes candidate entrypoints.

`NativeImageManifest.executable` owns the fixed `bin/oox` and `bin/oox-native`
roles. They receive separate executable grants and native mode-0755 publication;
the manifest and other payloads receive ordinary grants and mode 0600. Both
modes are set before rename independently of the process umask. The host adapter
invokes native snapshot verification after publication: `.oox` checks exact
payload/manifest permissions, manifest bytes and payload hashes. The digest
is pinned before directory creation from the native-generated manifest of the intended
input snapshots, not derived from potentially changed output. This is an owned
export consistency check, not an independent signature or trust root.
The native verifier is authoritative for fresh export file acceptance; Node no
longer constructs/comparatively parses the output manifest or rechecks payload
hashes/modes on this path. Ordinary publication never creates executables. See
[Native Snapshot Permission Metadata](native-snapshot-metadata.md).

## Failure And Boundary

Input validation failure leaves all outputs untouched. An absent output grant
or a pre-commit file failure stops at that payload; earlier payloads can already
be present. Directory-sync failure after rename reports that payload as committed
without sync acknowledgement and stops. A final manifest failure can leave all
nine payloads present without a completion manifest. The actual export adapter
accepts neither partial nor unacknowledged assembly and removes only the export
directory with its originally captured device/inode identity.

The adapter requires a new, exclusive destination. This operation is not an
in-place upgrade, concurrent-writer protocol, atomic directory transaction,
activation/rollback mechanism or signature verifier. The direct native operation
trusts its supplied grants; it does not independently create or prove a fresh
destination. Do not interpret ten per-file acknowledgements as durable whole-
bundle publication. `prepare-image` acknowledges new-directory and parent sync,
but per-file/directory acknowledgements do not establish atomic activation or
power-loss durability of the entire bundle. Executable mode is included in each acknowledged file sync, not
an additional host chmod. Live-directory/ancestor races remain outside
the guarantee. Resource reports still describe the fixed twenty compiler
bootstrap stages, not this additional packaging work.

The low-level `writeCompilerImage` API retains legacy host file writing and
manifest callbacks for synthetic fixtures/other callers. Its `imagePublisher`
callback is mutually exclusive with the older callbacks. Native bootstrap export
always supplies `evidenceVerifier`, `directoryCreator`, `directoryVerifier`,
`imagePublisher` and `imageVerifier` callbacks. Evidence preflight uses only read
grants and invokes the existing native manifest/evidence policy; its digest is
not replaced by later publication inputs. The low-level API rejects unpaired
preflight callbacks. Every callback must acknowledge success; verification
failure or unexpected acknowledgement
rejects the export without host-verifier fallback. With this callback, the API
returns no host-generated manifest; legacy callers retain the compatibility
manifest return and verification. Legacy callers still use host evidence and
directory checks when the native callbacks are omitted. Fresh exports do not
repeat those policy checks in Node. Report serialization, input staging, grant
binding, receipt parsing and ownership-aware recursive cleanup remain host-owned.
It never falls back to host file writing after failure.
Callbacks are trusted adapters, not untrusted plugins or proof of
authenticity. Signing/trust roots, cleanup migration, full
bundle lifecycle, default Rust-host removal and Linux/staging acceptance remain
open.

## Verification

After backend changes, complete `./bin/oox build` before regenerating both C
seeds with `media/native-compiler-emit.ooxh` and `media/native-driver-emit.ooxh`.
The driver seed embeds its built driver bytecode, including backend templates;
generating it against old bytecode can mix a new outer provider with old embedded
lowering code and fail exact native regeneration. The twenty-stage gate checks
that these generations reproduce exactly before accepting an export.

```sh
node --test scripts/*.test.mjs
node scripts/native-image-verifier-tool-smoke.mjs /absolute/path/to/trusted-native-image
node scripts/native-bootstrap-verify.mjs --export /absolute/path/to/new-image
node scripts/native-compiler-image-smoke.mjs /absolute/path/to/new-image
```

The combined tool suite tests every bootstrap input's changed/missing bytes and
missing digest, malformed/incorrect digests, symlink/nonregular locators, extra
grants that cannot shrink the inventory, and source/VM acceptance/tamper parity.
It also tests exact bytes and native mode-0600/0755 publication,
verification without host chmod, validation before writes, missing/wrong executable
grants, executable-mode failure, missing middle
payload/final manifest grants, injected middle rename/sync failures and final
manifest rename failure in optimized and ASan/UBSan variants. It checks precisely
which earlier payloads committed and that temporary publication files are cleaned.
Source/VM generation retains semantic parity; both hosts reject native-only
publication without modifying their files. Adapter tests prove no host fallback,
no inode replacement, fixed permission roles and cleanup on partial/committed
failure. Synthetic fixtures are not native execution evidence.

## Local Evidence

The fresh macOS ARM64 `build/install/native-tool-source-authority-2026-10-08`
image uses native source checks before and after all five packaging operations.
Twenty exact bootstrap stages, relocated native CLI/bytecode/C reproduction,
124 script tests and 307 optimized/sanitized image-tool cases pass. Source/VM
parity includes source acceptance and tamper rejection. Six compiled-host load
requests have zero failures; hydration was skipped and the listener is stopped.
Full release passes 367 package checks, exact compiler/package reproduction,
171-source benchmarking (1,164,173 bytes), and isolated installed execution/
self-reproduction/ABI checks. Final source-aware audit, formatting, JavaScript
syntax and diff checks pass. No compiler/provider or resource ceiling changed;
engine/CLI suites were not rerun.
Evidence: `/private/tmp/oxide-tool-source-authority-*.log`.
Signing, cleanup migration, Linux/staging acceptance, physical durability and
default Rust-host removal remain open.

### Earlier Evidence Preflight Milestone

The fresh macOS ARM64 `build/install/native-evidence-authority-2026-10-08` image
uses native evidence preflight before creation and retains its intended digest
through publication. Twenty exact bootstrap stages, relocated native CLI and
bytecode/C reproduction, all 124 script tests and 255 optimized/sanitized
image-tool cases pass. Full release passes 367 package checks, exact compiler/
package reproduction, 171-source benchmarking (1,162,818 bytes), and isolated
installed execution/self-reproduction/ABI checks. Final source-aware audit,
formatting, JavaScript syntax and diff checks pass; resource ceilings are unchanged.
Evidence: `/private/tmp/oxide-native-evidence-authority-*.log`.
No compiler/runtime provider changed; engine/CLI and load suites were not rerun.
This does not prove signing, physical durability, Linux/staging or default
Rust-host removal.

### Earlier Executable Publication Milestone

The earlier macOS ARM64 image
`build/install/native-executable-publication-2026-10-08` passes twenty exact
bootstrap stages with both executable roles published natively. Host chmod has
been removed from actual export. The combined optimized/sanitized image tool
passes 121 cases, including missing/wrong executable grants, executable-mode
failure before commit, exact partial-output modes and source/VM rejection parity.
Relocated native commands and bytecode/C reproduction pass. All 111 script,
453 engine and 64 CLI tests pass (two existing diagnostic ignores); 24 file-state
cases and six compiled-host load requests pass with listener cleanup. Evidence:
`/private/tmp/oxide-executable-publication-*.log`.
Full release passes 367 package checks, 171-source verification/benchmarking
(1,146,885 bytes), exact compiler/package reproduction and isolated installed
execution/self-reproduction/ABI verification. Final source-aware audit,
formatting, syntax and diff checks pass; resource ceilings remain unchanged.

### Earlier Assembly Milestone

The fresh macOS ARM64 image
`build/install/native-image-assembly-export-2026-10-08` passes twenty exact native
bootstrap stages and exports all ten files through `imagePublisher`. The observed
permissions are 0755 on both fixed entrypoints and 0600 on every other image file.
The combined optimized/ASan/UBSan tool suite passes 113 cases against both the
previous image and the new assembled image. Relocated native compiler commands
and exact bytecode/C reproduction pass. All 110 script tests and 171-source
typechecking pass. Initial synthetic-test serialization/path expectations were
corrected before acceptance; they were not production defects.

Six compiled-host load requests pass with zero failures and the temporary
listener is stopped. Engine/CLI suites were not rerun; the compiler/backend and
OS publication provider were not modified. Local results do not establish
Linux/staging, signing or whole-bundle lifecycle acceptance.
Full release passes all 367 package checks, exact compiler/package-bytecode
reproduction, 171-source benchmarking (1,145,163 bytes) and isolated installed
launcher execution/self-reproduction/host ABI verification. The final source-aware
release audit, formatting, JavaScript syntax and diff checks pass. No resource
ceiling was raised.

Logs use `/private/tmp/oxide-native-image-assembly-` with suffixes
`bootstrap.log`, `native-accepted.log`, `image-smoke.log`, `scripts-final.log`,
`typecheck.log`, `load.log`, `format.log`, `release.log` and `audit.log`.
