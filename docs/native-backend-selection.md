# Native Backend Selection

## Staged Selection (2026-10-30)

Format-4 staged images can now be selected explicitly through `bin/oox` using the
[standalone staged verifier](native-staged-image-verifier.md):

```sh
OOX_NATIVE_IMAGE=/absolute/accepted-staged-image \
OOX_NATIVE_VERIFIER=/absolute/trusted-tool/oox-staged-verify \
OOX_NATIVE_MANIFEST_SHA256=TRUSTED_MANIFEST_SHA256 \
OOX_NATIVE_RECEIPT_SHA256=TRUSTED_RECEIPT_SHA256 \
OOX_NATIVE_INVENTORY_SHA256=TRUSTED_INVENTORY_SHA256 \
./bin/oox --project-root /absolute/project run /absolute/project/main.oox
```

The three digests are independent, externally trusted lowercase SHA-256 values,
not hashes obtained from a candidate and implicitly promoted to trusted pins.
Trust the verifier installation separately. Presence of either new receipt or
inventory variable, even empty, requires both valid extra pins plus the original
image/verifier/manifest configuration. Any incomplete native configuration fails
without Rust fallback. With both extra variables absent, the legacy format-3
selection contract remains available. Only all five variables absent retains
the unselected package-engine behavior.

Staged selection supports `bytecode`, `compile`, `lower`, `build`, `run`, `serve`
and `--help`, with an optional `--project-root directory` before the command.
Command validation examines the command after that option without changing argv;
it cannot be used to route unsupported lifecycle commands to Rust. All four
stage executables must be available. The verifier receives image, manifest pin,
receipt pin and inventory pin as four literal arguments. It must return status
zero, no stderr and the exact LF-terminated success receipt before the candidate
command is executed. Caller cwd/argv are preserved; caller secrets and selection
variables are removed from both verifier and candidate environments.

Verifier failure status is preserved, but raw verification stdout/stderr are not
echoed. Successful operations with diagnostics are also refused. Candidate
command output/status, including semantic compiler diagnostics, still pass
through after verification. Cancellation while a verifier is starting is retained
until its PID is published; active cancellation forwards the exact signal and
reaps the verifier. Idle cancellation exits rather than reaching candidate exec.

Staged tools must contain the regular executable `signal-exec` beside the
verifier wrapper. This small native bridge resets/unblocks HUP/INT/QUIT/TERM
before exec. Without it, a background shell verifier inherited ignored SIGINT on
the observed macOS host even though the selector forwarded that signal. Plain
shell-verifier tests now check actual HUP/INT/TERM delivery and reaping, without
depending on Node to reset signal handling. Missing/symlinked bridges refuse
selection. The standalone adapter uses the same bridge for its native operations.
Those signal tests observe ready verifiers, not pre-main cancellation latency,
descendant containment or a deadline for uncooperative processes.
Legacy format-3 tools do not acquire a new bridge requirement; forwarding still
does not impose a deadline on an uncooperative legacy verifier.

This is explicit selection, not default Rust-host removal or migration of package
lifecycle commands. Verification still does not retain executable leases or
atomically bind checks to later execution. Keep images and trusted verifiers
private and immutable. No producer authentication, physical-resource acceptance,
installation, deployment or Linux/clean-host acceptance follows from selection.

## Verifier Cancellation Signals

While waiting for image verification, `bin/oox` forwards the actual `SIGHUP`,
`SIGINT` or `SIGTERM` to its verifier, waits for that child and exits with 129,
130 or 143 respectively. Previously all three cancellation paths sent SIGTERM.
Three signal-observing subprocess regressions check exact delivery, exit status,
reaping and absence of Rust fallback on both macOS and Linux ARM64. All 404
script tests pass on each platform.

Fresh real native launcher suites also pass on both ARM64 platforms: six
commands, three compiler failure-preservation checks, five static-site requests,
and idle/partial-request SIGINT/SIGTERM cancellation with immediate port rebind.
Reports: `/private/tmp/oxide-exact-cancellation-{mac,linux}-selection.json`, with
empty matching `.err` files. These service checks are separate from the new
signal-observing verifier fixtures.

This concerns the direct verifier child only. It does not provide containment
for escaped descendants, a deadline for an uncooperative trusted verifier, or
change signal handling after the launcher execs the native image. Native HUP
service shutdown acceptance is not established by these verifier tests.

## Atomic Wrapper Publication

The verifier builder prepares its wrapper in an exclusively created private
staging directory inside the output directory, sets mode `0700`, then publishes
it using a hard link into the output directory. The final name is never opened
for writing or chmod. A competing file, symlink, directory or directory symlink
at `oox-image-verify` causes publication to fail without replacing that entry or
writing into it. Staging is removed on success or failure; a successful wrapper
has one link after cleanup. Filesystems without hard-link support fail closed.

Four deterministic regressions inject competing entries immediately before the
link operation, after the earlier absence check. Both macOS and Linux ARM64 pass
all 19 builder checks, including foreign-content preservation and staging
cleanup. Fresh native verifier builds verify accepted images on both platforms:
`/private/tmp/oxide-wrapper-publication-{linux,mac}-verify.json`.

