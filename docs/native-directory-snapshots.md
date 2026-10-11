# Native Directory Snapshots

`Directory.snapshotMode(path: &String) -> Number` and
`Directory.snapshotIdentity(path: &String) -> String` require `filesystem` and an
explicit `--directory-read <logical-name> <host-directory>` grant. Programs that
do not declare directory snapshot operations reject these grants and omit the
provider implementation, preserving the default output limit. Admission opens
the directory with `O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC`, validates its descriptor
with `fstat`, captures permission/special bits (`07777`) and device/inode, and closes the descriptor
before accepting the grant. Open, stat or close failure rejects admission.
Identity is canonical unsigned decimal `device:inode`, using a bounded static
42-byte slot per grant, not a lossy Number conversion. Formatting failure or
truncation rejects admission; identity strings survive managed collection.

This is read-only metadata authority, separate from file snapshots, outputs and
new-directory grants. It cannot read file bytes, create directories or delete
anything. There are at most 32 directory snapshots, with the existing logical
path validation and a 16-KiB locator bound. Metadata and argument-backed keys
survive managed collection; non-root locators ending in a slash are rejected so
that a trailing separator cannot bypass final-component `O_NOFOLLOW`. No
read-directory descriptors remain retained.
Source and bootstrap VM execution reject the native-only operation.

Modes stay associated with the admitted directory across later chmod or path
replacement. Identities remain associated with the same admitted snapshot, even
when the path is replaced. They describe admission, not live metadata or a
retained inode lease. These are POSIX mode
bits only, not ownership or ACL validation. Parent/ancestor trust
is still required: independently admitted snapshots are not a pinned whole-tree
transaction or protection against hostile live-directory races.

## Image Policy

`NativeImageManifest.snapshotDirectories` requires exact mode 0700 for the root
(`image`) and the fixed children (`image/bin`, `image/share`, `image/src`,
`image/src/compiler`, `image/src/runtime`). Native admission rejects symlinks and
non-directories, while `.oox` rejects extra or missing permission/special bits
without repairing them. Verification and checked candidate manifest operations
require these grants. Transport-only manifest generation/image publication do
not inspect input directory metadata.

The standalone verifier binds these six grants instead of checking directory
types in shell. Fresh native exports also use `inspect-directories` before
publication and `verify-owned` afterward. Both compare the root snapshot identity
to the original native creation receipt and enforce the fixed mode/type policy.
This removes duplicate Node preparation identity/mode checks and the final
directory-type guard from that path. Failures never fall back to Node verification.
Legacy callers retain their checks, while receipt parsing, input staging and
ownership-aware recursive cleanup remain host-owned. File-type guards remain in the standalone
adapter. None of this establishes signing, atomic activation/rollback, physical
durability, Linux/staging acceptance or default Rust-host removal.

Run `node scripts/native-directory-snapshot-smoke.mjs <fresh-native-image>` for
optimized/ASan/UBSan authority, grant-bound, collection, mutation and descriptor
failure checks. A 16-descriptor process limit admits all 32 read grants. The
image-tool suite checks exact directory modes and symlink rejection. CI wiring
does not substitute for actual supported-platform acceptance.
