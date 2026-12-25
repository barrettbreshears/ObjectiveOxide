# Models and tools (OOX-79)

[Shared sources and scope](README.md) · [AI protocols](../../stdlib/ai.oox)
· [Model use](../local-llms.md) · [Image executor](../onnx-image-backend.md)

The manifest harness `harnesses/compiler-bootstrap-vm-local-llm.ooxh`
constructs the API and registers handlers. It never sends a completion request.
The table distinguishes the Rust source interpreter from the Rust bytecode VM.
There is no corresponding model or tool dispatch in ScalarVm or the native C
emitter. `HarnessProfile` belongs to [configuration](configuration.md) and
`AsyncJob` to the jobs inventory.

| Protocol | Declared selectors | Dispatch and remaining boundary | Coverage | Next |
| --- | --- | --- | --- | --- |
| `ModelRegistry` | `available`, `require:` | Both engines implement `Model.available` and `Model.require`. Resolve names or direct dependencies, validate pins and cache by endpoint, model and digest. | `model_require_resolution_accepts_declared_names_and_direct_dependencies`, `model_digest_settings_and_ollama_tags_are_validated` | OOX-113, OOX-114 |
| `ModelRegistry` | `active`, `use:`, `dependency:` | Source supports `Model.active`, `Model.use`, `Model.dependency` and the separate `LocalModel.ollama` constructor. These lack corresponding VM call targets. | `examples/model-registry.oox` in core | OOX-113 |
| `TextModel` | `complete:`, `completeJob:` | Both engines send or enqueue a prompt for /api/generate. Parse the response or store a typed job result. | `bytecode_vm_runs_compiled_model_jobs_against_a_ready_registry`, `ollama_requests_retry_transient_responses_with_a_bounded_budget` | OOX-115 |
| `TextModel` | `stream:` | The source handler returns an OllamaStream response. Rust owns framing, completion and failure after partial output. No equivalent VM receiver branch. | `model_stream_records_refuse_malformed_ambiguous_and_failed_io` | OOX-116 |
| `VisionModel` | `complete:`, `complete:image:`, `completeJob:image:`, `stream:image:` | Plain completion shares the text receiver. The source dispatcher accepts an image for the other three calls. The type table omits synchronous complete:image: and VM message dispatch lacks all three image variants. | `ollama_payloads_preserve_wire_shape_and_image_prefix_policy`, `model_stream_terminal_policy_preserves_every_record_boundary` | OOX-126, OOX-116 |
| `EmbeddingGenerator` | `status:`, `embed:`, `embedJob:` | Both engines support `EmbeddingModel.require` and synchronous and queued /api/embeddings. Source supplies `EmbeddingModel.available` and `EmbeddingModel.status` as registry calls. | `ollama_embedding_response_preserves_numeric_values` | OOX-113, OOX-117 |
| `ImageGenerator` | `status:`, `generate:`, `enqueue:`, `generateJob:delegate:` | Source has `ImageModel.available`, `ImageModel.require`, `ImageModel.status` and `ImageModel.native`. Status is static. The native placeholder can return a missing-backend response. Rust supervises the ONNX process and image jobs. No VM ImageModel value. | `native_image_generation_reports_missing_backend`, `onnx_image_backend_readiness_reports_missing_model_directory` | OOX-113, OOX-127 |
| `ImageGenerationDelegate` | `imageJobStarted:`, `imageJobProgress:stage:`, `imageJobFinished:status:` | Rust admits a worker before notification and checks ownership or cancellation on reentry. A late callback error must preserve the committed job result. | `image_delegate_jobs_preserve_callback_cancellation`, `image_delegate_jobs_keep_committed_result_after_final_callback_failure` | OOX-127, OOX-123 |
| `ToolRegistry` | `register:handler:`, `available`, `named:` | Both engines store local function handlers by name through `Tool.register`, `Tool.available` and `Tool.named`. Exercise unknown names and invalid handlers. | `examples/tools.oox` in core | OOX-118 |
| `ToolRegistry` | `registerRemote:address:path:` | Both engines check the target against explicit outbound authority for `Tool.registerRemote`. | `remote_tools_require_an_explicit_outbound_allowlist` | OOX-119 |
| `ToolInvocation` | `name`, `invoke:` | Both engines return the name and dispatch locally or POST escaped JSON to the registered endpoint. Non-2xx responses fail. | `bytecode_vm_routes_allowlisted_remote_tools`, `remote_tools_register_allowlisted_handlers_and_escape_payloads` | OOX-118, OOX-119 |

## Startup and resource checks

- OOX-114 covers `hydrate_startup_models` in
  [runtime.rs](../../bootstrap/engine/src/runtime.rs). It resolves the
  `model.fetch_on_startup` selection and digest settings before hydration.
  The Ollama paths check the registry, pull when necessary, verify again
  and only cache successful results. Test partial failure and retry with
  fixtures. See `startup_model_names_can_select_specific_or_all_models`.
- The Rust HTTP adapter bounds ordinary POST bodies and responses to 8 MiB
  and uses a 15-second timeout. Ollama's retry helper defaults to two retries,
  caps at three and sleeps 25 ms between attempts. Qualify stream termination
  separately, including malformed records and the total deadline.
- The default image job timeout is 300 seconds. The host checks the 12 MiB
  encoded PNG ceiling and 1 MiB pixel buffer before publication. Preserve the
  executor, cancellation, cleanup and output validation tests under OOX-127.

## Platform evidence

One VM harness check and 24 Rust tests passed on macOS arm64 with local
fixtures. Linux, native provider execution, installed image generation and
live model services remain unverified.

```sh
./bin/oox harness harnesses/compiler-bootstrap-vm-local-llm.ooxh
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- model_require_resolution_ model_digest_settings_ ollama_payloads_ ollama_embedding_response_ model_stream_records_ native_image_generation_reports_missing_backend remote_tools_ bytecode_vm_routes_allowlisted_remote_tools image_delegate_jobs_ onnx_image_backend_readiness_reports_missing_model_directory startup_model_names_ bytecode_vm_runs_compiled_model_jobs_against_a_ready_registry ollama_requests_ model_stream_terminal_policy_preserves_
```
