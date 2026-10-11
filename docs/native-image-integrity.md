# Language-Owned Native Image Integrity

`runtime/native-image-integrity.oox` verifies the actual version-3 native compiler
image manifest produced by `scripts/native-compiler-image.mjs`. It uses the
existing language-owned JSON syntax/string codecs, native JSON object storage and
`Bytes.sha256`; no Rust launcher or host JSON parser is needed by the native
verifier. This is an integrity component, not the complete image installer.

The `verify:expected:platform:architecture:` message accepts manifest text, its
independently trusted SHA-256 digest, and caller-selected expected platform and
architecture. It returns an empty String on success or a diagnostic on failure.
The manifest is bounded at 16,384 Unicode characters, JSON syntax at 128 items
and eight levels. Every key is decoded before validation; unknown, duplicate and
newline-containing keys are rejected. No last-key-wins schema interpretation is
used, unlike the current JavaScript verifier's `JSON.parse` behavior.

The exact ten metadata keys, format 3, compiler kind, fixed entrypoints, ordered
modes/commands and `installedRustCommandReplaced: false` are checked. All nine
expected paths must occur exactly once, in any order. File records contain exactly
`path`, `bytes` and `sha256`. Paths must be safe relative names in the fixed
inventory. Digests are exactly 64 lowercase hexadecimal characters. Sizes are
canonical positive decimal integers up to 8 MiB, not strings, fractions,
exponents or negative values. Each immutable granted snapshot must have exactly
that size and matching digest. Verification failures publish no files or partial
accepted result, and the verifier can be reused after rejection.

The caller must pin the expected manifest digest from a separately trusted
source. Accepting a digest supplied alongside an attacker-controlled manifest
does not authenticate anything. Signatures, trust-root rotation and revocation
remain open. The manifest itself is not self-authenticating.

## Native Invocation

Compile `runtime/native-image-integrity-driver.oox` with explicit compiler source
grants for the verifier, `artifact-digest.oox`, `source-path.oox`,
`json-syntax-parser.oox` and `json-string-codec.oox`. At execution, provide the
manifest as a text `--source manifest.json /host/manifest.json` grant, and each of
its nine files as `--asset logical-path /host/image/logical-path`. Set application
configuration `manifest=manifest.json`, `expected=<trusted digest>`,
`platform=<expected platform>` and `architecture=<expected architecture>`.
The verification driver prints the returned diagnostic; an empty output line is
success, not a special process exit code. Existing aggregate 8 MiB snapshot and
runtime instruction/arena budgets still apply. The real local image fits those
limits; no larger budgets have been introduced for verification.

The class hashes the original manifest text, not a canonical rewrite. Whitespace
or key-order changes therefore require a new independently trusted digest.
The JSON codecs validate syntax and normalize decoded strings for schema checks.
The manifest and every asset must be separate explicit grants. A same-named
ambient file cannot satisfy a missing native grant. Transitional source/VM file
execution still reads host files and does not provide native grant confinement.

## Verification And Remaining Gates

The companion JavaScript image verifier now reads the manifest and declared
payloads through the shared checked-file reader. Its manifest is limited to
2 MiB of bytes and decoded with fatal UTF-8 validation; manifest plus declared
payloads must fit an aggregate 8 MiB byte budget. The budget is checked before
each payload allocation. These are host-verifier byte limits, not the native
verifier's 16,384-character JSON limit. Existing version-1/2/3 schema handling
remains supported.

Each checked read requires a single-link, non-set-ID regular file, uses
non-following/non-blocking open flags, and compares descriptor/path identity,
size, mode and nanosecond mutation timestamps before and after reading. The
evidence module retains its existing reader API by re-exporting the shared
implementation. This detects observable mutations; it is not an atomic image
snapshot, ancestor lease, executable pin or authenticity check. JavaScript
duplicate-key policy remains different from the language-owned verifier.

The JavaScript verifier also enforces exact decoded manifest keys (eight for
version 1, ten for versions 2/3) and exact `path`, `bytes`, `sha256` file-record
keys. Null, array and primitive manifest/record shapes, missing keys, unknown
metadata, prototype-named keys and escaped unknown keys are refused. This
prevents unsupported acceptance flags from being returned as verified manifest
metadata. Supported legacy manifests remain accepted, and key order is not
significant. `JSON.parse` still collapses duplicate keys before these inventory
checks; duplicate-key refusal and canonical numeric spelling remain separate
native/host parity gaps. Bootstrap-report schema handling is unchanged.

