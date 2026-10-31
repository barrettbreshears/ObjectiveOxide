# Standalone Native Image Verifier

For format 4, see the separate
[Standalone Staged Image Verifier](native-staged-image-verifier.md). Its explicit
adapter requires three independent pins and does not migrate public commands.

## Staged Policy Entrypoint

`runtime/staged-image-tool-driver.oox` is a separate, package-registered native
policy entrypoint for format 4. `operation=verify-file` consumes text grant
`manifest`, configuration `selected`, `expected` and `inventory`, and the selected
raw asset grant. `NativeImageIntegrity.pinnedPipelineFile` checks the complete
manifest metadata and independently pinned manifest digest, verifies that selected
payload and compares the canonical compiler inventory to the separate pin.
`operation=verify-inventory` performs the same metadata/inventory checks without
payload grants; it does not claim to verify the payload bytes.
`operation=verify-evidence` consumes text grant `manifest` plus independent
`receipt` and `inventory` configuration pins. Both operations require host
`platform` and `architecture` configuration. Success is exactly one LF; failure
raises a runtime diagnostic with no success acknowledgement. Unknown operations
are refused, not treated as verification or publication.

The inventory digest is SHA-256 over ASCII-path-sorted rows of
`path<TAB>canonical-decimal-size<TAB>lowercase-sha256<LF>`, covering the thirty
compiler files. The launcher and bootstrap evidence are excluded to avoid a
circular evidence binding; they remain required members of the full thirty-two
file manifest and still require their own payload verification. Record ordering
and JSON whitespace do not change this canonical inventory, but the separate
manifest pin always binds the original manifest bytes. Both pinned operations
enforce the per-batch 8 MiB budget including the manifest and the 16 MiB retained
budget including all thirty-two payloads and the manifest.

This entrypoint deliberately verifies one bounded batch at a time. A trusted
coordinator must still check exact directory layout, modes and all 32 snapshots,
provide independent pins, and bind evidence to those pins.
Use of candidate executables as the trusted verifier is not supported. The
native inventory smoke builds the registered entrypoint into optimized and
ASan/UBSan executables and uses it for actual admission/publication callbacks;
the executable does not need Rust or Node at verification time.

The standalone shell tool documented below remains format-3-only. The separate
staged adapter uses this entrypoint plus `verify-file-mode` and `verify-layout`;
it does not migrate public commands, authenticate a producer or establish
physical-resource acceptance.

## Legacy Standalone Tool

Build a trusted verifier once using a separately trusted native compiler image:

```sh
sh scripts/build-native-image-verifier.sh /absolute/path/to/trusted-native-image /absolute/path/to/new-verifier-directory
```

The new directory contains `program` and `oox-image-verify`. The compiler builds
the `.oox` driver and its seven explicitly granted modules; no Rust compiler/VM or
Node process is required by this build command. A system C compiler and the
native crypto provider are required at build time. The helper refuses any existing
destination, including files, directories and dangling symlinks, before invoking
the compiler. Use a distinct new directory for each verifier build. Six focused
tests cover refusal without compiler execution, preservation of installed artifact
bytes/inodes/modes and new relative/absolute paths with spaces. CI runs them on
its configured macOS/Linux matrix; configuration is not observed Linux acceptance.
The existence preflight is not an exclusive destination reservation: concurrent
replacement races and crash-safe two-file installation remain open. Build in a
private parent directory without competing writers.
The builder trusts the compiler image it is given; it cannot establish that
compiler's provenance by building a verifier with it.

Copy the two files together to a supported host, then run:

```sh
/absolute/path/to/verifier/oox-image-verify /absolute/path/to/candidate-image TRUSTED_MANIFEST_SHA256
```

The same tool now exposes `--emit-manifest <image-directory>` to generate an
unsigned manifest from verified bootstrap evidence and explicit snapshots,
without reading an existing manifest. See
[Language-Owned Manifest Creation](native-image-manifest.md) for its output and
trust contract. Generating a digest is not authenticating an untrusted image.
An explicit `--publish-manifest <image-directory>` operation generates the same
metadata and atomically replaces only `manifest.json` through a native output
grant. It distinguishes pre-commit failure from committed-but-unsynchronized
publication; see the same document's Atomic Publication section. Verification
and emission remain read-only.

Supply the manifest's original-byte SHA-256 from a separately trusted channel,
not from the candidate image itself. The verifier installation and native binary
must also be trusted independently. There is deliberately no implicit command
that hashes an untrusted candidate and treats that digest as trusted.

Success prints `native image snapshots verified` and exits zero. Any policy or
grant failure exits nonzero and reports a diagnostic on stderr. The adapter
checks regular, non-symlink files and binds six read-directory snapshot grants.
Native directory admission rejects final-component symlinks/non-directories;
the `.oox` policy requires exact mode 0700 on the root and all fixed children.
The shell no longer decides directory type or permissions. See
[Directory Snapshots](native-directory-snapshots.md). It maps the fixed format-3 inventory into read-only
startup grants, selecting host platform/architecture and the compiler resource
profile. Manifest and bootstrap report are text grants; the other payloads are
raw byte grants. Language code in `NativeImageVerification` owns the pinned
manifest, digest, schema, twenty-stage report and cross-payload policy described
in [Bootstrap Evidence](native-bootstrap-evidence.md). The driver and
`NativeImageManifest.snapshotPermissions` additionally enforce exact snapshot
modes: 0755 for the two executable roles, 0600 for ordinary payloads and the
manifest. The provider captures mode bits from the admitted file descriptor;
the shell no longer decides candidate executable permissions. Candidate
emission/publication route through permission-checked native operations, while
transport-only manifest operations retain their input snapshot contracts. See
[Snapshot Metadata](native-snapshot-metadata.md).

