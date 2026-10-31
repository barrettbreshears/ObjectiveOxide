# Native Artifact Inputs

`File.readArtifact(key)` reads an immutable UTF-8 snapshot supplied by an explicit
native `--artifact KEY FILE` grant. This is a separate read-only authority, not
an alias for ordinary source inputs or writable outputs. Source execution and
the Rust bytecode runtime refuse this native-only provider rather than opening
an ambient file; the scalar VM also refuses it.

## Bounds And Snapshot

There are at most four artifact grants, each at most 8 MiB, for a maximum of
32 MiB of artifact snapshots. Duplicate keys are refused. Keys retain the source
path grammar and 4,096-scalar limit; physical locators are explicit operator
arguments bounded to 16,384 bytes. This table does not increase the ordinary
source table's existing shared 8 MiB allowance, the compiler instruction/deadline
profile, the native string/arena limits or the 2 MiB compiler stdout bound.
The artifact snapshot allocation bound is additional to the existing source
snapshots and native arena; it is not a whole-process RSS acceptance claim.

Startup opens the exact granted locator with no-follow, nonblocking and
close-on-exec flags, requires a regular file, reads at most the admitted size
plus one byte, then compares descriptor metadata before and after the read.
Identity, size, mode, ownership, link count and modification/change timestamps
must remain unchanged. UTF-8 validation is strict. Final-component symlinks,
directories, FIFOs, missing files, excessive input and observed mutation fail
before program execution without echoing the physical locator or file contents.
Explicit locators may traverse operator-selected parent directories; this is not
a whole-filesystem sandbox or an atomic snapshot of multiple files.

All reads use the retained startup snapshot. Replacing the path or publishing a
new file afterward does not change it. An artifact grant cannot be used through
`File.read`, and neither `--source` nor `--output` authorizes `File.readArtifact`.
This provider does not grant publication, execution or child-process authority.

## Compiler Body Entry

The production `oox-compiler-body.oox` entry consumes these four logical keys:

```
--artifact compiler.capture.receipt RECEIPT
--artifact compiler.capture.lexical LEXICAL
--artifact compiler.capture.discovery DISCOVERY
--artifact compiler.capture.debug DEBUG
```

Supply `--resource-profile compiler`, `--config compiler.input ENTRY`, and
`--config compiler.mode bytecode` or `publish`. Receipt parsing, canonical LF
framing and exact role byte-count/hash checks remain in
`CapturedBytecodeCompiler.compileCapture:`. Successful trusted producer execution
is still required; an arbitrary caller can forge unkeyed hashes, so receipt
validation alone does not authenticate syntax admission.

`bytecode` prints the complete legacy bytecode/error representation and retains
the existing stdout bound. `publish` requires an additional write-only
`--output compiler.body.bytecode DESTINATION`. It publishes the exact bytecode
without the stdout transport LF, then prints a small `oox-compiler-body` version-1
receipt containing entry, SHA-256 and byte count only after publication returns
exactly 1. Invalid semantics, failed or unacknowledged publication and unsupported
modes produce no success receipt. A late failure can leave a published file;
producer success and acknowledgement, not file existence, commit the result.

This is an executable production body stage, not migration of the public
compiler command, image inventory or default Rust host. Trusted orchestration,
lowering integration and full staged self-reproduction remain required.

## Verification

`native_artifact` Rust tests cover source/VM refusal, static argument validation,
normal/sanitized native grant boundaries, four maximum-sized snapshots, isolation
from source/output authority, immutable post-publication reads and deterministic
observed-mutation refusal. `scripts/native-compiler-capture-smoke.mjs` runs the
actual production body entry with explicit artifact grants and exercises both
stdout and publication modes. Run the broader package/release verification as
well; these component tests are not production acceptance.
