# Native TCP Provider

The generated C backend exposes `Tcp` as a bounded POSIX socket adapter.
Objective Oxide owns request parsing, admission, route selection and response
bytes. The adapter contains no HTTP parser, router or response generator and
does not invoke Rust. This is an experimental transport contract, not a
replacement for the production `serve` command.

The transport driver now uses [HttpResponseFraming](http-response-framing.md)
for owned Content-Length/Connection fields, UTF-8 octet lengths and HEAD body
suppression. The native wire suite also checks an embedded-NUL/UTF-8 response
with a custom field. This does not migrate the production host.

[HttpRouter](http-router.md) now owns bounded path/query separation, parameter
matching, method admission, HEAD fallback, automatic OPTIONS and 405/Allow.
Callable Api wiring and production application/authority admission remain open.

`Tcp` is native-profile-only for execution. Bootstrap source/bytecode hosts know
its signatures for compilation but do not execute its socket calls. The
ordinary package suite checks the driver's compilation, not live connections;
the dedicated native wire script is the executable acceptance path.

## Grants And Ownership

Any `Tcp` call emits `capability server`. Native lowering checks this declaration
and each call's arity; both compilers check argument types. Native execution
requires exactly one explicit `--listen <IPv4>:<port> <deadline-ms>` grant.
There is no environment fallback, DNS lookup, implicit bind or outbound connect.
Port zero requests an OS-selected port; ports are 0 through 65535 and deadlines
are 1 through 60000 milliseconds. Numeric fields contain one through five ASCII
digits. Addresses must pass `inet_pton(AF_INET, ...)`; IPv6 is not implemented.
A wildcard bind is possible only when explicitly granted as an IPv4 address.
Applications without the server capability reject listener grants.

An optional `--connection-bytes <input-bytes> <output-bytes>` grant lowers the
successful byte allowance for each accepted connection independently. Each
value is one through eight ASCII decimal digits and must be 1 through 16777216;
duplicates, zero, signs and larger values are rejected before socket creation.
Without it, each allowance is 16777216. This grant also requires the server
capability. It does not grant a listener or raise any process-wide limit.

Grant parsing and capability checks precede socket creation. The listener has
a backlog of 16, nonblocking mode, close-on-exec and address reuse, without
port reuse. At most one accepted connection may be live. Handles are positive
generation Numbers, not OS descriptors. Closed/stale handles and second accepts
while a connection is live fail rather than reaching a reused descriptor.
Explicit close releases the connection; normal/error process exit closes live
connection/listener descriptors. The kernel also releases them on termination.
There is no detached worker, background child or ambient descriptor access.

## Calls

| Call | Result |
| --- | --- |
| `Tcp.port()` | Actual granted listener port as a Number. |
| `Tcp.accept()` | Positive connection handle, or zero at the accept deadline. |
| `Tcp.readByte(handle)` | Raw Number 0 through 255, -1 at EOF, -2 at the connection deadline, -3 on peer failure, or -4 on connection byte exhaustion. |
| `Tcp.write(handle, text)` | Bool: all String bytes written, or false on deadline/closed peer. |
| `Tcp.close(handle)` | Unit; closes exactly the current checked connection. |

No newline or UTF-8 decoding is added to socket reads/writes. String output
uses its stored UTF-8 bytes, including embedded NUL; a general binary output
buffer API remains open. `readByte` delivers octets directly to
`HttpRequestFraming.byte:`. It does not retain, normalize or decode the body.
The provider flushes diagnostic stdout before waiting in `accept`, allowing
the fixture to report its bound port when stdout is piped.

Each accept has a monotonic deadline. A connection receives one absolute
deadline at acceptance, shared by every read and write; successful bytes do not
renew it. Polling is nonblocking and bounded by both that deadline and the
unchanged 180-second native execution ceiling. Interrupted calls retry only
inside the same deadline. Writes handle partial sends and suppress SIGPIPE
per socket/send, not by changing the process-wide signal policy. A false write
may have sent a prefix: close the connection, do not resend the whole message.

