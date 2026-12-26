# Server operation inventory (OOX-74)

[Shared evidence](README.md) · [Native HTTP application](../native-http-application.md)
· [TCP grants](../native-tcp-provider.md)

The ABI assigns phase 3 to `server-runtime` and names `harnesses/core.ooxh`.
Rust still launches the default service, accepts connections, applies
operational policy and serves source or compiled handlers. Its VM records
routes and ports. Importing [http-api.oox](../../runtime/http-api.oox) binds
the public factory to `httpApiNew`. The language server then owns routing,
framing and the request loop over generated C socket operations.

| Protocol | Declared selectors | Implementation, limits and evidence | Next |
| --- | --- | --- | --- |
| `Router` | `get:`, `post:` | `Api.new` selects the host or declared factory. Actual registrations take a handler via `get:use:`, `post:use:`, `put:use:`, `patch:use:`, `delete:use:`. The declared provider validates a borrowed Request and Response result. The shorthand protocol omits the handler. See `public_api_factory_binding_uses_declared_provider_and_rejects_missing_signatures`. | OOX-97 |
| `Router` | `listen:` | Rust stores the port. Native checks 0–65535. Zero selects the granted port, positive must match it. See `bytecode_vm_records_api_routes_and_listener_ports`, `runtime-http-api.ooxh`. | OOX-95 |
| `RequestReadable` | `method`, `path`, `body` | Rust request values and language Request expose text. Preserve UTF-8 and body byte accounting. Test `runtime-http-public-request.ooxh`. | OOX-96 |
| `RequestReadable` | `header:`, `cookie:`, `query:`, `form:` | Compare Rust lookup with the language header, cookie and URL decoders. Typed dispatch adds `param:` for route captures. Use `runtime-http-request-form.ooxh`, `runtime-http-header-fields.ooxh` and `route_parameters_require_valid_bounded_segments`. | OOX-96, OOX-97 |
| `ResponseFactory` | `text:`, `html:`, `json:` | `Response.text`, `Response.html`, `Response.json` select content type in source and VM. Imported Response maps them to language factory functions. Use `runtime-http-public-response.ooxh`. | OOX-96 |
| `ResponseFactory` | `status:body:`, `redirect:` | Compare `Response.status` (100–599) and `Response.redirect` header validation with `runtime-http-returned-response.ooxh`. Test body suppression and framing separately. | OOX-96 |
| `ResponseFactory` | `withCookie:value:` | Typed instance message returns a response. The language class also exposes `withHeader:value:` and snapshots. Check immutability and forbidden header bytes in `runtime-http-public-response.ooxh`. | OOX-96 |
| `ResponseFactory` | `file:` | `Response.file` takes both path and content type. Host media reads and native granted snapshots differ. See [file response limits](media.md) and `runtime-http-file-response.ooxh`. | OOX-128 |
| `OutboundHttp` | `post:path:body:` | `Http.post` is a Rust interpreter operation. Check the explicit address allowlist, request limit, 8 MiB outbound bound and 15 s timeout. No corresponding static VM or C target. Use `outbound_http_requires_a_valid_explicit_allowlist`. | OOX-101 |
| `StreamReader` | `read`, `close` | Protocol only. Qualify EOF, peer failure and cancellation independently of the byte reader in `runtime-http-transport.ooxh`. | OOX-98 |
| `StreamWriter` | `write:`, `flush`, `close` | No general writer dispatch. Rust provider-specific streams retain completion rules. Test partial writes with `model_stream_chunk_encoder_finishes_only_explicit_success`. | OOX-98 |
| `StreamDelegate` | `streamOpened:`, `streamChunk:bytes:`, `streamClosed:` | Declarations alone provide no callback delivery. Add ordering and failed-close cases alongside `model_stream_terminal_policy_preserves_every_record_boundary`. | OOX-98 |

## Native adapter and service policy

| Operation | Owner and constraint | Evidence and qualification |
| --- | --- | --- |
| Start, bind and stop | Generated C requires one explicit IPv4 listener with a 1–60,000 ms deadline. Backlog 16, one live connection. The [language loop](../../runtime/http-server.oox) checks parser and response profiles before accepting. | OOX-95, `native-tcp-smoke.mjs` and `runtime-http-server.ooxh`. Check restart and graceful shutdown on both targets. |
| `Tcp.port`, `Tcp.accept` | Actual bound port, generation handle or zero on timeout. Positive request and consecutive-idle limits stop the language loop. | OOX-95, `compiler_tcp_static_calls_are_checked_and_declare_server_capability`. Test stale handles at runtime. |
| `Tcp.readByte` | Octet or -1 EOF, -2 deadline, -3 peer fault, -4 byte budget. One absolute deadline per connection. | OOX-99, `runtime-http-transport.ooxh`. Check partial requests and idle peers. |
| `Tcp.write`, `Tcp.writeBytes`, `Tcp.close` | Text or binary write, then close the checked handle. A failed write may have sent a prefix. Per-direction grants can lower the 16 MiB limit. | OOX-99, `native-tcp-smoke.mjs`. Do not retry a whole partial response. |
| Parse and frame | Rust defaults to 16 MiB requests and 64 KiB headers. Language API defaults to 1 MiB bodies, 32 headers, 8,192 head and 2,048 line characters. | OOX-96, `runtime-http-request-framing.ooxh` and `runtime-http-response-framing.ooxh`. Compare malformed lengths, truncation and non-ASCII splits. |
| Route and recover | Language defaults to 64 routes, 2,048 target characters and 16,384 route bytes. HEAD, OPTIONS, 405 and fallback 500 require distinct checks. Explicit handler failure discards partial output. | OOX-97, `runtime-http-router-properties.ooxh` and `runtime-http-handler-recovery.ooxh`. Fatal resource errors remain separate. |
| Deadlines and rate | Rust defaults to 15 s reads, 60 s writes and 120 requests per 60 s for up to 10,000 buckets. The native connection loop has no equivalent bucket policy. | OOX-99, `server_timeouts_use_configured_positive_values`, `request_rate_limits_are_windowed_and_memory_bounded`. |
| Log and count | Rust owns structured request records and service metrics. HttpServerResult tracks exchanges and handler failures per run. | OOX-100, `request_logs_are_structured_json`, `metrics_response_reports_low_cardinality_server_counters`. Qualify redaction and export. |

## Platform evidence

At `9fa6f45` on macOS arm64, 43 harness checks, 25 focused Rust tests and ten
Node tests passed. The Linux
listener, load, lifecycle and ordinary Rust-free service remain open.

```sh
./bin/oox harness harnesses/runtime-conformance-http-api.ooxh harnesses/runtime-http-*.ooxh
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- compiler_tcp_static_calls public_http_api_contract public_api_factory_binding bytecode_vm_records_api_routes bytecode_vm_passes_request_values language_http_request_framing_ language_http_response_ language_http_framing_enforces language_http_host_limits http_response_framing_requires route_parameters_require_valid public_internal_error_response_ route_runtime_errors_include model_stream_chunk_encoder_ model_stream_records_ model_stream_terminal_policy
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- metrics_response_reports request_logs_are_structured request_rate_limits_are_windowed server_timeouts_use outbound_http_requires
node --test scripts/native-http-*.test.mjs
```
