# Language-Owned Response

## Direct Factory Returns

Public factories can be returned directly from typed functions, for example
`fn health() -> Response { return Response.text("ok"); }`, with the provider
explicitly imported. The compiler now dispatches dotted static calls before
class constructor syntax in return expressions. Previously a declared `Response`
caused this form to fail with `unsupported bootstrap bytecode constructor argument`.
The provider binding, exact signature checks and missing-provider rejection
still apply; constructor returns remain supported.

Regression coverage checks all six provider signatures, including a test-only
file provider, and executes text/html/json/status/redirect direct returns in
the public response driver. This does not implement `Response.file`.

The current native compiler image
`build/install/native-returned-factories-2026-10-06` executes this driver in
normal and ASan/UBSan builds. The native verifier also checks 13 directly returned
invalid factories and seven missing/mismatched bindings. Evidence:
`/private/tmp/oxide-returned-response.json`.

Returned-response HTTP dispatch remains open. `Function.invoke` is statically
`Object`; the language needs a checked typed callback-result boundary before
the shared application can safely consume a returned nominal `Response`.
Do not weaken general `Object` assignability to make this integration typecheck.
The current HTTP application still admits borrowed request/reply handlers only.

## Representation

`runtime/http-public-response.oox` declares the actual `Response` class used by
explicitly imported native programs. Its current representation holds a status,
text body, content type, optional Location, ordered cookie fields, and a diagnostic.
Construction uses `Response status:body:contentType:`. Invalid statuses retain
the public factory's 100-through-599 diagnostic, including signed integer extremes.

`snapshot` returns an independent value with copied strings. `withCookie:value:`
returns a snapshot rather than modifying its receiver. Cookie validation matches
the current host policy: nonempty ASCII names contain letters, digits, `_`, `-`;
nonempty values additionally permit `.`. Every cookie includes
`Path=/; HttpOnly; Secure; SameSite=Lax`. Cookie chains retain the host's
outermost-first header order. An invalid copy retains its diagnostic and cannot
be framed successfully, while the original value remains usable.

`framing:headers:head:` creates a fresh `HttpResponseFraming` under caller-supplied
body, header-count and head-byte budgets. It adds Content-Type, optional Location,
and Set-Cookie fields through the transactional header validator. The caller then
uses the framer's `encode:body:head:` and checks its diagnostic. Repeated framing
does not consume the response; HEAD, UTF-8 byte lengths, bodyless statuses and
reserved/header-injection rejection remain owned by the existing framer.

## Factory Bodies

The provider implements `httpResponseText`, `httpResponseHtml`, `httpResponseJson`,
`httpResponseStatus` and `httpResponseRedirect` as language-owned functions.
These are implementation targets for the public static factory spellings when
the program explicitly declares/imports the Response class. Source execution,
host bytecode and the language compiler bind `Response.text/html/json/status/redirect`
to these functions. Text/HTML preserve their UTF-8 content
types; JSON/status preserve application/json without parsing or rewriting the
body. Redirects use 303, an empty text body, and require a local absolute path
that does not begin `//` or contain CR/LF, matching the current host factory.
The framer subsequently rejects values unsuitable for an HTTP header, even
when the host's redirect-construction policy accepts them.

Invalid status/redirect factory calls now invoke `Runtime.fail` with the public
diagnostic. They never return an error-bearing value or execute subsequent code.
The low-level constructor and cookie/framing operations still retain diagnostics
in `Response.error`. Native failure is process-fatal; request-local containment
must be implemented before these factories can serve production requests.
Without a declared Response class, existing host factory behavior is unchanged.
With that class declared, a called factory must have its expected owned-parameter
signature and return Response. Missing functions or mismatched parameter, borrow
or return types are compiler errors, not silent host fallbacks. `Response.file`
requires `httpResponseFile`, which is not yet implemented in this provider.

This is an intermediate value/provider contract, not a replacement public API.
Automatic provider loading, files/streaming, `send`, returned-response
dispatch, security-header policy and default production listener migration are
still open. Setting Location directly is not the public redirect factory and
does not enforce its local-path policy; use the internal redirect body to apply
that validation. This class is not production readiness.

## Verification

- `./bin/oox harness harnesses/runtime-http-public-response.ooxh` checks source/VM
  agreement and bootstrap bytecode, owned/borrowed Response signatures, snapshot
  isolation, cookie order, GET/HEAD framing, invalid inputs and header-budget errors.
- `cargo test --manifest-path bootstrap/engine/Cargo.toml language_public_response_matches_cookie_policy`
  checks strict ownership/typechecking, all 128 ASCII characters as cookie names
  and values against the host helper, empty/Unicode rejection, 422 HEAD framing
  and signed integer extremes in source and VM execution.
- `cargo test --manifest-path bootstrap/engine/Cargo.toml language_public_response_factory_bodies_match_host_contract`
  verifies factory status/content type/body preservation, range boundaries and
  integer extremes, and 135 redirect targets against the host's validation helper,
  including every ASCII character and Unicode, in source and VM execution.
- `cargo test --manifest-path bootstrap/engine/Cargo.toml language_public_response_factories_fail_without_returning_invalid_values`
  verifies six invalid statuses, including integer extremes, and seven invalid
  redirects against source/VM diagnostics, with no returned output.
- `node scripts/native-public-response-smoke.mjs <native-image>` verifies the image,
  snapshots/hashes the import graph, compiles with an empty environment under
  the unchanged compiler profile, and checks exact harness output in normal
  and ASan/UBSan executables through public factory spellings, plus thirteen
  invalid calls that must exit with exact diagnostics and no stdout and five
  rejected provider bindings. The report marks explicit-provider public binding
  verified while complete factory/file/listener migration remains false.
  It also checks a heap String retained by an object across String-arena
  pressure, 3,000 temporary object allocations and subsequent collection, in
  normal and ASan/UBSan builds.
- `cargo test --manifest-path bootstrap/engine/Cargo.toml public_response_factory_binding`
  proves a declared provider body executes in source, host bytecode and language
  compiler bytecode; rejects missing/mismatched providers; and checks that reused
  compiler state does not redirect later host-only programs. All six host-only
  factory targets and parameter signatures are checked, including partial-name
  rejection, after consolidating signature lookup and static dispatch.
