# Immutable Bytes

`Bytes` is an immutable, length-delimited sequence of octets, distinct from
`String`. It is available in source execution, bootstrap bytecode execution,
and native C output. No UTF-8 validation or decoding is performed on byte values.

| Operation | Result |
| --- | --- |
| `Bytes.empty()` | Empty bytes |
| `Bytes.fromUtf8(text)` | Exact UTF-8 encoding of a borrowed String |
| `Bytes.fromByte(number)` | One octet; number must be 0 through 255 |
| `Bytes.length(value)` | Byte length, not character count |
| `Bytes.at(value, index)` | Octet as Number; index is zero-based |
| `Bytes.concat(left, right)` | Immutable concatenation |
| `Bytes.sha256(value)` | 64 lowercase hexadecimal characters over exact octets |

Length, indexing, concatenation and hashing borrow byte values. Concatenation does not mutate
either input. Returned values may share immutable storage; retaining an object
field, function argument, local, or callback result retains that storage through
native collection. A borrowed parameter can be copied into an owned result with
`Bytes.concat(value, Bytes.empty())`.

```oox
fn copy(value: &Bytes) -> Bytes {
    return Bytes.concat(value, Bytes.empty());
}

fn main() {
    let payload = Bytes.concat(Bytes.fromByte(0), Bytes.fromByte(255));
    println(Bytes.length(payload));
    println(Bytes.at(payload, 1));
}
```

Byte construction/composition is bounded at 8,388,608 bytes. Native execution
also retains its existing 16 MiB arena and instruction/output limits. Invalid
octets, negative or out-of-range indexes, and exceeded limits are fatal runtime
errors, not recoverable `Runtime.fail` signals. Type checking rejects implicit
String/Bytes substitution. Checked callbacks admit Bytes signatures separately
from String signatures. Printing a byte value produces `<Bytes N>`, not raw
payload output.

See [SHA-256 Byte Digests](crypto-sha256.md) for platform providers, artifact
verification and the distinction between integrity and authenticity.

## Verification And Remaining Boundary

`fixtures/bytes.oox` and `harnesses/bytes.ooxh` cover all 256 octets,
UTF-8 byte lengths, embedded NUL, immutable copies, fields, and checked callbacks.
Engine tests additionally cover fatal bounds and exact composition limits.

After exporting a current native compiler image:

```sh
node scripts/native-bytes-smoke.mjs /absolute/path/to/native-image
```

The verifier checks matching compiler/backend sources and runs normal and
ASan/UBSan binaries for the fixture, invalid bounds, exact/over-limit
composition, callback signature mismatch, and retained bytes after enough
allocation to force collection.

Accepted image: `build/install/native-bytes-2026-10-08`. All twenty native
normal/sanitized cases and five compiler rejection cases pass. Native bootstrap
passes twenty exact-regeneration stages without invoking the Rust launcher.
The combined compiler emits 2,045,536 bytes under its unchanged 2,097,152-byte
output ceiling. The final serial suite passes 447 engine and 64 CLI tests
(two existing diagnostics ignored); release passes 345 package checks,
150-source benchmarking, exact bytecode reproduction, isolated installed-host
checks and source-aware audit. This accepts only the byte-value foundation.

## Binary File And Transport Integration

`File.readBytes(path)` returns immutable Bytes and `File.existsBytes(path)`
checks byte-readable files. Source/bootstrap execution reads regular host files
with the 8 MiB byte bound; it does not provide native grant confinement.
`Tcp.writeBytes(handle, bytes)` is native-only, like the existing TCP primitives.
It writes exact octets using the existing deadlines and connection/cumulative
byte budgets. A payload over the connection budget sends no prefix and returns
false. This is not a general guarantee against partial writes on network errors.

Native applications admit explicit startup snapshots:

```sh
/absolute/path/to/native-image/bin/oox run app.oox -- \
  --asset images/photo.bin /absolute/path/to/photo.bin
```

Native `serve` also forwards `--asset logical-name OS-locator` to the application.
Compiler input grants remain `--source`, validated UTF-8 text. Asset options
before the `run` separator are rejected. Both grant kinds share one namespace,
256 entries and 8,388,608 total snapshot bytes. Names must be safe relative
logical paths. Duplicate names, symlinks, directories and special files are
rejected; there is no ambient filesystem fallback. Snapshots are immutable
and remain available after the locator changes or is deleted.

`File.read`/`File.exists` admit only text grants. `File.readBytes` and
`File.existsBytes` admit either text or raw grants without decoding. Raw bytes
never bypass the compiler's UTF-8 input validation.

```sh
node scripts/native-assets-smoke.mjs /absolute/path/to/native-image
```

The verifier exercises all 256 octets, text/raw isolation, absent grants,
exact/over-limit shared budgets, unsafe names and special files, plus byte-exact
TCP output after snapshot deletion and following-connection recovery in normal
and ASan/UBSan builds. The fresh image `build/install/native-assets-2026-10-08`
passes all 52 native cases and three compiler rejection cases, plus twenty exact
native self-bootstrap stages. Its combined C output is 2,050,936 bytes under
the unchanged 2 MiB ceiling. Relocated commands, immutable-Bytes collection
checks and HTTP recovery/router regressions pass. Complete TCP regressions pass
284 service-loop requests, sixteen failed-handler/following-healthy requests,
and text-asset, framing, admission and shutdown checks in both variants.
Full serial verification passes 448 engine and 64 CLI tests, with two existing
diagnostics ignored. Release passes 347 package checks, exact bytecode
reproduction, 151-source benchmarking and isolated installed-host/ABI checks.
Six compiled-host load requests pass; the temporary listener is stopped.
Source-aware release audit, formatting and diff checks pass.

Evidence: `/private/tmp/oxide-assets-native-final.log`,
`/private/tmp/oxide-assets-bootstrap-final.json`,
`/private/tmp/oxide-assets-engine-final.log`,
`/private/tmp/oxide-assets-release-final.log`,
`/private/tmp/oxide-assets-launcher-final.log`,
`/private/tmp/oxide-assets-image-final.log`,
`/private/tmp/oxide-assets-bytes-final.log`,
`/private/tmp/oxide-assets-http-final.log`,
`/private/tmp/oxide-assets-tcp-final.log`,
`/private/tmp/oxide-assets-load-final.log`,
`/private/tmp/oxide-assets-audit-final.log`.

This accepts binary snapshots and native byte writes. The subsequent
[binary HTTP milestone](http-binary-files.md) accepts the opt-in native
`Response.file` provider and bounded byte-exact HTTP framing; streaming and
default-host migration remain separate gates.
