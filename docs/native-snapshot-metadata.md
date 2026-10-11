# Native Snapshot Permission Metadata

`File.snapshotMode(path: &String) -> Number` reads the POSIX permission and
special bits (`07777`) captured by `fstat` on the same descriptor used to admit
an immutable native `--source` or `--asset` snapshot. It requires `filesystem`.
It does not inspect an ambient path, reopen a locator, change permissions, or
accept output/new-directory grants as read authority. Missing read keys fail.
Source and bootstrap VM execution reject this native-only operation.

The captured mode remains associated with the admitted bytes across later chmod,
path replacement, and managed collection. It is evidence about the admitted
snapshot, not a guarantee that the live file still has those bytes or permissions.
The existing 256-read-grant and aggregate eight-MiB snapshot bounds are unchanged;
the bounded mode table adds no retained file descriptors.

Admission requires successful descriptor close after the complete read, before
bytes or mode metadata become an accepted grant. A close failure frees the
unadmitted allocation and terminates with `source grant cleanup failed`, before
application execution. `EINTR` is not retried: the descriptor's state can be
ambiguous and retrying close is unsafe. This is fail-closed admission, not proof
of live-file consistency, crash durability or physical resource acceptance.
Earlier admitted snapshots are released by normal process cleanup if a later
grant fails. The source file's bytes and permissions are not modified.

## Native Image Policy

`NativeImageManifest.snapshotPermissions` owns exact mode-0755 executable roles
(`bin/oox`, `bin/oox-native`) and mode-0600 ordinary payloads. The native image
tool's `verify` operation additionally requires a mode-0600 manifest, after
checking its trusted digest, inventory, payloads and bootstrap evidence.
Unexpected read/write/execute or special bits are rejected without repair.

The standalone verifier adapter no longer decides candidate executable modes.
It routes candidate manifest emission/publication through `inspect-manifest` and
`publish-checked-manifest`, which check the language-owned payload mode policy.
Transport-only `emit-manifest`, `publish-manifest`, `prepare-image` and
`publish-image` retain their snapshot-input contracts: staging files do not need
to carry executable permissions before publication assigns the declared roles.
Native bootstrap exports run native snapshot verification after publication.
The native verifier is now the authoritative fresh-export file acceptance gate;
host compatibility verification remains only for legacy callers and fixtures.

The adapter still checks fixed filesystem object types and binds candidate paths;
directory metadata migration is separate. Neither snapshots nor their mode
metadata prove signatures, provenance, atomic live-directory protection,
physical durability, Linux/staging acceptance or default Rust-host removal.

Run `node scripts/native-snapshot-mode-smoke.mjs <fresh-native-image>` for
optimized/ASan/UBSan checks of mode bits, grant separation, descriptor-stat
failure, close failures for text/raw grants, partial multi-grant admission,
collection, chmod/replacement immutability and qualified builtin calls.
The image-tool suite exercises candidate permission tampering on all verifier
operations. CI runs both suites; supported-platform acceptance still requires
actual successful platform runs.
