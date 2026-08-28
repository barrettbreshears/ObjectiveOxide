# Architecture

Created by Barrett Breshears.

Objective Oxide is a standalone language. The root project surface is `.oox`
source, `.ooxh` harnesses, and language docs.

Target language-owned layers:

- Source syntax and grammar.
- AST and diagnostics.
- Name resolution.
- Type checking.
- Ownership and borrow checking.
- Objective Oxide intermediate representation.
- Runtime ABI.
- Standard library.
- Backend API framework.
- Native compilation path.

Verified today: the bootstrap engine under `bootstrap/` runs `.oox` programs,
and the source compiler entrypoint reports AST, type-check, IR, bytecode, and
package-symbol results. The self-hosted compiler, runtime ABI, and native
compilation path remain future work. Objective Oxide programs should not need
to understand or generate bootstrap code to be real programs.

## Backend Strategy

Planned backend path:

- First, execute `.oox` directly with a lean interpreter while semantics settle.
- Next, expose a minimal HTTP API runtime through Objective Oxide values.
- Then, lower checked programs into an Objective Oxide IR.
- Finally, compile that IR through Cranelift or LLVM for native services.
- Keep the HTTP host small, async, and measurable.

## Performance Strategy

- Prefer static dispatch when the receiver type is known.
- Make dynamic message dispatch explicit.
- Avoid hidden global garbage collection.
- Keep object layout and allocation behavior predictable.
- Use reference counting only where shared ownership is required.
- Build benchmark targets before optimizing heavily.
- Treat API cold start, request latency, allocation count, and binary size as
  first-class production metrics.

## Server Operations

Objective Oxide apps served through `Api.listen` get a built-in `GET /health`
fallback when the app has not declared its own route. The response is JSON:

```json
{"status":"ok","routes":3,"service":"objective-oxide"}
```

Each handled request also emits a single structured JSON log line with method,
path, status, and response byte count. This gives every backend app a minimum
operational signal before custom observability is added.

`GET /metrics` exposes a Prometheus-compatible plaintext snapshot of request
totals, status-class totals, response bytes, runtime uptime, and active jobs.
The endpoint intentionally uses no request path, client, account, or model
labels, so it does not create unbounded metric cardinality or expose request
data. Restrict it to monitoring infrastructure at the deployment boundary.

Malformed request lines return a controlled `400` JSON error. Oversized request
bodies return a controlled `413` JSON error.
