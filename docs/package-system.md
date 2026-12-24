# Package System

## Language-Owned Core And Symbol Admission

The real core-source and package-symbol collectors execute
`runtime/package-analysis.oox`. `NativePackageAnalysis` consumes an owned copy
of the declaration roles and requests opaque source ordinals in declaration
order. Core collection selects only library/compiler declarations; symbol
collection includes every role. Repeated declarations are charged and emitted
again, unlike import-graph deduplication. Skipped roles do not consume file/byte
slots and are not opened. Neither flat collector follows imports.

The language owns the existing 1,024 selected-file, 8 MiB per-file, 32 MiB
aggregate and 4,096 aggregate-symbol admission limits. Empty files still consume
a file slot; they remain admissible at zero remaining bytes. Rust observes AST
symbol counts without constructing symbol records first, capping overflow
observations at 4,097; `.oox` decides aggregate admission before record allocation.
The former Rust collectors and source budget are test-only oracles, with no
production fallback. Count/byte refusal ordering and diagnostics are preserved.

The bridge retains cumulative 50-million-instruction/30-second active-policy
budgets across evaluator resets; host I/O/parsing time is excluded. Role
transport is bounded by the existing 8 MiB buffer ceiling. Fixed-version typed
results enforce ordinal bounds, monotone counters and allowances; invalid
transport or results poison the session. No filesystem path or source content
is embedded in policy requests/results. Rust retains original manifest paths,
regular-file validation, bounded UTF-8 reads, parsing, AST count observations,
symbol extraction, core-symbol duplicate validation and serialization. This is
not native filesystem loading or removal of the default Rust executable.

## Language-Owned Source Import Traversal

The source runtime, source/legacy harness checks and unrestricted CLI import
loader follow `runtime/import-graph.oox`. `NativeImportGraph` requests each
`load`, `resolve` and dependency-first `emit`, then terminates with `done` or
`failed`. It owns visitation, active-cycle detection, duplicate suppression,
edge order, depth/source limits and cumulative source-byte accounting. The former
Rust DFS is compiled only as an independent test oracle; there is no fallback.

The host canonicalizes requested paths into dense opaque identities, opens
nonblocking validated regular-file descriptors, performs bounded UTF-8 reads,
parses import declarations and retains source contents until emission. Filesystem
paths are not round-tripped through lossy strings for identity or opening.
The merger consumes the verified root-last emission order instead of querying
the entry path again or comparing display paths to canonical identities.
Canonicalization happens one requested edge at a time, preserving earlier-child
parse-error precedence over a later missing import. JSON-escaped edge queues
preserve embedded newline/control characters without line-framing collisions.
Parent/queue slots are reused by depth; only visitation grows by admitted source.

Existing ceilings remain 128 active sources, 4,096 distinct sources, 4 MiB per
source and 64 MiB total. The host still enforces one-byte overflow probes before
UTF-8 decoding. The policy bridge preserves cumulative 50-million-instruction and
30-second active-evaluation limits across evaluator calls, excluding host I/O.
Observation buffers retain the existing 8 MiB limit. Invalid transport/results
poison the session; unexpected/replayed observations fail closed.

This is executable traversal policy in the existing host, not a zero-Rust loader.
Canonicalization/I/O/parsing, AST merging and removal of library `main` functions
remain Rust adapters. Declared-package forests use the mode described below;
the language compiler's own import expansion is separate from this controller.
Native policy fixtures do not prove native filesystem loading, Linux execution,
physical-resource acceptance or production readiness.

## Language-Owned Declared Import Forests

The real declared-package collector also follows `NativeImportGraph`, using its
forest factory. Package entry analysis, linked typecheck sets and source loading
with an explicit declaration boundary share language-owned traversal/admission.
The former package DFS is test-only, not a fallback. Flat core-source and symbol
inventory admission use the separate controller described above.

The host canonicalizes all declared paths into a sealed, unique ordinal registry.
The policy requests each root lazily through `entry`, preserving error precedence
when a later root is missing. A canonicalized dependency/entry is observed as its
registered ordinal or the refusal sentinel `-1`; the language decides admission
before any source read. Declared ordinals need not match discovery order. Visited
state and byte/file accounting persist across roots, including aliases/repeats.
Unused declarations do not consume the visited-source budget.

This analysis profile retains its separate limits: 128 active sources, 1,024
visited files, 8 MiB per file and 32 MiB aggregate. It does not inherit or raise
the standalone profile's limits. Whole-forest policy work retains the cumulative
50-million-instruction/30-second active-evaluation budget and 8 MiB transport
bound. Native capacity/byte observations verify policy decisions, not native
filesystem I/O or physical-resource acceptance. Host canonicalization, descriptor
validation, bounded UTF-8 reads, parsing, diagnostic framing and AST handling
remain adapters; the default executable, engines and package lifecycle remain
Rust-backed.

Created by Barrett Breshears.

Objective Oxide projects use `oox.pkg` to declare the app, source files,
harnesses, and model dependencies.

## Language-Owned Manifest Admission

The default command host now delegates declaration parsing and admission to
`NativePackageManifest` in `runtime/native-package-manifest.oox`, through its
`nativePackageManifestForHost` entrypoint. The former Rust tokenizer, directive
dispatcher, duplicate/configuration validation and asset-admission implementation
are removed from real package loading. Rust retains the bounded regular-file
read, UTF-8/non-NUL text boundary, fixed-version JSON decoding, typed graph
conversion, secret resolution and the remaining command lifecycle. Policy
execution or decoding failure refuses admission; there is no Rust-parser fallback.
The cached program contains only checked policy/dependency code; manifest text
is passed as data to a fresh runtime, not interpolated into executable source.

The host reader still accepts at most 1 MiB, including an exact-limit manifest
padded with comments. Its policy entrypoint uses a 1,048,576-character ceiling;
the ordinary native `parse:` selector retains its 262,144-character ceiling.
A UTF-8 byte count can prove the character count fits without a scalar scan;
larger byte counts still use the bounded scalar count. This preserves multibyte
native boundaries rather than changing them into byte limits.

Both entrypoints apply the language policy's 4,096-character token, 4,096-directive,
32-profile and 64-linked-set ceilings. Host loading now inherits these record
limits and the existing strict quote closure/separation, declaration uniqueness,
path/role, main-membership and active-profile rules. Previously tolerated
unterminated/adjoining quoted tokens, duplicate singleton metadata, invalid
linked members and unknown profiles refuse earlier, before provider lookup.
Unknown directive text and private binding values are not echoed in diagnostics;
rejected reports expose no graph. CLI errors now carry the policy's line and
category instead of the former Rust diagnostic wording.

Source, profile and linked-set array order is preserved; mapping fields decode
in canonical key order. Actual configuration/secret-overlay values are unchanged.
Focused host/VM/sanitized-native checks cover real repository admission, exact
host input size, unchanged multibyte native limits, full directive/profile/set
capacities, rejection privacy and recovery. This is a Rust embedding of a
language-owned admission policy, not a standalone native package CLI or overall
zero-Rust/production acceptance. Compiler-side package-plan readers, filesystem
authority, bundle lifecycle, clean-host and target/staging gates remain separate.
The admission-only checkpoint is recorded in
`build/verification/package-admission-policy.json`.

## Language-Owned Configuration Selection

`runtime/package-configuration.oox` selects the effective public/private bindings
on the default package path. The host supplies bounded JSON-line metadata with
only binding keys, kinds, scope ordinals and snapshot indices, plus profile names.
Setting values, environment-reference names and resolved credentials never enter
this selection policy. Manifest admission still reads declared values/reference
names; resolved credentials enter neither policy. The fixed-version result maps keys to original indices.
The host validates every index and key against its immutable snapshot before
performing any environment lookup. Policy failure has no Rust-overlay fallback.

Selected-profile secrets override selected settings; selected settings override
base secrets, which override base settings. Within one scope/kind the last
binding wins. An unselected profile has no effect. Missing selected secrets do
not restore shadowed public values or base credentials. Unknown requested
profiles refuse without echoing their names. No selection and an explicitly
requested empty profile name remain distinct.

Metadata is limited to 8 MiB, 4,096 rows, 32 profile scopes and 4,096 binding
indices, emitted in dense snapshot order. Each record has a 65,536-byte envelope and strict schema, integer,
duplicate-field and quoting checks using the language JSON codecs. A typed
projection avoids reparsing JSON for each precedence pass. The policy retains
the original execution limits rather than granting larger budgets for capacity
fixtures. Decoded control characters in keys remain data, not record delimiters.

Rust still owns environment access, private credential storage, harness overlays,
filesystem authority and the remaining package lifecycle. This change is not
native provider support, host removal, deployment or production acceptance.
The selection checkpoint is recorded in
`build/verification/package-configuration-policy.json`.

## Language-Owned Harness Admission

`runtime/harness-admission.oox` now owns directive parsing and admission for
`run_harness`, `load_harness_context` and contract-harness validation. The old
Rust directive parser, check parser and JSON-string decoder are compiled only
for the independent test oracle; production has no parser fallback.

The policy produces a fixed-version, fully admitted definition: optional name,
public settings and ordered check records. Quoted values use the existing
language JSON string codec, including escape, Unicode and surrogate validation.
Check kinds, expectation placement, single-valued error expectations, duplicate
names/settings and the 1,024-path typecheck ceiling are decided in the language.
Unknown directives/check kinds now produce fixed diagnostics without echoing
untrusted tokens. Rejections expose no settings or partial check plan.

The host retains bounded regular-file/UTF-8 reads (8 MiB), typed result decoding,
relative/absolute path conversion and execution adapters. Its decoder rejects
invalid identities, field types, check shapes and expectation shapes before
opening any check input. Existing source count and aggregate byte limits for
typechecking remain unchanged. Admission neither opens check sources nor runs
them. Empty context-only harnesses remain valid; contract validation separately
requires at least one admitted check.

The language parser keeps the existing directive/JSON-value grammar: Unicode
boundary whitespace, ASCII directive separators, decoded empty names/values,
case-sensitive settings, repeated checks and ordered exact/prefix outputs.
Non-typecheck checks still select their first path; typecheck retains all paths.
The 8 MiB input envelope is a transport maximum, not a larger execution budget;
normal instruction, time, allocation and result limits still apply. This moves
real admission ownership, not the source/bytecode engines, test execution,
filesystem authority or the default Rust host.
The current checkpoint is `build/verification/harness-admission-policy.json`.

## Language-Owned Harness Check Control

`runtime/harness-controller.oox` now requests execution stages and adjudicates
all nine harness check kinds on the default host path. Rust dispatches the
requested parser/typechecker, legacy compiler preflight, source engine,
bootstrap compiler and bytecode engine adapters; it no longer compares output
expectations, source/bytecode outputs, or expected runtime errors to decide a
check's verdict. The former output matcher is a test-only oracle.

The controller stops on adapter setup failure, compiler failure, wrong-stage or
replayed observations, unexpected runtime success and mismatched results.
Missing required error/resource expectations fail before an engine starts.
An unavailable source is not an expected runtime error. Mismatch diagnostics
do not echo expected or actual values; ordinary adapter/runtime diagnostics
remain available for failures. Each check has a fresh controller, so a failed
check cannot poison the next check in a suite.

Observations and expectations cross the local bridge as typed token buffers,
not parsed JSON strings. Raw empty chunks, embedded newlines, CRLF, NUL and
Unicode remain distinct. `run` and historical `vm` match flattened logical
lines; `bootstrap-vm` matches raw captured chunks. Conformance compares raw
source and bytecode vectors, while error and resource checks retain their exact
or independent-prefix contracts. The historical `vm` adapter still performs a
legacy bytecode/main preflight and then source execution; it is not relabeled
as genuine bytecode execution. Bootstrap/conformance branches use the bytecode
engine. Native policy fixtures do not certify native engine execution.

The bridge validates fixed-version transition records, poisons invalid sessions,
and bounds raw token-buffer transport using the existing 8 MiB buffer limit.
Source policy evaluation has one cumulative 50-million-step/30-second active
budget per check, including setup and report views. Top-level runtime counter
resets cannot replenish that budget. Time waiting for the independently bounded
engine adapters is excluded from policy-active time. Native policy fixtures use
the unchanged native default profile, including its separate deadline and
allocation limits. Neither bridge enlarges the engine's output or work budget.

Filesystem authority, artifact structural admission, source/compiler/VM engines,
suite accounting, contract minimum-check enforcement and the default executable
still use Rust. This is executable control/verdict ownership, not full native
harness execution or production acceptance.
The current checkpoint is `build/verification/harness-controller-policy.json`.

## Provider-Free Operational Check

With a current, self-reproducing `build/bytecode/ooxc.oox.ooxbc`, explicitly run:

```sh
cargo test --release --manifest-path bootstrap/engine/Cargo.toml --test compiled_app_load -- --include-ignored --nocapture
```

This opt-in test compiles the actual local-model application and its operational
routes in a private workspace with an empty credential environment, disabled
model hydration and an owned loopback server. It verifies six-request load
reports, corrupted job-store failure/redaction, continued health and repair
recovery. Reports must bind the exact fixture source digest and every scheduled
request; malformed-state failures cannot be reported as successful load.
The server is killed/reaped and temporary state is removed on completion or
assertion failure. Default test runs skip this generated-artifact-dependent check.

This is Rust-hosted bytecode operational coverage, not native serving, inference,
physical-resource or production acceptance. The current repository's separately
captured operational receipt is in `build/verification/operational-load.json`;
release admission must still be checked independently with `bin/oox release-audit
--json`. Neither command installs or deploys the package.

Command-host and source-language native-parser `name` and `version` declarations must each occur at most once
and use nonempty output filename components: no `.`/`..`, path separators,
colon, control/Unicode line-separator characters, Windows-reserved filename
punctuation (`<>\"|?*`), leading/trailing whitespace or trailing dot. Ordinary
Unicode, internal spaces and build metadata such as `0.1.0-beta.1+build.2` remain
accepted. Values are not normalized; duplicate declarations are refused even
when identical. Omitted labels retain each parser's existing defaults. This is component
validation, not mandatory semantic versioning, length/uniqueness certification,
symlink containment or full native/compiler manifest-policy parity. Native label
checks use the same Unicode whitespace/control and reserved-character policy;
they do not change profile/configuration/model keys, path policy, parser input
budgets or compiler-side package readers. The native smoke suite checks optimized
and address/undefined-behavior-sanitized executables, including refusal, accepted
Unicode/internal whitespace and parser recovery without exposing a rejected graph.

In both the Rust command host and source-language native manifest parser, all
declared sources/roles, main, harnesses, serve harness, assets and typecheck
members must also use canonical package-relative component spellings: `/`-joined
nonempty safe components with no absolute/drive paths, parent/dot segments,
backslashes, repeated/trailing separators or unsafe component characters.
Nested paths, hidden-name components, Unicode and internal spaces remain allowed.
Existing role/extension, asset-location and main-declaration checks still apply.
Bundle writing independently preflights its complete path list before creating
directories or copying files, including callers constructing manifests directly.
The native parser applies the label predicate to each component using raw token
text, preserving accepted path bytes without normalization. Rejected admission
reports expose no graph; the parser can recover on its next input. The shared
`SourcePath` runtime API and its consumers are unchanged. Native manifest input,
token and path budgets still apply, and compiler-side readers are unchanged.
These are lexical spelling rules, not filesystem canonicalization, symlink
containment, race protection or full native/compiler-side parser equivalence.

Bundle file copying opens a regular source descriptor before creating its
destination parent, then streams bytes through `io::copy` and preserves source
permission bits. Destination symlink leaves are refused; Unix opens additionally
use `O_NOFOLLOW | O_NONBLOCK`, verify a regular single-link destination and
reject source/destination inode identity before truncating. Same canonical paths
are refused as well. Source regular-file symlinks remain supported. Unix source/
destination FIFOs refuse without waiting for a peer. A shorter replacement
truncates stale tails only after destination checks succeed.
These guards apply to bundle files, not every install copy. They do not pin
parent directories, prevent all replacement/link races, preserve ACLs/xattrs,
provide fsync/atomic promotion/rollback or bound total copy time/bytes. Non-Unix
FIFO latency and race-free destination-link handling are not certified. Failures
can leave a partial bundle; this is not installed-package acceptance.

The command-host `oox.pkg` loader accepts regular UTF-8 files of at most 1 MiB.
It checks opened-file metadata and independently caps actual reads; on Unix,
nonblocking opens refuse FIFOs without waiting for a writer. Exact-size input
still requires the existing manifest syntax and configuration/source validation.
Oversized, invalid UTF-8 or nonregular manifests are not truncated or rewritten.
Regular-file symlink targets, CRLF and optional final newlines remain supported.
Commands requiring a package fail before audit/success output on read refusal;
existing optional-manifest fallback behavior is unchanged. This current host
policy is not a package setting and does not change native/compiler-side
manifest readers, raw fingerprint/copy operations, containment, atomic snapshots,
physical-I/O deadlines, non-Unix FIFO latency or overall memory/time guarantees.

## Public Configuration Presence

`Config.has(key)` takes one String and returns Bool. It tests membership in the
current public settings snapshot: an explicitly empty value is present, while
an absent key is false. It does not read environment variables, files or private
credential values. Use it before `Config.get(key)` when an optional setting needs
an application-defined default; `Config.get` still rejects an absent public key.

Reserved credential names (`session.secret`, `payment.webhook_secret`,
`payment.provider_secret`, `server.admin_token`) and every declared private key
are errors, not false. This also covers declared-unavailable and empty private
bindings and private/public shadowing. `Config.has` must not be used as a private
credential-presence API; explicit `Secret.bound` retains that separate contract.
Wrong arity/type refuses without coercion. Ordinary public `Config.set` changes
are visible, but existing protected-policy and credential mutation guards remain
unchanged. Presence alone does not validate a TTL, establish trust or authorize
credential issuance.

Source/ordinary VM and direct language-emitted native calls support this API.
Native execution requires `configuration` capability and explicit startup grants,
with no ambient lookup. The minimal scalar child deliberately refuses
`Config.has` and recovers for subsequent supported execution; it does not delegate
to host configuration. Configurable trusted TTL parsing, expiry arithmetic and
public Session API parity remain separate unfinished work.

## Library Bytecode Artifacts

Package build and artifact verification allow a `library` source to emit a
module without `entry main`. They preserve that library bytecode as emitted by
the `.oox` compiler; no synthetic main is added. Compiler, application, example
and legacy application-role sources still require `entry main`. The package's
configured `main` requires it even if the same source is marked `library`.
Direct VM execution and serving keep their independent executable-entry checks;
the library role does not make a module runnable. Existing library fixture mains
remain accepted, and imported-library main stripping is unchanged.

## Bootstrap Text Input Policy

Source execution and the bootstrap bytecode host accept `File.read` only for
regular-file descriptors containing valid UTF-8, at most 8 MiB (UTF-8 bytes,
not characters). The reader probes at most one byte beyond the ceiling and
rejects overflow with `text file byte limit exceeded`, before decoding. This
new restriction replaces unbounded text reads; it does not truncate or normalize
content. Empty files and regular-file symlinks remain supported. Unix input
opens are nonblocking to avoid FIFO waits, with a descriptor regular-file check
before reading. Missing/unreadable paths, nonregular descriptors and invalid
UTF-8 are errors. This is not native-runtime certification, a filesystem deadline,
a total-memory limit, or a path-confinement guarantee.

## Bootstrap Media Response Input

Source `Response.file`, default `/media/` routes and bootstrap bytecode HTTP
file responses read at most 12 MiB plus one overflow-probe byte from a regular
descriptor. Oversize and nonregular files are refused; Unix opening is
nonblocking to avoid FIFO writer waits. This is a fixed response-read ceiling,
not the configurable upload `media.max_bytes` policy. Binary bytes remain
unchanged, without decoding or truncation. Explicit source/compiled HTTP file
failures return generic 500 responses; default media read failures remain 404
and lexical path refusals remain 403. Direct source `Response.file` raises a
runtime error. Compiled file responses resolve their path when serving HTTP,
not when the response object is created.

