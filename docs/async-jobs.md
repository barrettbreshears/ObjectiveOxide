# Async Jobs

Created by Barrett Breshears.

Objective Oxide supports job notification protocols, typed job values, and a
runtime job registry with persisted state for lookup after a runtime restart.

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
`jobs.recover_on_startup` marks interrupted running jobs as failed when the app
starts. ONNX image generation jobs can mirror executor progress into the
registry, which then feeds the event stream. Startup cleanup removes old
terminal job files and stale progress files using `jobs.retention_ms` and
`jobs.progress_retention_ms`. `jobs.image_timeout_ms` bounds one image worker;
on expiry the worker is stopped and the job records a failed terminal result.
