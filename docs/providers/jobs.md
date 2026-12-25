# Durable jobs and notifications (OOX-80)

[Shared sources and scope](README.md) · [Job protocols](../../stdlib/jobs.oox)
· [AsyncJob](../../stdlib/ai.oox) · [Storage and policy details](../async-jobs.md)

The ABI names `harnesses/core.ooxh`. Its manual, image and durable job
examples cover individual flows. The source and bytecode implementations in
[runtime.rs](../../bootstrap/engine/src/runtime.rs) still own the registry,
locks, worker threads and callback delivery. ScalarVm and native C lack a
Job provider. Two selection policies already run as Objective Oxide.

| Protocol | Declared selectors | Operation and boundary | Regression or missing case | Next |
| --- | --- | --- | --- | --- |
| `JobQueue` | `submit:` | Both dispatchers expose `Job.start` for a manual pending `Job<String>`. The declared submit message has no dispatch. Worker jobs enter through [model operations](models.md). | `job_start_serializes_simultaneous_runtime_publication`, `job_worker_admission_refuses_exhausted_ids_before_publication` | OOX-121 |
| `ScheduledJob` | `schedule:at:`, `every:interval:` | Protocol declarations only. No timed scheduler or recurring dispatch found. Establish the supported contract before adding behavior. | No executable schedule fixture | OOX-121 |
| `JobQueue` | `status:`, `result:`, `progress:`, `stage:`, `json:` | `Job.status`, `Job.result`, `Job.progress`, `Job.stage`, `Job.json` read by numeric ID. Return strings except for numeric progress. Check missing, corrupt and replaced records. | `persisted_jobs_reload_across_runtime_instances`, `job_registry_byte_budget_counts_raw_utf8_and_recovers` | OOX-120, OOX-124 |
| `JobQueue` | `list`, `listStatus:` | `Job.list` and `Job.listStatus` use [job-list.oox](../../runtime/job-list.oox) for filtering, descending update and ID order and stable ties. Rust loads and serializes the snapshot. Defaults are 50 results, maximum 200. | `job_list_policy_language_compiler_native_full_registry` | OOX-124 |
| `JobQueue` | `summary` | `Job.summary` uses [job-summary.oox](../../runtime/job-summary.oox) for the total and five status counts. Rust supplies only status labels. | `job_summary_policy_preserves_counts_limits_privacy_and_recovery` | OOX-124 |
| `JobQueue` | `cancel:`, `await:` | `Job.cancel` cancels pending or running jobs. `Job.await` polls every 25 ms and returns the current status at termination or after 30 seconds. Test generation changes and late writes. | `bytecode_job_cancel_rechecks_generation_after_refresh_and_recovers`, `canceled_jobs_are_not_overwritten_by_worker_completion` | OOX-122 |
| `DurableJob` | `id`, `name`, `status`, `progress`, `stage`, `result` | Receiver access reads a Job value. Keep this distinct from an ID lookup that refreshes worker state. | `runtime-conformance-durable-jobs.ooxh` | OOX-120 |
| `AsyncJob` | `id`, `name`, `status`, `result` | Both dispatchers use the same Job value for this subset. | `runtime-conformance-jobs.ooxh` | OOX-120 |
| `DurableJob` | `onComplete:`, `finish:` | Register a named matching `Job<T>` to `Unit` callback. Preserve current ownership and terminal status when finishing a job. | `job_manual_finish_has_one_winner_for_simultaneous_handles` | OOX-123 |
| `AsyncJob` | `onComplete:`, `finish:` | Same messages. Check callback identity, delivery after persistence and reentry without holding store locks. | `job_manual_finish_uses_current_callback_and_releases_locks_before_invocation` | OOX-123 |
| `JobProgressDelegate` | `jobStarted:`, `jobProgress:current:total:`, `jobFinished:result:`, `jobFailed:error:` | No generic host notification sites found. Image and peer delegates use separate selectors. | Missing generic delegate dispatch coverage | OOX-123 |

## Service lifecycle

- **Admission and recovery** (OOX-120, OOX-121). Registry scans allow
  4,096 entries and 8 MiB of state. List and summary policy inputs cap at
  208,895 and 36,863 bytes respectively. Worker capacity defaults to four,
  lock waits to five seconds and image execution to 300 seconds. Source
  serve can mark interrupted running jobs failed. Preserve the separation
  from ad hoc run. See `job_recovery_waits_for_admission_before_reading_state`.
- **Events** (OOX-123). The Rust HTTP stream at `GET /jobs/<id>/events`
  emits newline-delimited snapshots until terminal state or timeout. Defaults
  are a 30-second window and five-second heartbeat. Keep generation checks in
  `job_event_stream_refuses_replacement_progress_and_results`.
- **Retention** (OOX-124). Source service cleanup defaults to 24 hours for
  terminal records and one hour for progress. Check the compiled service
  separately. See `cleanup_removes_old_terminal_jobs` and
  `cleanup_removes_progress_for_terminal_or_missing_jobs`.

## Platform evidence

On macOS arm64, seven harness checks and 35 Rust tests passed, including
the native full-registry list policy. Linux and a Rust-free store, worker
lifecycle and server event stream remain unverified.

```sh
./bin/oox harness harnesses/runtime-conformance-jobs.ooxh harnesses/runtime-conformance-durable-jobs.ooxh harnesses/runtime-job-list.ooxh harnesses/runtime-job-summary.ooxh harnesses/compiler-bootstrap-job-summary-arity.ooxh
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- job_start_ job_worker_admission_ bytecode_job_cancel_ job_events_compact_ job_callback_registration_ job_registry_ persisted_jobs_reload_ job_summary_policy_preserves_ canceled_jobs_are_not_overwritten_ canceled_pending_jobs_ job_list_policy_ bytecode_job_refresh_
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- job_recovery_waits_for_admission_ job_manual_finish_ job_event_stream_ job_process_lock_ cleanup_removes_ job_admission_file_lock_serializes_
```