On Unix, bootstrap media reads additionally open the real `media` directory
without following its leaf, then use descriptor-relative `openat` calls that
refuse symlinks at every component. Intermediate components must be directories;
the final descriptor must be regular. This rejects symlinked roots, parent
directories and leaves, including links whose targets are inside `media`.
Use real directories/files for bootstrap-served media, with directory components
readable/searchable by the host. Ordinary `File.read`
and `File.readBytes` keep their separate symlink-compatible input policy.
Non-Unix bootstrap hosts retain ordinary path opening and do not gain Unix
symlink-traversal protection. Native runtime behavior is unchanged.

The initial working directory/root ancestors and mount topology must be trusted.
Admitted directory descriptors remain anchored if names change, but this is not continuous ancestry
validation, ownership/hardlink attestation, payload provenance or mutation
isolation. Decoded uploads use the publication policy below; generated-image
backend writes remain separate. No
filesystem deadline, total-memory guarantee or native certification is added.

## Bootstrap Authentication Encoding

Authentication tokens use a separate policy: bootstrap session/role-session,
CSRF and payment-webhook verification requires canonical unpadded URL-safe
base64, including zero unused trailing bits. Padding, whitespace, standard-only
alphabet characters and malformed blocks are refused. Issued token format is
unchanged. This is an intentional rejection of previously accepted signature
encoding aliases, not a new signing algorithm. Separate input limits follow.
Native authentication decoding is not certified by the bootstrap checks.

Bootstrap source session/role-session tokens are limited to 4,096 bytes, and
CSRF tokens to 8,192 bytes, inclusive, before delimiter scanning, token HMAC
verification or payload decoding/parsing. Role lookup and CSRF issuance also
validate their session against the session bound. All three verifier signature
paths, including payment webhooks, require 43 canonical encoded bytes and decode
into a fixed 32-byte buffer. Issued tokens, including maximally escaped allowed
claims, fit these limits; larger externally signed tokens are refused. This does
not bound earlier request/argument allocations, total memory, execution time or
valid webhook payload bytes. Transport limits remain independent.

Session and CSRF payloads must be UTF-8 JSON objects with unique decoded keys
at every nesting level, including unknown fields and escaped key spellings.
Parsing happens only after successful HMAC verification. Session subject/role
lookups share the same verified claims: a nonempty subject of at most 256 UTF-8
bytes, an unsigned future `expiresAt`, and an optional role that is either empty
or at most 64 lowercase ASCII letters/digits/hyphens. Missing roles retain the
legacy empty-role meaning; a present role of the wrong type is rejected rather
than defaulted. Unknown unique claims and absence of a nonce remain compatible.
Role lookup no longer decodes/parses the same payload twice. CSRF retains exact
session-string binding and unsigned future expiry. Externally signed duplicate
or out-of-policy claims are intentionally refused; this does not imply an
ability to forge signatures. General `Json.parse` and native providers are not
changed by this policy.

## Bootstrap Decoded Upload Publication

Decoded source uploads accept canonical padded or valid unpadded base64, ignoring
ASCII whitespace and normalizing legacy standard/URL-safe alphabet spellings.
Malformed padding, nonzero unused trailing bits, trailing data after padding and
extra commas are refused. Data URLs require the recognized `data:...;base64,`
form and existing allowed MIME labels; MIME does not attest the decoded format.
For `media.max_bytes = L`, raw input is capped at `4 * ceil(L / 3) + 64 KiB`,
including the header and whitespace. Non-whitespace payload symbols are capped
at `4 * ceil(L / 3)` before decoding; the exact decoded limit is then checked
before any file publication. Checked arithmetic refuses overflowing settings.
At most one rounded block (`L + 2` decoded bytes) reaches that final check.
These are input/data bounds, not total-memory or execution-deadline guarantees.
Transport request/header/body limits are independent and can reject input first;
the helper ceiling is not full-size HTTP upload acceptance evidence.
The raw ceiling and stricter encoding validation are compatibility restrictions.
Started delegate notification ordering remains unchanged on later refusal.
Session/CSRF token helpers and native decoding are not changed by this policy.

On Unix, source `Media.saveBase64` and `Media.saveBase64WithDelegate` create/open
real directory parents through no-follow descriptors, write an exclusive fresh
staging inode under private `build/runtime/media-publication/` outside `media/`,
close it and use `renameat` between admitted directory descriptors to publish.
Private staging and media must share a filesystem: cross-filesystem rename
errors fail closed without a non-atomic copy fallback. Stable leaf
symlinks and nonregular destinations are refused. Existing regular files are
replaced rather than truncated, preserving contents at their other hardlink
names. A raced leaf link can be replaced by name but is never followed for the
write. Concurrent successful writers are last-rename wins, not compare-and-swap.

The case-insensitive `.oox-upload-` prefix is reserved for every media path
component. Default serving rejects reserved paths with 403; source/compiled
`Response.file` and upload APIs refuse them too. Staging cleanup is best-effort
and affects only the operation's reserved name, not a directory-wide sweep.
New payloads use mode 0600 subject to umask, without preserving destination
permissions/ACLs; inherited directory ACLs are not attested. New directories use
0777 subject to umask. The host must own/trust both private and public publication
directories and be able to read/search them. Parent directories
created before a later failure may remain. Existing data-URL/MIME/payload limits
and delegate notification ordering are unchanged.

These guarantees apply to decoded source uploads on Unix, not generated-image
backend writes or native execution. Non-Unix uploads retain ordinary path writes
without these link/atomicity protections. No fsync/crash durability, whole-I/O
deadline, quota, hostile-directory-writer isolation or callback acknowledgement
is established. Root ancestors/mount topology remain trusted; admitted directory
descriptors do not continuously revalidate ancestry after renames.

## Payment URL Configuration

Payment configuration URLs are parsed as HTTPS URIs rather than accepted by a
prefix. Checkout origins must have only a root path; API endpoints require a
non-root path. Neither role permits queries, fragments, credentials, invalid/
zero ports or whitespace/backslash injection. IPv6 and valid explicit ports are
supported. These configuration checks do not establish payment-sandbox acceptance.
Runtime payment guards now share those parsed URL rules with auditing. Provider
checkout redirects must also parse as valid HTTPS URLs and satisfy the existing
exact configured-origin boundary. Same-origin session queries remain allowed;
credentials, fragments, backslashes and control-character injection do not.
Origin trailing-slash normalization remains unchanged.
The checkout API client does not follow provider HTTP redirects. Configure the
final HTTPS API endpoint directly; a 3xx is refused like any other non-2xx
response. The JSON response's admitted checkout URL is a separate browser
redirect, not permission for the server to follow an API Location header.
Provider response bodies must fit the existing byte ceiling and be valid UTF-8
before JSON decoding. Exact-boundary Content-Length/chunked responses are accepted;
oversized, invalid-UTF-8 or unreadable bodies are refused without a checkout result.
Truncated transfer framing is also refused. The checkout agent's configured
whole-request deadline covers response-body reads; repeated small chunks cannot
reset it. These behaviors are covered by local transport regressions, not live
provider availability or TLS deployment acceptance.
Checkout success is additionally refused at or after the configured whole-request
deadline, measured across configuration, transport, body reading and JSON/URL
validation. The existing I/O timeout remains in force. This acceptance guard is not
hard scheduling preemption, cancellation or a guarantee that an upstream checkout
was not created; a timeout must not be treated as safe automatic retry evidence.
Checkout provider JSON requires a string `url` and unique object keys throughout,
including nested metadata and escaped-equivalent key names. Optional metadata is
allowed, but later values cannot shadow earlier claims. URL admission still
requires parsed HTTPS and the configured checkout-origin boundary.

## Staging Evidence Records

The generated `.staging` summary keeps each dynamic value on one physical line.
Package labels, evidence-directory names and check details escape backslashes
as `\\` and control characters plus Unicode line/paragraph separators as
literal Rust-style `\u{...}` text. Ordinary Unicode, spaces and `=` are preserved.
Per-check console details use the same escaping. This prevents path/diagnostic
record injection and terminal-control output; it does not change input evidence
syntax, normalize bytes before hashing, authenticate evidence or prove staging
acceptance. Consumers must parse fields before interpreting display escapes.

Each of the five required staging attestation files must resolve to a regular
file of at most 1 MiB. The same bounded reader used for release CSV reports
checks opened-file metadata and independently limits actual bytes read, with
strict UTF-8 decoding. Exactly 1 MiB is accepted by the reader but still has to
pass all record and gate requirements. Empty, oversized, invalid UTF-8 and
nonregular evidence fails its gate with a read/validation diagnostic.
Evidence hashes remain SHA-256 of the exact original UTF-8 bytes, including CRLF
and non-ASCII characters; decoding does not normalize the data.

Unix opens are nonblocking before file-type validation, so FIFO attestations
are refused without waiting for a writer. Regular-file symlink targets remain
compatible. This is not containment, no-follow access, an atomic snapshot or a
physical I/O deadline, and non-Unix pipe latency is not certified. Staging audit
still records failures; these byte limits do not create measurements or
authenticate attestations. CLI regression fixtures write only failed summaries
in isolated temporary directories, never workspace staging acceptance evidence.

Staging evidence files must use unique `key=value` fields. Keys begin with a
lowercase ASCII letter and otherwise contain lowercase letters, digits or `_`.
Duplicate fields, malformed lines and control characters in values are rejected;
blank lines and column-zero `#` comments are allowed. CRLF and values containing
`=` are supported. This syntax validation is not proof that staging checks ran.
`captured_at` must be a valid Gregorian UTC timestamp in
`YYYY-MM-DDTHH:MM:SSZ` form (no leap seconds, fractions or offsets). Targets must
be parsed HTTPS URIs with a nonempty authority and valid nonzero explicit port;
credentials, fragments, backslashes and whitespace/control injection are refused.
These checks do not test TLS, endpoint availability or evidence freshness.
Payment sandbox evidence additionally requires `checkout_redirect_origin` to be
a parsed HTTPS origin, with no credentials, query, fragment or non-root path.
Missing or invalid values fail that gate with `invalid_payment_origin`, without
echoing the value. A root trailing slash, explicit valid port and IPv6 authority
remain supported. This validates the attested origin's shape, not that a real
redirect occurred or that the origin belongs to the intended provider.
All parseable HTTPS targets across the five records must also agree on one
staging origin: ASCII-case-folded host text and numeric port (default `443`).
Paths and queries may differ. Distinct origins make all five checks fail with
`inconsistent_staging_origins`; diagnostics do not echo target values. This
comparison uses the same captured records, without rereads or network access.
DNS aliases, trailing-dot names and alternate textual IP spellings are not
coalesced. Missing/invalid records still fail their existing checks; origin
agreement does not waive those checks or authenticate the deployment/evidence.
All five gates also compare `captured_at` with one host UTC clock snapshot taken
at evidence-validation start. Capture seconds at or before that snapshot are allowed; future
captures, malformed dates or an unavailable/unrepresentable host clock fail
with `invalid_capture_time`. No future-skew allowance or maximum-age policy is
introduced: old dates, including pre-Unix dates, are not rejected solely for
age. This is timestamp consistency, not clock attestation, proof of actual
measurement, evidence authentication or a staging certification.
For `load.evidence`, `requests_total` is a positive unsigned 64-bit decimal count
and `failures_total` is an unsigned decimal count equal to zero. Duration must be
finite and positive; p95 milliseconds must be finite and nonnegative. A passed
status alone cannot override invalid metrics. SLO/soak/resource proof remains a
separate staging requirement, not something these consistency checks establish.

## Outbound HTTP Response Framing

Ordinary outbound GET/POST calls used by peers and non-streaming model requests
now use the existing HTTP engine rather than treating everything after the first
blank line as a complete body. Fixed-length truncation, incomplete chunk framing,
invalid status/headers and invalid UTF-8 text fail closed; valid chunked bodies
are decoded before use. Non-2xx statuses remain available to existing callers and
retry policy. Redirects and environment proxies are disabled, preserving direct
destination behavior. Existing caller allowlists and host:port/path validation
remain required; no HTTPS capability is added to these plain-HTTP calls.

The response bounds are explicitly separate: 64-KiB engine header limit and
8-MiB decoded UTF-8 body limit (with a one-byte oversize probe). The former raw
reader counted head and transfer framing inside one combined 8-MiB wire bound;
that is not the new limit's meaning. This does not establish a wire-byte or total
RSS cap. The existing 15000-ms timeout is applied to the whole request/body read,
with an elapsed-time acceptance check; hard OS/DNS preemption is not established.
The shared runtime outbound agent now also rejects already exhausted SDK I/O
budgets before delegating reads/writes, avoiding ureq 3.4's zero-budget-to-one-second
socket fallback. This covers ordinary outbound calls and model streaming, with
existing header/body bounds, allowlists, retry/status policy, redirects and proxy
settings unchanged. Fully buffered late results still require the elapsed-time
acceptance guards. Checkout retains separate configuration but now uses the same
expired-I/O adapter while preserving platform certificate verification.

Parsed response headers also receive an explicit consistency check: content
lengths must be unsigned ASCII decimal values agreeing across all occurrences,
and simultaneous transfer-encoding/content-length is refused. The same check
protects checkout provider body reads. Ordinary outbound text calls now refuse
invalid UTF-8 instead of replacing it; streaming-model transport, authentication,
native providers and live staging acceptance are separate. Model streaming now
has the additional restrictions below.

## Model Stream Transport

Shared Ollama generation and embedding request builders serialize each string
with the JSON serializer. This preserves all control characters and Unicode in
model names and prompts without permitting string contents to become JSON fields.
Streaming and non-streaming generation share the repaired builder, including its
image string. Existing field order, stream boolean, omission of absent/empty
images and comma-prefix stripping for image data are retained. This does not
validate image/base64 contents. Non-streaming generation responses now use the
strict unique-key JSON parser in source, bytecode and worker execution: the whole
body must be an object with a top-level string `response` and no `error` field.
Nested lookalikes, duplicate keys (including nested/escaped-equivalent keys),
malformed/trailing JSON and invalid escapes are refused. Unicode escapes and
surrogate pairs decode correctly. Text job results also serialize decoded strings
as JSON. Embedding responses now use the same strict unique-key document parser
in source, bytecode and workers: a top-level numeric `embedding` array is required,
and any provider `error` field is refused. Nested/duplicate fields, malformed or
trailing JSON, non-numeric entries and non-finite/out-of-range JSON numbers fail.
Empty arrays remain accepted; dimensions, normalization and model suitability are
not validated. Returned arrays use compact serializer output, so whitespace and
numeric spellings may change. Embedding job model names are JSON-serialized too.
Non-streaming completion does not yet enforce a `done` marker. These checks do not
authenticate the provider or replace live-model acceptance.
The current-source debug host contains this change; the existing installed and
default release hosts are not promoted by these checks.

Ollama streaming requests use the same no-proxy/no-redirect HTTP engine and
response-framing consistency checks as ordinary outbound calls. Only status 200
is admitted before forwarding tokens. Previously unbounded upstream streaming is
now subject to the existing outbound policy constants: 15000-ms whole-call budget,
64-KiB response headers and 8-MiB decoded stream input; request bodies are bounded
at 8 MiB. These are fixed current-host policy limits, not new package settings.
Longer generations can now be refused; no long-generation staging acceptance is
implied. These are not wire-byte, total RSS or hard OS scheduling/preemption bounds.

