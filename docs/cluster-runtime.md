# Cluster Runtime

Created by Barrett Breshears.

Objective Oxide supports protocol-oriented multi-server apps through the
cluster standard library. A server can advertise itself or another service,
discover peers by name, inspect the persisted peer registry, and route work to
another server with delegates.

## Peer Registry

Peers are stored under the runtime build area and reload when the app starts.
Service names are limited to ASCII letters, numbers, dots, underscores, and
hyphens. Addresses must be exact `host:port` values, so schemes, credentials,
paths, whitespace, and line breaks are rejected before a peer is persisted.
`Service.advertise(name, address)` creates or updates a peer record. The record
keeps the original `createdAt` value and refreshes `updatedAt` on each
advertise call.

```objective-oxide
let peer = Service.advertise("vision", "127.0.0.1:3000");
println([peer name]);
println([peer address]);
println(Service.peers());
println(Service.registry());
```

`Service.peers()` returns a comma-separated list of peer names.
`Service.registry()` returns a JSON array with `name`, `address`, `createdAt`,
`updatedAt`, `healthy`, `lastStatus`, `lastError`, and `lastHealthAt` for each
peer.

Served apps also expose the registry:

```text
GET /peers
GET /peers/health
```

These diagnostics require `OOX_SERVER_ADMIN_TOKEN` through the
`X-Oox-Admin-Token` request header. `GET /peers/health` refreshes cached health
for every known peer before returning the registry.

## Health And Sends

Discovered peers support health checks and direct JSON sends:

```objective-oxide
let peer = Service.discover("vision");
println([peer health]);
println([peer send: "/sync" body: "{}" retries: 2]);
```

`[peer health]` calls `/health` on the peer and refreshes the persisted health
cache. `Service.check(name)` performs the same refresh by peer name.
`[peer send:body:retries:]` submits JSON to a path and retries failed attempts
before returning a JSON status object.

## Routing Policies

`Service.route(policy)` returns a peer selected from the persisted registry.

```objective-oxide
let worker = Service.route("first-healthy");
println([worker address]);
```

Supported policies:

- `first-healthy`: selects the healthy peer with the most recent health check
  that is within `server.peer_health_ttl_ms`, which defaults to 30 seconds.
- `first`: selects the peer with the most recent health check, even if no peer
  is currently healthy.
- `round-robin`: cycles through recently verified healthy peers in stable name
  and address order. Stale cached health is never treated as available.

## Distributed Job Delegates

Distributed job delegates receive callbacks when a peer accepts, completes, or
fails routed work:

```objective-oxide
[peer routeJob: "image-generation" body: "{}" retries: 2 delegate: logger];
```

The delegate protocol is:

```objective-oxide
protocol DistributedJobDelegate {
    msg peerAccepted address: String job job: String;
    msg peerCompleted address: String job job: String result result: String;
    msg peerFailed address: String job job: String error error: String;
}
```

This is the base layer for multi-server model workers, media workers, and job
notification fanout.
