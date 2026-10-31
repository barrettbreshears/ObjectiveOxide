# Async Jobs

Created by Barrett Breshears.

Objective Oxide supports job notification protocols, typed job values, and a
runtime job registry with persisted state for lookup after a runtime restart.

## List Selection Policy Ownership

`runtime/job-list.oox` owns job-list status filtering, newest-first ordering,
stable tie handling and limit selection. The provider passes only canonical
decimal IDs, signed timestamps and status labels, bounded to 4,096 records and
208,895 UTF-8 bytes. Names, results, callbacks and other payload fields remain
outside the selection policy. Returned indices are checked against the same
loaded snapshot before existing public-record serialization. There is no Rust
sorting/filtering/limit fallback.

Ordering preserves descending signed-64-bit `updatedAt`, then descending full
unsigned-64-bit ID, with original order retained for exact ties. Validated,
padded decimal keys avoid converting IDs into signed language numbers or
subtracting extreme timestamps. A stable sequential merge sorts bounded runs;
it does not assume constant-time random access from native `TokenCursor`.
Limits preserve `max(1, min(requested, maximum))`; values above the registry
ceiling can be capped to that ceiling without changing which rows are returned.

`Job.list()` and `Job.listStatus(status)` now have language-compiler emission and
bytecode-VM dispatch using this policy, with existing settings, type checks and
diagnostics. The compiled server also supports the existing automatic GET
`/jobs` route through the source server's shared HTTP adapter. Explicit exact
and parameter routes retain precedence, even when their failure text resembles
a missing-route diagnostic. Unknown HTTP filters remain 400, malformed stores
remain redacted 503 responses, and repair restores successful listing.

Native policy conformance covers both maximum-size stable-tie and shuffled
full-width-ID inputs under the unchanged default 50-million instruction limit,
with ASan/UBSan. The first indexed prototype exceeded that limit; a diagnostic
run measured 208,823,978 ticks and was not accepted. Sequential merging passes
without runtime, arena or profile enlargement. These tests do not implement a
native `Job.list` store provider: the host still loads records, parses HTTP
queries, evaluates the embedded policy using Rust, and serializes selected jobs.

## Summary Policy Ownership

`Job.summary()` uses `runtime/job-summary.oox` for status counting and its exact
six-field JSON response. Source execution, bytecode execution and the automatic
job-summary HTTP handler share this policy. The Rust bootstrap bridge retains
bounded registry enumeration, persisted-record decoding and the existing error
handling; it passes only validated status labels, never job IDs, names, results,
callbacks or other private record contents. The bridge caches a typechecked
immutable policy AST and creates fresh evaluation state per request. This
bootstrap embedding currently requires rebuilding the local host when the policy
source changes; it is not a native job-store provider or Rust removal.

The standalone `jobSummaryFromStates` function accepts a `TokenCursor` status
inventory containing `pending`, `running`, `complete`, `failed` and `canceled`.
It admits at most 4,096 records and 36,863 UTF-8 bytes, matching the existing
registry entry ceiling. Invalid labels and excess input fail with fixed messages
without echoing record contents. Each successful call starts from zero and
preserves the previous response field order and bytes. The integer-only output
is assembled from fixed field names and validated counters; no input text is
inserted into the response.

Focused tests compare independent expected counts at seven sizes through the
maximum, verify refusal/privacy and recovery, and execute the same policy via
the language compiler, bytecode VM and ASan/UBSan native C. The actual compiled
application's operational routes and storage-failure/recovery integration test
also exercise the rebuilt host bridge. Native conformance of this pure policy
does not imply native persisted jobs, workers, model execution or scheduling.

## Protocol Shape

```objective-oxide
protocol AsyncJob {
    msg id;
    msg name;
    msg status;
    msg result;
    msg onComplete handler: Function;
    msg finish result: String;
}
```

Protocols are parsed as first-class language items. The current interpreter uses
the built-in `Job<T>` value for execution.

## Runtime API

```objective-oxide
fn notify(job: Job<String>) {
    println([job name]);
    println([job status]);
    println([job result]);
}

fn main() {
    let job = Job.start("image-generation");
    let id = [job id];

    [job onComplete: notify];
    [job finish: "done"];
    println(Job.status(id));
    println(Job.progress(id));
    println(Job.stage(id));
    println(Job.result(id));
}
```

