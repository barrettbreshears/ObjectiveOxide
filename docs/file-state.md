# Bounded File State

`runtime/file-state.oox` is an opt-in language-owned state wrapper over immutable
startup snapshots and native atomic file publication. It is intended for small
single-writer application documents, not databases or concurrent transactions.

```oox
import "runtime/file-state.oox";

fn main() {
    let state = FileState path: "state/profile" fallback: Bytes.fromUtf8("{}") bytes: 65536;
    if [state available] {
        let previous = [state read];
        let result = [state replace: Bytes.fromUtf8("{\"published\":true}")];
        println(result);
        println([state diagnostic]);
    }
}
```

## Admission

The logical path follows `SourcePath` policy. The byte ceiling must be between
zero and 8,388,608 inclusive. Initialization loads a granted `File.readBytes`
snapshot when present, otherwise the supplied fallback. Only the selected value
must fit the ceiling; an unused fallback is not admitted. An oversized snapshot
never silently falls back or gets overwritten. Invalid initialization leaves
`available` false, `read` empty and replacements disabled with the original
diagnostic retained. The caller must check `available` before consuming state.

In native execution, the absence of a snapshot grant means use the fallback,
even if the output destination already exists. It does not mean the destination
is missing. Give an existing state file an explicit read grant on each restart:

```sh
/absolute/path/to/native-image/bin/oox run app.oox \
  --source runtime/file-state.oox /absolute/path/to/runtime/file-state.oox \
  --source runtime/source-path.oox /absolute/path/to/runtime/source-path.oox -- \
  --asset state/profile /absolute/path/to/profile.bin \
  --output state/profile /absolute/path/to/profile.bin
```

For first-run initialization omit `--asset` if the file does not yet exist.
The launcher/operator owns that choice; the wrapper cannot inspect the live
output destination. Read and write grants are independent. An `--asset` locator
must exist and pass native snapshot admission before language entry.

## Replacement Results

`replace:` rejects oversized values before calling the provider. Results retain
the publication primitive's distinctions:

| Result | State transition |
| --- | --- |
| `-1` | No local commit; keep the prior bytes, presence and sync acknowledgement |
| `0` | Commit new bytes, set presence true and sync acknowledgement false; retain an explicit warning |
| `1` | Commit new bytes, set presence and sync acknowledgement true; clear the diagnostic |

Failed replacement leaves the wrapper available for retry. A later admitted
attempt clears the prior transient diagnostic. `syncAcknowledged` describes
the currently retained value's last successful publication, not the failed
attempt; startup snapshots and fallback values have no acknowledgement.
`hasSnapshot` means a startup snapshot was loaded or a replacement committed.
It does not report the current live filesystem. Previously returned Bytes and
the provider's startup snapshots remain immutable after replacement.

The borrowed replacement is copied to owned Bytes before invoking publication.
Fatal allocation/instruction/provider errors still abort the process rather than
becoming `-1`; there is no fallible value construction after the provider reports
a commit. The state ceiling bounds one value, not combined snapshot, fallback,
retained-old-value and replacement memory. Native arena limits still apply.

This policy assumes callers use the methods without mutating the wrapper's
implementation fields. It supplies no schema validation, live reload, deletion,
multi-file transaction, CAS, external-writer protection or automatic rollback.
One wrapper is the authority for each logical state key; separate wrappers do
not observe each other's commits. The caller must serialize updates and own
validation/migrations. All local-filesystem, parent-directory trust, blocking
I/O, crash cleanup and physical durability limits from
[native publication](native-file-publication.md) still apply. Result `0` is
committed, not permission to replay non-idempotent business actions.

Source and bootstrap execution can test snapshot/admission policy, but actual
publication remains native-only and fails with the primitive's native-grant
diagnostic. This does not replace the Rust job/database/package host.

## Verification

```sh
./bin/oox harness harnesses/runtime-file-state.ooxh
node scripts/native-file-state-smoke.mjs /absolute/path/to/native-image
```

The focused harness checks invalid keys/limits, fallback and snapshot ceilings,
ignored fallback, non-overwriting invalid initialization and replacement limits
in source and bytecode modes. The native verifier uses the installed compiler
with separate source/application grants, normal and ASan/UBSan binaries, all
octets, absent and empty state, restart snapshots, immutable retained values,
missing write authority, failed rename with retry, and directory-sync failure
with committed in-memory state. CI retains its result on Linux and macOS;
local results do not establish that both platforms have passed.

Local macOS ARM64 native verification passes 24 cases across optimized and
ASan/UBSan builds, plus two installed `run` executions proving restart snapshot
loading. The accepted compiler image remains
`build/install/native-file-publication-2026-10-08`: its four compiler/backend
sources are unchanged, and isolated relocation/exact bytecode/C reproduction
passes again. This milestone adds language modules, not a native provider or a
new compiler image. Evidence: `/private/tmp/oxide-file-state-native-final.json`
and `/private/tmp/oxide-file-state-image.json`.

Final package/release verification passes 357 harness checks, 159-source
typechecking and benchmarking (1,105,515 source bytes), exact compiler/package
bytecode reproduction and isolated installed execution/self-reproduction/ABI
checks. Serial tests pass 450 engine and 64 CLI tests with two pre-existing
diagnostic ignores; all 101 script tests pass. Six compiled-host load requests
pass with zero failures, the temporary listener is stopped, and source-aware
release audit, formatting and diff checks pass.

Evidence: `/private/tmp/oxide-file-state-release-accepted.log`,
`/private/tmp/oxide-file-state-engine.log`,
`/private/tmp/oxide-file-state-node-all.log`,
`/private/tmp/oxide-file-state-typecheck.log`,
`/private/tmp/oxide-file-state-load.log`,
`/private/tmp/oxide-file-state-audit.log` and
`/private/tmp/oxide-file-state-format-check.log`.
The earlier failed release log is not acceptance evidence.