Verification executes the trusted verifier, never either candidate entrypoint.
Rust and Node are not needed at verification time, nor is the C compiler.

The driver also exposes internal `operation=emit-bootstrap-report` for bootstrap
report construction from explicit input snapshots and raw receipts. It validates
the complete report before emitting JSON; this is not an additional shell CLI
command. See [Native Bootstrap Report](native-bootstrap-report.md).
macOS uses the system CommonCrypto provider; Linux retains its OpenSSL runtime
dependency. The adapter resets PATH to `/usr/bin:/bin`, launches the verifier in
an empty environment, quotes paths/configuration
and supports spaces. Verification requires no write/output/network grants.

## Boundary

Fresh export uses the internal `inspect-tool-sources` operation before and after
each packaging operation. `.oox` verifies its eight required source modules using
raw-byte snapshots and hashes pinned before tool compilation. It requires no
output/directory grants and no host byte-comparison fallback. This detects
boundary-time source changes, not source authenticity, binary attestation or
hostile editing between independent snapshots. See
[Native Image Assembly](native-image-assembly.md) for the grant contract.

Fresh native bootstrap export also uses the tool's internal `inspect-directories`
and `verify-owned` operations, with `directory.identity` pinned to the original
creation receipt. They require the six explicit directory-read grants and check
exact modes/types plus the root device/inode before and after publication. The
fresh path no longer repeats these checks in Node; compatibility callers and
ownership-aware recursive cleanup remain host-owned. This receipt comparison
does not retain an inode lease or protect a hostile live tree. The standalone
snapshot verifier does not require a creation receipt for an existing candidate.

This is a runnable snapshot verifier, not image creation, a signed bundle
installer, transactional activation/upgrade/rollback or migration of the default
Rust package/server CLI. POSIX shell still adapts host paths and checks OS file
metadata. Those checks and subsequent startup reads are not an atomic directory
transaction: concurrent mutation, symlinked ancestors and live identities remain
outside the guarantee. Keep the candidate directory immutable during verification
and do not interpret success as author attestation, signature validation or
physical resource acceptance. Existing 8 MiB snapshot bounds remain unchanged.

The tool supports the current format-3 native compiler image on macOS/Linux
ARM64/x64. Local evidence does not establish clean-host Linux or staging support.

## Verification

```sh
node scripts/native-image-verifier-tool-smoke.mjs /absolute/path/to/trusted-native-image
```

The test harness may use Node, but its verifier invocations start with Node/Rust
absent from PATH. Optimized and ASan/UBSan variants test relocation, spaces,
trusted-digest failures, payload/report tampering, failed recorded stages,
missing executable bits, symlink files/directories/root paths, argument failures,
unavailable trusted verifier and no candidate-entrypoint execution. The test
repins modified fixtures deliberately to reach semantic policy rather than
failing only at the outer manifest checksum.

## Local Evidence

The accepted macOS ARM64 tool is
`build/install/native-image-verifier-accepted-2026-10-08/oox-image-verify` with its
adjacent `program`. It verifies the real
`build/install/native-sha256-final-2026-10-08` image using the separately checked
local manifest digest. Three independent native builds produce identical
`program` SHA-256 `1cdfd23ad0aebc69ecc148bcd85c56f53cb077a02337bd5305cc849e987f7e50`;
`otool -L` reports only `/usr/lib/libSystem.B.dylib`. These are local build/linkage
observations, not authenticated distribution evidence.

Both optimized and ASan/UBSan variants pass 37 tool cases. Because the adapter
clears the environment, the sanitized test binary supplies `symbolize=0` through
a test-only ASan default-options function. Address and undefined-behavior checks
remain enabled with no sanitizer recovery; the production tool contains no such
test hook. Earlier size-diagnostic and symbolizer-warning failures were corrected
before the accepted run and are not acceptance evidence.

Two source/VM policy checks, all 452 engine, 64 CLI and 102 script tests pass,
with two existing diagnostic ignores unchanged. Full release passes 365 package
checks, 168-source typechecking/benchmarking (1,137,174 bytes), exact compiler/
package reproduction and isolated installed execution/self-reproduction/ABI
checks. Six compiled-host load requests have zero failures, and the temporary
listener is stopped. Final source-aware audit, formatting, shell syntax and
diff checks pass. CI records the standalone tool run separately on macOS/Linux;
no Linux or staging result is inferred from local execution.

Accepted evidence: `/private/tmp/oxide-native-verifier-tool-accepted-final.log`,
`/private/tmp/oxide-native-verifier-build-accepted.log`,
`/private/tmp/oxide-native-verifier-command.log`,
`/private/tmp/oxide-native-verifier-repeat-build.log`,
`/private/tmp/oxide-native-verifier-linkage.log`,
`/private/tmp/oxide-native-verifier-policy.log`,
`/private/tmp/oxide-native-verifier-typecheck.log`,
`/private/tmp/oxide-native-verifier-engine.log`,
`/private/tmp/oxide-native-verifier-scripts.log`,
`/private/tmp/oxide-native-verifier-release.log`,
`/private/tmp/oxide-native-verifier-load.log`,
`/private/tmp/oxide-native-verifier-audit-final.log` and
`/private/tmp/oxide-native-verifier-format-final.log`.