Required payload size and entrypoint execute bits are checked on the BigInt
metadata used to admit the checked read, not a preceding independent path stat.
That snapshot must then match the opened descriptor and final descriptor/path
observations. Losing executable permission between preliminary inspection and
read admission refuses the payload before opening it; losing permission after
admission refuses the metadata match. Restoring permission allows a subsequent
verification. This is observed read-time policy, not a check/execute lease or
protection against changes after verification returns.

All declared payloads other than `bin/oox-native` are also fatal-decoded as
UTF-8 after their checked reads and digest comparisons. This includes the shell
launcher, generated C, bytecode, four source files and bootstrap report. The
report is parsed from strictly decoded text rather than replacement-decoded
bytes. Self-consistent hashes do not override invalid text encoding. Valid
multibyte UTF-8 remains supported; the native executable is opaque binary.
Encoding checks do not establish source/bytecode/C/shell syntax, executable
format, reproducibility or authenticity. Bootstrap-report unknown/duplicate-key
handling is unchanged.

Focused fixtures cover oversized/malformed manifests, aggregate budget overflow,
hardlinks, set-ID files and same-inode payload mutation. Existing evidence-reader
race fixtures continue to run against the shared implementation. The retained
real Linux image and all nine reports pass revalidation without new gate
execution; the manifest SHA-256 remains
`ae8857a5ab9dff8e2b1f58e955197037137c3ea6adfcf5bcd511d9da01324def`.

```sh
./bin/oox harness harnesses/runtime-native-image-integrity.ooxh
node scripts/native-image-integrity-smoke.mjs /absolute/path/to/native-image
```

The native verifier tests the complete real image plus generated manifests with
arbitrary binary payloads, tampering, exact-size mismatches, absent grants,
unsafe/unknown/duplicate paths, malformed JSON, wrong metadata/types, duplicate
and escaped keys, size admission, reversed file ordering and recovery after
failures. Both optimized and ASan/UBSan binaries must pass; the compiler image
must match the current compiler/backend sources. CI records macOS/Linux evidence
separately rather than assuming portability from local results.

This checks manifest inventory and bytes, not executable permissions, symlink or
directory identities after startup, live files, bootstrap-report semantics or
cross-file evidence relationships. Startup grant admission enforces its existing
regular-file rules. JavaScript's full image verifier still owns OS permission and
bootstrap-evidence checks. The separate
[NativeImageVerification wrapper](native-bootstrap-evidence.md) now adds
language-owned report semantics and six bundled-payload relationships; using
`NativeImageIntegrity` alone still does not check those relationships or OS
permissions.
Default Rust package execution, bundle creation/install/upgrade/rollback,
signing and clean-host Linux/staging acceptance remain open.

## Local Evidence

The current macOS ARM64 compiler image
`build/install/native-sha256-final-2026-10-08` compiles this verifier without a
core/compiler change. Both optimized and ASan/UBSan binaries pass 82 cases,
including all nine files of that real image and an independent generated binary
payload inventory. Two source/bootstrap-VM policy harness checks pass. All 165
package sources pass typechecking, including ownership checks. All 102 script
tests pass, and six compiled-host load requests have zero failures with the
temporary listener stopped. The initial ownership-rejected release attempt is
not acceptance evidence.

Evidence: `/private/tmp/oxide-image-integrity-native-accepted.log`,
`/private/tmp/oxide-image-integrity-focused-final.log`,
`/private/tmp/oxide-image-integrity-typecheck-final.log`,
`/private/tmp/oxide-image-integrity-scripts.log`,
`/private/tmp/oxide-image-integrity-load.log` and
`/private/tmp/oxide-image-integrity-format-final.log`.
Linux CI results and the remaining trust/installation/provider gates are not
proven by these local results.

Final serial release-profile tests pass 452 engine and 64 CLI checks, with the
two existing diagnostic ignores unchanged. Full release passes 363 package
checks, 165-source typechecking and benchmarking (1,122,714 bytes), exact compiler/
package reproduction and isolated installed launcher execution/self-reproduction/
host ABI checks. Final source-aware release audit, formatting and diff checks
pass. Same-instance recovery is exercised before each of the 82 native cases,
not inferred only from separate fresh processes.

Final full-suite evidence: `/private/tmp/oxide-image-integrity-engine.log`,
`/private/tmp/oxide-image-integrity-release-final.log` and
`/private/tmp/oxide-image-integrity-audit.log`. The earlier
`/private/tmp/oxide-image-integrity-release.log` stopped on ownership typechecking
and must not be cited as successful release evidence.