`ECONNRESET`, `ECONNABORTED`, `EPIPE`, `ENOTCONN` and `ETIMEDOUT` from
connection reads/writes are recoverable peer failures. A read returns -3; a
write returns false. This state is sticky until explicit close: later reads
return -3 and even empty writes return false, without retrying socket I/O.
The handle remains valid for close. The next accepted connection gets a new
generation and a fresh failure state, without resetting cumulative resource
budgets. EOF remains separate so half-closed requests can receive a response.
Aborted pending connections in accept retry within the original deadline.
Other accept failures, descriptor/setup/poll failures and invalid handles remain
fatal; this is not an errno-to-success conversion or a complete typed-error API.

Successful reads and sends charge both cumulative and connection counters.
After exactly the granted input bytes, the next read returns -4 before polling
or consuming another byte (including an EOF probe). Writes preflight the entire
String against the remaining connection allowance, so an over-budget call
sends no prefix; earlier successful calls are not undone. Exhaustion in either
direction is sticky for that handle: reads return -4, writes return false,
and only close followed by a new accept obtains fresh connection counters.
An empty write at an exactly-full allowance succeeds before any failed call;
an empty write after exhaustion returns false. Partial writes charge only bytes
actually sent, not the unsent suffix. The process-wide counters never reset.
If the cumulative process ceiling is exceeded, execution still fails rather
than treating a new connection as a new process budget.

The provider bounds cumulative successful input and output to 16 MiB each per
process. Native instruction/output/string/arena limits are unchanged. Socket
operations charge instruction work; socket output is separate from diagnostic
stdout accounting. These byte counters are not physical-memory acceptance.
OS socket buffers, scheduler resources and repeated-connection peak memory
remain external resource gates. Invalid grants/handles, setup failures and
unexpected socket I/O failures terminate with `native-error`; a complete typed
transport-error model remains required before production server migration.

## Driver And Verification

`runtime/native-http-transport-driver.oox` consumes one connection through the
actual request/body/Host policies, selects through the route table and encodes responses through the
bounded `.oox` response library (with HEAD body suppression),
then closes it. A timed-out connection is closed without trying to extend its
deadline to send an error response. It is a conformance driver, not a site app:
it does not retain body content, implement general method/URI policy, or provide
authentication, security headers, static assets, AI routes or scheduling.

For an image containing this provider:

```sh
image=/absolute/path/to/native-image
"$image/bin/oox" run "$PWD/runtime/native-http-transport-driver.oox" \
  --resource-profile compiler \
  --source http-request-framing.oox "$PWD/runtime/http-request-framing.oox" \
  --source http-body-framing.oox "$PWD/runtime/http-body-framing.oox" \
  --source http-host.oox "$PWD/runtime/http-host.oox" \
  --source http-response-framing.oox "$PWD/runtime/http-response-framing.oox" \
  --source http-router.oox "$PWD/runtime/http-router.oox" \
  -- --listen 127.0.0.1:0 1000
node scripts/native-tcp-smoke.mjs "$image" > build/native-tcp-verification.json
```

To impose smaller application allowances, append
`--connection-bytes 1280 1024` after the `run` command's `--` separator alongside
the listener grant. The driver closes an exhausted connection without feeding
the negative result to HTTP parsing or attempting a response. This is a
connection boundary, not a keep-alive request budget or a daemon profile.

The smoke script relocates the image, compiles the unchanged packaged driver
with explicit grants, builds/runs through the installed command interface, and
uses real local TCP clients. It checks split headers, all 256 binary body bytes,
malformed/missing/duplicate Host and length admission, truncation at half-close,
read/accept/write deadlines, grant denial, checked handles and listener cleanup.
Two recovery fixtures acknowledge the first connection before the client sends
RST, then accept and answer a second client on the same listener/process. One
wraps the packaged HTTP driver in a two-connection loop; the other induces a
send failure. Both assert sticky read/write failure and run under ASan/UBSan.
The generated HTTP fixture is test instrumentation, not a packaged daemon.
It additionally runs a wire transaction under ASan/UBSan with recovery disabled.
Ordinary compiler/program execution uses empty environments; instrumentation
uses only the symbolizer environment recorded in the report. The report binds
image/source/IR/C hashes. Script unit tests are not socket acceptance.