This protects the final wrapper entry, not replacement of an ancestor directory,
concurrent mutation of compiler/program bytes, executable check-to-exec races or
signed authenticity. The image and output parent must remain genuinely trusted,
private and stable. It does not remove the default Rust host.

## Verifier Construction Guards

`build-native-image-verifier.sh` requires a regular executable compiler launcher
and non-symlink image/bin directories before invoking the trusted compiler. A
successful build command must produce a non-symlink directory and a nonempty,
regular, executable `program`; otherwise no wrapper is installed. An existing
wrapper path, including a dangling symlink, is refused rather than overwritten.
Rejected outputs are left in place for diagnosis, never deleted as presumed
owned. These are path preflight checks, not descriptor-bound publication or
check-to-exec race protection. The caller must still supply a genuinely trusted
image and a private stable destination parent; no signature trust is inferred.

Nine new refusal regressions cover compiler/image/bin symlinks, missing/empty/
nonexecutable/symlink programs, symlink output directories and existing wrappers,
preserving foreign program/wrapper contents. Fresh Linux and macOS ARM64 native
verifier construction and execution against accepted images pass. Reports:
`/private/tmp/oxide-verifier-guard-{linux,mac}-verify.json`, with empty `.err`.
No full bootstrap or default-host migration is established by these checks.

The repository command `bin/oox` can explicitly select an accepted native image.
Only when all five recognized selection variables are unset does it retain the existing
Rust release/debug engine behavior. A present variable, even with an empty value,
selects the native configuration-validation path and cannot fall back to Rust.
This is an opt-in migration path, not removal of the default Rust host or migration
of package lifecycle commands.

Provide the original three environment variables for a legacy format-3 invocation,
with both staged-only variables absent:

```sh
OOX_NATIVE_IMAGE=/absolute/path/to/accepted-image \
OOX_NATIVE_VERIFIER=/absolute/path/to/trusted-verifier/oox-image-verify \
OOX_NATIVE_MANIFEST_SHA256=TRUSTED_LOWERCASE_SHA256 \
./bin/oox run examples/hello.oox --resource-profile compiler
```

The digest must be the original manifest-byte SHA-256 obtained from an independently
trusted acceptance report/channel, not a hash derived from an untrusted candidate.
The verifier executable and its companion `program` must also be independently
trusted. See [Native Image Verifier](native-image-verifier-tool.md) for verifier
construction and its trust boundary. `TRUSTED_LOWERCASE_SHA256` above is a placeholder
for exactly 64 lowercase hexadecimal characters.

Supported native commands are `bytecode`, `compile`, `lower`, `run`, `build`,
`serve` and `--help`. Arguments and caller working directory are retained literally;
relative image/verifier paths are resolved against that directory. The selected
image uses its existing explicit source/application grants and resource profiles.
For native serving, supply a source and application listener grant:

```sh
# Use the same three trusted selection variables as above.
./bin/oox serve app.oox --resource-profile compiler -- --listen 127.0.0.1:8080 1000
```

That example assumes the selection variables are exported. Selecting native mode
for `release`, package `test`, default package `serve` without a source, or another
unsupported workflow does not route that workflow to Rust. Unset all five variables
to use the existing package engine explicitly.

```sh
unset OOX_NATIVE_IMAGE OOX_NATIVE_VERIFIER OOX_NATIVE_MANIFEST_SHA256
unset OOX_NATIVE_RECEIPT_SHA256 OOX_NATIVE_INVENTORY_SHA256
./bin/oox release
```

Exporting empty values is not equivalent to unsetting these variables. This keeps
an incomplete shell/profile configuration from silently changing execution backends.

Partial selection, malformed digests, unavailable/symlinked executables, failed
verification and noncanonical verifier acknowledgements reject without Rust fallback.
The trusted verifier runs before candidate command execution, in a clean environment.
Its success receipt must equal `native image snapshots verified` plus exactly one
LF. Nonzero status is preserved without leaking verification stdout/stderr;
status-zero diagnostics are refused as well;
candidate command status/output are passed through. Cancellation forwards to the
owned verifier process and waits for it before scratch cleanup. The native command
is then executed in a clean environment, retaining the installed launcher's own
signal forwarding and cleanup behavior.

Local macOS ARM64 acceptance uses `build/install/native-arity-tail-2026-10-09` and
`build/install/native-select-verifier-2026-10-09`. Twenty-six focused launcher tests
and the real image smoke cover literal paths/argv, preserved cwd/status, clean
environments, canonical receipts, configuration/digest rejection, symlink rejection,
no fallback, cancellation, native compile/lower/run/build/serve, an exact TCP
response with clean server exit, and tampered-launcher
rejection before execution. Seven regression cases additionally cover lone
empty/nonempty settings and three empty exported settings, with a marker proving
that the Rust engine was not selected. Only absent variables retain default Rust
behavior. The full 252-test script suite passes. CI configures
the same smoke on macOS and Linux; configuration is not an observed Linux pass.

