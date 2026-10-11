# Native Build Publication

The compiler entrypoint implements two internal modes:

* `create-build-destination`: exclusively create the granted `build.destination`
  directory, require creation acknowledgement and emit its `device:inode` receipt.
* `publish-build-destination`: require the granted directory snapshot to match
  that receipt and mode 0700, reject empty executable snapshots, publish through
  an executable-only `build.program` grant and require publication acknowledgement.

Receipt hardening now compares the entire identity receipt, including exactly one
final LF, rather than admitting its first line alone. Trailing records/data and
missing/noncanonical line endings reject before publication. Thirty optimized/
sanitized component cases and 66 full-entrypoint cases pass, including preservation
of an existing executable. Fresh image-backed acceptance passes. See
[Native Publication Receipt Integrity](native-publication-receipts.md).

The launcher supplies only fixed internal grants to these invocations, not caller
compiler/application options. The shell no longer performs final `mkdir`/`ln`;
it transports receipts and requires the exact publication acknowledgement.
The initial existing-destination check remains an advisory early rejection.
The native creation grant is the exclusive admission check after compilation.
Published files have mode 0755 inside the private mode-0700 destination.
Publication copies bytes instead of creating a hard link. Source/compiler work,
path adaptation, scratch creation, startup, signals and scratch cleanup remain
as described in [Native Compiler Build](native-compiler-build.md).

## Current Acceptance

The scoped native publication transfer is now verified on macOS ARM64 in
`build/install/native-receipt-2026-10-09`. Image-backed bootstrap passes all
twenty stages and exact regeneration under unchanged deadlines. Sixty-six full
production-entrypoint optimized/sanitized build/publication cases pass, including
directory identity/mode, empty executable and acknowledgement rejection. Relocated
installed native commands and self-build pass with exact bytecode/C reproduction.
The 1,033-case optimized/sanitized native image-verifier corpus also passes.

All 221 script tests, the dedicated compiler-budget test and 369 package checks
pass. The entrypoint uses 49,944,808 VM instructions, leaving 55,192 below the
unchanged ceiling. Fresh package release, installed self-reproduction/host ABI, source-aware
release audit and six compiled-host load requests pass. Model hydration was
skipped; the temporary listener and owned bootstrap children are stopped.
Logs: `/private/tmp/oxide-publication-receipt-*.log`. The unchanged backend's
sixteen native-focused unit tests and cold-bootstrap run passed in the previous
`native-push-2026-10-09` milestone; they were not rerun for this receipt-only change. See
[Generated Native Execution](native-c-backend.md) for the push-helper inlining
boundary that closed the prior deadline failure.

This accepts the scoped compiler/launcher publication delegation, not a retained
directory lease, atomic parent transaction, crash recovery, sandboxing, default
Rust-host replacement, cold-bootstrap independence or production readiness.

## Previous Deadline Failure

Compiler budget and package/release gates now pass after the work described in
[Compiler Budget Optimization](compiler-budget-optimization.md). Verification
passes 138 compiler unit tests (two diagnostic tests ignored), 369 package checks,
208 script tests, seventeen native driver assertions, exact package artifact
reproduction and installed self-reproduction/host ABI. Fresh compiled-host load
passes six requests with zero failures; the owned listener is stopped. Final
release audit passes and security auditing reports zero warnings.

Native publication image acceptance remains open. The first isolated attempt rejected a
stale `build/native-compiler.c` reference at stage 2 and exported no image. The
unchanged accepted native backend regenerated that reference from the current
verified compiler artifact; the driver C reference already matched exactly.
The isolated retry passed the seed-reference checks and reached full entrypoint
generation, but failed the unchanged 180-second native execution deadline. It
exported no image. Full-entrypoint build/publication checks on a fresh accepted
image remain unproven. The last accepted image is still
`build/install/native-report-2026-10-09`. Equality checks and production ceilings
remain unchanged. All owned bootstrap children are stopped. Logs:
`/private/tmp/oxide-signature-tables-*.log`.

Next: measure and reduce aggregate native bootstrap build time without raising
the deadline or weakening exact regeneration, then rerun isolated bootstrap,
full compiler build/publication tests and relocated installed commands. Package
release success alone does not accept the native publication transfer.

The first build-time diagnostic milestone is complete: the isolated profiler
measures compiler/backend/entrypoint C builds at 20.33/3.67/37.34 seconds with
unchanged flags. Applying those measurements to their two bootstrap generations
suggests about 123 seconds in these six builds alone, not a full-bootstrap timing.
All 221 script tests pass, including thirteen profiler regressions. See
[Native Build Profiling](native-build-profiling.md). No new native image is accepted.

