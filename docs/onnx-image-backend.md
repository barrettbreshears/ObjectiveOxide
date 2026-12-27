# ONNX Image Backend

Created by Barrett Breshears.

Objective Oxide image generation runs through an app-owned local executor. It
does not require a separate HTTP server for Stable Diffusion, SDXL, FLUX, or
similar models.

## Dependency Shape

Harnesses declare image models with `diffusion://onnx/...`:

```text
set model.image "diffusion://onnx/models/sdxl"
```

Objective Oxide code loads that model by name:

```objective-oxide
let model = ImageModel.require("image");
return [model generate: prompt];
```

Long-running image generation can also be queued:

```objective-oxide
let job = [model enqueue: prompt];
let id = [job id];
Job.status(id);
Job.progress(id);
Job.stage(id);
Job.json(id);
```

## Runtime Boundary

### Host PNG Output Validation

The Rust host independently decodes successful ONNX output using the
[image-rs PNG library](https://github.com/image-rs/image-png), including output
from replacement executors. After the existing regular-file and 12 MiB encoded
read checks, it requires a nonanimated 512x512 8-bit RGB/RGBA PNG. It enables
CRC and Adler-32 verification, refuses ancillary CRC failures, fully decodes
the frame, reads through IEND and rejects trailing bytes. This happens before
result encoding or queued-job success publication; zero executor exit and
finished progress cannot override invalid image bytes.

The decoder receives an 8 MiB library allocation budget and the explicit pixel
buffer is capped at 1 MiB. Text/ICC metadata decompression is skipped. These are
decoder budgets, not total-process memory enforcement or a filesystem deadline.
Existing file-open races and crash durability limits remain unchanged. Generic
uploaded/provider media paths are not covered by this ONNX-specific gate.

Host decoder regressions include a valid zlib stream split across IDAT chunks,
the same stream with a damaged Adler-32 trailer inside newly CRC-valid chunks,
a damaged IEND checksum, every partial IEND truncation and healthy recovery.
This distinguishes compressed-stream integrity from PNG chunk integrity; both
must hold. Run the focused decoder tests or the full host suite:

```sh
cargo test --locked --manifest-path bootstrap/engine/Cargo.toml onnx_png_decoder --lib
RUST_MIN_STACK=16777216 RUST_TEST_THREADS=2 cargo test --locked --release --manifest-path bootstrap/engine/Cargo.toml
```

### Required Executor Test Gate

The Linux/macOS workflow sets up Python 3.12, installs the test-only decoder
pin from `scripts/requirements-onnx-tests.txt`, and runs
`scripts/check_onnx_executor_tests.py`. This runner rejects failures, errors,
any skipped test and an empty suite. Plain unittest discovery still allows
dependency-free local checks, but a successful run with skipped PNG fixtures
does not satisfy the required gate. Run the complete gate in an environment
with the test requirements installed:

```sh
.venv/bin/python -m pip install -r scripts/requirements-onnx-tests.txt
.venv/bin/python -B scripts/check_onnx_executor_tests.py
.venv/bin/python -B -m unittest discover -s scripts -p test_onnx_executor_gate.py
```

The decoder pin matches the locally validated
[Pillow 12.3.0 release](https://pypi.org/project/pillow/12.3.0/).
This does not install model packages or fetch weights. The test pin is not a
runtime dependency lock or a signed supply-chain attestation. Workflow changes
are configured coverage, not evidence that a hosted runner has passed.

### Staged PNG Validation

The shipped Python executor validates the saved scratch image before atomic
replacement: encoded bytes must be nonempty and at most 12 MiB, and Pillow must
recognize a single 512x512 RGB/RGBA PNG with `get_format_mimetype()` equal to
`image/png`. APNG is refused even when Pillow reports one frame and
`is_animated == False`; frame count alone does not identify a static PNG.
Dimensions, detected format and frame count are checked before pixel decoding.
File-integrity verification is followed by reopening the
same bounded bytes and fully decoding pixels, so a CRC-valid but invalid
compressed payload cannot be published. See Pillow's
[verify and load documentation](https://pillow.readthedocs.io/en/stable/reference/Image.html).

Failure removes the scratch file, preserves an existing destination and does not
emit `finished` progress. The executor already requires Pillow through the ONNX
environment; no additional package is introduced. This validation applies to
the shipped Python publisher, not arbitrary replacement executors or all runtime
media inputs. It does not add filesystem race protection, fsync durability,
inference quality or model-stability acceptance. Independent host validation is
described above; validation of other media inputs remains separate.

Three real-Pillow regressions cover a valid one-frame APNG, preservation of
absent/existing destinations and scratch cleanup, and pipeline rejection without
`finished` progress. All 27 executor tests pass without skips on macOS and
offline Linux ARM64; all seven focused host PNG tests and 487 script regressions
also pass. Evidence: `/private/tmp/oxide-apng-publisher-{python,linux-python,host-png,scripts}.log`.
This aligns APNG publication refusal with the host, not every malformed-PNG
policy: the host's strict chunk/checksum/trailing-byte checks remain independent.

The changed shipped executor also passes fresh full release verification,
including model readiness, zero-warning security audit, 369 package checks,
exact compiler/package reproduction, 173-source benchmarks and installed-launcher
reproduction/host ABI. Its byte-identical installed copy passes all 27 tests.
An initially stale HTTP load report was refreshed with six passing compiled-host
requests (hydration skipped); final release audit passes. Logs:
`/private/tmp/oxide-apng-publisher-{release,installed-python,load,release-audit-final}.log`.
No fresh model inference or ONNX stability acceptance is implied.

The runtime resolves the dependency, validates the local model directory, and
launches the local ONNX executor at `scripts/oox_onnx_image.py`. The browser
only talks to the Objective Oxide app. No separate image server is required.

The current executor uses Optimum plus ONNX Runtime from a local Python
environment. By default it uses the project `.venv`. Set `OOX_ONNX_PYTHON` to
an absolute or project-relative Python executable when the ONNX dependencies
live in a dedicated environment. The executable must be a file; an invalid
override falls back to `.venv` and then `python3`.

For example, a dedicated local environment can be selected for every command:

```sh
OOX_ONNX_PYTHON=.venv-onnx/bin/python ./bin/oox doctor
```

A native executor can later replace this local worker boundary while preserving
the same `ImageModelProvider::Onnx` API.

Packages declaring a `diffusion://onnx/` model include
`scripts/oox_onnx_image.py` in the installed package bundle. Its bytes contribute
to the package fingerprint, so changing the executor invalidates old release
reports. Release audit also requires the installed command bytes to match the
executable running the audit (`active_host=true`), so auditing with a rebuilt
repository host rejects an older installation despite valid stored digests.
This compares executables, not unbuilt Rust source; an audit run solely with an
old installed executable cannot establish repository freshness.
Release audit requires the installed executor bytes to match the
current package; missing or changed files fail audit. Packages without declared
ONNX models do not acquire this dependency. Model weights, Python environments
and ONNX/Optimum dependencies are not bundled: deployed installations must
provision them separately, including an appropriate `OOX_ONNX_PYTHON` when
needed. Bundling the executor does not establish model stability or acceptance.

Queued image jobs consume line-delimited JSON progress snapshots from the
executor's stdout. Each snapshot has `progress` and `stage`, and the app
mirrors it into the durable job registry immediately. The progress file remains
as a compatibility fallback for an older executor. The SPA receives snapshots
through `GET /jobs/<id>/events`.
Queued ONNX image jobs drain stderr concurrently with stdout progress events,
retaining at most 16 KiB plus a truncation marker. Previously stderr was read
only after exit, so enough executor warnings could fill its pipe and stall
generation until the job timeout. Failure diagnostics now include the image
generation context and exit/signal status, with the same 4,096-character display
bound as readiness checks. Stderr read/completion errors fail the job rather
than silently accepting an incomplete capture. Existing cancellation and job
execution deadlines remain unchanged. Stdout progress lines are now limited to
4,096 bytes excluding LF; an oversized line is discarded through its delimiter,
not parsed as smaller suffix messages. Invalid UTF-8 and non-progress noise are
ignored while draining continues. At most 32 parsed updates are queued, and at
most 32 are applied per poll so continuous output cannot monopolize deadline or
cancellation checks. A full/disconnected queue drops advisory updates instead
of blocking the executor. Intermediate events are not guaranteed under a flood;
the existing progress-file fallback and terminal job state remain authoritative.
Reader failures fail the job. Progress-file fallback reads at most 4,097 bytes
and rejects files larger than 4,096 bytes before decoding or parsing. Invalid
UTF-8 also fails; missing files still mean no update, and existing defaults and
0-100 clamping remain. A file-read rejection attempts to stop/reap the direct
executor and remove its progress file before returning the error. This byte cap
is not a filesystem read deadline or protection against special-file blocking.
These bounds do not change synchronous generation,
isolate descendants or prove real-model generation acceptance.

Both progress channels use the host's structured JSON parser. Stdout updates
must be complete JSON objects with top-level integer `progress` and string
`stage`; malformed JSON, trailing text, nested-only fields and wrong field
types are ignored while draining continues. Escaped strings are decoded and
additional fields are allowed. Snapshot files reject malformed JSON, non-object
roots and wrong field types with a path-specific error. Missing snapshot fields
still default to zero/empty string for compatibility (`{}` remains valid).
Both channels clamp progress to 0-100. A finished update is advisory and never
overrides an unsuccessful executor exit.

After the direct executor exits, queued generation allows at most one second
for its stdout progress reader to reach EOF. An inherited pipe that remains
open, a disconnected completion channel or a reader error fails generation;
the host no longer performs an unbounded reader-thread join. The stderr reader
has its own one-second completion bound, so these waits are not a single shared
one-second budget. Error returns remove host-owned image/progress artifacts.
This bounds the host's wait, not descendant lifetime: a reader thread may remain
blocked until an inherited pipe closes. Process-tree containment remains open.

Both queued generation and the shared synchronous/readiness supervisor guard
the spawned direct child immediately. On ordinary early returns (including
progress persistence errors) or Rust panic unwinding, guard cleanup checks its
status and attempts to kill/reap a still-running executor. Already-reaped exit
status is preserved. The queued guard drops before its artifact guard, so child
cleanup precedes image/progress deletion. Explicit cancellation and timeout
diagnostics remain unchanged. Cleanup errors in the guard are best effort;
this does not cover host aborts, descendant containment or an OS-level kill/wait
failure guarantee.

The queued supervisor has a command-level integration fixture using the same
production progress, cleanup and terminal-job paths. Nine real subprocess cases
cover SIGABRT after published output and finished progress, malformed snapshots,
successful publication, zero exit without output, timeout after publication,
empty output, oversized output, FIFO progress snapshots and duplicate snapshot
fields.
Tests check direct-child disappearance, image/progress cleanup, result paths and
persisted complete/failed states. Fixture image bytes are not a real PNG or model
inference; this proves supervision behavior, not image validation or ONNX
stability. Command injection is private test infrastructure, not a configuration
override or a new public executor-selection API.

Both synchronous and queued generation read at most 12 MiB plus one byte from
the output before constructing a data URL. Empty or larger outputs fail, and
the artifact guard removes them instead of retaining a successful result. The
fixed ceiling matches the default media limit; it is not raised by a configured
`media.max_bytes` override. Base64 and result construction use additional bounded
memory. Before opening, the host requires `symlink_metadata` to identify a
regular file, rejecting directories, symlinks (including dangling links), FIFOs
and sockets. It checks the opened descriptor's type again before reading. A Unix
fixture covers those rejected paths, regular-file recovery and cleanup of a
symlink without deleting its target. This prevents opening a FIFO already
present at inspection time, not a replacement race between inspection and open.
It is not a file-read deadline, PNG validation, total process-memory limit or
confinement against hostile parent-directory changes or special-file races.

Progress snapshots likewise require a regular file before opening and recheck
the opened descriptor before the existing 4096-byte bounded read. Only a missing
path returns no progress; dangling links, other symlinks, directories, FIFOs and
sockets are errors, as are other metadata failures. A malformed path beneath a
regular file is not silently treated as absent. The queued supervisor fails the
job, kills and reaps its executor and removes generation artifacts on rejection.
Tests cover file types, regular-file recovery, symlink cleanup preserving its
target, and an actual FIFO-producing executor with persisted failed-job state.
This prevents opening a FIFO already present at inspection, not replacement
races, hostile ancestor changes or blocking reads on every filesystem. No
file-read deadline or real model-inference stability is established by it.

Progress snapshots and stdout updates reject duplicate decoded top-level fields,
including identical repeated values, escaped aliases and duplicate unknown
fields. They share the unique-object decoder used by persisted job records.
Invalid snapshots fail generation; invalid stdout lines remain advisory noise
and are ignored, allowing the next valid update to recover. Missing snapshot
fields retain legacy defaults and progress values still clamp to 0 through 100.
Nested metadata uses ordinary JSON decoding and is not recursively checked for
duplicates. Tests cover both channels and a queued executor publishing duplicate
snapshot fields, with cleanup, reaping and persisted failed-job state.

During unique-progress-field verification, ONNX-enabled doctor aborted once
while loading the model with SIGABRT and `recursive_mutex lock failed: Invalid
argument`; a separate retry passed. Both diagnostics are retained as
`/private/tmp/oxide-progress-unique-doctor.log` and
`/private/tmp/oxide-progress-unique-doctor-retry.log`. A passing readiness retry
does not resolve model-runtime stability or establish successful inference.

The host starts readiness, synchronous generation and queued generation Python
subprocesses with `-X faulthandler`. Python fatal-signal tracebacks flow through
the existing bounded stderr capture and error diagnostics; subprocess failures
remain failures. A real `os.abort()` fixture disables core dumps and verifies
SIGABRT status, traceback retention, bounded diagnostic size and recovery in a
subsequent subprocess. This is observability, not model stability, guaranteed
native C stack unwinding, complete trace retention or containment. See the
[Python fault-handler documentation](https://docs.python.org/3/library/faulthandler.html).

For intermittent readiness failures, run the separate diagnostic from the
repository root:

```sh
node scripts/onnx-readiness-repeat.mjs "$PWD/.venv/bin/python" "$PWD/scripts/oox_onnx_image.py" "$PWD/models/sdxl" 5
```

It performs 1 through 10 sequential `--check` attempts (default 5), each with
fault traces enabled, a 120-second direct-child timeout and 64 KiB capture limit.
Every result is retained, including status, signal, timeout/capture errors and
elapsed time. Format version 3 declares `stderrRetention: "utf8-head-tail"`.
Up to 16 KiB of UTF-8 text per attempt is retained: short output is preserved,
while long output keeps startup context and the end of observed stderr with a
middle-omission marker. Invalid UTF-8 is normalized before applying the byte
budget, so replacement characters cannot expand the report beyond that limit.
This preserves late fatal diagnostics within captured output, not a complete
trace or bytes beyond the subprocess capture limit. A later success never
erases an earlier failure; exit status is nonzero
if any attempt fails. Checked bounded reads and SHA-256 comparisons verify the
executor source before and after each attempt against its initial digest.
Source changes or refused reads stop later attempts and set `executorUnchanged`
to false, with the attempt, phase and bounded message in
`executorIntegrityFailure`. Executed subprocess outcomes remain intact;
`executedAttempts` and `unstartedAttempts` distinguish runs from refused starts.
A pre-execution refusal can leave `failedAttempts` at zero while overall
`success` is false. These observations do not close the check/execute race or
provide an immutable executable lease. The report records explicit paths,
but does not pin Python dependencies, model bytes or the inherited
environment. It is not descendant containment or proof of an absolute deadline
for escaped processes holding capture pipes. Diagnostic and inference/production
acceptance fields remain separate; passing checks do not establish inference
stability, image quality or production readiness.

## Expected Model Layout

```text
models/sdxl/
  model_index.json
  scheduler/scheduler_config.json
  text_encoder/config.json
  text_encoder/model.onnx
  text_encoder/model.onnx_data
  text_encoder_2/config.json
  text_encoder_2/model.onnx
  text_encoder_2/model.onnx_data
  tokenizer/special_tokens_map.json
  tokenizer/tokenizer_config.json
  tokenizer/vocab.json
  tokenizer/merges.txt
  tokenizer_2/special_tokens_map.json
  tokenizer_2/tokenizer_config.json
  tokenizer_2/vocab.json
  tokenizer_2/merges.txt
  unet/config.json
  unet/model.onnx
  unet/model.onnx_data
  vae_decoder/config.json
  vae_decoder/model.onnx
  vae_decoder/model.onnx_data
```

Install the default public SDXL Lightning ONNX bundle:

```sh
bash scripts/install-sdxl-onnx.sh
```

The executor should keep improving in these areas:

- Load tokenizer and scheduler metadata once per model.
- Keep ONNX sessions warm across requests.
- Reuse buffers across denoising steps.
- Keep executor-native progress events stable. Worker jobs persist executor
  loading, rendering, denoising, saving, and finished stages when the backend
  reports them.
- Support CPU first, then Apple Silicon acceleration if the ONNX Runtime build
  supports it.

## Current Behavior

When the model files and local Python packages are present, `/image` writes a
PNG file under `media/generated/` and returns JSON with both a served URL and a
data URL:

```json
{"dataUrl":"data:image/png;base64,...","path":"media/generated/image-123.png","url":"/media/generated/image-123.png","mime":"image/png"}
```

If the backend is not ready, the route returns JSON identifying the missing
piece. Objective Oxide should not fake images or silently call another server.
`./bin/oox doctor` and `./bin/oox release` also verify each configured ONNX
image dependency, its required model files, and pipeline loading through the
local executor. A release cannot pass while a declared image model is
unavailable.
Failed executor readiness checks include the subprocess exit status or signal,
even when stderr is empty, so a native abort is distinguishable from an ordinary
Python dependency/model-loading error. Diagnostic stderr is decoded lossily,
trimmed and limited to 4,096 Unicode characters with an explicit truncation
marker. Readiness probes now have a 120-second execution deadline; a stalled
executor process is killed and reaped. Stdout is discarded, while stderr is
continuously drained with at most 16 KiB retained plus a truncation marker,
preventing noisy checks from filling a pipe or growing retained output without
limit. After process exit, stderr completion has a separate one-second bound.
This manages the direct executor process, not a descendant process group or a
general sandbox. Successful checks tolerate dependency warnings on stderr.
Checks are not automatically retried and an executor crash still fails doctor
and release; this reporting change does not repair ONNX stability or certify
image-generation acceptance.

### Bounded Synchronous Generation

Synchronous image generation now uses the same bounded subprocess supervisor as
readiness, with a fixed 300-second execution deadline (readiness remains 120
seconds). Stdout is discarded; stderr is continuously drained with 16 KiB
retention and failure diagnostics capped at 4,096 characters. After exit, stderr
completion has a separate one-second bound. Deadline expiry stops and reaps the
direct executor; errors include generation context and process exit status or
signal, even without stderr. The existing artifact guard removes failed output.

Worker-job generation keeps its configured `jobs.image_timeout_ms` and progress
reader; this change does not replace that path. Neither supervisor contains
descendant processes or supplies a general sandbox, memory limit or inference
SLO. Readiness timeout diagnostics now identify `ONNX executor check` explicitly.
New host subprocess tests cover deadline cleanup, an actual SIGABRT with empty
stderr, and noisy stdout/stderr with a nonzero exit plus successful warning-only
execution. All sixteen focused ONNX host tests pass.

### CPU Session Policy

Readiness and generation share explicit ONNX Runtime session options: one
intra-op thread, one inter-op thread and sequential execution, with the CPU
provider unchanged. Each load receives fresh options, forwarded to every
diffusion component by the installed Optimum loader. This avoids default
CPU-sized thread pools per component; it does not cap total process threads,
memory or descendants, and is not a general sandbox.

Four dependency-free unit tests check forwarding, per-load isolation, actionable
missing dependencies and failures without retry. The Linux/macOS workflow runs
these without importing real model packages or downloading weights. Run them with:

```sh
.venv/bin/python -B -m unittest discover -s scripts -p test_oox_onnx_image.py
```

The local configured model now passes a direct loading check and package doctor
after the previously recorded `recursive_mutex` abort. Evidence:
`/private/tmp/oxide-onnx-session-check.{out,err}` and
`/private/tmp/oxide-onnx-session-doctor.log`. Dependency/export warnings remain
on stderr. This is a successful local reproduction with the new policy, not
proof of the abort's root cause, universal stability or successful inference.
The fresh full local release also passes without skipping readiness, including
zero-warning security audit, 369 harness checks, compiler/package reproduction,
173-source benchmarks and installed-launcher self-reproduction/host ABI.
Evidence: `/private/tmp/oxide-onnx-session-release.log`. No fresh inference or
compiled-host load was run, and hosted/production acceptance remains open.

### Generation Failure Handling

Progress snapshots are now written to a private same-directory temporary file,
closed and atomically replaced before the matching stdout event is emitted.
Readers see a complete old or new JSON object rather than an in-place partial
write. On write/replace failure, staging is removed, the previous snapshot stays
intact and the new event is not emitted. Calls without a snapshot path retain
stdout-only progress. Image and progress publication are separate operations,
not a transaction or fsync/crash-durability guarantee. Host exit-status checks
still determine generation success; a finished snapshot alone is insufficient.

Five new dependency-free tests cover publication/event ordering, replacement
failure, partial staging-write failure, stdout-only operation and concurrent
reads across 100 updates. All seventeen executor tests pass with project and
system Python and are picked up by the existing workflow test step. No real
model inference or host-job race integration is claimed by these writer tests.

The executor selects step-end callback compatibility from the pipeline's call
signature before invoking it. Explicit keyword callbacks and `**kwargs` wrappers
receive the callback; legacy signatures without either render without step
events. Rendering occurs once. A `TypeError` from inference, a callback or an
incompatible wrapper is a failure, not a request to rerun the image generation.
An uninspectable signature also fails rather than guessing or retrying.
Saving must succeed before the `finished` progress event is emitted.

Images are saved to a private temporary file beside the destination, retaining
the output extension for format selection. Only a successful save is published
with `os.replace`; an existing destination stays unchanged during encoding and
on save/replace failure. The staging file is removed on ordinary failure, and
completion is emitted only after publication. This is same-filesystem atomic
visibility, not fsync/crash durability, trusted-parent confinement or process
cancellation containment. Abrupt termination can leave an unreferenced staging
file. Image and progress snapshots are separate atomic publications, not a
single transaction.
Four publication tests cover successful replacement, partial save failure,
replacement failure and a failed first save. All twelve executor tests run in
the existing dependency-free workflow step.

A fresh local inference exercises publication: a decoded, nonblank 512x512 RGB
PNG (248,866 bytes) is present and no staging files remain. However, after the
`finished` event the subprocess aborts with SIGABRT and
`recursive_mutex lock failed: Invalid argument`. This is not a successful
end-to-end generation; single-thread session settings have not eliminated the
intermittent backend failure. Evidence:
`/private/tmp/oxide-onnx-publication/inference.{out,err}` and `image.png`.
Standalone doctor passes separately. The host's generation path checks the
process status before reading/returning image results, so a completion progress
event alone is not success. That direct executor run leaves a complete image
after failure; atomic publication alone does not provide failed-job cleanup.

Both host generation paths now own an artifact cleanup guard. Output is retained
only after successful process exit, image read and result construction. Queued
generation additionally keeps the guard alive until the terminal result is saved
for the same running job generation. Cancellation, replacement, missing/corrupt
records, lock failure or save failure refuse retention rather than leaving an
uncommitted image. A real-subprocess fixture exercises successful commit and
canceled, replaced, missing and corrupt records between generation and commit;
it does not inject lock/save failures or exercise HTTP cancellation. Errors,
cancellation and timeout returns remove the owned output; job progress snapshots
are removed on all exits. Deletion is best effort, not a guarantee when filesystem
permissions or failures prevent it. Abrupt host termination and Python staging
files are not handled by this guard. The media parent remains a trusted path;
this is not symlink/race confinement or descendant-process containment.

The 12 MiB output-file ceiling is not a guarantee that queued results can be
stored: their base64 data URL and job metadata must also fit the 8 MiB job JSON
composition limit. If terminal result publication fails, the host attempts a
failed terminal record with a diagnostic capped at 4096 characters, while still
refusing image retention. The existing admission locks cover both attempts, so
the fallback cannot overwrite a concurrent cancellation or replacement. A test
uses a 7 MiB image payload to trigger the actual JSON encoding rejection and
checks persisted failure, artifact removal and recovery with a new generation.
If the fallback write also fails, the job may remain running; this does not
guarantee recovery from an unwritable store or host termination. The shared
terminal publisher applies this behavior to text and embedding workers as well.

Persisted job records are parsed as complete JSON objects, not searched for
field substrings. `name` and `status` are required top-level strings. Optional
string fields and integer progress/timestamp fields retain legacy defaults when
absent, but reject wrong types when present. Nested fields cannot supply job
ownership/status, and escaped strings survive load/save round trips. Malformed
JSON and trailing data are rejected. All top-level fields must be unique,
including unknown fields and escaped spellings of the same key. A Serde map
visitor rejects duplicates rather than silently selecting the last value;
nested objects still use ordinary JSON value parsing. When present, `id` must
be an unsigned 64-bit integer matching the
requested job filename/ID; mismatches and wrong types reject the record before
worker completion or cancellation can mutate it. Legacy records without `id`
remain readable. This detects misplaced records, not forgery or authenticity;
generation/path trust is unchanged.

Job-file reads consume at most 8 MiB plus one byte and reject larger records,
matching the writer's JSON byte ceiling. Invalid UTF-8 is rejected before JSON
parsing. The reader requires a regular file at path inspection and checks the
opened descriptor again; symlinks (including dangling links), directories and
existing FIFOs are rejected. Only a genuinely absent path returns no record.
This bounds input bytes, not parser allocations or total process memory. It
does not impose a read deadline or prevent replacement races between inspection
and open, hostile ancestor changes or blocking on remote regular-file storage.

Job saves use same-directory staging names with a random 128-bit suffix and
exclusive creation. Existing staging files or symlinks are refused without
overwriting or deleting them. An ownership guard closes the file and removes
owned staging data on write/rename errors or Rust unwinding; successful rename
disarms cleanup. Tests cover existing-file and symlink refusal, actual rename
failure and recovery. Deletion is best effort, with no fsync/crash-durability or
hostile ancestor/replacement guarantee; abrupt host termination can leave staging
files behind.

Generated output names now append a 128-bit random suffix to the timestamp so
concurrent calls do not rely on millisecond uniqueness. This does not reserve
the destination against hostile writers. Focused host tests cover failure versus
success retention, SIGABRT after a finished event, and 128 distinct output paths
without publishing placeholder files. The abort regression is simulated, not
a fresh end-to-end crash through the host API.

The executor test suite now includes modern callback/state preservation, legacy
signature compatibility and an internal inference error that propagates after
one call without a finished event, plus save-failure reporting. These run in the same dependency-free
Linux/macOS workflow step as the session-policy tests.

One fresh offline local SDXL inference passes with the new policy and produces
a decoded, nonuniform 512x512 RGB PNG (245,690 bytes). All four denoising events
are present, progress is monotonic and saving precedes completion. Evidence:
`/private/tmp/oxide-onnx-inference.{out,err,png}` and
`/private/tmp/oxide-onnx-inference-progress.json`. The subprocess exits zero within
its five-minute deadline; dependency/export warnings remain. This proves one
local generation, not image quality, repeated/concurrent stability, performance
SLOs, cancellation, hosted execution or production model acceptance.

### Sample Routes

The sample app also exposes:

```text
GET /image-status
POST /image-job
GET /jobs
GET /jobs/<id>
GET /jobs/<id>/events
```

`GET /image-status` calls `ImageModel.status("image")` and reports whether the
configured ONNX model directory and required model files are present. `POST
/image-job` enqueues image generation and returns the job JSON immediately.
`GET /jobs` lists registry entries newest first. `GET /jobs/<id>` returns the
persisted progress state for polling. `GET /jobs/<id>/events` streams
newline-delimited JSON progress snapshots for SPAs and peer servers.
Generated image files are served through the built-in confined `/media/...`
route.
