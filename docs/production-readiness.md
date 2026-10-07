# Production Readiness

### Checked Callback Contract In Progress

`Function.invokeAs(callback, contract, ...arguments)` supplies a typed dynamic
invocation boundary. The contract is an unshadowed global function identifier;
its parameter and return types govern static checking, including ownership.
Its body is not executed. Source and host bytecode execution compare the full
callback signature before running the target. Metadata-free bytecode contracts
are rejected. The native backend emits the equivalent signature guard.

The two-check `harnesses/function-invoke-as.ooxh` suite passes source and bootstrap
execution, and the focused engine test passes type, ownership, signature mismatch
and recovery cases. Compiler regression coverage also checks that a missing
contract cannot scan into the next call. Compiler-emitted bytecode executes in
the host VM and lowers through the current `.oox` native backend; generated C
passes normal and ASan/UBSan execution with the expected four output lines.
All six callback/public-response/application harness checks pass. Fresh
bootstrap-image and release verification are still required.
Returned-response HTTP dispatch is not integrated yet.

The first complete package build exceeded the unchanged 50-million-instruction
limit while compiling the combined `oox-native.oox` entry. Contract validation
now reuses the existing balanced argument scanner instead of duplicating it;
the new static dispatch cases also follow existing common intrinsic cases.
Both focused engine tests remain green after these changes. The package rebuild
still exhausts the same budget, now in `bytecodeDebugSourceLines:path:line:`
after code generation. This revision is not package/release accepted. The build
log is `/private/tmp/oxide-invoke-as-build.log`; no quota was raised and debug
metadata remains enabled. The source-aware release audit correctly
rejects nine stale/missing evidence checks after the source changes; report:
`/private/tmp/oxide-invoke-as-release-audit.log`.

### Direct Returned Response Factories

The `.oox` compiler previously treated `return Response.text(...)` as constructor
syntax when the actual `Response` class was declared. Return dispatch now checks
function/static-call forms before keyword constructors, matching local-expression
dispatch. Provider signature validation and missing-provider rejection remain
unchanged. Focused regression tests execute all six declared provider targets
(file uses a test-only provider); the public response driver exercises the five
implemented factories directly returned from typed functions.

Prior compiler image `build/install/native-returned-factories-2026-10-06` passed
all 20 native bootstrap stages, exact compiler/backend and two-generation
combined-entry regeneration without a Rust launcher. All five source hashes
matched the files at verification (`/private/tmp/oxide-returned-bootstrap.json`).
The callback compiler/backend edits above supersede those source hashes. Initial
C seeds remain explicit bootstrap inputs, not an eliminated dependency.

The attempted shared HTTP returned-response integration exposed a second gate:
dynamic `Function.invoke` has static result `Object`. General Object-to-Response
assignability was not weakened. Integration changes were removed; a checked typed
callback-result boundary must precede native public handler dispatch. Existing
borrowed handlers remain unchanged. File responses, production listener migration,
request-local error containment, physical resource acceptance and Linux/staging
verification remain incomplete.

The initial full engine run passed 411 tests but timed out the lexer child stress
test at its unchanged 180-second deadline. The same test passed alone in 97 seconds;
64 CLI tests, 88 tooling tests, the four targeted HTTP source/bootstrap checks and
the 140-source package build passed. Logs are retained as
`/private/tmp/oxide-returned-{engine,lexer-retry,cli,tooling-final,http-tests,build}.log`.

Final native response verification passes normal and ASan/UBSan variants,
including direct factory returns, 13 invalid status/redirect returns, seven
missing/mismatched provider bindings and object/root retention. All four response
proof hashes match current provider/framer/driver files. Relocated image smoke
passes exact bytecode/C reproduction, installed-command self-build, callback
rooting/rejection/recovery and normal/sanitized execution. Reports:
`/private/tmp/oxide-returned-response.json` and
`/private/tmp/oxide-returned-image-smoke.json`.

Final release verification passes 329 package checks, exact compiler/package
bytecode reproduction, 140-source benchmarks, isolated installed-launcher
execution/self-reproduction and host ABI verification. The source-aware release
audit passes. Six host load requests pass with zero failures and model hydration
explicitly skipped; the temporary listener is stopped. Evidence:
`/private/tmp/oxide-returned-{release,release-audit,load}.log`. These checks do not
prove model hydration, zero-Rust production serving or the remaining production
acceptance gates.

### Prior Native Large-Span Placement

Native string allocation now caches a preferred large free span during the
existing collection/coalescing pass, places bulk allocations at its tail, and
keeps the small-allocation cursor independent. Small splits update the preferred
descriptor; fallback remains bounded. No pointers move and no production quota,
identity contract or verifier deadline changes.

A diagnostic variant that shared the small cursor with the preferred span still
failed self-lowering and was not merged. The independent-cursor variant lowered
the exact previously failing combined entry with byte-identical C output under
the unchanged compiler profile. This isolated placement experiment is not native
image acceptance. Expanded ASan/UBSan allocator/rooting checks, full regressions,
release verification and fresh two-generation bootstrap must verify the final
backend source. Evidence: `/private/tmp/oxide-large-span-variant.err` and
`/private/tmp/oxide-large-span-independent-variant.json`.

Final-source acceptance now passes all 20 native bootstrap stages, exact
compiler/backend and combined-entry reproduction in two generations, with no
Rust launcher invoked. Accepted image:
`build/install/native-large-span-2026-10-06`. All five bootstrap source hashes
matched that accepted revision. Relocated empty-environment execution, installed-command
self-build, native compile/bytecode/lower/run/build, callback argument/object
rooting through 5,000 temporary allocations, deterministic rejection/recovery
and normal/ASan/UBSan checks pass. The enlarged callback C fixture is explicitly
rejected by the default 64 KiB compiler-output bound, then compiled under the
existing compiler profile; its application still executes under defaults.
No output/instruction/arena limit was increased.

Native public Response proof also passes normal and ASan/UBSan variants,
thirteen invalid factory calls, five rejected provider bindings and collector
root retention/reuse. All four provider/framer/driver hashes match current
files. Focused emitted-runtime sanitizer coverage, 412 engine tests, 64 CLI
tests (two engine diagnostics intentionally ignored), all 88 tooling tests and
all 329 package checks pass. Evidence: `/private/tmp/oxide-large-span-contract.log`,
`/private/tmp/oxide-large-span-engine.log`,
`/private/tmp/oxide-large-span-tooling-final.log`,
`/private/tmp/oxide-large-span-bootstrap.json`,
`/private/tmp/oxide-large-span-response.json`, and
`/private/tmp/oxide-large-span-image-smoke-final.json`.

Final beta release and source-digest-aware audit pass for the same revision:
140-source build/typechecking, exact compiler/package artifact reproduction,
benchmarks, isolated installed-launcher execution/self-reproduction and host ABI
reporting. Six fresh compiled-host load requests pass with zero failures and
the temporary listener stopped; model hydration was explicitly skipped, not
verified. Evidence: `/private/tmp/oxide-large-span-release.log`,
`/private/tmp/oxide-large-span-release-audit.log`, and
`/private/tmp/oxide-large-span-load.log`.

This supersedes the failed historical native images below, not the remaining
production requirements. Physical-resource and Linux/staging acceptance,
automatic Response providers, files/streams, returned-response server dispatch
and request-local native error containment remain open. The default production
listener is still Rust-owned; native Runtime.fail still terminates the process.

### Native Bootstrap Budget Recovery

The compiler shares its bounded six-factory map between host-only and declared
Response dispatch, and consolidates the four identical owned-String parameter
signatures through its existing exact-name lookup. Missing providers, wrong
signatures and default host-only targets retain their contracts. Focused tests
check all six targets/signatures, partial-name rejection and reused compiler
state. No production quota or verifier deadline was raised.

The signature-only intermediate revision measured 80,137,330 native instructions
and was not accepted. Its verifier stopped on a C compiler timeout while building
the regenerated compiler, before combined-entry verification; the subsequent
retry/release were stopped before dispatch revision. An interrupted final-source
release/regression run also ended mid-run and is not complete evidence.

The final dispatch diagnostic reproduces the combined-entry artifact exactly at
79,635,721 instructions against the unchanged 80,000,000 limit. This diagnostic
alone is not native acceptance; full final-source bootstrap, release and native
Response/image checks must complete. Evidence:
`/private/tmp/oxide-response-binding-dispatch-contract.log`,
`/private/tmp/oxide-response-binding-compact-bootstrap.err`, and
`/private/tmp/oxide-response-binding-dispatch-native-cost.json`.

Final-source regressions pass 412 engine tests, 64 CLI tests (two engine
diagnostics intentionally ignored), 88 tooling tests and all 329 package checks.
The real native verifier now passes combined-entry compilation at the unchanged
instruction limit, then fails `lower:entry-again.ooxbc` with string-arena
exhaustion. No accepted image was exported; accepted-image Response and relocation
proofs remain outstanding. Diagnostic-only allocation instrumentation reports
`need=2013359 live=2160437 free=14616779 largest=1815917 blocks=29177`: total space
is ample, but no contiguous free span fits the request. This is fragmentation,
not evidence that the 16 MiB arena should be enlarged. Evidence:
`/private/tmp/oxide-response-binding-dispatch-engine-final.log`,
`/private/tmp/oxide-response-binding-dispatch-tooling-final.log`,
`/private/tmp/oxide-response-binding-dispatch-bootstrap-final.err`, and
`/private/tmp/oxide-response-binding-dispatch-arena-profile.json`.

Final beta release verification and release audit pass for this source revision:
140-source build/typechecking, exact compiler/package bytecode reproduction,
benchmarks, isolated installed-launcher execution/self-reproduction and host ABI
reporting. Six fresh compiled-host load requests pass with model hydration
explicitly skipped; the temporary listener is stopped. That load check does not
prove model hydration readiness. Evidence:
`/private/tmp/oxide-response-binding-dispatch-release-final.log`,
`/private/tmp/oxide-response-binding-dispatch-release-audit-final.log`, and
`/private/tmp/oxide-response-binding-dispatch-load.log`. These host-release
results do not accept the native image or complete zero-Rust/production readiness.

### Explicit-Provider Public Factory Binding

Public `Response.text/html/json/status/redirect` calls now lower to their `.oox`
provider functions when a Response class is declared/imported. Source execution,
host bytecode emission and the language compiler agree. Without the class, host
behavior is unchanged; with it, missing factories and mismatched parameter,
borrow or return signatures fail instead of falling back to Rust. The missing
file provider is explicitly rejected. The public Response driver now uses these
spellings, not direct internal function calls.

Automatic provider loading, file/streaming implementation, returned-response
server dispatch and request-local native failure containment remain open. Native
factory failures still exit the process. These bindings alone do not make the
current production listener zero-Rust or accept a language Response object at
the host server boundary. The changed compiler requires fresh native bootstrap
acceptance; historical image results do not prove this compiler revision.

The first release/full-suite attempt exceeded the unchanged 50-million-instruction
combined-entry gate. A diagnostic-only profile measured 50,048,828 instructions;
that expanded diagnostic run is not acceptance. Reusing the existing bounded
function-token lookup and compacting the fixed factory map restores the actual
gate at 49,958,244 instructions (HTTP application: 20,697,628), with no production
quota change (`/private/tmp/oxide-response-binding-cost-profile.log` and
`/private/tmp/oxide-response-binding-budget-gate-final.log`). Focused binding and
signature-rejection tests pass after both changes. The initial native verifier
captured historical bytecode before rebuilding; its mismatch is not accepted
as reproduction evidence. Fresh snapshots and seeds are required for the retry.

The intermediate compact implementation introduced `Json.parse`, which the
native C backend cannot lower. Native verification rejected its error output;
the intermediate release/regression runs were stopped before source revision.
The final compiler uses a bounded cursor mapping and the existing structured
signature serializer instead. Focused binding checks pass and the unchanged
combined-entry gate passes at 49,953,884 instructions; HTTP application remains
20,697,628 (`/private/tmp/oxide-response-binding-contract-native.log` and
`/private/tmp/oxide-response-binding-budget-native.log`). No native Json parser
or Rust fallback was introduced to bypass this constraint.

The final native bootstrap attempt still rejected combined-entry compilation
at the unchanged 80-million-instruction native profile. Diagnostic-only exact
reproduction measured 80,266,249 instructions, then 80,236,478 after removal of
three unused debug fields. Neither result is acceptance. The backend now bounds
object reset/sweep by the highest slot ever allocated, retaining the 1,024-slot
cap, identities, roots and full-range behavior after all slots are used. A new
normal/sanitized native test retains a heap String through low-occupancy String
collection, 3,000 temporary objects and later collection. Final bootstrap and
release gates must verify this revision before accepting its image.

Final-source regression coverage passes 412 engine tests, 64 CLI tests and all
88 tooling tests (two engine diagnostics remain intentionally ignored). The
release run passes 140-source build/typechecking and all 329 package checks.
The unchanged native bootstrap gate still rejects combined-entry compilation:
diagnostic-only exact reproduction measures 80,179,114 instructions against the
80,000,000 limit. No new accepted image was exported. The collector's focused
root-retention/reuse program passes normal and ASan/UBSan builds using current
explicit C seeds; this is not accepted-image public-factory verification.
Evidence: `/private/tmp/oxide-response-binding-engine-gc.log`,
`/private/tmp/oxide-response-binding-tooling-gc.log`,
`/private/tmp/oxide-response-binding-bootstrap-gc.err`,
`/private/tmp/oxide-response-binding-native-cost-gc.json`, and
`/private/tmp/oxide-response-binding-gc-seed-test.json`. Native-image Response
proof, relocation checks and full native acceptance remain outstanding.

The final beta release and source-digest-aware release audit both pass, including
exact compiler/package bytecode reproduction, benchmarks, isolated installed
launcher execution/self-reproduction and host ABI reporting. Six fresh host load
requests pass with zero failures; the temporary listener is stopped. Evidence:
`/private/tmp/oxide-response-binding-release-gc.log`,
`/private/tmp/oxide-response-binding-release-audit-gc.log`, and
`/private/tmp/oxide-response-binding-load-gc.log`. These beta host results do not
override the failed native bootstrap budget gate or prove a zero-Rust server.

### Response Factory Failure Semantics

The language-owned status and redirect factories now call `Runtime.fail` on
invalid input instead of returning invalid Response values. Valid metadata and
wire output are preserved. Low-level constructors, cookie snapshots and framers
retain their explicit diagnostic contracts. Source and bytecode tests cover six
invalid statuses (including signed integer extremes) and seven invalid redirects,
requiring the host diagnostic and no output from subsequent code. The native
verifier runs the same thirteen failures in normal and ASan/UBSan executables,
requiring exit 1, byte-exact stderr and empty stdout.

This closes the factory-body failure mismatch, not public `Response.*` binding,
automatic provider loading or production listener migration. Native failure is
still process-fatal; request-local containment is a separate required gate.
The compiler/backend image is unchanged by these provider edits.

Focused source/VM tests and the complete regression suite pass: 411 engine tests,
64 CLI tests and two intentionally ignored diagnostics, with unchanged limits
and four test threads. Tooling passes all 88 tests. Final native normal/sanitized
proofs match all four current provider/framer/driver source hashes. Six fresh
compiled-host load requests pass with zero failures; the temporary host is
stopped (`/private/tmp/oxide-response-failure-engine.log`,
`/private/tmp/oxide-response-failure-tooling.log`,
`/private/tmp/oxide-response-failure-native-final.json`, and
`/private/tmp/oxide-response-failure-load-final.log`).

Final release verification passes 140-source build/typechecking, all 329 package
checks, exact compiler/package bytecode reproduction, benchmarks and isolated
installed-launcher execution/self-reproduction/host ABI reporting. Release audit
passes with matching current-source digests and load/security evidence
(`/private/tmp/oxide-response-failure-release-final.log` and
`/private/tmp/oxide-response-failure-release-audit.log`). The first attempt stopped
at canonical formatting; only the provider needed formatting, after which native
proof and load evidence were refreshed. No gate was bypassed. ONNX readiness
passed this run; the prior observed probe crash remains a stability concern.

### Language-Owned Runtime Failure Contract

`Runtime.fail(String)` now has compiler validation/emission, source/bytecode
error-channel support, a language-owned ScalarVm implementation and native
length-delimited diagnostic/exit support. Nonempty UTF-8/NUL messages retain
their bytes; empty diagnostics become `runtime failure`. It cannot return to
unreachable code. This is the missing failure primitive needed to bind Response
factory bodies without changing public construction failures into error-bearing
values. See `docs/runtime-fail.md` for scope and verification commands.

Native failure is process-fatal; it does not establish request-local handler
error containment or parity with the host server's caught-error responses.
Response static factory binding, automatic provider loading, files/streams and
production returned-response/listener migration remain open. The previous native
image is historical after this compiler/backend change. Fresh image
`build/install/native-runtime-fail-2026-10-05` passes all 20 native bootstrap
stages, including exact two-generation compiler/backend/combined entry
regeneration and nested execution without a Rust launcher. All five source hashes
match the final worktree (`/private/tmp/oxide-runtime-fail-bootstrap.json`).
Physical-resource acceptance and Linux/staging gates remain incomplete.

Full regressions pass 410 engine and 64 CLI tests, with two intentionally ignored
diagnostics and unchanged runtime limits (four test threads). Tooling passes all
88 tests. All 140 package sources build/typecheck. Native failure verification
passes five byte-exact diagnostic cases and four rejected-call cases in normal
and ASan/UBSan execution; relocated native image checks and the Response provider
normal/sanitized proof also pass on the fresh image
(`/private/tmp/oxide-runtime-fail-engine.log`,
`/private/tmp/oxide-runtime-fail-native.json`,
`/private/tmp/oxide-runtime-fail-image-smoke.json`, and
`/private/tmp/oxide-runtime-fail-response-native.json`).

The initial release run failed the existing ONNX image-model readiness probe
with a C++ recursive-mutex crash. Its unchanged direct retry passed; the full
release gate was rerun rather than bypassed. This observed readiness instability
remains a production-hardening concern (`/private/tmp/oxide-runtime-fail-release.log`
and `/private/tmp/oxide-runtime-fail-onnx-retry.log`). Fresh compiled-host load
passes six requests with zero failures and the temporary listener is stopped
(`/private/tmp/oxide-runtime-fail-load.log`).

The full release retry passes all 329 package checks, exact compiler/package
bytecode reproduction, 140-source benchmarks and isolated install launcher
execution, self-reproduction and host ABI verification. The final release audit
passes with matching package/source digests, zero load failures and zero failing
security checks (`/private/tmp/oxide-runtime-fail-release-retry.log` and
`/private/tmp/oxide-runtime-fail-release-audit.log`). These packaging gates do
not close the native production boundary or the observed ONNX stability concern.

### Language-Owned Response Factory Bodies

The public Response provider now contains language-owned implementations for
text, HTML, JSON, status and redirect construction. These internal function
targets preserve status/content-type/body semantics, including unparsed JSON,
and implement the host's local absolute redirect policy with 303/empty content.
The package driver executes their bodies and frames a valid redirect; invalid
redirects produce no wire output. Source/VM differential tests compare 135
redirect targets with the host helper, including all ASCII characters, and
cover status boundaries and signed integer extremes.

This advances the implementation side of factory migration, not its compiler
binding: `Response.text(...)` and the other existing public spellings still
resolve to hardcoded host behavior. Internal error-bearing values must also be
translated to public error behavior when bound. Automatic provider loading,
files/streaming, returned-response dispatch and production listener migration
remain open. Do not count these bodies as completed static-factory migration.

Verification for these bodies passes 409 engine tests and 64 CLI tests, with
two intentionally ignored diagnostics, four test threads and unchanged limits
(`/private/tmp/oxide-response-factory-engine.log`). Tooling passes all 88 tests.
Native normal and ASan/UBSan execution uses the unchanged accepted compiler
image; all four provider/framer/driver hashes match the final sources
(`/private/tmp/oxide-response-factory-native.json`). Fresh compiled-host load
passes six requests with zero failures, and the temporary listener is stopped
(`/private/tmp/oxide-response-factory-load.log`).
The final release passes all 138-source builds, 325 package checks, exact
compiler/package reproduction, benchmarks and isolated install
execution/self-reproduction/host ABI reporting. Release audit passes with
matching current-source digests (`/private/tmp/oxide-response-factory-release.log`
and `/private/tmp/oxide-response-factory-release-audit.log`). The failed initial
differential test encoded controls using unsupported JSON string escapes;
the final test uses language codepoint construction and passes without excluding
any target or changing runtime limits.

### Language-Owned Public Response Value

`runtime/http-public-response.oox` now supplies an explicitly imported `Response`
class with status, text body, content type, Location and cookie state. Snapshots
copy string fields; `withCookie:value:` preserves its receiver and matches host
cookie policy and outermost-first order. Fresh bounded framers validate all
headers and propagate failures without partial wire output. Source/VM differential
tests cover every ASCII cookie character, empty/Unicode rejection, integer
extremes and 422 HEAD framing. Native normal and ASan/UBSan execution passes
without a Rust launcher using the unchanged accepted compiler image.

See `docs/http-public-response.md` for the explicit intermediate contract.
Public factory syntax/automatic provider binding, public redirect binding, files/streams,
returned-response dispatch and the production listener remain unmigrated.
The class alone does not complete public Response migration or zero-Rust.

Verification evidence:

- Full regressions pass 408 engine tests and 64 CLI tests, with two intentionally
  ignored diagnostics, using four test threads and unchanged runtime budgets
  (`/private/tmp/oxide-public-response-engine.log`). Tooling passes all 88 tests
  (`/private/tmp/oxide-public-response-tooling.log`).
- The explicit Response driver passes native normal and ASan/UBSan execution;
  all four reported source hashes match the final worktree. Compiler image
  `build/install/native-shared-signature-2026-10-05` is unchanged
  (`/private/tmp/oxide-public-response-native.json`).
- All 138 sources typecheck. Fresh compiled-host load passes six requests with
  zero failures, and the temporary listener is stopped
  (`/private/tmp/oxide-public-response-load.log`).
- The complete release run passes all 325 package checks, 138-source build and
  benchmarks, exact compiler/package bytecode reproduction, and isolated install
  execution/self-reproduction/host ABI reporting. Final release audit passes
  with current source digests (`/private/tmp/oxide-public-response-release.log`
  and `/private/tmp/oxide-public-response-release-audit.log`). Initial provider
  and driver ownership errors were corrected before this final run; no limits
  were increased and ownership verification was not bypassed.

### Public Response Status Encoding Prerequisite