## Earlier Failed Draft

The initial transfer was **not accepted**. Compiling the expanded `oox-native.oox` through
the last accepted native image exceeded the unchanged compiler instruction budget.
The unchanged accepted entrypoint compiles with the same grants. A temporary
phase probe reaches body emission before exhausting its budget; reducing message
declarations and consolidating guards did not resolve the failure. The current
implementation preserves the previous build guards and dispatches publication
directly in `main`, without the unsuccessful guard abstraction.

`node scripts/native-compiler-build-smoke.mjs <trusted-native-image>` remains the
full-entrypoint acceptance gate. It compiles production source through the native
frontend before exercising build and publication cases; the initial draft failed
at that compilation. No host fallback or raised ceiling hid the failure.
No native image was accepted or exported for that draft.

Package `release` also failed while building `oox-native.oox` at the bootstrap
artifact VM's 50-million-instruction limit, in `bytecodeBodyStatement:` during
class/message body emission. This corroborates a language frontend bottleneck,
not just native allocator overhead. The release audit returned six failures,
including stale benchmark/load source digests and an older installation/runtime
boundary. These are failed gates, not accepted evidence. Security auditing passes
with zero warnings for the draft. No new load listener is started for a release
that failed before packaging.

`node scripts/native-build-publication-smoke.mjs <trusted-native-image>` separately
extracts the exact publication dispatch prefix from production source and compiles
it through the trusted native compiler without unrelated compiler/backend imports.
Its fourteen optimized/sanitized cases pass creation, existing-destination
rejection, changed identity/mode, missing output authority, empty inputs, exact
bytes/mode and execution. This proves component behavior, not full compiler
self-compilation or bootstrap compatibility. Its JSON explicitly reports those
two acceptance claims as false. Launcher mocks additionally test contaminated,
missing and unsuccessful publication acknowledgements without a shell fallback.

## Earlier Frontend Budget Work

Statement extraction now fills a caller-owned token buffer and serializes once,
including an `if`/`else` pair. Block scanning compares exact brace tokens;
condition-header seeking is iterative. Message arity caching retains builtin
fallbacks and misses, with declaration invalidation preserving user precedence.
The focused `compiler-statement-buffer` harness passes both source execution and
bootstrap VM checks for nested boundaries, truncated blocks, builtin arities,
negative-cache hits and newly published declarations.

An updated standalone frontend, compiled through the last accepted native image,
successfully compiles the full current entrypoint under the unchanged native
compiler profile. This is a diagnostic seed bridge, not an accepted bootstrap or
exported image. An instrumented temporary phase probe measures 79,491,992 native
instructions: approximately 19.4 million for lexing/imports, 14.9 million for
static-call validation and 24.0 million for body emission. Native counts are not
interchangeable with VM counts. Reaching the limit during body emission did not
establish that emission alone caused the budget failure.

That iteration's package release still failed at the unchanged 50-million VM instruction
limit, now in `bytecodeWhileOpen:condition:label:`. No ceilings were raised.
Logs: `/private/tmp/oxide-statement-buffer-*.log`; diagnostic artifacts use the
same prefix. The native component result does not waive package acceptance.

That iteration's verification passed all 369 package checks and 208 script tests, typechecked
173 sources and one linked set, and passes formatting/diff checks and security
auditing with zero warnings. Native execution passes all eleven focused driver
assertions; its emitted bytecode differs from the package artifact only in the
transport's final newline. Release audit rejects seven stale/incomplete gates,
including the changed source count and package digest. No fresh load run is used
to certify a release that failed before packaging. Direct entrypoint bytecode
compilation reproduces the same VM budget failure.

Subsequent exact-table/prefilter work cleared package self-compilation; see the
current acceptance section above. Native bootstrap/image and full-entrypoint
publication remain separate gates. Do not call this zero-Rust completion or
production readiness.

## Residual Boundaries

Directory identity compares admitted snapshots, not a retained cross-invocation
lease. Trusted parents and immutable private staging remain prerequisites;
concurrent replacement and executable identity races are not solved. Output
admission pins its parent separately and does not establish an atomic directory
transaction. Failed publication or a crash may leave a newly created directory,
or a committed file without an acknowledged receipt. The launcher never deletes
that destination or guesses ownership; it cleans only its private scratch tree.
Provider fsync acknowledgement is not physical durability acceptance. Signing,
rollback, child sandboxing and default Rust-host removal remain open.
