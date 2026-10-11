# Native Directory Creation

Directory creation is native-only and requires the `filesystem` capability and
an explicit `--directory-new <logical-name> <host-destination>` grant. Admission
pins the existing parent descriptor and rejects existing destinations, duplicate
or unsafe logical names, and more than 16 root grants. The bootstrap source and
bytecode runtimes reject these operations rather than providing ambient writes.

| Operation | Parameters | Result |
| --- | --- | --- |
| `Directory.createNew` | String grant name | Number |
| `Directory.createChild` | String grant name, String relative path | Number |
| `Directory.identity` | String grant name | String |

Creation returns `-1` before a successful `mkdirat`, `0` when the directory was
created but acknowledgement failed, or `1` after descriptor mode normalization,
directory sync and parent sync succeed. The mode is exactly 0700. Grant admission
sets the native child process's creation mask to 077; it does not alter the
caller's shell mask. Explicit directory authority therefore works even with an
inherited 777 mask without temporarily granting group or other permissions.

Children can only use the root or a previously acknowledged child as their
parent. Parent descriptors remain pinned; relative paths cannot select ambient
directories. At most 64 child descriptors are retained per process, with copied
path keys surviving managed collection. There is no native recursive deletion.

After root creation, identity is reported as decimal `device:inode`. The export
adapter compares both as BigInt values before accepting or cleaning the root.
It preserves a foreign replacement. An identity failure immediately after
creation, process termination, or a crash can leave an unreceipted directory;
the adapter never guesses ownership and operator cleanup may be necessary.

## Image Preparation

The language-owned `prepare-image` operation validates all nine immutable input
snapshots and bootstrap evidence before creating anything. It creates the root,
prints its identity before further work, and creates the fixed ordered inventory:
`bin`, `share`, `src`, `src/compiler`, `src/runtime`.

Actual native bootstrap export supplies this preparer to the host adapter. The
host checks identity and exact private directory modes without creating or
repairing the tree. A second native invocation publishes the payloads and then
the manifest using existing ordinary and executable output grants. Legacy
low-level callers without a native creator retain their existing host adapter.

This two-phase preparation/publication is not atomic bundle activation. Trusted
parents remain a prerequisite: hostile live-directory races, signing,
versioned rollback, physical crash durability, default Rust-host removal and
Linux/staging acceptance are separate gates.

Run `node scripts/native-directory-smoke.mjs <fresh-native-image>` for optimized
and ASan/UBSan checks of grant rejection, exact modes across inherited masks,
descriptor pinning, identity receipts, bounded retained paths and injected
creation/open/mode/sync failures. CI runs this alongside file-publication checks.
