# SHA-256 Byte Digests

`Bytes.sha256(value: &Bytes) -> String` computes SHA-256 over the exact octets
and returns 64 lowercase hexadecimal characters. Empty input, embedded zero,
non-UTF-8 bytes and UTF-8 encoding of strings are distinct, supported inputs.
The input is borrowed and remains available afterward. The result is owned
String storage that survives native collection in locals and object fields.

```oox
fn main() {
    let bytes = Bytes.fromUtf8("abc");
    println(Bytes.sha256(bytes));
    println(Bytes.length(bytes));
}
```

This pure, deterministic operation requires no filesystem, clock, random or
network grant. Reading a file to hash still requires the normal native snapshot
grant; hashing never opens a locator or re-reads live filesystem data. The
8,388,608-byte Bytes bound remains unchanged. Type/arity checks reject implicit
String input; explicitly use `Bytes.fromUtf8` for text. Same-named global
functions do not shadow qualified `Bytes.sha256` calls.

## Provider Boundary

The transitional source/VM host uses its existing RustCrypto SHA-256 dependency.
Native output uses Apple's CommonCrypto `CC_SHA256` on macOS and OpenSSL's
one-shot `SHA256` on Linux, with a caller-owned 32-byte digest buffer, checked
provider return and bounded input length. No custom cryptographic algorithm,
fallback digest, SHA-1, truncation or normalization is introduced.