## Remaining Gates

Local macOS ARM64 verification on 2026-10-03 passes 35 ordinary driver wire transactions
(18 original request cases, one empty-client deadline and 16 routing cases), plus a separate exact
UTF-8/NUL response transaction. Binary request, HEAD and UTF-8/NUL response
transactions and all 16 routing cases also pass under sanitizers. Nine malformed requests, two truncated half-closes, all 256 body
octets, 17 invalid grant sets, undeclared listener/byte-grant denial, three checked-handle
cases, accept/read/write deadlines, a partial send before timeout and exact-port
listener rebind pass. Both installed `build` and isolated `run -- --listen`
paths pass. Evidence is `build/native-tcp-verification.json`, bound to
`build/install/native-lazy-static-scope-2026-10-03`. Two acknowledged peer-reset
recovery cases additionally pass in ordinary and sanitizer builds. Read and
send failures remain sticky until close, and the same listener/process answers
a second client with a fresh handle. The pending-accept aborted-connection retry
branch is implemented but not claimed as deterministic fault-injection coverage.

Three per-connection budget fixtures pass in ordinary and sanitizer builds:
exact input exhaustion, exact output exhaustion and whole-call output preflight.
Each closes the exhausted handle and proves fresh counters on a second accepted
connection in the same process. Both builds deliver exactly 16777216 output
bytes across two connections and fail on a third connection's attempted byte,
proving that per-connection renewal does not erase cumulative output accounting.
The native HTTP driver and installed `run` correctly close at a smaller input
grant; zero-padded and inclusive-maximum grant values also pass. The cumulative
input ceiling remains enforced in code, but this report does not claim a full
16 MiB input-exhaustion wire test or physical-memory acceptance.

The unchanged package instruction gate uses 49,732,107 of 50,000,000 instructions
for combined compiler admission, leaving only 267,893 instructions of headroom.
Lazy static-call scope capture reduces unused validation work without dropping
arity/type checks; the margin remains tight.
An initial full native bootstrap hit the existing string arena ceiling in final
C assembly. Buffered TokenBuffer assembly replaces nested complete-output
concatenation; fresh 20-stage native regeneration and exact IR/C reproduction
then pass without enlarging quotas. At the preceding compiler-headroom milestone,
the full engine/CLI suite passed 389/64 tests, 68 native-script tests and 289 package
checks across 107 sources (826,269 bytes), artifact reproduction, benchmarks and isolated
installation/self-reproduction/host ABI checks. Release/security audits and a
six-request compiled host-server smoke pass. That host smoke still uses Rust.

The response-framing milestone reruns the full engine/CLI suites (389/64), all
70 native-script tests and all 291 package checks across 109 sources (833,887
bytes). Full release, exact compiler/package reproduction, benchmarks, isolated
installed execution/self-reproduction/host ABI, release audit and the six-request
compiled-host smoke pass. HTTP/TCP reports match final source and image hashes.

The routing milestone reruns the full engine/CLI suites (389/64), all 72
native-script tests and 293 package checks across 111 sources (850,272 bytes).
Exact compiler/package reproduction, benchmarks, full release, isolated install
execution/self-reproduction/host ABI, release audit and the six-request host
smoke pass. Compiler admission remains 49,732,107 instructions; no quota changes.

The full engine/package/release suites, fresh native bootstrap, installed-command
checks and the wire smoke must all pass for the current sources. Remote Linux
evidence is separate from local macOS evidence. Production `serve` integration,
long-lived per-request resource accounting, complete typed I/O failures,
opaque/owned handles, IPv6/TLS, body storage/streaming, streaming/chunked response framing,
production method/authority admission, concurrency/backpressure, cancellation and physical
resource/security/load acceptance remain open. The native application profile
still has a 180-second process ceiling; this driver is not a deployable daemon.