Verification does not retain executable leases or atomically bind verification to
execution. Keep accepted images and trusted verifiers in private, immutable storage;
live-directory replacement and check/exec races remain open. This is not signing,
sandboxing, physical resource enforcement, production capacity or cold-bootstrap
independence. No compiler/runtime source changed and no new compiler image is
claimed. Evidence: `/private/tmp/oxide-native-select-*`.

Fresh release passes all 369 package checks, exact compiler/package reproduction,
benchmarking of 173 sources, installed execution/self-reproduction and host ABI.
Default compiled-host load passes six requests with zero failures; model hydration
was skipped and the owned listener is stopped. Package format, shell/JavaScript
syntax, workflow YAML and diff checks pass. These gates do not establish production
readiness.
Final release audit passes; all owned verification processes have exited.

## Rejected Source And Recovery

The real-image smoke rejects an unresolved function through repository-selected
`compile`, `run` and `build`. For each command it compares exit status, signal,
stdout and stderr exactly with direct invocation of the accepted native image.
Both paths must fail normally, without success output, and retain native diagnostics.
The build targets an already populated output directory: executable bytes, inode,
mode and directory entries must remain unchanged. The preserved program must still
execute successfully, and a following valid compilation must reproduce the earlier
C output exactly. CI retains each command's failure status and recovery result in
the existing native-selection smoke report.

Local macOS ARM64 checks pass against the unchanged accepted arity-tail image;
all three rejected commands exit 1 and recovery passes. All 252 script tests pass.
Evidence: `/private/tmp/oxide-native-failure-smoke.json` and
`/private/tmp/oxide-native-failure-tests.log`. This is source-rejection regression
coverage, not crash durability, concurrent publication, check/exec race protection,
Linux acceptance or default Rust-host removal. No compiler/runtime change or new
bootstrap is claimed.

## Source-Mode Static Site

The real repository-launcher smoke also compiles and serves a small routed site
through selected native `bin/oox serve`. Compiler dependencies are explicit source
grants; application HTML and CSS use explicit asset grants after `--`. No ambient
filesystem authority is granted. Five sequential HTTP exchanges verify exact
homepage HTML, HEAD with the same Content-Length and no body, exact stylesheet
bytes and media type, a 404 for a routed file that exists on disk but has no asset
grant, and a successful homepage after that denial. The full HTTP router,
application, file-response and transport stack runs, not a handwritten TCP response.
All wire bytes, per-request success/error output and clean service exit are checked.

Local macOS ARM64 acceptance passes against the unchanged accepted arity-tail
image. The existing CI smoke report retains a `staticSite` result with request
count, framing, grant-denial and recovery evidence. Evidence:
`/private/tmp/oxide-native-site-smoke.json`. The fixture is bounded to five requests
and a 60-second owned-process-group cleanup watchdog; it is not a deployable site,
PHP interpreter, hot-reload implementation or production listener replacement.
No TLS, deployment, hostile-load capacity, Linux acceptance, physical sandboxing
or default Rust-host removal is established. No compiler/runtime change or new
bootstrap is claimed.

After the empty-export regression fix, fresh release/audit, all 369 package checks,
exact reproduction, installed self-reproduction/host ABI and six default
compiled-host requests pass again. The real-image smoke also explicitly checks
three empty exported settings reject without fallback. No compiler/runtime source
changed or new bootstrap was needed. Regression evidence:
`/private/tmp/oxide-native-empty-selection-*`.

## Real Service Cancellation

The real-image repository-launcher smoke also starts a persistent native service
for four cancellation cases: SIGINT/SIGTERM, each while idle and with an accepted
partial request. Every service first completes an exact healthy TCP exchange.
Active cases wait for an application-produced interim response before signalling,
proving acceptance rather than assuming a connected client has been accepted.
The incomplete request remains subject to the unchanged 1,000 ms connection
deadline; it produces no final success response. Launcher exit codes are 130/143,
diagnostics are empty, and the released listener port is rebound immediately.

The fixture owns client sockets and the child process group. A 25-second watchdog
bounds stalled test cleanup; shutdown elapsed time must remain below five seconds.
These are regression safety bounds, not production latency SLOs or new runtime
limits. Idle exits are measured in milliseconds and active exits around one second
on the local macOS ARM64 run. The existing CI smoke report retains all four
signal/active/status/timing/rebind records. This is a workspace launcher/service
lifecycle check, not crash durability, hostile-load capacity, Linux acceptance,
physical enforcement or default Rust removal. No compiler/runtime source changed.
Evidence: `/private/tmp/oxide-native-signal-*`.

All 252 script tests and 369 package checks pass. Fresh release passes exact
compiler/package reproduction, installed self-reproduction/host ABI and six
default compiled-host requests with zero failures. The owned compiled-host listener
is stopped. Format, JavaScript syntax and diff checks pass.
Final release audit passes; all owned verification processes have exited.
