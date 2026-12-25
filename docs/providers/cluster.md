# Discovery, routing and peer notifications (OOX-82)

[Shared sources and scope](README.md) · [Cluster protocols](../../stdlib/cluster.oox)
· [Service contract](../cluster-runtime.md)

The Rust source interpreter in [runtime.rs](../../bootstrap/engine/src/runtime.rs)
owns the registry, peer values, outbound HTTP, routing and callbacks. The
[compiler](../../compiler/ooxc.oox) emits calls for advertise, discover and
peers. The Rust bytecode VM has no corresponding Service dispatch or Peer value.
ScalarVm and generated C also lack a cluster provider.

| Protocol | Declared selectors | Host behavior and boundary | Coverage or gap | Next |
| --- | --- | --- | --- | --- |
| `ServiceDiscovery` | `advertise:address:`, `discover:` | `Service.advertise` validates identity, preserves creation time on update and persists before caching. `Service.discover` looks up the stored name or fails. Recheck health when changing an existing address because the current cache keeps the old sample. | `service_advertise_rejects_invalid_peer_identity`, `peer_registry_persists_across_runtime_instances` | OOX-129 |
| `ServiceDiscovery` | `peers`, `registry` | `Service.peers` returns sorted comma-separated names. `Service.registry` returns JSON including timestamps and cached health. Keep the admin check for GET /peers. | `peer_registry_response_reports_timestamped_peers`, `peer_state_json_round_trips_controls_unicode_and_registry_output` | OOX-129 |
| `ServerPeer` | `name`, `address` | Read the identity on the receiver. Neither getter refreshes the registry. | `examples/cluster-runtime.oox` in core | OOX-129 |
| `ServiceDiscovery` | `check:` | `Service.check` resolves a name before refreshing health. GET /peers/health requires admin authority and refreshes the full registry. Refuse unavailable state with a redacted 503. | `peer_health_response_refreshes_cached_health` | OOX-130 |
| `ServerPeer` | `health` | GET /health succeeds only for 200. Persist status, error and timestamp. If publication fails, stop routing on the previous healthy sample. | `peer_health_freshness_has_exact_time_boundaries` | OOX-130 |
| `ServiceDiscovery` | `route:` | `Service.route` selects by latest sample for first, latest fresh healthy sample for first-healthy, or stable name/address order among fresh healthy peers for round-robin. Reject unknown policies and empty candidate sets. | `route_peer_round_robins_only_healthy_peers`, `route_peer_refuses_future_health_timestamps` | OOX-130 |
| `ServerPeer` | `send:body:retries:` | The type table and source dispatcher instead match `send:path:body:retries:` with three argument types. The public form fails before transport. Reconcile the labels and cover retry exhaustion. | Reproduction below | OOX-130 |
| `ServerPeer` | `routeJob:body:retries:delegate:` | Notify the delegate, POST the body to /jobs and return the transport result. The job name is passed to notifications. | `examples/cluster-runtime.oox` exercises failure on loopback | OOX-131 |
| `DistributedJobDelegate` | `peerAccepted:job:`, `peerCompleted:job:result:`, `peerFailed:job:error:` | Accepted fires **before** the POST. A success result triggers completed, otherwise failed. Test successful delivery and delegate errors separately. | Core checks accepted then failed. Remote execution and completion remain open. | OOX-131 |
| `ServerPeerDelegate` | `peerDiscovered:`, `peerRequestStarted:`, `peerRequestFinished:status:` | [HTTP declarations](../../stdlib/http.oox) are called manually in the delegate example. No automatic dispatch found in the peer transport. | `examples/delegates.oox` verifies manual calls only | OOX-130 |

## Limits to preserve and qualify

- Service names allow 1–128 ASCII letters, digits, dots, underscores or
  hyphens. Addresses must be exact host and port pairs. The registry under
  `build/runtime/peers` admits 1,024 directory entries and 8 MiB of state.
  Check `peer_registry_budget_boundaries_count_utf8_and_ignored_entries` and
  `peer_registry_binds_stored_identity_to_canonical_filename`.
- For healthy routes, timestamps must be positive and no later than now.
  The maximum age is inclusive and defaults to 30 seconds. The first policy
  permits unhealthy peers.
- The HTTP helper bounds paths to 8 KiB, request and response bodies to
  8 MiB each and individual attempts to 15 seconds. `peer_send_json` attempts
  one POST plus nonnegative retries until a 2xx response. No independent
  retry ceiling or overall deadline was found. OOX-130 should establish
  those bounds and verify final errors before migrating the transport.

## Reproduce the send mismatch

In a disposable checkout, run the core harness first to register its
loopback fixture. Save the following as `peer-send.oox`.

```objective-oxide
fn main() {
    let peer = Service.discover("vision");
    println([peer send: "/sync" body: "{}" retries: 0]);
}
```

On macOS arm64, `./bin/oox typecheck-set peer-send.oox` and
`./bin/oox run peer-send.oox` rejected `send:body:retries:`.
`./bin/oox vm-bootstrap peer-send.oox` stopped earlier at the unknown
bytecode function `Service.discover`. Remove the probe after the comparison.

## Platform evidence

All 46 checks in the manifest's `harnesses/core.ooxh` and 27 focused Rust
tests passed on macOS arm64. Linux provider parity, successful dispatch to
a distributed worker and native service execution remain unverified.

```sh
./bin/oox harness harnesses/core.ooxh
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- service_advertise_ peer_state_ peer_registry_ peer_health_ route_peer_ compiler_typechecks_peer_registry_calls
```
