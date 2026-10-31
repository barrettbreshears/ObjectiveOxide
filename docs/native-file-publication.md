# Native File Publication

`File.publishBytes(path: &String, body: &Bytes) -> Number` is an explicit native
publication primitive. Source and bootstrap VM typecheck/compile it, but execution
fails with `File.publishBytes requires native output grants`. They never silently
fall back to ambient filesystem writes.

`File.publishExecutableBytes(path: &String, body: &Bytes) -> Number` is the
separate executable publication primitive. It requires a matching
`--output-executable LOGICAL HOST` grant and publishes mode 0755. Ordinary
`--output`, source and asset grants cannot authorize executable publication.
An executable grant cannot authorize ordinary `publishBytes`, either. Grant
keys are unique across both kinds and share the 64-output limit. Programs with
no executable publication call reject executable grants at startup. Source/VM
execution fails with `File.publishExecutableBytes requires native output grants`.
The grant authorizes publishing caller-supplied executable bytes, not verification
of their safety, authenticity or provenance. No ambient chmod API is exposed.

```sh
<native-image>/bin/oox run fixtures/file-publication.oox \
  --resource-profile compiler -- \
  --output state/data /absolute/trusted-directory/state.bin
```

The compiler emits `filesystem` capability. Each `--output LOGICAL HOST` grants
replacement of one fixed filename. Logical names use the existing safe source
path rules. Read-only `--source` and `--asset` grants never authorize publication.
A program without an emitted publication call rejects output grants even if it
declares filesystem reads. Installed native `serve` also forwards output grants
to the application, not the compiler. The default Rust host is not migrated.

## Results

* `-1`: no replacement committed; missing matching grant or ordinary precommit
  entropy/create/permission/write/sync/rename failure. Caller can retain the prior state.
* `0`: replacement committed, but directory sync was not acknowledged. Do not
  treat this as a failed replacement or automatically assume the old value.
* `1`: replacement committed and file/directory sync calls acknowledged.