The native language-owned response framer previously accepted only nine status
codes. It now accepts the same 100-through-599 range as the public
`Response.status` factory, including 303 redirects and 422 application errors.
Known statuses have descriptive phrases; other valid codes use an empty reason
phrase while preserving the required separating space. This is permitted by
[RFC 9112 section 4](https://www.rfc-editor.org/rfc/rfc9112.html#section-4).
Existing supported-status output remains unchanged.

1xx, 204, 205, and 304 reject nonempty content, including on HEAD, with sticky
diagnostics and no partial encoded response. Content-Length is omitted for 1xx,
204, and 304; empty 205 uses Content-Length: 0. HEAD still reports the byte length
of an ordinary response while omitting content. See
[RFC 9112 section 6.3](https://www.rfc-editor.org/rfc/rfc9112.html#section-6.3) and
[RFC 9110 section 15.3.6](https://www.rfc-editor.org/rfc/rfc9110.html#section-15.3.6).
The framer cannot supply the selected-representation length for a 304, so it
does not fabricate that optional header. Encoding informational responses alone
does not implement an interim/final exchange or protocol upgrade.

The response oracle checks all 500 accepted codes with bounded loop-generated
input, descriptive/empty reason phrases, HEAD, bodyless failures, UTF-8/NUL byte
lengths, and existing transactional header/budget failures. The focused source/VM
test also rejects the signed 64-bit extremes without arithmetic overflow.
The package fixture includes redirect Location, 422 HEAD, 304, and sticky 205
rejection. Factory binding, the actual language-owned Response representation,
returned-response dispatch, and production listener migration remain open.

Verification for this prerequisite:

- The focused source/VM status test passes. The engine run passed 406 tests but
  timed out in the existing nested lexer stress test at its 180-second deadline
  during concurrent verification. An isolated retry passed in 97.71 seconds
  with unchanged limits: all 407 non-ignored engine tests have passed across
  these runs, but the initial full run was not green. Two diagnostics remain
  intentionally ignored. CLI regression tests pass all 64 cases
  (`/private/tmp/oxide-response-status-engine.log`,
  `/private/tmp/oxide-response-status-lexer-retry.log`, and
  `/private/tmp/oxide-response-status-cli.log`).
- Tooling tests pass all 88 cases. Fresh native HTTP framing passes the full
  500-code corpus, 56 known-status/HEAD cases, nine bodyless rejection cases,
  and ASan/UBSan checks. Native TCP passes routing, legacy-form wire cases,
  and normal/sanitized lifecycle checks. All seven framing source hashes and
  17 TCP source hashes match the worktree
  (`/private/tmp/oxide-response-status-native-framing.json` and
  `/private/tmp/oxide-response-status-tcp.json`).
- All 136 package sources typecheck/build and all 323 package checks pass;
  compiler and package bytecode reproduce exactly. Compiled-host load passes
  six requests with zero failures; the temporary host is stopped
  (`/private/tmp/oxide-response-status-release.log` and
  `/private/tmp/oxide-response-status-load.log`).
- Release verification finishes successfully, including 136-source benchmarks,
  isolated installed-launcher execution, self-reproduction and host ABI reporting.
  Release audit passes with matching package source digests
  (`/private/tmp/oxide-response-status-release-audit.log`). These package gates
  do not establish zero-Rust or production readiness.

### Language-Owned Public Request

`runtime/http-public-request.oox` implements the actual `Request` class and its
public String-returning selectors: `method`, `path`, `body`, `header:`, `cookie:`,
`query:`, `param:`, and `form:`. Its constructor takes a request-framing snapshot
and the router's flat String-valued, percent-encoded parameter map. It preserves
the full target including query, raw-body lossy UTF-8 normalization before form
decoding, comma-combined duplicate headers, first-match cookies/query/form fields,
missing-field empty strings, and percent-decoded parameters. Cookie part trimming
uses the existing Unicode-whitespace primitive.

The request/body adapter adds bounded `HttpBodyOctets.appendUtf8:` implemented in
the language. Source/VM differential tests compare the provider with the current
host helpers, including malformed percent escapes, literal/escaped UTF-8 mixtures,
raw invalid UTF-8 bodies, NUL, and Unicode encoding boundaries. The package
driver exercises both owned and borrowed `Request` function parameters.

`node scripts/native-public-request-smoke.mjs <native-image>` snapshots and hashes
the provider/import graph, compiles it using the unchanged compiler profile,
and verifies exact harness output in normal and ASan/UBSan executables. It passes
with `build/install/native-shared-signature-2026-10-05`
(`/private/tmp/oxide-language-request-native.json`). No Rust launcher is invoked
by that proof. The compiler image itself is unchanged.

**Migration remains incomplete:** the provider must currently be explicitly
imported and constructed; the default production listener still constructs the
Rust `RequestValue`. The unmodified public API fixture therefore remains a
failing default-provider native gate. `Response` factory binding, returned-response
dispatch, `Api` registration/listening, files/streaming and the remaining platform,
resource, AI/job and package gates are not completed by this class implementation.
Prior HTTP native reports containing the old request-framing source hash are
historical until rerun against this added UTF-8 method.

Final verification for this milestone:

- 406 engine tests and 64 CLI tests passed; two diagnostics remain intentionally
  ignored (`/private/tmp/oxide-language-request-engine.log`).
- All 136 sources typecheck/build; all 323 package checks pass. Compiler/package
  bytecode reproduces exactly, benchmarks complete, and isolated installation
  verifies launcher execution, self-reproduction, and host ABI reporting
  (`/private/tmp/oxide-language-request-release.log`).
- Native HTTP framing and native TCP checks were rerun against the new framing
  source. TCP passes 69 routing cases, 23 legacy-form wire cases and 276-request
  normal/sanitized lifecycle sequences, including shutdown/drain/rebinding
  (`/private/tmp/oxide-language-request-framing.json` and
  `/private/tmp/oxide-language-request-tcp.json`). All 17 TCP source hashes and
  all 11 Request smoke source hashes match the final worktree.
- Compiled-host load passes six requests with zero failures; the temporary host
  is stopped, and release audit passes
  (`/private/tmp/oxide-language-request-load.log` and
  `/private/tmp/oxide-language-request-release-audit.log`).
- The default public API probe still exits 1 with unsupported Request signature
  lowering (`/private/tmp/oxide-language-request-default-api-probe.json`).

These results do not constitute physical-resource or Linux/staging acceptance,
or production-provider migration. No compiler/resource quota was increased.

### Public HTTP API Migration Contract

`fixtures/runtime-conformance-http-api.oox` now records the production-facing
`Api`, `Request`, and `Response` surface, rather than the separate native
`HttpApplication` callback interface. The focused engine test
`public_http_api_contract_matches_source_and_bytecode` verifies eight registered
routes, zero-argument and single-request handlers, case-insensitive header lookup,
cookies, first-match query/form decoding, malformed percent escapes, lossy UTF-8,
response status/content types, redirects, and secure response cookies against
literal expectations in both host runtimes. Invalid status and cookie argument
types must be rejected. The package harness also checks source/VM conformance.

This exposed a host typechecker mismatch: `Response.withCookie:value:` was
implemented by both runtimes and their compiler signature table, but absent from
the ordinary typechecker's parameter and result tables. Those tables now agree.

The accepted native image's direct compilation probe still exits with status 1:
`native-c: unsupported function signature type: Request`
(`/private/tmp/oxide-public-http-native.err`). This is an unresolved migration
gate, not a successful native API check. Native handlers currently take borrowed
request/response objects and return Unit; production handlers return Response
and accept zero or one Request. Factory binding, request/response representation,
and returned-response dispatch must migrate without changing existing site code.
File responses, streaming, and live production listener integration remain
additional gates; this fixture alone does not cover or complete them.

Repeat the lowering gate with
`node scripts/native-public-http-api-probe.mjs <native-image>`.
It verifies image integrity, snapshots and hashes the fixture, invokes the native
launcher with an empty environment, and emits a JSON report. Failed lowering,
timeouts, signals, diagnostics, or empty output give a nonzero exit status.
Even successful lowering leaves execution and production-listener acceptance
explicitly unverified. The current report is
`/private/tmp/oxide-public-http-native-probe.json`.

Verification after rebuilding the release host CLI:

- Engine/CLI regressions: 405 engine tests and 64 CLI tests passed; two diagnostic
  tests remain intentionally ignored (`/private/tmp/oxide-public-http-engine.log`).
- Package release: 134 sources, four models, 321 passing checks, exact compiler
  and package bytecode reproduction, benchmarks, and isolated-install launcher
  execution/self-reproduction/host ABI verification passed
  (`/private/tmp/oxide-public-http-release-fixed.log`).
- Compiled host load check: six requests, zero failures; temporary listener
  stopped (`/private/tmp/oxide-public-http-load.log`).
- Release audit passed (`/private/tmp/oxide-public-http-release-audit.log`).

The initial release attempt used the stale prebuilt host executable and rejected
the cookie selector; rebuilding with `cargo build --locked --release` resolved
that verification failure. These are host/package results, not evidence that
native Request/Response/Api providers or remaining production gates are complete.

### Shared Function Lookup: Native Bootstrap Budget Gate Cleared

Function-token and both legacy parameter lookups now share the signature-tail
cache instead of rescanning the same source independently. Their existing
parsers, first-match behavior, missing results and snapshot invalidation remain
unchanged. The uncached scanner checks cursor exhaustion directly. Focused tests
compare all five lookup selectors with the reference scanner and compare old/new
cursor continuation. The 3,000-token cold scan drops from 63,051 to 54,050
instructions; a warm shared tail lookup takes 44
(`/private/tmp/oxide-shared-signature-tests.log`). No quota was increased.

The initial exhaustion-only change passed host tests but still failed native
combined compilation. Its diagnostic cost was 80,057,244 charged instructions.
Sharing the duplicate searches reduces that diagnostic cost to 79,236,587 with
exact output (`/private/tmp/oxide-shared-signature-native-cost.json`). Unlike that
diagnostic measurement, the fresh native verifier passes all 20 stages at the
unchanged production profiles, including exact two-generation regeneration and
nested source execution (`/private/tmp/oxide-shared-signature-native-bootstrap.json`).
It invokes no Rust launcher and exports
`build/install/native-shared-signature-2026-10-05`.

The exported image passes relocated, empty-environment commands, exact artifact
and C reproduction, isolated self-build, field/self-selector checks and
function-value/callback sanitizer regressions
(`/private/tmp/oxide-shared-signature-image-smoke.json`). All 133 sources build,
all 88 tooling tests pass, and the full suite passes 404 engine and 64 CLI tests
with two ignored diagnostics (`/private/tmp/oxide-shared-signature-engine-suite.log`).
Release passes 320 package checks, exact compiler/package reproduction,
benchmarks and isolated installed execution, self-reproduction and host ABI
checks (`/private/tmp/oxide-shared-signature-release.log`). Current-release load
passes six requests with zero failures, and release audit passes
(`/private/tmp/oxide-shared-signature-{load,release-audit}.log`). The temporary
port-3000 listener is stopped.

Fresh-image HTTP verification passes 547 compatibility cases (264 raw-body
normalization cases), 278 strict-form cases and all six HTTP corpora under
ASan/UBSan. TCP passes 69 routing cases, 23 compatibility wire cases, admission
checks and 276-request default/service sequences, including shutdown drain and
listener rebinding. Reports are
`/private/tmp/oxide-shared-signature-{legacy-url,strict-form,framing,tcp}.json`.
All 17 reported HTTP source hashes and compiler/backend/entry snapshots match
the current worktree. These native runs invoke no Rust launcher.

Physical-resource acceptance and Linux or authenticated staging evidence are
not established. Initial C seeds and the installed host CLI remain explicit
bootstrap dependencies. Rust-owned Request,
production Api/Response, AI/job providers and package execution migration remain
open; this is not production or zero-Rust readiness.

### Signature Lookup Cache: Package Budget Gate Cleared

Parameter-name and parameter-type lookup now share a language-owned signature
tail cache keyed by function name and the exact source snapshot. Source changes
and compilation reset invalidate it. Missing declarations are cached too;
first duplicate declarations retain precedence and line-breaking query keys use
the original scanner. Signature parsing and diagnostics are unchanged.

Focused parity covers truncated, parenthesized and bare signatures, mutable
references, duplicate declarations, misses, changed sources, CRLF, NUL, Unicode
and compilation reset. A warm 3,000-token lookup takes 44 instructions versus
63,051 for the scan (`/private/tmp/oxide-parameter-tail-reset-test.log`).

The full 133-source package build passes
(`/private/tmp/oxide-parameter-tail-build.log`). The fresh self-hosted regression
now checks both the combined entrypoint (49,901,898 instructions) and the full
HTTP application (21,843,638 instructions), independently under the unchanged
50-million limit (`/private/tmp/oxide-parameter-tail-both-bootstrap-gates.log`).
All 88 script unit tests pass (`/private/tmp/oxide-parameter-tail-script-tests.log`).
The full engine/CLI suite passes 403 engine tests and 64 CLI tests, with two
ignored diagnostics (`/private/tmp/oxide-parameter-tail-engine-suite.log`).
Release verification passes 320 package checks, exact compiler/package artifact
reproduction, benchmarks and isolated installed-launcher execution,
self-reproduction and host ABI checks (`/private/tmp/oxide-parameter-tail-release.log`).
The fresh compiled-host load check passes six requests with zero failures;
release audit passes after that refresh
(`/private/tmp/oxide-parameter-tail-{load,release-audit}.log`). The temporary
port-3000 listener is stopped. These host-release gates do not establish native
compiler-image, production or zero-Rust readiness.

Native bootstrap verification does **not** pass for this compiler state. After
refreshing both C seeds, it rejects combined-entry compilation at the unchanged
80-million-instruction compiler profile
(`/private/tmp/oxide-parameter-tail-native-bootstrap.err`). A separate diagnostic
binary reproduces the exact artifact at 80,047,811 charged instructions
(`/private/tmp/oxide-parameter-tail-native-combined-cost.json`). Its expanded
diagnostic budget is not acceptance and no fresh image was exported. The next
native target is removing redundant lookup-loop work; production quotas remain
unchanged. Earlier native image reports do not verify this compiler revision.

### Fresh Combined Bootstrap Budget Gate Restored

Profiling the freshly self-hosted combined entrypoint measured 50,005,508
instructions, including 2,506,815 in imported `main` stripping. Moving its
skip bookkeeping into the `fn` branch preserves nested declarations and avoids
that work on ordinary tokens. No production quota changed.

The fresh combined-entry regression now passes at **49,787,619 instructions**
(`/private/tmp/oxide-library-main-combined-gate.log`). A direct old/new scan test
passes 72 token comparisons including CRLF, truncated declarations, multiple
top-level mains and nested mains. Its 3,000-token fixture drops from 105,200 to
96,195 instructions (`/private/tmp/oxide-library-main-parity-cost.log`). Existing
normalization and arity-memo tests also pass.

The full package still exceeds the 50-million-instruction cap on the expanded
HTTP application (`/private/tmp/oxide-library-main-package-build.log`). Release
audit rejects eight stale-evidence checks
(`/private/tmp/oxide-library-main-release-audit.log`). Full release/install and
fresh native-image bootstrap acceptance have not been rerun successfully.
The next compiler target is the actual HTTP application, not another quota or
fixture change. The production-readiness and zero-Rust goal remains incomplete.

The existing ignored diagnostic profiler now accepts `OOX_COMPILER_PROFILE_INPUT`
to profile the real failing fixture. With that input it completes at 50,300,437
instructions (`/private/tmp/oxide-library-main-application-profile.log`). Parameter
name/type scans each account for 9,869,596 exclusive instructions, and their
`hasNextLookupToken` helper accounts for another 11,500,695. Reducing those
repeated scans is the next measured target. The diagnostic's expanded budget is
not production acceptance; package and release limits remain unchanged.

### Compiler Arity Lookup: Budget Gate Still Open

The language compiler now memoizes exact and transient arity lookups separately,
including misses. Each memo is checked against its bucket's current contents;
bucket mutation, transient precedence and compilation reset retain their prior
semantics. A first-record fast path avoids memo overhead for singleton buckets.
The original cursor scan remains the reference and fallback for line-breaking
keys. No compiler or runtime quota was increased.

Focused bootstrap-VM parity covers empty and unterminated records, duplicate
selectors, CRLF, embedded NUL and Unicode. A warm lookup at the end of a
300-record bucket uses 189 instructions versus 5,707 for the reference scan
(`/private/tmp/oxide-arity-first-record-test.log`). This measurement establishes
a local improvement, not whole-program compilation acceptance.

The fresh package build passes the combined native entrypoint but still exceeds
50,000,000 instructions while compiling `runtime/http-application-driver.oox`
(`/private/tmp/oxide-arity-first-record-build.log`). Release audit still rejects
eight stale-evidence checks (`/private/tmp/oxide-arity-first-record-release-audit.log`).
Full release/install and native bootstrap verification must be rerun after a
successful package build. The release and zero-Rust gates remain open.

The compiler-filtered engine regression run finishes with 116 passes, one failure
and two ignored diagnostics (`/private/tmp/oxide-arity-compiler-regressions.log`).
The failure is `compiler_combined_entry_compiles_within_package_instruction_budget`:
its freshly self-hosted compiler exceeds the same cap during debug-line mapping.
Thus the package build's combined-entry result does not establish acceptance of
that stricter bootstrap path. Both compilation gates still need work.

### Native Request Form Compatibility: Release Gate Open

`HttpApplicationRequest` now owns the legacy-shaped `form:` String selector,
alongside unchanged strict `form:bytes:`. `formValue:bytes:` exposes explicit
byte admission and zero/one presence counts. Missing fields and admission errors
collapse to an empty String only in the legacy-shaped wrapper. Compatibility
lookup ignores media metadata and keeps the first duplicate.

Inspection of Rust `read_http_request` exposed an important boundary: raw body
UTF-8 is normalized before percent decoding. `HttpLegacyUrlCodec.requestField:name:`
now reproduces that order with a detached `HttpBodyOctets.lossySnapshot`. A raw
C3 byte followed by `%A9` gives two replacements, not an accented character.
Scratch storage is bounded by three times the checked raw count, and original
body records remain unchanged. `lossyUtf8` now reuses normalization plus strict
decoding instead of duplicating its UTF-8 classifier; storage diagnostics retain
their offsets. All existing runtime/compiler quotas are unchanged.

Focused source/VM request and strict/legacy harnesses pass (six checks); the Rust
differential tests pass 264 raw-body cases and the previous URL/form corpus.
All 133 package sources typecheck and all 88 script unit tests pass. Objective
Oxide formatting and diff checks pass. The full engine/CLI suites were not rerun.
The full application source/bootstrap-VM harness also passes two checks in
`/private/tmp/oxide-request-form-application-gate.log`. Those VM tests use
host-generated bytecode; they are not proof that the persisted `.oox` compiler
can emit the same large import surface under its package-build instruction cap.

Final native evidence passes all 547 compatibility cases (including 264 raw-body
normalization cases), 278 strict-form cases, both admission harnesses and all six
HTTP regression corpora normally and under ASan/UBSan. The expanded TCP corpus
passes 23 compatibility cases, 69 routing cases and 276-request default/service
sequences, including sanitizer runs, signal drain and listener rebinding.
No Rust launcher is used for those native checks; no temporary port-3000 listener
remains. Accepted current-source reports are
`/private/tmp/oxide-request-form-corpus-accepted.json`,
`/private/tmp/oxide-request-form-tcp-shared.json`,
`/private/tmp/oxide-request-form-strict-shared.json` and
`/private/tmp/oxide-request-form-framing-shared.json`. Focused source/VM and Rust
parity logs are `/private/tmp/oxide-request-form-harness-shared.log` and
`/private/tmp/oxide-request-form-{rust-parity-final,url-parity-final}.log`.

Release is **not accepted** for this state. The initial overlapping attempt
passed 320 checks but rejected stale body-framing artifacts after the boundary
fix (`/private/tmp/oxide-request-form-release.log`). A fresh attempt then failed
at package build because the expanded `runtime/http-application-driver.oox`
exceeds the unchanged 50,000,000-instruction bootstrap compiler budget
(`/private/tmp/oxide-request-form-release-final.log`). Consolidating UTF-8 code
preserved parity but did not eliminate that build failure
(`/private/tmp/oxide-request-form-shared-build.log`).
Direct final-source `vm-artifact runtime/http-application-driver.oox` reproduces
the same 50-million-instruction failure during message-arity validation in
`/private/tmp/oxide-request-form-artifact-gate.log`. This is the persisted
language compiler path used by package build, not the host-generated VM harness.
The fresh release audit rejects old 132-source release/install/benchmark/load
evidence with eight failures
(`/private/tmp/oxide-request-form-release-audit.log`); none is current acceptance.
Next is profiling and reducing compiler work for this real expanded import
surface, then rebuilding/reverifying the full release without raising quotas or
removing its fixture. The actual Rust-owned `Request` type, production
`Api`/`Response`, package execution and AI/job provider migration remain open.

### Legacy URL Compatibility Core

The separate language-owned `HttpLegacyUrlCodec` now implements bytewise
percent decoding, literal malformed escapes, plus-to-space conversion, lossy
UTF-8 by maximal invalid subpart, and first-match form lookup. Encoded byte
budgets and storage diagnostics are checked before lookup; zero and minimum
integer budget cases are explicit. Strict native forms retain their existing
media/charset, escape, UTF-8 and duplicate rejection policies. Both codecs share
the small hex primitive in `runtime/http-url-encoding.oox`.

The focused engine differential test compares source and bootstrap VM results
directly with the existing Rust `url_decode` and `form_value` helpers. Native
verification passes 283 compatibility cases and 278 strict-form regression cases
in bounded batches, normally and under ASan/UBSan, with unchanged runtime quotas.
Both packaged admission harnesses pass in source/VM and natively. All 132 package
sources typecheck, all 87 script unit tests pass, and all six native HTTP corpora
pass normally and under sanitizers. The framing verifier now admits supported
version-3 images as well as version 2; an earlier attempt rejected version 3
before compiling, rather than finding a runtime failure.

Reports are `/private/tmp/oxide-legacy-url-native-final.json`,
`/private/tmp/oxide-legacy-url-strict-native.json`,
`/private/tmp/oxide-legacy-url-framing-final.json`, and
`/private/tmp/oxide-legacy-url-{harness-final,scripts-final,typecheck-final}.log`.
The native compiler image is `build/install/native-http-form-2026-10-05`.
Fresh TCP regression evidence in `/private/tmp/oxide-legacy-url-tcp.json`
passes 184-request default/service sequences, sanitizer checks, shutdown drain
and listener rebinding. The compiled-host load check passes six requests with
zero failures; its temporary listener is stopped and port 3000 is clear.
`/private/tmp/oxide-legacy-url-load.log` is the current load evidence.
Fresh release verification passes all 318 package checks, exact compiler and
package-bytecode reproduction, and isolated installed-launcher execution,
self-reproduction and host ABI verification. Its benchmark covers 132 sources
and 955,095 bytes. The log is `/private/tmp/oxide-legacy-url-release.log`.
The refreshed audit in `/private/tmp/oxide-legacy-url-release-audit.log` passes
with zero failures. Objective Oxide formatting and diff checks pass.
See [the compatibility contract](http-form.md#migration-boundary).
This core is not yet wired into native request handlers or the old
Rust-backed `Request.form:` surface. Existing `Api`, package execution,
AI/job providers, physical/Linux and production deployment gates remain open.
The full engine/CLI suites were not rerun. Workspace-wide Rust formatting has
existing unrelated differences; no broad formatting rewrite was applied.
Production readiness and the actual zero-Rust end state remain unproven.

### Native Form Decoding

`runtime/http-form.oox` and native request selector `form:bytes:` now own bounded
form-body decoding, with explicit media/charset admission, encoded-byte and pair
limits, strict percent/UTF-8 handling, duplicate-aware lookup and atomic failure.
Alternating raw name/value token entries preserve NUL and newline data without
serialization ambiguity or unsupported native `Json.parse`. Missing fields and
present empty fields are distinct. The contract and remaining legacy compatibility
decision are documented in [native HTTP forms](http-form.md).

The focused source/bootstrap-VM harness passes and all 129 package sources
typecheck. All 87 script tests and 20 fresh exact native bootstrap stages pass.
The 278-case native corpus covers every single percent-encoded octet, Unicode,
controls, malformed/incomplete decoding and repeated lookup under ASan/UBSan.
An initial monolithic corpus hit the unchanged compiler instruction ceiling;
nine bounded compilation batches retain all cases without raising quotas.
An early native attempt exposed unsupported `Json.parse`; that dependency was
removed instead of adding a Rust fallback. An overlapping release attempt passed
316 checks but rejected stale artifacts after the source fix; its failed log is
retained separately as `/private/tmp/oxide-http-form-release.log`.

This is the explicit strict native request contract, not migration of Rust-backed
`Request.form:` semantics: the latter still returns the first duplicate, treats
malformed percent escapes literally and uses lossy UTF-8. Existing `Api`, AI/job,
package launcher, physical/Linux and production-provider gates remain open.

Accepted evidence uses image `build/install/native-http-form-2026-10-05`.
`/private/tmp/oxide-http-form-corpus-accepted.json` also verifies the packaged
profile harness natively; the form source hash is
`3bbc991d7cda3f186a793de224dc8c1fdc783ca4946250cdd18749cc9a85b734`.
`/private/tmp/oxide-http-form-tcp-accepted.json` passes nine form wire cases,
including raw UTF-8, and 184-request sequences in default/service profiles,
normally and under ASan/UBSan. Final release passes all 316 package checks,
exact compiler/package-bytecode reproduction, isolated installed-launcher
execution/self-reproduction and host ABI verification. The benchmark covers
129 sources and 943,345 bytes. Final logs are
`/private/tmp/oxide-http-form-release-final.log` and
`/private/tmp/oxide-http-form-audit-final.log`; the audit has zero failures.
Fresh compiled-host load completes six requests with no failures; its temporary
listener is stopped and port 3000 is clear. Formatting and diff checks pass.
The full engine/CLI suites were not rerun for these library/fixture changes;
focused source/VM harnesses, native corpus/TCP checks and package/release suites
are the current-turn evidence. Full production readiness remains unproven.

### Native Source Serve Entrypoint

Version-3 native compiler images expose `serve`, which runs checked native
source-to-bytecode and bytecode-to-C stages, links a private executable and
selects the service profile for that executable only. A separate application
grant boundary requires exactly one listener and rejects profile overrides.
Compiler grants never leak into application grants. Launcher interruption sends
SIGTERM to the child, waits for exit, removes scratch, and returns 130/143 for
incoming SIGINT/SIGTERM. Normalizing cancellation avoids a POSIX background
child's inherited ignored SIGINT before native signal-handler installation.
Version-1/2 image validation remains supported without advertising `serve`.

The packaged `runtime/native-server.oox` uses `HttpServer`, callable routes,
bounded framing and explicit listener admission. This native source-serving
contract is separate from the manifest's existing Rust-owned `Api` application;
there is no Rust fallback, automatic package/import discovery or AI/job provider
migration. See [the command and explicit-grant recipe](native-c-backend.md#native-serve-command).

Image `build/install/native-serve-2026-10-05` passes all 20 exact native bootstrap
stages and relocated image command/self-build checks. All 87 script tests pass,
including compiler/application grant separation, listener preflight, service
profile selection, signal normalization, application reaping and scratch removal.
All 127 package sources typecheck. The existing compiled host's six-request
regression passes with zero failures, and the temporary listener is stopped.
Reports are `/private/tmp/oxide-native-serve-{bootstrap,image}.json`,
`/private/tmp/oxide-native-serve-scripts-final.log` and
`/private/tmp/oxide-native-serve-load.log`. Full production readiness, Linux,
physical acceptance and the remaining Rust-owned provider migration are open.

Final relocated TCP verification checks exact root/JSON health/HEAD/404 responses
through native `serve`, incoming launcher SIGINT/SIGTERM shutdown and listener
rebinding. Non-server and legacy `Api` applications fail closed without executing
their main or opening a listener; no Rust fallback is used. Existing bounded
148-request lifecycle, direct-service drain and sanitizer regressions pass.
Evidence is `/private/tmp/oxide-native-serve-tcp-final.json`; its packaged server
source hash is `8deffcda9da4fd1045638156c78d175ba5532f4d345d78d03ee2d83b9e488f28`.
Release passes all 314 package checks, exact artifact reproduction, isolated
installed-launcher execution/self-reproduction and host ABI verification. The
benchmark covers 127 sources and 932,472 bytes. Final release/audit logs are
`/private/tmp/oxide-native-serve-release.log` and
`/private/tmp/oxide-native-serve-audit-final.log`; the audit has zero failures.
Formatting and diff checks pass. Full engine/CLI suites were not rerun for these
launcher, image, example and verifier changes; package and native image/TCP
checks are the current-turn evidence. The version-3 image remains separate from
the Rust-backed installed package launcher.

### Native Service Stop And Assembly Lifetime

The explicit native service profile now handles SIGINT/SIGTERM by setting a
signal-safe flag, draining the active exchange within its original bounds, and
closing the listener at the next closed-handle accept. `HttpServer` returns
reason `stopped` without an idle-timeout increment. Default/compiler signal
dispositions remain unchanged. This is not production `serve` migration,
forced escalation, concurrency, fatal-resource recovery or indefinite acceptance.

Combined compiler lowering initially failed arena fragmentation with roughly
14 MiB free but no contiguous 2 MiB block. Returning generation fragments before
final assembly, releasing borrowed generation metadata and transferring literal
and body fragments directly avoids the intermediate flattened copies. No quota
was raised. Image `build/install/native-service-stop-fragments-2026-10-05` passes
all 20 exact native bootstrap stages, including two combined-entry generations;
the combined artifact is 748,754 bytes.

Fresh evidence in `/private/tmp/oxide-service-stop-fragments-` reports includes
`bootstrap.json`, `image.json`, `framing.json` and `tcp.json`. Real idle and active
SIGINT/SIGTERM shutdown, active draining under ASan/UBSan, exact listener rebinding
and default-profile signal exits pass. The acceptance marker is injected only
into the draining test's generated C to synchronize signal delivery after accept;
its hash is separate from the uninstrumented idle fixture and bootstrap seeds.
All six HTTP corpora pass sanitizers, the library's 148-request sequences pass,
all 81 script tests pass, and the focused native backend test passes. All 126
sources typecheck. Six compiled-host requests pass with no failures; the temporary
host is stopped and port 3000 is clear. Full production readiness is not claimed.

Final release verification passes 314 package checks, exact compiler/package
artifact reproduction, isolated installed-launcher execution, self-reproduction
and host ABI verification. The benchmark records 126 sources and 931,249 bytes.
Logs are `/private/tmp/oxide-service-stop-fragments-release.log` and
`/private/tmp/oxide-service-stop-fragments-audit-final.log`; the final audit has
zero failures. An earlier audit while installation was still running rejected
the previous release's package digest and is retained separately as `audit.log`.
Formatting and diff checks pass. The full engine/CLI suites were not rerun for
this milestone; the focused native backend test and package suites are the
current-turn evidence. Linux and physical deployment acceptance remain open.

### Language-Owned HTTP Server Lifecycle

`runtime/http-server.oox` now owns sequential accept/exchange/close, pre-accept
router and transport/response profile admission, request and consecutive-idle
limits, and independent per-run result counters. Zero disables either limit;
negative limits return an admission error before accepting. Accepted connections
are closed after both successful writes and normal transport failures. The
application/transport move into the server rather than remaining caller-owned.
See [the lifecycle contract](native-http-application.md#language-owned-server-loop).

The new source/bootstrap-VM admission harness and package typechecking pass.
Minimum signed integers in request/idle and response body/header limits return
admission errors without negation overflow. The native verifier compiles the
library through image `build/install/native-service-epoch-final-2026-10-05` and
passes admission in both profiles, 148 requests per profile normally and under
ASan/UBSan, 148 unlimited-request-count exchanges ending at an explicit idle
limit, two-idle termination and read-timeout recovery followed by a successful
exchange. Its server source fingerprint at that milestone was:
`81358c7301388f1c1a1b4f823131409eb2c02012863aa7df7425d7d5b28ef501`.
All 80 script tests, 20 exact native bootstrap stages and six compiled-host
requests pass. The temporary host is stopped and port 3000 is clear. Evidence
is in `/private/tmp/oxide-http-server-{tcp-final,bootstrap}.json` and
`/private/tmp/oxide-http-server-{scripts-final,typecheck-final,load-final}.log`.
Two in-flight release attempts rejected stale bytecode after boundary fixes;
the final immutable-source release passes all 314 package checks, exact
compiler/package artifact reproduction, isolated installed-launcher execution,
self-reproduction and host ABI verification. Its benchmark covers 126 sources
and 929,370 bytes. The refreshed release audit passes current source/artifact
digests. Final release/audit logs are
`/private/tmp/oxide-http-server-release-accepted.log` and
`/private/tmp/oxide-http-server-audit-final.log`.
At that milestone, signal-driven shutdown, production `serve` migration, concurrency,
process-fatal resource recovery and indefinite-lifetime acceptance remain open.

### Native Service Request Epochs

An explicit server-only `service` profile renews execution, stdout and TCP-byte
accounting at closed-handle accept boundaries and performs root-preserving
collection charged to the new epoch. Default/compiler profiles and all quota
sizes remain unchanged. See [the contract](native-c-backend.md#service-request-epochs).
The focused native engine regression passes unchanged-limit checks, live-root
preservation and reclamation over 32 MiB of transient allocation within the
16 MiB arena. The package build passes 124 sources and all 79 script tests pass.

Initial exact bootstrap verification failed with string arena exhaustion while
emitting the combined native entry. Releasing final fragment roots alone did not
fix it. A diagnostic build found a 1,990,195-byte allocation with 13,220,654 bytes
free but a largest free block of only 1,898,961 bytes. The emitter now releases
the normalization buffer immediately after joining it, avoiding obsolete roots
that fragment the fixed arena. No allocation or instruction quotas were raised.

Final formatted-source image `build/install/native-service-epoch-final-2026-10-05` passes all 20
exact bootstrap stages and two combined-entry generations. Its entry artifact
is 746,730 bytes. Real TCP verification passes 148 same-process requests in each
profile, normally and under ASan/UBSan. Service mode transfers 16,777,217 bytes
across three connections while default mode still rejects the third write at
its unchanged cumulative ceiling. Both profiles reject an open-handle second
accept, double close and stale handles. All six native HTTP corpora pass normally
and under sanitizers. Reports are retained in
`/private/tmp/oxide-service-epoch-{bootstrap,tcp,framing,image}-final.json`.
The backend source fingerprint is
`cd589a8705914530796b0440b17abe9d1f47aa7ce299dba96a0a7b9a01b5ae68`.
Relocated native commands and installed self-build pass with an empty environment.
The final focused native engine regression and all 79 script tests pass. The
preceding full two-thread engine run passed 398 engine and 64 CLI tests, with
two ignored; the normalization-root change is subsequently covered by the
focused test, exact bootstrap and package checks, not that earlier full run.
All 312 final package checks and the six-request compiled-host load test pass;
the temporary host is stopped and port 3000 is clear. Final package release
verification passes exact compiler/package artifact reproduction, a 124-source
benchmark totaling 923,927 bytes, isolated installed-launcher execution,
self-reproduction and host ABI checks. The refreshed release audit passes all
current digest checks. Release/load logs are retained in
`/private/tmp/oxide-service-epoch-{release,load,audit}-final.log`.
This does not prove production serving, graceful shutdown, concurrency,
resource-fault recovery or indefinite operation.

### Class-Scoped Self Selector Arity

The compiler now checks `self` message arity against the current class's complete
declarations, including later methods, rather than whichever unrelated class
published a matching selector first. The prepass reuses the existing signature
parser, streams declarations, and retains initializer tokens for subsequent
emission. Exact selectors use direct class-local lookup; missing-argument prefix
diagnostics search only that class. Calls on ordinary local/field receivers still
use the older global lookup and remain a separate compiler gate.

The old native field-inference image rejects the positive regression with
`message parse expects 1 arguments, got 0`. Source/executable-compiler harnesses
now execute forward zero-argument and labelled calls, nested initializer calls,
and separate class scopes. A negative fixture rejects a missing argument even
when another class supplies a zero-argument selector. Native installed-image
verification includes both fixtures.

Initial implementations failed the existing 50-million-instruction combined
compiler budget and class-collection cost test. The final implementation fuses
signature indexing with initializer collection and avoids eagerly indexing
selector prefixes. The class-collection ceiling remains unchanged and passes;
the final package build passes all 124 sources. On 2026-10-05, fresh image
`build/install/native-self-selector-direct-2026-10-05` passes all 20 bootstrap
stages, exact native-entry regeneration and relocated installed-command checks.
Its portable entry is 746,090 bytes. The compiler source hash in the report
matches the current source. All six native HTTP corpora pass normally and under
ASan/UBSan; TCP checks pass 57 transactions and 148 same-process requests per
build. All 79 script tests and 312 package checks pass. Reports are retained in
`/private/tmp/oxide-self-selector-{bootstrap-direct,image,framing,tcp}.json`.

The fully parallel engine suite passed 397 tests but its lexer-child check hit
the unchanged 180-second deadline while other verification was running. The
same check passed unchanged in isolation (96.92 seconds). The full rerun with
two test threads passes 398 engine tests and 64 CLI tests, with two existing
ignored diagnostics and unchanged per-test resource limits. This is not evidence
that the earlier fully parallel deadline failure has been eliminated.

Final release verification passes 124-source typechecking, exact compiler/package
artifact reproduction, benchmarks over 923,308 source bytes, and isolated
installed-launcher execution, self-reproduction and host ABI verification.
Release audit passes. Six refreshed compiled-host requests pass with hydration
skipped; the temporary host was stopped and port 3000 is clear. Logs are retained
in `/private/tmp/oxide-self-selector-{release,audit,load}.log`. This does not
complete ordinary receiver typing, production serving/provider migration,
long-lived resource reclamation or physical/Linux acceptance.

### Class-Scoped Argument Field Types

On 2026-10-05, the compiler now resolves dotted argument fields against their
declaring class rather than reporting the local receiver's class. Focused
fixtures cover function-returned objects, nested fields, same-named fields in
unrelated classes, a local field alias, and rejection of a Number passed to
`String.isEmpty`. The previous native image rejects the positive fixture; the
fresh `build/install/native-field-inference-2026-10-05` image executes it and
rejects the negative fixture with the expected type diagnostic.

All five focused checks, 309 package checks, 398 engine tests and 64 CLI tests
pass, with two existing ignored diagnostics. All 79 script tests pass. Fresh
native bootstrap passes all 20 stages, including exact regeneration of two
entry generations. Relocated installed native commands and all six native HTTP
corpora pass; normal/sanitized TCP checks also pass. Reports are retained in
`/private/tmp/oxide-field-inference-{bootstrap,image,framing,tcp}.json`.

Final release verification passes 123-source typechecking, exact compiler/package
artifact reproduction, benchmarking over 916,858 source bytes, and isolated
installed-launcher execution, self-reproduction and host ABI checks. Release
audit and diff checks pass. Six refreshed compiled-host requests pass with model
hydration skipped; the temporary host was stopped and port 3000 is clear.
The release log is `/private/tmp/oxide-field-inference-release.log`.

This covers declared field paths on inferred locals, not complete generic,
return-expression or arbitrary alias inference. Class-scoped selector arity,
production server/provider migration, long-lived resource reclamation and
physical/Linux acceptance remain open. Full production readiness is not claimed.

### Bounded Content-Type Metadata

Native requests now expose language-owned `contentType` metadata and an explicit
`utf8Error` admission helper. Type/subtype and parameter names are normalized;
quoted values are unescaped without changing their case. Duplicate header fields
and parameter names remain errors. Missing fields differ from empty fields.
Construction is bounded to 1,024 characters and 32 parameters and publishes no
partial essence/parameters on error. See
[the contract](native-http-application.md#content-type-metadata).

On 2026-10-05, source/VM fixtures pass. Normal/ASan/UBSan corpora pass 36
grammar/budget vectors and 256 quoted codepoints. Native TCP passes 57 wire
transactions, 37 routing cases, five Content-Type handler cases and 148
same-process requests per build. Reports/source hashes are retained in
`/private/tmp/oxide-media-type-{framing,tcp}-final.json`; both reports' source
hashes match current files. All 79 script tests and the full
parallel 398-engine/64-CLI suite pass, with two existing ignored diagnostics.

Integration exposed two compiler limitations. The field-argument defect is
fixed by the subsequent class-scoped milestone above, and the metadata fixture
again exercises `String.isEmpty` on result fields. Selector arity lookup can
still choose an unrelated class's `parse` signature; the internal parser uses
the distinct `parseMediaType` selector. The subsequent self-selector milestone
above fixes this for `self` sends; ordinary local/field receiver lookup remains
open.
The native verifier now gives installed-command compilation its own bounded
startup deadline, then retains the 15-second socket-test deadline. The parameter
oracle uses the language JSON encoder's canonical key order. A stale driver
artifact caused an exact-reproduction failure after a source-order edit; a fresh
release run rebuilt it and passed exact reproduction without relaxing checks.

Final release verification passes 306 package checks, 122-source typechecking,
exact compiler/package artifact reproduction, benchmarking over 913,951 source
bytes and isolated launcher/self-reproduction/host ABI checks. Release audit,
language formatting and `git diff --check` pass. Six refreshed compiled-host HTTP
requests pass with model hydration skipped; the host was stopped and port 3000
is clear. Logs are retained in
`/private/tmp/oxide-media-type-{cargo,scripts-final,release-final,audit,load}.log`.

Automatic payload policy/decompression, JSON/form/cookie parsing, production
server/provider migration, indefinite resource recovery and physical/Linux
acceptance remain open. This is not production-readiness acceptance.

### Reusable Language-Owned HTTP Transport

The one-shot native driver now uses `runtime/http-transport.oox` rather than
embedding its read/framing/dispatch/write loop. `HttpTransport.exchange` keeps
request/response state inside a call and returns an independent small result
with admitted body bytes, write outcome and transport error. The caller owns
and closes the handle; the API never retries a failed/possibly partial write.
See [the contract](native-http-application.md#reusable-connection-exchange).

On 2026-10-05, source/bootstrap VM fixtures verify profile fields and detached
results. Current native sources pass 52 wire transactions, explicit output-limit
write-failure reporting, peer-reset recovery, and 128 requests in one process,
normally and under ASan/UBSan. The report and source/C hashes are retained in
`/private/tmp/oxide-transport-api-final.json`. The full parallel suite passes
398 engine and 64 CLI tests, with two existing ignored diagnostics. All 77 script
tests pass. Release verification passes 304 package checks, 120-source
typechecking, exact compiler/package artifact reproduction, benchmarking over
904,343 source bytes and isolated installed-launcher/self-reproduction/host ABI
checks. The fresh release audit, language formatting and `git diff --check` pass.
The audit initially rejected stale load-report source identity; six refreshed
compiled-host requests pass with hydration skipped. The server was stopped and
port 3000 is clear before the successful audit rerun.
Logs are retained in `/private/tmp/oxide-transport-api-{cargo,scripts,release,audit}.log`.
This moves connection policy into reusable language code; it does
not add immediate request reclamation, reset execution budgets, replace the
production server/providers, or prove indefinite/cross-platform operation.

### Same-Process Native HTTP Regression

On 2026-10-05, the native TCP verifier passes 128 sequential requests against
one process/listener with router initialization outside the connection loop,
normally and under ASan/UBSan. Four passes over the 32-case wire corpus cover
valid requests following rejected targets, malformed UTF-8 and ambiguous
headers, alongside binary payloads, methods and routing. Every response is
byte-exact; all writes/closes and clean termination are asserted. Source and
generated C hashes are retained in `/private/tmp/oxide-repeated-http.json`.
All 77 script tests pass, including fixture-generation invariants.
Release verification also passes 302 package checks, 118-source typechecking,
exact compiler/package artifact reproduction, benchmarking and isolated
installed-launcher/self-reproduction checks. The fresh release audit and
`git diff --check` pass. Logs are retained in
`/private/tmp/oxide-repeated-http-{scripts,release,audit}.log`.

This adds lifecycle regression evidence, not a production server implementation.
The shipped transport driver is still one-shot. Per-request reclamation,
indefinite execution/resource budget policy, concurrency, shutdown and provider
migration remain open; this does not complete zero-Rust acceptance.

### Language-Owned Header Queries

Native application requests now expose duplicate-preserving `headers` queries
and ambiguity-reporting singleton `header` queries, with case-insensitive names,
OWS trimming, count-based missing/empty distinction and detached results. Raw
retained fields are unchanged. Malformed stored fields fail without partial
matches. See [the contract](native-http-application.md#header-queries).

Real native handler testing also exposed a compiler defect: nested call argument
emission preferred a global function name over an identically named local or
parameter. The emitter now delegates bare identifiers to the existing local-first
`bytecodePush` lookup. A regression covers nested static calls, parameters, local
values and constructor parameters. This fixes the actual compiler path rather
than renaming the HTTP handler to evade the collision.

On 2026-10-05, source/VM header, request-snapshot and shadowing harnesses pass.
The old native image fails the isolated shadowing regression; fresh image
`build/install/native-header-query-2026-10-05` passes it and all 20 bootstrap
stages, exact regeneration, relocation and installed command self-build. Its
portable combined entry is 735,004 bytes. Stale C seeds were detected by exact
bootstrap comparison and regenerated from fresh bytecode with the previously
verified native backend before rerunning; no reproduction assertion was relaxed.

Normal/ASan/UBSan corpora pass 33 header vectors and all 256 query codepoints,
alongside existing framing/response/routing/UTF-8 checks. Native TCP passes
51 transactions and 32 routing cases, including five header-query cases per
build. Reports are retained in `build/native-header-query-{bootstrap,image,tcp,framing}.json`;
their compiler/backend/HTTP source hashes match current files. The full parallel
suite passes 398 engine and 64 CLI tests (two existing ignored diagnostics), and
all 76 script tests pass. Release verification passes 302 package checks,
118-source typechecking, exact artifact reproduction, benchmarking over 902,878
source bytes and isolated launcher/self-reproduction/host ABI checks. Release
audit, language formatting and `git diff --check` pass. Six compiled host HTTP
requests pass with hydration skipped; the listener was stopped and port 3000 is
clear. Repository-wide Rust formatting differences remain as previously noted.

Content-type/form/cookie parsing, provider/production
server migration, resource recovery and physical/cross-platform acceptance remain
open. This is not production-readiness acceptance.

### Detached Worker Generation Fencing

Persisted bootstrap jobs now carry a private random 128-bit generation token.
Worker claim, progress and completion compare it under the existing process and
file admission locks before changing persisted state. A delayed worker cannot
claim or complete a replacement job just because cleanup reused its numeric ID;
matching creation timestamps and names are not sufficient identity. Public job
JSON remains unchanged. Older files without a token still load and round-trip;
newly admitted workers always receive a token. Persistence uses structured JSON
encoding. The shared-store async/durable example tests also take the existing
test-store lock.

A deterministic regression failed before fencing and passes afterward. It
forces same-ID, same-name, same-timestamp replacement and covers stale claim,
progress and failure completion, followed by successful current-worker updates.
This proves the stale-worker defect, not the exact cause of the historical
parallel model-provider failure. Two full parallel runs passed; the final run
includes 398 engine and 64 CLI tests with two existing ignored diagnostics and
the native compiler/sanitizer fixture. All 74 script tests pass. Legacy-file
compatibility is covered separately and in the final suite. On 2026-10-05,
release verification passes 298 package checks, 115-source typechecking, exact
artifact reproduction, benchmarking over 892,038 source bytes and isolated
launcher execution/self-reproduction/host ABI checks. Release audit and
`git diff --check` pass. Verification logs are retained as
`/private/tmp/oxide-worker-generation-{final-parallel,scripts,release,audit}.log`.
Rust formatting checks still report pre-existing
repository-wide differences; no unrelated formatting rewrite was made.
It does not migrate providers into language code, make
numeric IDs globally unique, fence external provider side effects, or complete
the zero-Rust production gate.

### Strict Native Body Text Decoding

`HttpBodyOctets.utf8` now decodes numeric payload records in language code and
returns an independent value/error/detection-offset object. It preserves NUL,
BOM and valid Unicode scalars without normalization or replacement characters,
rejects malformed/overlong/surrogate/out-of-range sequences, and never returns
partial text on failure. Payload records/counts/errors remain unchanged. The
demo native handler echoes valid text and returns 400 for explicit decode errors;
binary handlers are unaffected. See
[the decoding contract](native-http-application.md#explicit-utf-8-decoding).

Source/VM fixtures pass 26 decoding boundary/failure/repeat checks plus storage
error propagation. A separate corpus includes 37 vectors and all 256 single-byte
inputs, with vector admission cross-checked by Node's strict TextDecoder.
On 2026-10-05, native normal/ASan/UBSan checks pass all 37 vectors and 256
single-octet inputs. Native TCP passes seven text-handler cases per build,
46 transactions and 27 routing cases, retaining binary-body behavior and explicit
400 decode failures. The full serial suite passes 396 engine and 64 CLI tests
(two existing ignored diagnostics), and all 74 script tests pass. Release
verification passes 298 package checks, 115-source typechecking, exact artifact
reproduction, benchmarking over 892,038 source bytes and isolated launcher
execution/self-reproduction/host ABI checks. Release audit and six compiled host
HTTP requests pass with hydration skipped; the listener was stopped.
Reports are retained in `build/native-body-utf8-{tcp,framing}.json`;
these compile current HTTP sources with the accepted admission image, whose
compiler/backend sources are unchanged.
This does not add packed bytes, generic Result runtime parity, content-type/form
parsing, request recovery/resource scopes, production server migration or AI
providers. Physical/cross-platform acceptance and the earlier parallel model-job
fixture failure remain open. Payload/admission evidence below is historical.

### Bounded Native Request Payloads

The language-owned HTTP framing path now retains admitted body octets, and
application handlers receive detached `HttpBodyOctets` snapshots. Numeric byte
access and JSON array encoding preserve all 256 values without assuming UTF-8.
Source/VM regressions cover snapshot isolation, empty/exact limits, wrong octets,
rejected lengths, bounds and sticky/post-completion errors. On 2026-10-05,
normal/ASan/UBSan native TCP checks verify all 256 octets through a handler,
39 transactions and 20 routing cases per build. Native framing verifies exact
retained bodies at 88 splits and 87 truncated prefixes. Reports are retained in
`build/native-body-retention-{tcp,framing}.json`. These compile the current HTTP
sources using the integrity-verified admission image; compiler/backend sources
are unchanged, so the image's 20-stage regeneration evidence remains applicable.
The full serial suite passes 396 engine and 64 CLI tests (two existing ignored
diagnostics), and all 72 script tests pass. Release verification passes 298
package checks, 115-source typechecking, exact compiler/package reproduction,
benchmarking over 884,050 source bytes, isolated installed-launcher execution,
self-reproduction and host ABI checks. Release audit and the six-request compiled
host HTTP smoke pass; model hydration was skipped and the listener was stopped.
The earlier parallel model-job fixture failure remains unresolved.

Storage uses the existing TokenBuffer's numeric records; indexed access is
linear, and snapshots/JSON allocate additional storage. Existing global native
resource exhaustion is still fatal. Packed byte buffers, text/form decoding,
binary responses and long-lived request resource scopes remain open, as do
production server and AI/provider migration, physical and cross-platform gates.
The verified admission results below precede these payload edits.

### HTTP Handler Signature Admission

`Function.signature` now provides a canonical, non-executing declaration query
in source, bootstrap VM and native lowering. Void `()` stays distinct from nominal
`Unit`; borrow markers and nested type spelling survive the query. Missing
bytecode metadata returns an empty string. Ordinary class message shadowing
remains intact; the query is not a capability-authentication mechanism.

The HTTP binder now requires exactly `&HttpApplicationRequest` and
`&mut HttpApplicationResponse`, in order, with void return before attaching a
callback. Rejection preserves route count, byte accounting and the previously
admitted callback, does not run the handler, and preserves sticky error behavior.
The transport returns with its diagnostic before port publication/`Tcp.accept`
when registration fails. The explicitly granted native OS listener may already
be opened during host initialization; this is not a pre-bind guard or structured
nonzero startup failure status.

Focused source/VM and native sanitizer tests cover metadata queries and admission;
six invalid declarations cover ownership, read-only response, order, arity,
return and nominal type. Compiler admission passes at 49,469,945 of the unchanged
50,000,000 instructions, emitting 735,680 bytes with absolute source/debug paths.
On 2026-10-05, the full serial Rust suite passes 396 engine and 64 CLI tests
(two existing opt-in diagnostics ignored). The earlier parallel run had one
model-job connection-refusal failure; an isolated rerun passes, but its cause is
not established and parallel-suite reliability remains unresolved. All 72 script
tests pass. Fresh image `build/install/native-handler-admission-2026-10-05`
passes all 20 exact native regeneration stages without invoking Rust; its
portable combined-entry artifact is 735,305 bytes. Physical resource acceptance
remains false. Relocated commands/self-build and normal/ASan/UBSan framing and
TCP checks pass. TCP verifies 38 transactions and 19 routing cases per build,
including rejection of an owning handler before language-level acceptance.
Reports are retained in `build/native-handler-admission-{bootstrap,image,framing,tcp}.json`.
Release verification passes 298 package checks, 115-source typechecking and
exact compiler/package bytecode reproduction. Benchmarking covers 878,609 source
bytes; isolated installed-launcher execution, self-reproduction and host ABI
checks pass. The final release audit and six-request compiled Rust-host HTTP
smoke pass with zero failures. Model hydration was skipped and the listener was
stopped. Preceding milestone results below are historical. See
[the application contract](native-http-application.md). Static typed inference,
mutable-alias/lifetime enforcement, ScalarVm indirect execution, full HTTP API
parity, body retention, request recovery, production listener and AI/provider
migration, physical resources and cross-platform acceptance remain open.

### Native Callable HTTP Handlers

The native transport's bounded router now retains function callbacks on route
entries and invokes them with `.oox` request/response objects. Transport policy
no longer dispatches application behavior through string comparisons. Complete,
error-free requests alone reach callbacks; HEAD/OPTIONS/405, malformed targets,
unbound routes and invalid profiles preserve explicit failure behavior.
Callbacks mutate status/body and the existing bounded response encoder.

The erased consuming invocation contract initially exposed a real response
ownership error. `invokeBorrowed` now supplies a checked non-consuming path:
the source checker borrows its arguments, while source/bytecode/native execution
reject owning targets before running their bodies. Native and VM calls require
declared metadata. This is not static callback inference or full alias/lifetime
checking. Registration-time signature validation is still open.

Combined-entry admission initially failed at the unchanged 50-million limit;
diagnostic profiling measured 50,091,368 instructions. Removing redundant lexer
checks for characters already proven to be single scalars restores admission
at 49,331,367 instructions, producing 733,840 bytes with absolute source/debug
paths. General symbol lookup retains exact membership/empty/multi-character
guards. Lexer regression cases retain punctuation, comment/arrow behavior and
rejection of standalone slash, dash and unknown symbols. The limit was not raised.

See [the application contract](native-http-application.md) for the source/VM,
native sanitizer and real-wire verification paths. Final verification on
2026-10-04 passes 395 engine tests (two existing opt-in diagnostics ignored),
64 CLI tests, 72 script tests, 115-source typechecking and 298 package checks.
Release reproduces compiler/package artifacts exactly, benchmarks 875,509 source
bytes and verifies isolated installed-launcher execution, self-reproduction and
host ABI. The six-request compiled Rust-host smoke and release audit pass;
model hydration was skipped and the listener was stopped.

The fresh image `build/install/native-http-handlers-2026-10-04` passes all 20
native regeneration stages, relocated commands/self-build, framing corpora and
ASan/UBSan. Live TCP verification passes 38 transactions, including 19 routing
wire cases in both normal and sanitized builds, callable POST request snapshots,
custom 201/header responses, peer recovery, deadlines and byte budgets. Reports
are retained in `build/native-http-handlers-{image,framing,tcp}.json` and the image
manifest. The portable combined-entry artifact is 733,465 bytes. No Rust
launcher participates in those native checks; physical acceptance remains false.

Preceding milestone evidence below is historical. Production `serve`, host
`Api`/`Request`/`Response` parity, request
body retention, URI decoding, per-request recovery/resource scopes, AI/provider
removal and cross-platform/physical acceptance remain open.

### Declared Callback Signatures

Named free-function bytecode now retains canonical declared parameter and return
types in a two-field JSON `signature` record. Source callback invocation and the
bootstrap VM reject mismatched arguments before body execution and mismatched
results before returning to the caller. Native lowering emits entry and return
guards, including exact nominal class checks, and rejects unsupported native
signature types. Legacy unannotated bytecode retains its previous behavior.
ScalarVm stores, validates and accounts for metadata; indirect execution there
remains open. Static `Function` results are still erased to `Object`.
Omitted returns use `()` so a nominal class named `Unit` remains distinct;
source, bytecode and native regressions cover both valid returns and rejection
of void where the class is required. Bare Result values remain supported, and
the bootstrap guards support recursive Result payloads and string-valued Job
handles. Other parameterized class/provider guards still require reification.

The new metadata initially pushed combined-entry compilation to 50,695,096
instructions at the unchanged 50-million acceptance limit. Symbol lookup and
mutually exclusive argument dispatch were optimized without increasing
quotas. The final fixed-budget regression passes at 49,919,890 instructions,
producing 731,957 bytes with absolute source/debug paths. This leaves only
80,110 instructions of headroom. Symbol fallback, native-compatible table
initialization, declaration dispatch and string termination behavior are retained.
The diagnostic profiler now bootstraps its artifact from current source
instead of relying on a potentially stale build. Its expanded diagnostic quota
is not release acceptance. Earlier native images and release results below
predate these compiler/backend changes and are not current-source verification.

See [the signature contract](native-c-backend.md#function-values). Full native
regeneration now passes all 20 stages in the fresh image
`build/install/native-callback-signatures-2026-10-03`: compiler, driver and
combined-entry bytecode/C reproduce exactly without the Rust launcher. Relocated
commands, self-build, three installed invocation rejection cases, HTTP framing
and router corpora, live TCP/recovery/byte budgets, and ASan/UBSan checks pass on
macOS ARM64. Native decoding uses the existing language-owned JSON string codec,
not unsupported native Json.parse. A seed emitted before final artifact building
correctly failed exact C regeneration and was replaced with a fresh seed; that
failed run is not acceptance evidence.

Final verification completed on 2026-10-04: 394 engine tests and 64 CLI tests
pass, with two existing opt-in diagnostics ignored; all 72 script tests pass.
All 113 package sources typecheck, 296 package checks pass, and release verifies
exact compiler/package reproduction, benchmarks over 868,157 source bytes,
isolated installed-launcher execution/self-reproduction/host ABI and release
audit. A compiled Rust-host HTTP smoke completes six requests with zero failures
and model hydration explicitly skipped; its listener was stopped afterward.
The model-registry mock previously closed after four requests and failed in both
parallel and serial suites while passing alone. It now serves bounded readiness
checks until the required generation/embedding operations complete and asserts
their exact order; the final full suite passes without disabling tests.

Static callback signatures, ScalarVm indirect execution, generic reification,
native Api/Request/Response handlers, Rust provider removal, physical resource
acceptance and cross-platform/staging evidence remain incomplete. The narrow
compiler headroom is an ongoing risk. This is not full production readiness.

Previous accepted compiler gate (2026-10-03, before signature changes): the executable `.oox` compiler reproduces
its persisted bytecode and all package bytecode exactly under the unchanged
native VM limits. Full package/release commands, isolated installed-bundle
verification, a six-request compiled HTTP smoke, and release audit pass.
Language-owned ScalarVm self-reproduction still fails at the unchanged
500-million parent-instruction limit, now sampled during label lookup.
Standalone native self-reproduction is exact in an uninstrumented binary using
the explicit compiler resource profile and unchanged 16 MiB arena. Defaults
still do not admit the compiler workload; physical
resource acceptance remains open. Rust runtime providers and cross-platform
acceptance remain open.
Native compiler/driver bytecode and C regeneration now pass under the unchanged
compiler profile, starting from explicit C seeds; installed native CLI/provider
migration and physical-resource acceptance remain open.
This is not full production readiness or zero-Rust completion.

The bounded language-owned JSON syntax parser is implemented and packaged.
It validates structural grammar without native JSON parsing, including nesting,
number syntax, Unicode strings, aggregate item counts, and recovery. Its driver
is compiled by the executable `.oox` compiler and exercised in the scalar child
runtime. Child `Json.parse` now uses language-owned typed materialization,
transactional root allocation, sorted last-wins object fields, detached nested
snapshots, and existing mutation/getter APIs. Numeric lexemes remain exact and
integer getters are range checked; floating-point canonicalization/native numeric
parity, total temporary-memory bounds, and production timing remain open gates.
This does not remove the Rust bootstrap or establish production readiness.

JSON object ordering and child `String.compare` now share a language-owned Unicode
scalar comparison algorithm. Native cursor/codepoint storage remains, while
differential and compiler-child fixtures check ordering and operand failures.

Child `Config.get`/`Config.set` now use a language-owned bounded settings store,
explicit embedding seeds, transactional replacement, and per-execution reset.
Parent host settings are not inherited. Compiler-generated configuration
capability metadata is accepted without enabling filesystem access. Focused
tests cover missing keys, empty values, escaped keys, exact representation
limits, operand failures, clone independence, and recovery. Executable compiler
lowering also preserves nested message arguments on field receivers. Native
storage, file providers, and complete compiler-in-child execution remain open.

Read-only child file calls now use an explicit language-owned source snapshot.
Only individually granted portable relative names are visible; capability
metadata never grants ambient access. Stored representation and path limits,
transactional replacements, missing-file behavior, invalid operands, and
recovery have focused coverage. Live filesystem binding, native storage
replacement, and full compiler-in-child execution are still open gates.

The actual compiler artifact now runs inside the `.oox` runtime to compile an
explicitly granted imported program containing a class and constructor. The
runtime then executes its emitted bytecode. A packaged conformance/bootstrap
harness checks the round trip and omission of the library entry point; the
engine test seeds a fresh compiler artifact without a previous build. Bounded
function caching and indexed constant access remove repeated interpreter scans.
This uses an explicit test resource profile, not production defaults. Full
compiler self-reproduction in the child, all modes, timing/memory acceptance,
and actual Rust removal are still incomplete.

Child module loading now validates positive input and aggregate retained-table
profiles and admits constant, function, class, import, and debug records within
explicit Unicode-scalar ceilings. Exact-boundary, transactional rejection, and
reuse checks exercise both source and bytecode execution. This limits retained
program representation, not native input acquisition, temporary allocation,
cache/frame copies, total peak memory, or production timing.

A strict compiler-source self-compilation probe exposed source-cursor JSON
expansion beyond the native token-buffer ceiling. Compact language-owned
cursor-handle storage now admits compiler-sized input and preserves identity,
Unicode, limits, and reset across execution paths. Exact-size caching is bounded
and still rechecks stack/local ceilings. The full self-reproduction probe remains
outside the passing release suite because it exceeds its parent instruction
profile; it is not evidence of completed self-hosting or production readiness.

Operand stacks now retain per-value Unicode-scalar charges alongside encoded
values, including suspension/restoration across frames and reset. Pop releases
the recorded charge without a size-cache lookup or value rescan. Focused tests
bound the instruction work for uncached large-value pops and check transactional
invalid-metadata rejection. Internal size-list overhead is separate from value
character limits; total peak memory remains an open gate. The strict compiler
self-reproduction probe still exceeds its parent budget during push-time
measurement, so neither full child self-hosting nor Rust removal is complete.

Created by Barrett Breshears.

This file tracks the path from working prototype to production-ready Objective
Oxide.

## Status

Verified current status: prototype with working package commands, app server, model
registry, media APIs, harnesses, first IR artifacts, bytecode artifacts, a VM
command path, package symbol indexes, type-name validation, protocol conformance
checking, and basic body type checking with argument validation, move-after-use
checks for calls, bindings, assignments, and returns, plus same-call borrow
conflict checks.
Developer tooling now includes project scaffolding, editor metadata output, and
a newline JSON editor protocol loop with full-document and range-based sync,
diagnostics,
formatting, document symbols, workspace symbols, definition, hover, and
completion, plus workspace diagnostics, semantic tokens, typed hover details,
and completion ranking.
Package typecheck diagnostics now include file, line, column, and compiler
stage for parse failures and common typecheck symbol failures. Package
typecheck also validates duplicate core symbols across library and compiler
sources and checks those sources as one linked graph without their independent
entry points.
Package manifests can now declare library, compiler, application, and example
source roles, with linked source sets remaining explicit boundaries.
Source files can declare relative imports, which the package checker resolves
inside declared package and linked-set boundaries with cycle rejection.
The `bytecode`, `run`, and `vm` commands resolve the same import graph for a
single entry-point program.
The package server applies the declared source list as an import boundary before
it starts, so a served application cannot load undeclared local source files.
Runtime diagnostics now include Objective Oxide call stack frames for command
failures and route handler failures.
Server and media hardening now includes fixed request body limits, socket read
and write deadlines, upload payload limits, data URL MIME validation, and
media-directory confinement for file responses. HTTP request framing rejects
ambiguous length headers and unsupported transfer encodings, while responses
include default browser security headers.
The server also applies a bounded per-client fixed-window request budget before
reading a request and returns `429` when the configured budget is exhausted.
Package profiles now load plain settings and environment-backed secret
references, including request limits, media limits, and local model endpoints.

Production status: not ready yet. The checks below document verified prototype
behavior and release-preparation coverage; they are not a production approval.

Compiler call/message delimiter scans now stop at EOF with first-error
diagnostics. Regression coverage checks nested suffix preservation, 300 levels
of delimiters, and recovery on a valid compilation in source execution and the
emitted compiler artifact. This closes a malformed-token loop, not the remaining
compiler/runtime migration or deployment gates.

The language-owned runtime now supports JSON objects alongside arrays, including
typed field mutation/access, sorted encoding, detached object getter snapshots,
and a shared JSON allocation ceiling. Numeric parity, total memory accounting,
and native text/metadata utilities remain migration work; this is not a zero-Rust
runtime or a production deployment approval. JSON string quoting/decoding is
now language-owned, including surrogate validation and bounded failure recovery;
structural parsing and typed materialization are now language-owned. Native Unicode conversion/metadata helpers
remain migration work. Ordinary source objects now share field state across
nested calls, aliases, function arguments, stored fields, and delegate callbacks;
focused regressions check identity, failure visibility, and bytecode parity.
The executable compiler now lowers local `self` assignments rather than silently
dropping them. A declared example checks initializer and method rebinding with
identifier, message, constructor, and function values across source, native
bytecode, executable compiler output, and the language-owned interpreter.
Direct/chained field reads now lower in those same four paths, including field
receivers and constructor/call arguments. Borrowed scalar copies are accepted
without allowing borrowed owning fields to escape. Direct/chained writes now
lower through the existing field opcode, with four-path regressions for shared
aliases, constructor/function/message values, nested `self` fields, and
RHS-before-target evaluation. Source target resolution matches bytecode behavior.
Bare zero-argument constructors now have a declared parity regression covering
default fields, empty initializers, returns, and class-named local/parameter
precedence. Native initializer arity checks reject missing and extra arguments.
Selector-boundary regressions cover exact overload selection, prefix-sharing
names, and native cursor/buffer calls. Source dispatch now distinguishes argument
presence and validates delegate arity. Executable-compiler lookup no longer
accepts arbitrary selector prefixes, but receiver-scoped message typing remains
an open gate.
Executable-compiler missing-field/type diagnostics remain a separate hardening
gate; runtime field checks do not replace complete compiler validation.
Reference-cycle collection and total memory accounting remain open runtime
gates, as do the broader zero-Rust and deployment requirements.
The language-owned runtime now bounds retained operand-stack values and encoded
characters across active/suspended frames, with pre-insertion checks, pop/return
reclamation, and failure recovery tests. This does not bound serialized
frame copies, intermediate strings, or total allocation.
Local tables now replace stale binding records, with shared binding/encoded-
character ceilings covering suspended frames, parameters, and implicit `self`.
Regression tests verify loop storage stays bounded, rejected replacements leave
old values intact, and returns/re-execution release accounting. These are logical
storage controls, not a total physical-memory guarantee.
Source harness checks now load standalone import graphs through the shared CLI
loader, with dependency deduplication, library-entrypoint filtering, and import
error diagnostics. Declared stack/local conformance checks exercise imported
drivers through source and executable-compiler paths. Package-boundary loading
retains its separate declared-source enforcement; the loader remains native.
Standalone import input is now bounded to 128 active levels, 4096 canonical
files, 4 MiB per file, and 64 MiB combined. Reads are capped before UTF-8 decoding
and parsing, with regular-file checks and exact-boundary/alias regressions.
These limits do not cover the separate package or language-owned compiler
collectors; parser allocations and filesystem I/O deadlines remain open.
The language-owned compiler separately bounds import graphs to 128 active
levels and 4096 distinct resolved paths, with per-invocation reset and fail-closed
dependency errors. A declared source harness and executable-compiler artifact tests cover quota
boundaries and repeated invocations. Canonical identity, pre-read byte quotas,
and replacement of host-backed file reads remain open on this compiler path.
Declaration/import name membership now uses a language-owned iterative scan
with a local cursor, avoiding record-count-dependent call depth. Source tests
exercise 4097 records under an eight-frame limit, and compiler-artifact tests
cover large-list lookup and line/exact-match boundaries. General compiler
throughput and compiler-plus-driver instruction-budget exhaustion remain open.
The language-owned scalar runtime now exposes bounded, opt-in child call traces
with active/caller function identities and zero-based instruction offsets.
Source and compiled checks cover nested failures, return/reset behavior, first
error preservation, truncation, and instruction-budget exhaustion. Existing
error/output contracts stay unchanged; source mapping and complete physical
allocation accounting remain open.
Scalar traces now consume function-level compiler debug records in `.oox`, with
duplicate/invalid-record rejection, per-run reset, and bounded metadata/path
formatting. Exact record/character boundaries and source/compiled mapping checks
are covered. Locations identify declarations, not exact failing source lines;
instruction-level source maps and host primitive removal remain open.
Compiler call-argument scans now balance message brackets for arity and ignore
nested call/message commas when locating an outer second argument. Regressions
cover valid nested execution, rejection of an invalid outer argument, and deep
iterative scans in the executable compiler artifact. Full expression/type coverage
and compiler-wide performance guarantees remain open.
Chained field arguments now count once in the `.oox` compiler, and `self` chains
are consumed fully during argument lowering. A declared, installable fixture
compares local/self Number and String chains across source/native-bytecode/
executable-compiler/scalar paths. A 300-segment artifact scan verifies bounded
call depth. Receiver-specific field/type validation remains incomplete.

The zero-Rust migration now includes an initial language-owned scalar
interpreter in `runtime/scalar-vm.oox`. Compiler-produced scalar programs run
through its own stack, local bindings, and instruction dispatch, with paired
source/compiled regressions. Its restricted profile is not a production
execution engine: collections, independent memory limits,
and compiler/site execution remain open. See [the runtime contract](scalar-runtime.md).
Language-owned object-allocation and captured-output ceilings now supplement
instruction and call-depth limits, but are not total byte-level memory accounting.

## Supported Deployment Today

Objective Oxide can currently run a bootstrap-backed internal application or
prototype API on macOS or Linux. The deployment uses the installed `oox`
launcher and the checked bootstrap runtime. It is appropriate for development,
internal tools, and isolated staging work where the operator owns the host,
network boundary, database, and secrets.

Before starting a server, use a production profile with environment-backed
secrets and review its security audit:

```sh
./bin/oox security-audit
./bin/oox install
./build/install/objective-oxide-0.1.0-beta.1/bin/oox serve
```

Place TLS termination, firewall policy, backups, monitoring, and database
access controls outside the application process. Do not process raw card data
or describe a customer-facing deployment as approved until every item in
External Production Evidence has passed in isolated staging.

`./bin/oox install` now creates a runnable package payload under the install
root containing the declared `.oox` sources, harnesses, manifest, and bytecode
artifacts for every declared package source. The installed launcher enters that
payload before starting the command. `./bin/oox verify-install` executes the
installed launcher from an isolated directory and requires the bundled compiler
artifact to run `examples/hello.oox` and reproduce its own bytecode; `release`
includes that check. Declared local model assets are not copied: the current
ONNX model directory is multi-gigabyte operator-provisioned state.

The local-model application explicitly registers `.oox` operational handlers
from `examples/operational-routes.oox` for `/health` and `/jobs/summary`.
The health JSON contains `status` and `service`; job summary reports persisted
counts for all five states through `Job.summary()`. These handlers execute in
both source and compiled modes. Source route dispatch gives each request a
fresh execution budget even while the listener keeps `main()` on its stack.

The current server relies on the Rust bootstrap runtime. The self-hosted
Objective Oxide compiler artifact is still required before a zero-Rust
deployment claim is valid.

Runtime replacement work has begun with paired source/bytecode conformance
harnesses that compare captured output for initialized classes, dispatch,
scalar arithmetic, functions, strings, and conditionals. They do not remove or
replace the Rust VM; broader behavioral and resource-limit conformance remains
required before that transition. One paired failure harness also asserts the
same unavailable-tool diagnostic from source and bytecode execution.

Direct source execution and compiled bytecode execution apply instruction and
call-depth budgets. A package or harness may set smaller positive
`runtime.max_instruction_steps` and `runtime.max_call_depth` values to bound a
specific execution context. `runtime.max_execution_ms` also bounds wall-clock
execution; zero and invalid values retain the safe defaults. Compiler
invocations use a separate bounded five-minute budget so a target package's
execution limit cannot interrupt compilation.

The source evaluator charges expression and statement evaluation, while the VM
charges bytecode instructions, so they enforce the same configured boundary
without claiming identical internal step counts. The package suite verifies
bytecode loop and recursion failures, while paired conformance harnesses require
both source and bytecode execution to reject the same programs under the shared
configured limit. Source and bytecode output capture is also bounded by the
required `runtime.max_output_bytes` profile setting, which release security
audit validates before retaining program output in memory.

For a PHP-style application workflow, `./bin/oox serve path/to/app.oox` runs
the supplied `.oox` web entrypoint directly. It applies the active package
profile when an `oox.pkg` is present and otherwise uses runtime defaults, so a
standalone script can be served from its own directory. `./bin/oox serve`
continues to require a package manifest and serve its `main` entrypoint, which
remains the release deployment mode.

For the compiler-supported API subset, add `--compiled`:

```sh
./bin/oox serve path/to/app.oox --compiled --skip-model-hydration
```

That mode compiles the entrypoint with the persisted `compiler/ooxc.oox`
artifact and uses the bytecode VM for API route registration and handler
dispatch. The host retains bounded HTTP framing, rate limiting, security
headers, and socket I/O. It is a beta migration path, not a zero-Rust or
production-readiness claim.

## Next Focus

1. Expand and validate the commerce application surface. The repository now
   includes a checked webhook application with sessions, CSRF controls,
   migrations, hosted checkout, payment finalization, audit logging, and a
   route-level signed-delivery, replay, and invalid-CSRF checkout test. SQLite
   inventory reservation races are covered with concurrent competing orders.
   SQLite backup and restore are implemented and verified against a mutation
   after snapshot.
   Catalog, session-owned order, cart mutation, and cart-to-order preparation
   routes are exercised against SQLite. Checkout preparation snapshots active
   catalog pricing, reserves stock, closes the cart once, and rolls back when
   stock is unavailable. A deployment-level storefront suite still needs
   coverage.
2. Finish live payment-provider verification: hosted checkout redirects, signed
   webhook verification, idempotency, audit events, and the HTTPS checkout
   request boundary are implemented. A real provider test account and webhook
   delivery verification remain required. Objective Oxide must not accept raw
   card data.
3. Finish the AI runtime surface: executor-native progress streaming for long
   image jobs now reaches durable job state through stdout JSON snapshots, with
   file snapshots retained as a compatibility fallback. Text and embedding requests now use
   the bounded `model.retry_attempts` profile setting (default `2`, maximum
   `3`) for transient transport failures and `408`, `425`, `429`, or `5xx`
   provider responses; malformed and other `4xx` requests fail immediately.
4. Expand the multi-server runtime: richer message routing policies and
   persistent peer state.
5. Add developer tools: expand workspace diagnostic summaries and richer
   type-aware completions.
6. Harden release delivery: install packaging polish and release audit
   expansion.

## External Production Evidence

Local tests and release audits prove repository behavior only. Production
approval requires recorded evidence from an isolated staging deployment using
the intended provider, database, secrets manager, and network boundary.

- Payment sandbox: create a checkout from a real cart, verify the provider
  redirect origin, deliver a signed paid webhook once and again, confirm one
  payment event, one inventory consumption, and one audit event. Repeat for a
  signed refund event.
- PostgreSQL: apply the commerce migration, run cart mutation and checkout
  preparation, verify insufficient-stock rollback, then run concurrent checkout
  attempts against the same inventory. Preserve the command output and final
  inventory counts.
- Recovery: stop a staging process while image and reservation-expiry work is
  active, restart it, and verify durable job state, cancellation, and expired
  reservation release behavior.
- Load: run the configured load test against the staging origin with production
  request limits, then capture latency, failure counts, and resource limits for
  `/health`, storefront routes, job polling, and authenticated monitoring.
- Operations: verify secret injection, TLS termination, database backup and
  restore runbooks, alert delivery, log retention, access review, and rollback
  procedure with the deployment owner.

These checks remain required before describing Objective Oxide as production
ready.

### Evidence Audit

Record each staging gate in an isolated evidence directory, then run:

```sh
./bin/oox staging-audit staging-evidence
```

Each `*.evidence` file is UTF-8 `key=value` data tied to the exact package
source digest. Every record requires `gate`, `status=passed`, an HTTPS
`target`, UTC `captured_at`, `evidence`, and `package_sha256`. The audit also
requires gate-specific fields so a generic approval note cannot stand in for
the scenario being approved:

- `payment-sandbox.evidence`: `provider`, `checkout_redirect_origin`,
  `paid_webhook_event_id`, `replay_status`, and `refund_event_id`.
- `postgres-commerce.evidence`: `database`, `migration_version`,
  `stock_rollback`, `concurrent_orders`, and `final_inventory`.
- `recovery.evidence`: `job_id`, `restarted_at`, `cancellation_status`, and
  `reservation_release`.
- `load.evidence`: `duration_seconds`, `requests_total`, `failures_total`,
  `p95_ms`, and `resource_report`.
- `operations.evidence`: `secrets_provider`, `tls_termination`,
  `backup_restore`, `alert_delivery`, and `rollback`.

Use real identifiers, command outputs, or immutable evidence locations as
values. The auditor records each evidence-file SHA-256 in the generated
staging report. Passing local release checks does not replace these deployment
records.

The audit requires these files:

- `payment-sandbox.evidence`
- `postgres-commerce.evidence`
- `recovery.evidence`
- `load.evidence`
- `operations.evidence`

Each file is UTF-8 key-value text with its matching `gate` name, an HTTPS
`target`, non-empty `evidence`, a UTC `captured_at` timestamp in
`YYYY-MM-DDTHH:MM:SSZ` form, and `status=passed`. Record the package fingerprint
from `./bin/oox source-digest` in `package_sha256` for every declared package
file and the versioned host-ABI manifest. The command
rejects evidence from another source tree, a different production gate, or an
invalid capture record. It fingerprints every input with SHA-256 and writes a
versioned report under `build/staging/`. This is an audit trail for real
deployment evidence, not a substitute for the staging tests themselves.

The local benchmark, load, and security reports also record the package
fingerprint. `release-audit` rejects a report produced from different source
files or a different `oox.pkg`, so release evidence must be regenerated after
the package changes.
The fingerprint includes every declared package source and every linked
`typecheck_set` source, test harness, and serve harness.

Release metadata, the installed command manifest, the runtime boundary, and
editor metadata carry the same fingerprint. The release audit verifies these
artifacts against the source files and manifest that are being released.
The runtime boundary also fingerprints the versioned native host-ABI inventory
at `runtime/host-abi-v1.manifest`; release audit rejects a missing, altered, or
structurally incomplete inventory. Each native capability records its arguments,
results, failure modes, resource limits, supported platforms, accountable owner,
and removal phase. This records the Rust bootstrap surface and its planned
removal phases, but does not make that surface language-owned yet.
The install manifest also records SHA-256 fingerprints for its launcher and
compiler command. A modified installed binary or launcher fails release audit.

## Production Tracker

Use this section as the working checklist. A gate is ready only when its
acceptance check passes and the docs describe the supported behavior.

- Compiler and VM: in progress. Current bytecode, VM, diagnostics, and package
  build outputs, including package symbol indexes and core symbol validation,
  pass the project gate. The source compiler can emit bytecode for supported
  programs and `vm-bootstrap` executes that bytecode in the VM. The compiler
  can also compile itself to bytecode and execute that complete artifact through
  the bootstrap VM (`./bin/oox vm-bootstrap compiler/ooxc.oox`). A runtime
  regression then uses that artifact to compile and run `examples/hello.oox`.
  Replacing the Rust launcher and VM remains an open zero-Rust gate.
- Type safety: in progress. Current ownership, borrow, protocol, generic
  result, and async job checks pass the project gate.
- Package system: in progress. Current package profiles, model dependencies,
  harnesses, build targets, and release output pass the project gate.
- Standard library: in progress. Current HTTP, media, JSON, streams, jobs,
  cluster, security, devtools, SQLite, and PostgreSQL APIs pass the project
  gate.
- Runtime stability: in progress. Current structured logs, request limits,
  socket deadlines,
  controlled errors, durable jobs, recovery, timestamp-based retention, bounded
  job listing, job summary, durable worker-state refresh for job polling, and
  event streaming pass the project gate.
- AI runtime: in progress. Current text, vision, embedding, ONNX image status,
  model discovery, model hydration, tools, async text jobs, async embedding
  jobs, async image jobs, generated media files, and served image URLs pass the
  project gate.
- Multi-server system: in progress. Current persistent service discovery, peer
  registry inspection, cached peer health, routing policies, retries, peer
  delegates, and distributed job notifications pass the project gate.
- Developer experience: in progress. Current project templates, formatter,
  typecheck, docs, editor metadata, editor protocol diagnostics, formatting,
  document symbols, workspace symbols, definition, hover, completion, tests,
  workspace diagnostics, semantic tokens, typed hover details, completion
  ranking, package symbol indexes, examples, benchmark, and release commands
  pass the project gate.
- Production hardening: in progress. Current security controls, media controls,
  load tests, benchmark reports, release metadata, install script, and
  versioned runtime boundary pass the project gate. Security audit automation
  and install manifest generation have started. Release audit expansion now
  includes bundle consistency checks, editor metadata, install metadata, and
  package symbol index validation.
- Server platforms: in progress. Linux and macOS are declared supported server
  targets. The automated release-bootstrap build and package verification matrix
  must remain green on both targets before a portable release can be approved.

## Gate 1: Compiler And VM

- Bytecode instruction format: started for the current AST surface.
- Bytecode VM command: executes generated bytecode directly for functions,
  parameters, primitives, local bindings, calls, result construction and
  extraction, `try` propagation, branches, returns, class construction, field
  access and mutation, defaults, message dispatch, `String.concat`, and
  numeric parse and validation intrinsics, plus local JSON construction,
  mutation, parsing, typed reads, and encoding. The bootstrap contract also
  exposes `Config.get`, `Config.set`, `File.read`, and `File.exists` to
  generated bytecode. Host-runtime and asynchronous instructions remain to be
  implemented beyond the current configuration, filesystem, SQLite, generic
  job lifecycle, and declared text/embedding model-job slices. Direct bytecode
  execution also has a
  bounded call depth to reject unbounded recursion before process stack
  exhaustion and a process-wide instruction budget to reject CPU-bound loops.
- Bytecode execution parity checks: started with `hello` and typed result
  propagation.
- Diagnostics with file, line, column, and stage: started for package
  typecheck, parse failures, unknown function calls, and unknown bindings.
- Package-wide core symbol validation: started for library and compiler
  sources.
- Compiler stages owned by Objective Oxide source.
- Package symbol index: started with build, release, and compiler entrypoint
  visibility.

Acceptance check:

```sh
./bin/oox vm compiler/ooxc.oox
./bin/oox vm-bootstrap examples/hello.oox
./bin/oox vm-bootstrap examples/vm-json.oox
./bin/oox vm-bootstrap examples/results.oox
./bin/oox vm-bootstrap examples/compile-shape.oox
./bin/oox build
./bin/oox test
```

## Gate 2: Type Safety

- Unknown type rejection: done for current source files.
- Protocol conformance checking: done for declared class conformances, required
  messages, selector shape, and protocol parameter types.
- Function call checking: done for current single-file source checks.
- Constructor arity checking: done for current class initializers.
- Field access checking: done for current class fields.
- Message send checking: done for current class and host runtime message
  surfaces.
- Return type checking: done for direct return expressions.
- Argument type checking: done for functions, constructors, static host calls,
  and message sends.
- Linked source type checking: done through `typecheck-set`, manifest
  `typecheck_set`, and harness `check typecheck`.
- Core package graph type checking: started for declared library and compiler
  sources, with explicit source roles and linked-set boundaries.
- Source-level import checking: started with relative paths, declared-boundary
  enforcement for both entry points and imports, and import-cycle rejection.
- Imported graph execution: started for bytecode output and VM execution with
  a single retained entry point.
- Protocol conformance checking.
- Ownership and move checking: started with local move-after-use detection for
  by-value calls, `let` bindings, assignments, field assignments, and returns,
  plus rejection of borrowed values escaping through returns, fields, or owning
  parameters.
- Immutable and mutable borrow checking: started with same-call conflict
  detection.
- Result and error flow checking: started with `Result<T, E>` syntax,
  recursive generic validation, runtime `Result.ok` and `Result.err` values,
  typed branch extraction, `let value = try result;` propagation, and result
  return type enforcement.
- Async job type checking: started with `Job<T>` syntax, typed `result`, and
  typed `finish:` and `onComplete:` message checking.
- Conditional ownership checking: started with conservative branch merging.
  A value moved or borrowed in either branch retains that state after the
  conditional. Complete lifetime analysis across loops, closures, and
  asynchronous boundaries remains required.
- Cross-job sendability checking: started. `Job<T>` accepts only built-in
  transfer-safe result types: primitives, JSON, and nested `Result` values.
  Project-defined protocol bounds and structured peer payload types remain
  required.
- Safety and performance contract: documented in
  [Safety And Performance](safety-and-performance.md).

Acceptance check:

```sh
./bin/oox typecheck
./bin/oox test
```

## Gate 3: AI Runtime

- Text model dependency resolution.
- Vision model dependency resolution.
- ONNX image generation through the app-owned local executor, with a verified
  CPU smoke generation path and no separate image server.
- Embeddings: started with `EmbeddingModel.available`,
  `EmbeddingModel.status`, `EmbeddingModel.require`, and `[model embed:]`.
- Tool calls: started with local function-backed tools, allowlisted remote tool
  registration, tool listing, named lookup, and invocation. Compiler-produced
  bytecode preserves both local and remote handlers; remote dispatch validates
  `network.allowed_hosts`, sends bounded JSON input, and rejects non-success
  provider responses.
- Model fetching and cache: started with local dependency fetches, optional
  SHA-256 model pins, and local resolution caching.
- Startup model hydration: started with `model.fetch_on_startup` for selected
  package models.
- Durable job registry: started with persisted status, result, created time,
  updated time, and cancellation lookup by job id.
- Off-request image jobs: started with `ImageModel.enqueue:` workers and
  `Job.await(id)`.
- Off-request text jobs: started with `LocalModel.completeJob:`.
- Off-request embedding jobs: started with `EmbeddingModel.embedJob:`.
- Compiled text and embedding jobs: started with bytecode worker admission,
  persisted job state, background execution, registry-backed polling, and
  cancellation before provider execution.
- Generated image media output: started with durable `media/generated/` files
  and served `/media/generated/...` URLs in image results.
- Queue limits and recovery: started with atomic cross-process
  `jobs.max_active` admission and `jobs.recover_on_startup`.
- Image-worker deadline: started with `jobs.image_timeout_ms`, which stops a
  stalled ONNX worker and records a failed terminal job.
- Image-worker cancellation: started with `Job.cancel(id)`, which preserves
  cancellation and stops an active local ONNX executor.
- Worker job progress: started with persisted progress and stage lookup.
- Job status API: started with `GET /jobs/<id>` and `Job.json(id)` for SPA and
  peer-server polling.
- Job listing API: started with `GET /jobs`, `GET /jobs/summary`,
  `GET /jobs?status=...`, `Job.list()`, `Job.summary()`,
  `Job.listStatus(status)`, most-recently-updated ordering, and bounded list
  limits.
- Job event streaming: started with `GET /jobs/<id>/events` newline-delimited
  JSON progress snapshots, complete-snapshot heartbeats, disconnect handling, and package
  timeout settings.
- ONNX executor progress: started with progress snapshots from the local image
  executor mirrored into persisted jobs.
- Job registry retention: started with timestamp-based startup cleanup for old
  terminal job files and stale progress files.
- Job progress delegates: started with image generation job delegates for
  started, progress, and finished notifications.
- Runtime model swapping.

Acceptance check:

```sh
./bin/oox doctor
./bin/oox serve
```

## Gate 4: Server And Media Hardening

- Upload limits: done for HTTP request bodies and decoded media payloads.
- Socket deadlines: done for request reads and response writes, with package
  profile controls and release-audit limits.
- Request rate limiting: done with `server.rate_limit_requests`,
  `server.rate_limit_window_ms`, and a bounded client-bucket store.
- Request framing: done for duplicate length validation, transfer-encoding
  rejection, and bounded header size.
- Response headers: done for MIME sniffing, frame embedding, referrer, and
  cross-origin resource controls, a constrained content security policy, and
  disabled browser permissions for camera, microphone, geolocation, payment,
  and USB access.
- Outbound application HTTP: done with a fail-closed `network.allowed_hosts`
  policy. `Http.post` accepts only exact configured `host:port` entries and
  rejects schemes, credentials, paths, unlisted targets, malformed paths, and
  oversized bodies before opening a socket.
- Model and peer HTTP: started with exact host-port validation, 15-second read
  and write deadlines, and bounded eight-megabyte request and response bodies.
- Media validation: started with base64 data URL and MIME allowlist checks.
- Static media serving controls: started by confining `Response.file` to
  `media/`.
- Structured logs: started with per-request JSON logs containing the method,
  path without query data, response status, and response bytes. Request bodies,
  query values, and credentials are not logged by this boundary.
- Metrics: started with low-cardinality Prometheus-compatible `GET /metrics`
  request, status-class, byte, uptime, and active-job gauges. Metrics and peer
  diagnostics require the environment-backed `OOX_SERVER_ADMIN_TOKEN` through
  `X-Oox-Admin-Token`; without it those built-in routes are unavailable.
- Health checks: done for built-in `GET /health` fallback on served apps.
- Error boundaries: started with controlled JSON responses for malformed
  request lines, oversized request bodies, and route handler failures. Internal
  route errors use a fixed public message and do not expose implementation
  details to clients.
- Crash recovery.
- Secrets and profile configuration: started with package `profile`, `set`,
  `active_profile`, and environment-backed `secret` directives.

Acceptance check:

```sh
./bin/oox doctor
./bin/oox serve
./bin/oox test
```

## Gate 5: Multi-Server Runtime

- Service discovery: started with persisted `Service.advertise`,
  `Service.discover`, `Service.peers`, `Service.registry()`, `GET /peers`,
  and `GET /peers/health`, with validated service names and exact peer
  `host:port` addresses.
- Peer delegates: started.
- Health checks: started with `[peer health]`, `Service.check(name)`, persisted
  health cache fields, and a 30-second configurable freshness lease before a
  healthy routing policy can select a peer.
- Routing policies: started with `Service.route("first-healthy")` and
  `Service.route("first")`, plus healthy-peer `Service.route("round-robin")`.
- Retry policy: started with `[peer send:body:retries:]`.
- Message routing: started with direct peer sends.
- Distributed job notifications: started with peer job routing delegates for
  accepted, completed, and failed outcomes.

Acceptance check:

```sh
./bin/oox test
```

## Gate 6: Developer Experience

- Formatter: started with package-aware `./bin/oox fmt` and `./bin/oox fmt --check`.
- Better diagnostics: started with package file, line, column, and stage
  reporting.
- Stack traces: started with runtime call chains for command failures and route
  handler failures.
- Docs generator.
- Test runner expansion.
- Language server foundation: started with `./bin/oox lsp-info` and
  `./bin/oox lsp --stdio`, including full-document and range-based sync,
  diagnostics,
  formatting, document symbols, workspace symbols, definition, hover, and
  completion, workspace diagnostics, semantic tokens, typed hover details, and
  completion ranking.
- Project templates: started with `./bin/oox new`.

Acceptance check:

```sh
./bin/oox lsp-info
./bin/oox lsp --stdio
./bin/oox docs
./bin/oox test
```

## Gate 7: Release Hardening

- Benchmark suite: started with `./bin/oox bench` and release-attached CSV
  reports for lex, parse, typecheck, and bytecode timings.
- Load tests: started with `./bin/oox load-test`, package-configured target,
  request paths, request counts, and CSV timing report.
- Release artifacts: started with package release manifest, benchmark report,
  load-test report reference, security report reference, install manifest
  reference, and runtime boundary reference.
- Install script: started with `scripts/install-oox.sh` and `./bin/oox install`.
- Install manifest: started with installed command, launcher, package identity,
  runtime boundary, and release report paths in each install image.
- Versioned runtime boundary: started with package and command version metadata
  in `build/runtime-boundary/`.
- Security review checklist: started with `./bin/oox security-audit`, release
  gating, required limit checks, secret reference checks, media/request limit
  consistency, supported model dependency checks, and report output in
  `build/security/`.
- Release audit: started with `./bin/oox release-audit`, manifest field
  checks, report existence checks, zero-failure load report checks, security
  report checks, install manifest checks, runtime boundary checks, and editor
  metadata checks.

Acceptance check:

```sh
./bin/oox bench
./bin/oox load-test
./bin/oox security-audit
./bin/oox install
./bin/oox release
./bin/oox release-audit
```
## HTTP Framing Migration Boundary

The standalone language-owned `HttpBodyFraming` policy now has bounded field
admission and tests for duplicate/invalid lengths, transfer-encoding rejection,
UTF-8 byte ceilings, and transactional failures. Its package harness executes
compiler-produced bytecode. It does not replace the live Rust request reader or
parser; server migration and production acceptance remain incomplete. The full
contract and remaining gates are in `docs/http-body-framing.md`.

The incremental `HttpRequestFraming` library now consumes raw octets, preserves
duplicate fields, and checks CRLF, exact head/line ceilings, and body completeness
at EOF. It requires exactly one case-insensitive Host field and validates bounded
URI-host syntax in `runtime/http-host.oox`. It is not yet wired into the listener.
Target/authority routing policy, non-ASCII
header compatibility, I/O/deadlines, and full production conformance remain
gates; see `docs/http-request-framing.md`. Its implementation also closes native
carriage-return lexing and compiler selector member-chain discrepancies, with
focused regressions.

Host implementation exposed compiler omissions in borrowed function signatures,
function calls inside message arguments, and nested self-field assignments.
These now have focused fixtures. Regular code-generation errors are returned
directly, not wrapped as bytecode modules; generic sources now share this path.
Full compiler self-hosting and production acceptance remain
separate open gates.

### Generic Compiler Validation

Generic sources now share the regular `bytecodeText:` validation and emission
pipeline. The obsolete fallback was removed: it previously bypassed syntax,
static/function argument, returned-call, and condition validation and wrapped
code-generation errors as bytecode modules. Supported generic syntax still
passes the token-level support gate. The raw-character generic prefilter was
removed; a `<` inside a string or comment cannot select an unchecked path.

Three negative package fixtures require exact `compiler-error` results for a
wrong static argument type, a wrong function arity, and a wrong field-assignment
type. The compiler-artifact engine regression executes the compiler's own emitted
bytecode against those fixtures and compares complete returned diagnostics.
Existing valid generic Result/import execution remains covered. This closes a
validation-path discrepancy, not complete generic substitution, bounds checking,
monomorphization, ownership parity, full self-compilation, or native-host removal.

Enabling validation on the compiler's own source exposed an instruction-budget
regression. A per-declaration local-type cache now memoizes known and unknown
lookups, resets on scope changes, and bounds alias-cycle recursion. Its regression
compares cached and uncached inference across reused names, aliases, literals,
static initializers, and misses, and checks reduced repeated-lookup work.
Duplicate String/Number static checks were removed without removing their general
type/arity validation. Function-call scope construction is deferred until needed,
and returned-call validation reuses the signature it already found. Compiler
instruction limits are unchanged; full executable-bootstrap verification is
required, not a profiling run that isolates individual phases.

Before the lookup optimizations below, the engine suite passed 329 tests, the CLI
suite passed 64 tests, and all 81 package sources typechecked. The package
harnesses passed 249 checks, but the package
test command failed its final executable-compiler self-reproduction gate:
the compiled compiler exceeds the unchanged 50,000,000-instruction budget during
message-arity lookup while emitting its own class bodies. A selective message
cache invalidation experiment was removed after it increased compilation work
for larger runtime programs. Release acceptance remains open; these results do
not establish a new verified release or a Rust-free runtime.

Message-arity lookup now constructs its prefix once and checks cursor exhaustion
inside the scan instead of calling a helper for every entry. Exact-match cache
entries are retained across declaration publication: the catalog is append-only,
and an existing first exact match cannot change. Misses and prefix matches are
invalidated only when publication could affect their selector; both caches reset
at module start. The transient cache is checked first, so warmed builtin lookups
do not scan the growing exact cache. Regression
tests cover first duplicate precedence, exact-over-prefix precedence, unrelated
selector publication, stale misses/prefixes, and module reset. This does not
replace lookup with an unchecked result or increase either bootstrap budget.

Local-type inference now indexes the first initializer for each name during the
existing declaration-scope scan. Each index entry stores only the four-token
prefix inspected by expression-type inference, not a copy of the remaining
source. Indexed inference is compared with the original scanner for literals,
aliases, static calls, unknown names, shadowed declarations, and scope reuse.
A separate cycle regression bounds recursion. First and repeated misses in a
2,000-token scope must use less than one
tenth of the scanner's instructions. The bytecode pipeline also reuses earlier
static argument checks during condition validation; standalone semantic
validation still performs those checks itself. Named condition calls retain
their full checks, including the eight-argument ceiling. Compiled-VM comparisons
cover argument-type and arity errors, nine-parameter rejection, non-Bool
conditions, and valid conditions.

Diagnostic compiled-VM phase measurements fell from about 61.4 million to 56.3
million instructions across lexing, validation, and emission. Those measurements
reset counters between phases and exclude module/debug wrapping; they are not
continuous-bootstrap acceptance. At that stage, package self-rebuild failed at
50,000,000 instructions in cached selector lookup. Checking transient hits first
and selectively invalidating transient entries preserves warmed builtin hits
across unrelated publication. A regression grows the exact cache by 100 entries
and requires unchanged instruction cost for a warmed transient hit, then checks
retained/new record framing. The latest package self-rebuild and `oox release`
still fail at the same limit during class-body emission. Before retaining the
named-call ceiling checks, the sampled stop was
`bytecodeKnownField:field:classes:names:`; with those checks retained, both commands
stop in `skipBlock:`. These samples do not prove completion of any emission phase.
Field metadata and repeated block scans remain optimization targets. Release
acceptance remains open. The temporary profiling
test was removed; no production instruction or deadline limit was increased.

Final verification for this optimization batch (2026-10-02): the serial engine
suite passes 331 tests, the CLI suite passes 64 tests, all 81 package sources
typecheck, and formatting/diff checks pass. All 249 package harness checks pass,
but `oox test` exits unsuccessfully at the executable-compiler self-rebuild gate.
`oox release` exits unsuccessfully during compiler artifact building, and
`oox release-audit` reports six failures in release digest, benchmark/load
freshness, runtime boundary, install manifest, and editor metadata. No new
release, isolated install verification, full compiler-in-child reproduction, or
zero-Rust production acceptance is established by this batch.

### Current-Class Field Lookup

The `.oox` compiler now indexes the current class's field types and retains four
recent successful field validations. Keys include the class name; unknown fields
are never cached. Module initialization clears both the index and validation
caches. Opening a class seeds the index from the append-only field catalog,
preserving first-match precedence even when a class name or field is repeated.
The original catalog scanner remains available for other classes and as a
differential reference. Bool-condition and assignment validation use the index.

Compiled-VM regressions compare indexed results with the original catalog for
duplicates, repeated classes, missing fields, and module reset. A catalog with
300 unrelated entries requires indexed lookup to use less than one quarter of
the original scanner's instructions. Alternating between four warmed fields
must likewise use less than one quarter of cold validation instructions; a
fifth field evicts the oldest entry, and changing classes must not reuse it.
These are instruction-count checks, not total physical-memory guarantees.

The direct executable compiler self-rebuild still exceeds the unchanged
50,000,000-instruction limit, with the latest sample in `bytecodeBody:`. A change
in the sampled stop location does not prove phase completion. Full bootstrap,
release acceptance, and native-provider removal remain open.

Fresh verification on 2026-10-02: the release binary builds, all 64 CLI tests
pass, all 81 sources typecheck, and formatting/diff checks pass. All 249 package
harness checks pass, but the complete `oox test` command fails at compiler
self-rebuild. `oox release` fails during compiler artifact building at the same
budget and sampled location. The final release audit reports six failures:
release package digest, benchmark freshness, load freshness, runtime boundary,
install manifest, and editor metadata. The serial full engine suite passes
333 tests with zero failures (489.82 seconds). These results verify the field
lookup changes against the suite, not full bootstrap or production acceptance.

Next target: class and branch emission recreate cursors and call `afterBlock:`
after emitting the same bodies. Any traversal change must preserve nested-block
boundaries, trailing tokens, malformed-input diagnostics, local scope, and exact
compiler output, then pass continuous self-reproduction at the existing budget.

### Class-Message Cursor Reuse

Class-message traversal now advances its existing cursor with `skipBlock:` after
an initializer or emitted method. It no longer copies the remaining tokens into
a new cursor solely to skip that body. Message emission does not mutate this
cursor. A compiled-VM regression checks nested initializer/method bodies,
constant-pool values, multiple methods, trailing function tokens, truncated
blocks, and retention of the original token buffer. This removes repeated
cursor reconstruction; it does not remove the block scan itself.

The direct compiler self-rebuild still exceeds 50,000,000 instructions, sampled
in `skipBlock:`. No budget was increased and no native provider was added or
removed. Continuous executable bootstrap and release acceptance remain open.

Verification on 2026-10-02: all 334 serial engine tests and 64 CLI tests pass;
the native release binary builds; all 81 package sources typecheck; formatting
and diff checks pass. All 249 harness checks pass, but `oox test` fails at the
executable compiler self-rebuild. `oox release` fails during compiler artifact
building at the same instruction limit and sampled location. Release audit
still reports six failures (release digest, benchmark/load freshness, runtime
boundary, install manifest, and editor metadata). No fresh accepted release or
zero-Rust completion follows from these results.

### Statement-Scan Work

Statement emission, semicolon collection, and block collection now test cursor
exhaustion directly instead of sending a compiler helper message for every
token. Block depth and entry state are local to the collector; the two unused
compiler fields were removed. EOF and closing-brace exits still restore the
enclosing local scope. The general exhaustion helper remains for other callers.

The compiled-VM regression covers empty input, semicolon boundaries, while
blocks, nested if/else blocks, truncated blocks/statements, trailing tokens,
and local-scope restoration. A 2,000-token block scan fell from 58,147 to 50,128
VM instructions (about 14%); its regression ceiling is 52,000. This measures
scanner work, not total compilation time or successful continuous bootstrap.

Direct compiler self-rebuild still exceeds the unchanged 50,000,000-instruction
budget, sampled in `cachedBytecodeMessageArity:entries:`. An experimental exact
arity JSON index was removed: existing `Json.string` rejects missing keys,
so an unchecked read cannot preserve cache-miss behavior. No Rust-only lookup
provider was added. A miss-safe language-owned lookup remains a future target.

Verification on 2026-10-02: all 335 serial engine tests and 64 CLI tests pass;
all 81 sources typecheck; the native release binary builds; formatting and diff
checks pass. All 249 package harness checks pass, but the complete `oox test`
command fails at executable compiler self-rebuild. `oox release` fails during
compiler artifact construction at the same budget and sampled location. The
release audit reports six failures in release digest, benchmark/load freshness,
runtime boundary, install manifest, and editor metadata. These results do not
prove full bootstrap, a fresh accepted release, or zero-Rust readiness.

### Exact-Arity Buckets

Exact message-arity cache records are now grouped into `.oox`-selected buckets.
Selectors beginning with `bytecode` use the first character after that prefix;
other selectors use their first character in a separate namespace. Full selector
comparison inside each bucket preserves collisions and first-match precedence.
Bucket names are checked before reading JSON, so a missing bucket remains a
cache miss rather than a throwing `Json.string` read. Transient misses/prefix
matches retain their existing selective invalidation, and all bucket state
resets at module initialization. No native provider API was added.

A compiled-VM regression populates 250 colliding `bytecodeAlpha` selectors plus
an isolated `bytecodeZulu` selector. The isolated warm lookup fell from 4,804 to
136 instructions, with a regression ceiling of 500. Tests cover colliding
selectors with different arities, missing buckets and keys, empty selectors,
the zero-arity prefix-only selector `bytecode`, and module reset. Existing
duplicate, prefix-invalidation, and warmed transient-hit regressions still pass.
This is not a constant-time map: bucket membership and colliding records are
still scanned, and adversarial collisions retain linear worst-case work.

The direct executable compiler self-rebuild still exceeds the unchanged
50,000,000-instruction budget, sampled in `skipBlock:`. The sampled stop does
not prove completion of class emission or any later phase. Full bootstrap and
release acceptance remain open.

Verification for exact-arity buckets on 2026-10-02: all 336 serial engine tests
and 64 CLI tests pass, all 81 sources typecheck, the native release binary
builds, and formatting/diff checks pass. All 249 package harness checks pass;
the complete `oox test` command still fails at executable self-rebuild.
`oox release` fails during compiler artifact construction at the same limit
and sampled `skipBlock:` location. Release audit reports six failures in
release digest, benchmark/load freshness, runtime boundary, install manifest,
and editor metadata. No fresh accepted release or zero-Rust completion is
established.

### Emitted Body Tails

Body emission now records the tokens after its closing brace as a compiler
result. `if`, `else`, and `while` emission snapshot that result immediately
instead of rescanning the emitted body with `afterBlock:`. Each parent body
records its own tail after nested emission returns. Empty and exhausted bodies
clear the result; module initialization resets it. Raw empty-token early exits
retain a scanner fallback. Class traversal still scans method boundaries.

A compiled-VM regression executes nested if/else and loop output, checks empty,
nested, and truncated body tails, and verifies module reset. Emitting a branch
with 200 print statements fell from 110,479 to 90,837 instructions (about 18%);
the regression ceiling is 95,000. The test uses the established 64 MiB native
compiler-test stack; production VM instruction and call-depth limits are not
increased. This measures branch emission, not total compilation or peak memory.

Direct executable compiler self-rebuild still exceeds the unchanged
50,000,000-instruction limit, sampled in `hasNextLookupToken` during call-arity
scanning. A changed sampled location does not prove emission completion or
bootstrap acceptance. No native provider was added or removed.

Verification for emitted body tails on 2026-10-02: all 337 serial engine tests
and 64 CLI tests pass; all 81 sources typecheck; the native release binary
builds; formatting and diff checks pass. All 249 harness checks pass, but the
complete `oox test` command fails at executable compiler self-rebuild.
`oox release` fails during compiler artifact construction at the same limit
and sampled call-arity scanning location. Release audit reports six failures
in release digest, benchmark/load freshness, runtime boundary, install manifest,
and editor metadata. No fresh accepted release, isolated install acceptance,
full compiler-in-child self-reproduction, or zero-Rust readiness is established.

### Single-Pass Initializers

Initializer collection now owns a local class cursor. Each initializer emitter
returns only its own block, and collection resumes from the emitted body tail;
method bodies are skipped in place. Previously the emitter recursively collected
the rest of the class, and its caller collected that same remainder again.
Clearing the body tail before each initializer prevents truncated declarations
from reusing a previous result.

The compiled-VM regression checks class boundaries, nested skipped methods,
empty and truncated input, parameter metadata, and exactly-once emission. Its
raw two-initializer scanner fixture emitted three blocks before the fix and
two afterward; this is not a claim of language-level constructor overloading.
A class with one initializer and 200 skipped methods fell from 94,319 to
43,325 instructions before adding the defensive tail reset. The regression
ceiling is 46,000. No execution budget or native provider changed.

Executable compiler self-rebuild still exceeds the 50,000,000-instruction
budget, sampled in `bytecodeIf:`. All 338 serial engine tests, 64 CLI tests, 81-source
typechecking, native release build, and formatting checks pass. All 249 package
harness checks pass, but the whole test command fails during self-rebuild.
Release fails during compiler artifact construction; the subsequent release
audit reports six failures. No fresh release or Rust-free acceptance is implied.

### Call-Arity Cursor Checks

Call-arity collection and its nested message/function argument scanners now
check cursor exhaustion directly instead of calling `hasNextLookupToken` for
each token. Argument counts, member-chain handling, bounded arity saturation,
truncated-input behavior, and cursor advancement are unchanged. No native
provider, execution budget, or call-depth limit changed.

A compiled-VM regression covers 2,000 nested message brackets and function
parentheses, ordinary literals, chained fields, empty input, truncation, and
nonzero starting counts. Message scanning fell from 130,192 to 118,181
instructions; function scanning fell from 140,242 to 128,231. Regression
ceilings are 120,000 and 130,000 respectively. These are scanner measurements,
not whole-compiler throughput or peak-memory measurements.

Direct executable self-bootstrap remains over the unchanged 50-million
instruction limit, sampled in nested static-call emission. This does not
establish class-emission completion or an accepted compiler artifact.

Verification on 2026-10-02: all 81 tests selected by the `compiler_` filter
pass (258 engine tests were not rerun in this batch), all 64 CLI tests pass,
all 81 sources typecheck, the native release build succeeds, and formatting
and diff checks pass. All 249 harness checks pass; the whole package command
and release compiler-artifact construction fail at self-rebuild's unchanged
instruction limit. Release audit reports six failures. The prior full engine
run passed 338 tests before this scanner change; no fresh full-suite or release
acceptance is claimed for this batch.

### Fused Arguments And Declaration Tails

Call argument emission now iterates with a local saturated arity count and a
local output buffer. Nested calls publish their results before the parent
publishes its own count, so child arities cannot replace parent arities. Known
argument forms no longer require a second counting scan. Raw unsupported
function/member forms retain the old count scanner as a compatibility fallback.
The result fields reset at module initialization. Regression coverage checks
eight arguments, literals, function values, nested functions, unsupported raw
forms, truncation, constant and inline-string emission, and executed nested
`String.concat` output. The 20-level nested-call fixture dropped from 82,138
to about 44,567 instructions before the defensive result-copy adjustment;
its final regression ceiling is 47,000.

Method collection resumes from the emitted body tail, cleared before each
method; class collection resumes from the method collector's remaining tokens.
Missing opening braces retain the old class scanner fallback. Adjacent classes,
nested method bodies, truncated declarations, and trailing functions are
covered. A 40-method/two-class fixture fell from 48,300 to 33,123 instructions,
with a 35,000 regression ceiling.

The direct `vm-bootstrap compiler/ooxc.oox` command now exits successfully
under the unchanged 50-million-instruction limit and 256-call-depth profile.
That command executes the emitted compiler but does not compare its returned
string with the persisted artifact; exact reproduction and full release
acceptance require the stronger compiler artifact verifier. No native provider
was added or removed, and language-owned ScalarVm self-reproduction remains a
separate gate.

Verification on 2026-10-02: the complete package test command passes all 249
harness checks and executable self-rebuild. All 341 serial engine tests pass
on a fresh final run. An earlier traversal regression expected the old cursor
buffer identity; its updated tail-buffer assertion passes without removing the
emission, constants, nested/truncated-body, or remaining-token checks.
`oox release` completes, including
exact persisted compiler and package-bytecode reproduction, compiled hello and
clock/ID execution, and installed launcher execution/self-reproduction/host ABI
checks from an isolated directory. Native release build, 64 CLI tests,
81-source typechecking, formatting, and diff checks pass. A fresh compiled HTTP
smoke reports six requests and zero failures; subsequent release audit reports
zero failures. The native host still supplies runtime providers.

The separate `runtime-compiler-self-probe.ooxh` gate fails at its unchanged
500-million parent-instruction limit in `replaceRecord:records:value:` during
ScalarVm buffer-record updates. Its child limit remains 50 million and the
deadline remains 180 seconds. Host-backed compiler self-reproduction does not
prove language-owned VM self-reproduction, native-provider removal, or full
production readiness.

### Native UTF-8 Strings

The direct native backend now admits immutable UTF-8 strings, with
language-owned JSON literal decoding, static scalar data, and once-only module
constant initialization. Generated operations cover concat/equality/prefixes,
Unicode scalar ordering and conversion, scalar/line views, identifier/digit and
whitespace predicates, Number-to-String conversion, and length-aware output.
NUL does not truncate strings or output. Slices and returned/local aliases
retain stable arena bytes.

Strings use a bounded 16 MiB process-lifetime arena and an 8 MiB composition
ceiling; literals have a 1,048,576-scalar decoding ceiling. There is no arena
reclamation yet. The native operand/local banks are shared and bounded; each
function reuses one argument array and fixed binding map rather than emitting
body-sized C stack storage. The emitter consumes one body cursor and buffers
generated instructions without repeated prefix rebuilding. Runtime helpers
and backend sources use sibling imports; import confinement was not relaxed.

Address/undefined-behavior-sanitized differential tests cover 275 strings,
Unicode/control/NUL/CRLF boundaries, surviving aliases, arena/composition
failures, invalid scalars, malformed JSON strings, and exact UTF-8 output
admission followed by rejection. The standalone string example generates an
HTML fragment from an empty environment on macOS. Compiler self-reproduction,
objects/collections, memory reclamation, OS providers, native server execution,
Linux evidence, model/staging/resource acceptance, and native installation
remain open.

Local acceptance on 2026-10-02: 357 engine tests and 64 CLI tests pass (one
cost-profile diagnostic remains ignored); 96 sources typecheck and 269 package
checks pass. Fresh release, exact compiler/package bytecode reproduction,
isolated installed-bundle reproduction/host ABI, security and release audits,
format checks, and a six-request compiled HTTP smoke pass. Both native samples
are rebuilt with `cc -O2`, run from `/private/tmp` with an empty environment,
and link only `libSystem`. The HTTP smoke skips model hydration and does not
establish AI or staging acceptance. The backend differential test gives each
independent emission a fresh VM execution budget, excluding external C
compilation time without widening runtime limits.

### Native Checked Integer Parsing

The generated native profile now supports `Number.parse` and `Number.parseOr`
with checked unsigned accumulation and exact signed 64-bit endpoints. Optional
ASCII signs and leading zeros are accepted; whitespace, Unicode digits,
trailing NUL, empty/sign-only input, and overflow are rejected. `parseOr`
validates the fallback kind even for valid text, and returns that fallback only
for invalid spelling. Parsing charges scanned bytes against the native
instruction/deadline budget without allocating arena storage. The compiler-owned
backend emits this implementation directly; no Rust parser is linked into the
generated executable. Compiler/emitter execution still uses the Rust host.

Focused differential and sanitizer coverage plus the packaged string example
exercise the native operations. Memory reclamation, object/collection storage,
compiler OS adapters/self-reproduction, native server execution, and broader
production resource/staging/platform gates remain open.

Local verification on 2026-10-02: 357 engine tests and 64 CLI tests pass (one
cost-profile diagnostic ignored), 96 sources typecheck, and all 269 package
checks pass. Fresh release, exact compiler/package bytecode reproduction,
isolated installed-launcher execution/reproduction/host ABI, security and
release audits, format checks, and the six-request compiled HTTP smoke pass.
The refreshed string sample produces seven expected lines from `/private/tmp`
with an empty environment, including `-9223372036854775808` and fallback `73`;
both native samples link only `libSystem`. Model hydration was skipped, so
the HTTP smoke does not establish model, staging, or native-server acceptance.

### Native Reclaimable String Storage

The generated native profile now replaces its process-lifetime bump arena with
bounded, non-moving mark/sweep storage. Constants, active operand/local entries,
and arguments for calls in progress are roots. Views preserve backing-allocation
identity; returned values become rooted before another allocation can occur.
Unreachable blocks are reclaimed and adjacent free blocks coalesce. Allocation
and descriptor exhaustion both trigger one collection/retry. Collection and
metadata scans consume the existing instruction/deadline budget. The byte heap
remains 16 MiB, individual compositions remain capped at 8 MiB, and at most
65536 allocation/free-block descriptors exist. This supersedes the earlier
native milestone's no-reclamation limitation, not the Rust VM's object storage.

Sanitized differential coverage keeps local/returned slices, pending operand
values, and constants alive while allocating over 150 MiB cumulatively. A
70000-allocation test forces descriptor reuse before byte exhaustion, and
live-heap/composition failures remain covered. The packaged native storage
sample prints `A`, `A`, and `reclaimed` after both workloads. CI includes it
for macOS/Linux; an actual completed Linux run is still required.

Fragmentation may reject allocations despite adequate total free space;
views pin entire backing allocations. Physical-memory/performance acceptance
for compiler-scale work and the server, objects/collections, compiler OS
adapters/self-reproduction, native server/installation, and model/staging gates
remain open. A local macOS `/usr/bin/time -l` run of the optimized storage sample
reported a maximum resident-set-size field of `20627456` and peak-memory-footprint
field of `20201904`; this is machine/workload evidence, not a production limit
or platform-wide acceptance result.

Local acceptance on 2026-10-02: 357 engine tests and 64 CLI tests pass (one
cost-profile diagnostic ignored); 97 sources typecheck and 271 package checks
pass. Fresh release, exact compiler/package bytecode reproduction, isolated
installed-launcher execution/reproduction/host ABI, security/release audits,
format checks, and a six-request compiled HTTP smoke pass. All three native
samples are rebuilt with `cc -O2`, run from `/private/tmp` with an empty
environment, and link only `libSystem`. Model hydration was skipped; no AI,
staging, Linux, Rust-free compiler, or native-server acceptance is claimed.

### Native Backend Regeneration

The native backend now emits the complete compiler C within the existing
80-million instruction / 2 MiB stdout compiler profile, without changing memory,
stack, local, depth, table or deadline ceilings. An uninstrumented binary emits
1349684 bytes exactly matching the preceding compiler C. A separate diagnostic
build measures 72747298 charged instructions for that successful workload.

The measured hot paths were interpreted full-table lookup, repeatedly scanning
constants, and copying the accumulated C output. Ordered name buckets retain
first-match numbering, with the original linear semantics for CR/LF-containing
tables and empty queries. Parameter and constant initialization use one cursor;
top-level C assembly uses `TokenBuffer.text`. Regression cases compare indexed
and linear results for duplicates, misses, empty records, NUL, Unicode and CR/LF
records. Existing native sanitizer/conformance coverage exercises emitted code
and rejection behavior.

`scripts/native-bootstrap-verify.mjs` builds explicit compiler/driver C seeds
with `cc`, then uses only those native binaries to compile the current compiler
and backend sources, compare persisted bytecode, regenerate both C files exactly,
build the regenerated binaries, and repeat bytecode/C equality checks. Every
native invocation uses an empty environment, isolated temporary directory,
explicit grants and the unchanged compiler profile. The current driver artifact
is 130110 bytes; the compiler artifact remains 560122 bytes. Initial seed
generation still uses the host bootstrap path. This is native regeneration
closure, not a claim that initial seeds, native package/install/server/AI
migration, physical-resource acceptance or Linux/staging gates are complete.

Verification on 2026-10-03: the native regeneration verifier passes both
generations. The full engine suite passes 377 tests and 64 CLI tests, with one
ignored diagnostic. Focused ASan/UBSan and optimized native tests pass; both
full compiler and driver C emissions also match exactly under a sanitized
native emitter, with no diagnostics (`ASAN_OPTIONS=symbolize=0` avoids the
empty-environment symbolizer warning). Both
profiling-script tests pass. All 103 sources typecheck and 283 package checks
pass. Fresh release verifies exact compiler/package reproduction and isolated
installed-launcher execution, self-reproduction and host ABI. Security audit
reports zero warnings; final release audit, formatting and diff checks pass.
The compiled host HTTP smoke completes six requests with zero failures, with
model hydration skipped. Native driver linkage lists only libSystem. These
results do not close physical-resource, native install/server/AI or
cross-platform/staging acceptance.

### Native Function Values and Constructor Statements

Named `.oox` function values now lower through `push_function` instead of being
rejected by the native backend. Forward references resolve to checked numeric
module identities. Parameters, returns, locals and object fields retain traced
display-name storage; Unicode/escaped/long names and the 512-function boundary
have native coverage. Complete output envelopes are checked before writing,
including the exact 64-KiB boundary and the next reference's rejection.
See [the function-value contract](native-c-backend.md#function-values).

The callback collection probe exposed a compiler defect: standalone keyword
constructors were silently omitted. They now emit real initialization followed by
`pop`, reuse existing argument/arity lowering, continue correctly through loops
and conditionals, and preserve class-name shadowing by local parameters. The
5,000-object callback probe now contains checked allocation instructions; removing
function-name tracing deliberately produces incorrect output under ASan/UBSan.
Source/bytecode/native fixtures check constructor side effects, and installed
commands reject missing constructor arguments before creating artifacts.

Local verification on 2026-10-03 (macOS ARM64): 389 engine tests and 64 CLI tests
pass, with two optional diagnostics ignored; all 72 native-script tests pass.
Full release verification passes 296 package checks across 113 sources (853,406
bytes), exact compiler/package reproduction, benchmarks and isolated installation.
A fresh compiled Rust-host smoke completes six requests with zero failures and
model hydration explicitly skipped. The full engine rerun was isolated from
package execution after one concurrent mock-model test failure; that test and the
entire serial rerun pass. No runtime/model behavior was changed to hide the failure.

The unchanged combined-entry gate admits 49,860,462 instructions and 713,761 output
bytes, leaving 139,538 instructions below 50,000,000. The new compiler image is
`build/install/native-callback-values-2026-10-03`. All 20 native regeneration
stages from explicit C seeds pass, including exact combined-entry regeneration;
relocated installed commands and ordinary/sanitized function-value execution pass.
All three HTTP corpora and 35 native driver wire transactions pass against this
image, including 16 routing transactions under sanitizers and the unchanged
cumulative output ceiling. Current source/image-bound evidence is retained in
`build/native-bootstrap-verification.json`, `build/native-command-verification.json`,
`build/native-http-framing-verification.json` and `build/native-tcp-verification.json`.

This is a callback-value prerequisite, not indirect invocation or callable
`Api.get:use:` completion. Native Request/Response handler integration, long-lived
resource scopes, production `serve`, remaining AI/providers, Linux/staging and
physical-resource acceptance remain open. The installed package CLI still uses
Rust; production readiness and zero-Rust completion are not claimed.

### UTF-8 Request Decoding

The shared bootstrap request decoder now percent-decodes into octets before
converting the result to UTF-8. Previously, `%` followed by a non-ASCII character
could slice inside a UTF-8 character and panic request processing; valid raw and
percent-encoded Unicode was also corrupted by byte-to-character conversion.
The regression test reproduced the panic on `%` followed by U+20AC before the fix.

Query keys/values, form keys/values and captured route parameters share this
decoder. Valid UTF-8 is preserved, `+` retains its existing space semantics,
malformed/truncated escapes remain literal, and decoding happens once (`%252F`
becomes `%2F`, not `/`). Invalid decoded UTF-8 uses replacement characters rather
than panicking. Embedded NUL handling and route/path validation are unchanged;
decoding is not a filesystem authorization or canonicalization step.

Focused tests cover all 256 escaped octets in upper/lower-case hex, mixed Unicode
and malformed escapes, multi-octet UTF-8, invalid/truncated sequences, duplicate
keys and single-pass decoding. Source and bytecode API handlers are checked for
identical query/form/route-parameter results and successful recovery on subsequent
requests. This is bootstrap HTTP hardening, not migration of URI decoding into
the native `.oox` server. Native typed callback signatures and public
Api/Request/Response integration remain open.

Verification on 2026-10-03: 392 engine tests and 64 CLI tests pass, with two
optional diagnostics ignored; all 72 native-script tests pass. A temporary
compiled API served six regression/recovery POST requests with exact UTF-8
response bodies and byte-counted Content-Length, including the formerly crashing
input. The package's separate six-request compiled load smoke also passes with
zero failures; model hydration was skipped and both listeners were stopped.
The first release attempt failed at an ONNX executor `recursive_mutex` crash
during doctor. A fresh doctor run passed without changing or bypassing the
executor; that intermittent failure remains a reliability concern.
The complete release retry subsequently passed all 296 package checks over
113 sources (857,098 bytes), exact compiler/package-bytecode reproduction,
benchmarks and isolated installed-launcher execution/self-reproduction/host-ABI
verification. Final release audit passes. No checks, limits or model requirements
were bypassed. The existing
native image's integrity was rechecked; no new native bootstrap image was needed
or regenerated for this Rust-host-only change.

### Checked Indirect Function Invocation

Function values now execute through `invoke`, `invoke:` and repeated `with:`
messages in source, bytecode and generated native C. Native dispatch uses a
checked module-local identity and immutable function table; it verifies selector
shape, selector arity and target bounds before entering the callee's existing
arity/depth/frame path. Callback boundaries do not reset instruction or output
budgets. Arguments remain collector roots during nested allocation.
See [the invocation contract](native-c-backend.md#function-values).

The expanded fixture checks stored callbacks, zero/two-argument calls, direct
function bindings, bare function returns, reassignment, parameter shadowing, and
a dynamically allocated String retained during 5,000 allocations inside a
callback. The installed-image rejection probe exposed incorrect local loads for
direct function bindings and bare returns; both now reuse the compiler's existing
identifier resolver. Local/parameter bindings still take precedence over global
functions. A declared class named `Function` retains normal class-message typing.

The expanded combined entry initially exceeded the unchanged 50,000,000 limit.
The compiler now avoids resetting a library-main skip flag for every token and
does not test declaration keywords on identifier tokens in static-call scanning.
Existing cross-function/message/initializer diagnostic tests and a repeated-main
normalization case cover these changes. Final fixed-limit admission is 49,781,298
instructions and 718,363 output bytes (absolute-path debug metadata), leaving
218,702 instructions. The larger diagnostic run was investigation, not acceptance.

Final verification on 2026-10-03 (macOS ARM64): 390 engine tests and 64 CLI tests
pass, with two optional diagnostics ignored; all 72 native-script tests pass.
Release passes 296 package checks over 113 sources (857,098 bytes), exact
compiler/package-artifact reproduction, benchmarks and isolated installed-launcher
execution, self-reproduction and host-ABI verification. Release audit passes.
A fresh compiled Rust-host smoke completes six requests with zero failures,
model hydration explicitly skipped; the server is stopped afterward.

The final native image is
`build/install/native-callback-invocation-final-2026-10-03`. All 20 exact native
regeneration stages pass from refreshed explicit C seeds. Relocated compile,
bytecode, lower, run, build and compiler self-build checks pass, including ordinary
and ASan/UBSan callback execution and three runtime invocation rejections.
All HTTP corpora and 35 native wire transactions pass, including 16 routing
transactions under sanitizers. Rolling evidence is retained in
`build/native-bootstrap-verification.json`, `build/native-command-verification.json`,
`build/native-http-framing-verification.json` and `build/native-tcp-verification.json`;
source, seed, artifact and image fingerprints are rechecked after release.

`Function` remains erased, with static invocation result `Object`. Owning
arguments move conservatively; borrowed callback signatures, typed function
generics and whole-signature runtime validation are not implemented. Value
operations continue to check kinds dynamically. Native Api/Request/Response
wiring, actual application handlers, long-lived request scopes, remaining
AI/providers, Linux/staging and physical-resource acceptance remain open.
This does not establish production readiness or the full zero-Rust end state.

### Language-Owned HTTP Routing

On 2026-10-03, `runtime/http-router.oox` adds a bounded registry, strict origin-form
target validation, raw path/query separation and segment parameters. Selection
uses case-sensitive methods and first-registration precedence, with explicit
HEAD overrides, GET fallback, automatic OPTIONS, 405/Allow and unsupported-method
501. Registration is transactional with sticky errors; malformed request targets
do not poison later lookups. Detached results preserve parameter isolation.
See [the router contract](http-router.md) for intentionally raw URI semantics and
the remaining callable-handler, decoding and production-admission boundaries.

The actual native transport driver now selects through this policy before
response encoding. The native socket adapter contains no router or URI logic.
Three independently bounded request/response/router corpora match exact output
through relocated installed native builds and ASan/UBSan execution. Routing
coverage includes 80 lookups, 16 invalid targets, 14 invalid registrations, four
invalid profiles, explicit limits, duplicates, precedence, raw URI preservation,
recovery and mutation isolation. The native driver passes 35 ordinary wire
transactions, including 16 routing cases repeated under sanitizers. Existing
framing, peer-reset recovery, connection budgets, cumulative output, deadlines,
handles, installed build/run and UTF-8/NUL response checks remain passing.

Current HTTP/TCP reports match final source hashes and the unchanged compiler
image `build/install/native-lazy-static-scope-2026-10-03`. Compiler/backend sources
are unchanged, so the previous 20-stage regeneration is applicable, not claimed
as rerun here. The full engine/CLI suites pass 389/64 tests, with two diagnostics
ignored; all 72 native-script tests pass. The compiled Rust host smoke completes
six requests with zero failures and hydration skipped.
All 293 package checks pass across 111 sources (850,272 bytes); exact compiler
and package bytecode reproduction and benchmarks pass. The combined-entry
budget is remeasured at 49,732,107 instructions and 711,539 output bytes, leaving
267,893 instructions under the unchanged 50-million ceiling.
Full release passes isolated installed-launcher execution, self-reproduction
and host ABI checks; release audit passes and security audit has zero warnings.

This advances native server policy, not full production readiness or callable
Api/Request/Response migration. Production `serve`, strict URI decoding,
authority/application admission, long-lived CPU/memory scopes, native CLI/AI,
Linux/staging, physical-resource and release-lifecycle gates remain open.

### Language-Owned HTTP Response Framing

On 2026-10-03, `runtime/http-response-framing.oox` replaces hand-written response
strings in the native transport driver. It owns fixed status lines, reserved
framing fields, octet-accurate Content-Length, HEAD body suppression and empty
204 responses. Strict ASCII field validation rejects injection and ambiguous
caller-supplied framing. Explicit body/custom-header/complete-head limits have
sticky diagnostics and transactional field rejection. See
[the response contract](http-response-framing.md).

Separate bounded request/response corpora compile through the relocated installed
native compiler and match exact output in empty environments and ASan/UBSan
execution. Response coverage includes 16 status/HEAD combinations, 44 UTF-8/NUL
body boundaries, 12 rejected field names, 34 rejected values, reserved framing,
exact/one-short head limits, unsupported statuses, repeated encoding, duplicate
Set-Cookie preservation and sticky failure. The native driver passes 19 ordinary
wire transactions; a separate fixture delivers six exact UTF-8/NUL body bytes
with a custom field. HEAD and this binary response also pass sanitizer wire
verification. Existing reset recovery, connection budgets, cumulative output,
deadlines, checked handles and installed build/run checks remain passing.

Current native reports bind the final response/driver sources to
`build/install/native-lazy-static-scope-2026-10-03`. Compiler/backend sources
did not change; the preceding exact 20-stage compiler regeneration remains
applicable, rather than being claimed as a fresh regeneration in this milestone.
Focused packaged checks pass in both conformance and bootstrap execution.
The full engine/CLI suites pass 389/64 tests (two diagnostics remain ignored),
all 70 native-script tests pass and the package suite passes 291 checks across
109 sources (833,887 bytes). Full release verification passes exact compiler and
package artifact reproduction, benchmarks, isolated installed-launcher artifact
execution, self-reproduction and host ABI checks. Release audit passes; the
security audit reports zero warnings. The unchanged combined-entry gate still admits 49,732,107
instructions and 711,539 bytes, leaving 267,893 instructions of headroom.
The compiled Rust host smoke completes six requests with no failures and model
hydration skipped. This is response framing, not full production readiness:
production `serve`, long-lived request CPU/memory scopes, native CLI/AI,
Linux/staging, physical-resource and release-lifecycle acceptance remain open.

### Lazy Static Validation Scope Capture

On 2026-10-03, static-call validation adopts the existing lazy scope pattern
used by function/condition validation. Each declaration boundary is recorded;
the secondary cursor captures its parameters/locals at the first recognized
static call, once per declaration. Unrecognized calls and declarations without
recognized calls no longer build/reset unused local initializer caches.
Arity/type validation and first-error ordering remain intact.

Focused eager-reference comparisons pass across functions, messages,
initializers, repeated/nested calls, reused local names, malformed arity and Tool
diagnostics. A 300-declaration workload drops from 488,729 to 282,635 validation
instructions. The fixed-budget combined-entry gate drops from 49,922,425 to
49,732,107 instructions, with 711,539 emitted bytes. This restores 267,893
instructions of headroom under the unchanged 50,000,000 ceiling, but remains a
tight scalability margin. Expanded diagnostic profiling corroborates the
measurement; it is not used as release acceptance.

The current image is `build/install/native-lazy-static-scope-2026-10-03`.
Fresh 20-stage native regeneration, exact IR/C reproduction, all five installed
commands, self-build/scoped grants/rejection checks, native HTTP corpus and
TCP/recovery/byte-budget/sanitizer checks pass. Engine/CLI tests pass 389/64 with
two diagnostics ignored; all 68 native-script tests and 289 package checks pass.
Compiler/package artifact reproduction and benchmarks across 107 sources
(826,269 bytes) pass. The compiled Rust host smoke passes six requests with no
failures and hydration skipped; the security audit reports zero warnings.
Native reports at that milestone were bound to this image and source state;
the response-framing milestone above refreshes the HTTP/TCP reports.
Full release additionally passes isolated installed-launcher execution,
self-reproduction and host ABI checks. Final release audit, formatting and
diff checks pass.

This is compiler headroom work, not a server migration. Long-lived CPU/memory
request scopes, production `serve`, complete native CLI/AI, Linux/staging,
physical-resource and release-lifecycle acceptance remain open. Image sections
below are historical.

### Native Connection Byte Budgets

On 2026-10-03, `build/install/native-connection-bytes-2026-10-03` adds explicit
`--connection-bytes <input> <output>` grants. Values independently narrow each
accepted connection's successful-byte allowance to 1 through 16777216. Grants
require the server capability and are validated before listener creation.
Input exhaustion returns -4 without reading another byte; oversized writes
return false before sending any part of that call. Exhaustion stays attached
to the handle until close. A new accept starts fresh connection counters,
while cumulative process byte, instruction, output, arena and time limits
remain unchanged. The HTTP driver handles exhaustion by closing without parsing
the status or attempting a response.

Three native fixtures verify exact input, exact output and output preflight
boundaries, sticky failure, and fresh allowances on the next connection. All
three pass under ASan/UBSan with recovery disabled. A separate normal/sanitizer
wire fixture delivers exactly 16 MiB over two accepted connections, then fails
on a third connection's attempted output byte. This is executable evidence that
connection renewal does not reset the process output ceiling. The cumulative
input guard remains implemented but full 16 MiB input-exhaustion wire coverage
is not claimed. Small grants work through both the packaged HTTP driver and
installed `run`; zero-padded and inclusive-maximum values pass, and 17 invalid
grant sets fail before port output. Existing wire/peer-recovery, HTTP corpus,
checked-handle, deadline and sanitizer cases remain green.

Fresh 20-stage native bootstrap, exact IR/C regeneration, all five installed
commands and isolated self-build pass. Engine/CLI tests pass 388/64 with two
diagnostics ignored; all 68 native-script tests and 289 package checks pass.
Full release passes exact artifact reproduction, benchmarks across 107 sources
(825,827 bytes), isolated installation/self-reproduction and host ABI checks.
The six-request compiled Rust host smoke has zero failures with hydration
skipped; release/security audits, formatting and diff checks pass.
Combined compiler admission uses 49,922,425 of the unchanged 50,000,000
instructions and emits 710,984 bytes, leaving only 77,575 instructions of
headroom. Compiler scalability is an increasingly tight remaining gate.

Current native reports bind this image and source state. This is per-connection
byte accounting, not a complete keep-alive request budget or daemon profile.
Production `serve`, long-lived CPU/memory request scopes, typed transport errors,
opaque ownership, concurrency, TLS/IPv6, body storage, native CLI/AI and
Linux/staging/physical-resource acceptance remain open. The process ceiling is
still 180 seconds. Image sections below are historical.

### Native TCP Peer Recovery

On 2026-10-03, `build/install/native-peer-recovery-2026-10-03` adds recoverable
peer failures to the native transport. Connection reads return -3 for reset,
aborted, broken-pipe, disconnected and timed-out peer errors; writes return
false. The failure remains attached to that checked handle until close, and
the next accepted handle starts clean. Aborted pending accepts retry inside the
original deadline. Invalid handles, descriptor/setup/poll errors, unrelated I/O
errors and cumulative resource limits remain fatal. No budgets are reset or
increased, and EOF still permits half-close responses.

The packaged HTTP driver closes a failed peer without parsing the negative
result or attempting a response. Two real-wire recovery fixtures acknowledge
acceptance before RST, then answer a second client in the same native process:
one wraps the actual HTTP driver in a bounded two-connection loop, and one
forces send failure. Sticky read/write failure and generation advancement pass;
both fixtures also pass under ASan/UBSan with recovery disabled and no stderr.
The existing 18 ordinary wire cases and binary sanitizer transaction pass.
These tests do not replace the packaged single-connection driver with a daemon.

Fresh 20-stage native bootstrap, exact IR/C regeneration, all five installed
commands, isolated self-build and scoped grants, compiler rejection checks and
the native HTTP policy corpus pass on this image. The engine/CLI suite passes
388/64 tests (two diagnostics ignored); all 68 native-script tests and 289
package checks pass. The compiled Rust host smoke passes six requests with zero
failures and hydration skipped; the security audit reports zero warnings.
Current native reports bind this image and current source hashes; the TCP report
separately records two ordinary and two sanitizer peer-recovery cases.

The full release passes exact compiler/package artifact reproduction, benchmarks
across 107 sources (824,362 bytes), isolated installed-launcher execution,
self-reproduction and host ABI checks. Combined compiler admission measures
49,891,445 of the unchanged 50,000,000 instructions with 709,974 output bytes,
leaving only 108,555 instructions of headroom; compiler-budget scalability
remains a risk, not an excuse to increase the gate.
Final release audit, security audit, formatting and diff checks pass.

Production `serve` migration, long-lived per-request resource accounting,
complete typed transport errors, opaque ownership, concurrency, TLS/IPv6,
body storage, native CLI/AI and Linux/staging/physical-resource acceptance
remain open. Native execution still has the 180-second process ceiling.
Earlier image sections below are historical.

### Native TCP Transport

On 2026-10-03, the actual `.oox` request/body/Host policies receive raw TCP bytes
through a bounded generated-C POSIX adapter in the fresh image
`build/install/native-tcp-2026-10-03`. The packaged
`runtime/native-http-transport-driver.oox` owns admission and fixed responses;
the adapter does not parse HTTP or choose routes. Native compiler signature,
arity, capability and runtime grant checks reject unauthorized listener access.
There is one explicit IPv4 listener and at most one live checked connection,
with a shared absolute connection deadline and cumulative byte ceilings.

Native wire verification passes 18 ordinary transactions, plus a binary
ASan/UBSan transaction: nine malformed requests, two truncated half-closes,
all 256 body octets, invalid/undeclared grants, closed/stale handles, connection
admission, accept/read/write deadlines, partial-send timeout and listener rebind.
Installed `build` and isolated `run` application listener grants both pass.
Image/source/artifact-bound evidence is `build/native-tcp-verification.json`.
The Ubuntu/macOS workflow now executes and retains it; no remote Linux result
is claimed. See [the provider contract](native-tcp-provider.md).

The first full native bootstrap attempt failed at the unchanged string arena
ceiling while assembling combined-entry C. Final emission now uses the existing
TokenBuffer builder instead of nested whole-output concatenation. Fresh
20-stage native self-regeneration, exact IR/C reproduction, installed command
self-build, scoped grants and compiler rejection checks pass with unchanged
quotas. Combined compiler admission uses 49,881,144 of 50,000,000 instructions
and emits 709,641 bytes with absolute-path metadata, leaving 118,856 instructions
of headroom. Portable compiler/driver/entry artifacts are 567,704/139,540/709,266
bytes, separately reproduced rather than inferred from that host measurement.

Final verification passes 388 engine tests and 64 CLI tests (two diagnostics
ignored), all 68 native-script tests and all 289 package checks across 107 sources
(823,623 bytes). Full release passes artifact reproduction, benchmarks and
isolated installation, self-reproduction and host ABI checks. Native HTTP corpus
and sanitizer checks pass on the fresh image. Compiled host HTTP smoke completes
six requests with zero failures, with hydration skipped; release/security audits,
formatting and diff checks pass. The host smoke still exercises Rust integration.
Current native reports are `build/native-bootstrap-verification.json`,
`build/native-command-verification.json`, `build/native-http-framing-verification.json`
and `build/native-tcp-verification.json`; image sections below are historical.

This is a bounded wire driver, not production `serve` migration or a deployable
daemon. Native execution still has a 180-second process ceiling. Long-lived
request budgets, recoverable I/O errors, opaque handle ownership, IPv6/TLS, body
storage, general responses and routing, scheduling/cancellation, native CLI/AI,
physical-resource, Linux/staging and signed lifecycle gates remain open.

### Native HTTP Policy Execution

On 2026-10-03, the actual `.oox` HTTP request/body/Host policies compile and
execute through the relocated installed native image
`build/install/native-block-rejection-2026-10-03-final`, without invoking the Rust
launcher. `scripts/native-http-framing-smoke.mjs` verifies an explicit oracle
under the optimized default-profile executable and an ASan/UBSan executable with
recovery disabled. Coverage includes 88 chunk boundaries, 87 truncated prefixes,
all 256 body octets, 14 malformed requests, 41 Host authorities, 32 rejected
header controls, UTF-8 byte accounting, sticky transactional failure and exact
limits. Ordinary execution is empty-env; instrumentation uses a minimal
symbolizer environment recorded in the report. Quotas remain unchanged.

The source/image/artifact-bound report is
`build/native-http-framing-verification.json`. The Ubuntu/macOS workflow now
executes and retains this check; remote CI results remain unverified. This is
native policy execution, not migration of the live listener: raw socket access,
target/authority routing, body delivery, deadlines, scheduling and native server
integration still require implementation. Full zero-Rust and production
readiness remain open. See [the verification contract](http-request-framing.md).

Final focused verification: ten existing HTTP engine regressions and all 67
native-script tests pass. Fresh release verification passes 289 package checks
across 106 sources, exact compiler/package-artifact reproduction, benchmarks,
isolated installed-launcher execution, self-reproduction and host ABI checks.
Compiled host-server smoke completes six requests with zero failures, with model
hydration skipped; release audit, zero-warning security audit, formatting and
diff checks pass. The host-server smoke still exercises Rust listener integration.
The full engine/CLI suite was not rerun for this script/CI/documentation-only
milestone; earlier full-suite evidence is recorded separately below.

### Executable Block Rejection

A native probe confirmed that `fn main() { println("truncated");` previously
compiled successfully despite its missing closing brace. Existing `.oox` body
scanners now retain the first required opening/closing-block diagnostic and
propagate it through executable bytecode emission. Functions, unused functions,
nested control flow, classes, initializers and messages have focused rejection
coverage. Imported library `main` filtering preserves its incomplete-block
diagnostic, and a valid subsequent compilation resets the failure state.
This is executable-body EOF hardening, not complete grammar/parser parity.

The larger compiler initially exceeded the unchanged 50-million package
instruction limit during debug metadata emission. First-character declaration
prefiltering in the existing combined name scan restores admission without
raising quotas or adding another whole-source scan. Differential tests preserve
name tables, malformed declaration handling, CRLF and reset behavior; the
10,006-token workload uses 170,244 instructions versus 310,235 for the same
scanner with its prefilter replaced by an always-admitting guard. Fresh combined
compiler admission uses 49,406,054 instructions and emits 698,286 bytes with
absolute-path metadata, leaving 593,946 instructions of headroom. Portable
artifact byte counts are separately verified, not inferred from that measurement.

Full package verification caught an initial overly broad EOF check in a helper
also used for legal statement continuations. Required opening-block checks now
stay in declaration/block scanners, while continuation EOF remains legal. The
packaged object program and native constructor-in-loop execution are positive
regressions alongside the rejection corpus; no valid source fixture was weakened
to obtain a pass.

Final macOS ARM64 evidence on 2026-10-03: 387 engine tests and 64 CLI tests pass
(two diagnostics ignored), along with 64 native-script tests and all 289 package
checks across 106 sources. Full release verification passes exact compiler/package
reproduction, benchmarks and isolated installed-launcher execution,
self-reproduction and host ABI checks. Release audit, security audit (zero
warnings), formatting and diff checks pass. Fresh compiled host HTTP smoke
completes six requests with zero failures, with model hydration skipped.

The final image is `build/install/native-block-rejection-2026-10-03-final`.
Fresh 20-stage native bootstrap verification passes; relocated installed-command
self-build reproduces IR and C exactly. Ten truncated-source cases are rejected
by all four source commands with no stdout or published build destination.
Constructor continuations, bare functions, hello execution and scoped grants
also pass. Compiler IR is 564,825 bytes, combined entry IR is 697,911 bytes and
entry C is 1,751,235 bytes. Current image-bound evidence is retained in
`build/native-bootstrap-verification.json` and
`build/native-command-verification.json`; older image sections below are
historical. Native compiler/program execution uses empty environments, while
host Xcode linking requires access outside the Codex filesystem sandbox.
Complete grammar validation, full native CLI/server/AI migration, physical
resource, Linux/staging and signed bundle lifecycle gates remain open. This
is not production readiness or complete Rust removal.

### Scoped Native Application Execution

Native `run <source> [compiler options] -- [application options]` now separates
compilation from application capabilities. Compiler options are parsed by their
declared argument widths, so a literal `--` configuration value is not treated
as a separator. Argument forwarding preserves spaces, newlines and shell
metacharacters without eval or text serialization. No separator means no
application grants, preserving the previous least-privilege default. Only `run`
supports forwarding; `build` continues to create an independently invoked program.

Compiler and application configuration, file snapshots and resource profiles are
isolated. The compiler root/import files are not application grants, and an
application grant cannot resolve a compiler import. Application grant validation
stays in the generated runtime before language entry, including duplicate and
unknown-option rejection. Existing resource limits and empty environments are
unchanged. This improves native application execution, not native HTTP serving,
AI providers, full package command replacement or production acceptance.

On 2026-10-03, `build/install/native-scoped-run-2026-10-03` passes fresh
20-stage native bootstrap verification and the relocated native-image smoke,
including installed self-build with exact IR/C reproduction, configured
application execution, compiler-only import visibility, application-only import
denial, missing application grants, and duplicate/unknown application options.
The packaged native capability example also runs through `run` with explicit
application grants and produces `native`, `true`, `false`, `true`. All 64 native
script tests pass. Full release verification passes 289 package checks, exact
compiler/package reproduction, benchmarks and isolated installed-launcher
execution/self-reproduction/host ABI checks. Release audit, formatting and diff
checks pass. Security audit reports zero warnings, and compiled host HTTP
smoke completes six requests with zero failures, with hydration skipped.
Current reports are `build/native-bootstrap-verification.json` and
`build/native-command-verification.json`; their image manifest binding is verified.
Older native-image sections below are historical. Host linker access outside the
Codex filesystem sandbox remains necessary for the strict empty-environment
smoke; no Linux/staging or physical-resource acceptance is claimed.

### Staged Native Compiler Builds

Installed native `build` and `run` now use separate source-to-IR and IR-to-C
invocations before linking. Both stages validate their output envelopes and
preserve native failure status; intermediate output remains private. Neither
resource quotas nor per-invocation deadlines are increased or reset. The
stdout-only `compile` command remains combined. Compiler-scale self-builds use
the existing explicit `--resource-profile compiler` option and import grants.

The image smoke now builds the bundled compiler through the installed `build`
command from a relocated image, then compares the newly built executable's
self-emitted IR and C against the verified bundled artifacts. This is executable
self-build acceptance, not a mock launcher assertion. Focused launcher tests
also cover lower-stage diagnostic envelopes and runtime failures without partial
stdout or published build output.

On 2026-10-03, the macOS ARM64 image at
`build/install/native-staged-build-2026-10-03` passes fresh 20-stage bootstrap
verification and relocated installed-command self-build with exact IR and C
reproduction. All five installed commands, compiler failure status, and bare
function execution pass the strict empty-environment smoke. The focused native
script suite passes 60 tests, and package release checks pass 289 tests. Full
release verification passes exact package artifact reproduction, benchmarks,
isolated installed-launcher execution/self-reproduction and host ABI checks;
release audit, formatting and diff checks pass. Security
audit reports zero warnings; the compiled host HTTP smoke completes six requests
with zero failures, with hydration skipped. Current image evidence is retained
in `build/native-bootstrap-verification.json` and
`build/native-command-verification.json`; the older command image below is
historical. Host Xcode linking still requires access outside the Codex filesystem
sandbox. No remote Linux/staging, physical-resource, full native CLI/server/AI,
or signed bundle lifecycle acceptance is claimed.

### Native Compiler Commands

The version-2 compiler-only image at
`build/install/native-command-suite-2026-10-03` provides installed `bin/oox`
commands for `bytecode`, `compile`, `lower`, `build`, and `run`, with no Rust
fallback. The temporary POSIX launcher handles explicit source grants, compiler
failure envelopes, host C linking, exclusive new build directories, private
scratch cleanup, and direct-child signal cancellation. Compiler semantics remain
owned by `.oox`; this does not replace the normal Rust-backed package CLI.
See [the command contract](native-c-backend.md).

Fresh relocated-image execution verifies all five commands, exact IR and C
reproduction, hello compilation/execution, and compiler-error exit status with
no partial stdout. A compiler header diagnostic now rejects truncated
parenthesized function headers while preserving existing bare borrowed-parameter
functions, verified in both focused tests and actual native execution. This is
not complete syntax-parser parity. The image has nine manifest-bound payloads;
legacy version-1 images remain verifiable without claiming installed commands.

Final local verification on 2026-10-03 passes 385 engine tests and 64 CLI tests
(two diagnostics ignored), 56 native-script tests, 289 package checks across
106 sources, and fresh 20-stage native bootstrap reproduction. Compiler IR is
562,513 bytes, combined entry IR is 695,599 bytes, and entry C is 1,745,739 bytes.
The unchanged 50-million-instruction host compiler regression uses 49,903,584
steps, leaving only 96,416 steps of headroom; no quota was raised. Absolute-path
metadata produces 695,974 bytes in that measurement, distinct from portable IR.
Full release verification, security audit (zero warnings), release audit,
formatting and diff checks pass. Compiled host HTTP smoke completes six requests
with zero failures, with model hydration skipped.

Current evidence is retained in `build/native-bootstrap-verification.json` and
`build/native-command-verification.json`. The strict command smoke ran outside
the Codex filesystem sandbox because the host Xcode linker needs SDK/cache
access; native compiler and compiled-program execution still use empty
environments. No stderr assertion was waived. Older image sections below are
historical evidence, not the current command-image proof.

Full package CLI, server and AI provider migration, process-tree containment,
physical-resource acceptance, Linux/staging execution, and signed native bundle
install/upgrade/rollback gates remain open. The POSIX launcher and host C linker
are still platform dependencies. This is not full production readiness or
complete Rust removal.

### Native Compiler Image Export

`scripts/native-bootstrap-verify.mjs --export <new-directory>` now exports the
freshly verified second-generation native compiler, bundled compiler/backend
sources, combined IR, generated C and bootstrap report. The eight payload files
are bound by an exact-path/size/SHA-256 manifest; bootstrap evidence independently
binds source, C and IR fingerprints. Existing directories and dangling symlinks
are refused rather than overwritten. Verification rejects changed payloads,
symlink roots/directories/files, unsafe or duplicate manifest paths, failed
bootstrap stages and wrong platform/architecture. Unsigned manifest integrity
does not prove release authenticity.

The macOS ARM64 image at `build/install/native-compiler-2026-10-03` passes fresh
20-stage bootstrap verification. `scripts/native-compiler-image-smoke.mjs` then
relocates the image outside the checkout, reproduces its bundled IR and C exactly,
compiles a hello source to C and executes the linked program. Native execution
uses empty environments, isolated working directories and explicit grants; no
Rust launcher or Node runtime is needed by the native executable. Node and a
host C compiler remain producer/verification dependencies. Evidence is retained
in `build/native-bootstrap-verification.json` and
`build/native-image-verification.json`. CI now exports and smoke-verifies images
on its platform matrix, but this local run does not prove that remote matrix.

All 39 native script tests pass, including rehashed same-size IR rejection and
failed-bootstrap/no-export checks. Optimized engine/CLI tests pass 384 plus 64,
with two diagnostic tests intentionally ignored. Security audit reports zero
warnings; formatting and diff checks pass. This compiler-only installation does
not change package sources. The full release passes all 289 package checks,
exact compiler/package artifact reproduction, benchmarks and isolated installed
launcher/self-reproduction/host-ABI verification; the final release audit passes.
The image does not replace installed `bin/oox` package/server/AI commands. Native CLI/provider
migration, bundle upgrade/rollback, physical resource acceptance and
Linux/staging acceptance remain open.

### Host Compiler Admission

The combined root example now builds through the host compiler VM without
raising its 50000000-step budget. The absolute-path diagnostic falls from
55249879 to a default-budget regression at 49762015 steps (roughly 9.9% less).
The test first bootstraps the `.oox` compiler artifact under its own unchanged
host budget, then compiles the real combined graph and parses the emitted IR.
The 237985-step margin is deliberately visible and remains regression-gated.

Compiler changes batch whitespace, use exact delimiter-guarded keyword membership,
skip import scans only when `import` is absent, skip impossible syntax token
categories, and keep shared cursor aliases/previous-token state local in hot
validation loops. Previous-token publication at EOF and cursor state match the
prior per-token implementation. Differential tests retain malformed/truncated
declarations, static/tool calls, Unicode/NUL/prefix/multiline words, string escapes,
raw and escaped newlines, and Unicode whitespace coverage. Source-rewrite reference
tests retain their original state and minimum work-reduction assertions.

The fresh 560147-byte compiler and 693233-byte combined package IR pass the strict
20-stage native bootstrap verifier. Compiler/driver and two combined generations
reproduce IR and C exactly, then the regenerated combined image compiles and runs
nested source under the default profile. Initial seeds are explicit, source grants
are immutable snapshots, native executions have empty environments and isolated
directories, and no Rust launcher is invoked by that verifier. Physical resource
acceptance remains false; measured RSS does not substitute for platform/deployment
acceptance. Current native diagnostic costs are 59619517 self-compilation,
76186830 combined frontend, and 66403814 combined lowering, with 1739767 C output
bytes. Independent production executions pass unchanged native limits.

Final verification passes 384 optimized engine tests and 64 CLI tests, with two
explicit diagnostic tests ignored; all 289 package checks and 12 native script
tests pass. Full release reproduces compiler/package artifacts exactly and
verifies the installed launcher, self-reproduction and host ABI from an isolated
directory. Security audit passes with zero warnings and release audit passes.
The configured localhost smoke test completes six requests with zero failures,
with model hydration explicitly skipped. `build/oox-native` independently emits
hello C under the default native profile and its compiled executable prints the
expected greeting in an empty environment. Formatting and diff checks pass.

This supersedes the package-budget failure below. Installed native CLI/provider
migration, physical resource acceptance, Linux/staging evidence and the broader
production gates are still open.

### Combined Native Entrypoint: Package Gate Open

`oox-native.oox` now executes source-to-IR, IR-to-C, and ordinary source-to-C
through explicit bytecode/lower/compile modes. Exclusive ownership branches pass
package typechecking (106 sources). Guarded JSON numeric name indices replace
language-level bucket traversal, retaining first-match duplicates, newline/CR
fallback, empty-query cursor semantics, and strict native missing-field errors.
Focused tests compare source and VM behavior, Unicode/NUL/prefix/missing queries,
and bounded dispatch for 512 same-prefix names.

Two scratch native generations reproduce 696054 transport IR bytes and 1745691
C bytes exactly under the unchanged compiler profile, without the Rust launcher
during native execution. A nested-import source compiles through the combined
image under the default profile and its executable prints `nested import`.
Unknown modes produce the expected compiler diagnostic with explicit preflight
grants. Diagnostic frontend/lowering work is 79312951/66745900 steps. Independent
uninstrumented runs pass the 80-million ceiling; the 16 MiB arena, 8 MiB string
bound, 2 MiB compiler output limit and other quotas remain unchanged.

Optimized Rust verification passes 382 engine and 64 CLI tests (one engine test
ignored), all 289 package checks, and 12 native verifier-script tests;
formatting/typechecking and security audit pass with zero warnings.
However, `./bin/oox release` fails building the combined root example through
the existing host compiler VM at 50000000 steps. Release audit reports eight
failures against stale package-dependent artifacts. This is a real remaining
gate, not production readiness. The extended native verifier requires a fresh
packaged combined IR artifact and refuses to report success when it is missing.
Initial seeds, installed native CLI/provider migration, physical resource
acceptance, Linux/staging evidence and the broader production gates remain open.

### Native Substring Skip Search

The `.oox` native backend now emits a bounded byte-oriented skip search for
needles of at least four bytes in spans of at least 64 bytes. A fixed 256-entry
automatic `size_t` table has no arena allocation or persistent ownership.
Preprocessing, alignment probes and individual comparisons retain charged work
and periodic deadline checks. Short searches and single-byte cache behavior are
unchanged. Guarded advancement and reverse-index bounds preserve empty, longer,
NUL, Unicode-byte and overlapping/repeated-prefix behavior.

A focused generated-C ASan/UBSan test checks 17,160 deterministic byte cases,
explicit UTF-8/NUL tails, repeated prefixes, late matches and threshold boundaries
against an independent forward reference. Its 32 KiB late match costs fewer
than 20,000 steps, while a reverse-search adversarial input still fails its
20,000-step profile without output. The existing full native-backend budget
test was adjusted to the new algorithm's repeated-suffix worst case, not removed.

Native self-compilation measures 61797685 steps, down from 64495819, and its
562967-byte persisted artifact is unchanged. The actual updated combined
frontend/backend source now compiles under the unmodified 80-million profile:
79019042 diagnostic steps and 693842 stdout bytes including transport newline.
This closes combined source-to-bytecode admission, not native CLI acceptance.
The rebuilt native driver still fails combined bytecode-to-C lowering under
the unchanged profile with zero output. A separate diagnostic measures 94903214
steps and 1740320 C stdout bytes. The entrypoint remains unpackaged; lowering
cost, native install/server/AI, physical-resource policy and Linux/staging
acceptance remain open. No production limits were raised.

Verification on 2026-10-03: the full optimized suite passes 381 engine tests
and 64 CLI tests, with one ignored diagnostic. The focused generated-runtime
search test and full native-backend ASan/UBSan conformance/budget checks pass.
Fresh release passes all 285 package checks, exact compiler/package reproduction,
105-source benchmarks and isolated installed-launcher execution/self-reproduction/
host ABI. Fresh host-seed compiler C matches native emission exactly, and both
native regeneration generations plus nested-import compile/lower/execute remain
exact. The compiler artifact remains 562967 bytes; the updated driver artifact
is 130526 bytes. Sanitized native self and combined source compilation produce
exact artifacts with no diagnostics. Default 50-million self admission still
fails with zero output. All 11 Node tooling tests, security/release audits,
formatting and diff checks pass. Compiled host HTTP smoke passes six requests
with zero failures, with model hydration skipped. This does not establish native
CLI installation, native server/AI, physical-resource or Linux/staging acceptance.

### Buffered Compiler Constants And Library Scan

The frontend accumulates constant records in a `TokenBuffer` and materializes
them once with `text`, preserving literal order, duplicate records, indices and
terminal newlines. Inline emission does not mutate the constant table. Each
`bytecodeText` invocation replaces the buffer and resets the count, including
when the next module has no constants. The scalar lexer probe now admits and
asserts two fixed buffers (compiler constants and lexer tokens), rather than
one; production resource ceilings are unchanged.

Imported library tokens are normalized through `TokenCursor.remaining`. When
the normalized stream cannot contain `fn` followed by `ident main`, the frontend
returns it directly. Potential matches retain the existing depth-aware scan;
`mainHelper` false positives are safe, nested declarations remain intact, and
CRLF, blank lines, trailing newlines and truncated `main` headers retain their
previous behavior. A focused 10,000-token absence case uses fewer than 100
host-bytecode instructions instead of per-token bytecode dispatch.

On 2026-10-03, the rebuilt native compiler self-compiles in 64495819 diagnostic
steps, down from 66757606. The combined frontend/backend workload falls from
86233226 to 83374602 steps, saving 2858624, but still fails the unchanged
80-million production profile with zero output. The combined entrypoint remains
unpackaged. The current compiler artifact is 562967 persisted bytes (562968
including the native stdout transport newline); native self output matches the
fresh package artifact and generated compiler C matches fresh host-seed C.
Diagnostic builds do not change production limits or establish physical-resource,
native install/server/AI, Linux or staging acceptance.

Verification: the full optimized engine suite passes 380 tests plus 64 CLI
tests, with one ignored diagnostic. Focused debug tests cover constants,
module-reset behavior, normalized library scanning and the corrected two-buffer
scalar lexer contract; the debug native backend ASan/UBSan test also passes.
The initial debug/package attempts exposed fixture expectations for the old
buffer count and an incorrect test expectation for inline Bool printing; these
were corrected, not bypassed. Fresh release passes all 285 package checks,
exact compiler/package reproduction, 105-source benchmarks and isolated
installed-launcher execution/self-reproduction/host ABI. Two-generation native
bootstrap and nested-import execution remain exact. Sanitized native compiler
self-compilation is exact with empty diagnostics; all 11 Node tooling tests,
security and release audits, formatting and diff checks pass. Compiled host HTTP
smoke passes six requests with no failures; model hydration was skipped.

### Canonical Native Imports

The `.oox` frontend no longer rejects every slash-containing import. It now
accepts canonical relative directory components while rejecting absolute/empty
paths, empty and dot components, double-dot sequences (including the previous
conservative basename rejection), backslashes, colons, controls/DEL and paths
over 4096 Unicode scalars. Focused tests cover valid nested/Unicode/space/hidden
names, unsafe forms, recovery after rejection and exact 4096/4097-character
boundaries. Import depth/source-count limits and explicit-source grants are
unchanged; allowing a relative directory does not authorize ambient reads.

The packaged `examples/nested-import-main.oox` imports its library twice. The
frontend emits one import/module and removes the library `main`; the native
executable prints only `nested import`. The bootstrap verifier compiles this
graph with the regenerated native compiler, checks persisted bytecode equality,
lowers it with the regenerated native backend, builds it with `cc`, and executes
it under the default native profile. These three additional measured stages
and both sample source hashes join the CI evidence report. Native tests also
observe frontend diagnostics for traversal and an ungranted nested module.
Compiler diagnostics remain stdout values at the low-level entrypoint; artifact
format checks are required rather than interpreting exit zero as compilation
success.

The current compiler artifact is 562905 bytes; native self-reproduction and both
C regeneration generations remain exact under the unchanged compiler profile.
The self diagnostic charges 66757606 instructions in the 16 MiB arena; default
admission still fails with zero output. Compiler C emitted natively matches the
fresh host-seed emission exactly. The 64 MiB arena diagnostic is separate and
does not change production ceilings.

An experimental combined frontend/backend entrypoint exposed this import
restriction. With the path fix it reaches 86233226 charged instructions and
693364 transported bytecode bytes in a diagnostic build, but the uninstrumented
80-million profile still rejects it with zero output. That entrypoint was not
packaged; combining the two native tools remains a measured optimization gate,
not an accepted native CLI. Native install/server/AI, physical-resource policy,
Linux and staging acceptance remain open.

Verification on 2026-10-03: 378 engine tests and 64 CLI tests pass, with one
ignored diagnostic. Focused native ASan/UBSan and optimized tests pass, as do
the sanitized nested-import/traversal checks and all 11 Node tooling tests.
All 105 sources typecheck and 285 package checks pass. Fresh release verifies
exact compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI. Native C seed comparison and the expanded
two-generation/nested-source verifier are exact. Both audits, formatting,
workflow YAML and diff checks pass; compiled host HTTP smoke completes six
requests with zero failures and model hydration skipped. No Linux/staging,
native packaging/server/AI or physical-resource acceptance is claimed.

### Native Bootstrap Resource Evidence

The native bootstrap verifier now measures all eight native invocations across
the seed and regenerated generations with a small macOS/Linux OS probe. It
records monotonic elapsed nanoseconds, child user/system CPU microseconds,
normalized peak resident bytes, termination/timeout status and stdout bytes.
No language VM instrumentation, instruction ceiling, arena quota or deployment
limit changed. Native inputs are immutable fingerprinted snapshots; tracked
repository files must still match those snapshots before success is reported.

The probe forwards SIGINT/SIGTERM, kills and reaps children after its independent
190-second watchdog, and preserves child exit/signal status. The native deadline
remains 180 seconds. Strict decoding rejects missing/invalid measurements,
extra native diagnostics and multiple reports. Six new tests cover literal
argument/output preservation, child failures/signals, timeout cleanup, forwarded
termination, malformed arguments and contaminated measurement records; all
11 Node tests pass. CI runs them before publishing its existing bootstrap
evidence artifact, which now includes per-stage resource records, the probe
source hash and native C build flags.

Final local macOS arm64 observations: native self-compilation peaks at 47398912
resident bytes (about 45.2 MiB), and full compiler C emission at 43220992 bytes
(about 41.2 MiB). Self-compilation took about 0.42-0.48 seconds and compiler C emission
about 0.38-0.44 seconds in that sample, including fork/exec/wait. Both generations
retain byte-identical artifacts. These are host-specific samples, not guaranteed
latency/RSS limits. Measurements exclude C compilation, the Node verifier,
aggregate concurrent memory, deployment footprint and long-running server/AI
behavior. `physicalResourceAcceptance` remains false; target-host acceptance
policy, Linux execution and staging evidence remain open.

This milestone changes diagnostic tooling/CI only. The current 103-source
typecheck, security/release audits, workflow YAML validation, formatting and
diff checks pass. The prior full engine/package/release results remain separate
evidence; those suites were not rerun for the resource probe.

### Native Bootstrap CI Gate

The macOS/Linux platform workflow now generates fresh driver C after its fresh
compiler C seed, then runs the two-generation native bootstrap verifier rather
than stopping at native hello compilation. Node 22 is selected explicitly.
Successful jobs publish a platform-specific JSON evidence artifact containing
platform/architecture, compiler/driver C hashes, all four source hashes, resource
profile and exact regeneration results. The verifier still builds with the host
C toolchain environment, while every generated native invocation uses an empty
environment and isolated working directory.

Three rejection tests use deliberately invalid native seeds to verify that
stale compiler bytecode, stale driver bytecode and changed regenerated compiler
C fail without a success report. These are verifier rejection tests, not native
language-conformance substitutes; real two-generation regeneration runs in the
same job. All five Node tests pass locally, fresh host-emitted C seeds match the
verified seeds exactly, and native regeneration passes again on macOS arm64.
Workflow YAML parses; 103-source typecheck, release/security audits, formatting
and diff checks pass. No runtime or package-source changes were made in this
CI-only milestone, so the previous full engine/package/release results remain
separate evidence rather than newly rerun suites. Docker is installed locally
but its daemon is stopped; no completed Linux or remote CI run is claimed.

### Native Backend Driver Bootstrap

The native compiler now compiles `runtime/native-driver.oox` and its explicitly
granted `native-c.oox` and `json-string-codec.oox` imports under the existing
compiler resource profile. The 126752-byte bytecode artifact matches the fresh
package artifact exactly, plus its transport newline. Previously compilation
failed at 11718937 charged steps, depth 163 and all 1024 local slots occupied,
during the backend's nested instruction-dispatch chain. That chain now uses
disjoint early returns while retaining exact instruction C and diagnostic
behavior. No local, stack, depth, memory, instruction or output ceiling changed.
Lowering the compiler artifact with the modified backend produces byte-identical
C to the preceding backend, providing a full-workload emission comparison.

The driver bytecode can be lowered once through the existing host seed and
compiled with `cc`. The resulting native driver then reads only explicit
bytecode source grants, emits hello C, and that C compiles/runs to print
`Hello from Objective Oxide`. Driver and hello binaries link only libSystem;
native driver execution uses a cleared environment and isolated working
directory. The generated driver seed C also matches C generated from the fresh
persisted driver artifact exactly. `media/native-driver-emit.ooxh` is a repository
seed recipe, not a newly bundled installed CLI or a Rust-free seed-generation
claim:

```sh
./bin/oox release
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-driver-emit.ooxh > build/native-driver.c
cc -std=c11 -O2 build/native-driver.c -o build/native-driver
env -i "$PWD/build/native-driver" --resource-profile compiler \
  --config native.input hello.ooxbc \
  --source hello.ooxbc "$PWD/build/bytecode/examples__hello.oox.ooxbc"
```

Full native compiler C re-emission still rejects at 80000001 instructions with
zero output, sampled in `NativeC::stringCall:arity:` through call/instruction/
function/lower. This is a new measured gate, not completed Rust-free compiler
regeneration. The resource profile remains unchanged; backend instruction
lowering cost is the next target. Full native C closure, physical-memory/time,
Linux/staging, native packaging/server/AI acceptance remain open.

Verification: focused ASan/UBSan and optimized native lowering pass, including
instruction emission and invalid-operation checks. The full suite passes 377
engine tests and 64 CLI tests, with one ignored diagnostic; both profiling-script
tests pass. All 103 sources typecheck and 283 package harnesses pass. Fresh
release verifies exact compiler/package reproduction and isolated installed
launcher/self/ABI behavior. Both audits, formatting and diff checks pass, and six
compiled host HTTP smoke requests pass with zero failures and hydration skipped.
Compiler C and driver seed C comparisons are exact. Native driver compilation
matches the final persisted driver artifact plus its transport newline. These
checks do not establish complete native compiler C re-emission or physical
resource acceptance.

### Explicit Native Compiler Resource Contract

Generated native binaries now accept `--resource-profile default|compiler` at
any argument boundary. Omission selects the unchanged 50-million instruction,
64 KiB stdout profile. The explicit compiler profile admits 80 million charged
instructions and 2 MiB stdout, covering the measured 66.2-million-step compiler
self-workload, 560122-byte bytecode artifact and approximately 1.35 MiB generated
C. It does not enlarge the 16 MiB arena, 8 MiB per-string/source limits, descriptor
or collection quotas, stack/local/call bounds, or 180-second deadline. This is an
explicit caller resource grant, not automatic inference from a module name,
configuration setting or environment variable. It grants no filesystem or
configuration capability; source/config grants remain separately required.

Argument preflight validates profile names, duplicates and complete option
structure before opening source grants or executing code. Numeric/custom and
unlimited profiles are rejected. The selected limits commit only after preflight;
grant parsing skips the already validated profile pair. A grant key/value named
`--resource-profile` is not interpreted as a separate flag.

The freshly generated, uninstrumented native compiler now reproduces its complete
persisted bytecode exactly, plus one transport newline, with cleared environment
and an isolated working directory. No diagnostic C rewrite is needed:

```sh
./bin/oox release
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-compiler-emit.ooxh > build/native-compiler.c
cc -std=c11 -O2 build/native-compiler.c -o build/native-compiler
env -i "$PWD/build/native-compiler" --resource-profile compiler \
  --config compiler.input compiler/ooxc.oox --config compiler.mode bytecode \
  --source compiler/ooxc.oox "$PWD/compiler/ooxc.oox"
```

The profiling script now additionally runs the actual uninstrumented compiler
contract and requires successful exact output. Its diagnostic variants remain
clearly separate. Default rejection is still recorded, not treated as compiler
acceptance. Focused sanitizer tests check exact instruction/output boundaries in
both profiles, rejection before extra output, invalid/missing/duplicate names,
preflight before source access, profile placement before/between/after grants,
environment non-selection, unchanged memory admission, and separate capabilities.

This proves local fixed-profile native bytecode self-reproduction. It does not
prove physical-memory/time acceptance, Linux execution, native C re-emission by
a native backend, native packaging/server/AI, or complete removal of Rust.

Verification: the uninstrumented compiler profile exits successfully with exact
560123-byte transported output and no stderr. Omitted-profile self-compilation
still rejects with zero output; default-profile hello exactly reproduces its
persisted artifact. The four-profile report's source/C/artifact hashes match
current files; its compute/output diagnostic charges 66229571 steps (three
additional grant-preflight steps versus the preceding placement measurement).
Both profiling-script tests, focused ASan/UBSan checks and optimized native
lowering pass. The full suite passes 377 engine and 64 CLI tests, with one ignored
diagnostic. All 103 sources typecheck, 283 package harnesses pass, and release
verifies exact compiler/package reproduction plus isolated installed launcher,
self-reproduction and ABI behavior. Both audits pass with zero security warnings;
formatting and diff checks pass. Six compiled host HTTP requests pass with zero
failures and hydration skipped. The rebuilt compiler binary links only libSystem.

### Mixed-Size Native String Placement

The native nonmoving allocator now splits requests of at least 4096 bytes from
the trailing edge of its selected free block. Smaller strings retain leading-edge
placement. A large split leaves the free hint on the leading remainder, allowing
small retained strings to stay together instead of pinning holes between bulk
temporary strings. Exact-fit allocation does not split. Descriptor acquisition
still precedes mutation; unavailable descriptors trigger the existing collection
and retry path. Block offsets remain ordered and contiguous, owners and rooted
view addresses do not move, and collection uses unchanged marking/coalescing.
The arena remains 16 MiB, per-string admission 8 MiB, descriptors 65536,
instructions 50 million, stdout 64 KiB and deadline 180 seconds.

On unchanged compiler source SHA-256
`912e79c8288b353db76de32c5be1f2b4ab7e0fe350836ff1de3249c6ee3f5024`,
optimized native self-compilation now exactly reproduces the 560122-byte artifact
plus its transport newline in the unchanged 16 MiB arena. It consumes 66229568
charged instructions under diagnostic-only one-billion instruction and 8 MiB
output ceilings. Previously the same 16 MiB workload failed at 66543544 steps
on a 469072-byte allocation despite 15589754 free bytes. This is completion of
the measured arena-admission gate, not a matched speedup: the old run failed
before completing the work. Default instruction admission and an explicit
compiler-output contract still remain, as do physical memory/time acceptance.
Trailing-edge placement is a fragmentation heuristic, not proof that every
admitted workload can use all free bytes or that views cannot pin allocations.
The current three-profile script records default rejection with zero output,
exact completion at 66229568 steps for compute/output-only diagnostics, and exact
completion at 64085123 steps with the diagnostic 64 MiB arena. The latter is not
the preceding allocator's 64080305-step result. Script reports include generated
C hashes as well as compiler input/artifact hashes to distinguish these runs.

Focused ASan/UBSan checks cover 4095/4096/4097-byte placement boundaries, ordered
full-arena partitions, zero-byte admission, exact fit with no free descriptors,
transactional split failure for both size classes, retained interior views,
coalescing and descriptor reuse. A 96-round mixed-size fixture alternates discarded
256 KiB strings with rooted 16-byte strings, then admits a 1 MiB request after
collection and verifies every retained byte. Existing GC stress, immutable
identity/view, 8 MiB string, output and failure checks also pass.

Verification: 377 engine tests and 64 CLI tests pass, with one ignored diagnostic;
focused sanitizer and optimized native lowering pass. Both profiling-script
tests pass; regenerated C matches the candidate exactly and final report hashes
match current source/C/bytecode. Native hello exactly matches its persisted
artifact plus transport newline. Nine freshly lowered native examples match
their expected output under cleared environments; all ten inspected binaries
link only libSystem. All 103 sources typecheck, 283 package harnesses pass, and
fresh release verifies exact compiler/package reproduction and isolated installed
launcher/self/ABI behavior. Both audits, formatting and diff checks pass. Six
compiled host HTTP smoke requests pass with zero failures and model hydration
skipped. No native-server, AI, Linux/staging or physical-resource acceptance is
inferred from these results.

### Diagnostic Native Self-Reproduction

The preceding diagnostic-only native compiler run reproduced the entire persisted
560122-byte compiler bytecode exactly, plus its one transport newline. This is
not acceptance under the production profile: the successful run uses a
one-billion instruction ceiling, an 8 MiB output ceiling and a 64 MiB string
arena. All other limits, including the 180-second deadline, remain unchanged.
No runtime defaults or `.oox` sources were changed for this measurement.

On source SHA-256
`912e79c8288b353db76de32c5be1f2b4ab7e0fe350836ff1de3249c6ee3f5024`,
the expanded-arena run completes in 64080305 charged instructions. With only
the diagnostic instruction/output ceilings raised, the unchanged 16 MiB arena
fails at 66543544 instructions during class-message emission, with zero output.
After collection, its failed request is 469072 bytes: 1187462 bytes in 2939 live
blocks, 15589754 free bytes, and a largest free span of 269563 bytes. This
identifies fragmentation, not exhaustion of live string bytes, as the immediate
memory gate. Different arena sizes alter allocation/collection work, so their
instruction totals are not a matched optimization comparison. Arena counters
are logical storage, not physical process RSS. The local RSS probe was denied
access to `kern.clockrate`; no physical-memory or timing acceptance is claimed.

`node scripts/native-self-profile.mjs` compiles three temporary C variants and
runs each with a cleared environment, explicit source grant and isolated working
directory. It reports hashes, exit codes, diagnostic counters, output sizes and
exact artifact equality as JSON. Successful-but-different output is an error;
resource rejections are recorded rather than treated as passing production
acceptance. Temporary binaries and C files are removed even on failure. The
script refuses missing/duplicate instrumentation anchors; focused tests verify
that deadline and per-string limits are unchanged. It requires Node and `cc`.

Before profiling, refresh both artifacts from the current source:

```sh
./bin/oox release
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-compiler-emit.ooxh > build/native-compiler.c
node --test scripts/native-self-profile.test.mjs
node scripts/native-self-profile.mjs
```

The unchanged production variant still rejects at the instruction ceiling.
Its 64 KiB stdout contract also cannot admit the full artifact. At this diagnostic
milestone, next work was allocator fragmentation (the measured workload is now
resolved above) and an explicit compiler-output resource contract, followed by
fixed-profile self-reproduction and physical resource acceptance.
Rust-backed packaging/server providers, native AI/server and Linux/staging gates
remain open. Expanded-profile self-reproduction does not complete zero-Rust.

Verification for this diagnostic milestone: both Node tests pass, freshly
generated native C matches the profiled C exactly, and recorded source/C/artifact
hashes match current files. All 103 sources typecheck and 283 package harnesses
pass in a fresh release. Exact compiler/package reproduction, isolated installed
launcher/self/ABI verification, release audit, security audit, formatting and
diff checks pass. No compiler/runtime production source changed, so this run
does not claim a new engine-suite or native-server/AI acceptance result.

### Lazy Declaration Arity Index

Cold message-arity queries now build a language-owned ordered declaration index
on first use, then search the dependency-safe selector bucket. Bucket records
retain declaration order and duplicates, so the first exact declaration wins
over any earlier prefix fallback, and the first prefix remains the fallback
when no exact declaration exists. The exact-match flag is preserved, including
empty arity values. CR-bearing input tables keep a linear path: appending a
newline to a terminal lone CR would otherwise alter cursor normalization.

Both input table snapshots are compared before reuse. A changed selector or
arity table causes a rebuild; normal publication extends an active matching
index before committing the new snapshots. Unexpected table replacement marks
the index unavailable rather than partially extending it. Constructor and
compilation resets clear readiness, snapshots, names and records. Indexing is
inactive until the first cold query, so classes with only static calls retain
the existing 35000-instruction collection bound. Five compiler fields and four
helper messages are added. Index records and retained table snapshots consume
additional storage; no total peak-memory acceptance is inferred.

Focused tests compare 150 queries and exact flags with linear lookup over
duplicates, prefix/exact collisions, empty/missing arities, bare/colon boundary
cases, Unicode/NUL, CRLF and terminal CR. They also cover arity-only replacement,
incremental publication, rejection of partial index extension after replacement,
rebuild and reset. An isolated indexed lookup costs 172 host instructions with
250 unrelated declarations. The initial build still scans and indexes the full
table; this is an amortized lookup improvement, not a faster one-off build.

Paired native probes use identical modified compiler input (SHA-256
`912e79c8288b353db76de32c5be1f2b4ab7e0fe350836ff1de3249c6ee3f5024`), explicit
grants, cleared environments and bytecode-printing mode. Emission entry is
43114476 before and 43115064 after, 588 instructions later. At matched
`bytecodeAllowedDatabaseSelector:` publication, counts are 49841962 before and
49754853 after, saving 87109. The unchanged budget admits 78 publication entries
before and 83 after; these are not completed messages. The optimized compiler
enters `lexCursor:buffer:` at 49838597, then rejects at 50000001 in
`bytecodeNextStatement:` within nested else/if/body emission. The source grew,
so these figures cannot be compared directly with the preceding revision's 90
entries or phase totals. The saving on this workload is modest; full native
artifact emission and self-reproduction still fail under the unchanged ceiling.

Verification: 377 engine tests and 64 CLI tests pass, with one ignored test;
optimized native/sanitizer lowering passes. All 103 sources typecheck and 283
package harnesses pass. Exact compiler/package reproduction and isolated
installed launcher/self/ABI verification pass, as do both audits and six compiled
host-server smoke requests with zero failures and hydration skipped. Candidate
bytecode and emitted C match the final release artifacts. Native hello bytecode
matches plus its transport newline, and nine freshly rebuilt native examples
match expected output under cleared environments. All ten inspected binaries
link only libSystem. Native-server, AI, Linux/staging,
compiler output-profile and full timing/physical-memory acceptance remain open.

### Partitioned Transient Arity Cache

The `.oox` compiler's transient message-arity cache now stores framed records in
JSON-backed selector buckets instead of one global string. Exact cache records
remain separate. Lookup and publication invalidation read only the relevant
transient bucket; the existing exact-or-colon-extension invalidation filter and
first-declaration precedence remain unchanged. Bucket selection maps a colon at
the partition boundary to the bare-selector bucket, including `bytecode` and
`bytecode:`. Therefore every invalidated dependency stays in the same partition;
ordinary word prefixes such as `bytecode` and `bytecodeOther:` are unrelated.
Empty buckets remain represented, appends retain record framing, and constructor
and compilation resets recreate both caches and their bucket-name indexes.
One additional compiler field is introduced; runtime resource ceilings are not
changed, and whole-workload memory acceptance is still open.

Focused tests compare 4508 cache reads against the linear invalidation rule,
including empty/colon boundaries, Unicode, similar spellings and idempotent
publication. Existing tests cover misses, builtin fallback, prefix-to-exact
publication, duplicate declaration precedence, retained exact hits and reset.
An isolated bucket costs 138 host instructions for lookup and 172 for
invalidation both before and after adding 250 unrelated transient records.
Full-suite testing caught an empty-cache regression in class collection; an
early empty-index return restores the existing 35000-instruction bound without
relaxing the test.

Paired native probes compile the same modified compiler input, with explicit
source grants, cleared environments and bytecode-printing mode. This input has
SHA-256 `75a003e8c8940aceac4fd1b6ec45c01e44e93f5cd8e14f85a55ce0170f7aca5d`;
preceding phase samples use different compiler input and are not this baseline.
Emission entry is 42550705 before and 42550886 after (181 more instructions);
the saving occurs during message processing, not initial emission entry. The
matched `lexCursor:buffer:` publication begins at 49599666 before and 49265239
after, saving 334427 instructions. The unchanged 50000001-step budget admits
83 publication entries before and 90 after, not 83/90 completed messages.
The optimized probe enters `lexLine:` at 49990004 and then rejects in uncached
`bytecodeMessageArity:selectors:arities:` within value-message/return emission.
An uninstrumented self probe still fails without a complete artifact. Full
native self-reproduction, output-profile and timing/memory acceptance remain open.

Verification: 376 engine tests and 64 CLI tests pass, with one ignored test;
optimized native/sanitizer lowering also passes. All 103 sources typecheck and
283 package harnesses pass. Release verifies exact compiler/package reproduction
and isolated installed launcher/self/ABI execution. The diagnostic candidate
bytecode and emitted C match the freshly rebuilt package artifacts exactly.
Native hello matches its bytecode plus the transport newline; nine rebuilt
native examples match expected output under cleared environments. All ten
inspected binaries link only libSystem. Both audits pass with zero security
warnings, and six compiled host-server smoke requests pass with zero failures
and model hydration skipped. No native-server, AI, Linux/staging or full
production readiness is claimed.

### Adjacent Immutable Concatenation

Native nonempty concatenation now reuses adjacent views within one live arena
allocation or one explicitly registered immutable source snapshot. Type checks
and the unchanged 8 MiB combined-length guard precede reuse. Integer-address
range checks require the entire result to remain within that allocation;
snapshot lookup charges every examined grant. Gaps, overlaps, reversed spans,
separate owners, adjacent separate grants and unregistered external spans copy.
CR-free facts combine both operands, and arena results retain their original
owner across collection. Source snapshots already live until process exit.
No new metadata tables, grammar primitives or resource ceilings are introduced.
Arena views can pin their full source allocation; peak-memory acceptance remains
open rather than being inferred from reduced cumulative allocation requests.

Sanitizer checks exercise 4096 consecutive character appends with no allocator
work, Unicode/NUL/CR, conservative unknown facts, all copy fallbacks, registered
snapshot boundaries, collection retention and exact 8 MiB admission. Existing
wrong-type and oversized-input regressions continue to pass. An initial
arena-only probe found no compiler benefit because granted compiler input is
stored outside the arena; bounded snapshot admission is what activates reuse
for the actual lexer, without transferring grammar ownership out of `.oox`.

Matched native probes use identical unchanged compiler input, explicit grants,
empty environments, an unrelated working directory and bytecode-printing mode.
Emission entry moves from 45309894 to 42421236, saving 2888658 charged steps.
At that same phase, nonempty allocation requests fall from 227763 to 59706 and
requested bytes from 3221863 to 2068475: 168057 copies and 1153388 requested bytes
avoided. Final-budget allocation totals are not a matched-work comparison:
the optimized compiler performs more emission work before failing. Initializer
scanning starts at 42725825 and class messages at 44828743. At the unchanged
instruction ceiling, a diagnostic-only frame trace reaches
`invalidateBytecodeTransientMessageArity:` within recursive
`bytecodeClassMessageParameters:parameters:tokens:`. The uninstrumented compiler
still rejects without emitting a complete artifact. Native self-reproduction,
timing and total physical-memory acceptance remain incomplete.

Verification: 375 engine tests and 64 CLI tests pass, with one ignored test;
the final optimized native test and direct sanitizer fixture pass. All 103
sources typecheck and 283 package harnesses pass. Release verifies exact compiler
and package reproduction plus isolated installed launcher/self/ABI checks.
Native hello bytecode matches exactly plus its transport newline. Nine rebuilt
native examples match their expected output under cleared environments, and
all ten inspected binaries link only libSystem. Both audits pass, with zero
security warnings. Six compiled host-server smoke requests pass with zero
failures and model hydration skipped. This does not establish native-server,
AI, Linux/staging or production acceptance.

### Bounded Native Lookahead Offsets

Each native cursor now remembers at most two absolute token-position/byte-offset
pairs. Relative lookahead reuses an exact entry or the closest earlier cached
prefix, and charges one reuse tick before traversing any uncached remainder.
Uncached traversal retains its original per-token and per-byte charges.
Distances remain checked against the existing cursor semantics; huge distances
record the actual EOF position without adding a potentially overflowing target.
Cursor position is unchanged by lookahead. Aliases share the same metadata,
collection retains it with the rooted immutable source, and new cursor identity
initialization clears it on slot reuse. No additional string roots or ceilings.

Sanitizer regressions require an exact 4100-tick cold lookahead over a 4 KiB
first token, then 2000 ticks for 1000 repeated reads. They cover earlier/forward
lookahead, alias advancement, GC retention, INT64_MAX distances and forced slot
reuse. Existing native cursor/call-capture differential cases cover Unicode,
NUL, CRLF and malformed input. The tested cursor-layout increase is bounded by
40 bytes; whole-workload/platform physical-memory acceptance remains open.

Paired native compiler probes with unchanged compiler input, explicit source
grants, cleared environments and bytecode-printing mode enter emission at
45648991 before and 45309894 after, saving 339097 charged steps. Static-validation
entry stays at 22499455; function/condition entries are 35372053 and 40634233.
Initializer scanning begins at 45614483 and class messages at 47717401.
At the unchanged 50000001-step failure, the named frame is `bytecodeNextStatement:`
within nested if/else/body emission. Full native artifact emission and
self-reproduction remain incomplete. Fresh compiler C matches the diagnostic
candidate after instrumentation removal; the uninstrumented self probe still
rejects at the instruction ceiling.

Verification: 375 engine tests and 64 CLI tests pass, with one ignored test;
103 sources typecheck and 283 package harnesses pass. Sanitizer and optimized
native lowering pass, as do exact release reproduction and isolated installed
launcher/self/ABI verification. Nine fresh native examples pass with cleared
environments, native hello bytecode matches plus the transport newline, and all
ten inspected binaries link only libSystem. Both audits pass with zero security
warnings. Six compiled host-server smoke requests pass with zero failures and
model hydration skipped. Native-server, AI, staging, full-workload physical
memory, full native self-compilation and production acceptance remain open.

### Balanced Compiler Keyword Dispatch

A diagnostic-only native cost probe attributes charged instructions to the
nearest named compiler frame, without changing production code or ceilings.
On the prior compiler input, identifier lexing accounts for 4949758 steps,
cursor lexing for 4835981, and keyword classification for 1983756 across 24752
words. These are exclusive method costs in a failed partial self-compilation,
not inclusive phase totals or full-workload acceptance.

`tokenForWord:` now chooses a balanced first-character comparison branch before
checking exact keyword spellings. Every original keyword remains exact and
case-sensitive; arbitrary/empty strings still return the same `ident ` prefix.
No additional compiler messages, resource ceilings or primitive APIs are added.
A differential regression reconstructs the prior linear method and compares
28672 inputs, including all keywords, prefixes/suffixes, uppercase variants,
ASCII/NUL and Unicode edge cases, plus words from the current compiler source.
Host instruction work falls from 2233900 to 1108100 over that identical list.

Paired native compiler binaries, with identical current compiler input, cleared
environments, explicit source grants and `compiler.mode=bytecode`, reach emission
at 46617934 before and 45648991 after, saving 968943 charged steps. Current
static/function/condition entries are 22499455, 35635921 and 40898101;
initializer entry is 45953580 and class-message entry 48056498. The compiler
source changed, so preceding phase samples are not this paired baseline.
At the unchanged 50000001-step failure, the active named frame is
`bytecodeNextSemicolonStatement:buffer:` within nested `bytecodeIfOpen:` and
else/body emission. The constructor bytecode still matches the prior verified
6563-byte native capture; full artifact emission and self-reproduction remain
incomplete. Fresh compiled-backend C matches the diagnostic candidate after
instrumentation removal, and uninstrumented self-compilation still rejects at
the instruction ceiling.

Verification: 375 engine tests and 64 CLI tests pass, with one ignored test;
103 sources typecheck and 283 package harnesses pass. Sanitizer and optimized
native lowering pass, as do exact release reproduction and isolated installed
launcher/self/ABI verification. Nine fresh native examples pass with cleared
environments, native hello bytecode matches plus the transport newline, and all
ten inspected native binaries link only libSystem. Both audits pass with zero
security warnings. Six compiled host-server smoke requests pass with zero
failures and model hydration skipped. Native-server, AI, staging, full native
self-compilation and production acceptance remain open.

### Native Empty-String Concatenation Identity

After validating both operands and enforcing the same 8 MiB result limit,
generated native `String.concat` returns the nonempty operand when the other
operand is empty. Immutable bytes, span length, canonical owner and conservative
CR metadata are preserved. This removes whole-suffix copies from compiler
snapshot expressions without changing language values or resource ceilings.

Focused sanitizer coverage checks 2000 identities over a 4 KiB subview without
allocator work, both operand orders, unknown/CR metadata and owner-only rooting
through collection. Oversized spans still reject before either identity return;
wrong operand kinds still reject and exact 8 MiB identities remain admitted.
The existing GC-pressure test now concatenates nonempty text and requires a
collection marker, so returning an identity cannot silently remove its pressure.
Nonempty allocation still rejects at the arena ceiling.

Paired probes with identical compiler input, explicit source grants, cleared
environments and `compiler.mode=bytecode` enter emission at 46455884 steps
(118916 earlier than 46574800), initializer scanning at 46760473 and class
messages at 48857384. At the same 50000001-step exhaustion, allocation requests
fall from 279334 to 238865 and cumulative requested bytes from 7348938 to
5335285; both partial runs collect 14 times. These totals do not measure peak
memory or prove whole-workload acceptance. Generated C differs only by the
identity branch and matches freshly emitted compiled-backend C after removing
diagnostics. The latest failing frame is message-body block scanning
(`bytecodeNextBlockStatement:buffer:`), not complete self-compilation.

Verification: 374 engine tests and 64 CLI tests pass, with one ignored test;
103 sources typecheck and 283 package harnesses pass. Sanitizer and optimized
native lowering pass, as do release reproduction and isolated installed-launcher
self-reproduction/ABI verification. Nine fresh native examples pass with cleared
environments, native hello bytecode matches exactly plus the transport newline,
and all ten inspected native binaries link only libSystem. Both audits pass with
zero security warnings. Six compiled host-server smoke requests pass with zero
failures and model hydration skipped. Native-server, AI, staging, full native
self-reproduction and production acceptance remain open.

### Proven CR-Free Native Strings

Native immutable string values carry a conservative `no_cr` fact. Literal
encoding, scalar character views and number/JSON encoding establish it from
their existing work; concatenation and both copied/contiguous buffer results
combine it across all contributing spans. Raw input and arbitrary spans default
to unknown. Subviews retain only a fact valid for their source span. In particular,
buffer views cannot extend the first token's fact over CR-bearing later tokens.

Cursor joins of proven CR-free text return the existing normalized span in
constant time, retaining the original owner and enforcing the same 8 MiB limit.
Unknown or CR-bearing text retains the prior charged normalization scan/copy.
CR-presence queries also answer false in one tick when the fact is known. No
language parsing, malformed-token behavior, resource ceiling or GC-root changes.

The emitted C sanitizer tests compare a one-tick 4 KiB cursor join with the
unknown-metadata scan over identical bytes, and require a one-tick CR query.
They check CR propagation through literals/concatenation/scalar views, copied
buffers, expanding contiguous views and JSON escapes. Existing host/native
cursor parity, 70000-allocation returned-view rooting, and scaled view/copy byte
limit rejection exercise both paths. `sizeof(V)` equals the prior value layout
on the tested platform; the new flag uses existing padding there, not another
root or string allocation. Other platform ABI/total-memory acceptance remains
open.

On unchanged compiler input, this metadata advances emission entry from
47030498 to 46574800 steps and initializer entry from 48113942 to 46879411.
The compiler now completes its sole class initializer: diagnostic capture of
its 6563-byte constructor bytecode matches the persisted host artifact exactly.
Class-message emission starts at 48976961. The unchanged 50-million-step budget
still exhausts at 50000001 in message-body call-argument emission
(`bytecodeCallPushes:`). Full native artifact emission and self-reproduction
remain open; the constructor result is only a partial artifact gate.

Verification: 374 engine tests and 64 CLI tests pass, with one ignored test;
103 sources typecheck and 283 package harnesses pass. Optimized native lowering,
sanitizer coverage, full release reproduction and isolated installed-launcher
verification pass. Nine freshly generated native examples pass with cleared
environments, native hello bytecode matches, and all ten inspected binaries
link only libSystem. Release/security audits pass with zero security warnings.
The compiled host server smoke passes six requests with zero failures and model
hydration skipped; this is not native-server, AI or staging acceptance.

### Direct EOF Checks In Call Validation

Static-call and function-call validation now check their primary token cursor
directly at the top of the streaming loop instead of invoking `hasNextToken`
for every token. Both early EOF paths perform the same final local-scope cleanup;
function validation also preserves its previous-token update and lazy capture.
No method selectors or resource ceilings change.

A differential test reconstructs the prior loops and compares diagnostics,
scope/initializer caches, previous-token state and exhausted cursor position.
Inputs include empty/truncated records, invalid static/function arguments,
constructors, messages, prototypes, unused declarations and long raw token input.
Each pass saves more than 50000 host instructions on 20000 tokens while preserving
all compared state. Final acceptance passes 374 engine tests, 64 CLI tests
(one diagnostic ignored), formatting, all 103-source typechecking, optimized
native/compiler-lowering verification and 283 package checks. Release verifies
exact compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI behavior. A fresh compiled six-request HTTP smoke
passes with model hydration skipped; release audit passes and security audit has
zero warnings. Nine fresh native samples have exact output under an empty
environment, native hello matches bytecode plus one newline, and the ten binaries
link only macOS libSystem. Native server/AI, Linux and staging acceptance remain
open.

The prior and updated native compilers were both measured against the same
current compiler source, with uncharged phase/frame diagnostics and unchanged
limits. Emission starts at 47030498 versus 47373921, saving 343423 instructions.
The updated probe enters static validation at 23412984, function validation at
36910090, condition validation at 42218664, fields at 47590251 and initializer
scanning at 48113942. Both still exhaust at 50000001 inside constructor-body
emission (`bytecodeStatements:`). The uninstrumented updated binary also exhausts
without output. Full initializer completion, artifact emission, exact native
self-reproduction, total resource acceptance and Rust removal remain open.

### Native Cursor Line Bounds Reuse

Each native cursor now retains the offset, next offset and normalized length of
its most recently scanned token line. A validity flag distinguishes uninitialized
metadata. Repeated reads of that offset charge one lookup tick and reuse bounds;
cold reads retain per-byte scans. Other offsets replace the entry. The fixed
cursor table and source rooting remain unchanged, with no new string allocation
or retained reference. New cursor identities zero the metadata when slots are
reused; live cursor collection preserves valid bounds over its immutable source.

The emitted C sanitizer test requires the first read of a 4 KiB token plus CR
to retain exactly 4097 byte-scan ticks, and 1000 repeated reads to cost exactly
1000 ticks. It then checks shared alias advancement, CRLF/blank tokens,
retained source and cached bounds through collection, and reuse of the exact
collected cursor slot with a new identity and different Unicode/NUL/unterminated
CR input. Existing host/native cursor differential operations, returned-view churn
and resource rejection coverage also pass. Full engine/CLI tests pass (373/64,
one diagnostic ignored), as do formatting and package-wide typechecking.
Final optimized native/compiler-lowering verification passes. Release verifies
exact compiler/package bytecode reproduction and isolated installed-launcher,
self-reproduction and host ABI behavior. Nine freshly generated native samples
have exact output under an empty environment, native hello matches host bytecode
plus one newline, and the ten binaries link only macOS libSystem. A fresh compiled
six-request HTTP smoke passes with model hydration skipped; release audit passes
and security audit reports zero warnings. This is not native server/AI, Linux,
staging or production resource acceptance.

A first candidate added one tick to every cold read and regressed emission entry
by 340050 instructions on identical compiler input. It was rejected. The corrected
path preserves the original cold-scan charges and charges a hit once; its
diagnostic comparison reaches emission at 47347533, 409476 earlier than the
47757009 baseline. Static validation starts at 23398346, function validation at
37063430, condition validation at 42540480, fields at 47906954 and initializer
scanning at 48430645. The fresh generated compiler C matches the measured runtime
after removing diagnostics and trailing whitespace. Its uninstrumented self-probe
also exhausts the unchanged budget without output. Exhaustion at 50000001 remains
inside constructor-body emission (`bytecodeStatements:`), not completed
initializer scanning, full artifact emission or self-reproduction. Rust removal
and total production resource acceptance remain open.

### Bounded Native Character Search Cache

Native single-byte `String.contains` now caches two immutable spans for each
of the 256 byte values. The 512 fixed entries contain address, length, owner
and result metadata, without allocating or rooting strings. Collection clears
the cache before recycling any arena storage. Different-length aliases have
distinct keys; other substring queries retain the original comparison loop.
Cache probes consume ticks, and cold searches retain two ticks per compared
byte. String, instruction, time and output limits are unchanged.

The generated C sanitizer test alternates two 4096-byte spans for 2000 searches
within 4000 charged steps, checks shorter aliases, eviction, NUL/high-byte and
empty queries, and then reuses the exact reclaimed address and owner with
changed contents. It verifies cache invalidation and that keys do not pin their
allocations. Existing host/native string differential tests and pathological
multi-byte search exhaustion remain in the same test. Full engine/CLI acceptance
passes (373/64 tests, one diagnostic ignored), as do formatting, package-wide
typechecking and optimized native/compiler-lowering verification. Full release
passes exact compiler/package reproduction and isolated installed-launcher,
self-reproduction and host ABI verification. The initial release audit rejected
the prior load report's stale source digest; a fresh compiled six-request HTTP
smoke passes and the refreshed audit passes. Security audit has zero warnings.
Nine freshly generated native examples produce exact output under an empty
environment, and those binaries plus the native compiler link only libSystem.
Native hello matches host bytecode plus the expected single output newline.

The fresh native self-probe still fails at 50000001 steps without output. With
unchanged compiler input, emission starts at 47757009 (6742 earlier than 47763751),
fields at 48316430 and initializer scanning at 48840121. Exhaustion now occurs in
`bytecodeNextSemicolonStatement:buffer:` inside constructor-body emission rather
than self-field validation. This is modest phase progress, not initializer
completion or full artifact emission. Native self-reproduction, total resource
acceptance, Rust removal and production readiness remain open.

### Shared Exact-Line Name Membership

The canonical exact-line fast path now lives in `hasDeclaredName:records:` rather
than only in field-index insertion. Validation, duplicate detection, catalogs and
emission can all avoid per-record language cursor scans. The guarded fallback
retains empty-name, CR-containing and multiline-query behavior; lookup-only newline
normalization preserves unterminated final records. Field indexing delegates to
the shared method, removing its duplicated guards and keeping first-type precedence.

An exhaustive 9324-case test compares the shared lookup with an independent
line-based reference over empty, prefix-colliding, Unicode, NUL, CR/LF and
unterminated forms. Existing field-index differential tests still compare complete
type maps against the prior scan; historical cache baselines explicitly remove
the new fast path before substituting lookups, avoiding accidental recursion or
self-comparison. The historical warm-cache cost test now checks absolute bounded
work and retained insertion savings, since its cold path is also optimized; class
scope and cache-content assertions remain unchanged. No resource limit changes.

The fresh native self-probe enters static validation at 23515688 steps, function
validation at 37350199, condition validation at 42942437 and emission at 47763751.
Emission entry is 694981 earlier than the preceding 48458732, but compiler source
changed slightly, so this is not a fixed-input benchmark. Field emission starts
at 48323166 and initializer scanning at 48846229. The unchanged budget exhausts
at 50000001 inside constructor-body field validation, rather than while collecting
the initializer suffix. Initializer completion, full artifact emission and native
self-reproduction remain open. Native sanitizer checks and hello exact bytecode
parity pass.

Fresh local acceptance: 373 engine tests and 64 CLI tests pass (one diagnostic
ignored); all 103 sources typecheck and 283 package checks pass. Release verifies
exact compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI reporting. Release/security audits pass with zero
security warnings; formatting and diff checks pass. Nine rebuilt native samples
run with exact output under an empty environment from `/private/tmp`, and all ten
native binaries link only `libSystem`. Six compiled HTTP requests pass with model
hydration skipped. Native self-compilation, Linux, AI, native server and staging
acceptance remain incomplete.

### Native Normalized Cursor Views

Native token-cursor joins now return a rooted view when their existing normalized
length scan proves the source span is already canonical. A trailing LF is excluded;
CRLF normalization retains the previous allocation/copy path. Returned views keep
the source allocation owner, including subspans from an already-viewed source.
The 8 MiB join limit is checked explicitly before either path; other limits and
cursor consumption semantics are unchanged. The optimization removes the second
token/character scan and allocation/copy for canonical spans, not the first scan.

Native sanitizer differential checks cover remaining text, complete/malformed
call capture, offset capture, Unicode, embedded NUL, blank lines, empty input and
CRLF. Returned strings survive 70000 temporary allocations after the source and
cursor references are removed. Diagnostic-only markers prove canonical cases use
views and normalization cases retain copies. Diagnostic lowering of the join
threshold verifies both paths still reject oversized results.

On unchanged compiler input, the fresh native probe enters static validation at
23521266 steps, function validation at 37358011, condition validation at 43636466
and emission at 48458732. Emission entry improves by 436117 charged instructions
against the preceding 48894849. Class-field emission starts at 49018266 and
completes, reaching initializer scanning at 49541539. The probe still exhausts
at 50000001 in `bytecodeClassInitializers:`. This is a verified phase advance,
not complete native artifact emission or self-reproduction. Full compiler-scale
memory acceptance is still open; a small retained view pins its original allocation.

Current verification: 372 engine tests and 64 CLI tests pass (one diagnostic
ignored); 103 sources typecheck, formatting/diff checks pass, and optimized native
sanitizer checks pass. Native hello exact bytecode parity and all nine rebuilt
native samples pass under an empty environment from `/private/tmp`; all ten
binaries link only `libSystem`. Fresh release passes 283 package checks, exact
compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI reporting. Release/security audits pass with zero
security warnings. Six compiled HTTP requests pass with model hydration skipped.
Native self-compilation, Linux, AI, native-server and staging gates remain open.
No resource ceilings were raised.

### Exact-Line Field-Index Membership

`bytecodeIndexField:type:` now uses exact-line string membership for ordinary
field names and LF records. Appending a lookup-only newline supports an
unterminated final record without modifying the stored index. Empty names,
embedded CR/LF queries and CR-containing records retain the previous token-cursor
lookup, preserving unusual direct-call behavior. Registry insertion and the
first-type-wins policy are unchanged.

A differential test reconstructs the former lookup and compares both index names
and complete type maps after repeated registration across prefix collisions,
unterminated records, CRLF, empty names and embedded newline/carriage-return names.
A 10000-record canonical lookup costs fewer than 250 language instructions and
saves more than 100000 against the prior language scan. Existing class-scope,
catalog-precedence and reset tests remain acceptance coverage. No resource limits
change.

The native self-probe enters static validation at 23521266 steps, function
validation at 37702779, condition validation at 43990922 and emission at 48894849.
It exhausts the unchanged budget at 50000001 in `bytecodeClasses:` before entering
class-field emission. Added compiler source increases earlier phase costs; this
is a regression in the current self-probe's stopping location, not an end-to-end
performance improvement. The focused same-input lookup saving remains verified.
Full artifact emission and native self-reproduction remain incomplete. Native
cursor suffix normalization/copy cost is the next structural investigation.

Current verification: 372 engine tests and 64 CLI tests pass (one diagnostic
ignored); 103 sources typecheck. Optimized native sanitizer verification, native
hello exact bytecode parity and all nine rebuilt native samples pass. Binaries
run from `/private/tmp` under an empty environment and link only `libSystem`.
Fresh release passes 283 package checks, exact compiler/package reproduction and
isolated installed-launcher artifact execution, self-reproduction and host ABI
verification. Release/security audits pass with zero security warnings; formatting
and diff checks pass. Six compiled HTTP smoke requests pass with model hydration
skipped. Native self-compilation, Linux, AI, native server and staging acceptance
remain incomplete.

### Bounded Class-Field Capture

`bytecodeClassFields:` now retains its original cursor and collects only the
current field declaration through its first semicolon. The existing field parser
still handles type/default extraction and registry updates. Missing-semicolon
input captures through EOF, preserving the previous malformed-input behavior.
Fields no longer copy/reconstruct the remaining class body for every declaration.

A differential test reconstructs the former suffix-copy implementation and
compares emitted fields, class/name/type registries and the cursor's remaining
tokens for ordinary/defaulted fields, generic types, CRLF and malformed input.
100 fields cost 44134 host language instructions with either no unrelated suffix
or 10000 unrelated suffix tokens. The host primitive accounting does not charge
tail-copy work by token; native cost improvement requires direct probe evidence.
No resource limits change.

The fresh native probe enters condition validation at 43927575 steps and emission
at 48819277. Class-field emission begins at 49934947, then the unchanged budget
exhausts at 50000001 in `hasDeclaredName:records:`, called by field indexing.
Class-field emission still does not complete. Source changed, so phase entries
are not a fixed-input cost benchmark. Native artifact emission, output/memory
acceptance and exact self-reproduction remain open. The next cost target is field
index membership, whose canonical records currently use a language token scan.

Current verification: 371 engine tests and 64 CLI tests pass (one diagnostic
ignored); all 103 sources typecheck and 283 package checks pass. Optimized native
sanitizer verification, independent native hello bytecode parity, nine rebuilt
native exact-output samples and six compiled HTTP requests pass. Native binaries
run from `/private/tmp` under an empty environment and link only `libSystem`.
Model hydration was skipped. Fresh release verifies exact compiler/package
reproduction and isolated installed-launcher artifact execution, self-reproduction
and host ABI reporting. Release/security audits pass with zero security warnings;
formatting and diff checks pass. Full native self-compilation, Linux, AI, native
server and staging acceptance remain incomplete.

### Scope-Demand Condition Validation

`validateIfConditions:source:calls:` now captures local declaration scope only
when the current condition needs it. Standalone call validation retains eager
capture at the first condition. The bytecode path defers it for literal and
dot-member conditions, whose type checks do not read local scope; bare identifiers
and named calls still capture before validation. The final uncaptured declaration
is still captured at EOF, preserving initializer/type cache state.

Temporary generated-C profiling of the preceding self-probe attributes 1962530
exclusive charged steps to scope capture versus 65494 to condition-tail extraction
during its partial condition-validation phase. Profiling includes wrapper-frame
child accounting; these are partial-run costs, not completion evidence.

A same-input differential test compares diagnostics, local scope and cache-name
state across literals, static conditions, locals, named calls, nested declarations,
prototypes and malformed input in both call-validation modes. A 100-declaration
static-only workload falls from 254961 to 187955 language instructions, saving
67006 (over one quarter). The final declaration's initializer cache remains intact.
Existing condition-capture/exhaustion differential tests also pass. No compiler
or native resource ceiling changes.

The rebuilt native self-probe enters static validation at 23464109 steps, function
validation at 37621462 and condition validation at 43895880. It completes condition
validation and reaches `bytecodeWithNames:functions:classes:messages:` at 48783755,
then exhausts at 50000001 inside `bytecodeClassFields:`. This advances the current
probe from validation into emission; source changed, so phase entries are not a
fixed-input benchmark. Full artifact emission, output/memory resource acceptance
and native self-reproduction remain open. Native hello still exactly reproduces
its artifact plus one print transport newline and links only `libSystem`.

Current verification: 370 engine tests and 64 CLI tests pass (one diagnostic
ignored), 103 sources typecheck, formatting/diff checks and optimized native
sanitizer verification pass. Fresh release passes all 283 package checks, exact
compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI verification. Release/security audits pass with
zero security warnings. All nine native samples rebuilt from the fresh artifacts
pass exact-output checks under an empty environment from `/private/tmp`; all ten
native binaries link only `libSystem`. Six compiled HTTP requests pass with model
hydration skipped. These are not native-server, Linux, AI or staging acceptance.
The next emission target is class-field scanning, which still repeatedly
materializes the remaining class suffix for individual fields.

### Compiler Direct Condition Exhaustion Check

`validateIfConditions:source:calls:` now checks cursor exhaustion directly instead
of sending a wrapper message for every scanned token. EOF still falls through to
the final uncaptured declaration scope, and diagnostic ordering and cache cleanup
remain unchanged. Compiler/native resource ceilings are unchanged.

A same-input differential test reconstructs the prior wrapper-based loop and
compares diagnostics, local scope, type names and initializer names after 30000
body tokens followed by valid and invalid conditions. It saves more than 50000
language instructions. The existing malformed/nested condition differential test
also passes. Current verification: 369 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored), all 103 sources typecheck, formatting passes and the
release engine builds. Optimized native sanitizer verification and all nine
rebuilt native exact-output samples pass. Independent native compilation of hello
matches its bytecode plus one print transport newline; all ten binaries link only
`libSystem` and run from `/private/tmp` under an empty environment.

The fresh self-probe enters condition validation at 43864009 steps (previously
43852604); the larger compiler source changes earlier phase costs. It still fails
at 50000001 steps inside `conditionTailAt`, called by condition validation. The
fixed-input differential saving is not a completed native phase gate. Full
compiler artifact emission, memory/output acceptance and native self-reproduction
remain open.

Fresh local acceptance on 2026-10-03: 283 package checks pass; release verification
reproduces the compiler/package artifacts exactly and verifies installed-launcher
execution, self-reproduction and host ABI reporting from an isolated directory.
Six compiled HTTP smoke requests pass with model hydration skipped. This is
host-backed release/server evidence, not native server, AI or staging acceptance.
Release/security audits pass with zero security warnings; formatting and diff
checks pass. Native self-compilation, Linux, AI and staging gates remain incomplete.

### Compiler Direct Scope Exhaustion Check

`validationScopeTokenAt` now checks its cursor's exhaustion directly in the scan
loop instead of calling a language wrapper for every token. Empty/malformed scope
termination still clears the scope and returns the consumed count; brace handling,
initializer indexing, joined text and cursor position remain unchanged.

A same-input differential test against the prior wrapper-based loop compares
the captured scope, count and cursor position over 30000 body tokens and saves
more than 100000 language instructions. The existing scope, condition and malformed
input tests continue to cover the same parser behavior. No resource limit changes.

The rebuilt native probe enters static validation at 23437672 steps, function
validation at 37583488 and condition validation at 43852604, compared with the
preceding condition entry of 44093910. Entry improves by 241306 charged steps,
but the probe still exhausts 50000001 during condition validation. Compiler source
changed, so phase-entry evidence is not a fixed-input native benchmark. Native
artifact emission, resource acceptance and exact self-reproduction remain open.

Local acceptance on 2026-10-03: 368 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer checks, independent small-input bytecode parity,
nine rebuilt native exact-output samples and six compiled HTTP smoke requests
pass. Native executables run from `/private/tmp` under an empty environment and
link only `libSystem`. Fresh release, exact compiler/package reproduction,
isolated installed-launcher verification, release/security audits (zero security
warnings), formatting and diff checks pass. Model hydration was skipped; native
self-compilation, Linux, AI and staging acceptance remain incomplete.

### Native Contiguous Buffer Views

Native `TokenBuffer.join`/`text` can now return an immutable span when all entries
share one live arena allocation, are byte-adjacent, and exactly match the requested
separator layout. The span retains that allocation's owner. Canonical scope-token
joins therefore need not allocate/copy a second body string. Non-adjacent/mixed
owners, CRLF normalization and unsupported layouts retain the prior copy path;
unowned grant/constant spans are not combined across allocations. Buffer/string,
entry, instruction and output limits remain unchanged.

Sanitizer tests compare native output with the host for Unicode, embedded NUL,
blank lines, CRLF, single tokens and empty buffers. Diagnostic-only instrumentation
confirms eligible joins take the view path and CRLF/empty buffers do not. Returned
joins and text survive 70000 temporary allocations after source/cursor/buffer
references are removed, proving the joined span retains its root through collection.

The rebuilt native self-probe enters static validation at 23430495 steps, function
validation at 37826438 and condition validation at 44093910, compared with the
preceding condition entry of 44100750. It still exhausts the unchanged budget at
50000001 during condition validation. The measured entry reduction is only 6840
steps on unchanged compiler input; this is allocation/copy avoidance and rooted-view
acceptance, not a claim
of complete native self-compilation or a major instruction-cost reduction. Full
compiler-scale memory/resource acceptance and exact self-reproduction remain open.

Local acceptance on 2026-10-03: 367 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Expanded optimized sanitizer checks cover both token and character views,
copy fallbacks and collection survival. Independent small-input native bytecode
parity, nine rebuilt native exact-output samples and six compiled HTTP requests
pass. Native executables run from `/private/tmp` under an empty environment and
link only `libSystem`. Fresh release, exact compiler/package reproduction,
isolated installed-launcher verification, release/security audits (zero security
warnings), formatting and diff checks pass. Model hydration was skipped; native
self-compilation, Linux, AI and staging acceptance remain incomplete.

### Compiler Declaration Name Lookahead

The shared name collector now peeks only after declaration keywords rather than
maintaining three independent pending-name flags for every body token. Identifiers
are consumed once into their respective list. An immediately repeated identical
keyword is consumed without collecting a name; a different declaration keyword
remains available to its own collector. This preserves the independent collectors'
legacy malformed-token behavior rather than assuming all input is valid.

The exhaustive 1555 token-sequence cases still match all three independent name
collectors and reset prior lists. A same-input differential cost test against the
previous three-flag implementation saves more than 10000 language instructions
over 30000 body tokens with identical output lists.

The freshly rebuilt native probe enters static validation at 23430497 steps,
function validation at 37832933 and condition validation at 44100750, compared
with 44671940 for the preceding condition entry. This recovers 571190 steps
without changing the 50-million-step profile. Compiler source changed; phase
entry is not a fixed-input native benchmark. Self-compilation still exhausts
50000001 steps inside `validationScopeTokenAt` during condition validation.
Complete native artifact emission, compiler-scale resource acceptance and exact
self-reproduction remain unproven.

Local acceptance on 2026-10-03: 367 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, independent small-input bytecode parity,
nine rebuilt exact-output samples, and six compiled HTTP smoke requests pass.
Native executables run under an empty environment from `/private/tmp` and link
only `libSystem`. Fresh release, exact compiler/package reproduction, isolated
installed-launcher verification, release/security audits (zero security warnings),
formatting and diff checks pass. Model hydration was skipped; native self-compile,
Linux, AI and staging acceptance remain incomplete.

### Compiler Shared Emission Names

`bytecodeText` now collects function, class and message names together before
validation and explicitly passes them to `bytecodeWithNames` for emission. The
direct `bytecode` entrypoint still collects fresh names for its own input; no
hidden ready flag or stale prior-input cache authorizes reuse. Emission still
resets its constructor, message, field and local state as before.

Focused tests compare direct and explicit-name emission for functions, classes,
branches and missing-main errors, including seeded stale names. A 10000-token
case saves more than 100000 language instructions when precomputed names avoid
the second scan. The exhaustive existing combined-name collector tests retain
malformed-token parity with the independent collectors.

The current standalone native self-probe still exceeds the unchanged budget.
Moving the combined scan earlier shifts static-validation entry to 24000149
steps, function validation to 38402853 and condition validation to 44671940. It
exhausts 50000001 steps in `hasNextStatementToken` during condition validation,
before reaching the removed emission scan. This is not a native phase advance:
the preceding version reached emission name collection. The focused cost test
proves removal of a later duplicate scan, not completion or a fixed-input
native self-compilation speedup. Reducing combined collector/validation cost and
proving full native artifact emission/self-reproduction remain open.

Local acceptance on 2026-10-03: 367 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, independent small-input bytecode parity,
nine rebuilt native exact-output samples, and six compiled HTTP smoke requests
pass. Native executables run from `/private/tmp` under an empty environment and
link only `libSystem`. Fresh release, exact compiler/package reproduction,
isolated installation checks, release/security audits (zero security warnings),
formatting and diff checks pass. Model hydration was skipped; native self-compile,
Linux, AI and staging gates remain incomplete.

### Compiler Lazy Condition Scope Capture

Condition validation records declaration positions without immediately capturing
each body. It captures once at the first `if` for that declaration, using the
original-stream scope helper so a later primary cursor does not change lookup.
The final unused declaration is still captured to retain the prior local-cache
state; scope parsing, diagnostic ordering and condition-tail semantics are
unchanged. This avoids unused intermediate scope captures rather than omitting
condition checking or raising execution limits.

Differential tests compare both call-validation modes against the suffix-based
implementation for nested/consecutive scopes, prototypes, malformed input and
trailing declarations without conditions. A 100-declaration no-condition case
saves more than 10000 language instructions and retains identical final scope,
type and initializer cache records.

The rebuilt standalone native self-compile now completes condition validation
and enters bytecode generation. It still exhausts the unchanged 50-million-step
budget at 50000001 inside `bytecodeCollectNames`, reached through `bytecode` and
`bytecodeText`. Condition entry is 43351342 steps; source changed, so this is
phase-progress evidence rather than a fixed-input benchmark. The next target is
cumulative emission/name-collection cost. Native compiler resource acceptance,
complete artifact emission and exact self-reproduction remain unproven.

Local acceptance on 2026-10-03: 366 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, small-input native bytecode parity and
nine freshly rebuilt native exact-output samples pass under an empty environment;
macOS linkage is only `libSystem`. Fresh release, exact compiler/package
reproduction, isolated installed-launcher execution/self-reproduction/host ABI,
release/security audits (zero security warnings), formatting and diff checks pass.
Six compiled HTTP requests pass with model hydration skipped. Native self-compile,
Linux, AI and staging acceptance remain incomplete.

### Compiler Overlapping Scope Restart

Static-call, lazy function-call and condition validation now pass their original
token stream to scope capture. If a prior capture has advanced beyond the next
declaration, a separate cursor restarts over that immutable stream and advances
only to the saved declaration position. This removes the remaining-suffix copy
without changing the legacy scope parser or moving either existing cursor. Lazy
function validation no longer saves a complete suffix at overlapping declarations.
The five-argument compatibility helper remains available; an inconsistent source
stream that ends before the requested position falls back to its old behavior.

Focused tests compare scope and local-cache records for prototypes and malformed
bodies, preserve the later primary cursor position used by lazy validation, and
bound short overlapping-scope work below 1000 language instructions with 100000
unrelated trailing tokens. Existing condition differential tests still compare
against the prior suffix-based implementation.

The rebuilt native probe enters static validation at 22676474 charged steps,
function validation at 37052097 and condition validation at 43304417. The prior
condition entry was 49852258; this leaves 6695583 steps rather than 147742 in the
unchanged 50-million-step profile. Source changed, so this is phase-entry evidence,
not a fixed-input benchmark. Self-compilation still fails at 50000001 steps inside
`validationScopeTokenAt`, reached through the normal forward helper during
condition validation, rather than the overlapping suffix-copy branch.
The failing forward capture has declaration position 54536 and previous captured
position 54535, confirming it is no longer the early overlapping prototype.
Further cumulative scope/validation cost reduction and native resource/self-reproduction
acceptance remain open.

Local engine verification on 2026-10-03: 366 engine tests and 64 CLI tests pass
(one opt-in diagnostic ignored); optimized native sanitizer verification passes,
103 sources typecheck and 283 package checks pass. The freshly rebuilt standalone
compiler emits the small hello artifact from `/private/tmp` with an empty
environment and links only `libSystem`.

Fresh release and security audits pass with zero security warnings, including
exact compiler/package reproduction and isolated installed-launcher execution,
self-reproduction and host ABI checks. Nine native samples rebuilt from current
artifacts pass exact-output checks under an empty environment and link only
`libSystem`. Six compiled HTTP requests pass with model hydration skipped.
Formatting and diff checks pass. Native self-compilation, Linux, AI and staging
acceptance are not complete.

### Compiler Bounded Condition Capture

Condition validation now aligns an independent forward cursor with declaration
starts and captures only the current scope. Ordinary scopes avoid constructing
a token cursor over the complete remaining source suffix; overlapping/nested
declarations retain the original fallback. The main cursor's position accounts
for the separately consumed condition token.

Condition tails now use non-consuming balanced call capture or a fixed header
lookahead rather than complete suffix text. Incomplete/unbalanced call capture
retains the cursor primitive's existing behavior. Differential tests compare
diagnostics and local cache records with the prior implementation for both call
validation modes, literals/locals, static/function calls, nested and consecutive
scopes, prototypes and malformed input. A valid condition followed by 100000
unrelated tokens captures fewer than 250 language steps without consuming the
main cursor.

At this milestone, the rebuilt native self-compilation probe still exceeded the unchanged instruction
budget during condition validation. Phase entry is 49852258 charged steps, leaving
147742 of the 50-million-step profile. Diagnostic instrumentation places the
failure in `validationScopeFor` with primary position 11 and captured position
1225: the overlapping-scope compatibility branch still materializes the remaining
suffix. This is not a native phase-completion or fixed-input speedup claim; the
compiler source grew. Removing that fallback copy while preserving its semantics
is the next target. Native resource acceptance and self-reproduction remain open.

Local acceptance on 2026-10-03: 365 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, nine rebuilt standalone samples and
small-input native compiler bytecode parity pass. Executables run from
`/private/tmp` with an empty environment and link only `libSystem`. Fresh release,
exact compiler/package reproduction, isolated installed-launcher verification,
security/release audits, format/diff checks and a six-request compiled HTTP smoke
pass. Model hydration was skipped; full native compiler/server, Linux, AI and
staging acceptance remain incomplete.

### Compiler Returned-Call Name Reuse

The bytecode compiler now passes its current lexical stream's already-collected
function names directly to returned-call validation. It no longer repeats a
complete function-name scan before looking up return signatures. Standalone
returned-call validation and artifact analysis retain their independent scan;
neither trusts possibly stale compiler cache state.

Focused differential tests cover valid returns, return mismatches, first-error
ordering, nested blocks and local values. On a 10000-token fixture, reusing the
name list removes more than 100000 charged language steps while preserving
diagnostics. The rebuilt native compiler enters function validation at 43475778
charged steps, returned-call validation at 47998209, and condition validation at
49701009. Returned-call validation costs 1702800 steps; only 298991 remain when
condition validation starts. The self-compilation probe now passes returned-call
validation and exhausts the unchanged 50-million-step budget in
`validateIfConditions:source:calls:`. Native self-reproduction and resource
acceptance remain incomplete; this optimization does not raise execution limits.
The next source target is condition validation's remaining declaration and `if`
suffix materialization, with diagnostic parity and unchanged budgets required.

Local acceptance on 2026-10-03: 364 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and all 283 package checks
pass. Optimized native sanitizer verification, nine freshly rebuilt standalone
samples and small-input native compiler parity pass. Executables run from
`/private/tmp` with an empty environment and link only `libSystem`. Fresh release,
exact compiler/package reproduction, isolated installed-launcher verification,
security/release audits, format/diff checks and a six-request compiled HTTP smoke
pass. Model hydration was skipped; full native compiler/server, Linux, AI and
staging acceptance remain open.

### Compiler Cache Membership

Local type and initializer cache membership now searches exact newline-delimited
records without constructing/scanning a TokenCursor for each lookup. This helper
is restricted to canonical nonempty identifier records with trailing newlines;
general declaration parsing keeps its original semantics. Focused differential
tests preserve prefix boundaries, repeated/absent keys, unknown-type caching,
cyclic initializers and the cache-name records themselves. A 10000-record
lookup uses fewer than 150 language bytecode instructions; substring comparison
work remains charged separately by the native provider.

`String.contains` is now a typed, borrowed, two-String-to-Bool core primitive
with source-host, host bytecode, scalar dispatch and direct native C support.
It handles empty needles, exact UTF-8 substrings and embedded NUL without Unicode
normalization. Native search allocates nothing and charges candidate/comparison
work against the existing execution budget. Scalar dispatch delegates search
to this primitive after operand checks. Source/bytecode parity, scalar/native
Unicode/NUL cases, bad operands/arity and compiler condition validation are
covered; an adversarial native search fails at the unchanged instruction limit.

The native self-compilation probe records 22578542 charged steps at static
validation entry and 43473820 at function-validation entry: static validation
costs 20895278 steps. Function-validation entry is 1348897 steps earlier than
the previous compiler-source probe, leaving 6526180 of the 50-million-step
budget. The source changed, so this is not a fixed-input benchmark. The probe
now gets past function-call validation and exhausts its budget in
`validateReturnedCallTypesForNames` through `functionTokensFor`/`hasNextLookupToken`.
Native self-reproduction and compiler resource acceptance remain incomplete.

Local final-source acceptance on 2026-10-03: 363 engine tests and 64 CLI tests
pass (one opt-in diagnostic ignored); 103 sources typecheck and 283 package
checks pass. Optimized native sanitizer tests, nine rebuilt standalone samples,
small-input native compiler parity and a separately native-compiled substring
condition pass. Executables run from `/private/tmp` with an empty environment
and link only `libSystem`. Fresh final-source release, exact compiler/package
reproduction, isolated installed-launcher verification, security/release audits,
format/diff checks and a six-request compiled HTTP smoke pass. Model hydration
was skipped; full native compiler/server, Linux, AI and staging acceptance remain
open. The superseded release run correctly rejected its stale compiler artifact
after the condition-validator source fix; only the final-source run is accepted.

### Compiler Static Lookahead

Static-call validation now reads member/open tokens only after the preceding
identifier/dot shape matches. The Tool-specific validator also defers its member
lookahead until a dot is present. This leaves call typing, declaration scope
capture and first-error ordering unchanged. Focused tests cover local argument
types, arity errors, incomplete token tails and a 10000-identifier scan compared
against the previous eager-lookahead implementation; that scan saves at least
100000 charged steps.

A fresh native compiler probe measures 22505911 steps at static-validation
entry and 44822717 at function-validation entry. Static validation therefore
costs 22316806 steps, down from 23152125 in the preceding probe. The input is
the updated compiler source, so the whole-program comparison is not a fixed-input
microbenchmark. Function-validation entry is reached 834816 steps earlier,
leaving 5177283 of the unchanged 50-million-step budget. Self-compilation still
fails with instruction-budget exhaustion; resource acceptance and exact native
self-reproduction remain open.

Local acceptance on 2026-10-03: 362 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer verification, all nine freshly rebuilt standalone
samples and small-input native compiler parity pass. The samples and compiler
run from `/private/tmp` with an empty environment and link only `libSystem`.
Fresh release, exact compiler/package reproduction, isolated installed-launcher
verification, security/release audits, format/diff checks and a six-request
compiled HTTP smoke pass. Model hydration was skipped; native server, full
native compiler resource acceptance, Linux, AI and staging remain unproven.

### Compiler Lazy Function Scope

Function-call validation now captures declaration scopes only when a known
function call needs local type lookup. An independent forward cursor avoids
copying the remaining source suffix for ordinary declarations. Overlapping
declarations retain the original fallback, and declarations without known calls
leave initializer caches untouched. Focused tests cover repeated calls, separate
local types, first-error ordering, lazy caches and a large trailing token stream.

The native self-compilation probe still exceeds the unchanged 50-million-step
budget in `bytecodeValidateFunctionCalls`. Diagnostic-only instrumentation
measures 22505408 charged steps at static-call validation entry and 45657533 at
function-call validation entry: static validation costs 23152125 steps, leaving
4342467 for subsequent work. At exhaustion, the main cursor position is 53837
and the captured scope position is zero; no lazy scope capture was needed yet.
These are runtime budget ticks, not CPU instructions. Reducing cumulative
validation cost is the next target; native self-reproduction remains unproven.

Local acceptance on 2026-10-03: 361 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and all 283 package checks
pass. Optimized native sanitizer tests, nine rebuilt standalone samples and
small-input native compiler bytecode parity pass. Samples run from `/private/tmp`
with an empty environment and link only `libSystem`. Fresh release, exact
compiler/package reproduction, isolated installed-launcher verification,
release/security audits and a six-request compiled HTTP smoke pass. Model
hydration was skipped. Full native compiler/server, Linux, AI and staging
acceptance remain open.

### Compiler Declaration Scope Capture

Static-call validation now keeps an independent forward scope cursor over the
original token stream. Token counts align it with each declaration without
copying the complete remaining suffix. The existing scope parser consumes only
that declaration and returns its captured token count; the main cursor remains
unchanged. Overlapping/nested declarations retain the original suffix fallback.
The legacy wrapper retains its declaration guard before cursor allocation.

Focused tests compare scope text and initializer caches across functions,
messages, initializers and nested braces, preserve main/secondary positions,
cover incomplete/prototype bodies and overlapping fallback, and bound capture
work below 3000 VM instructions with 100000 trailing tokens.

A rebuilt native compiler probe advances past static-call validation and now
exhausts the unchanged 50-million-instruction budget in
`bytecodeValidateFunctionCalls`, through `bytecodeText`/`emitBytecode`.
Function-call validation still saves full declaration suffixes and is the next
bounded-scope target. This trace identifies the failure site, not the entire
cumulative cost. Native self-reproduction and production readiness remain unproven.

Local guarded-source acceptance on 2026-10-03: 360 engine tests and 64 CLI tests
pass (one opt-in diagnostic ignored); 103 sources typecheck and all 283 package
checks pass. Optimized native sanitizer tests, nine independently rebuilt
standalone samples and small-input native compiler bytecode parity pass.
Samples run from `/private/tmp` with an empty environment and link only
`libSystem`. Fresh final-source release, exact compiler/package reproduction,
isolated installed-launcher execution/reproduction/host ABI, security/release
audits, format/diff checks and a six-request compiled HTTP smoke pass. Model
hydration was skipped. Linux/AI/staging and full native compiler resource
acceptance remain open.

### Compiler Field Lookahead Cost

`syntaxDiagnostic` and `validTopLevel` now inspect a field's colon/type tokens
through non-consuming cursor lookahead rather than materializing the complete
remaining token suffix at every `var`. Nonstandard headers retain the original
`fieldTypeFrom` parser fallback, preserving diagnostic behavior.

Focused differential tests cover empty/malformed headers, generic type names,
CRLF, fallback boundaries and unchanged cursor position. A field followed by
100000 unrelated tokens resolves in fewer than 200 VM instructions.

The rebuilt native compiler gets past the prior `syntaxDiagnostic` failure and
now reaches `bytecodeValidateStaticCalls` before exhausting the unchanged
50-million-instruction ceiling. A diagnostic-only generated C call trace
confirms the new failure site through `bytecodeText`/`emitBytecode`. That
validator still captures a complete remaining suffix for each declaration;
bounded scope capture and cumulative phase measurement are the next targets.
Native self-reproduction remains unproven.

Local acceptance on 2026-10-03: 359 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer tests, all nine independently rebuilt standalone
samples, and native compiler small-input bytecode parity pass. Samples run
from `/private/tmp` with an empty environment and link only `libSystem`.
Fresh release, exact compiler/package reproduction, isolated installed-launcher
execution/reproduction/host ABI, security/release audits, format/diff checks
and a six-request compiled HTTP smoke pass. Model hydration was skipped.
Linux, AI/staging, native self-reproduction and full resource acceptance remain
open; this does not establish production readiness.

### Native Compiler Capability Providers

Generated programs now enforce configuration/filesystem declarations and take
explicit `--config KEY VALUE` / `--source LOGICAL_PATH HOST_FILE` grants. File
providers operate on bounded, immutable snapshots, never language-controlled
OS paths or ambient environment. Unsupported/duplicate declarations, missing or
duplicate grants, unsafe logical paths, symlink leaves, non-regular files and
invalid UTF-8 fail closed before language execution. Each provider admits 256
grants; config bytes and source content each have an 8 MiB aggregate ceiling.
The final-component no-follow check does not promise parent root confinement
or an atomic snapshot under concurrent same-size writes.

The actual compiler artifact emits compilable C and native execution of
`hello.oox` produces matching bytecode plus its print transport newline.
Native self-compilation still fails at the unchanged 50-million-instruction
limit. A diagnostic-only generated C stack places the failing call in
`syntaxDiagnostic` through `bytecodeText`/`emitBytecode`; cumulative phase cost
still needs measurement. Optimized full-compiler tests retain the host's existing deadline;
debug emission of that compiler exceeds it.

Local acceptance on 2026-10-03: 358 engine tests and 64 CLI tests pass (one
opt-in diagnostic ignored); 103 sources typecheck and 283 package checks pass.
Optimized native sanitizer tests also pass, including small-input native
compiler reproduction and grant count/byte rejection boundaries. All nine
packaged native examples independently rebuild with `cc -O2`, run from
`/private/tmp` with an empty environment and link only `libSystem`. The actual
native compiler independently rebuilds and runs with the same linkage and
small-input bytecode parity. Fresh final-manifest release, exact compiler/package
reproduction, isolated installed-launcher execution/reproduction/host ABI,
security/release audits, format/diff checks and a six-request compiled HTTP
smoke pass. Model hydration was skipped. Linux/AI/staging, compiler-scale
resource acceptance and native self-reproduction remain open; this is not
production-readiness acceptance.

### Native Compiler Program Tables

Program function/selector tables now admit 512 entries, including builtin
selectors, while local/label/class/field tables remain at 256. Arguments,
frames, execution, storage and output ceilings are unchanged. Focused sanitized
tests accept exactly 512 functions/selectors, reject the 513th, and retain
257-local/label/field rejection. A packaged 309-method class plus initializer
and entry function exercises the compiler's current 311-function shape.

The real compiler artifact passes the name-table gate but still fails closed
at `native-c: unsupported module record: capability configuration`. Native
capability declaration/grant validation and Config/File providers are the next
gate; native compiler execution and self-reproduction remain unproven.

Local acceptance on 2026-10-03: 358 engine tests and 64 CLI tests pass (one
opt-in cost diagnostic ignored); 102 sources typecheck and all 281 package
checks pass. Fresh release, exact compiler/package reproduction, isolated
installed-launcher execution/self-reproduction/host ABI, security/release
audits and format checks pass. All eight native samples rebuild with `cc -O2`,
run from `/private/tmp` with an empty environment, and link only `libSystem`.
The program-table sample additionally passes AddressSanitizer and
UndefinedBehaviorSanitizer execution. The compiled HTTP smoke completes six
requests with zero failures, with model hydration skipped. Linux, AI/staging,
full native compiler resource acceptance and native self-reproduction remain
open; this is not production-readiness acceptance.

### Native Compiler JSON Containers

The generated backend now supports `Json.object`/`Json.array`, typed object
setters and getters, array appends, copied object extraction, encoded array
extraction and compact encoding/display. Aliases share top-level mutations;
nested insertion/extraction preserves host deep-copy semantics, including
self-insertion snapshots. Objects encode in sorted UTF-8 key order. JSON
null/floating-point values and parsing are not implemented by this profile.

Storage admits 1024 live containers, 65536 live entries, 128 nested containers,
and 8 MiB of escaped encoding bytes. Container/entry/string storage participates
in collection; partial deep copies root source and destination. Replacement
reuses existing entries. Lookup/insertion still scan keys, and recursive copy
stack usage, fragmentation and compiler-scale memory/cost acceptance remain
open. No interpreter or Rust fallback is emitted.

The JSON differential test exposed a bootstrap dispatch inconsistency: local
JSON sends accepted only mutations, while general sends already supported
reads/encoding. Local sends now use the general dispatch path. A focused test
guards Number/Bool reads, encoding and self-insertion snapshot behavior; full
package/compiler reproduction is included in the acceptance checks below.

Sanitized differential tests cover aliases, key/control/NUL/Unicode encoding,
typed fields, nested snapshots, extracted copies, arrays, self-insertion,
field-only roots, returned string views, temporary storage reuse, collection
during deep copying, exact depth admission and depth/live-container/live-entry
failures, escaped output bounds, missing/wrong fields, kinds/arities/selectors.
The package and CI include a compiler-produced JSON example. Local acceptance
on 2026-10-03: 358 engine and 64 CLI tests pass (one diagnostic ignored), 101
sources typecheck and 279 package checks pass. Fresh release, exact compiler
and package reproduction, benchmarks, isolated installed-launcher execution,
self-reproduction and host ABI, security/release audits, formatting and diff
checks pass. All seven native samples are rebuilt with `cc -O2`, checked from
`/private/tmp` with an empty environment and link only `libSystem`; the JSON
sample also passes address/undefined-behavior sanitizers. Compiled HTTP smoke
passes six requests with hydration skipped. The built compiler's 309 messages plus its
initializer and entry exceed native 256-name function/selector tables;
an actual native-emitter probe fails with `native-c: name table limit exceeded`.
Compiler-sized lowering/emission is the next prerequisite. Config/File, native self-reproduction,
native server/install, JSON parsing, Linux/resource/AI/staging acceptance and
production readiness remain open.

### Native Compiler Cursors

The direct backend now supports the compiler's full `SourceCursor` and
`TokenCursor` message contracts. Source traversal advances by Unicode scalar
and yields a NUL scalar at EOF. Token traversal normalizes CRLF, preserves
blank lines and lone CR, omits a trailing delimiter, and yields empty text at
EOF. Relative lookahead clamps negative offsets to zero and stops safely at
EOF for signed-endpoint offsets. Remaining text and balanced call capture do
not mutate position; unclosed calls return the available suffix.

Both cursor kinds share 1024 non-moving, collectable slots. Input strings are
rooted through retained cursors, including cursors reachable only from object
fields; returned spans independently retain their input block. Cursor state
contains byte/logical offsets rather than copied token or character arrays.
Repeated distant lookahead still rescans, and views pin full input blocks;
native compiler-scale memory/cost acceptance remains open. All scans and
materialization loops consume the existing instruction budget.

Sanitized host/native differential tests cover EOF and Unicode positions,
CRLF/blank/trailing/lone-CR lines, aliases, lookahead endpoints, nested and
unclosed call capture, field-only roots, returned spans after reclamation,
temporary slot reuse, exact live-slot exhaustion, wrong kinds/arities and
unsupported selectors. The new compiler-produced package example and CI step
cover both cursors. Local verification on 2026-10-03: 357 engine and 64 CLI
tests pass (one opt-in diagnostic ignored), 100 sources typecheck, and 277
package checks pass. Fresh release, exact compiler/package reproduction,
benchmarks, isolated installed-launcher execution/reproduction/host ABI,
security and release audits, formatting and diff checks pass. All six native
samples are rebuilt with `cc -O2`, checked from `/private/tmp` with an empty
environment, and link only `libSystem`; the cursor sample also passes sanitizers.
Compiled HTTP smoke passes six requests with hydration skipped. Compiler JSON
lookup/AST containers remain the next native prerequisite, followed by Config/File.
No completed Linux run, native compiler reproduction, OS boundary removal,
native server/install, resource/AI/staging acceptance, or production readiness
is claimed.

### Native Token Buffer Storage

The generated C backend now implements `TokenBuffer.new` and append, next,
reset, count, isEmpty, join, and text without host dispatch. Shared references
observe the same cursor and retained tokens. `isEmpty` means cursor exhaustion,
not absence of retained tokens; append after exhaustion makes new tokens
readable. The public contract documentation has been corrected accordingly.

Storage is bounded to 1024 live buffers and 65536 live token entries, with an
8 MiB aggregate UTF-8 byte bound per buffer including join separators.
Unreachable buffer/entry slots are reclaimed. Object fields root buffers,
retained entries root immutable strings, and returned strings remain independent
roots. Exhausted reads produce ownerless empty strings rather than inheriting
the last allocation owner. This profile still needs compiler-scale acceptance.

Address/undefined-behavior-sanitized differential coverage verifies cursor and
alias semantics, Unicode/NUL, join/text/display, field-only roots, returned
strings, 70000 temporary buffers and subsequent string allocations, exact live
entry admission/exhaustion, exact byte admission, and kind/arity failures.
The packaged buffer sample and both source/bytecode harnesses pass, and CI
now builds/runs that sample on its platform matrix. Local macOS execution from
`/private/tmp` with an empty environment links only `libSystem`. Added CI
coverage is not proof of a completed Linux run.

Local verification on 2026-10-03: 357 engine and 64 CLI tests pass, one opt-in
diagnostic is ignored, 99 sources typecheck, and 275 package checks pass. All
five native samples are freshly emitted, compiled with `cc -O2`, and checked
against exact output. A six-request compiled HTTP smoke passes with hydration
skipped. Fresh release, exact compiler/package reproduction, benchmarks,
isolated installed-launcher execution/reproduction/host ABI, security audit,
release audit, formatting and diff checks pass. Source/TokenCursor support,
remaining collections, Config/File and
other OS adapters, exact native compiler self-reproduction, native server and
install integration, Linux/resource/AI/staging acceptance remain open. No
zero-Rust or production-ready claim is made.

### Native Classes And Object Graphs

The direct native backend now normalizes class members to direct functions with
an explicit receiver, generates numeric class/field/selector dispatch tables,
and supports constructors, scalar/implicit Unit field defaults, shared field
mutation, nested receivers, and returned object references. Unsupported
collections, protocols/function values, capabilities, and host calls still
fail closed; no interpreter or Rust runtime is linked into emitted executables.

Object storage admits 1024 stable slots with 256 field slots each. Identity is
separate and monotonic across storage reuse. A bounded worklist traces reachable
object fields and strings, preserving shared references and live cycles while
reclaiming unreachable cycles. Constructor/message receivers and arguments are
rooted during initialization and nested calls. Live-slot exhaustion collects
and retries once before failing. This is bounded prototype storage, not
compiler-scale or server physical-memory acceptance.

Sanitized differential tests cover real compiler-emitted nested message/borrowed
arguments, scalar/implicit Unit defaults, class-specific selectors, shared
mutation, dynamic strings held only in object fields, reachable/unreachable
cycles, monotonic identity retention, invalid receivers, missing fields/selectors,
arity failures, malformed/duplicate metadata, and a fully live over-capacity
graph. The packaged, fully typechecked object sample creates 5000 discarded
self-cycles and preserves aliased mutation and nested message results. It uses
owned values returned by messages to form stored aliases; move/borrow checks
were not weakened. Both source/bytecode harness checks and sanitized native
execution produce `changed!`, `second`, `2`, `2`, and `1`.

Object display still follows bytecode's identity spelling, while the source
runtime prints class names; that existing parity gap is explicitly tracked.
Collections, protocols/function values, source mappings, OS adapters, native
compiler self-reproduction/server/install integration, Linux evidence, resource
acceptance, and model/staging gates remain open.

Local acceptance on 2026-10-03: 357 engine tests and 64 CLI tests pass (one
cost-profile diagnostic ignored); 98 sources typecheck and 273 package checks
pass. Fresh release, exact compiler/package bytecode reproduction, isolated
installed-launcher execution/reproduction/host ABI, security/release audits,
format checks, and a six-request compiled HTTP smoke pass. All four native
samples are rebuilt with `cc -O2`, run from `/private/tmp` with an empty
environment, and link only `libSystem`. The final ownership-valid object sample
also passes address/undefined-behavior-sanitized execution. Model hydration was
skipped; no AI, staging, Linux, full object-display parity, Rust-free compiler,
or native-server acceptance is claimed.

### Mutable Buffer Entries

ScalarVm buffer updates now replace only the target language-owned entry's
encoded record. A linked list follows the existing source-cursor storage
pattern, with a fresh sentinel on each execution. Allocation and Unicode
content limits, alias sharing, cursor state, failed-update recovery, missing
identity behavior, and empty-record diagnostics remain covered. Older-entry
lookup remains linear; record encoding and native object storage remain.

Updating the newest of 64 buffers fell from 2,083 to 54 host-VM instructions,
with an 80-instruction regression ceiling. Focused tests also update the oldest
entry and verify that unrelated records remain unchanged. A packaged driver
checks source and executable-compiler-produced VM behavior with exact content
and allocation boundaries and reuse after failures. This is not whole-runtime
throughput or peak-memory evidence, and no instruction/resource budget or
native host capability changed.

Verification on 2026-10-02: the full engine run passes 343 tests; both focused
buffer tests pass again after the final empty-record compatibility adjustment.
All 64 CLI tests and 83-source typechecking pass. The fresh release run passes
all 251 harness checks, exact compiler/package-bytecode reproduction, and
installed launcher execution/self-reproduction/host-ABI checks from an isolated
directory. A compiled HTTP smoke completes six requests with zero failures;
the subsequent release audit passes with zero failures. Formatting and diff
checks pass.
The first release attempt correctly rejected artifacts built before the final
source adjustment; a fresh run rebuilds and verifies those artifacts.

The strict language-owned VM self probe still fails at its unchanged
500-million parent-instruction limit, sampled in `not:` called by `tail:`
during instruction dispatch. Its child budget and deadline remain unchanged.
A changed sampled stop is not proof of a completed phase or self-reproduction.
Native provider removal and full production readiness remain open.

### Validated Opcode Prefix Skips

ScalarVm dispatch now skips already-validated ASCII opcode prefixes directly
instead of rescanning them through generic `tail:`. All 14 affected prefixes
have differential empty, whitespace, quoted, newline, and Unicode operand
coverage. Generic parsing and execution/resource budgets remain unchanged.
One hundred jump dispatches fall from 18,700 to 8,700 host-VM instructions,
with a 9,500-instruction regression ceiling. This is a narrow overhead
measurement, not whole-runtime throughput or peak-memory acceptance.

The strict language-owned compiler self probe still fails at the unchanged
500-million parent-instruction limit, sampled in `bufferStorage:` while saving
a buffer record. The sampled call stack is not evidence that a compiler phase
completed. Its child limit and deadline remain unchanged; Rust provider
removal and full production acceptance remain open.

Opcode-prefix verification on 2026-10-02: all 344 engine tests and 64 CLI tests
pass; 83 sources typecheck. The fresh release passes all 251 package checks,
exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures (model hydration skipped);
release audit passes. Formatting and diff checks pass. The initial release
attempt stopped at formatting; the corrected source passed the fresh run.

### Balanced Buffer Identity Index

ScalarVm buffer identities now resolve through a language-owned skew-binary
forest, replacing the linear newest-to-oldest list. Sequential allocations
prepend one tree or merge the first two equal-sized complete trees under the
new record. Range lookup skips trees and descends a balanced tree; mutable
entry objects preserve aliases without rewriting unrelated encoded records.
The newest identity retains its direct lookup path. Execution creates a fresh
index, and missing identities, empty records, content/allocation guards, and
failed-operation recovery retain their previous behavior.

Focused checks cover all identities around merge boundaries through 1,024
allocations, signed integer endpoint and invalid identities, old/middle/new
record mutation, and reset. The largest measured lookup is 470 host-VM
instructions, with a 600-instruction regression ceiling. The existing newest
buffer update ceiling of 80 remains passing. A packaged driver covers all 128
identities, shared mutation, and invalid identities in source and compiled
modes. This does not establish whole-runtime throughput or peak-memory
acceptance; encoded record costs and native object storage remain.

The unchanged strict self probe now returns a child runtime diagnostic:
`scalar buffer allocation budget exceeded`, at
`OxCompiler::msg::lexCursor:buffer:` pc 54 after 384,740 child steps. The lexer
allocates a scratch TokenBuffer for each identifier, number, and string; those
allocations exhaust the existing 1,024-buffer ceiling. This is not successful
self-reproduction. The parent/child instruction budgets and deadline were not
widened, and no native provider was added or removed.

Indexed-buffer verification on 2026-10-02: all 346 engine tests and 64 CLI
tests pass; 84 sources typecheck. The fresh release passes all 253 package
checks, exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. The
compiled HTTP smoke completes six requests with zero failures, with model
hydration skipped; release audit, formatting, and diff checks pass. The strict
probe's buffer-allocation diagnostic above remains a failing migration gate.

### Lexer Scratch Allocation

Cursor lexing no longer allocates a TokenBuffer for each identifier, number,
or string. Local strings accumulate those values; the final token stream uses
one buffer. The executable compiler's `lex-value` mode reads `compiler.input`
and returns raw tokens without printing or validating a program. Existing
filesystem grants, lexical diagnostics, escape spelling, and cursor boundaries
are retained. No native provider or runtime budget changed.

Focused token tests include comments/CRLF, keywords, leading-zero numbers,
empty/escaped/Unicode strings, unterminated strings, unexpected symbols,
4,096-character tokens, and recovery across repeated calls. A child-runtime
test lexes 1,050 mixed tokens with a one-buffer ceiling, verifies the exact
stream/allocation count, and repeats execution after changing the source to
malformed input. The packaged harness exercises the rebuilt executable
compiler artifact under that same one-buffer ceiling in source and compiled
driver modes. Concatenation and encoded-value measurement still have costs;
this is not peak-memory acceptance or successful compiler self-reproduction.

The unchanged full self probe still exhausts 500 million parent instructions,
sampled in `measure:ceiling:` through `localStorageCharacters:value:` and
`storeLocal:value:`. It no longer reports the lexer buffer-allocation error in
this run. That sampled location does not establish a completed compiler phase.

Exploratory regression attempts exposed separate performance gaps: an
alternate entrypoint importing the entire compiler exceeded the unchanged
50-million host artifact-compilation budget, and a larger 3,300-token native
summary child fixture exceeded the unchanged 180-second deadline. The accepted
1,050-token harness uses the shipped executable compiler's `lex-value` mode;
it does not claim those larger/alternate-entrypoint cases pass.

Lexer-scratch verification on 2026-10-02: all 348 engine tests and 64 CLI tests
pass; 85 sources typecheck. The fresh release passes all 255 package checks,
exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. The full strict child
compiler probe remains failing at its unchanged parent instruction limit.

### Local Entry Storage And Size Transfer

ScalarVm now stores locals in mutable language-owned entries and links suspended
scopes instead of serializing the local table into each caller frame. Replacing
a value no longer rewrites unrelated bindings. A per-scope most-recent-entry
cache accelerates hot-name access; other lookups remain linear. Local stores,
loads, and parameter admission transfer validated Unicode size metadata instead
of rescanning retained values. Generic direct stores still measure their input.
No native provider or runtime budget changed.

Focused coverage checks a cold size cache with 64 bindings and a
5,000-character replacement, Unicode exact boundaries, signed-endpoint metadata
corruption, transactional rejection, lowered-limit compatibility, suspended
caller isolation, return reclamation, and execution reset. The replacement
fixture drops from 246,110 to 1,689 native VM instructions; loading that value
takes 1,569. Both have a 2,200-instruction regression ceiling. The packaged
`runtime-local-records` harness exercises scope isolation and recovery in source
and compiled modes. These checks do not establish total physical-memory bounds
or production timing, and the objects still depend on native storage.

The unchanged strict self probe still exhausts 500 million parent instructions,
sampled at `instructionAfterTen:` through `instructionAfterEleven:`. This is
not proof that a compiler phase completed, nor full language-owned compiler
self-reproduction. Rust removal and the remaining migration gates stay open.

Local-entry verification on 2026-10-02: all 351 engine tests and 64 CLI tests
pass; 87 sources typecheck. The fresh release passes all 257 package checks,
exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. The strict child
compiler probe remains failing at its unchanged parent instruction ceiling.

### Typed Caller Frames

Caller suspension, restoration, and diagnostic traversal now use a linked
`ScalarCallFrame` implemented in `.oox`, not JSON records embedded in a growing
serialized frame list. The original code cursor is retained and restored,
avoiding remaining-code serialization and cursor reconstruction on each call.
Stacks, checked size metadata, local counters, labels, return overrides, and
function/PC diagnostics preserve their existing contracts. Depth and aggregate
stack/local limits are unchanged. A missing caller frame fails before releasing
callee state, and execution clears abandoned payloads and resets the chain after
failure. Returned frames clear their payloads into a per-execution reusable pool,
avoiding one retained host object per sequential call. Native frame-object reuse
is checked over 100 calls, along with payload clearing after normal return and
error reset. Process-lifetime object identity reclamation remains open.

A packaged source/compiled harness checks restoration, accounting, missing
frame rejection, and recovery. Focused engine checks retain pointer identity
for a 30,000-character code cursor and preserve nested/deep trace and stack
budget behavior. This removes JSON-provider use for caller frames, not native
object/string storage or the Rust host VM. Full resource acceptance and actual
language-owned compiler self-reproduction remain open.

The final pooled-frame strict self probe still exhausts 500 million parent instructions,
sampled in `measure:ceiling:` through `call:` and `push:`. This sampled stack does not prove
completion of any compiler phase. No safety ceiling was raised, and this
failing migration probe remains separate from the passing package suite.

Typed pooled-frame verification on 2026-10-02: all 352 engine tests and 64 CLI
tests pass; 89 sources typecheck. The fresh release passes all 259 package
checks, exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. Earlier pre-pooling
full-suite/release runs were interrupted and superseded by these fresh runs.
Full language-owned compiler self-reproduction and actual Rust removal remain
incomplete; this is not full production readiness.

### Canonical String Concat Size Transfer

Child `String.concat` now derives its stack charge from checked input sizes
when both records match canonical string encoding. The additive JSON escape
profile makes the charge exact, including controls, quotes, backslashes, and
supplementary Unicode. Valid noncanonical JSON descriptors retain generic
measurement, preserving alternate escapes, field order, whitespace, and extra
fields. Operand pops reject corrupt metadata before arithmetic, and output
admission preserves exact stack limits without raising any safety ceiling.

The source/compiled harness checks Unicode encoding, exact and one-short
limits, noncanonical fallback, and recovery. Engine differential coverage
includes all codepoints 0..255, additional Unicode boundaries, empty strings,
both noncanonical operand positions, and signed-minimum metadata. A cold-cache
concat of two 5,000-character strings drops from 241,285 to 584 host-VM
instructions with a 1,000-instruction regression ceiling. Encoding/comparison
and copying still use native providers; this does not establish end-to-end
timing, total physical-memory bounds, or successful compiler self-reproduction.

The fresh strict self probe still exhausts the unchanged 500-million parent
instruction ceiling, sampled in `push:` through `finish:`. This is not proof of
a completed compiler phase. Return-value admission and other generic size
measurement paths remain, as do full self-reproduction and native-provider
removal gates.

Canonical-concat verification on 2026-10-02: all 354 engine tests and 64 CLI
tests pass; 90 sources typecheck. The fresh release passes all 261 package
checks, exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. The strict child
compiler probe remains failing at its unchanged parent instruction ceiling.
Native encoding/storage, total physical-memory and staging acceptance, and
actual Rust removal remain open; this is not full production readiness.

### Checked Return Size Transfer

Bytecode value returns carry the popped value's checked stack charge through
caller restoration, avoiding another encoded-text scan. Explicit Unit and
fall-through returns use their known charge. Callee leftovers are released
before result admission, and exact shared stack/local limits remain unchanged.
Raw noncanonical records retain their original spelling. Generic `finish:` and
constructor overrides keep measured admission, using the override's charge
rather than the discarded initializer value's charge. Nested caller overrides
are restored independently.

Underflow or corrupt size metadata aborts value return before frame/accounting
release, preserving the faulting callee trace. The source/compiled harness
checks Unicode/escape spelling, caller retention, underflow diagnostics, and
reset. Engine tests cover exact/one-short boundaries, Unit/fall-through returns,
noncanonical records, override replacement/restoration, leftover reclamation,
and invalid/signed-minimum metadata. A cold-cache 10,000-character Unicode
return drops from 241,295 to 546 host-VM instructions, guarded below 1,000.
Native storage/copying, generic measurement paths, full compiler-in-ScalarVm
self-reproduction, and actual Rust removal remain open.

The fresh checked-return strict self probe still exceeds the unchanged
500-million parent instruction ceiling, sampled in `not:` through
`instruction:` and `labelIndex:`. This sampled location does not establish
completion of a compiler phase. Full compiler-in-ScalarVm self-reproduction,
resource acceptance, and actual Rust removal remain failing or incomplete gates.

Checked-return verification on 2026-10-02: all 356 engine tests and 64 CLI tests
pass; 91 sources typecheck. The fresh release passes all 263 package checks,
exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Compiled
HTTP smoke completes six requests with zero failures, with model hydration
skipped; release audit, formatting, and diff checks pass. Full compiler-in-
ScalarVm self-reproduction still exceeds its unchanged parent instruction
ceiling; native storage, resource/staging acceptance, and actual Rust removal
remain open. This is not full production readiness.

### Compiler Execution Cost Diagnostic

The ignored engine test `compiler_self_execution_cost_profile` reads the
persisted compiler artifact and measures host self-compilation, then runs the
existing strict child driver at its unchanged 500-million-instruction,
180-second parent profile. After parent failure it inspects the retained child
fields directly, without executing more child code or changing production
runtime behavior. Run `./bin/oox verify-compiler-artifact` first, then:

```sh
cargo test --manifest-path bootstrap/engine/Cargo.toml compiler_self_execution_cost_profile -- --ignored --nocapture
```

On 2026-10-02, host emission took 48,993,716 instructions and produced 535,502
bytes using an absolute source path. The child used the portable source path
and stopped at the parent 180-second deadline: 296,925,728 parent instructions,
256,734 child instructions, child function `OxCompiler::msg::tokenForWord:`,
PC 69, depth 9. The child diagnostic field was empty because this was a parent
deadline, not a child-reported error. Path-dependent module/debug metadata means
the emitted host byte count is not the portable artifact's reproduction result.
The roughly 1,157 parent instructions per child instruction observed here must
not be extrapolated into a completion-time estimate or compiler-phase claim.

This establishes an execution-architecture problem to investigate before more
isolated hot-path optimizations. It does not close child self-reproduction,
native backend, provider removal, resource acceptance, or staging gates. The
opt-in diagnostic completed successfully as an observation test, while its
child workload failed. Fresh exact compiler/package-artifact verification and
release audit passed. The full engine/package/release suites were not rerun for
this test-only instrumentation and documentation change; their previous results
remain separate evidence.

### First Generated Native Execution

`runtime/native-c.oox` owns lowering of the compiler's bytecode into direct
C11 functions and branches. `runtime/native-driver.oox` emits through stdout;
no new native filesystem-write provider was introduced. The packaged
`examples/native-numbers.oox` exercises locals, loops, calls, saturated arithmetic,
and Bool output. The native backend rejects unsupported operations rather than
falling back to the Rust VM. This is an initial native profile, not the final
language runtime or full compiler backend.

The focused engine test compiles the backend through `.oox` compiler code,
compiles its generated C with undefined-behavior sanitization, compares output
against the host VM, and checks instruction/depth/stack/local/output exhaustion,
underflow, wrong kinds, unbound locals, integer endpoints, invalid inputs, and
recovery. Two declared source/executable-compiler harnesses cover emission and
sample conformance. The existing platform CI matrix now also compiles and runs
the packaged native example; no completed Linux run is claimed locally.

On this macOS host, the executable-compiler-produced emitter generated the
sample C, which compiled with `cc -std=c11 -O2`. Running the absolute executable
path from `/private/tmp` with an empty environment produced exactly `55`,
`9223372036854775807`, and `false`. `otool -L` lists only
`/usr/lib/libSystem.B.dylib`. The sample therefore runs without the Rust VM;
initial compiler/emitter execution still uses that VM. Native strings, objects,
collections, compiler self-reproduction, provider migration, server execution,
resource acceptance, native release/install integration, and Linux/staging
evidence remain open. See [the native profile](native-c-backend.md) for its
fixed limits and usage.

Final native-backend verification on 2026-10-02: 357 engine tests and 64 CLI
tests pass; the opt-in compiler-cost diagnostic remains ignored in the normal
suite. All 95 package sources typecheck. The fresh release passes 267 package
checks, exact compiler/package-bytecode reproduction, benchmarks, and isolated
installed-launcher execution/self-reproduction/host-ABI verification. Final
compiled HTTP smoke completes six requests with zero failures, with model
hydration skipped; release audit, formatting, and diff checks pass. Native
sample execution is verified on macOS only. This does not establish native
compiler self-reproduction, model acceptance, staging acceptance, or full
production readiness.