The body is parsed as complete UTF-8 NDJSON records, independent of network/HTTP
chunk boundaries. JSON escapes and literal Unicode are preserved. Blank lines and
metadata-only objects are allowed; the final valid JSON record need not end in a
newline. Duplicate keys, malformed/non-object records, non-string `response`,
provider `error` fields and read/write failures return errors. Following Ollama's
[generation response contract](https://docs.ollama.com/api/generate), success now
requires one boolean `done: true` record before transport completion. Intermediate
records may omit `done` or use `false`; a present non-boolean value is refused
before forwarding that record's token. After completion only blank lines are
allowed: repeated terminal markers, metadata or other records fail closed. The
upstream HTTP body must still finish correctly after the marker; the client does
not return early on `done`. No token retry is performed.

Output already sent cannot be retracted. Downstream model responses now use
HTTP/1.1 chunked transfer encoding, with an explicit terminal chunk only after
successful upstream framing/record completion. Upstream/provider/parser/timeout
failures omit that terminator; HTTP clients that consume/validate the complete
body can distinguish incomplete transfer from success, including after partial
tokens. HTTP 200 headers may already be sent: checking status alone is insufficient.
Cookies, security headers, content type and decoded plain-text tokens are retained;
raw-socket consumers must decode chunked transfer framing. Job-event stream
framing is unchanged. Provider-declared completion is validated, not independently
trusted or authenticated. No structured application error record, generation
quality guarantee or delivery acknowledgment is added. Slow downstream writes
remain subject to the configured
socket write timeout, not hard cancellation at the upstream budget.
Downstream write/finish errors propagate, but terminal bytes already delivered
cannot be withdrawn if a subsequent flush fails. This is not a delivery
acknowledgment or exactly-once guarantee.
Native streaming providers, authenticated live models and deployment/SLO gates
remain unproven.

## Host HTTP Request Completion

The shared interpreted/bytecode HTTP reader requires the complete header terminator
and declared body before dispatch. EOF before either boundary returns a controlled
400 response without running a handler. Header bytes, including the CRLF terminator,
are independently limited to 64 KiB; `server.max_request_bytes` limits body bytes,
not the combined head/body. Oversized bodies return 413 and oversized heads 400.
Frame-length arithmetic is checked, and interrupted reads are retried.

Only the declared body is exposed to a route. Coalesced trailing bytes are not
included in that body; the existing one-response/connection-close behavior remains,
with no keep-alive or pipelining support added. Lossy body text decoding remains
unchanged; this is not a binary-body API or complete HTTP deployment acceptance.
`server.read_timeout_ms` (default 15000) is enforced across receiving/parsing one
complete request, not restarted after each successful socket read. Both source
and bytecode servers shrink socket read timeouts to the remaining budget and
refuse completion at/after the elapsed deadline. Trickle delivery cannot keep
renewing the read budget. Timeout errors retain the controlled 400 response path.
This does not bound handler execution, response streaming or OS scheduling, and
does not establish staging concurrency/SLO acceptance. Write timeout values are
unchanged. Existing positive read-timeout configuration remains the adjustment
point for legitimately slow uploads.
Framing and route metadata now share header-line validation: field names cannot
have surrounding whitespace, field values permit printable ASCII and horizontal
tabs only, and stray CR/LF/folded or malformed lines are rejected. Only spaces and
tabs are trimmed from values. Content lengths must be nonempty ASCII decimal
digits within the platform integer range; signs and Unicode whitespace are refused.
Mixed-case names, leading zeroes and identical numeric duplicate lengths retain
their existing behavior; transfer encoding remains unsupported. This is the
project's restricted header policy, not a claim of full HTTP feature support.

## Job JSON And Event Results

Interpreted and bytecode `Job.json`, job HTTP status/list responses and NDJSON
events serialize job string fields with JSON-aware escaping, including every C0
control character and Unicode. Field order, the eight-field status shape and the
empty string used for missing results remain unchanged. Event records remain one
physical line; this is NDJSON, not an SSE protocol change.

Event image-result compaction requires a complete JSON value with unique object
keys and a top-level string `url`. String `path`/`mime` are retained, otherwise
they default to empty strings. Nested lookalikes, duplicate keys and malformed
documents are not interpreted as image metadata: their original result text is
preserved inside the escaped event result string. Compaction is a presentation
operation, not URL authorization, a new response size bound or image validation.
Other runtime JSON producers/parsers and native providers are unchanged.

## Runtime Audit Records

`Audit.record` appends a JSON object with `at`, `actor`, `action` and `target`
to `build/runtime/audit/events.ndjson`, terminated by an actual newline. Structured
JSON serialization escapes quotes, backslashes and all JSON control characters.
Fields retain their existing nonempty, at-most-256-byte, no-CR/LF policy; invalid
fields are refused before appending. Filesystem failures are returned as errors.

On Unix bootstrap hosts the final audit root is opened as a no-follow directory,
and the log is opened relative to that descriptor with append/create,
no-follow, nonblocking and close-on-exec flags. Only regular-file descriptors
can receive event bytes. Root/leaf symlinks (including dangling leaves), FIFOs,
directories and sockets are refused. Fresh files request mode 0600 subject to
umask; existing file permissions are preserved. Root ancestors and directory
writers remain trusted, and existing path-based directory creation is unchanged.
Hardlinks, mount/ownership provenance and continuous ancestry are not attested.
Non-Unix hosts retain ordinary path opening plus the regular-file check and do
not gain Unix link/FIFO protection. This does not add a filesystem deadline.

Earlier host versions wrote a literal backslash-`n` instead of a record terminator
and did not escape all control characters. This fix applies to new records only;
it does not rewrite or certify existing audit files. It does not establish fsync
durability, concurrent-writer atomicity, tamper resistance or live staging evidence.

## Installed Package Integrity

Recorded launcher/command/compiler/ABI hashes must be canonical lowercase SHA-256
and match readable files. Unavailable sentinels, absent paths and directories
cannot count as matching integrity evidence. This does not prove executability,
authentication, confinement or an atomic snapshot.
Artifact file hashing uses fixed 64-KiB streaming reads and refuses partial hashes
on I/O failure. SHA-256 receipt values and package source-digest format are
unchanged. This bounds hashing scratch space, not total process memory or read time.
Installed launcher bytes must match the current launcher generator as well as
their recorded hash. Manifest path references must match the generated package
install layout, including the launcher's actual relative command/bundle positions;
detached artifact references are refused. Relocation requires a matching generated
installation, not edits that merely update receipt hashes.

Load-result acceptance additionally checks total elapsed time against the configured
whole-request deadline; a late library completion cannot become a successful row.
I/O timeout settings remain unchanged, and hard scheduling preemption is not implied.
The CLI load client now rejects an already exhausted SDK transport budget before
delegating read/write I/O. In the locked ureq 3.4 source, a zero remaining timeout
otherwise becomes a one-second socket timeout; repeated small body chunks could
therefore extend waiting after expiry even though final acceptance refused them.
The shared adapter retains the default connector/resolver and forwards positive
and unbounded timeouts unchanged. Existing 5-second/8-MiB load policy, redirects,
proxy settings, HTTP decoding and final elapsed-time checks are unchanged. This
uses ureq's unversioned transport interface and needs revalidation on SDK updates.
It does not add hard OS/DNS/connection/TLS cancellation. Runtime ordinary outbound
and model-stream agents now share it; checkout's separately configured agent also
uses it with certificate verification and redirect/status policy unchanged.

Host ABI metadata must use unique fields as well. Its dotted capability/owner/
contract keys remain supported, but duplicates, malformed lines and control
characters reject validation/report generation. This checks declarations, not
actual capability execution or Rust-removal completion.
Root and bundled host ABI parser inputs must resolve to regular UTF-8 files of
at most 1 MiB. The shared evidence reader checks the opened-file size and caps
actual reads independently; Unix FIFO opens are nonblocking before type refusal.
Exactly 1 MiB still requires all syntax and ABI contract checks. Oversize,
invalid UTF-8 and nonregular inputs fail without rewriting the manifest.
Regular-file symlink targets remain supported. This bounds ABI parser intake,
not raw package-fingerprint/bundle-copy reads, other source inputs, harness-file
authentication or audit-wide resources. It is not containment, a stable snapshot,
a physical-I/O deadline or non-Unix pipe-latency certification.
Version-one ABI metadata also requires capability names from its existing
twelve-capability inventory. Unknown capabilities are rejected, not passed to
report rendering with missing companion fields. Reports validate and render one
captured metadata snapshot; harness-file authentication/atomicity is not implied.
Referenced contract harnesses must also pass the existing bounded harness reader
and parser and declare at least one check. Each read is limited to 8 MiB of UTF-8
from an opened regular file; Unix FIFO opens are nonblocking and regular-file
symlink targets remain supported. Empty/comment/context-only and malformed
contracts fail ABI admission, even if the path exists. Validation executes no
checks and does not open their referenced programs; successful admission proves
syntax and nonempty checks, not successful execution, assertion coverage,
physical containment, authenticity or total audit resource bounds. Context-only
serving harnesses retain their existing behavior.
Required ABI contract/owner/platform text cannot be whitespace-only. Removal
phases are positive unsigned 32-bit decimal integers; values are not restricted
to the five phases currently declared. These checks validate meaningful metadata,
not actual platform support, ownership behavior or completed migration work.

Release, installed-host and runtime-boundary evidence files use the same unique
key-value syntax as staging evidence. Duplicate fields and malformed records
fail closed during auditing; later status/digest/path values cannot override
earlier claims. Legacy report and host-ABI metadata parsing is unchanged.

Installed package acceptance additionally requires the bundled manifest, sources,
harnesses, assets, ABI/runtime support and linked typing inputs to have the same
package digest as the workspace. Every declared source's bundled bytecode must
also match its workspace artifact exactly. `release-audit` reports this as
`package_contents`; missing or unreadable input fails closed. This checks content
consistency, not compiler correctness, authentication or an atomic snapshot.

## Symbol Index Integrity

Symbol indexes and editor release metadata require unique JSON object keys at
every nesting level, including equivalent escaped key spellings. Duplicate claims
are rejected rather than resolved by last-value-wins. Normal JSON formatting and
object-key order remain irrelevant; existing parser nesting limits are retained.

Release acceptance parses the complete symbol-index JSON and compares it with
symbols generated from current package sources, including version, counts,
details, types and locations. Missing/unparseable sources and malformed/stale
indexes fail closed; JSON formatting alone does not matter. This is symbol
consistency, not source-body fingerprinting or artifact authentication.

## Recovery Evidence Chronology

For recovery staging evidence, `restarted_at` and `captured_at` must be valid
canonical UTC timestamps (`YYYY-MM-DDTHH:MM:SSZ`) and restart must be no later
than capture. The existing capture check independently refuses future capture
times or an unavailable audit clock. Chronology refusal adds the static marker
`invalid_recovery_timeline` without echoing values. Input evidence is not rewritten.
This does not verify a real restart, reservation release or cancellation, and
introduces neither evidence authentication nor a maximum age. Gate/schema
inventories remain unchanged.

## Serving Budget Audit Policy

Security audit checks effective package/profile/serving-harness overrides for
`runtime.max_instruction_steps` and `runtime.max_call_depth`. Explicit values
must be positive integers no greater than 50,000,000 steps and 16 call frames,
respectively. These conservative ordinary-serving ceilings match VM defaults;
they are not the separately provisioned compiler worker's limits. Missing
overrides pass while retaining existing per-runtime defaults (including the
source interpreter's different default call depth). Invalid, zero, overflowed
or oversized overrides fail without echoing unparsed values. A harness override
is audited after package/profile resolution, like the other serving limits.

This adds two security check IDs; consumers must not assume the previous check
count. It changes audit admission only: no setting is rewritten or runtime limit
raised/clamped. Direct execution still uses its existing policy. Passing does
not certify stack/memory safety, native/scalar parity or genuine resource/load
acceptance. Security evidence must match the complete current check inventory.

## Compiler Artifact Freshness

Current-host `release-audit` includes explicit `compiler_self_reproduction`
and `compiler_package_artifacts` gates. Compiler bytes must reproduce the current compiler source exactly;
missing/stale artifacts and resource/compiler failures block audit acceptance
even when recorded file hashes match. It does not rebuild or raise limits.
After that passes, the same verified compiler snapshot must reproduce every
package bytecode artifact exactly, including exact manifest-plan coverage and
entry-role checks and parse-only VM structure admission. Executable output must
have both the entry marker and a parsed `main` function; non-main libraries retain
their entry exemption but must parse successfully. Module metadata, function
signatures and function/class terminators use the existing VM parser. This uses the same read-only verifier as
`verify-compiler-artifact`; self-reproduction alone cannot satisfy the package
gate. A failed self-check refuses/skips package verification. Empty results,
planning/compile/read errors and byte mismatches refuse. No output artifact is
regenerated or installed. The JSON report retains format version 1 with this
additional check ID; consumers must not assume the previous check count.
Release audit now incurs package-verification compilation cost, not merely
self-check cost. Structure admission does not execute instructions, validate all
opcodes/control flow or apply deployment capability policy. The runtime parser's
existing permissive legacy/top-level behavior is unchanged. This does not authenticate artifacts or certify native,
platform, provider, performance or staging acceptance.

The current command source requires exact compiler self-reproduction before
`bytecode <source>` and `serve --compiled` (direct script or package main).
The persisted compiler must compile the current compiler source to identical
bytes. Missing/stale artifacts, compiler errors or resource failures stop the
command; there is no automatic rebuild, interpreter fallback or limit increase.
Guarded compilation uses the same artifact snapshot that passed verification,
rather than reopening the file afterward. This is not artifact authentication
or an atomic snapshot of source files.
`bench` has the same preflight and pins its verified compiler bytes for every
source in the run; replacing the on-disk artifact cannot change a later row's
compiler. Preflight failure neither creates a benchmark directory nor overwrites
an existing report. Input sources are not frozen by this guarantee.
Both `release-audit` and `verify-compiler-artifact` check package bytecode artifacts.
It now requires the compiler's package plan to match the validated manifest's
complete source list in order, before comparing any package artifacts. Self-check,
package planning and every comparison use one verified compiler snapshot.
An empty, incomplete, reordered, duplicated or extra-source plan is not success.
Neither the manifest nor source/expected artifact files are atomically frozen.
Explicit raw compiler diagnostics and bytecode
execution retain their existing behavior.

Building a new command host alone does not refresh the compiler bytecode.
The repository launcher prefers an existing release executable, so use the
verified host deliberately. The approved current optimized host passes exact
two-generation in-memory compiler reproduction under the existing instruction
and time limits; debug-host seeding still reaches its 30-second deadline.
Immutable VM instruction/label sharing does not change frame ownership or budgets.

The separately approved local artifact build refreshed 56 sources, including
the now exactly self-reproducing persisted compiler. It then failed compiling
`oox-native.oox` at the 50-million-instruction ceiling. The tree is partially
rebuilt, not a successful complete package build. `verify-compiler-artifact`
still fails its combined-entry package check, although the compiler-only audit
gate and guarded hello compilation/execution pass. The installed host/bundle
are unchanged. Do not substitute compiler-only freshness for full package,
installed-only, native, benchmark/load or production acceptance.

Two opt-in local checks distinguish these issues without publishing artifacts;
use `--release` with the second to reproduce optimized-host deadline acceptance:

```sh
cargo test --offline --locked --manifest-path bootstrap/engine/Cargo.toml \
  --lib bytecode_function_metadata_cost_profile -- --ignored --nocapture
cargo test --offline --locked --manifest-path bootstrap/engine/Cargo.toml \
  --lib compiler_current_source_self_reproduces_with_production_budgets \
  -- --ignored --nocapture
```

The first is a call-overhead diagnostic, not a compiler or native speed claim.
The second runs an isolated repository-working-directory child, preserving portable
compiler paths and requiring default 50-million-instruction/30-second limits for
both in-memory emission stages. Its first seed uses Rust-emitted VM bytecode;
the second uses the language-emitted candidate if seeding succeeds. This is distinct from the
CLI's source-interpreter bootstrap path. A timeout or unequal output is failure; it does
not rewrite the persisted compiler or alter release deadlines. Its source snapshot
check is not a hostile-writer guarantee.

For compiler instruction-cost diagnosis without artifact publication:

```sh
cargo test --offline --locked --manifest-path bootstrap/engine/Cargo.toml \
  --lib compiler_combined_execution_cost_profile -- --ignored --nocapture
cargo test --offline --locked --manifest-path bootstrap/engine/Cargo.toml \
  --lib compiler_declaration_prefilters_preserve_whole_seed_output \
  -- --ignored --nocapture
```

The first reports exclusive seed instruction costs even when seeding fails,
before attempting the combined root. The second compares complete bytecode from
historical/current declaration dispatch against the same test-owned input.
Both expand diagnostic execution time; neither substitutes for production
deadline checks, current-source exact self-reproduction or native acceptance.

## Experimental Native Import Admission

`oox-package-imports.oox` is a reporting component, not the default package CLI.
It accepts the same explicit source grants as native source admission and config
keys `package.operation` (`plan` or `admit`) and `package.input` (manifest grant).
Admission normalizes relative imports within the logical root, requires declared
membership independently for the package and each linked set, rejects cycles and
returns ordered dependencies. Comments and string data are not imports. Invalid
lexical characters, import syntax and delimiter pairs reject; this is not full
source syntax or semantic validation. Logical normalization does not prove
filesystem canonical identity or alter the compiler's own import resolver.

Reports use `native-package-import-admission`, format version 1. Successful
`inventory` fields are `kind`, `formatVersion`, `sourceInventorySha256`, `imports`,
`scopeRoots` and `scopeOrder`; maps use newline-separated logical paths. The
`inventorySha256` hashes canonical JSON with UTF-8 ordered keys. Rejections have
only `kind`, `formatVersion`, `valid` and `error`. Bounds are 4,096 unique edges,
64 dependency levels and 16,384 visits, in addition to source-admission limits.

Run `node scripts/native-package-imports-smoke.mjs <trusted-native-image>` for
focused optimized/sanitized cases plus the real repository gate. The latter
now passes on macOS and offline Linux ARM64 within the unchanged instruction budget. `--fixtures-only`
runs conformance alone and explicitly reports that repository imports are unverified.
Native bytecode emission and lowering use separate stage budgets, matching the
launcher's build pipeline; combined `compile` remains a failing budget gate.

`--diagnose-repository` additionally bisects repository source prefixes to locate
instruction-budget exhaustion. It uses the normal optimized/sanitized executable
and limits, and only tolerates the expected omitted-dependency scope refusal
after prefix scanning. It records the last prefix scanned within budget, first
budget-failing prefix and whether the boundary source alone fits. This probe is
not package admission and reports `repositoryImportsValidated: false`. It deliberately
fails when the old budget failure no longer reproduces; use the default smoke
for acceptance in that case.

The compiler's `lexImports` projection uses the same cursor lexer, comment and
escape rules and error tokens as normal lexing. It retains delimiters and import
tokens, raw path strings, and the immediate next token needed to reject malformed
imports. It omits unrelated payloads/punctuation and caps candidate identifiers
at seven characters; longer names cannot be confused with `import`. Normal `lex`
resets projection state, and the projection resets its state on return. Registered
`compiler-import-lexer` checks compare the projection with a normal-lexer oracle
and verify reuse on host/bootstrap VM and native optimized/sanitized binaries.

## Commands

### Experimental Native Entry Graphs

`oox-package-entries.oox` supplies a separate explicit-grant `plan`/`admit`
component using the same `package.input`/`package.operation` contract. After full
source/import admission it resolves one dependency-first graph per declared
application/example root, within package source membership. Library/compiler
roles and linked-only members are not roots. Each graph includes only reachable
imports and its root, with repeated imports/diamonds deduplicated. All package
imports must still be valid, including those in unreachable libraries.

A successful `native-package-entry-admission` version-1 report has `valid`,
`error`, `inventory`, `inventorySha256` and `entryGraphsResolved` (true only when
at least one entry exists). `entryCompilerChecksExecuted`, `entryTypecheckExecuted`,
`packageTypecheckExecuted` and `defaultRustHostRemoved` remain false. The inventory
binds `importInventorySha256`, normalized `imports`, `entryCount` and an `entries`
map keyed by logical root path. Each record has `role`, `order` and `sourceCount`.
Its digest uses canonical UTF-8 key-ordered JSON. Failed reports expose only
kind/version/valid/error. Consumers must check `valid` and must not infer semantic
validation, executable entry selection or authenticated provenance from graph
resolution. The separate entry checker below performs imported `main` filtering.

Run `node scripts/native-package-entries-smoke.mjs <trusted-native-image>` for
optimized/sanitized isolation, roles, diamonds, rejection/recovery, hash/order
checks and the complete repository's entry closures. The stages share a single
successfully admitted declaration; rejection clears cached state. Key hashing
memoizes at most 256 keys and preserves uncached/collision behavior. Existing
source/import/traversal/runtime limits are unchanged.

### Experimental Native Entry Compiler Checks

`oox-package-entry-check.oox` checks one explicit entry closure per invocation.
First run the graph admission component, require `valid`, verify its inventory
digest, and select that root's dependency-first `order`. Grant that exact text as
`package.order`, set config `package.entry` to the root, and grant the same source
snapshots by logical path. The checker requires a nonempty root at the end of
the order, rejects duplicate members and missing grants, and uses a fresh compiler.
It strips top-level `main` functions only from imported members, retaining root
`main` and class methods named `main`. Other imported declarations still undergo
the existing linked compiler's syntax, duplicate/type/call, lexical-local and
definite-assignment checks. A root without a top-level `main` rejects. These are
supported compiler checks, not full source typechecker or entry-signature parity.

A successful `native-package-entry-check` version-1 report includes a canonical
`inventorySha256` and inventory with `entry`, exact `order`, `sourceCount`,
`sourceBytes`, pre-filter `tokenBytes`, and per-logical-path `sourceSha256` values
over the actual UTF-8 snapshots read. Compare these hashes to the admitted
snapshots before accepting the pipeline. Failures contain only kind/version/valid/error;
native grant/path/resource failures can instead terminate the process, so callers
must also require successful exit and complete JSON output. Optional `package.again`
exercises a second order on the same checker, using the same root and grants.

`entryCompilerChecksExecuted` is true on success. `entryGraphAdmissionVerified`
is always false: this stage consumes supplied order rather than revalidating
manifest membership/import edges, and raw unchecked order is not package acceptance.
`entryTypecheckExecuted`, `packageTypecheckExecuted`, and `defaultRustHostRemoved`
remain false. A caller must require graph admission and matched source hashes;
source hashing alone is not authenticated provenance. Unreachable libraries are
not semantically checked by this stage. The default package dispatcher is unchanged.

Splitting the stages avoids the compiler instruction-budget exhaustion encountered
when embedding both operations in the graph component. No runtime cap was raised.
The checker bounds source count at 256 and source/token bytes independently at
4 MiB; the existing grant, token-buffer, arena and instruction limits also apply.
The entry smoke above builds both stages with the current standalone compiler,
tests their optimized/sanitized pipeline and checks selected real repository roots.
All repository graphs resolving does not mean all repository entries typecheck.

### Entry Evidence Binding

`scripts/native-package-entry-results.mjs` exports `verifyEntryResults` for
already-collected successful native process reports. The graph component also
accepts `package.operation` values `sources` and `imports`, exposing its existing
source/import admission stages independently without changing graph admission.
Collect those reports, graph admission and compiler checks from successful exits
with complete bounded JSON output and the same captured manifest/source bytes.
The verifier accepts `manifestBytes` (Buffer), `snapshots` (Map of logical paths
to Buffers), `plan`, `sourceAdmission`, `importAdmission`, `graphAdmission`, and
`entryChecks`. The supplied plan must come from the trusted native declaration
stage for that manifest; this verifier does not independently parse declarations
or re-lex import edges and cannot authenticate report producers.

It verifies canonical inventories, manifest/source bytes and membership, source
sizes/counts, source-to-import and import-to-graph digest links, identical import
edges, per-entry role/closure/postorder, and exact checker root/order/count/hash
binding. Unknown or duplicate checks, changed snapshots, mismatched inventories,
cycles, linked-only entry imports and overclaimed flags reject.
Entry checker reports and their inventories also require the exact version-1
field sets emitted by `oox-package-entry-check.oox`. Unknown fields reject even
if the inventory is correctly resealed or an extra readiness flag is false.
Unsupported production/authentication claims cannot be silently ignored in
admitted checker evidence; schema extensions require explicit verifier support.
This strictness does not authenticate the producer or replace byte/snapshot
binding. Traversal keeps
the 64-depth/16,384-visit bounds, and source/count budgets remain unchanged.
Canonical serialization preserves UTF-8 ordering even for integer-like JSON keys;
ordinary JavaScript object insertion order is not sufficient for that case.

Complete coverage of the supplied plan is required by default. Explicit
`requireComplete: false` supports diagnostics only: the result lists
`inventory.pendingEntries`, counts checked roots and keeps aggregate
`entryCompilerChecksExecuted` false while any root is missing. Empty packages
also do not count as compiler execution. Successful evidence reports bind all
parent digests and individual checker digests in a new canonical inventory, report
`verificationRuntime: "node"`, and never claim authenticated provenance, full
typechecking, default Rust removal or production acceptance. Native stage reports
are not mutated. This is an evidence-consistency boundary, not a native package
dispatcher or signature/physical-file identity check.

### Repository Entry Sweep

Run `node scripts/native-package-entries-smoke.mjs <trusted-native-image>
--repository-sweep` to attempt every declared repository application/example
closure after successful native source/import/graph admission. The additional
sweep runs only the optimized checker. The existing sanitizer fixture and
three-repository-root checks still run; this is not all-entry sanitizer coverage.
Each sweep process has a 20-second wall-clock deadline and two-MiB output ceiling,
on top of the unchanged native instruction/grant/token/arena limits.

`repositorySweep.inventory.attempts` records each root as `accepted`,
`compiler-rejected`, `process-failed`, `timeout`, `invalid-output`, or
`evidence-rejected`. Exit failure, signal, timeout, stderr, malformed/non-UTF-8
output, duplicate JSON reports and incorrect report kinds/flags cannot count as
accepted. Compiler rejection requires the exact structured rejection contract;
a process failure is not classified as a source-language rejection. Accepted
reports must also pass the source/import/graph/check evidence verifier.
Failure diagnostics are bounded to 2,048 characters. Records use safe own keys.

The sweep's canonical inventory binds the entry graph and accepted evidence
digests, attempted count, per-root outcomes, grouped counts and pending roots.
Attempted coverage is not accepted coverage. Aggregate compiler coverage is true
only when every root passes; full typechecking, default Rust removal and production
acceptance remain false regardless. A completed diagnostic sweep can exit zero
with rejected entries: consumers must inspect the sweep counts and pending list.
Timing/resource outcomes are specific to the tested platform and contention,
not evidence that the corresponding source is invalid or unsupported everywhere.

The supported compiler's builtin-type catalog now recognizes `SourceCursor`,
`TokenBuffer`, `Function` and `Response`, matching those existing entries in the
host catalog (`collect_known_types` in `bootstrap/engine/src/runtime.rs`). This
applies to function parameters/returns and borrowed method arguments without
requiring fake source declarations. Exact name matching, unknown-type diagnostics
and argument-type checks remain active. The catalog change is not complete builtin
API, ownership, method inference or source typechecker parity.
The catalog also recognizes `TokenCursor` and `Request`, with the same typed
parameter/return/borrow and mismatch/lookalike policies. Object is now also
recognized with directional compatibility in supported argument, return and
field checks: expected Object accepts any inferred actual type, but actual Object
does not satisfy narrower expected types. Missing-return and undeclared-type
checks remain active. Declared Object-valued call results are tested in negative
String contexts; inference from arbitrary parameter expressions remains a known
gap. This does not imply complete source assignability or ownership parity.

Entry token merging uses 16,384-row chunk buffers to preserve complete lexical
order beyond the per-buffer 65,536-row native limit. Chunks use exactly one
newline separator, with no empty tail or trailing newline at exact boundaries.
Source/token byte, grant, instruction and arena ceilings still apply; imported
main filtering and compiler validation are not bypassed. This removes the
aggregate buffer bottleneck, not every later large-closure limit.

The ordinary token-filtering loop now uses direct cursor exhaustion in
`appendTokens:to:`, avoiding a negating message per row. Its existing import
keyword handling still consumes the next two rows even if truncated; empty token
rows are preserved rather than silently filtered. Nine differential fixtures,
repeated appends and a 4,096-row cost bound cover this behavior. That synthetic
loop uses 163,850 rather than 180,238 host VM instructions; this is not an
overall native compiler cost estimate. Current macOS/offline Linux ARM64
optimized/sanitized cases pass, with identical per-entry attempts to the previous
sweep: 86/119 accepted, one rejection, 32 instruction-budget failures. No source
or execution budget, report contract, acceptance flag or default dispatch changed.
Evidence: `/private/tmp/oxide-entry-merge-entries-{mac,linux}.{json,err}`,
`oxide-entry-merge-linked-{mac,linux}.{log,err}` and `oxide-entry-merge-unit.log`.

The final local-read pass uses prefix filters only to avoid parsing irrelevant
instructions; candidate loads/sends still undergo exact operation and name
checks. Shared declaration registration marks only parameters initialized,
not stores. Full definite-initialization flow validation remains mandatory.
Twenty-three differential cases preserve prefixes, whitespace, errors, scope
and branch initialization; a large irrelevant-operation frame uses 16.6% fewer
host instructions. Full HTTP-form host admission uses 48,653,915 profiled
instructions (2.13% fewer), while actual native admission still exhausts its
unchanged 80-million ceiling in the later local-flow word parser. Both native
platforms pass optimized/sanitized samples and retain identical optimized
sweep outcomes: 86/119 accepted, 33 pending. Budgets, report contracts and
default dispatch are unchanged. Evidence:
`/private/tmp/oxide-local-read-filter-{unit,profile,diagnostic-mac,linked-mac,entries-mac,linked-linux,entries-linux}.{log,err}`.

Local-flow setup also skips second-word parsing for operations outside the
`l`/`j`/`s` candidate initials; exact label, jump and local operation checks
remain authoritative. The internal flow operand map stores empty strings for
irrelevant operations, without rewriting bytecode or changing emitted reports.
Twenty-six differential/boundary cases preserve diagnostics and flow state and
verify this intentional metadata change. Synthetic setup/flow validation uses
16.9% fewer host instructions; full HTTP-form admission saves another 275,449,
reaching 48,378,466 host instructions. Actual native admission still exceeds the
unchanged 80-million ceiling. Both native platforms retain identical optimized
entry outcomes (86/119 accepted, 33 pending), with optimized/sanitized samples
and exact self-bytecode checks passing. Read-only release audit still fails eight
gates; default Rust dispatch remains. Evidence:
`/private/tmp/oxide-flow-operands-{unit,profile,diagnostic-mac,linked-mac,entries-mac,linked-linux,entries-linux}.{log,err}`.

The native entry smoke also accepts `--diagnose-entry <declared-entry-root>`.
It compares the ordinary checker against a diagnostic variant of the same native
C, requires matching exit status/stdout/fatal diagnostics and records source,
artifact and C digests plus named fatal frames. Successful controls produce no
fatal profile. Instrumented results are always diagnostic-only and never native
acceptance; ordinary reports omit the optional `nativeFrameProfile` field.
Budgets, deadlines, source grants and buffers are unchanged.

Within a fixed-order flow check, first offers still canonicalize against the
frame name order. Revisited states already satisfy that invariant, so one direct
intersection with the incoming state replaces the redundant two-intersection
path. A 2,909-snapshot differential matrix preserves states, queue ordering,
seen/error/update behavior, duplicate/blank/CRLF names and the existing update
limit. Synthetic revisits use about 50% fewer host instructions; complete
HTTP-form host admission saves 171,152 instructions. Actual native admission
still exceeds its unchanged ceiling. Both native platform suites and exact
self-bytecode checks pass, with identical optimized sweep attempts (86/119
accepted, 33 pending). Resource/report contracts and default Rust dispatch are
unchanged. Evidence:
`/private/tmp/oxide-flow-revisit-meet-{unit,flow-units,metadata-unit,profile,diagnostic-mac,linked-mac,entries-mac,linked-linux,entries-linux}.{log,err}`.

Membership regression coverage compares the retained local-flow helper with a
prefix/interior decomposition over 4,848 cases, including LF/CR/NUL/Unicode,
blank/multiline names, false prefixes and unterminated rows. The candidate was
not retained: it increased complete host admission work by 1.71% without passing
an additional native entry gate. Its paired metadata-return trim was also
reverted. Fresh verification reproduces the preceding checker artifact exactly;
385 package checks and 665 tooling tests pass. Native coverage and release
blockers remain unchanged (86/119 accepted, 33 pending, eight audit failures).
Evidence:
`/private/tmp/oxide-flow-membership-prefix-retained-{unit,diagnostic-mac,package,tooling,typecheck,format,release-audit}.{log,err}`.
The candidate prefix/interior helper exists only in test-generated compiler
source; ordinary membership, metadata, resource and report contracts are unchanged.

Field scanning now tests selected-class/field-token conditions before formatting
depth when the numeric comparison cannot change the outcome, and reuses its
existing class declaration string. Exact brace arithmetic and depth checks remain
authoritative. Twenty-four differential cases preserve scope, malformed/nested
input, newline variants, repeated/changed sources and diagnostics. Synthetic
prefix/selected-body work drops 4.5%/2.9% in the host VM; the matched exhausted
macOS native field-helper count drops 0.60%. This is not new native acceptance.
Both native platform suites, exact self-bytecode reproduction and the interrupted
package run's completed rerun pass; optimized sweep attempts remain identical
(86/119 accepted, 33 pending). Resource/report contracts and Rust dispatch are
unchanged. Evidence:
`/private/tmp/oxide-field-control-order-{unit,profile,diagnostic-mac,linked-mac,entries-mac,linked-linux,entries-linux,package}.{log,err}`.

Field lookup short-circuits alternative newline-presence probes only after the
original exact canonical LF class/name row sequence matches. Mixed/CRLF fallback
and depth-aware class/field selection are unchanged. Thirty differential cases
and the existing field regressions pass; an unreachable scanner fallback return
was removed so the refactor fits the native linked emission ceiling. Canonical
lookup uses 10.8% fewer host instructions. The matched macOS exhausted-run field
helper count falls from 15,507,024 to 11,520,030 charged native ticks (25.7%);
this is not a full-entry cost or acceptance claim. Both native platform suites
and exact self-bytecode reproduction pass with identical optimized sweep attempts:
86/119 accepted, 33 pending. Resource ceilings, report contracts and Rust dispatch
are unchanged. Evidence:
`/private/tmp/oxide-field-canonical-{unit,profile,diagnostic-mac,entries-mac,linked-linux,entries-linux}.{log,err}`
and `/private/tmp/oxide-field-canonical-trim-linked-mac.{log,err}`.

The frame diagnostic now adds per-function charged-tick accounting and an
unowned bucket. Anonymous provider work is charged to its nearest generated
caller; this is exclusive native work, not inclusive timing or host instructions.
The decoder requires exact reconciliation with the runtime step count and rejects
invalid/duplicate/missing records. Named-frame lookup and fatal traversal are
bounded to 256 physical frames. Both native platforms reconcile HTTP-form failure
at 80,000,001/80,000,000 ticks; field lookup accounts for 15,507,024 ticks within
that partial run. An accepted hello control remains silent with identical output.
Seven focused tests cover decoded accounting and optimized/sanitized compiled
nested-call/provider controls. No resource, ordinary report or acceptance contract
changes. Evidence:
`/private/tmp/oxide-native-ticks-{unit,unit-linux,diagnostic-mac,diagnostic-linux,control-mac}.{log,err}`.

HTTP-form failure is now corroborated on macOS/offline Linux at 80,000,001
native ticks under the existing 80-million compiler-contract ceiling, inside
`packagePlanWord:` through final local-name validation. This is an exhaustion
location, not accumulated cost attribution, and differs from host-VM accounting.
Five focused tests and a hello control pass. The default macOS optimized sweep
retains 86/119 accepted with 33 pending. Evidence:
`/private/tmp/oxide-native-entry-frames-final-{mac,linux,hello,sweep,unit}.{log,err}`.

Final flow intersections now check cursor exhaustion directly while retaining
the original ordering, duplicates, empty-name behavior and newline format.
Twelve differential fixtures and empty/populated 4,096-row work bounds pass.
Two unreachable fallback returns after unconditional word-scanner loops were
removed to retain native linked budget compliance; word/cursor tests still pass.
HTTP-form host admission now completes within the existing 50-million limit
at 49,712,534 profiled instructions plus three constructor instructions.
This is a host diagnostic result, not native acceptance: the native HTTP-form
attempt still exhausts its budget, and cross-platform optimized sweeps retain
86/119 accepted with 33 pending. Both optimized/sanitized native sample suites
pass. No intersection shortcut/cache, report contract, execution cap or default
dispatch changed. Evidence: `/private/tmp/oxide-flow-meet-final-{unit,words,profile,entries-mac,linked-linux,entries-linux}.{log,err}`
and `oxide-flow-meet-trim-linked-mac.{log,err}`.

Admission word scanning now checks exhaustion directly instead of invoking a
negating helper per character. Plan words still stop at leading whitespace;
local-flow words still skip it, and both leave their ending delimiter unconsumed.
Differential cursor tests pass for nine fixtures and repeated/advanced reads.
Two 4,096-character scans save about 18.2% host instructions. Full HTTP-form
host admission drops from 52,121,019 to 50,153,796 profiled instructions (3.77%),
but still exceeds the unchanged production limit. Both optimized/sanitized native
sample suites pass on macOS/offline Linux; full optimized entry attempts remain
unchanged at 86/119 accepted and 33 pending. Empty-intersection guards were
discarded after native linked budget regressions. No cache, validation bypass,
report contract or execution limit changes. Evidence:
`/private/tmp/oxide-admission-words-final-{unit,profile,linked-mac,entries-mac,linked-linux,entries-linux}.{log,err}`.

An ignored host-VM entry admission profiler is available through
`OOX_ENTRY_PROFILE_INPUT` and Rust test
`native_entry_check_execution_cost_profile`. Unlike ordinary compilation
profiles, it executes the generated checker's complete dependency closure,
records checker/source digests and attributes exclusive costs at 50-million and
explicitly diagnostic 200-million limits. HTTP-form admission exhausts the host
limit during final local-flow validation; the diagnostic run finishes after
52,121,019 profiled instructions (plus three unprofiled constructor instructions).
This does not establish native source-grant, resource or entry acceptance.
Hello/commerce controls and success/failure accounting pass. No production
sources, reports, limits or native coverage change; the latest native inventory
still has 86/119 accepted and 33 pending. Evidence:
`/private/tmp/oxide-entry-profile-{http,hello,commerce,unit}.{log,err}`.

For stress diagnostics only, a reserved `package.merge-policy` text source grant
containing an integer from 0 through 65,537 enables token generation/joining.
It returns `native-entry-token-buffer-policy` with `tokenCount`, `tokens` and
`entryCompilerChecksExecuted: false`, not a native entry compiler report. Do not
use that reserved logical path as a package source or treat this output as entry
acceptance. The ordinary checker still uses only its existing `package.entry`,
`package.order`, optional `package.again` and source snapshots. The smoke tests
compare complete distinct token sequences in optimized/sanitized builds.
The shared current-compiler builder labels child failures by stage: seed build,
source emission, bytecode lowering, C compilation or self-reproduction. The
wrapper retains the original error as `cause` (including process error codes
and signals), stops immediately and does not retry. Snapshot integrity and
exact self-bytecode checks remain mandatory; stage attribution does not relax
timeouts, capture limits or native admission requirements.
The diagnostic invocation also supplies a configuration grant such as
`--config package.entry merge-policy`; native capability admission still requires
that grant even when the diagnostic branch does not read it. Final stress runs
pass all nine boundaries on both optimized and sanitizer binaries (18 cases per
platform). Large repository closures now get past merging but can still fail the
unchanged JSON-container or instruction budgets during compiler validation.

The linked compiler declaration pass now suppresses unused function/member JSON
nodes while preserving declaration/type/member/selector/protocol registration.
Class/protocol containers remain allocated and native resource caps are unchanged.
The mode is restored before returning diagnostics; shared policies verify normal
AST output before/after success and rejection and preservation of prior ASTs.
Final ARM64 sweeps on macOS and Linux get all five formerly JSON-container-blocked
roots to structured diagnostics: four duplicate compiler selectors and one missing
String return. Acceptance remains 85/119, with 15 compiler rejections and 19
instruction failures. This is reduced allocation, not full semantic acceptance.

### Experimental Native Linked Compiler Checks

Declared nullary class values are inferred only during function-return checking.
The class registry is built/reset during existing type registration; initialized
locals and parameter types take precedence over class fallback. Ambiguous repeated
initializer names remain unknown. The return-only mode restores after accepted
and rejected checks. Ten shared policies cover mismatch/matching/alias returns,
binding precedence, forward declarations, arity errors, Object and registry reset.
Three field assertions verify LF/CRLF and absent declarations; no-class inputs avoid
field scans. Final ARM64 linked samples and entry sweeps pass verification on both
platforms; entry acceptance remains 86/119 with 33 pending. Host/bootstrap policies
and retained-image smokes do not establish complete semantic parity or production
readiness. Existing caps and deadlines are unchanged.

Labeled constructor expressions (ClassName label: value) now infer their nominal
head type before local lookup. Direct/local/alias top-level function returns and
nested returned expressions can reveal mismatches instead of remaining unknown.
Nine shared policies cover invalid and matching returns plus existing Object
acceptance and valid separate-branch repeated names. Repeated initializer names
remain unresolved rather than borrowing the first binding's type; this is not full
lexical binding/type resolution. The pre-fix host/bootstrap harness fails on a missing Card-versus-String
diagnostic and the corrected harness passes. This is expression type inference,
not zero-argument constructor disambiguation, complete constructor argument
validation, method-body inference, ownership or general assignability.

A same-named initializer is not automatically a self-reference:
explicit function-call and labeled-constructor syntax can supply a type. The
function-call initializer path uses the existing current-source declaration
context during return validation, including differently named locals and aliases.
Ordinary argument inference still uses its caller-supplied source. Bare
same-named values, member expressions and alias cycles remain
unresolved; this is not complete lexical shadowing or assignment inference.

Return-header type discovery scans iteratively rather than consuming one call
frame per token. It retains the same first-arrow rule, base-identifier result,
empty/malformed-type result and opening-body/semicolon boundaries. Long headers
therefore do not require a higher call-depth allowance. This does not add full
generic assignability or borrowed-return inference.

The declaration parser's no-argument `skipBlock` reads each token directly from
its existing string cursor instead of calling `hasCursorToken` and `nextToken`
and copying a temporary token. The opening brace is already consumed on entry;
depth, exact brace-token matching, closing-boundary remainder and exhausted-input
behavior are unchanged. Tokens do not escape the loop. Ordinary `nextToken` and
the separate cursor-taking block skipper retain their existing behavior.
The nonescaping `consumeBlockStart` and `skipDeclarationEnd` scans use the same
direct string-cursor approach. Opening-brace, semicolon, nested-body and
exhaustion boundaries retain their previous cursor/flag/depth behavior. Other
parser token consumers still use the normal copying helper when tokens escape.

Linked return traversal reuses a snapshot of the already captured indexed
function scope (header plus bounded body). It no longer allocates a second
TokenBuffer or scans/copies the same body with a separate functionBodyTokens
collector. Two selected-function checks and three shared assertions verify nested
parameter returns, later-function exclusion, active-scope cleanup and checking the
later bad function when selected. Existing semantic and AST-preservation policies
remain in place. This eliminates duplicate collection work without raising caps,
not full inference, ownership, all-path return analysis or complete entry coverage.

Function return inference now initializes a separate indexed local scope for
each function in declaration and linked returned-expression validation, clearing
the active scope afterward. Same-named locals/parameters in another function
cannot supply the active function's inferred return type. Nine shared policies
cover valid order permutations, false rejection, missed local mismatches and
parameter returns plus checked-callback witness changes/recovery on a reused
compiler. Declaration witness lookup uses the current program source. The pre-fix
local-scope harness fails both host/bootstrap checks
and the corrected harness passes. Constructor/complex-expression inference,
lexical shadowing of inferred types, ownership and all-path return analysis
remain incomplete. No Response alias or permissive assignability rule is added.

Explicit method/protocol return declarations now use the recursive signature
parser in validation mode. Nested names and generic arities validate just as
parameters do; separate conformance records retain full generic/borrow/mutability
return identity. Unannotated protocol returns remain unconstrained. The collector
resets on each message. Normal AST return metadata and ordinary signature emission
are unchanged. Twelve shared policies cover mismatches, unknown nested names,
invalid arities and matching/unannotated controls. This does not prove complete
returned-expression inference, general assignability, ownership or Job transfer
safety. Three identical conformance-metadata lookups now share one helper.
That helper uses paired TokenCursors for record/value columns instead of
recursing once per record. Both cursors preserve empty rows, so omitted return
types and empty parameter/label columns remain aligned. Exact first-match
selectors, short value tables, CRLF and missing-row behavior are unchanged.
Lookup depth no longer grows with the message inventory. Requirement validation
also iterates over aligned protocol, message, return-type, parameter-type and
label cursors; blank rows and short columns retain their original meanings.
It checks every requirement in order, skips unrelated protocols, treats omitted
return annotations as unconstrained and preserves the first diagnostic in each
existing mismatch category. Requirement count no longer grows this traversal's
call depth. Protocol claim traversal now iterates over paired claim/container
cursors as well, preserving blank and short container columns, first unknown
protocol errors and dispatch of every known claim to requirement validation.
Depth no longer grows with claim count in this pass. These changes do not
establish general type assignability, ownership or full conformance parity;
other compiler passes retain their own resource limits.

Parameter/argument arity counting also uses a TokenCursor instead of one recursive
call per row. Existing count prefixes, empty rows, CRLF, unterminated final rows
and saturation at nine are preserved. Eight remains the supported argument limit;
long lists now reach the existing over-limit diagnostic without exhausting this
helper's call depth. Other declaration and argument traversals retain their own
resource limits; this is not unrestricted signature-size acceptance.
Function parameter-limit validation also walks the declaration-name inventory
iteratively. It still validates every supplied row in order and preserves the
first over-limit diagnostic or an existing diagnostic. Empty rows, duplicate
names, missing declarations and cached signature lookup retain their behavior.
Call depth no longer grows with the number of names in this traversal.
Parameter-name extraction now iterates over both the prefix before the first
opening parenthesis and its parameter rows. It retains trailing newlines,
duplicates, empty names, first-closing-parenthesis termination and the existing
single type-token skip after a colon, including malformed/truncated inputs.
This does not introduce a new type parser or relax the eight-argument limit.
Long lists can reach that diagnostic at default call depth; other declaration,
generic parsing and emission passes retain their own resource limits.
The bytecode signature helpers reuse these same bounded parameter-name extractors
instead of maintaining duplicate recursive scans. Their public selectors and
exact newline-delimited outputs remain unchanged, including malformed token
behavior. This reduces duplicate compiler bytecode without changing signature
typing, parameter limits or the separate parameter-instruction emitter.
That parameter-instruction emitter now also iterates over name rows, preserving
blank-row skipping, duplicates, whitespace and exact trailing newlines without
per-row call-depth growth. This does not relax the eight-argument limit or the
resource constraints of other signature and emission passes.
Field-type source scanning uses an inline cursor exhaustion check to remove
per-token helper dispatch. Nested-body exclusion, missing-field behavior and
existing base-type inference are unchanged; no field cache or broader type
assignability is introduced.
It also skips scans for absent complete class-declaration rows, accounting for
all LF/CRLF combinations. The original scanner remains authoritative for class
prefixes, duplicate declarations, depth and field identity; no broader field
typing or ownership support is claimed.
Function-name inventory scanning retains one exact source/result pair, including
empty results. Source changes replace that pair. Ordering, duplicates and
malformed-token behavior are unchanged; this is not a broader declaration index
and does not relax compilation resource limits.
Native linked/entry smoke child failures include exact command/argv context and
retain status, signal, error code and original spawn cause. Successful child
bytes and strict zero-status/zero-stderr acceptance remain unchanged; these
diagnostic fields do not authenticate artifacts or change entry report schemas.

Protocol comparison retains complete canonical parameter types from the existing
selector parser in separate conformance metadata. Generic arguments (including
nested Result/Job types), borrowed/value identity and mutability are compared
exactly. Semicolons delimit complete parameter records; the collector resets for
each message, including zero-argument messages. Eight shared policies cover these
mismatches and matching controls. Normal AST parameter metadata is unchanged.
This does not prove general assignability, ownership, Job transfer safety or full
source typechecker parity.

Method/protocol parameter type parsing now validates every nested generic type
identifier against the declaration pass's known-type registry. The existing
signature parser has an explicit validation mode propagated through recursion;
declaration selector parsing enables it, while ordinary signature emission keeps
the non-validating entry point. Eight shared policies cover unknown first/second
arguments, nested and borrowed unknowns, later parameters, known arguments and
forward-declared classes. Declaration validation also counts recursive type
arguments: Result requires two, Job requires one, and other known types reject
arguments. Twelve additional policies cover bare, nested, borrowed and later
invalid arities, a valid nested Job/Result control and prior unknown-name errors.
General compatibility, Job transfer safety, ownership and other
declaration positions remain separate gaps.

Declaration selector construction now consumes the complete parameter type using
the existing `bytecodeSignatureType` parser. Generic argument identifiers can no
longer become the next selector label; borrowed/mutable and nested generic types
are consumed before scanning subsequent labels. Six shared policies cover valid
generic overloads, nested/borrowed headers, wrong following labels and duplicate
selectors. Normal AST message names are unchanged. This fixes selector boundaries,
not complete generic compatibility. Conformance metadata now retains full
parameter identity; normal AST metadata still retains base types.

Protocol requirements and class conformance records now use complete selectors,
not base names. Lookup distinguishes zero/one-argument selectors and subsequent
labels, so a differently labeled sibling method cannot satisfy a requirement or
mask a matching method's bad types. Missing-selector diagnostics include the full
selector; a label mismatch now reports a missing requirement. Matching selectors
undergo complete parameter-identity and explicit return-identity checks.
Eight shared policies cover declaration-order permutations, multiple labels,
wrong/missing selectors and wrong matched parameter/return types. Normal AST
message names are unchanged. Parameter identity is retained for conformance,
but complete ownership/signature parity is not proved.
Selector construction consumes supported generic headers as well; complete
generic argument/type/ownership validation remains a separate open gate.

Method/protocol parameter declaration scanning now uses a TokenCursor rather than
recursive remaining-String copies. It stops at exact return-arrow/body/semicolon
tokens and retains the base type after `&` and optional `mut`, so unknown borrowed
types no longer bypass validation. Comma-separated declaration/AST parameter-type
metadata includes borrowed base types; separate conformance records retain full
parameter types. Eight shared policies cover unknown immutable/mutable borrowed types
in classes/protocols and later parameters, matching known types and mismatches.
Borrow/mutability modifiers and generic arguments are not preserved by this
metadata; this is not borrow/ownership or complete protocol signature parity.
No native budget or grammar/capability limit is raised.

The final static-call emitter fallback now records
`unsupported bootstrap bytecode static call emission` through the existing
first-error helper instead of silently returning empty bytecode. A static call
can pass the signature whitelist yet lack an emitter (for example Session/Audit
calls); validation alone is not implementation. Such calls now reject linked
checking and ordinary bytecode generation, rather than dropping a statement or
initializer and later reporting a misleading missing local. Nine shared policies
cover declarations, standalone calls, returns, conditions, class initializers and
messages, earlier provider-error preservation and an unaffected supported String
call. The diagnostic is deliberately constant to stay within native compilation
budgets; it does not identify the callee. This does not implement missing providers,
change capability/security policies or prove that every earlier emitter path is
complete. Calls with existing provider-specific errors keep those diagnostics.

The commerce bootstrap harness now expects this compilation rejection and retains
a host typecheck control. It does not execute partially emitted handler code or
claim bootstrap commerce support. The focused harness passes both checks and the
full package suite passes 385 checks. Optimized ARM64 repository sweeps remain at
86/119 accepted, with two compiler rejections and 31 instruction failures; commerce
now gets the unsupported-emission diagnostic. Session/Audit emitters remain missing.

Function return-presence scanning now visits nested branch/loop braces instead of
skipping those blocks. One numeric depth state starts at the function body opener
and stops at its matching closer, so a later function's return cannot satisfy an
earlier function. The scanner consumes each visited token once, does not recurse
and does not increase any native resource cap. Seven shared semantic policies
cover nested branches, loops, missing returns, later-function exclusion and wrong
nested return types. The legacy nested-only presence expectation is updated to
true; top-level literal-type inference remains unchanged. Separate returned-
expression checks still reject inferable mismatches. This is return presence,
not all-path return analysis, unreachable-code reasoning or full type/ownership parity.

Duplicate message declarations are now keyed by the complete selector, including
the first argument colon and subsequent argument labels. `next` and `next:` are
distinct, as are `form:` and `form:bytes:`. Parameter variable names, parameter
types and borrow modifiers do not distinguish selectors, so re-declaring the same
selector still rejects. The selector scan stops at the return arrow, body opener
or protocol semicolon and leaves normal AST names unchanged. Field and initializer
duplicate checks are unchanged. Protocol conformance matching also uses full
selector keys, followed by the existing base-type/explicit-return comparisons.
This does not establish full method typechecking or borrow/ownership parity.

An omitted protocol return annotation no longer rejects an implementation solely
because that implementation declares a return type. Only the local comparison
value is normalized for this case; declaration/AST metadata is not changed.
Explicitly annotated native protocol returns still require an exact return-type
match. Parameter type/label matching, missing requirements and unknown-type
validation still run. Ten shared policies cover unspecified String/Number/Json
and unannotated implementations plus explicit return mismatch, parameter/label
mismatch, missing methods and unknown implementation types. This preserves the
native explicit-return policy without claiming full host protocol grammar/type
parity, overloaded conformance lookup or borrow/ownership compatibility.

`oox-package-linked.oox` is an explicit-grant reporting component, not the default
package typecheck command. Config keys `package.operation` (`plan` or `admit`) and
`package.input` use the existing native admission driver contract. It first admits
the manifest, snapshots and full import graph, then merges each explicit linked
set's dependency order, removing imports but retaining all entry points. It uses
the `.oox` compiler's declaration/call/return/condition and bytecode-body checks,
plus function-parameter type and direct-call resolution checks. It does not
establish full typechecker parity or validate all individual/core entry graphs.
It also validates generated `load_local`/`send_local` names per function, method
or initializer using parameters/stores and implicit method/initializer `self`.
Library-only sets now generate bodies without a synthetic entry; ordinary file
compilation still requires an entry. Bytecode error sentinels are not acceptance.
Frame names include all stores; that frame-wide check alone does not prove source
declaration order, definite assignment, block scope or ownership.
Generated-frame definite assignment is now additionally checked over reachable
IR: initial parameters/`self`, stores, both conditional successors, intersecting
joins, backedges and return termination. Local reads/receivers must be initialized
at the converged node. This does not prove ownership or initialized fields.
Analysis is bounded to 4,096 frame rows
and 16,384 updates, and does not constant-fold branch conditions.

Linked body generation additionally checks instruction operands against locals
visible before each supported source statement. A new `let` binding is added
only after checking its initializer; an existing outer binding remains visible
there. Assignment targets must already be declared. Branch/loop bodies inherit
outer names and restore them on exit, preventing child declarations from leaking
to siblings, later statements or conditions. Conditions are checked in the outer
scope and bodies independently. The checking mode resets after body generation
and is not enabled by ordinary compilation. This does not establish runtime
shadow-slot isolation or full source typechecker parity.

Successful `native-package-linked-admission` version-1 reports include `valid`,
`error`, `inventory`, `inventorySha256` and explicit coverage flags.
`linkedCompilerChecksExecuted` is true only for at least one checked set;
`linkedTypecheckExecuted`, `packageTypecheckExecuted` and `defaultRustHostRemoved`
remain false. The inventory binds `importInventorySha256`, `linkedSetCount` and a
`sets` map (`linked/0`, etc.) with each set's source `order`, `sourceCount` and
`tokenBytes`. Its digest uses canonical JSON with UTF-8 ordered keys. A failed
report has only kind/version/valid/error and no partial inventory. Consumers must
check `valid`, not only process status, and must not infer complete typechecking
from these partial compiler-check reports. `tokenBytes` is the sum of per-source
normal lexer output byte lengths before import removal, excluding inter-source
join separators, and is bounded to four MiB per set. Existing
import/snapshot/runtime limits remain unchanged.

Run `node scripts/native-package-linked-smoke.mjs <trusted-native-image>` for
optimized/sanitized cross-file checks, strict rejection/scope isolation, recovery,
same-instance compiler policy and the actual repository linked set. The registered
`compiler-linked-policy` harness also checks host/bootstrap-VM behavior.
That full compiler harness uses depth 128, matching the native compiler profile.
The separate `compiler-return-scan` harness uses the default depth 16 to verify
500-token iterative return scans and nested/outer-body behavior.

Create a new app directory with a package file, source file, harness, and
README:

```sh
./bin/oox new my-app
```

Build every source listed in `oox.pkg`. A build runs the complete package
typecheck first, including linked core validation:

```sh
./bin/oox build
```

Run every declared project harness. Add focused regression harnesses to
`oox.pkg` so they are part of the package gate, rather than requiring manual
execution:

```sh
./bin/oox test
```

When the first harness requests the default child VM or lexer compiler
artifact, `./bin/oox test` compiles `compiler/ooxc.oox` from source. It writes
`build/test/ooxc.oox.ooxbc` once per invocation and reuses the same bytecode
for the final self-bootstrap check. A previous package build stays intact,
and a fresh checkout can run the suite before `./bin/oox build`.

For standalone `./bin/oox harness` runs, the published compiler at
`build/bytecode/ooxc.oox.ooxbc` takes precedence. Only a missing file triggers
the test bootstrap. Explicit alternative paths for `compiler.child.artifact`
and `compiler.lexer.artifact` remain unchanged. During `release`, these
harnesses use the compiler produced by the package build.

The Rust harness loader reads definitions (including `--harness` contexts) and
its direct parse/VM/typecheck/compiler-source inputs as regular UTF-8 files of
at most 8 MiB each. Descriptor metadata is checked before reading; the actual
read is capped at the allowance plus one overflow probe. Oversized or invalid
UTF-8 inputs fail, not truncate. Unix nonblocking opens refuse FIFOs without a
writer; directories, missing files and dangling symlinks fail, while symlinks to
regular files remain supported. Refusal does not rewrite input files. Existing
check ordering and expected-error semantics are retained. `harness` input
failures exit 1; invalid `run --harness` contexts retain argument-parser exit 2.

Within one harness definition, `name` may be declared only once and each trimmed
`set` key must be nonempty and unique. Identical repeats are refused as well as
conflicting values; later declarations cannot silently replace earlier ones.
Keys retain case-sensitive matching and values retain JSON escape decoding.
Repeated checks remain supported, and a unique harness setting still overlays
runtime defaults normally. Both execution and context-only loading use this
parser and reject ambiguous definitions before running checks or app code.
These refusal diagnostics give the line and category without echoing keys or
values. No input is rewritten. This is Rust harness configuration admission,
not provider authorization, native-parser parity or staging/platform acceptance.

These harness admission checks do not cap AST allocation, CPU/output, physical I/O time,
or compiler-internal/provider reads. Import-based execution retains its separate
import-graph policy; these limits do not grant execution capabilities.

Security audit and release security-report validation resolve the same serving
options as `serve`: package/profile/secret resolution, followed by the existing
serve-harness runtime-options overlay. This shared resolver preserves serving
merge precedence and private bindings; it only loads the harness context, never
executes its checks or app code. An unreadable/malformed harness fails the
`profiles` configuration check before any pass checks. Existing option-based
limits, outbound policy, provider configuration and digest checks see the
effective overlay rather than only pre-overlay package values. Plaintext-key
checks include effective settings as well as all declared package/profile
settings; plaintext-key diagnostics deduplicate/escape key names and do not echo values.
A fresh security report containing failures cannot pass release admission.
These are existing policy checks applied to the served configuration, not new
provider capabilities, native parity, coherent snapshots or production acceptance.

Each harness `check typecheck` admits at most 1,024 source entries and 32 MiB of
aggregate UTF-8 source text. The entry count is checked before constructing path
records or opening sources; collection also checks the count defensively. Reads
use the smaller of the 8 MiB per-file cap and remaining aggregate allowance,
including the overflow probe. Duplicate path occurrences count separately and
retain their order/semantics. Empty files consume an entry even with zero bytes
remaining. Limits reset for each check, not for each file. Refusal exits the
harness nonzero without invoking linked typechecking for that check or rewriting
input files. This bounds retained source input, not total AST/process memory,
all checks combined, import-based execution, CPU/output or physical-I/O time.

Type-check every package source:

```sh
./bin/oox typecheck
```

The package typecheck also validates core package symbols across library and
compiler sources so duplicate names are caught before release. It checks those
core sources as one linked graph while excluding their independent `main` entry
points. Examples remain independently runnable unless placed in a
`typecheck_set`.

The host's benchmark lex/parse inputs, import-graph collector, core-source
typecheck collector and package symbol collector read regular UTF-8 files of
at most 8 MiB each. This also applies when the symbol collector constructs
expected release metadata. The shared reader checks size on the opened file
and bounds the actual read to the allowance plus one overflow-probe byte;
oversized input is refused, not truncated. Unix nonblocking open refuses FIFOs
without waiting for a writer, and regular-file symlinks retain support.
Read refusal exits the analysis command nonzero; existing benchmark/symbol
output bytes are not replaced by a partial result. An exact-limit read does
not guarantee that arbitrary source syntax/typechecking/bytecode work succeeds.
This per-file policy does not bound aggregate graph memory or parser recursion,
parser/compiler CPU or output size, or certify coherent snapshots across
multiple reads, hostile-parent containment or physical I/O interruption.
Formatting, run/harness execution, native parsing and other source readers
have separate policies, including harness admission above. Editor document limits remain
separate and stricter.

Host import graph collection has a separate 128-active-source depth limit,
including the entry file. Attempting another child at that depth fails before
reading/parsing it. Already completed sources are deduplicated without consuming
depth, separate entries start with no active ancestors, and cycles retain their
cycle diagnostic. Exact-limit valid chains remain supported. Refusal does not
rewrite sources or publish a successful typecheck result.

Each host import collection also admits at most 1,024 distinct collected sources
and 32 MiB of aggregate UTF-8 source bytes, including active ancestors and
completed sources. A read is capped by the smaller of its remaining graph byte
allowance and the existing 8 MiB per-file allowance. Shared/completed imports
are charged once; separate entries in one collection share the budget. Empty
files consume a file slot but no source bytes. A new collection starts fresh.
The file count is collected sources, not every declared allowed path. These
limits do not cap AST/parser allocations/recursion, path tables, total process
memory, repeated package-wide collections or CPU/I/O time, and do not change
separate compiler/VM/native import implementations.

Package-core collection and package-symbol collection each independently apply
the same 1,024-source/32 MiB source-byte budget using remaining-allowance reads.
Core collection charges only library/compiler sources; symbol collection charges
all package sources, including when release audit constructs expected symbols.
Each call starts fresh; these are not one cumulative package-wide CPU/I/O budget.
Core collection retains bounded source text; symbol parsing scans bounded input
but symbol/AST/output allocations are not included in the source-byte allowance.
Refusal fails the command without publishing partial symbol output. Existing
symbol report bytes remain intact and corrected input can be retried.

Package symbol collection also admits at most 4,096 emitted symbols per call.
After parsing each source, an AST-only count checks the remaining allowance
before constructing that file's symbol records/location scans. The count mirrors
the emitter: functions, protocols and classes each contribute one; each class
message contributes one; imports contribute none. The budget spans package files
and applies to symbol validation and release expected-index generation. Refusal
does not replace an existing symbol report. This is a record-count ceiling, not
AST/parser memory, individual string/detail size, serialized bytes or CPU/time
certification. Editor document/workspace symbol requests remain separate.

Generated package symbol-index JSON is also capped at the reader's 8 MiB encoded
byte allowance. Structured symbol serialization writes incrementally through a
capped buffer, including JSON escapes, separators and metadata; it does not build
an unbounded vector/join of encoded records. Exact-size complete JSON is admitted;
overflow fails before atomic publication and preserves an existing report.
The existing field order/schema and symbol string encoding are unchanged. This
bounds serialized payload, not symbol/AST/string allocations or allocator capacity,
and does not cap separate editor responses or guarantee runtime deadlines.

Each symbol-index writer now collects package symbol records once, validates core
duplicates in those records, and serializes those same records. This applies to
`symbols`, package tests, compile/build index generation and release expected-index
construction; no writer relies on a separate earlier validation read. Duplicate
core records fail before publication (and before test/compile execution for those
commands), preserving prior report bytes. Separate example/application entrypoints
retain their existing duplicate policy. This ties validation to emitted records,
not to an atomic source/manifest snapshot or source authenticity.

LSP metadata generation requires a successful current package fingerprint before
creating its output directory or staging bytes. Missing/unreadable/nonregular
fingerprint inputs fail the command instead of publishing `packageSha256` as
`unavailable`. The fingerprint covers the existing manifest/source/harness/asset/
support/ABI inputs; binary assets remain raw-byte inputs. Unix FIFOs refuse
without waiting for a writer. Failure preserves prior metadata or leaves an
absent output absent; restored input can be retried. This does not authenticate
the digest, freeze concurrent inputs or certify source syntax/type/runtime validity.

Type-check linked sources together:

```sh
./bin/oox typecheck-set examples/cross-file-shared.oox examples/cross-file-main.oox
```

Validate package sources, harnesses, main app, and local model paths:

```sh
./bin/oox doctor
```

An absent runtime-boundary record remains a warning for uninstalled development
packages. An existing record must pass the same check as release audit: strict
unique-key evidence parsing, a 1 MiB regular UTF-8 read limit, current format/
command/package versions and package digest, and the expected compiler producer,
artifact/ABI paths and current digests (with a valid ABI manifest). Package name,
active profile (defaulting to `default`) and source/harness/asset/model counts
must also match; counts use the writer's canonical decimal spelling. Mismatch
details name failed fields without echoing their supplied values. A version
substring alone is insufficient. Invalid UTF-8, duplicate fields, oversized or
nonregular records fail; Unix FIFOs refuse without waiting for a writer and
dangling symlinks fail rather than count as absent. Regular-file symlinks remain
supported. Doctor does not rewrite evidence or establish compiler semantics,
installed acceptance, staging acceptance or production readiness.

Generate a project documentation index:

```sh
./bin/oox docs
```

Generate the package symbol index used by compiler and editor tooling:

```sh
./bin/oox symbols
```

Generate editor metadata for Objective Oxide tooling:

```sh
./bin/oox lsp-info
```

Run the editor protocol loop:

```sh
./bin/oox lsp --stdio
```

Each nonblank frame must contain one valid JSON object. Requests are parsed
once through the shared unique-key JSON parser; duplicate keys at any object
depth (including escaped aliases), trailing data, malformed escapes and
non-object roots are refused before dispatch. Only top-level fields select
the method, path, source and positions; nested extension fields do not override
them. Standard JSON Unicode/surrogate-pair and control escapes are decoded.
Present `id`, `method`, `path`, `source`, `text` and `query` fields must be strings.
This custom editor protocol retains string IDs, with absent/empty IDs producing
null response IDs; it does not introduce numeric-ID or full JSON-RPC support.
Present position fields (`line`, `column`, `startLine`, `startColumn`, `endLine`,
`endColumn`) must be positive integer JSON tokens representable as `usize`.
Floats, exponents, signed/nonpositive values and numeric strings are not
truncated or silently defaulted. Absent query positions still default to 1;
incremental changes still require all four range fields. Unknown extension
fields are ignored, but all object keys must remain unique. Parse/schema
refusals use a static error and null ID, do not echo supplied values, and leave
workspace state unchanged. Subsequent frames can recover normally. These
checks are not a total JSON memory/CPU bound, source semantic certification,
path authorization or complete language-server protocol certification.
Editor response strings use the JSON serializer, including IDs, error and
diagnostic strings, formatted text, completion fields and semantic-token text.
Escaped control characters therefore cannot create invalid JSON response frames.
The separate source-language string formatter is unchanged.

Editor paths admit at most 4096 decoded UTF-8 bytes. The limit counts neither
characters nor JSON escape bytes; escaped and unescaped spellings decode to
the same policy. It is enforced at request admission and independently at
document storage, source-query lookup and workspace scan path preflight before
source reads or snapshot path copies. Over-limit input returns a static error
without the supplied path, does not mutate open documents and does not fall
back to another path. Exact-limit virtual document keys remain supported;
this does not promise physical path validity on any platform. A package scan
with an oversized path refuses rather than silently omitting that source.
Together with the 256-document limit, stored and snapshot path-key payloads are
each at most 1 MiB, independently of the 32 MiB source-text allowance. Transient
JSON/frame allocation, String capacity and allocator overhead remain separate.
This byte policy does not normalize paths, grant filesystem access, reject all
invalid platform characters, pin parent directories or certify containment.

The editor transport uses newline-delimited UTF-8 JSON, not Content-Length
framing. It processes and flushes each nonblank frame while stdin remains open;
EOF is not required for a reply. CRLF and a final unterminated frame at EOF are
accepted. Raw frame bytes excluding LF are limited to 16 MiB (CR counts toward
the limit). An oversized frame is drained through LF or EOF without retaining
the complete frame, then produces one static error with a null request ID.
Invalid UTF-8 similarly refuses only that frame; subsequent requests retain
the existing workspace state. Input/output errors terminate the transport
nonzero rather than dispatching an incomplete request or silently dropping a
response. Empty/whitespace frames produce no response.
This bounds individual transport input, not total workspace/request-processing
memory, JSON complexity, response size, CPU time or latency. Draining waits for
a delimiter or EOF with no idle deadline.

Single-document diagnostics, formatting, document symbols, definition, hover,
completion and semantic-token requests share the existing 2 MiB decoded UTF-8
source limit with stored documents. Explicit inline text takes precedence and
is refused when oversized rather than falling back to an open or disk source.
Disk query sources must open as regular files, pass a metadata size preflight,
and pass an actual bounded read (at most the allowance plus one overflow probe)
and strict UTF-8 decoding. On Unix, nonblocking open refuses an unopened FIFO
without waiting for a writer. Symlinks to regular files retain existing support.
Incremental changes check their resulting byte length with checked arithmetic
before constructing the replacement; refusal leaves the stored document intact.
This is a per-document query/update policy, not path authorization, filesystem
containment, a total memory/CPU/output bound or an OS I/O deadline. Inline JSON
decoding still allocates within the separate frame allowance. Compiler/import
processing is not certified by this source limit.

Open-document storage admits at most 256 documents and 32 MiB of decoded source
bytes. Replacements exclude the old version from their budget calculation;
rejected opens/changes leave state untouched. Closing a document releases its
count and byte allowance. The same limits apply independently to workspace scan
snapshots of the sorted, deduplicated union of package sources and open documents.
Open text overrides the matching disk path. Disk sources use the 2 MiB bounded
regular UTF-8 reader, including Unix nonblocking FIFO refusal. A missing package
manifest permits standalone open-document work; an existing unreadable/invalid
manifest, unreadable source or budget overflow returns an error rather than a
partial successful workspace diagnostics/symbol/definition scan. Definition
requests that do not identify a word retain their existing null shortcut.
These are source-payload/count limits, not total process memory bounds: path
keys have the separate limit above; JSON/frame parsing, stored and snapshot
copies, compiler allocations and responses remain separate. There is no scan
CPU/OS-I/O deadline, filesystem containment, import-graph budget or full
semantic/index completeness certificate.

Format package source, manifest, and harness files:

```sh
./bin/oox fmt
./bin/oox fmt --check
```

Both formatter modes read regular UTF-8 files through the bounded reader:
`oox.pkg` retains its 1 MiB manifest limit; each source/harness has an 8 MiB
limit, checked against descriptor metadata and actual bytes before formatting.
Unix FIFO inputs refuse without waiting for a writer. Regular-file symlinks
remain supported, including the existing write-through behavior in write mode.
A refused input is not truncated or rewritten. Files are processed sequentially;
an earlier file may already have been formatted when a later input fails.
These are per-file input limits, not aggregate memory/parser CPU/output bounds,
atomic multi-file publication, hostile-path containment or hard I/O deadlines.

Run formatter check, doctor, typecheck, build, test, and write a release
manifest. This validates package artifacts locally, but does not claim staging
load evidence:

```sh
./bin/oox release
```

Create a local install image with a command launcher and runtime boundary file:

```sh
./bin/oox install
```

Run package load tests against the served app:

```sh
./bin/oox load-test
```

Package source declarations must be unique and use the `.oox` extension. The
manifest parser rejects duplicates rather than silently collapsing them, so
source roles and release artifacts always describe one unambiguous graph.
Harness declarations must use `.ooxh`, and profile and model names must be
unique so the active runtime configuration cannot be selected ambiguously.
When present, `main` must be a declared `.oox` package source.
Within one package or profile scope, setting and secret keys must be unique and
cannot overlap. A selected profile may still intentionally override a package
setting or secret of the same name.

Runtime secret resolution merges the selected declarations before reading the
environment. A selected `secret` replaces an inherited setting or secret even
when its environment variable is absent: the effective key is then absent, not
the old value. This also removes a built-in runtime default for that key. An
explicit profile `set` still replaces a base secret and does not read the base
environment reference; normal security-audit restrictions on plaintext settings
continue to apply. Unselected and overridden references are not read.

An empty environment value remains an empty value; values are not trimmed or
normalized. Non-UTF-8 values fail resolution with a key-only, redacted error.
Missing optional references do not fail startup by themselves; a consumer that
requires the key must reject its absence. Profile validation precedes environment
access. Secret values enter a separate host-resolved private snapshot, not the
public runtime settings map. `Secret.bound(key)` reports a declared binding,
including a missing one; `Secret.require(key)` returns its value or fails with
`secret binding is unavailable`. Neither operation performs an environment
lookup or falls back to a public setting. Returned strings are ordinary
application-owned data, not taint-tracked or automatically zeroized.

`Config.get` and `Config.set` refuse declared private keys and the reserved
credential keys `session.secret`, `payment.webhook_secret`,
`payment.provider_secret`, and `server.admin_token`. Those credential consumers
require trusted bindings; plaintext settings do not authorize them. Source code
also cannot change `session.*`, `csrf.*`, or `payment.*` policy through
`Config.set`. `Harness.activate` preserves private bindings and authentication
policy, and rejects replacement attempts before applying any new settings.
Host embedders populate `RuntimeOptions.secrets`, not `settings`, for secrets.

This snapshot is currently a bootstrap host boundary, not a native credential
provider. Native `Secret` access remains unsupported; public native `--config`
arguments are not credential transport. Scalar child VMs do not inherit the
host's private snapshot.

Use `asset` to declare a deployable static file or application migration:

```text
asset "media/site.css"
asset "migrations/001-commerce.sql"
asset "migrations/002-commerce-postgres-bigint.sql"
```

Assets must be unique relative files under `media/`, or canonical `.sql` files
under `migrations/`. Migration paths reject empty, dot and parent components,
absolute paths, backslashes, colons and ASCII controls; the extension is lowercase
and paths are limited to 4,096 characters. Nested migration directories are allowed.
Existing media admission is unchanged. Assets are included in the package digest
and installed bundle; install and release audit verify their presence and bytes.
A changed, missing or tampered migration therefore invalidates bundle integrity.
Declaration copies SQL as data; it does not execute migrations or expose them as
public media routes. Apply migrations explicitly through the database API.

This manifest extension requires the updated bootstrap host or native admission
parser. Older hosts refuse `migrations/` assets; do not drop the declarations to
work around that refusal. Until a verified release is rebuilt and installed,
use the debug host explicitly for repository verification. Unit tests exercise
the real installer copy helper against an isolated fixture, not release promotion,
installed-launcher startup, crash-safe publication or hostile filesystem containment.

Run the package security audit:

```sh
./bin/oox security-audit
```

After running `load-test` against the intended staging origin, audit the release
artifacts and report references. This rejects stale or missing load evidence;
passing the current audit checks is not complete production certification:

```sh
./bin/oox release-audit
```

For machine-readable results:

```sh
./bin/oox release-audit --json
```

After package loading succeeds, stdout contains exactly one JSON object with
`formatVersion: 1`, `kind: "release-audit"`, `passed`, `totalChecks`,
`passedChecks`, `failedChecks` and an ordered `checks` array. Each check has
`id`, `passed` and `detail`. Details are JSON-escaped; no text check lines or
success footer are mixed into JSON stdout. Failure diagnostics remain on stderr.
The command exits 0 only for a nonempty audit with every check passing, 1 on
audit failure, and 2 for unknown/repeated options or extra operands. Package
loading errors exit 1 before a report is available. Only the optional single
`--json` flag is accepted. Default text output emits one line per check: control
characters (including ESC), Unicode line/paragraph separators are encoded as
`\u{hex}`, and literal backslashes are doubled to distinguish them from encoded
characters. Printable Unicode is preserved. Text details are this escaped
projection of the original JSON `detail` values; JSON values, gate ordering,
statuses and exit codes are unchanged. Compiler diagnostics cannot introduce
additional check lines or terminal control sequences through text details.

`passed` describes these audit checks only. It is not a production-readiness
claim, rollout authorization, package-wide compiler acceptance or completion
percentage. A manifest's `status=ready` cannot override failing checks. This
report is read-only: it does not rebuild, install, promote or deploy anything.

The current audit has 28 named checks. Release-manifest counts for `sources`,
`harnesses`, `assets`, `linked_typecheck_sets`, `models`, `profiles`, `ir_artifacts`
and `bytecode_artifacts` must exactly match current package values in canonical
decimal form (`0` or a nonzero first digit followed by decimal digits). Missing,
incorrect, signed, leading-zero, whitespace, fractional and overflowing values
fail their named gates; invalid values use a static missing-value diagnostic.
IR/bytecode counts are expected to equal the package source count. These fields
are record consistency, not proof that artifacts exist, reproduce or execute.
The additional gates do not alter the JSON schema or waive any other checks.

The seven release reference gates require exact expected path bindings and a
successfully opened regular-file descriptor, not merely path existence. A
mismatched binding is refused before opening the expected artifact. Unix FIFO
opens are nonblocking and refused; directories, missing files and dangling
symlinks fail. Regular-file symlink targets remain supported. Details include
`regular_file=true/false`. This is reference admission only: an empty regular
file may pass the reference gate but cannot waive its content/digest checks.
No evidence is rewritten; this does not certify containment, a coherent snapshot,
physical-I/O deadlines or content authenticity.

Benchmark, load and security CSV evidence share capture-time validation.
`captured_unix_ms` must contain only ASCII decimal digits, represent a positive
`u128` Unix-millisecond value and be no later than the auditing host's current
wall clock. Leading zeroes remain accepted. Missing/zero/overflowing captures,
signs, whitespace, Unicode digits, control characters and future values are
refused. An unavailable/pre-epoch audit clock also fails closed; clock rollback
can invalidate a previously accepted capture until the clock is corrected.
There is no future-skew allowance.

This check does not impose a maximum report age, authenticate the author or
prove the measurements actually occurred. Existing source-digest binding,
complete rows, totals and successful load-schedule requirements still apply;
independent production and staging evidence remains necessary. Report formats
and the release-audit JSON schema are unchanged.

Benchmark source byte counts come from opened regular-file metadata, converted
to the existing host `usize` range, without reading each source into a byte
buffer just to count it. Declaration order is preserved. Missing, unreadable,
nonregular or unrepresentable source sizes fail with a path diagnostic; Unix
FIFO opens refuse without waiting for a writer. Exact raw-byte package
fingerprinting remains a separate streamed requirement, so metadata alone
cannot bind benchmark evidence. Regular-file symlinks remain supported. This
does not provide an atomic size/content snapshot, cap fingerprint I/O or certify
physical-I/O latency, non-Unix FIFO latency or audit-wide resources.

Benchmark and load numeric fields
must use nonempty unsigned ASCII decimal digits within their existing integer
ranges. Signs (including `+`), whitespace, fractional/scientific text and
non-ASCII digits are refused. Parsed numeric fields retain leading-zero support;
the load TOTAL row's two fixed `0` literals still require exactly `0`. Existing
source bytes, successful statuses, request order, totals and overflow checks
remain required. This is syntax validation, not proof of real measurements.

Benchmark source fields use canonical CSV serialization: admitted paths with
commas are double-quoted; ordinary paths retain their existing bare spelling.
The validator first matches the exact serialized declared path and its column
delimiter, then reads five borrowed numeric fields. Missing/unclosed/extra
quotes, wrong paths, prefix aliases, quoted numeric cells and unquoted comma
paths fail. Source path validation still forbids quotes and line breaks; this
does not broaden package filenames or implement general-purpose CSV decoding.
Existing ordinary-path report bytes are unchanged. Real persisted-compiler
benchmark generation and independent audit validation are tested together in a
temporary comma-path package; fixture measurements do not certify production
performance or waive other release gates.

Benchmark data rows use five numeric cells, benchmark TOTAL rows use six
columns, and load data/TOTAL rows use five. All use fixed arrays of borrowed
fields, refusing missing/extra columns
without collecting a column vector proportional to comma count. Empty field
slices are preserved for the existing semantic validators to reject or compare;
numeric field text is not copied or normalized. Numeric rules, load syntax,
CRLF and optional-final-newline compatibility remain unchanged. Canonical source
field serialization may allocate in proportion to that bounded path's length,
not the number of columns in an untrusted report row. This bounds row
column metadata, not the report text buffer, total audit memory/time or evidence
authenticity. A very wide row still fails rather than being truncated.

The three release CSV inputs (benchmark, load and security) are limited to
8 MiB each and must resolve to regular files. Size is checked on the opened
file, then the actual read is independently capped at the allowance plus one
overflow-probe byte; a small metadata size cannot authorize a larger stream.
Oversized or invalid UTF-8 reports fail their audit check with a diagnostic,
without truncation or evidence rewriting. Exactly 8 MiB is accepted by the
reader, but the complete CSV schema and all semantic checks must still pass.
Empty input is still rejected by those semantic validators.

On Unix the reader opens with O_NONBLOCK before checking the opened file type,
so a FIFO cannot stall the audit waiting for a writer. Regular-file symlink
targets remain supported. This is not path containment, a no-follow policy,
an atomic content snapshot or a physical filesystem-I/O deadline. Non-Unix
pipe-open latency is not certified. Other audit inputs are outside this CSV
limit; staging attestations use the separate 1 MiB limit described above.
This is not an audit-wide resource guarantee. A legitimately larger
report requires an intentional policy change, not evidence truncation.

Release, runtime-boundary and install key-value metadata each have a 1 MiB
read allowance; editor LSP and symbol-index JSON each have an 8 MiB allowance.
These five inputs use the same regular-file, UTF-8 and independently bounded
actual-read policy as CSV evidence, including Unix nonblocking FIFO refusal.
Exact-size inputs still require their existing syntax and semantic checks.
Read failures are reported against the relevant audit gate; `release_manifest`
now requires a readable, parseable record rather than existence alone. A valid
record does not imply `status=ready` or waive the remaining release checks.
Evidence is not truncated, rewritten or normalized. The limits do not extend
to referenced artifacts, host ABI manifests, package sources or bundle contents,
and do not authenticate metadata, enforce containment or certify audit-wide
memory, latency or production acceptance.

Installed-package verification checks all seven expected layout fields before
opening any artifact selected by the install manifest: `install_root`,
`launcher`, `command`, `bundle_root`, `bundle_manifest`, `compiler_artifact`
and `host_abi_manifest`. A missing or lexically different path fails the
`install_manifest` gate immediately with `install_layout=false`; verification
does not inspect manifest-selected artifacts in that case. Correct layout alone
is not acceptance: digests, launcher contents, active-host equality, ABI and
package/bundle checks still apply. This is validation ordering, not canonical
path containment, symlink refusal, protection against concurrent replacement,
or a resource/time bound for artifacts at otherwise admitted paths.

Install records must also match current package name/version, command version,
`installed` status, source/harness/asset/model counts in canonical decimal form,
and expected runtime-boundary, release, security, benchmark and load report
references. Missing or altered fields fail acceptance. Details include
`metadata_valid` and failed field names without supplied-value echo. References
are checked as record bindings, not followed as new evidence reads. Metadata
validity alone cannot pass the install gate or waive artifact/runtime checks;
validation never rewrites the record or installs/promotes a package.

Artifact SHA-256 reads now require the opened descriptor to be a regular file;
Unix opens are nonblocking before that check, refusing FIFOs without a writer.
Regular files are still hashed in streaming chunks over exact original bytes,
without a new binary-size limit or UTF-8 requirement. Failures retain the
`unavailable` digest behavior. Generated-launcher comparison uses bounded UTF-8
intake capped at the exact generated script byte length and requires full byte
equality; oversized, truncated, malformed or nonregular launchers fail.
Regular-file symlink targets remain supported. This covers artifact hashing
and launcher comparison, not every bundle/source/ABI read or every filesystem
operation in an audit. It is not containment, a stable snapshot, a physical-I/O
deadline, bounded hashing time for large/growing files, or non-Unix pipe-latency
certification.

Package source fingerprints also stream each input through the regular-file
opener in 64 KiB chunks, including sources, typecheck sets, harnesses, assets,
conditional runtime support, `oox.pkg` and raw host ABI bytes. The existing v1
sorted-path selection, delimiters and final digest computation are unchanged;
binary bytes and regular-file symlink targets remain compatible. Missing,
unreadable or nonregular inputs fail fingerprinting with their path, including
Unix FIFO refusal without waiting for a writer. This avoids whole-file buffers
in the fingerprint reader, not memory use in other parsing/copy/comparison
operations. It adds no file-size/hash-time limit, content normalization,
containment, concurrent-write snapshot or audit-wide resource guarantee.

Installed bytecode and conditional runtime-support equality checks stream both
regular files through fixed 64 KiB buffers. Equality remains exact bytes and EOF,
not just matching hashes or metadata; binary content and regular-file symlinks
remain supported. Asymmetric short reads and interruptions do not create false
mismatches; read errors, content/length differences and nonregular inputs fail
closed. Unix nonblocking opens refuse FIFOs on either side without a writer.
These comparisons no longer allocate whole-file buffers, but still have no
total-byte/time cap, atomic snapshot, containment or non-Unix FIFO-latency
guarantee. Matching fixture/artifact bytes alone do not certify bytecode
semantics or waive any other installed-package acceptance gate.

Persisted compiler input (`build/bytecode/ooxc.oox.ooxbc`) is limited to a regular
UTF-8 file of at most 8 MiB. Built-compiler execution, self-reproduction snapshots,
compiler report commands and package-plan loading share this read policy.
Opened-file metadata and independently capped actual reads both apply; Unix
nonblocking opens refuse FIFOs before a compiler worker starts. Exactly 8 MiB
is only read admission: bytecode validation, exact self-reproduction and existing
execution limits still apply. Invalid input fails without truncating or
regenerating the artifact. Regular-file symlink targets remain compatible.
This is a current host policy limit, not a package setting; larger compiler
artifacts need an intentional policy change. It does not bound worker/VM memory,
generated bytecode, all package artifact reads or physical-I/O latency, and is
not containment, a stable snapshot or non-Unix FIFO-latency certification.

Independent `verify-compiler-artifact` expected package bytecode reads also
require regular UTF-8 files of at most 8 MiB each, checked against opened-file
metadata and independently capped actual bytes. Unix FIFOs refuse without a
writer; regular-file symlinks remain supported. The verifier still performs
compiler self-reproduction and package-plan checks before reading these files,
then requires exact rebuilt bytecode equality. Refusal does not rewrite any
artifact. Exact-limit read admission is not bytecode validity or equality.
This is per-artifact input admission, not aggregate package/VM/generated-output
memory bounds, containment, coherent snapshots or hard physical-I/O deadlines.

Start the app declared by `main` with the `serve_harness` profile:

```sh
./bin/oox serve
```

Compile one source file:

```sh
./bin/oox compile examples/hello.oox
```

Emit bytecode for one source file:

```sh
./bin/oox bytecode examples/hello.oox
```

For a source with imports, `bytecode`, `run`, and `vm` all resolve the same
import graph before producing or executing the entry-point program.

The shared Rust import loader used by explicit source parsing/running and
import-based harness execution opens each source once, validates regular-file
metadata on that descriptor, then reads that same descriptor. Unix opens are
nonblocking, so FIFOs (including ones substituted after path resolution) refuse
without waiting for a writer. Symlinks resolving to regular files remain
supported. Existing defaults stay at 128 active sources in depth, 4,096 unique
sources, 4 MiB per source and 64 MiB aggregate UTF-8 source input. Actual reads
use the smaller of the per-source cap and remaining graph allowance, plus one
overflow probe; excess bytes refuse before parsing. Canonical alias deduplication,
postorder, cycle checks and imported `main` filtering are unchanged. This is
descriptor/type and input-budget admission, not coherent filesystem snapshots,
hostile-parent containment, total AST/process memory, CPU/output or physical-I/O
deadline certification. It does not change the separate package-bound host
collector or grant compiler/provider capabilities. Non-Unix platforms retain
the early path-type precheck as well as descriptor validation; nonblocking open
and FIFO latency guarantees here apply only to Unix.

Run one source file through the bytecode VM path:

```sh
./bin/oox vm examples/hello.oox
```

## Native Manifest Admission

`runtime/native-package-manifest.oox` owns a bounded, executable admission
contract for the package DSL. It emits a version-1 `native-package-admission`
JSON report. A successful report contains `valid: true` and `graph`; rejection
contains `valid: false` and a line diagnostic, with no partial graph. The driver
is a reporting component, so consumers must check `valid`, not just exit status.
It does not replace the default Rust package commands yet.

The graph preserves source order and declared/inferred roles, partitions the
library/compiler core from application/example entries, and records explicit
linked sets and their distinct source inventory. Linked-set members may be
outside the source inventory, matching the existing package link boundary.
Main must be a declared source. Harnesses, assets, model references, package
settings/secrets and ordered profile scopes are retained. The first profile is
selected by default; an explicit active profile must exist. Profile values may
override package values, but duplicate or setting/secret-conflicting keys within
one scope are refused. Secret references are never resolved during admission.

Logical source/harness/set paths must be canonical relative paths with the
proper extension. Assets must be under `media/` or canonical `migrations/*.sql`
paths. This is logical path admission,
not a filesystem containment or executable-race guarantee. Duplicate metadata,
unterminated quotes and adjacent quoted/bare tokens are rejected more strictly
than the legacy Rust loader. Unknown directives fail closed. The older compiler
`package-plan` projection is unchanged and is not this validator.

Limits are 262,144 input characters, 4,096 directives, 4,096 characters per token,
32 profiles and 64 linked sets, within the unchanged native compiler resource
profile. The bucketed key registry uses full exact names for membership;
hash collisions do not collapse declarations. Failed parsing can be followed
by valid parsing on the same instance without mutating a prior graph.

For a trusted native compiler image, report on a manifest without Rust:

```sh
repo=/absolute/path/to/objective-oxide
/trusted/native-image/bin/oox run "$repo/runtime/native-package-manifest-driver.oox" \
  --resource-profile compiler \
  --source native-package-manifest.oox "$repo/runtime/native-package-manifest.oox" \
  --source source-path.oox "$repo/runtime/source-path.oox" \
  --source json-syntax-parser.oox "$repo/runtime/json-syntax-parser.oox" \
  --source json-string-codec.oox "$repo/runtime/json-string-codec.oox" \
  -- --resource-profile compiler --config package.input package.input \
  --source package.input "$PWD/oox.pkg"
```

Only the manifest snapshot is granted to the application. Admission does not
read declared files, execute linked typechecking, expand environment secrets,
hydrate models, build/install a package or establish release authenticity.
Package names, versions and model locators remain metadata, not admitted
filesystem destinations or provider locators; consumers need their own policy.
Those are separate required migration stages. `Json.array:` returns serialized
String text on host, bootstrap VM and native execution. The shared policy now
checks that API directly and verifies retained accessor text is unchanged when
the copied graph is mutated. The driver checks all eight graph array fields via
String operations and bounded `.oox` JSON syntax-parser round-trips. These
checks leave the admission report format unchanged.

The previous return-kind mismatch diagnosis was incorrect: it attempted to
send `encode` to the returned String. No backend change was needed. Native
lowering still rejects general `Json.parse` with `unknown name: Json.parse`;
the driver does not silently use a Rust fallback. JSON materialization remains
a separate runtime feature, not an array-accessor blocker.

Run native optimized/sanitized policy and full-repository admission checks:

```sh
node scripts/native-package-manifest-smoke.mjs /trusted/native-image
```

## Native Source Snapshot Admission

`runtime/native-package-sources.oox` consumes the manifest admission contract
and requires text snapshots for the ordered union of declared and linked-only
sources. Repeated paths across link sets are included once. An `--asset` grant,
an ambient file or a manifest declaration alone cannot satisfy a source snapshot.
All required text grants are checked before hashing; source and aggregate byte
limits are checked before returning an inventory. Rejection returns a diagnostic
without hashes or a partial inventory. Snapshot loading itself is performed by
the runtime at grant admission, not deferred by this language-level check.

Successful version-1 `native-package-source-admission` reports contain an
inventory with original-manifest SHA-256, ordered paths, byte lengths, content
SHA-256 values, source count and total bytes. `inventorySha256` binds canonical
UTF-8-key-ordered JSON of that inventory, including its kind/version. Changes
to source bytes or even manifest comments change the binding. These are measured
digests, not comparison against an authenticated trust root or a signed release.
Empty source snapshots are admitted as data; their code is not validated here.

Limits are 255 distinct sources (leaving one of the runtime's 256 grants for
the manifest), one MiB per source and four MiB aggregate source bytes. Existing
runtime ceilings are unchanged and still apply to all granted files, including
unrelated inputs. The manifest's declaration budgets remain in force. No
dependency, harness, asset, secret or model provider is implicitly granted.

Build the native reporting component through a trusted compiler image:

```sh
repo=/absolute/path/to/objective-oxide
/trusted/native-image/bin/oox build "$repo/runtime/native-package-sources-driver.oox" /new/source-admission \
  --resource-profile compiler \
  --source native-package-sources.oox "$repo/runtime/native-package-sources.oox" \
  --source native-package-manifest.oox "$repo/runtime/native-package-manifest.oox" \
  --source source-path.oox "$repo/runtime/source-path.oox" \
  --source json-syntax-parser.oox "$repo/runtime/json-syntax-parser.oox" \
  --source json-string-codec.oox "$repo/runtime/json-string-codec.oox"
```

The driver requires `package.operation` to be `plan` or `admit`. `plan` returns
the declaration graph so the issuer can enumerate required paths; it does not
admit source snapshots. For `admit`, grant every inventory source by its exact
logical path, in addition to the manifest. Check report `valid`, not just status.

```sh
/new/source-admission/program --resource-profile compiler \
  --config package.operation plan --config package.input package.input \
  --source package.input "$PWD/oox.pkg"
```

Run actual optimized/sanitized source-admission and independent hash checks:

```sh
node scripts/native-package-sources-smoke.mjs /trusted/native-image
```

This stage does not validate import edges/cycles, linked symbols, source syntax,
native package build/test/install or production readiness. Those remain required
before default Rust removal. A prior inventory remains unchanged after parser
reuse or rejection.

## Manifest Shape

```text
name "objective-oxide"
version "0.1.0"

main "examples/local-llm.oox"
harness "harnesses/core.ooxh"
serve_harness "harnesses/local-vision.ooxh"
active_profile "local"

profile "local"
set server.max_request_bytes "16777216"
set server.read_timeout_ms "15000"
set server.write_timeout_ms "60000"
set media.max_bytes "12582912"
set model.fetch_on_startup "embed"
set jobs.max_active "2"
set jobs.recover_on_startup "true"
secret model.endpoint "OOX_MODEL_ENDPOINT"

library "stdlib/core.oox"
library "stdlib/json.oox"
library "stdlib/streams.oox"
library "stdlib/jobs.oox"
library "stdlib/cluster.oox"
library "stdlib/security.oox"
library "stdlib/devtools.oox"
compiler "compiler/ooxc.oox"
example "examples/hello.oox"

typecheck_set "examples/cross-file-shared.oox" "examples/cross-file-main.oox"

model "vision" "ollama://llava:13b"
model "image" "diffusion://onnx/models/sdxl"
model "embed" "embedding://ollama/nomic-embed-text"
```

## Source Roles And Link Boundaries

`library` declares reusable package code. `compiler` declares language tooling.
`application` declares a runnable application entry source. `example` declares
an independently runnable sample. The older `source` directive remains
supported and receives an inferred role, but new package files should declare a
role explicitly.

`typecheck_set` is an explicit link boundary. Files inside a set are type-checked
together and can resolve declarations from one another. A package build always
checks the complete library and compiler core together; examples and
applications are independent unless they are included in a `typecheck_set`.

Source files can state a direct dependency with an import declaration:

```text
import "cross-file-shared.oox";
```

Import paths are relative to the importing file. They must resolve to a file
declared in the current package or linked typecheck set. Import cycles and paths
outside that boundary are rejected.

## Profiles And Secrets

`profile` starts a named configuration profile. `active_profile` selects which
profile is loaded by package commands that run the app. `set` writes a plain
configuration value. `secret` maps a config key to an environment variable name;
if the variable is present, its value is loaded into the private binding snapshot.
Use `Secret.require` for explicit access, not `Config.get`. A missing declared
binding remains declared (`Secret.bound` is true) but cannot be required.

Current server settings:

- `server.max_request_bytes`: maximum HTTP request size.
- `server.read_timeout_ms`: maximum time allowed to receive one HTTP request.
- `server.write_timeout_ms`: maximum time allowed for a client to receive a response.
- `media.max_bytes`: maximum decoded media upload size.
- `model.endpoint`: local model endpoint for `ollama://` dependencies.
- `model.<name>.digest`: optional SHA-256 pin for an `ollama://` or
  `embedding://ollama/` dependency. Startup hydration and model use reject a
  locally installed model whose digest does not match.

Ollama registry responses used for model availability and digest pins must be
complete unique-key JSON objects with a `models` array and no provider `error`
field. Entries must be objects; present `name` and `model` identities must be
strings. Duplicate JSON keys anywhere, malformed/trailing documents and invalid
identity types are refused. All entries matching the requested name or its
existing default `:latest` alias are checked: normalized matching digests must
agree. Identical duplicate entries remain accepted, but conflicting digests or
missing/invalid digests on any matching entry fail regardless of entry order.
Unrelated entries' digests are not validated. This validates registry declarations,
not provider authentication, downloaded weight bytes or cache freshness.

Security audit checks each declared model alias against its effective
`model.<name>` runtime setting, including defaults, active-profile settings and
the serving harness overlay. A declaration alone does not create a runtime
binding. Missing or unsupported bindings fail without echoing dependency values.
For an active `production` profile, declared aliases whose effective dependency
uses `ollama://` or `embedding://ollama/` must provide a valid
`model.<name>.digest` pin. Pins for undeclared aliases, unsupported schemes or
diffusion models fail. Invalid pin keys are sorted and deduplicated in evidence.
This checks declared aliases only, not dynamically selected dependencies or
provider availability/authenticity; it executes no model or harness checks.
- `model.fetch_on_startup`: comma-separated model names, `all`, `true`, or
  `false`. Selected models are checked and fetched before app startup.
- `jobs.max_active`: maximum pending or running worker jobs.
- `jobs.recover_on_startup`: when `true`, interrupted `running` jobs are marked
  failed before app startup.
- `jobs.stream_timeout_ms`: maximum job event stream window.
- `jobs.stream_heartbeat_ms`: heartbeat interval for open job event streams.
- `jobs.image_timeout_ms`: maximum runtime for one ONNX image-generation
  worker before it is stopped and marked failed.
- `jobs.retention_ms`: age after which terminal job registry files are removed.
- `jobs.progress_retention_ms`: age after which orphan progress files are
  removed.
- `jobs.list_limit`: default maximum jobs returned by `GET /jobs`.
- `jobs.list_max_limit`: maximum accepted `limit` for job list requests.
- `load.target`: HTTP origin with an explicit port in `1..=65535`, used by
  `./bin/oox load-test`; bare `host:port` retains its HTTP shorthand.
- `load.paths`: comma-separated request paths used by `./bin/oox load-test`,
  at most 128 nonempty entries and 4096 UTF-8 bytes per normalized path.
- `load.requests`: unsigned ASCII decimal requests per path in `1..=10000`;
  the complete schedule must also contain at most 10000 requests.
- `load.timeout_ms`: unsigned ASCII decimal request-phase allowance in
  `1..=300000` milliseconds; omitted values default to 60000 (60 seconds).
- `database.primary`: application database locator, typically loaded with a
  `secret` directive such as `secret database.primary "OOX_DATABASE_URL"`.

Load-test generation and release audit share structured target validation.
The default remains `http://127.0.0.1:3000`. A single optional trailing slash
is allowed. Bracketed IPv6 authorities are validated and stored without brackets,
then formatted exactly once for HTTP requests. ASCII host spelling (including
existing underscore support) is retained. Userinfo, non-HTTP schemes, zero/
missing/malformed ports, non-root paths, repeated trailing slashes, queries,
fragments, backslashes, whitespace/control characters and IPv6 zone identifiers
are rejected. Bare unbracketed IPv6 is not an accepted origin spelling.
Refusal occurs before load-report creation, fingerprinting or requests, and its
diagnostic omits the supplied target. Audit rejects invalid-target evidence
without rewriting it. This is syntax/transport agreement, not DNS validation,
address authorization, HTTPS support or protection against DNS rebinding.
Loopback producer/audit tests run on IPv4 and on IPv6 when available; unavailable
IPv6 is reported by the test rather than counted as native/platform acceptance.

Load-test generation and release audit share the same bounded schedule parser.
Missing `load.requests` still defaults to ten. Explicit zero, empty, signed,
whitespace/nondecimal, overflowing or excessive counts now fail rather than
silently scheduling ten requests. Leading zeros remain accepted. Path entries
retain trimming, missing-slash normalization, declaration order and duplicates;
an omitted or all-empty list still defaults to `/health`. ASCII whitespace/control
bytes and fragment markers inside normalized paths are rejected using
the same rule as the request helper. Path length includes the inserted slash,
and duplicate entries count toward both path and total-work limits.
Invalid schedules fail before load-report directory creation, fingerprinting
or network requests. Audit refuses their evidence without rewriting it. The
preflight also reserves 512 bytes for headers/TOTAL and 128 numeric/delimiter bytes
per row, plus exact path bytes times requests, using checked arithmetic. A
conservative estimate exceeding the existing 8 MiB CSV read allowance is refused
up front; a long-path schedule may therefore have a lower request limit. The
estimate bounds produced report size, not elapsed runtime or all job memory.
These are host work limits, not measured performance, target authorization, a
job-wide deadline, cancellation or installed/native acceptance. Per-request transport
limits remain separate; an allowed schedule can still take substantial time.

The request phase starts after configuration, fingerprinting and report-header
preparation. Before every request, the client grants only the lesser of five
seconds and the remaining phase allowance. Exhaustion stops scheduling further
requests. One response-completion clock snapshot supplies both recorded timing
and the phase check; a late response cannot become a successful row. An expired
run exits nonzero, prints `load-test incomplete`, and writes CSV with only
attempted rows and an actual-attempt TOTAL, never fabricated unattempted rows.
Incomplete/failed schedules remain unacceptable to release audit. Even complete
successful evidence must have a recorded request-time sum strictly below the
configured allowance. This sum omits inter-request overhead and is not an
authenticated wall-clock attestation.
Invalid explicit timeouts fail before report creation or requests, rather than
silently defaulting. Leading zeros are accepted. The SDK receives the remaining
allowance, but this is not a guarantee of interrupting OS/DNS/physical I/O.
Setup/fingerprinting and report publication are outside this phase budget; it is
not a hard whole-command deadline or measured production latency acceptance.

Load generation and release validation share an 8 MiB inclusive response-byte
ceiling and five-second per-request time ceiling. Before a returned result can
become a successful CSV row, the producer rechecks its entire recorded call
interval against that request's granted budget, including caller/return overhead.
Release audit requires every successful row to record at most 8388608 response
bytes and strictly fewer than 5000000 microseconds, in addition to the existing
complete schedule, successful status, digest, totals and request-phase checks.
Elapsed microseconds are rounded down, so zero remains valid; decimal leading
zeros retain their existing support. The five-second ceiling is per row, not
the TOTAL: multiple valid requests can sum above it within the phase allowance.
These necessary producer-policy checks do not authenticate measurements, prove
physical interruption or certify production throughput/latency acceptance.

Benchmark, load, security, staging, symbol-index, LSP metadata, runtime-boundary,
release-manifest and install-manifest
producers publish complete bytes
through an exclusively created temporary file in the destination directory.
They write and sync the file, close it, then rename it over the destination;
ordinary readers retain either the old inode or the complete replacement.
Existing symlink/nonregular leaves and, on Unix, multiply linked leaves are
refused before staging and checked again before rename. Normal error paths
attempt temporary-file cleanup and leave the previous report intact when
publication fails. Unix staging files request mode 0600, subject to umask;
replacement does not preserve the old inode's mode, owner, ACLs or attributes.
This is scoped to these nine producers, not all generated outputs. Symbol and
LSP metadata are independent publications, not a paired transaction; refusal
does not follow unsafe destination leaves or overwrite an existing report.
The parent directory must be trusted. It is not pinned against substitution,
and the final check/rename is not a hostile-filesystem race guarantee. There is
no directory fsync, power-loss/crash durability certification, orphan cleanup
after abrupt termination, concurrent-writer ordering or output I/O deadline.
Complete publication is not evidence authenticity or release acceptance.

The load client counts response bytes through a fixed 64 KiB read buffer rather
than retaining the complete body just to measure it. The SDK's existing body
limit/framing checks and whole-request deadline remain required. Counting retries
interrupted reads, accumulates short reads and consumes at most the allowance
plus one overflow-probe byte from its reader. Exact-limit input must still reach
valid EOF; read/framing errors are not converted to successful counts. Oversized
bodies fail without draining the remainder. Binary counts, decoded chunk framing,
zero-length bodies, statuses and redirect refusal retain their existing behavior.
This removes the counter's body-sized allocation, not SDK buffering/socket
prefetch, all-process memory, physical-I/O latency or a whole-load-job deadline.
Loopback CLI tests verify that real fixed-length/chunked binary counts produce
source-bound audit-valid evidence, not production performance acceptance.

Guarded worker admission, claim, cancellation, progress and completion use a
bounded 5000-ms in-process mutex wait instead of an unbounded wait. Contention
errors propagate before the caller's guarded state changes; worker completion
retains its existing failure-flag behavior, so unfinished state may require
recovery. The separate admission-file-lock wait retains its own 5000-ms budget.
These are per-lock contention budgets, not a combined operation deadline or
cancellation of the lock owner/filesystem I/O. No automatic retry is introduced.

Runtime interrupted-job recovery and registry cleanup use the same process-then-
file admission locks for their entire scan, mutations, cache maintenance and
next-ID refresh. Lock acquisition failure returns before maintenance starts.
Cooperating worker transitions cannot interleave with these operations, but this
does not identify live worker ownership: run recovery only after the relevant
workers have stopped, including workers in other processes sharing the store.
Maintenance is not transactional and can hold the lock during filesystem I/O.
External writers and non-worker ID allocation are not covered by this guarantee.

The bootstrap job registry admits at most 8 MiB of aggregate raw JSON per
enumeration, including whitespace and unknown fields. Listings, summaries,
startup recovery and worker-capacity checks fail rather than use partial data
when that budget is exceeded. `jobs.list_limit` and `jobs.list_max_limit` bound
returned rows, not this full-store scan. Direct job reads keep their separate
8-MiB per-record limit. Terminal retention processes records individually and
can reduce an over-budget store; it does not discard active jobs to regain
capacity. Oversized active state requires explicit operator repair.

Source-runtime `Job.start` also holds the process/file admission locks across
persisted-ID discovery and job publication. A stale runtime counter cannot
overwrite a job started by another cooperating runtime. Manual starts are not
checked against `jobs.max_active`; their active records still count when a
worker admission checks capacity.
Bytecode manual jobs remain VM-local and non-durable. Synchronous image/delegate
jobs and external writers are not covered by this manual-start guarantee.

Source-runtime callback registration (`[job onComplete: handler]`) reloads the
durable record under these locks and checks the handle's generation. It updates
the callback and timestamp without reverting a worker's current status,
progress or result. Missing, replaced and unreadable records return errors
instead of being recreated or overwritten. Registration itself does not invoke
the callback. This is not a callback replay or exactly-once delivery guarantee;
bytecode callback references remain VM-local.

Source `[job finish: result]` uses the same locks to reload and verify the current
generation before completing a pending/running job. Missing, replaced, corrupt
and already-terminal records are refused without publication or callback
invocation. Success sets progress to 100 and stage to `finished`, preserves the
latest callback, and releases both locks before invoking it. Callback errors are
post-commit errors, not rollback; a repeated source finish is refused and does
not replay the callback. This is not an exactly-once delivery protocol. Existing
VM-local manual completion semantics are unchanged.

Durable bytecode model-job handles retain their admitted generation. Registry
refresh and `Job.await` refuse missing/replaced durable records rather than
import another job's state or deliver its result through the original callback.
Durable VM cancellation rechecks that generation under the admission locks,
including replacement after refresh. Restoring the original generation allows
normal refresh/cancellation again. This internal metadata adds no public JSON
field; direct VM message getters are still local snapshots, and VM-local manual
jobs do not become durable. Source `Job.cancel(id)` still addresses the current
record by ID and caches its committed cancellation without a second disk write.

Enumeration and persisted-ID discovery also admit at most 4096 directory entries
per scan, counting every entry including unrelated files, `.admission.lock`
and staging files. This is not a 4096-job capacity guarantee. Overflow returns
an error rather than partial records or a partial next ID; no files are deleted
automatically to regain capacity. Constructor scan failures install a refused-ID
sentinel, as with other scan errors. Retention remains independent of this entry
budget so eligible terminal records can still be cleaned up; unrelated files
require operator repair. These limits do not bound filesystem latency or total
RSS, and cleanup iteration itself is not entry-budgeted.

Built-in `GET /jobs`, `GET /jobs/summary` and `GET /jobs/<id>` return HTTP 503
with the generic JSON error `job registry unavailable` for store read/parse or
scan-budget failures. They do not expose filesystem paths or parser diagnostics.
A genuinely unknown ID still returns 404; invalid IDs and status filters retain
their 400 responses. A cached record may still satisfy a genuinely missing
file, but cannot hide an explicit store read error. Repair restores normal
responses without a server restart. Successful job payload visibility is unchanged.

`GET /jobs/<id>/events` also checks the initial persisted read before committing
stream headers; read/parse failures return the same redacted 503 JSON. Missing
jobs retain the existing HTTP 200 unknown-job NDJSON record, and invalid IDs
remain 400. Each polling iteration emits and tests termination from one state
snapshot, so a later read cannot stop the stream before emitting that later
terminal state. After headers, later read failures still close the stream;
timeouts, disconnects or concurrent deletion can also end it without a terminal
event. This is not acknowledged or exactly-once delivery.

An event stream binds to the generation from its first durable read. A later
different generation at the same ID produces a final redacted
`{"error":"job generation changed"}` record and closes the stream without
emitting replacement fields, even if the public snapshots would be identical.
HTTP status cannot change after headers. Replacement before the first stream
read is not bound to preflight; reconnecting starts a new observation. Same-
generation/legacy identity reuse is not detected. This adds no authorization,
durable lease, replay or terminal-event acknowledgement guarantee.

The authenticated `GET /metrics` endpoint returns HTTP 503 with the generic JSON
error `job registry unavailable` when active-job accounting fails, rather than
publishing a successful zero-job gauge. No partial Prometheus payload or store
path is returned on that failure. Monitors must treat it as a failed scrape,
not an empty queue. Successful scrapes retain their existing metrics format;
repairing the store restores them without restarting the server. Application
health routes are independent of this diagnostics failure.

Model dependency schemes currently supported by the package runtime:

- `ollama://model-name`: local text and vision model.
- `diffusion://onnx/model-path`: app-owned local ONNX diffusion image model.
- `embedding://ollama/model-name`: local embedding model.

Database locators supported by the runtime:

- `sqlite://path/to/app.sqlite`: local SQLite database.
- `postgres://...` or `postgresql://...`: PostgreSQL database connection.

Use `Database.open(locator)` with parameterized `execute:parameters:` and
`query:parameters:` calls. See `docs/databases.md` for examples.

Image generation can also be run as a job:

```text
let job = [model generateJob: "a happy puppy" delegate: logger];
```

The delegate receives `imageJobStarted:`, `imageJobProgress:stage:`, and
`imageJobFinished:status:` messages.

This delegate path is synchronous but now admits and claims a durable job before
the started callback. It enforces `jobs.max_active`, applies
`jobs.image_timeout_ms` through the supervised job backend, and publishes the
result with generation checks. Delegates run outside admission locks and may
inspect/cancel their job or start another one. Cancellation/replacement or a
failed result commit returns an error without a false finished notification.
A cancellation observed after a callback also stops subsequent progress
callbacks and prevents backend execution.
Pre-generation callback errors attempt a failed-state commit; final callback
errors are post-commit errors and do not overwrite the model result. Lock/storage
failure can still leave pending/running work needing explicit operator repair.
This does not add asynchronous execution, durable callback replay or a lease.

Generated PNG output reads use regular-file descriptor admission. Unix opens
refuse final-component symlinks and avoid blocking on a substituted FIFO before
the descriptor type check. Existing encoded-byte limits and PNG validation
remain in force for synchronous and background image consumers. This does not
protect parent-directory identity, hard links or same-inode writes, authenticate
the image's provenance, or make artifact cleanup atomic. Other platforms do not
inherit the Unix open-flag guarantee merely from descriptor validation.

Local app tools can be registered and invoked from Objective Oxide:

```text
let tool = Tool.register("uppercase", uppercase);
println([tool invoke: "objective oxide"]);
```

Remote tools use the same invocation protocol and require an explicit
`network.allowed_hosts` entry for their exact `host:port` address:

```text
let tool = Tool.registerRemote("catalog", "catalog.internal:8080", "/tool");
println([tool invoke: "find a red jacket"]);
```

Services can advertise peers for multi-server apps:

```text
let peer = Service.advertise("vision", "127.0.0.1:3000");
println(Service.registry());
println(Service.check("vision"));
let worker = Service.route("first-healthy");
println([peer health]);
println([worker send: "/sync" body: "{}" retries: 2]);
```

Peer records persist across app restarts and include `name`, `address`,
`createdAt`, `updatedAt`, cached health fields, and routing metadata. Served
apps also expose `GET /peers`.

An unsuccessful initial peer-registry load is not treated as a valid empty
registry. Valid `Service` operations retry a complete bounded load and fail if
it still cannot be read; advertisement cannot silently publish into that failed
initial state. Authenticated `/peers` and `/peers/health` return a generic HTTP
503 `peer registry unavailable` until loading succeeds. Repairing the store
allows the next peer operation to reload it without restarting. Unrelated app
routes remain available, and diagnostics authentication still precedes loading.
A successfully loaded registry retains existing cache semantics: this is not
continuous disk revalidation or multi-process registry coherence.

Authenticated `GET /peers/health` refreshes and persists cached health. A
publication failure returns a generic HTTP 503 `peer health refresh unavailable`
error instead of a successful registry payload, and clears that peer's in-memory
healthy flag. Healthy-only routing then excludes it until a successful refresh.
The refresh stops at the first publication failure; earlier updates are not
rolled back. HTTP 200 means refresh processing succeeded, not that every peer
is healthy. The failed write cannot durably quarantine the old record, so a
restart may reload its prior health state. The unfiltered `first` policy remains
unfiltered, and successful repair permits refresh without restarting.

The `first-healthy` and `round-robin` policies require a healthy sample with a
positive `lastHealthAt` no later than the current wall clock, and age at most
`server.peer_health_ttl_ms` (inclusive). Future-dated samples are ineligible,
including after a clock rollback, until refreshed or the clock catches up.
Large valid TTL settings are compared without narrowing to signed timestamps.
The unfiltered `first` policy still selects by existing ordering without a
freshness requirement; these checks do not authenticate persisted health data.

Persisted peer records must be complete unique-key JSON objects. `name` and
`address` are required top-level strings and retain the existing identity/address
validation. Present timestamps/status values must be signed 64-bit integers,
`healthy` must be boolean and `lastError` must be a string. Legacy absent optional
fields retain their modification-time/zero/false/empty-string defaults; malformed
present values no longer silently become defaults. Extra fields remain allowed,
but duplicate keys anywhere, nested-only identities and trailing/malformed JSON
are refused. Persisted and registry-output `lastError` strings round-trip JSON
controls and Unicode. Reads now use the existing 8-MiB string-composition ceiling
with a one-byte oversize probe, before UTF-8 decoding and JSON parsing. An exact
8-MiB valid document is accepted; larger records are refused. Stable symlink
entries (including dangling links), directories and FIFOs are rejected by entry
metadata before open; the opened handle must also report a regular file. Missing
paths remain absent. These checks do not guarantee race-free no-follow opens or
parent-directory confinement: entries can change between metadata lookup and
open, and a raced FIFO can still block. Registry admission now requires each
lowercase `.json` filename to equal the lowercase hexadecimal encoding of the
stored validated name plus `.json`, exactly as generated by `save_peer`. Alias,
wrong-name and uppercase-hex filenames are refused rather than allowing repeated
stored names to overwrite each other in directory iteration order. Standalone
record decoding still accepts arbitrary paths; filename binding is enforced at
the registry boundary. Missing registry directories remain empty; other directory
read errors are returned by the loader. The existing runtime constructor still
defaults to an empty registry when loading fails, without a new startup diagnostic.
No noncanonical files are renamed or migrated. Peer saves now reject serialized
records larger than the reader's 8-MiB ceiling before filesystem mutation, write
a fresh hidden `.tmp` file in the same directory with `create_new`, then rename
it over the canonical path. They reuse the owned-staging publisher used by jobs.
This avoids truncating the published record and replaces a stable destination
symlink instead of writing through it. Failed publication cleans owned staging;
pre-existing staging is neither overwritten nor removed. Temporary files are not
registry records. Visibility is governed by filesystem rename semantics; existing
open readers retain their previous inode on the tested Unix host. This does not
add fsync/crash durability, multi-writer ordering, parent/staging race protection,
preservation of old inode metadata or a serialization peak-memory bound. A process
crash can leave ignored staging files. Authentication, trusted health evidence
and cross-process locking remain separate gates.

Persisted registry loading now has fixed whole-scan limits: 1024 directory entries
and 8 MiB of aggregate raw JSON record bytes. Every enumerated entry counts,
including ignored extensions and staging files. Successful JSON reads charge
actual UTF-8 bytes, including whitespace and unknown metadata, not character
counts or cached file sizes. Each read is capped by the smaller of its per-record
ceiling and the remaining total budget, plus one rejection-probe byte. Exceeding
either limit returns an error with no partial registry. These limits apply to
restoration, not `Service.advertise` or concurrent saves; they are not RSS or
wall-clock guarantees. Existing oversized stores may now restore as empty under
the constructor's unchanged error fallback. No files are automatically deleted
or migrated; aggregate live-registry admission and startup diagnostics remain open.

Distributed job delegates can observe peer routing:

```text
[peer routeJob: "image-generation" body: "{}" retries: 2 delegate: logger];
```

Docs and release manifests record secret references by environment variable
name, not by secret value.

`build` writes first-stage IR files to:

```text
build/oox-ir/
```

It also writes bytecode artifacts to:

```text
build/bytecode/
```

Package symbol indexes are written to:

```text
build/symbols/<name>-<version>.symbols.json
```

`install` writes a local install image to:

```text
build/install/<name>-<version>/
```

Each install image includes a manifest at:

```text
build/install/<name>-<version>/manifest.txt
```

Runtime boundary metadata is written to:

```text
build/runtime-boundary/<name>-<version>.boundary
```

`security-audit` writes a release security report to:

```text
build/security/<name>-<version>.security
```

Security text and CSV detail fields encode control characters (including ESC)
and Unicode line/paragraph separators as `\u{hex}`, and double literal
backslashes. Text emits one result line per check; CSV retains three columns
per row and its existing comma-to-semicolon detail mapping. Printable Unicode,
status/count/exit semantics and ordinary details are unchanged. The shared row
encoder is also used for release validation: older rows requiring escaping
that do not match this canonical encoding are refused, not normalized into
acceptance. This does not authenticate reports or waive any evidence gate.
Invalid outbound-host diagnostics give only the rejected-entry count, never
the supplied values; the allowed-host grammar and empty-entry policy are unchanged.
Invalid environment-backed secret-reference diagnostics likewise report only
the rejected-reference count, never the supplied reference values. Validation
still covers the package and all profiles, including inactive profiles, with
the existing uppercase/digit/underscore grammar. Valid-reference counts and
the no-reference warning are unchanged. This does not prove that a referenced
environment variable is present, a credential is valid or a provider is authorized.
Existing logs and archived reports are not scrubbed by this change.
When provider checkout is configured, `payment.provider` requires an effective
private `payment.provider_secret` binding from the existing configuration
resolver. A declaration in an inactive profile does not qualify; an active
plain-setting override that removes the base private binding also fails.
This is a binding-declaration check: missing environment values remain marked
as private bindings, and a pass explicitly does not verify value availability,
credential validity or provider authorization. No provider request is made.
Payment endpoint, checkout-origin and provider-name audit values follow the
runtime's private-first lookup rule. A private missing-value marker blocks a
public setting/harness shadow. A declared private endpoint or origin is treated
as configured even when unresolved, so it fails configuration validation rather
than receiving a disabled-checkout pass. Diagnostics name keys, not values.

This makes Objective Oxide behave like a project, not just a set of individual
example files.
