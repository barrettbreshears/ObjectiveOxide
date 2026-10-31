# Standalone Staged Image Verifier

This is an explicit format-4 snapshot verifier. It does not select or activate an
image for public commands, replace the installed Rust command, authenticate a
producer or accept production. The format-3 standalone tool is unchanged.
The repository command can now explicitly select a staged image using this
trusted verifier and all three pins; see
[Native Backend Selection](native-backend-selection.md). Its unconfigured default
package engine remains Rust-backed.

## Build

Build from an independently trusted staged compiler image:

```sh
sh scripts/build-native-staged-image-verifier.sh /absolute/trusted-staged-image /absolute/new-tool-directory
```

The actual staged `.oox` compiler builds `runtime/staged-image-tool-driver.oox`
and its imported policy modules. The builder then compiles the small metadata
transport with `/usr/bin/cc`. No Rust or Node process is required by this build
path. A system C compiler and the native crypto provider are required. The
builder trusts the compiler image supplied by its caller; building a verifier
with an untrusted compiler cannot establish that compiler's provenance.

The new tool directory includes `program`, `tree-snapshot`, `signal-exec` and
`oox-staged-verify`. Keep them together in a separately trusted installation.
Use a private parent directory without competing writers. Existing destinations
are refused before compiler execution; helper/wrapper publication uses exclusive
links without replacement. The multi-file tool bundle is not an atomic
installation. A failure can leave a partial tool directory, which is not
automatically removed or activated.

## Verify

```sh
/absolute/tool/oox-staged-verify /absolute/candidate-image TRUSTED_MANIFEST_SHA256 TRUSTED_RECEIPT_SHA256 TRUSTED_INVENTORY_SHA256
```

All three lowercase SHA-256 pins must come from an independently trusted channel,
not be derived from the candidate and treated as authenticated. The tool
installation is trusted separately. Success is exactly
`native image snapshots verified` followed by one LF and status zero. A failure
or cancellation emits no successful acknowledgement. No candidate executable is
run, including when a candidate launcher is deliberately repinned for testing.

Verification clears the caller environment, uses fixed compiler resource
profiles and performs these operations:

1. Capture bounded metadata for the candidate tree and apply `.oox` layout policy.
2. Verify the original manifest digest and independent compiler-inventory pin.
3. Verify all thirty-two payloads individually, including their descriptor modes.
4. Verify bootstrap evidence against the independent receipt and inventory pins.
5. Capture/apply layout policy again and compare complete canonical metadata
   snapshots before emitting success.

The `.oox` layout policy requires exactly thirty-nine entries: the root, five
fixed child directories, thirty-two payloads and the manifest. It rejects extra
or missing paths, wrong kinds, duplicate paths, file hard links, unsafe modes and
malformed metadata. Directories and executable roles allow 0700/0755/0500/0555;
ordinary files and the manifest allow 0600/0644/0400/0444. The native file-mode
operation additionally checks the selected payload's admitted descriptor mode.

`tree-snapshot` transports filesystem facts, not compiler policy. It uses
non-following directory opens and metadata reads, never opens payload contents,
and captures at most sixty-four entries, eight directory levels and 1,023-byte
relative paths. It requests a thirty-second alarm for each helper invocation. It emits
canonical path-sorted JSON containing kind, mode, link count, device/inode,
size, ownership and modification/change timestamps. Directory changes observed
during enumeration fail capture. Symlink entries are reported as non-regular;
the `.oox` policy refuses them. A final-component root symlink is refused by the
helper itself. The candidate tree is never written.

The trusted `signal-exec` bridge resets and unblocks HUP/INT/QUIT/TERM before
exec, keeping the same PID. Background POSIX shells otherwise make verifier
children inherit ignored SIGINT; resetting traps in another shell was not
sufficient on the observed macOS host. Both staged repository selection and
the adapter's individual native operations use the bridge. It is an exec
transport for trusted callers, not image policy, path authentication or a sandbox.

The adapter checks exact LF-only acknowledgements and refuses stderr even on
status-zero operations. HUP/INT/TERM cancellation forwards to and reaps an active
child; cancellation before PID publication is retained and handled after spawn.
Idle cancellation exits immediately, including before the final acknowledgement.
Private scratch files are removed on exit.

## Boundaries

This is a sequence of checked snapshots, not an atomic tree transaction or a
lease on future path contents. Metadata is compared before/after verification,
but hostile concurrent mutation, symlinked ancestors, trusted-tool replacement
and later pathname use require stronger activation/installation mechanisms.
Keep candidate and trusted-tool trees immutable during use. Do not interpret
verification as signature validation, producer authenticity, cross-platform
acceptance, aggregate process-tree resource acceptance or default command
migration. The per-batch 8 MiB and retained 16 MiB bounds are unchanged.

Verification needs POSIX shell/system utilities and the three trusted native
executables, not Node, Rust or a C compiler. macOS uses the system crypto
provider; Linux retains its native crypto runtime dependency. Configured Linux
CI is not evidence of observed Linux or clean-host acceptance.

## Tests

`scripts/native-staged-image-verifier.test.mjs` covers fixed payload transport,
independent pins, cleared caller environment, malformed acknowledgements,
diagnostics, changed metadata, missing/symlinked tools, bounded metadata capture,
existing build destinations and active/idle/startup cancellation. The macOS Node
test double may receive the OS-added `__CF_USER_TEXT_ENCODING`; caller settings
and secrets must still be absent.

The real native inventory smoke builds optimized and ASan/UBSan tools, verifies
the actual saved compiler payloads, and exercises wrong pins, extra paths, unsafe
modes, hard links, symlinks, tampered bytes, metadata changes and a repinned
candidate launcher that must never execute. It also builds a verifier using the
actual staged compiler and runs that verifier. All image/tool fixtures are private
temporary directories removed after the run. No persistent image export,
installation or deployment is performed by this verification workflow.
