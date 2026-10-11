# Native Publication Receipt Integrity

`publish-build-destination` compares the entire granted receipt snapshot against
the granted directory's canonical identity followed by exactly one LF. The mode
check remains 0700. It no longer takes only the first line of the receipt, which
could ignore trailing text, duplicate records, blank lines or a trailing NUL and
also accept a missing final newline. There is no trimming, CRLF normalization or
prefix-only admission. Directory creation already emits the canonical identity
and LF; no launcher receipt format change is needed.

The existing identity/permissions failure rejects before executable publication.
An existing published program retains both bytes and inode when receipt admission
fails. The check still uses explicitly granted directory identity and mode: it
does not authenticate the receipt producer, retain a directory lease, prevent
live-directory races or prove crash durability. The launcher remains responsible
for transporting its private receipt snapshot; no host publication fallback is
introduced and no production resource ceiling changes.

Thirty optimized/sanitized component cases compile the exact current production
dispatch prefix. They cover positive creation/publication, existing-directory
rejection, identity/mode mismatch, missing publication authority, empty executable,
seven noncanonical receipt shapes and preservation of an already committed file.
The full production-entrypoint build smoke includes the same receipt cases rather
than treating component success as image acceptance.

The fresh macOS ARM64 image `build/install/native-receipt-2026-10-09` passes all
twenty image-backed bootstrap stages with exact regeneration, unchanged deadlines
and no Rust launcher invocation. All 66 optimized/sanitized full-entrypoint
build/publication cases, relocation/installed native commands/self-build and
1,033 optimized/sanitized image-verifier cases pass. The component's 30 cases
were compiled through the previous accepted image; full acceptance uses the new
image's own production entrypoint.

The dedicated compiler-budget test passes at 49,944,808 VM instructions, leaving
55,192 below the unchanged 50-million ceiling. HTTP remains at 26,450,019.
All 221 script tests and 369 package checks pass, as do fresh release, exact
package artifact reproduction, installed self-reproduction/host ABI and release
audit. Six compiled-host load requests have zero failures; model hydration was
skipped and the temporary listener is stopped. Evidence uses
`/private/tmp/oxide-publication-receipt-*.log`.

This accepts receipt canonicalization on macOS, not production readiness or
zero-Rust completion. Physical resource acceptance, signatures, live-directory
race protection, default Rust-host replacement and cold-bootstrap independence
remain unproven; this turn did not run a new cold bootstrap or Linux acceptance.