`onComplete:` registers a callback function. `finish:` marks the job complete,
stores the result, and calls the callback with the finished job.
`Job.status(id)` and `Job.result(id)` read the persisted job registry.
`Job.progress(id)` returns a numeric progress value. `Job.stage(id)` returns a
short stage string such as `queued`, `generating`, `finished`, or `interrupted`.
`Job.json(id)` returns the persisted job state as JSON for app routes and peer
servers.
`Job.list()` returns the registry as a JSON array. `Job.summary()` returns
counts by status. `Job.listStatus("running")` filters by status.
`Job.cancel(id)` marks a pending or running registry job as canceled. Image
workers observe that state, stop their local executor, and preserve the
canceled terminal result.
`[imageModel enqueue: prompt]` writes a pending image generation job, returns
immediately, and lets a worker update the persisted state.
`[model completeJob: prompt]` writes a pending text completion job.
`[embeddingModel embedJob: text]` writes a pending embedding job.

Compiled bytecode uses the same persisted worker-job contract for model jobs:
the call returns after admission, the model request runs in the background, and
`Job.status`, `Job.result`, `Job.progress`, `Job.stage`, `Job.json`, and
`Job.await` refresh durable worker state. Canceling a queued bytecode model job
prevents provider execution.

Current compiler enforcement:

- `Job<T>` must declare one result type argument.
- `Job.start(name)` creates a `Job<String>` today.
- `[job result]` returns the declared result type.
- `[job finish: value]` requires a value assignable to the declared result type.
- `[job onComplete: handler]` requires a named function that accepts the same
  `Job<T>` and returns `Unit`.
- `Job.status(id)`, `Job.stage(id)`, `Job.result(id)`, `Job.cancel(id)`, and
  `Job.await(id)` require numeric job ids and return strings.
- `Job.progress(id)` requires a numeric job id and returns a number.
- `Job.json(id)` requires a numeric job id and returns a JSON string.
- `Job.list()`, `Job.summary()`, and `Job.listStatus(status)` return JSON
  strings.

See `examples/typed-jobs.oox` for the compiler-checked form and
`examples/durable-jobs.oox` for registry lookup. See
`examples/image-worker-job.oox` for off-request image generation jobs and
`examples/model-jobs.oox` for text and embedding job shapes.

## App Status Route

Served apps get a built-in job status route:

```text
GET /jobs
GET /jobs/summary
GET /jobs?status=running
GET /jobs?status=failed&limit=25
GET /jobs/<id>
GET /jobs/<id>/events
```

Job responses include `id`, `name`, `status`, `progress`, `stage`, `result`,
`createdAt`, and `updatedAt`. The summary route returns total counts by status.
The list route returns most-recently-updated arrays, can filter by status, and
is bounded by `jobs.list_limit` and `jobs.list_max_limit`.
This gives SPAs and cooperating servers stable inspection endpoints without
custom route code. The event route streams newline-delimited JSON snapshots
until the job reaches a terminal state or the request window closes. Long open
streams repeat the current complete job snapshot as a heartbeat. `jobs.stream_timeout_ms` and
`jobs.stream_heartbeat_ms` tune those windows per package profile.

## Direction

The registry is persisted under `build/runtime/jobs` today. Image generation
can run off the request path. `jobs.max_active` limits active worker jobs, and
admission uses a bounded file lock plus an in-process lock, so app processes
sharing the registry cannot oversubscribe that limit before pending jobs are
persisted. A contended lock fails after five seconds instead of waiting without
bound.
For source `serve`, `jobs.recover_on_startup` marks interrupted running jobs as
failed before the application starts. ONNX image generation jobs can mirror
executor progress into the registry, which then feeds the event stream.
Source-service startup cleanup removes old
terminal job files and stale progress files using `jobs.retention_ms` and
`jobs.progress_retention_ms`. `jobs.image_timeout_ms` bounds one image worker;
on expiry the worker is stopped and the job records a failed terminal result.

## Source Command Isolation

Ad hoc `oox run file.oox` does not implicitly recover interrupted jobs or clean
job/progress records. This also applies when its explicit `--harness` contains
`jobs.recover_on_startup=true` or retention settings. Use source `oox serve`
(with a package main or explicit script) for the existing source-service startup
maintenance. Compiled-service startup is unchanged; this fix does not add
maintenance to that path.

This is a lifecycle boundary, not a read-free runtime or an execution sandbox.
Runtime construction may still inspect registry metadata, and programs can
perform explicit job operations such as `Job.start`. Explicit model-startup
settings and program I/O are unchanged. Recovery and retention semantics within
source serving, registry ownership/concurrency, and backup/restore guarantees
are separate concerns.