These results assume a local filesystem with ordinary POSIX rename semantics.
Network filesystems are not accepted: a remote rename can take effect while its
retry reports failure. Sync acknowledgment is not physical power-loss proof;
macOS `F_FULLFSYNC`, hardware caches, filesystem recovery and crash testing remain
separate gates. See the upstream [rename](https://man7.org/linux/man-pages/man2/rename.2.html)
and [fsync](https://man7.org/linux/man-pages/man2/fsync.2.html) contracts.

## Exclusive Creation

`File.publishNewBytes(path: &String, body: &Bytes) -> Number` publishes only when
the destination is absent at commit. It uses an ordinary `--output` grant, not an
executable or read-only grant. Source and bootstrap VM execution refuse ambient
writes with `File.publishNewBytes requires native output grants`.

The temporary file follows the same 8 MiB, 0600, partial-write and file-sync
rules. Commit uses descriptor-relative `linkat` rather than replacement rename;
an existing destination, including a filesystem-equivalent alias, is never
replaced by this operation. After committing the new name, the runtime removes
the temporary name and syncs the pinned directory. Successful completion leaves
one link to the published file. There is no check-then-replace fallback.

The result is `-1` for an uncommitted local-filesystem failure, `1` when commit,
temporary removal and sync are acknowledged, and `0` when commit occurred but
temporary removal or directory sync was not acknowledged. On temporary-removal
failure, the next valid publication first resolves the pending temporary rather
than overwriting its cleanup record; failure to remove it is fatal. Exit cleanup
also retries removing that temporary. The published destination is not rolled
back. A crash can leave an additional temporary link. Callers must
not treat `0` as proof that no new file exists or automatically replace it.

This is an operation guarantee, not a new restricted grant kind: an ordinary
output grant still authorizes replacement through `File.publishBytes`. Package
body mode `publish` now deliberately uses `publishNewBytes`; intermediate `stage`
outputs retain their existing replacement behavior. Existing file/executable
replacement APIs are unchanged.

The trusted-parent and local POSIX-filesystem assumptions still apply. This is
not producer authentication, directory-wide transactionality, crash recovery,
network-filesystem acceptance or physical durability acceptance.

The focused native tests execute optimized and ASan/UBSan code for absent and
existing files, unchanged existing bytes/inodes/modes, hardlinks, empty/all-octet
and exact-8-MiB payloads, authority separation and a competing creator at the
commit boundary. Injected link, file-sync, post-commit unlink and directory-sync
failures distinguish noncommit from committed/unacknowledged outcomes and check
temporary cleanup. Case and Unicode-normalization aliases are tested when the
filesystem exposes them; both alias cases were observed and preserved on this
macOS host in both profiles. The wider native source/artifact regression group
passes all 16 tests. Linux execution is not inferred.

## Authority And Bounds

At startup, at most 64 grants pin their parent directories using directory
descriptors. Host locators are nonempty and at most 16,384 bytes; the final name
must not be empty, `.` or `..`. Existing destinations must be regular files;
symlinks, directories and FIFOs fail before language entry. Missing destinations
are allowed. Parent symlink resolution is explicitly authorized by the operator;
this is not a generic sandbox root or recursive path API.

Each publication is at most 8 MiB. The runtime creates an unpredictable 0600
temporary in the pinned directory, uses exclusive/non-following creation, retries
at most sixteen name collisions, completes partial writes and EINTR retries,
sets its mode explicitly to 0600 with descriptor-scoped `fchmod` before writing,
syncs/closes the temporary, rechecks the destination and renames in that directory.
The published mode does not depend on the process umask. Platform ACL semantics
remain a separate acceptance gate. Permission-setting failure is precommit: the
temporary is cleaned and the previous destination is preserved.
For executable publication, the temporary remains mode 0600 while bytes are
written. Descriptor-scoped `fchmod(0755)` follows the complete write and precedes
file sync, close and rename; failure is precommit. Directory-sync failure after
rename still returns 0 with the new executable bytes and mode already committed.
There is no window requiring a host chmod of the published destination.
Directory sync follows the replacement. Empty Bytes publish an empty file.
Replacement does not preserve the old inode, mode, ACLs or other metadata;
existing hard links retain the old file. There is no append, delete, mkdir,
compare-and-swap, multi-file transaction or lost-update prevention.

The parent directory must be trusted and not adversarially writable. Pinning
prevents a changed locator from redirecting writes, but does not protect against
another actor modifying directory entries or substituting the named temporary.
Concurrent external updates are not guaranteed preserved. Existing snapshot reads
remain immutable, including after publication to the same separately granted key.

One temporary is in flight at a time. Ordinary precommit failures close/unlink it;
cleanup failure is fatal. Fatal runtime exits attempt cleanup via `atexit`.
Uncaught signals/crashes (including SIGKILL), power failure and cleanup I/O failure can leave an orphan temporary;
startup recovery/scavenging is not implemented. Blocking OS I/O and entropy calls
cannot be interrupted by the instruction-budget clock. Fixed destination and
per-value bounds are not lifetime disk-growth, latency or durability acceptance.

## Verification

`node scripts/native-file-publication-smoke.mjs <fresh-native-image>` checks
optimized and ASan/UBSan builds: all octets, empty and exact-8-MiB values, absent
and existing files, permissions/hardlinks, read-only authority, immutable snapshots,
256 successive replacements with stable descriptors, invalid/duplicate/excessive grants, nonregular targets,
restrictive 077/777 umasks, partial writes/EINTR,
entropy/permission/write/file-sync/rename/directory-sync failures,
fatal/close cleanup, temporary-name collisions, pinned-directory locator replacement,
compiler type/arity/capability rejection and installed native `run`.
Fault shims alter generated C OS boundaries only; they are not application APIs.
The platform workflow runs this verifier and retains its JSON report. CI wiring
does not establish a passing Linux result.

## Local Acceptance (2026-10-08)

The latest `build/install/native-executable-publication-2026-10-08` image migrates
both executable roles to native publication without host chmod. Twenty native
bootstrap stages pass. Optimized/sanitized publication checks pass 42 runtime
rejections, eight compiler rejections and 30 injected faults, including authority
separation, executable modes under 077/777 umasks, actual execution, empty/all-
octet executable payloads and old-mode preservation after precommit failures.
All 111 script, 453 engine and 64 CLI tests pass (two existing ignores).
Twenty-four file-state cases and six compiled-host load requests pass; the
temporary listener is stopped. Evidence: `/private/tmp/oxide-executable-publication-*.log`.
The combined native image tool passes 121 optimized/sanitized cases; relocated
commands and exact bytecode/C reproduction pass. Full release passes 367 package
checks, 171-source verification/benchmarking (1,146,885 bytes), exact compiler/
package reproduction and isolated installed execution/self-reproduction/ABI
checks. Final source-aware audit, formatting, syntax and diff checks pass;
resource ceilings are unchanged.
Native directory/activation providers, signing, ACL/physical durability,
default Rust-host removal and Linux/staging acceptance remain open.

The later `build/install/native-publication-mode-2026-10-08` image explicitly
normalizes mode 0600 before publication. Optimized/sanitized tests pass under
077 and 777 umasks and reject injected `fchmod` failure without changing prior
bytes or mode or leaving temporaries: 32 runtime rejections, four compiler
rejections and 22 injected faults pass. Twenty native bootstrap stages, 113
image-tool cases, 24 file-state cases and relocated compiler reproduction pass.
All 110 script, 452 engine and 64 CLI tests pass (two existing ignores). Full
release passes 367 package checks, 171-source verification/benchmarking
(1,145,217 bytes), exact bytecode reproduction and isolated installed execution/
self-reproduction/ABI checks. Six load requests and the final source-aware audit
pass; the listener is stopped and resource ceilings are unchanged. Evidence:
`/private/tmp/oxide-publication-mode-*.log`. Executable/directory provider
migration, ACL/physical durability, signing and Linux/staging acceptance remain
open.

macOS ARM64 image `build/install/native-file-publication-2026-10-08` passes twenty
exact native bootstrap stages and relocated installed commands/self-reproduction
without Rust fallback. Combined entry C is 1,608,072 bytes below the unchanged
2,097,152-byte output ceiling. The 16 MiB arena and instruction ceilings are
unchanged. Initial allocation failure was fragmentation (14,852,506 free bytes,
largest block 1,793,066, requested result 1,948,779); compact static literals and
instruction aliases reduce the result allocation rather than increasing limits.
Parsed single-main programs also omit redundant imported debug scans, preserving
helper metadata and the fixed package compiler instruction budget.

Optimized/sanitized publication verification passes 32 runtime rejections, four
compiler rejections and twenty injected fault cases, including actual fatal
instruction exhaustion after temporary creation. Exact eight-MiB publication,
immutable read snapshots, pinned directories, 256 replacements with stable
descriptors and installed native `run` pass. Twelve compact/fallback literal cases
and static/owned retention across collection pass in both configurations.

The final serial suite passes 450 engine and 64 CLI tests (two existing diagnostics
ignored); 101 script unit tests pass. Binary HTTP, native clock/entropy and service
resource diagnostics pass against this image. The resource diagnostic makes 8,320
requests over 38,607 ms, recovers 2,080 handler failures and holds four descriptors
throughout; RSS rises from 19,056 to 19,520 KiB after warmup and is flat from request
256 onward. This is sequential diagnostic evidence, not full physical acceptance.

Release passes 355 package checks, exact bytecode reproduction, 157-source
benchmarking, isolated installed execution/self-reproduction and host ABI checks.
Six compiled-host load requests pass with zero failures; the temporary listener
is stopped. Final source-aware release audit, formatting and diff checks pass.
Full TCP lifecycle/admission/recovery/assets/shutdown also passes in optimized and
sanitized configurations. Logs are `/private/tmp/oxide-publication-*`, with
`bootstrap.json`, `native.json`, `literals.json`, `image.json`, `engine-accepted.log`,
`release-accepted.log`, `node-final.log`, `http.json`, `time.json`, `tcp.json`,
`soak.json`, `load.log`, `audit.log` and `format-final.log`.

Default-host migration, broader persistence/package APIs, databases/AI, TLS,
streaming/concurrency, physical durability/resources, clean Linux/staging and full
production/zero-Rust acceptance remain open. CI wiring is not a passing Linux run.