Official provider references:
[Apple CC_SHA](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man3/CC_SHA.3cc.html)
and [OpenSSL SHA256](https://docs.openssl.org/3.0/man3/SHA256_Init/).

The backend emits the provider only when a digest call appears in lowered code.
Generated C declares `#define OOX_LINK_CRYPTO 1`; native installed `run`, `serve`
and `build` use that exact backend marker to bind the platform library. macOS
links CommonCrypto through the system libraries; Linux requires OpenSSL headers
and `-lcrypto`. Programs without the marker do not add the crypto dependency.
The launcher selects a fixed library flag, never arbitrary flags from `.oox`
strings or user arguments. Direct C compilation on Linux must add `-lcrypto`.
No Rust fallback is used by native commands. The native compiler itself does
not acquire a crypto dependency just because it can emit digest code.

The provider is bracketed by native instruction/deadline checks, but hashing
inside the platform library is synchronous and cannot be interrupted by those
checks. Input is bounded, not a proof of physical CPU latency, RSS or provider
thread-safety under concurrent workloads. OpenSSL/system-provider configuration
and deployment dependencies remain part of the host boundary. No FIPS
certification, deployment-provider provenance or clean-host Linux result is
claimed by local macOS tests.

## Integrity Is Not Authenticity

This primitive unblocks language-owned artifact and bundle digest verification.
A matching digest only establishes equality with an expected digest whose
origin is independently trusted. An attacker can replace both a file and its
unsigned manifest. Signing, trust-root management, authenticated manifests,
complete bundle build/install/upgrade/rollback and default Rust-host removal
remain open. Do not use raw SHA-256 as a MAC, password hash or signature.

## Language-Owned Artifact Policy

`runtime/artifact-digest.oox` provides `ArtifactDigest` to validate a safe relative
logical path, a caller-selected byte ceiling between zero and 8 MiB, and an
exactly 64-character lowercase hexadecimal expected digest before reading bytes.
Its `verify:expected:bytes:` message returns an empty String on a match, otherwise
a diagnostic for invalid input, missing snapshot, excessive size or mismatch.
Both signed-64-bit extrema are rejected with `invalid artifact byte limit`.
The negative-limit check uses the language's saturating subtraction semantics;
source, VM and optimized/sanitized native regression cases cover the minimum
integer rather than assuming ordinary machine negation is safe.

```oox
import "runtime/artifact-digest.oox";

fn main() {
    let verifier = ArtifactDigest;
    let error = [verifier verify: "artifact.bin"
        expected: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        bytes: 3];
    println(error);
}
```

Native execution requires an explicit `--asset artifact.bin /host/artifact.bin`
snapshot grant. An ambient file with the same name is not sufficient. The
expected digest must come from a separately trusted source. This checks one
immutable startup snapshot, not a signed bundle, live file, atomic multi-file
installation or upgrade/rollback transaction. Transitional source/VM execution
still reads host files and does not provide native grant confinement.

## Verification

Artifact-policy boundary follow-up: both signed-64-bit extrema return the
expected rejection diagnostic in source, VM, optimized native and ASan/UBSan
execution. The suspected arithmetic overflow was not reproduced: subtraction
already saturates in all three execution paths. No runtime/compiler policy
change was needed. Native coverage now passes 28 artifact cases, alongside 34
digest vectors, eight injected failures and five compiler rejections.

The fresh release passes 365 package checks, 168-source verification/benchmarking
(1,137,040 bytes), exact compiler/package reproduction and isolated installed
execution/self-reproduction/ABI checks. Six compiled-host load requests pass;
the temporary listener is stopped. Final source-aware audit, formatting and
diff checks pass. Evidence: `/private/tmp/oxide-artifact-limit-before.log`,
`/private/tmp/oxide-artifact-limit-native-before.log` (both passed, not bug
reproductions), `/private/tmp/oxide-artifact-limit-release.log`,
`/private/tmp/oxide-artifact-limit-load-final.log`,
`/private/tmp/oxide-artifact-limit-audit-final.log` and
`/private/tmp/oxide-artifact-limit-format-final.log`. The initial load attempt
without a listener failed and is not acceptance evidence.

```sh
./bin/oox harness harnesses/crypto-sha256.ooxh
./bin/oox harness harnesses/runtime-artifact-digest.ooxh
node scripts/native-sha256-smoke.mjs /absolute/path/to/native-image
```

Source and bytecode conformance cover empty/abc/multiblock vectors, every octet,
borrowed input reuse and qualified/global-call separation. Engine tests cover
type, arity and hand-authored bytecode rejection. Native verification compares
padding-boundary, Unicode, binary, million-byte and exact 8 MiB vectors against
Node's digest oracle in optimized and ASan/UBSan builds. It tests native result
ownership across forced collection, provider failure, byte-limit admission and
instruction-budget failure before/after hashing; installed `run`/`build` prove
linker integration. CI retains Linux/macOS results rather than assuming parity.
Artifact policy cases cover tampering, bounds, invalid hashes and paths, empty
snapshots and rejection of ungranted ambient files in both native variants.

## Accepted Native Evidence

The initial macOS ARM64 image `build/install/native-sha256-2026-10-08` passes twenty exact
native bootstrap stages and isolated relocated compiler C/bytecode reproduction
without Rust fallback. Optimized and ASan/UBSan verification passes 34 digest
vectors, eight injected failures, five compiler rejections and 24 artifact-policy
cases. Exact 8 MiB input, retained results across collection, installed `run` and
`build`, and absence of a crypto dependency in non-digest programs are checked.
Both source/VM harnesses pass four checks; all 102 script tests pass.

Native file-state, publication, binary HTTP and clock/entropy regressions pass.
The existing native service resource diagnostic passes 8,320 requests and checks
shutdown/rebind; its physical-resource and concurrency acceptance remain false.
The separate transitional compiled-host load check passes six requests with
zero failures, and its temporary listener is stopped.

Evidence: `/private/tmp/oxide-digest-bootstrap.json`,
`/private/tmp/oxide-digest-native.log`, `/private/tmp/oxide-digest-image.log`,
`/private/tmp/oxide-digest-focused.log`, `/private/tmp/oxide-digest-scripts.log`,
`/private/tmp/oxide-digest-state.log`, `/private/tmp/oxide-digest-publication.log`,
`/private/tmp/oxide-digest-http.log`, `/private/tmp/oxide-digest-time.log`,
`/private/tmp/oxide-digest-soak.log` and `/private/tmp/oxide-digest-load.log`.
Clean-host Linux, signing and production/default-host migration are not accepted
by this evidence.

Full-suite verification exposed a combined-compiler instruction-budget regression
that the initial native checks did not catch. Capability recording now exits
early for `String.*` and `Number.*`, which cannot denote privileged providers.
An independent pre-optimization baseline test verifies identical provider names,
metadata ordering and prefix-boundary behavior, including duplicates and
same-named nested targets, with reduced intrinsic-call work. The unchanged
50-million-instruction gate passes at 49,754,298 instructions for the combined
entry and 26,816,574 for the HTTP application. The failed initial engine run and
superseded release log are diagnostic evidence, not acceptance.
See `/private/tmp/oxide-digest-capability.log` and
`/private/tmp/oxide-digest-budget.log`.

Final acceptance uses `build/install/native-sha256-final-2026-10-08`, regenerated
only after the package bytecode and matching C seeds were refreshed. Its twenty
native stages, isolated relocated compiler reproduction and digest/artifact-policy
checks pass again. Combined C is 1,613,494 bytes under the unchanged 2 MiB output
ceiling. File-state and binary HTTP regressions pass on this final image. All 452 engine and
64 CLI tests pass serially in the release profile, with two existing diagnostic
ignores. Final release passes 361 package checks, 162-source typechecking and
benchmarking (1,111,381 bytes), exact package bytecode reproduction and isolated
installed launcher execution/self-reproduction/host ABI checks. Six final load
requests pass with zero failures and listener cleanup; source-aware release audit,
formatting and diff checks pass. Compiler headroom remains limited; the existing
budget gate must continue to run on compiler/backend changes.

Final evidence: `/private/tmp/oxide-digest-bootstrap-final.json`,
`/private/tmp/oxide-digest-native-final.log`,
`/private/tmp/oxide-digest-image-final.log`,
`/private/tmp/oxide-digest-http-final.log`,
`/private/tmp/oxide-digest-engine-final.log`,
`/private/tmp/oxide-digest-release-final.log`,
`/private/tmp/oxide-digest-focused-final.log`,
`/private/tmp/oxide-digest-state-final.log`,
`/private/tmp/oxide-digest-load-final.log`,
`/private/tmp/oxide-digest-audit-final.log` and
`/private/tmp/oxide-digest-format-final.log`.
