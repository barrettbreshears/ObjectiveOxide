# Generated Native Execution

### Compiler output and application providers

The generated C uses `JF(label)` for a conditional jump and `SF(index)`
for a field store. Both retain the preceding instruction tick. The jump
still pops and checks a boolean. The store pops the receiver before its
value, then calls the same checked field setter. Sharing these repeated
sequences keeps the self-hosted compiler's C output within the 2 MiB
compiler profile limit.

The [application audit](native-applications.md) supplies explicit local
adapters for 16 examples. The backend checks each allowed static call
against declared capabilities and arity. An executable that requires an
adapter refuses to start without one. See the [provider fixture
boundaries](providers/README.md#native-application-fixtures) for the
operations exercised and the remaining production work.

### Native JSON Document Parsing (2026-10-30)

Public `Json.parse` now supports all JSON roots with strict document/Unicode
validation, exact integer storage, provider-compatible numeric normalization and
GC-rooted construction. Process Json argument schemas are validated before
allocation, source-handle duplication and launch. See
[the parser and numeric contract](native-json-number-normalization.md) for tests,
unchanged resource bounds and remaining ScalarVm/platform qualification gaps.

Explicit immutable artifact input grants and the production compiler body entry
are documented in [Native Artifact Inputs](native-artifact-inputs.md). Ordinary
source grants retain their shared bound, and output grants remain write-only.

### Staged Compiler Execution Contract (2026-10-29)

`oox-staged-compiler.oox` is a native staged frontend for `bytecode`, `compile`
(default) and `lower`. Source modes use the `project` directory grant and logical
`compiler.input`; `lower` reads the explicitly granted `native.input` bytecode.
The frontend imports the captured compiler and `NativeCompilerBackend`, not the
C backend implementation. Other command modes are explicitly refused.

For C output, the caller must bind:

- `--output compiler.lowering.bytecode WORK/compiler-input.ooxbc`;
- `--execute compiler.lowering.backend TRUSTED_STAGED_BACKEND`;
- `--execute-directory compiler.lowering.work WORK`.

`WORK` is caller-owned scratch space; the native output primitive atomically
publishes mode-0600 bytes. Only acknowledged file/directory synchronization
(publication result 1) permits execution. The child receives a fixed compiler
resource profile, `native.input=compiler-input.ooxbc` and one matching source
grant, relative to its descriptor-bound working directory. Its fixed argument
layout includes `native.expected_sha256`, computed from the frontend's immutable
bytecode. The trusted executable must be compiled from
`runtime/native-staged-backend.oox`; the legacy driver is not interchangeable.
That backend verifies the exact input digest before lowering, so a substituted
execution directory cannot silently change the bytecode. Executable identity
must still be bound by the caller/image verifier. The child gets no inherited
environment or dynamically constructed command. Existing 8 MiB byte/input and
publication limits apply; child output is bounded to 2 MiB. Deadlines must be
canonical positive integers at most 170000 ms (`compiler.backend.timeout`,
default 170000); collector limits retain their existing meanings.

Cancellation, timeout, signal, nonzero exit, stderr, invalid C prefix or invalid
LF framing refuse the result. Private child diagnostics are not echoed. Exactly
one transport newline is removed before the frontend's own `println`, preserving
complete C-output parity. There is no compiler install, executable publication,
application execution or native-image export in this contract.

The smoke verifies normal and ASan/UBSan component behavior, including a bytecode
metadata fixture above 4 MiB. It also requires exact captured self-reproduction
of the staged frontend. That required gate currently refuses the unchanged
instruction budget in both variants, so the command exits nonzero despite its
50 passing component checks. Do not use those checks as default-command/image,
Linux, physical-resource or production acceptance. Current scoped evidence is
`build/verification/staged-compiler.json`.

### Bounded Cursor Advancement (2026-10-29)

Generated token cursors implement `advance:` with one Number argument, EOF
clamping and an actual-consumption result. Each consumed record and scanned byte
is charged to the existing native resource profile. Source cursors reject the
selector; ordinary object methods remain independent. Normal and ASan/UBSan
fixtures cover retained views, borrowed state, collection, invalid calls and
instruction exhaustion. The scalar and bootstrap VMs implement the same contract.

The compiler uses this primitive for validation alignment only. Updated local
compiler/backend C references reproduce exactly, and the fresh 20-stage bootstrap
passes. The combined captured-input command remains a failed private admission
probe, not a promoted entry or image. See `build/verification/cursor-advance.json`
and the current production-readiness checkpoint; resource limits are unchanged.

### Captured Compiler Entry (2026-10-29)

The additive `oox-captured-compiler.oox` entry now passes complete legacy-output
comparisons normally and under ASan/UBSan, including the actual compiler source
with only a directory grant. Its token/debug inputs come from immutable admitted
captures. The syntax checker produces a separate compiler-compatible projection;
there is no second lexer pass or file-backed fallback. The program and compiler
artifacts match the local package build, and the compiler reproduces itself
exactly before native lowering. Resource profiles remain unchanged.

See [Native Source Collection](native-source-imports.md) for publication/order
contracts and remaining migration work. Existing native command/image selection
and the default Rust host are not yet routed through this entry. This local
component acceptance does not establish Linux, deployment or production readiness.
Both current-source 20-stage bootstraps pass after local C-reference regeneration;
see `build/verification/captured-compiler.json` for source-bound evidence and the
remaining release failures.

### Native Source Collector

`oox-source-collector.oox` now uses the existing descriptor-bound capture provider
and `.oox` graph policy to collect real filesystem sources without Rust I/O or
parser fallback. A raw-source `.oox` lexer/parser admits each whole parent before
following its imports; exact logical paths deduplicate and immutable records
publish in dependency postorder. Normal and ASan/UBSan C-seeded checks include
the actual compiler source. See [Native Source Collection](native-source-imports.md)
and `build/verification/native-source-collector.json` for limits and evidence.

The compiler's token/debug paths have not yet been changed to consume those
snapshots. This component does not remove the default Rust host, establish
current Linux/physical-resource acceptance, or complete production readiness.
Older checkpoint counts below are historical, not current collector acceptance.

### Static ASCII Constants

After full Json string decoding, eligible ASCII constants of every length now
use immutable static C bytes instead of allocating an arena copy. Existing raw
Unicode/slash-escape, trigraph and DEL exclusions still use the numeric-scalar
fallback, as do non-ASCII values. Lengths include embedded data, not a C-string
terminator. Exact `no_cr` metadata comes from the decoded text; conservatively
clearing it on all short constants disabled existing token-cursor fast paths.
No string, arena, instruction, deadline or output ceiling changes, and all
existing GC root scans/mark calls remain in place.

Paired old/new tests execute 19 valid literal cases in normal and ASan/UBSan
builds after 5,000 ordinary Json allocations, checking bytes, ownership and CR
metadata through real collection. Malformed strings still refuse. Callback GC
fault injection now explicitly allocates owned names: immutable static names
correctly survive without tracing and cannot prove an owned-name tracing bug.

### Current Process Execution Gate

Children now wait on a private socket before any setup or exec. The parent must
verify the child process group before releasing the token; unknown groups refuse
even after `EACCES`/`ESRCH`. Unsupported SIGCHLD reapers refuse before fork, and
cleanup targets the group plus its owned unreaped leader. See
`docs/native-process.md` for exact cancellation, deadline and release-point
semantics. Focused normal/sanitizer fixtures and the current selected library
suite pass; the earlier 395-marker failure's exact errno remains unknown.
Historical process-postcondition descriptions below do not describe the current
admission rule. Current evidence is `build/verification/process-exec-gate.json`;
combined-entry diagnostic headroom is 269,734 instructions, not scalability or
production acceptance. Native filesystem imports, default Rust-host removal
and current Linux/physical-resource acceptance remain open.

### Descriptor-Bound Source Capture

`Directory.captureSource(root: String, relative: String) -> Json` is native-only.
`Directory.captureSourceBounded(root: String, relative: String, maxBytes: Number)`
returns the same Json snapshot under an explicit per-call UTF-8 byte allowance.
Grant content authority explicitly with `--source-directory KEY DIRECTORY` after
the launcher's `--` application separator. The result contains UTF-8 `text`,
its exact `bytes` count and `identity` (`device:inode`), all from the same open
file descriptor. Rust source execution and the bootstrap VM refuse this call;
they do not provide a fallback. Existing `--directory-read` metadata grants and
ordinary `--source` snapshots do not authorize directory content reads.

Each root is opened once with directory/no-follow/close-on-exec flags and retained
until exit. Root replacement after admission does not redirect reads. The final
root locator cannot be a symlink or carry a trailing slash (except `/` itself);
ancestor components of the explicitly supplied root locator may resolve normally.
Relative paths follow strict SourcePath rules: no absolute paths, dot/empty
components, backslashes, colons or controls. Component traversal is descriptor-
relative with no-follow on every component; symlinks, directories, FIFOs and
other nonregular final entries refuse. Hard links retain their shared identity.

Limits are 32 root grants, 4,096 capture results (including repeats), and
16,384 relative-path bytes. Captures share the existing cumulative 8 MiB source
snapshot budget with ordinary source/asset snapshots. The bounded variant admits
only allowances from zero through 8,388,608 inclusive, before per-call path
validation or descriptor traversal. Its effective allowance is the smaller of
that value and the remaining shared budget. A regular file whose initial size
exceeds this allowance refuses before payload allocation or reading. An empty
file is admissible with zero allowance. UTF-8 bytes, not characters, consume the
allowance. The original two-argument call delegates with the existing 8 MiB
ceiling; its authority, admission errors and cumulative accounting are unchanged.
The helper checks regular-file size before allocation, probes EOF, rechecks
device/inode/size/mode/mtime/ctime and validates UTF-8. Captured bytes remain
immutable and alive through all other exit callbacks. Both original calls
fail with a fatal native diagnostic on refusal.

`Directory.tryCaptureSourceBounded(root, relative, maxBytes)` uses the same
authority, limits and success object. It returns `{"missing":true}` for an
absent path component (ENOENT). For malformed bytes in a stable snapshot it
returns `invalidUtf8` with the zero-based byte offset and `length` with the
invalid sequence length from one to three, or zero for an incomplete final
sequence. Neither result includes file contents or identity. Each consumes
one capture slot. A malformed snapshot consumes its full byte count, even
when the first byte is invalid. Symlinks, unsafe paths, absent grants, quota
failures and other I/O failures remain fatal.

These checks are not an atomic project snapshot, filesystem sandbox,
content authentication or a guarantee against every concurrent writer.
The probe allocates and reads at most the initial size plus one byte, hence at
most the effective allowance plus one. A growth/shrink or metadata change still
refuses without publishing a capture or consuming successful-capture bytes.
This primitive is a loader prerequisite, not an automatic native import loader;
the compiler must still validate each complete parent before reading children.

Five focused tests cover source/VM refusal, compiler typing/effects, normal and
ASan/UBSan execution, authority separation, actual byte/count limits, unsafe
entries, pinned roots, immutable repeated captures, exit ordering and a forced
read-time mutation. The collection-lifetime test retains the snapshot and its
extracted text/identity through 5,000 ordinary Json allocations; normal and
ASan/UBSan builds each observe four existing collector invocations and exact
post-collection values. Test-only counting does not force GC, reduce a pool or
raise a limit. `node scripts/native-source-directory-smoke.mjs` additionally
uses C-seeded native compiler/backend executables to reproduce exact compiler
outputs and compile/execute a real private directory read with an empty
environment. This is not independent cold-bootstrap provenance.

Initial full bootstrap verification failed at stage 13 (`compile:oox-native.oox`)
with `instruction budget exceeded`. Balanced compiler module assembly now restores
two complete, exact twenty-stage runs under the unchanged limits. The compiler-only
exact reproduction and source-capture smoke also pass; only 99,858 instructions
of combined-entry headroom remain. A separate normal process-group stress failure
remains unresolved despite 10,000 nonreproducing diagnostic launches. No instruction,
memory, output or deadline ceiling was raised. Automatic
native filesystem import collection, default Rust-host removal, Linux/physical
resource acceptance and production readiness are not established.

### Historical Parent Process Group Postcondition

This checkpoint predates the waiting-child barrier above. Its errno admission
rule is superseded; current code always requires positive group proof.

The parent process-group setup now accepts a failed `setpgid(child, child)`
only under its existing `EACCES`/`ESRCH` handling or when an immediate
`getpgid(child) == child` observation verifies isolation. A different group or
an unavailable observation after another setup error still fails closed. The
child PID is still owned and unreaped at this check; no cached group identity
or blanket errno exemption is introduced. Child-side checks, cancellation,
individual-child kill on refusal and cleanup/reaping are unchanged.

The earlier full compiler shard exposed a parent-side setup failure without
capturing its errno. A diagnostic-only baseline run completes 9,205 launches
before the unchanged execution deadline, without reproducing that sporadic
failure. It is not recorded as a passing stress run. A deterministic baseline
fixture forces `EPERM` after establishing the real child group; the old parent
rejects it even though the observed group equals the child PID. This proves the
valid-postcondition rejection addressed here, not the errno of the earlier run.

The language-compiled ASan/UBSan regression passes 1,000 normal launches, 64
child-side verified-isolation recoveries, 64 child-side refusals, 64 parent-side
verified-isolation recoveries, and parent-side refusals for both a different
group and an unavailable observation. Refused payloads cannot write a marker;
successful payloads verify their own group, empty environment, granted working
directory and descriptor closure. Current full compiler and native-bootstrap
verification supersede the open stress failure in the checkpoint below, without
claiming every process failure or cross-platform behavior is resolved.

### Early Long-ASCII Literal Admission

`NativeC.literal:` now checks the existing long-ASCII C-string representation
before building a numeric codepoint list that would be discarded. The guard
still excludes raw Unicode/slash escapes, trigraph candidates and DEL. UTF-8
byte length must equal the Unicode cursor position. Count-only cursor advances
are batched four at a time; `SourceCursor.next` saturates at EOF, so trailing
advances cannot increase the position. Numeric fallback, the 1,024-character
threshold, emitted C representation and all runtime resource ceilings remain
unchanged. No host primitive is added.

Twenty-two paired literal cases preserve complete C output, including threshold
boundaries, non-ASCII, embedded NUL, escapes and malformed JSON. The emitted
valid cases execute with exact output under ASan/UBSan. A 32,768-byte ASCII
literal falls from 3,369,107 to 2,492,301 VM steps (26%). Three frozen complete
compiler/driver/entry inputs also emit byte-identical C. That paired diagnostic
test uses expanded work limits only for measurement, not acceptance. The
compiler-only input rises by 7,488 steps; this is not a universal speedup.

The current real twenty-stage native bootstrap passes twice on Darwin arm64
under unchanged production profiles. Both runs agree on source/artifact hashes
and stage output sizes; current receipts remain in
`build/verification/native-bootstrap{,-repeat}.json`. The compiler C digest is
unchanged. Seed preparation still uses the Rust host VM and physical-resource
acceptance remains false. The broader compiler shard records 210 passes, one
failure and 21 ignored tests: the native child stress test reports parent-side
`process group setup failed`. Both bootstrap passes do not close that separate
failure or establish production readiness.

### Concurrent Child Process Group Setup

Both sides of native process creation establish the child process group so
cancellation can target the child and its descendants. On Darwin, the child can
receive `EPERM` from a concurrent `setpgid(0,0)` even when its group is already its
own PID. The child now checks that postcondition after a failed call and proceeds
only if isolation is established. Otherwise setup still exits 126. This does
not ignore permission errors without verification or relax the remaining signal,
directory, descriptor and executable checks.

A standalone baseline reproduces three failures in 3,000 launches; the repaired
sequence completes the same workload without failure. Actual language-emitted
native sanitizer coverage includes 1,000 normal launches, 64 forced failures of
the syscall with verified isolation, and 64 refusals when isolation is absent.
Executed fixtures verify group identity, empty environment, granted cwd and
descriptor closure; refused fixtures cannot write an execution marker. The full
twenty-stage bootstrap passes twice with the repaired runtime. This is evidence for
the identified race, not cross-platform proof or overall production readiness.

### Executable Bootstrap Verification

The complete twenty-stage language-owned native bootstrap passes twice on
Darwin arm64 with matching source/artifact hashes and stage output sizes. These
accepted runs supersede the older stage-12/13 failure observations below. Local
reports are `build/verification/native-bootstrap.json` and
`build/verification/native-bootstrap-repeat.json`. The loop performs exact
compiler/driver and combined entry regeneration, nested-import execution and
unsupported-mode rejection without invoking a Rust launcher. Seed preparation
still uses the existing host VM; this is not the overall zero-Rust end state.

Compile-and-lower now uses the existing compiler resource profile; it emits C
and cannot use the smaller application-output allowance. The `.oox` program
and evidence verifier share one profile classifier. Execution and rejection
remain on the default profile; no profile definitions were enlarged. Language
fixtures independently check all twenty classifications and reject wrong
profiles. Physical-resource admission, Linux/image-backed execution, release
gates and process-start reliability are still open; see production readiness.

### Source Grant Adjacency Locality

Concatenation can reuse adjacent ownerless slices only when their combined span
fits within one current source grant. That bounds check now starts at the last
successful grant index and wraps through the whole table on a miss, rather than
always starting at zero. The hint stores only an index: every candidate's current
pointer and length are rechecked, and a hint outside the current count starts at
zero. It neither grants access nor retains a backing pointer. Nonadjacent or
overflowing slices still fail before probing; every probed grant charges a tick,
including warm hits. Empty tables and missing spans retain their prior results.

ASan/UBSan coverage checks all 65,536 hint/target rotations across 256 grants,
slice boundaries, cross-grant refusal, table shrink/replacement, stale hints,
pointer overflow, full-miss bounds and budget exhaustion on cached hits. A paired
complete combined-compiler diagnostic preserves exact bytecode output while
reducing work from 80,110,035 to 79,654,410 ticks on frozen inputs. Those counting
runs are diagnostics, not full bootstrap acceptance or production readiness.

### Medium And Bulk String Placement

The shared 16-MiB arena front-places allocations below 16 KiB and tail-places
larger allocations when splitting a fitting free block. Both classes can use
the entire arena; this is not a partition or a per-class quota. The existing
mark/sweep collector coalesces adjacent free blocks, resets substring caches,
and repairs free/large allocation hints. Exact fits do not require another
descriptor. Interior views retain the same owning block and stable address.

Previously, the 4-KiB boundary interleaved retained medium output fragments with
discarded bulk strings. Actual native entry lowering could not reserve 1.81 MiB
despite about 15 MiB free. The 16-KiB boundary resolves that measured workload
without increasing memory or work limits. Regression coverage includes
16,383/16,384/16,385 boundaries, simultaneous 8-MiB exact fits, descriptor
exhaustion and repeated retained 4/8/approximately-16-KiB fragments interleaved
with discarded 1-MiB allocations before a 2-MiB output allocation. This placement
heuristic does not eliminate every possible fragmentation pattern.

Production-limited lowering now exactly matches the independent diagnostic host
reference. At that checkpoint the next self-compilation stage still exceeded
its instruction ceiling. The current executable bootstrap status is recorded in
`docs/finish-plan.md`.

### Bounded Substring Result Cache

Native `String.contains` uses a 64-bucket, four-way result cache for haystacks at
most the existing 8-MiB string bound and needles of 2 through 24 bytes. The key includes haystack
pointer, length and allocation owner plus copied needle bytes/length, so equal
needles at different addresses share results without retaining their allocation
owners. Bucket selection mixes the needle midpoint as well as its edge bytes,
reducing collisions between same-length names with shared delimiters.
Each examined way charges `tick()`; hits move to the front and misses evict the
last way after the existing charged search. Empty, single-byte and oversized
inputs use their existing paths. Fixed cache storage is outside the string arena
and stays at or below 16 KiB on the tested host, with the same 256-entry bound.
Collection clears both substring
caches before reclaiming blocks, preventing stale results after address and
descriptor reuse. Strings remain immutable; raw mutable test fixtures explicitly
clear caches between cases.

The optimized and sanitizer/reference regression checks more than 68,000 byte cases, warm
positive/negative hits, equal needle values, hash collisions, four-way rotation,
full-cache eviction, lengths, collection/reuse and budget exhaustion. Complete
frozen compiler work drops from 87,047,068 to 79,910,111 ticks with identical
stdout; an uninstrumented production-limit execution also passes. This is not
full bootstrap acceptance: the real loop reaches `lower:entry.ooxbc` and fails
on string-arena fragmentation. Limits remain unchanged. See the current
production-readiness checkpoint for the allocation probe and exact hashes.

### Session Issuance Bytecode Is Not Native Authority

The language compiler emits checked `Session.issue`, `Session.issueRole` and
`Session.csrf` with configuration/time metadata. Actual emitted execution uses
the existing Rust host signer with trusted private bindings and protected TTL
policy. Native lowering of the emitted module still refuses a Session call;
no native credential grant, `SessionAuthority` redirect or host fallback was
added. Signing is not caller authentication or role authorization. Native
issuance and complete compiled-commerce acceptance remain open.

### Hosted Redirect Bytecode Is Not Native Admission

The language compiler emits checked `Payment.checkoutRedirect` with configuration
effects only. Actual emitted execution uses the Rust host VM's protected HTTPS
origin/target validation and redirect response provider. Native lowering of that
module still fails with a `Payment.checkoutRedirect` diagnostic. No native grant,
network operation, checkout creation or general external redirect support was
added; this does not establish native checkout or compiled commerce acceptance.

### Webhook Bytecode Is Not A Native Provider

The language compiler emits `Payment.verifyWebhook` and `Payment.verifyWebhookAt`
with checked arguments and configuration/time metadata. These execute only
through the existing Rust host verifier with trusted private bindings. Lowering
an actual emitted module still fails with a `Payment.verifyWebhook` diagnostic;
no linked `WebhookAuthority` redirect, native credential grant, checkout provider
or implicit host fallback was added. Native Payment acceptance remains open.

### Session Verification Bytecode Is Not Native Admission

The language compiler emits checked `Session.subject`, `Session.role`,
`Session.hasRole` and `Session.validateCsrf` calls with configuration/time metadata.
Execution uses the existing Rust host VM verifier and a trusted private binding;
it does not link the internal `SessionAuthority` implementation or add a native
credential grant. A regression lowers an actual emitted module and requires a
compiler error naming `Session.subject`. Scalar and native providers, Session
issuance, public Payment lowering and compiled commerce remain open gates.

### Audit Bytecode Is Not A Native Provider

The language compiler now emits `call Audit.record 3` with filesystem and time
capability metadata after checking its three-String/Unit contract. Source,
direct host VM, language-compiler-produced bytecode and a refreshed persisted
compiler artifact can use the shared current-host audit provider. None of this
adds an append grant or implementation to generated C. Native lowering of the
actual emitted audit module still returns a compiler error, with no host fallback.
Session/Payment lowering and compiled commerce remain separate open gates.
See E-commerce for audit storage, lock, sync and failure-acknowledgment semantics.

### Internal Webhook Authority

`WebhookAuthority` now combines existing private snapshots, `Clock.now`, guarded
public policy lookup and `WebhookSignature` as ordinary language methods. No
native intrinsic, ABI operation or public `Payment.*` lowering was added.
Generated C under ASan/UBSan verifies private-key signatures, rejects public
shadows/modified bodies/stale timestamps, recovers after invalid signatures, and
refuses unavailable private keys/tolerance or short keys. Pure policy sanitizer
checks cover the 8,192-byte input boundary and signed maximum. Native admission
still requires provider grants for all compiled methods, including unused ones;
the pure policy fixture isolates the policy method without weakening admission.

Use `--secret payment.webhook_secret FILE --time-random system none`, optionally
granting protected public or private tolerance policy. The complete bounded
contract and deliberate legacy differences are in `docs/ecommerce.md`. Replay
consumption, public payment linkage, checkout/audit providers, Linux and installed
acceptance remain open. An internal adapter pass is not compiled commerce or
production readiness.

### Configured Session Issuance

`SessionAuthority.issueConfigured:role:` and `csrfConfigured:` compile as ordinary
language methods using existing private/public snapshots, OS time/randomness,
bounded signing and JSON string escaping. `SessionIssuancePolicy` normalizes
bounded TTL text and computes canonical saturating u64 expiry without a new
provider or numeric primitive. Host verification accepts generated native tokens,
including expiry above signed maximum. Private policy snapshots override public
shadows; declared-unavailable policies refuse without fallback. Default-method
behavior is unchanged. See `docs/ecommerce.md` for the input bound and deliberate
host differences. Public Session linkage, Linux and deployment acceptance remain
unproven by library support alone.

### Public Configuration Presence

Direct `Config.has` calls require `configuration` capability and return a Bool
from the explicit public grant table. Missing public names are false; empty
values remain present. The shared get/has privacy guard rejects all declared
private bindings, including unavailable bindings and public shadows, and all four
reserved credential names before inspecting public membership. Refusal produces
no presence value or partial output. Startup grants and their fixed bounds are
unchanged; environment variables do not supply configuration. Missing capability,
wrong arity/type and unknown Config members still refuse. Native function-reference
support and trusted configurable TTL policy are not established by direct-call
support. Linux and installed-image acceptance still require target execution.

### Canonical Envelope Production

`AuthPayload.encode:` and `AuthEnvelope.sign:key:` compile as ordinary `.oox`
methods using existing bounded operations and the accepted HMAC primitive. No
new native provider or capability was added. Raw binary payloads are encoded
without padding or normalization; token byte limits reserve the complete tag and
separator before payload work. Signing does not publish verified payload state
or consult private key/clock grants. Public session issuance and deployment
integration remain separate gates.

### Raw HMAC Signing

Native `Bytes.hmacSha256` requires two byte arguments and returns 32 owned bytes
using the existing platform crypto provider. Key/payload bounds remain 8 MiB
each; input kinds and call arity refuse rather than coercing. Signing and
verification share HMAC computation, while verification preserves its bounded
32-byte constant-time comparison and early refusal of other signature lengths.
The digest is computed before result allocation and copied into owned Bytes;
subsequent signing does not overwrite retained tags. No new capability, implicit
credential lookup, system randomness, token issuance or foreign dependency was
added. Linux/OpenSSL target acceptance still requires an actual Linux run.

### Private Credential Grants

Direct native `Secret.bound` and `Secret.require` calls require the existing
`configuration` capability and explicit `--secret KEY FILE` startup grants.
Credential bytes are never command-line values: FILE is a locator read once,
before application execution. `--secret KEY -` declares an unavailable binding;
use `./-` for a file literally named `-`. A private grant satisfies configuration
admission without requiring an unrelated public `--config` grant.

Each file must be an owner-readable, owner-only regular file owned by the
effective user, with one hard link and no special mode bits. Final-component
symlinks, directories, FIFOs, invalid UTF-8, changed size/metadata during reading,
duplicate keys and unreadable files fail closed with value/locator-free errors.
There are at most 256 bindings, 4,096 UTF-8 bytes per nonempty key, and 65,536
aggregate key/value bytes. Locators are at most 16,384 bytes. Empty files are
present empty values, not missing bindings; embedded NUL and other valid UTF-8
bytes are preserved without trimming. Binding snapshots survive later file
replacement and are released at process exit.

`Secret.bound` includes declared-unavailable keys. `Secret.require` refuses absent
or unavailable bindings with `secret binding is unavailable`; it never consults
public configuration, source grants or environment variables. All declared
private keys, including unavailable custom keys, are blocked through `Config.get`
regardless of grant order. Reserved credential keys remain blocked even without
a private grant. Private grants do not create public `File` snapshots. Secret
function references still explicitly refuse lowering; direct calls are supported.

This is a local native provider, not deployment integration. Granting a credential
file separately as a public source/output remains an explicit operator action;
do not do so in deployment profiles. Parent-directory trust, OS/process isolation,
provisioning and rotation orchestration are deployment responsibilities. This
does not promise memory zeroization, value tainting, same-user adversary protection
or atomic snapshots against a malicious writer. Returned Strings are ordinary
application data. No credential bytes are embedded into generated C.

### Private Configuration Boundary (Historical)

Native `Config.get` refuses the reserved credential keys `session.secret`,
`payment.webhook_secret`, `payment.provider_secret`, and `server.admin_token`.
Public `--config` snapshots are not a credential provider. Direct `Secret.bound`
and `Secret.require` calls, and Secret function references, refuse lowering with
an unavailable-native-credential-provider diagnostic. Bootstrap private bindings
are not silently copied into generated C. A native provider with explicit grants
was required at that checkpoint; the explicit grant contract above supersedes
this historical refusal description.

### Local Binding And Frame Helper Boundaries

Local-slot `binding`, frame `finish` and call `arguments` now join `push`, `pop`
and `load` as explicit `noinline` boundaries. No helper body, value layout,
stack/local bookkeeping, guard behavior, instruction charge or deadline changes.
Language functions and the instruction tick retain their existing compiler
policy. This supersedes the three-helper inventory in the previous milestone.

An isolated Linux ARM64 C experiment measured compiler/backend/entry builds at
25.28/6.16/32.95 seconds, projecting about 160 seconds of image-backed C
compilation versus the previous 201 seconds. Binding alone projected about 185
seconds. Moving the instruction tick out of line made no meaningful additional
build-time improvement and was not adopted. Samples exclude other bootstrap work
and do not establish bootstrap, throughput or physical capacity acceptance.
Evidence uses `/private/tmp/oxide-frame-*` and `/private/tmp/oxide-binding-*`.

The native differential/sanitizer corpus asserts exactly six helper boundaries.
A deterministic deadline regression ages the start clock by 181 seconds, checks
the unsampled 1023rd charge, then requires the 1024th charge to fail with the
existing deadline diagnostic for both default and compiler resource profiles.
Existing instruction, stack, local, callback and collector cases remain intact.
Fresh package bytecode and VM-generated C references are required before native
regeneration; an older image with different helper emission is not matching proof.

The complete native differential/sanitizer corpus and all 353 script tests pass.
Fresh compiler/backend/entry lowering passes the unchanged VM ceiling.
Cold-reference macOS and Linux ARM64 twenty-stage bootstrap/export pass exact
regeneration. Fresh-image macOS bootstrap/export, image integrity and four actual
native launcher build/run/refusal cases also pass without Rust fallback.
The Linux toolchain is Node 22.23.3, Debian GCC 12.2.0 and LinuxKit 6.10.14 ARM64;
this is container verification, not hosted Ubuntu/x64 or physical capacity proof.
The complete Linux runner also passes matching-image second-generation bootstrap,
trusted verifier construction, selected native command/static-site/cancellation
checks and concurrent soak. This clears the prior ARM64 image-backed deadline
failure without changing limits. Full evidence and remaining acceptance gates
are recorded in [Linux Native Verification](linux-native-verification.md).
Fresh package release/audit also pass 369 checks, exact compiler/package bytecode
reproduction, the 173-source benchmark and installed self-reproduction/host ABI.
Six fresh compiled-host load requests pass without failures; model hydration is
skipped and the owned listener is stopped. Package format/diff checks pass.
Existing repository-wide Rust formatting differences are not rewritten.

### Operand Pop And Local Load Inlining Boundaries

The generated `pop` and local `load` helpers now join `push` as explicit
`noinline` boundaries. Their implementations, value representation, stack/local
bookkeeping, guard failures and instruction charging are unchanged. The backend
differential/sanitizer test asserts exactly these three boundaries; language
functions and other runtime helpers retain their existing compiler policy.
Fixed C11/O2 flags, compiler child limits and native execution deadlines are
unchanged. This supersedes the push-only attribute inventory described below.

The initial Linux ARM64 diagnostic measured compiler/backend/entry C builds at
31.39/7.73/40.88 seconds, versus the previous 39.40/9.94/50.97 second sample.
Pop alone measured 33.13/8.16/43.19 seconds. These experimental source variants
do not establish bootstrap acceptance or runtime throughput. The combined
candidate projects about 199 seconds of compilation alone for the image-backed
schedule, still above its 180-second aggregate execution deadline. Other costs
are excluded and samples are not isolated capacity measurements. Linux
second-generation bootstrap remains an open gate, not a reason to raise limits.

Changed-backend cold references must be regenerated through the VM bootstrap
route from refreshed package bytecode. An older accepted image is only a trusted
starting seed, never evidence that its embedded backend matches this change.
Verification evidence for this milestone uses `/private/tmp/oxide-pop-load-*`.

The native differential/sanitizer corpus passes, as do 353 script regressions.
Fresh cold-reference and fresh-image macOS twenty-stage bootstrap/export pass
exact regeneration under unchanged deadlines. Both exported images pass
integrity verification; four actual final-image launcher build/run/refusal cases
pass without Rust fallback. The first attempt from the older push-only image
failed tool regeneration and is retained as failed evidence, not accepted proof.
Fresh Linux generated output compiles with empty diagnostics at
31.90/7.90/40.69 seconds, projecting 200.81 seconds for the image-backed schedule.
No Linux second-generation acceptance or runtime throughput improvement is claimed.

### Operand Push Inlining Boundary: Verified On macOS ARM64

The emitted operand-stack `push` helper has a `noinline` attribute, supported by
the Clang/GCC toolchains used for macOS/Linux native builds. Only this helper
receives the attribute. Its implementation, stack/frame bookkeeping, arity reset,
guard behavior and instruction charging are unchanged; fixed `-std=c11 -O2`
build flags and production ceilings remain unchanged.

An isolated generated-C experiment reduced combined-entrypoint build time from
37.34 to 20.87 seconds (about 44%). Disabling inlining for all language functions
instead took 41.66 seconds and was rejected. These are diagnostic measurements,
not native image acceptance or runtime-performance proof. The native-backend
sanitizer/differential test asserts a single push-only attribute and retains its
callback, collector, stack/resource-boundary and failure corpus. A changed backend
requires freshly regenerated cold references and exact native image regeneration;
the previous accepted image is not silently substituted as a matching backend.

The native backend differential/sanitizer corpus and all sixteen native-focused
unit tests pass. The combined entrypoint retains the unchanged 50-million VM
ceiling at 49,942,485 instructions (57,515 remaining); the HTTP application remains
at 26,450,019. All 221 script tests and formatting/diff checks pass. Cold C seed
references have been regenerated explicitly with the current language backend
through the existing VM bootstrap harnesses against final package artifacts.
Fresh package release and source-aware audit pass, including 369 package checks,
exact artifact reproduction, installed self-reproduction/host ABI and six fresh
compiled-host load requests with zero failures. Model hydration was skipped and
the owned listener is stopped.

Both cold and image-backed twenty-stage bootstrap pass unchanged deadlines and
exact regeneration. The verified image is `build/install/native-push-2026-10-09`.
The image-backed run delegates seed/tool builds natively and reports no Rust
launcher invocation. Fifty optimized/sanitized full-entrypoint build/publication
cases pass; relocation verifies bytecode/C reproduction, installed native commands
and self-build. All 1,033 optimized/sanitized image-verifier cases pass. Evidence
uses `/private/tmp/oxide-push-boundary-*.log`. This closes the previous native
bootstrap deadline failure, not default Rust-host removal or production readiness.
Linux execution, physical resource enforcement, signatures and live-directory
race protection remain unaccepted.

The final isolated profile of actual accepted C output measures compiler/backend/
entrypoint builds at 12.50/2.92/20.67 seconds versus 20.33/3.67/37.34 before this
change. The entrypoint build improves about 45%; this is not a universal workload
speed guarantee. Exact hashes/timings: `/private/tmp/oxide-push-boundary-profile.json`.

### Scoped Executable Admission And Bootstrap Loop

`Process.admitExecutable(String, String, String) -> Bool` is typed by both
compilers and lowers only to the native process provider. AST/VM fail closed.
An explicit `--execute-directory` grant is required; normal process cwd grants
have no admission authority. The provider retains admitted executable identity
and a copied logical key, restricts execution to the granting directory identity,
and uses a flat relative path after entering the held directory.

The bootstrap process driver now executes the complete twenty-stage program and
six generated C builds in one invocation, admitting newly built binaries before
dependent execution. It streams program rows and reuses them for native argv,
without increasing instruction, output, capture, arena or deadline ceilings.
See [Native Process Execution](native-process.md) and
[Native Bootstrap Stage Execution](native-bootstrap-process.md). Remaining host
setup, default Rust-host removal and production gates are separate work.

The native value set now includes immutable [Bytes](bytes.md), distinct from
UTF-8 String, with byte construction/indexing, bounded concatenation, checked
callback types and collector tracing. Binary snapshot grants (`--asset`),
`File.readBytes`/`File.existsBytes` and native-only `Tcp.writeBytes` are now
accepted in `build/install/native-assets-2026-10-08`. See [Bytes](bytes.md) for
shared grant limits, text/raw isolation and the verifier. The subsequent
[binary HTTP milestone](http-binary-files.md) accepts opt-in `Response.file`
snapshot serving and byte-exact framing on the language-owned server path;
streaming and default-host migration remain open. Generated instruction/call fragments
omit redundant C whitespace to preserve the existing compiler output limit;
instruction charging, stack operations and runtime guards are unchanged.

The publication milestone adds compact internal aliases for generated guard,
stack, local and constant operations. The aliases expand to the same runtime
helpers; they do not remove instruction charging or checks. Long ASCII literals
use immutable static storage when their JSON spelling is also safe C spelling.
Unicode, NUL, uncommon controls, DEL and trigraph sequences retain scalar-array
emission. Static and owned strings across collection are covered by
`scripts/native-static-literals-smoke.mjs`. Resource ceilings are unchanged.

`runtime/native-c.oox` lowers compiler-produced `oox-bytecode 1` into C11
functions, local variables, direct calls, and direct branches. Its output is
compiled by the platform C compiler. The executable contains no bytecode
dispatch loop and does not load or call the Rust VM. The C value operations and
guards are emitted by the `.oox` backend, not supplied by a separate handwritten
native interpreter. Initial compilation/emission still uses the Rust bootstrap.

## Current Compiler Gate

The latest local export is
`build/install/native-stage-output-2026-10-09`. The executor applies shared
stage-output admission to captured stdout before publication; the staged-file
recheck remains mandatory. Twenty stages, six native C builds, exact executor
regeneration, relocation, 130 optimized/sanitized executor cases, 1,025 policy
cases, 178 script tests, full 367-check release and source-aware audit pass.
Node iteration/binding/setup/report transport and the default Rust host remain.
See [Native Bootstrap Stage Execution](native-bootstrap-process.md).

The preceding stage-command export is
`build/install/native-stage-argv-2026-10-09`. Stage argv and build names are
derived from the same `.oox` program; Node supplies logical path bindings rather
than command arrays. Twenty stages, six native C builds, exact executor
regeneration, relocation, 86 optimized/sanitized executor cases, 1,025 policy
cases, 178 script tests, the full 367-check release and source-aware audit pass. Node still owns
iteration, executable/path binding, seed/tool setup and report transport; the
default Rust host remains. See [Native Bootstrap Stage Execution](native-bootstrap-process.md).

The preceding generated-build export is
`build/install/native-stage-build-2026-10-09`. Its six generated-stage C builds
execute through `.oox` after native build-name/source admission, with fixed
compiler argv and child-result checks before dependent execution. Twenty stages,
exact executor regeneration, relocation, 44 optimized/sanitized executor cases,
1,025 policy cases, 178 script tests, the full 367-check release and final
source-aware audit pass. Initial
seed/executor and auxiliary tool builds remain host-owned, as do orchestration
transport and the default Rust host. See
[Generated C Builds](native-bootstrap-process.md#generated-c-builds).

The preceding stage-execution export is
`build/install/native-stage-executor-verified-2026-10-09`. Measured stages now
execute through `.oox`, with child admission before stdout publication and exact
executor regeneration before export. Twenty exact stages, relocation, 28
optimized/sanitized executor cases, 1,025 policy cases, 178 script tests,
172-source build, full 367-check release and source-aware audit pass. Node still
owns executor launch, argv/path transport, seed/tool setup and C compilation;
the default Rust host remains. See [Native Bootstrap Stage Execution](native-bootstrap-process.md).

The backend also provides native-only [Process.runText](native-process.md), with
explicit executable/cwd grants, literal argv, empty environment, bounded UTF-8
capture, process-group deadlines and cancellation compatible with TCP service
shutdown. Its optimized/sanitized smoke test includes running the C compiler.
This does not yet replace the Node bootstrap adapter or the default Rust host.
Process-only setup and checks are emitted only for the process capability to
preserve the existing default output budget. Resource ceilings are unchanged.

The current provider export is
`build/install/native-process-isolated-2026-10-09`: twenty exact native bootstrap
stages, relocation/self-reproduction, 56 optimized/sanitized process cases and
1,025 native policy cases pass. The default-budget selector fixture still passes.
All 178 script, 461 engine and 64 CLI tests pass (two existing engine tests remain
ignored), as do the 171-source package build, full 367-check release, installed
execution/ABI and final source-aware audit. See [Native Process Execution](native-process.md).

The preceding child-result export is
`build/install/native-child-result-2026-10-09`. `.oox` admits raw child receipts
before output admission/build, with stage metadata, probe status/signal,
single-record framing, bounded schema, exact-integer resource fields and
exit/signal/timeout checks. Node's former child-result parser and success policy
are removed from the bootstrap path. Fresh twenty-stage export, relocation and
1,025 optimized/sanitized/source/VM policy cases pass, alongside 178 script tests
and the 171-source package build. See
[Child-Result Admission](native-bootstrap-evidence.md#child-result-admission).
Full release passes 367 package checks, exact reproduction, benchmarking and
installed execution/self-reproduction/ABI checks. Final source-aware audit passes
with refreshed matching security/load evidence.
Process spawning, transport and the default Rust host still remain.

The executable-program milestone export is
`build/install/native-bootstrap-program-final-2026-10-09`. `.oox` emits the actual
twenty-stage command/dependency/build program, with native preflight, exact output
admission and mandatory completion before report/export. The host no longer
contains the stage sequence. Fresh export/verification-only, relocation and 837
optimized/sanitized/source/VM tool cases pass. All 175 script tests and full
367-check package/release verification pass, including exact reproduction and
the final source-aware audit. See
[Language-Owned Bootstrap Evidence](native-bootstrap-evidence.md). Process
providers, seed/tool setup and the default Rust host remain open.

The latest native stage-authority export is
`build/install/native-stage-authority-2026-10-09`. A policy tool compiled through
the standalone C seeds approves all twenty stage contracts and exact outputs
before artifact use, then accepts its own exact C regeneration before rebuilding.
See [Language-Owned Bootstrap Evidence](native-bootstrap-evidence.md) for the
capture rules and remaining host adapters. Fresh export, verification-only,
relocation and 773 optimized/sanitized tool cases pass; this does not remove the
default Rust host or prove production readiness.

The current compiler-headroom export is
`build/install/native-bootstrap-headroom-2026-10-09`. Block scanning avoids
redundant exact comparisons for non-brace tokens while retaining nesting and
failure semantics. Combined compilation takes 49,165,876 instructions instead
of 49,958,899 under the unchanged 50-million ceiling; HTTP takes 26,459,182.
The fresh image passes twenty exact bootstrap stages without Rust launcher use,
relocated CLI/bytecode/C reproduction and 409 optimized/sanitized image-tool cases.
Combined C output is 1,640,779 bytes under the unchanged 2 MiB ceiling. All 124
script tests and six zero-failure compiled-host load requests pass; hydration was
skipped and the listener is stopped. Full serial verification passes 460 engine
and 64 CLI tests with two existing diagnostics ignored. Full release passes 367
package checks, exact compiler/package reproduction, 171-source benchmarking
(1,166,084 bytes), and isolated installed execution/self-reproduction/ABI checks.
Final source-aware audit passes. Runtime providers and ceilings are unchanged.
Exact stage-output comparison and process orchestration remain host adapters.

The latest bootstrap-authority export is
`build/install/native-bootstrap-input-authority-2026-10-08`. `.oox` now owns the
fixed fourteen-input bootstrap change gate, using hashes pinned before the first
stage and current raw snapshots. Both export and verification-only runs pass all
twenty exact stages without Rust launcher use. Relocated CLI/bytecode/C reproduction,
124 script tests and 409 optimized/sanitized image-tool cases pass, including
bootstrap-input source/VM parity. Six compiled-host load requests pass with zero
failures; hydration was skipped and the listener is stopped. Full release passes
367 package checks, exact compiler/package reproduction, 171-source benchmarking
(1,165,836 bytes), and isolated installed execution/self-reproduction/ABI checks.
Final source-aware audit passes. Compiler/provider code and resource ceilings
are unchanged; engine/CLI suites were not rerun.
See [Native Image Assembly](native-image-assembly.md) for the remaining host
orchestration, staging, report/receipt and cleanup boundaries.

The current provider-hardening export is
`build/install/native-snapshot-close-2026-10-08`. Read snapshot admission now
requires successful descriptor close; failure frees pending bytes and terminates
before application execution, without retrying interrupted closes. Twenty exact
bootstrap stages and relocated CLI/bytecode/C reproduction pass. Optimized and
sanitized checks pass 51 snapshot cases (16 faults, five compiler rejections),
52 asset cases, 307 image-tool cases and publication faults. Engine/CLI tests
pass 459/64 cases with two existing diagnostic ignores; 124 script tests and
six zero-failure compiled-host load requests pass. Hydration was skipped and
the listener is stopped. Combined compilation uses 49,958,899 instructions and
emits 1,640,295 C bytes under unchanged limits. Full release passes 367 package
checks, exact compiler/package reproduction, 171-source benchmarking (1,164,223
bytes), and isolated installed execution/self-reproduction/ABI checks. Final
source-aware audit passes. See [Snapshot Metadata](native-snapshot-metadata.md).

The preceding accepted authority milestone is recorded below.

The preceding native export is
`build/install/native-tool-source-authority-2026-10-08`. The existing compiled
`.oox` image tool now owns its eight-module source-change policy, with original
hashes pinned before compilation and native checks around every export operation.
Twenty exact bootstrap stages, relocated CLI/bytecode/C reproduction, 124 script
tests, 307 optimized/sanitized image-tool cases and six zero-failure compiled-host
load requests pass. Hydration was skipped and the listener is stopped.
Full release passes 367 package checks, exact compiler/package reproduction,
171-source benchmarking (1,164,173 bytes), and isolated installed execution/
self-reproduction/ABI checks. Final source-aware audit passes. No compiler/provider
or resource ceiling changed; engine/CLI suites were not rerun. Source authentication,
cleanup migration and broader zero-Rust/platform acceptance remain open.
See [Native Image Assembly](native-image-assembly.md) for authority boundaries.

The earlier native export is
`build/install/native-evidence-authority-2026-10-08`. It delegates preflight
evidence policy to the existing `.oox` image tool before creation and retains
that intended manifest digest through publication. Twenty exact bootstrap stages,
relocated CLI/bytecode/C reproduction, 124 script tests and 255 optimized/sanitized
image-tool cases pass. Full release passes 367 package checks, exact compiler/
package reproduction, 171-source benchmarking (1,162,818 bytes) and isolated
installed execution/self-reproduction/ABI checks. Final source-aware audit passes.
No compiler/provider source or resource limit changed; engine/CLI and load suites
were not rerun. Retained load/security evidence matches current sources.
See [Native Image Assembly](native-image-assembly.md) for remaining host adapters.

The current locally verified provider image is
`build/install/native-directory-identity-authority-2026-10-08`. It adds immutable
snapshot identities and receipt-pinned `.oox` directory checks before and after
native export publication, removing duplicate Node checks from that path.
It passes twenty exact bootstrap stages, 61 optimized/sanitized provider cases,
fourteen injected faults and eleven compiler rejections. Combined C is 1,640,197 bytes;
combined compilation uses 49,957,853 instructions under unchanged limits.
Relocated native compiler reproduction and 237 optimized/sanitized image-tool
cases pass. All 459 engine/64 CLI/121 script tests, 171-source package build and
six compiled-host load requests pass; two existing diagnostic ignores remain.
Full release passes 367 package checks, exact compiler/package reproduction,
171-source benchmarking (1,162,818 bytes), and isolated installed execution,
self-reproduction and ABI checks. Final source-aware release audit passes,
including matching benchmark, load and security source digests.
Unused programs omit directory providers and reject directory-read grants;
compiler local-cursor and message-tail inlining preserve production budgets.
See [Native Directory Snapshots](native-directory-snapshots.md),
[Native Snapshot Permission Metadata](native-snapshot-metadata.md),
[Native Directory Creation](native-directory-creation.md) and
[Native File Publication](native-file-publication.md) for authority, sync status,
failure cleanup and remaining gates.

The earlier clock/identifier provider image is
`build/install/native-time-random-2026-10-08`. It adds explicit independent
clock/identifier authority under the existing `time_random` capability.
Twenty exact bootstrap stages and relocated installed-command reproduction
pass without Rust fallback; combined entry C is 2,063,835 bytes under the
unchanged 2 MiB ceiling. Optimized/sanitized provider verification passes
eighteen injected OS-call cases, twenty-six runtime rejections, four compiler
rejections and retained identifiers across forced collection. See
[Native Clock And Identifiers](native-time-random.md). Broader migration and
platform/resource/staging acceptance gates remain open.

Source-fingerprint verifiers require this current matching image when run against
the current worktree. Older dated-image results below remain historical evidence,
not proof that those images contain later provider changes.

Earlier qualified-call acceptance, retained for independent evidence:

The current accepted image is `build/install/native-qualified-calls-2026-10-08`.
Qualified builtin calls are separated from same-named globals, with correct
qualified/global/nested rejection checks. Twenty native bootstrap stages,
relocated installed reproduction and normal/sanitized binary HTTP/8 MiB file,
HTTP recovery/router and full TCP/service regressions pass. Final verification
passes 449 engine and 64 CLI tests, 351 package checks, 155-source benchmarking,
exact bytecode reproduction, installed-host/ABI checks and source-aware audit.
See [Qualified Call Validation](compiler-qualified-calls.md) for evidence.

Earlier shared-signature milestone, retained for independent evidence:

The shared-signature compiler builds all 133 sources and passes all 20 fresh
native bootstrap stages at unchanged production profiles. The exported image
`build/install/native-shared-signature-2026-10-05` passes relocated,
empty-environment CLI, exact reproduction and callback/function-value sanitizer
checks. Diagnostic combined-entry cost is 79,236,587 charged instructions;
acceptance is from the separate production-profile verifier. Final-state host
release/install, load and audit pass. Fresh-image HTTP corpora and TCP routing,
admission and service lifecycle regressions pass under ASan/UBSan. The full suite
passes 404 engine tests and 64 CLI tests, with two ignored diagnostics.
Physical-resource and Linux or authenticated staging acceptance remain
unproven; production Request/Api/Response and provider migration are still open. See
[production readiness](production-readiness.md#shared-function-lookup-native-bootstrap-budget-gate-cleared).

## Run The Example

From the repository root, with a C11 compiler installed:

```sh
./bin/oox build
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-numbers-emit.ooxh > build/native-numbers.c
cc -std=c11 -O2 build/native-numbers.c -o build/native-numbers
./build/native-numbers
```

The expected output is `55`, `9223372036854775807`, and `false`, each on its
own line. The generated executable can run without `bin/oox`, Cargo, or the
bootstrap engine present. Compilation and emission do not yet have that
independence. The profile names the bytecode input through `native.input`;
the driver prints C to stdout using the existing output interface. Emission
errors print a `compiler-error` diagnostic, which is not compilable C. Always
redirect into a distinct output file; shell redirection truncates it before
execution. Host input read failures remain host errors. No filesystem-write
provider has been added, and this is not filesystem confinement.

## Supported Profile

The executable `.oox` frontend accepts canonical relative subdirectory imports
such as `nested/library.oox`. Every resolved logical source path still needs
its own explicit native grant. It rejects empty/absolute paths, empty or dot
components, double-dot sequences, backslashes, colons, controls/DEL and paths
over 4096 Unicode scalars. Duplicate imports share one module and imported
library `main` functions are excluded. The packaged `nested-import-main` example
is compiled, lowered and executed by regenerated native binaries in the native
bootstrap verifier; no Rust launcher is involved in that chain. Invalid and
ungranted imports return frontend diagnostics, not C or a Rust fallback. The
low-level compiler still transports diagnostics through stdout; callers must
validate the artifact format rather than relying on process exit status alone.

- Number, Bool, Unit, and immutable UTF-8 String values, including constants
  and inline literals. Literals use the language-owned `JsonStringCodec`.
- Top-level functions, parameters, local reads/reassignment, explicit and
  fall-through returns, nested and recursive calls.
- Labels, unconditional branches, Bool conditional branches, loops and `if`.
- Saturating signed 64-bit `Number.add` and `Number.subtract`,
  `Number.isPositive`, `Number.toString`, checked `Number.parse`/
  `Number.parseOr`, and scalar `println`.
- String concatenation, equality, prefixes, substring presence, Unicode ordering, empty queries,
  first/remaining scalar and line views, codepoint conversion, ASCII identifier
  and digit predicates, and Unicode whitespace queries.
- Classes, constructors, declared fields with implicit Unit or scalar literal
  defaults, shared mutation, returned object references, `send`/`send_local`,
  nested receivers, and class-specific selector dispatch.
- Mutable `TokenBuffer` construction, append, next/reset, count, cursor-exhaustion
  queries, newline join, and separator-free text, with shared-reference semantics.
- `SourceCursor` construction, Unicode-scalar peek/next and exhaustion, and
  `TokenCursor` construction, line peek/next, relative lookahead, remaining text,
  balanced call capture and exhaustion. Both expose the read-only, zero-argument
  Number query `position`, counting consumed Unicode scalars or normalized token
  records rather than UTF-8 bytes. Aliases share position; lookahead does not
  advance it and EOF reads saturate. The query exposes existing native cursor
  bookkeeping without changing cursor layout or resource limits. TokenCursor
  also supports `prefix:` with one Number count, measured from its original
  input rather than current position. Negative counts clamp to zero and
  oversized counts to the input count. A private cursor metadata copy performs
  normalized extraction without moving the original or allocating a cursor slot.
- Constructed JSON objects/arrays, typed setters and scalar getters, copied
  nested values, array appends, object extraction, array-to-text extraction,
  deterministic compact encoding and display.
- Named function values emitted by `push_function`, including forward references,
  parameters, returns, local and object-field storage, and bytecode-compatible
  `<Function name>` display. This does not yet add indirect invocation.

Text source snapshots derive the no-carriage-return flag during their existing
strict UTF-8 validation pass. CR-free snapshots can therefore use existing
zero-copy cursor suffix views. CRLF and lone-CR snapshots retain normalization;
binary snapshots, grants, validation charges and resource ceilings are unchanged.
The focused library-filter sanitizer test exercises more than 16,384 retained
segments and mixed CRLF/lone-CR file input under the default native budget. It is
component evidence, not full native compiler or installed-image acceptance.

Functions, locals, and labels use generated numeric C identities; source names
and metadata are never injected into C identifiers. Duplicate functions/labels,
unresolved names, invalid indices/arities/literals, late/duplicate parameters,
and unsupported records fail before returning C output. Unsupported
collections, protocols, indirect
function invocation/closures, other capabilities, and host calls do not fall back
to the Rust VM. The backend is a lowering interface for compiler-produced
bytecode, not a general-purpose bytecode validation or sandbox service.

## HMAC Verification

`Bytes.verifyHmacSha256` takes three borrowed byte values and emits bounded
HMAC-SHA-256 verification, not a Rust callback. macOS uses CommonCrypto and
`timingsafe_bcmp`; Linux uses OpenSSL HMAC and `CRYPTO_memcmp`. The existing
`OOX_LINK_CRYPTO` signal requests Linux crypto linkage. Keys/messages each have
the existing 8 MiB byte ceiling, and signatures must have exactly 32 octets.
Bad tags/lengths return false; bad types/arity, resource failures and unavailable
providers fail closed. No new grant or capability is added. See `bytes.md` for
the language-owned canonical signature decoder and remaining application policy.

Private macOS generated-C sanitizer fixtures pass RFC vectors, decoder
equivalence, mutations, collection pressure, raw-IR type/arity rejection and
exact 8 MiB key/message cases. They do not certify Linux execution, a current
installed image, secret management or complete Session/Audit/Payment providers.

## Function Values

`push_function` resolves only against the normalized module's declared function
table before returning C. Missing names, builtin-only names, and malformed
operands are rejected; generated numeric identities, not source names, enter C
identifiers. Forward references and the existing 512-function boundary are
supported. Function names use the existing JSON codec and Unicode-scalar literal
encoder, including quotes, backslashes, non-ASCII text and long names.

A reference retains its module-local identity and an arena-owned display name.
Object collection reset/sweep scans stop at the highest slot ever allocated,
rather than visiting all 1,024 slots on every collection. The high-water index
never shrinks and is updated on allocation before the object is exposed; slot
reuse, identity validation, root tracing and the 1,024-object limit are unchanged.
After all slots have been used, collection scans the original full range.
The collector traces that name wherever a reference is rooted, including operand
stacks, locals, active call arguments, and reachable object fields. Construction
uses the existing arena/string limits; it does not introduce an unbounded callback
registry. Display preflights the complete UTF-8 name plus its 12-byte envelope
before writing any bytes. The exact 64-KiB output boundary and one-extra-reference
failure are covered without increasing quotas.

`examples/native-functions.oox` exercises forwarding, return values, field
replacement, forward references and 5,000 temporary objects while retaining an
earlier callback. The native engine regression compares output against the host
bytecode VM under ASan/UBSan; a deliberately untraced variant must produce the
wrong output, proving that the fixture actually exercises collection.
The installed-image smoke independently compiles,
lowers and runs this source through the relocated Rust-free launcher, checks
ordinary and sanitized executables, rejects four invalid references, and verifies
deterministic recovery. Its `functionValues` record binds source, IR, C and output
hashes and records `indirectInvocation: true` and three runtime invocation
rejections in freshly regenerated images.

Function references accept `[callback invoke]`, `[callback invoke: argument]`,
and `[callback invoke: first with: second]` (repeat `with:` for further arguments).
Source and bytecode execution use their existing function-call paths. Native
execution indexes a generated, immutable module function table only after checking
the reference kind, nonnegative identity and table bound. Selector shape and
selector argument count are checked before dispatch; the callee checks its own
parameter count. Call depth, instruction/output budgets and active GC roots are
shared with direct calls, not reset at callback boundaries. The fixture retains
a dynamically allocated String argument across another 5,000 object allocations
inside an invoked callback. Negative native tests run under ASan/UBSan.

The existing `Function` type is erased: invocation has static result type `Object`,
not an inferred concrete return type. Owning arguments move conservatively in the
source ownership checker, and borrowed arguments cannot be passed to this erased
owning contract. `invokeBorrowed` and `invokeBorrowed:with:` instead retain caller
ownership and dynamically require declared metadata with all parameters marked
borrowed. Generated native wrappers reject owning/unannotated targets before
entering their bodies; regular calls retain their existing behavior. This does
not establish static typed function inference or mutable-alias checking. See
[native application dispatch](native-http-application.md) for its use in handlers.
Named free functions now carry a function-level record before
their parameter records:

```text
signature {"parameters":"Number\n&String","result":"String"}
```

`[callback signature]` reads that canonical record without executing the target.
It has no arguments and returns `String`; unannotated bytecode returns an empty
string. Source/VM queries reconstruct canonical metadata from declared types;
native lowering emits an immutable signature-query function table. Unknown
identities and invalid selector arity are rejected. User-class message shadowing
is preserved. HTTP registration compares the full request/response/void contract
before changing its route table; this is not static typed callback inference or
capability authentication.

The two JSON string fields retain canonical declared types, including generic
and borrow spelling; omitted return types use `()` so a class named `Unit`
remains nominally distinct from a void return. Native callees validate
argument kinds before executing the body and validate explicit and implicit
returns. Declared classes require exact nominal identity. Supported native types
are Unit, Number, Bool, String, Function, Object, Json, TokenBuffer, SourceCursor,
TokenCursor and declared nongeneric classes. Unsupported types fail lowering;
generic provider types are not silently accepted. This is runtime validation,
not typed function generics, closures, borrow enforcement or a replacement for
the existing `Object` ownership model.

Native metadata decoding uses the existing `.oox` JSON string codec, not
`Json.parse`. It admits only the canonical compact two-field spelling emitted
above, including field order and escaping, and rejects extra fields or trailing
data by reconstructing and comparing the complete record. The codec bounds each
decoded string to 32,768 Unicode scalars. The bootstrap VM's separate metadata
parser accepts JSON formatting variations and has a 32,768-byte aggregate cap;
these are not identical resource profiles.

The bootstrap guards currently support recursive Result payloads, bare Result
values, string-valued Job handles and nongeneric nominal classes. Other
parameterized class/provider types are rejected by dynamic guard validation;
their runtime reification remains a migration requirement, not a completed
generic callback contract.

Legacy hand-authored bytecode without a signature retains its previous unchecked
declaration behavior. The normal compiler emits signatures for named free
functions, not class methods or initializers. The bootstrap VM checks the same
metadata on calls and supports recursive Result payload checks and the current
string-valued Job representation. ScalarVm validates and accounts for retained
signature records but does not yet implement function-reference invocation.

This is indirect dispatch, not callable `Api.get:use:` completion. Handler
registration-time handler validation, native Request/Response integration and application handler
execution remain required. No API, Tool or Job callback is claimed to execute
natively by this change.

The collection probe also exposed discarded standalone constructor statements.
The executable `.oox` compiler now lowers keyword and zero-argument constructor
statements through its existing argument/arity path, emitting `construct` followed
by `pop` rather than silently dropping initialization. Local bindings that shadow
a class name remain ordinary identifier expressions, not extra construction.
`examples/native-constructor-statements.oox` checks loop and conditional side
effects, statement continuation and parameter shadowing in source, bytecode and
sanitized native execution. Installed commands check constructor side effects and
reject missing arguments before bytecode/C output or a build directory is created.

## Native Resource Profile

`SourceCursor.resetTo:` replaces the source view without allocating a cursor
slot or changing its identity. It validates the receiver, arity and String
before mutation, returns Unit, resets position to zero and clears all cached
scan state. Existing aliases observe the reset. Previously returned String
views remain independent roots; the old source is otherwise eligible for
collection. TokenCursor rejects this operation. The cursor reset regression
compares host, bytecode, SourceScalarVm and optimized/sanitized native behavior.
A separate native arena probe replaces 80 MiB of input through one cursor,
preserving an earlier owned view across reclamation within the existing 16-MiB
arena. It does not increase the 8-MiB String or 1,024-cursor limits.

Token lookahead remembers two absolute position/byte-offset pairs per cursor.
Exact hits and closest cached prefixes charge one reuse tick; remaining cold
traversal keeps its original per-token/per-byte charges. Position keys belong
to the immutable source and cursor identity, survive rooted collection, and
reset on slot reuse. Large distances record actual EOF without computing an
overflowing requested position. No new string roots or resource ceilings.
Sanitizer coverage preserves an exact 4100-tick cold scan, requires 2000 ticks
for 1000 repeats, and tests alias advancement, backward/forward queries,
collection, INT64_MAX and forced slot reuse. Layout growth is at most 40 bytes
per cursor on the tested ABI; platform/whole-workload physical memory remains open.

Empty-string concatenation is an immutable identity after both type checks and
the unchanged 8 MiB admission guard. It returns the other operand's span, owner
and metadata without allocation. Both orders and both-empty input are covered;
unknown/CR facts are not promoted. Sanitizer tests check no allocator work for
2000 subview identities, owner rooting across collection, wrong-type/oversized
rejection and exact-limit admission. GC stress still forces nonempty allocations
and asserts that collection actually occurred.

Nonempty concatenation also reuses adjacent views of the same live arena owner
or one explicitly registered immutable source snapshot when the entire combined
range fits that allocation. Snapshot membership scans charge each examined grant.
The existing type and
8 MiB guards run first. Gaps, overlaps, reversed spans, separate owners and
unregistered external spans still copy. Adjacent separate grants are not merged.
CR-free metadata combines both operands;
the result retains the original owner across collection. This lets cursor-based
identifier, number and string accumulation avoid repeatedly copying consumed
source bytes without moving grammar into the host. A small returned view can
pin its whole source allocation; total peak-memory acceptance remains open.
Sanitizer checks include 4096 character appends without allocator work, Unicode,
NUL, CR, fallback cases, snapshot boundaries, collection and exact 8 MiB admission.
On unchanged compiler input, emission entry moves from 45309894 to 42421236
charged instructions, saving 2888658. Full native self-compilation still rejects
at the unchanged instruction ceiling; no production timing or peak-memory claim.

Immutable strings carry a conservative CR-free fact. Literals, scalar character
views and number/JSON encoders establish it; concatenation and all buffer result
paths combine facts across every contributing span. Raw input/arbitrary spans
remain unknown. Cursor joins can return proven CR-free spans with one tick,
unchanged ownership and the same 8 MiB guard, without rescanning for CRLF.
CR-membership queries similarly answer false in one tick. Unknown/CR-bearing
inputs keep charged scans and normalization/copy behavior. Sanitizer tests cover
fact propagation, expanding contiguous views, unknown-input parity, retained
view rooting, and both limit paths. The flag fits existing value-struct padding
on the tested macOS ABI; a legacy-layout size comparison verifies this. Other
platform layout and whole-workload physical-memory acceptance remain open.

Single-byte substring searches memoize two immutable spans per byte value in
512 fixed metadata entries (no string allocation or retained GC roots). Keys
include byte address, length and owner. Collection clears all entries before
storage can be recycled; views with different lengths remain distinct. Hits
charge cache probes, while misses retain two ticks per compared byte. Needles
of at least four bytes in spans of at least 64 bytes now use a byte-oriented
Boyer-Moore-Horspool skip search with a fixed 256-entry automatic table. Needle
preprocessing, alignment probes and every compared byte charge `tick`; shift
arithmetic checks the remaining span before advancing. Other multi-byte searches
retain the original comparison loop. Both paths keep instruction/deadline guards,
length-aware NUL handling and UTF-8 byte-substring semantics. The table adds a
fixed 256 `size_t` values to one runtime call's C stack, not arena allocations or
retained roots; whole-workload physical-resource acceptance remains open.
The generated-runtime sanitizer test checks alternating hits, eviction, NUL and
high-byte queries, shorter aliases, and reuse of the exact reclaimed address
and owner with changed contents. A focused ASan/UBSan differential test covers
17,160 deterministic arbitrary-byte cases plus UTF-8/NUL, repeated-prefix,
threshold and boundary cases. A 32 KiB late match stays below 20,000 charged
steps; an adversarial repeated suffix still exhausts its explicit 20,000-step
test budget. The existing default-profile exhaustion case now uses a leading
mismatch and repeated suffix, which is expensive for reverse comparison rather
than the old forward scan. Total native memory acceptance remains open.

Buffer join/text can reuse one immutable arena span when every token has the
same live owner, adjacent byte ranges and exact separator bytes. Bounds checks
stay within that owner's block, and the result retains it through collection.
Mixed/unowned allocations, CRLF normalization and other layouts keep the copy
path. Unicode/NUL, blank lines, character concatenation and sole-result rooting
after 70000 temporary allocations are sanitizer-tested. This may pin the original
block longer than a copied result; whole-workload memory acceptance remains open.

Constructed JSON objects and arrays share 1024 non-moving container slots and
65536 entry slots. Both are collectable, including strings held only as keys
or values, and JSON reachable only from object fields. A bounded worklist traces
nested JSON snapshots before sweeping strings. Direct aliases share mutation;
`setJson`, `appendJson`, and `object:` deep-copy nested values. Self-insertion
therefore snapshots the old value rather than forming a cycle. Partial copies
root both source and destination through collection. Replacement reuses an
existing key's entry. Objects maintain UTF-8 key order, matching host encoding.
JSON entry mark-reset and sweep stop at the highest slot ever allocated. This
monotonic high-water mark never decreases on collection; unvisited slots above
it have never been allocated. Allocation order and the 65536-entry capacity are
unchanged, and a saturated table retains full-table scans. The focused
`native_json_gc_high_water_preserves_roots_reuse_and_exact_capacity` test compares
bounded and original full scans in normal and ASan/UBSan builds, covering roots,
70000 allocations, wraparound, reuse and exact capacity. Empty-entry collection
saves 131072 instruction ticks; production quotas are unchanged.
Object lookup uses 64 hash buckets with exact decoded-key comparison. The sorted
entry list still owns values and controls encoding order; insertion uses a recent
cursor where possible. Compiler-scale cost acceptance remains separate.

The profile admits 128 nested JSON containers, with leaf scalars not charged
as containers. Encoding counts escaped UTF-8 bytes before allocating, rejects
more than 8 MiB, then writes into one immutable string. Control characters,
quotes and backslashes use JSON escapes; non-ASCII UTF-8 stays literal. Encoding
and copy/entry scans consume instruction ticks. Arrays retrieved through `array:`
return encoded text; objects retrieved through `object:` are independent copies.
`Json.parse` now materializes null and all numeric kinds. Signed `number:` getters
remain i64-only and reject floating or wide unsigned payloads. Parsed floating
values are normalized separately from ordinary language Number arithmetic.
Native JSON calls never use the Rust provider. Heap fragmentation, input-view
pinning, recursive-copy C stack use, and total physical-memory acceptance remain
open; these fixed limits are not compiler/server deployment acceptance.

Source and token cursors share 1024 stable, non-moving slots with distinct kinds
and monotonic identities. Collection reclaims unreachable slots and roots each
retained cursor's immutable input span. Fields can root cursors, and returned
character/token views independently root their input block. Traversal stores a
UTF-8 byte offset and a logical position, rather than copied characters/tokens.
Source positions count Unicode scalars; token positions count lines. Source EOF
is an ownerless NUL character, while token EOF is an ownerless empty string.
Each cursor stores one recently scanned token line's offset, next offset and
normalized length, plus a validity flag. Repeated `peek`/`next` at that offset
reuse the bounds and charge one lookup tick rather than rescanning bytes. A
different offset replaces the entry; cold scans retain byte-by-byte charges.
Metadata cannot retain another allocation, and a new cursor identity resets it
when a collected slot is reused. Collection of a live cursor preserves both
its existing source root and valid line bounds. Sanitizer tests cover repeated
4 KiB tokens, CRLF/blank lines, aliases, collection, exact slot reuse and
unterminated Unicode/NUL/CR input. No cursor or execution ceiling changes.

A separate 512 KiB table holds 8,192 copies of short lines across cursors.
For a view with at least 16 bytes left, a sample of bytes 8 through 15
selects one slot. A hit requires comparing the entire cached line, including
LF, within the current view. A match costs one tick. A miss retains the
per-byte scan charge. The table stores up to 63 bytes including LF, with
one byte for length. It holds no source pointers. Collisions, shortened
views, recycled allocations, long lines and unterminated lines are covered
by [cursor tests](../bootstrap/engine/src/native_cursor_stop_cache_tests.rs).

Token lines strip CR only before LF and omit a trailing delimiter, matching the
host contract. Negative lookahead clamps to zero and large offsets stop at EOF.
Lookahead scans from the current offset; the compiler currently uses small
offsets, but arbitrary repeated distant lookahead is not constant-time. All
line scans and join/call capture loops consume instruction ticks. Remaining and
call capture materialize normalized newline-joined text within the string bound.
Input views pin their original allocation; fragmentation and compiler-scale
memory/cost acceptance remain open.

String allocations of at least 4 KiB prefer a cached large free span and split
from its tail. Collection selects the largest span during its existing bounded
coalescing pass; it does not add a full-list best-fit scan to each allocation.
Bulk claims leave the small-allocation cursor unchanged, so subsequent tiny
roots can occupy leading holes rather than pinning the preferred bulk span.
Splitting that span for a small claim updates the cached descriptor to its free
remainder. An unavailable/undersized preferred span falls back to the existing
bounded search. Strings never move, identities and rooted views are unchanged,
and descriptor, 8 MiB string and 16 MiB arena limits remain fixed. This placement
policy does not guarantee that every fragmented free-total allocation can fit.
Direct emitted-runtime sanitizer coverage checks preferred-span selection,
independent small placement, cached-span splitting, zero-size claims, rooted
views, exact-fit descriptor exhaustion and full coalescing.

Token buffers use 1024 non-moving buffer slots and 65536 shared token-entry
slots. Unreachable buffers and entries are reclaimed rather than charged for
the process lifetime; live exhaustion fails explicitly. Each buffer admits at
most 8 MiB of token UTF-8 bytes including join separators. Even an empty token
after the first consumes one separator byte. Appends validate the bound before
mutating the list. Tokens are immutable string spans rooted by retained entries;
object fields can root buffers, and returned tokens independently root strings.
Collection traces objects, then buffers and token strings, before sweeping.
Reset rewinds without clearing, and appending after exhaustion advances the
cursor to the newly appended token. Exhausted reads return an ownerless empty
string. This fixed storage profile still needs compiler-scale resource acceptance.

The fixed profile admits 512 program functions and selectors (including 25
builtin selectors), 256 names per local/label/class/field table,
256 call arguments, 1024 live operand values across calls, 1024 live
local bindings across calls, 256 active calls, 50 million executed instructions,
and 65536 output bytes. Stack/local charges are released on return. Values
retain runtime kinds; reading an unbound local, wrong arithmetic/branch kinds,
arity mismatches, and underflow terminate with a `native-error` diagnostic and
a nonzero exit. Arithmetic guards avoid signed-overflow undefined behavior,
including minimum and maximum integer operands.

### Native IR Recovery Boundary

The native lowerer admits `call Function.invokeAsElse N` for callback, contract,
fallback function and the remaining callback arguments (`3 <= N <= 256`). All
three function references must have identical declared parameter/result
signatures before either callback body executes. Both selected callbacks retain
the same parameter/result guards as `Function.invokeAs`; the contract body is
never invoked. The source API `Function.invokeAsElse` now emits this opcode,
with contract arity, known argument types and result inference checked by the
`.oox` compiler. Source interpretation and the bootstrap VM also execute it.
The source contract must be a bare unshadowed global function; dynamic callback
and fallback values are admitted by signature at execution.

Only explicit `Runtime.fail` transfers to the nearest active boundary. The
boundary restores the live frame chain, call depth and operand/local counters,
then invokes the fallback with the same arguments. The fallback runs outside
its own boundary; its failure propagates to an enclosing boundary or terminates
normally when none exists. Nested success preserves the enclosing boundary.
Arguments, including the fallback reference, remain rooted across collection.
No instruction, memory, output or execution-time quota is reset. Contract errors,
invalid runtime values and internal/resource failures remain fatal. Object
mutations, prior output and external I/O are not rolled back; no descriptor
transaction or request-wide cleanup is claimed.

```sh
node scripts/native-recovery-smoke.mjs /absolute/path/to/native-image
```

The focused verifier compiles ordinary source with the native frontend without
rewriting compiler-produced bytecode. It checks twelve source rejections and
twelve normal/ASan/UBSan executions, including the packaged fixture's Unit/Bool
results and retained nominal mutation. Source and bootstrap-VM parity have
separate engine tests. Public language HTTP dispatch now wires the checked
fallback and independent handler-failure accounting. Fresh image
`build/install/native-http-recovery-2026-10-08` passes nineteen native recovery
assertions, fatal handler quota exhaustion and sixteen failed/following TCP
requests in normal and ASan/UBSan builds. This does not migrate default host
command dispatch, complete physical-resource acceptance or establish overall
production readiness.

### Bounded Literal Assembly

Literal scalar initializers are assembled in chunks of at most 1024 scalars,
then joined once. This avoids repeated whole-literal copying during combined
compiler-entry lowering without changing generated C, the zero sentinel or
native resource limits. Empty literals and exact chunk boundaries are retained.
The differential verifier covers ten cases through 32,769 scalars, including
Unicode and controls, with byte-identical C and normal/ASan/UBSan output checks:

```sh
node scripts/native-literal-chunk-smoke.mjs /absolute/path/to/frontend-image /absolute/path/to/baseline-lowerer /absolute/path/to/candidate-lowerer
```

### Fatal Diagnostic Contract

Native internal errors and `Runtime.fail` share a stack-only diagnostic writer.
Each message is bounded to 4096 bytes including `native-error: `, a final newline
and, when needed, ` ...[truncated]`. C0 controls and DEL are escaped as lowercase
`\xHH`; literal backslashes are doubled. Valid UTF-8 scalar sequences are never
split at the truncation boundary. Empty explicit failures retain `runtime failure`.
This changes native diagnostic presentation, not failure or recovery semantics.

The writer attempts one POSIX write with stderr temporarily nonblocking and
SIGPIPE blocked. Original descriptor flags are restored. A full or closed pipe
may discard the diagnostic; failed or partial writes immediately terminate with
status 1 using `_Exit`, bypassing exit handlers and buffered stream flushing.
Successful writes retain normal `exit(1)` behavior. This is best-effort pipe
backpressure handling, not a bound on filesystem/device I/O latency or sanitizer
startup, nor request-local callback failure containment. `Runtime.fail` remains
process-fatal outside the explicit native IR boundary. Language HTTP handlers
now use that checked boundary; fatal resource/contract errors still terminate.
No heap allocation or language
instruction budget is needed by the diagnostic writer.

Verify a matching native image with:

```sh
node scripts/native-failure-smoke.mjs /absolute/path/to/native-image
node scripts/native-runtime-fail-smoke.mjs /absolute/path/to/native-image
```

The first verifier requires Python 3 for inherited POSIX pipe process probes,
plus the existing Node/C compiler tools. A test-only C entrypoint handshake
applies pipe pressure after sanitizer startup, before application execution;
ASan itself can block before `main` on an already-full blocking stderr pipe.
It checks exact escaped/truncated bytes
in normal and ASan/UBSan executables and full/closed pipes in blocking and
nonblocking modes, including preservation of shared descriptor flags and skipping
buffered stdout flushing when the diagnostic sink is unavailable. The second
retains checked-call rejection and unreachable-code coverage, and verifies prior
buffered output is preserved when a fatal diagnostic succeeds.

The built compiler currently has 316 messages plus its initializer and entry
function. The wider program tables admit that shape without increasing local,
argument, call-depth, instruction, memory or output budgets. The packaged
`native-program-tables` example exercises the earlier 311-function compiler shape;
the current compiler has 318 functions after adding bounded scope/condition capture, overlapping scope restart, shared emission names and cache membership.
Per-function banks/frames and deployment budgets remain separate acceptance
requirements.

The real compiler artifact now emits compilable C with configuration/filesystem
declarations preserved and enforced. It also natively compiles the C-emission
driver and its imports after flattening the backend's nested instruction
dispatcher. The resulting bytecode exactly matches the package artifact. Once
seeded as C, the native driver emits working hello C under explicit grants,
without the Rust VM during that execution. `media/native-driver-emit.ooxh` is a
repository-only seed recipe. Full compiler and driver C regeneration now pass
the unchanged 80-million instruction profile. Name tables use first-character
membership buckets to guard direct JSON numeric index lookup. Missing names never
invoke the native JSON getter, which deliberately rejects missing fields.
Newline/carriage-return records and empty queries retain the legacy linear
fallback; duplicate names retain their first index. Parameter and constant
initialization each traverse one cursor, and top-level C assembly uses
`TokenBuffer.text` instead of repeatedly copying the growing output. Compiler C
remains byte-identical. A diagnostic build measures 72747298 charged instructions
and 1349684 stdout bytes for compiler C emission; uninstrumented admission is
verified separately. `node scripts/native-bootstrap-verify.mjs` builds both explicit
C seeds, checks current source compilation against package bytecode, regenerates
both C files, and repeats compilation/emission with the regenerated binaries in
an empty environment and isolated working directory. It never calls the Rust
launcher. Initial C seeds, native installed CLI integration, physical resource
acceptance, and Linux/staging evidence remain separate gates.

The root `oox-native.oox` joins the compiler and backend. Explicit modes are
`bytecode` (source to IR), `lower` (IR to C), `compile` (source to C), `build`
(source to executable), and `build-bytecode` (IR to executable). Build modes use
explicit publication/compiler/directory grants; see [Native Compiler Build](native-compiler-build.md). A granted
empty mode also selects compile; an omitted configuration key is a native error.
The combined image declares filesystem access, so even unsupported-mode checks
need a source grant at native preflight. No mode grants ambient filesystem access.
Ordinary nested-import source-to-C and executable output pass the default profile.
Self-regeneration uses separate bytecode/lower executions with the compiler
profile, not a fresh budget inside a combined compile execution. Two native
generations reproduce 693234 transport IR bytes and 1739767 C bytes exactly.
Diagnostic work counts are 76186830 and 66403814; production quotas are unchanged.

The package manifest declares and builds this entrypoint at the host VM's unchanged
50000000-step limit. A regression test bootstraps the compiler in `.oox` first,
then compiles the combined entrypoint at 49762015 steps; both stages retain that
limit independently. Native bootstrap verification requires the fresh package
artifact and passes all 20 stages, including two combined generations and nested
source execution. The initial C seeds and installed Rust CLI remain explicit
dependencies rather than being silently counted as eliminated.

### Standalone Compiler Image

Export a new, owner-local image only after fresh native bootstrap verification:

```sh
node scripts/native-bootstrap-verify.mjs --export /tmp/oox-native-image > /tmp/oox-native-bootstrap.json
node scripts/native-compiler-image.mjs verify /tmp/oox-native-image
node scripts/native-compiler-image-smoke.mjs /tmp/oox-native-image
```

To build a separately trusted, relocatable verifier from a trusted compiler
image, without Rust or Node in the build/verification execution path:

```sh
sh scripts/build-native-image-verifier.sh /absolute/path/to/trusted-native-image /absolute/path/to/new-verifier-directory
/absolute/path/to/new-verifier-directory/oox-image-verify /absolute/path/to/candidate-image TRUSTED_MANIFEST_SHA256
```

The expected digest must come from a separately trusted channel. This native
tool checks the current format-3 manifest/payload/bootstrap-report policy and
fixed OS file/execute metadata; it never executes candidate entrypoints.
It does not sign images, eliminate the shell adapter or provide an atomic live
directory check. See [Standalone Native Image Verifier](native-image-verifier-tool.md)
for the success/failure contract, tests and remaining package lifecycle gates.

The destination must not exist; the exporter refuses existing directories and
dangling symlinks. Version 2's nine payload files contain the native executable,
installed command launcher, four
compiler/backend sources, IR, generated C, and bootstrap report. `manifest.json`
records platform, architecture, exact paths, sizes and SHA-256 digests. Verification
rejects symlink payloads, duplicate/unknown/traversal manifest paths, altered
payloads and disagreement with bootstrap source/C/IR fingerprints. This is local
integrity evidence, not a signature or proof of release authenticity. Do not use
an untrusted manifest as an authenticity authority.

The smoke verifier copies the image outside the checkout, reproduces its bundled
IR/C exactly, and compiles and executes a hello program. Native executions use an
empty environment, isolated working directory and explicit source/config grants.
Node orchestrates verification/export, and a host C compiler links emitted C;
the installed native executable itself requires neither Node nor Rust. Existing
`bin/oox` package/server commands are not replaced. Initial seed production,
native CLI/provider migration, physical resource acceptance and Linux/staging
acceptance remain open.

### Native Compiler Commands

Version-2 and version-3 images include `bin/oox`, with no Rust fallback. The launcher translates
arguments into the existing `.oox` entrypoint's explicit mode/config/source
contract. It does not implement parsing, imports, type checking or lowering.
`bytecode` emits IR, `compile` emits C, `lower` consumes IR and emits C, `build`
creates a new directory containing `program`, and `run` compiles and executes a
temporary native program. Builds refuse existing destinations, including dangling
symlinks. Compiler-result diagnostics become stderr plus exit 1, invalid output
envelopes fail closed, and native runtime failure statuses propagate.

The launcher now uses separate `bytecode` and native `build-bytecode` stages for
`build`, `run` and `serve`. Only generated IR and config/profile options reach the
second stage; fixed C-compiler argv, result checks and executable admission belong
to `.oox`. The shell supplies grants and startup/publication/cleanup, not direct
C-compiler execution. Unsupported older entrypoints fail without a host fallback.
Separate stage budgets and source diagnostics remain unchanged. Raw C-emission
commands retain their stdout ceilings; build mode publishes C privately instead.

Executable compiler body scanners reject EOF before a required opening or
closing block instead of silently emitting a partial body. This covers
functions (including unused functions), nested control-flow blocks, classes,
initializers and messages. A truncated imported library `main` also fails rather
than being hidden by entrypoint filtering. These diagnostics propagate through
the `.oox` compiler into `bytecode`, `compile`, `build` and `run`; no partial
artifact is forwarded or build destination published. Existing block scans are
reused, and failure state resets for the next compilation. This is truncated-body
hardening, not proof of complete syntax-parser parity or balanced-delimiter
validation for every malformed grammar form.

`build`, `run` and version-3 `serve` execute source-to-IR and IR-to-C as separate checked native
invocations, then link. Intermediate IR stays in private scratch storage and is
never forwarded as application output. Each invocation retains its resource
profile and deadline; there is no mid-execution budget reset or increased quota.
The source-to-IR invocation receives the caller's import-source grants. The
automatic IR-to-C invocation receives only its generated `program.ooxbc` source
grant, while preserving literal config and resource-profile options. Carrying
import snapshots into lowering adds charged grant membership scans and can
exhaust the compiler instruction budget during self-build. Direct `lower`
commands retain explicitly supplied source grants; application grants after
`--` remain separate. Launcher tests cover this boundary for build, run and serve.
Use `--resource-profile compiler` for compiler-scale builds (80 million
instructions per stage), including building the bundled compiler itself with
explicit grants for its imports. The stdout-only `compile` command remains a
single combined invocation and is not the compiler-scale self-build path.
The current generated native C also exceeds the default output budget for the
hello example. Select the compiler profile for the C-generating commands below;
the default profile's limits are unchanged.

```sh
image=/absolute/path/to/native-image
"$image/bin/oox" run /absolute/path/to/hello.oox --resource-profile compiler
"$image/bin/oox" build /absolute/path/to/hello.oox /absolute/path/to/new-build --resource-profile compiler
"$image/bin/oox" bytecode /absolute/path/to/hello.oox > /tmp/hello.ooxbc
"$image/bin/oox" lower /tmp/hello.ooxbc --resource-profile compiler > /tmp/hello.c
```

The root source is granted under its basename. Imports still require explicit
logical-path/physical-file grants; there is no ambient directory scan:

```sh
"$image/bin/oox" run /absolute/path/to/main.oox \
  --resource-profile compiler \
  --source nested/library.oox /absolute/path/to/nested/library.oox
```

Options after the input are compiler grants/options. For `run`, a standalone
`--` separates application grants/options; without it, the application receives
no grants. Compiler option values equal to `--` are retained as values, not
separators. Configuration, source grants and resource profiles on either side
are independent. The root source and compiler imports are not granted to the
application, and application files are not granted to the compiler.

```sh
"$image/bin/oox" run /absolute/path/to/site.oox \
  --source nested/library.oox /absolute/path/to/nested/library.oox \
  -- --config site.title "Personal site" \
  --source assets/page.txt /absolute/path/to/assets/page.txt
```

`run` and version-3 `serve` support application forwarding. With `build`, invoke
`new-build/program` with explicit native `--config`/`--source`/`--listen` grants
and optional `--connection-bytes` allowances. Application
arguments are validated by the compiled runtime before language entry, including
capability declarations, duplicate grants, source confinement and budgets.
Configuration values travel in process arguments; this interface is not a
secure secret-delivery provider. Do not treat it as encrypted credential storage
or protection against host process-argument inspection.

### Native Serve Command

Version-3 images add `serve <source> [compiler options] -- <application grants>`.
The command selects the service profile only for the compiled application and
requires exactly one explicit `--listen` grant after the separator. Application
profile overrides, missing/duplicate listener grants, incomplete grant triples
and unknown grant flags fail before compilation. Endpoint, timeout, capability
and byte-budget admission remain the generated runtime's responsibility.
No package scanning, automatic import grants, model hydration or Rust VM
fallback is supplied. Existing version-1/2 images remain verifiable and do not
advertise this command.

The packaged `runtime/native-server.oox` uses public `&Request -> Response`
handlers on the language-owned HTTP server for `/`, JSON `/health` and a
plain-text `/echo/:value?q=...` decoding route. HEAD inherits the GET route,
preserves the returned body's octet length and suppresses body transmission.
The echo route treats decoded input as text, not HTML. Method/error handling
remains in the shared router and transport:

```sh
image="$PWD/build/install/native-http-recovery-2026-10-08"
set -- --resource-profile compiler
for name in http-server http-transport http-application http-request-framing \
  http-body-framing http-host http-response-framing http-public-response http-router \
  http-header-fields http-media-type http-form http-url-encoding http-legacy-url \
  http-public-request json-string-codec http-api; do
  set -- "$@" --source "$name.oox" "$PWD/runtime/$name.oox"
done
"$image/bin/oox" serve "$PWD/runtime/native-server.oox" "$@" \
  -- --listen 127.0.0.1:3000 1000
```

The first stdout line is the bound port. Normal application exit preserves its
status. Launcher SIGINT/SIGTERM cancellation sends SIGTERM to its current child,
waits for that child to exit and removes private build scratch. The launcher
exits 130/143 respectively; a started service can drain and report `stopped`.
Normalization avoids inherited ignored SIGINT in POSIX background children
before their handler is installed. Cancellation during compilation terminates
that stage instead of starting a listener. Further signals are ignored during
cleanup; forced escalation still belongs to an external supervisor.

The bundled entry uses the imported language-owned public Api provider and
borrowed Request/returned Response handlers. This does not migrate unimported
legacy host Api behavior, default Rust-host command dispatch, AI/job providers
or the manifest `serve` application. Those remain zero-Rust migration gates.
Compiler and application executions
have empty environments; the C linker uses `/usr/bin/cc -std=c11 -O2` with its
temporary directory explicitly set to the private staging directory. Signals
stop and reap the launcher's direct active child before scratch cleanup;
process-tree containment remains a platform-provider acceptance gate.
POSIX shell/utilities and the host C compiler are temporary platform orchestration
dependencies, not language/runtime replacements. Owner: release-engineering;
removal gate: language-owned process/filesystem packaging providers and the full
native CLI lifecycle in migration phases 4/5. Normal repository `bin/oox`,
package/server/AI commands and runtime providers still require migration. Old
version-1 images remain verifiable but do not claim these commands.

`Tcp` calls now lower to a bounded socket adapter with an explicit listener
grant and raw-byte reads; request admission and response construction stay in
`.oox`. See [the TCP provider contract](native-tcp-provider.md). This does not
migrate the production `serve` command or make the native profile a long-lived
server. Final C assembly uses the existing TokenBuffer builder instead of
repeatedly concatenating complete output prefixes; arena quotas are unchanged.
The normalization buffer is released after its joined module is retained, and
final assembly releases fragment buffers after retaining their text. This
shortens emitter root lifetimes without moving owned strings or changing limits;
the arena can still fail a large allocation when its free space is fragmented.

After native C seeds and package IR have been refreshed, a development binary can
be built without invoking the Rust launcher:

```sh
./build/native-driver --resource-profile compiler \
  --config native.input entry.ooxbc \
  --source entry.ooxbc "$PWD/build/bytecode/oox-native.oox.ooxbc" > build/native-entry.c
cc -std=c11 -O2 build/native-entry.c -o build/oox-native
./build/oox-native --config compiler.mode compile \
  --config compiler.input examples/hello.oox \
  --source examples/hello.oox "$PWD/examples/hello.oox" > /tmp/oxide-hello.c
cc -std=c11 -O2 /tmp/oxide-hello.c -o /tmp/oxide-hello
/tmp/oxide-hello
```

This is a capability-granted source-to-C development path, not an installed
native replacement for package management, the web server, or AI providers.

The real compiler artifact emits C with configuration/filesystem
declarations preserved and enforced. Native compilation of `hello.oox` produces
the same bytecode plus the CLI print transport newline. Uninstrumented native
self-compilation now exactly reproduces the full artifact with explicit
`--resource-profile compiler`: 80 million charged instructions and 2 MiB stdout.
Omission or `--resource-profile default` retains 50 million instructions and
64 KiB stdout. Both profiles keep the 16 MiB arena, 8 MiB string admission,
180-second deadline and other quotas. The profile grants no capabilities and
cannot be selected through Config or environment. Missing/unknown/duplicate
profiles fail preflight before source acquisition; the flag may precede, follow
or separate grant triples. Physical resource and cross-platform acceptance are
still open.

### Service Request Epochs

Generated server executables also accept `--resource-profile service`. It must
be selected explicitly by the host, requires a declared server capability and
the existing explicit listener grant, and is not selectable through Config or
environment variables. Pass it to the application, not the compiler invocation:

```sh
./build/site --resource-profile service --listen 127.0.0.1:3000 1000
```

The application still owns its accept loop. Immediately before each accept
attempt, with the previous connection closed, this profile renews the instruction,
180-second time, stdout and aggregate TCP-byte counters. It runs root-preserving
collection in the new epoch; collection itself is charged to that epoch.
The limits stay at 50 million instructions, 64 KiB stdout, 16 MiB TCP input/output,
the fixed 16 MiB arena and existing object/buffer/cursor/JSON quotas. Connection
byte grants, handle generations and live application values are not reset.
An accept attempt is the boundary, not a parsed HTTP request; multiple requests
on one connection would share an epoch. Idle accept timeouts also renew only
when the application explicitly calls accept again.

Default/compiler profiles remain process-scoped. Accepting with an open handle
still fails before renewal. Resource exhaustion remains process-fatal; this is
not request-fault isolation, a supervisor, concurrency, or
migration of the production `serve` command. Physical and indefinite-lifetime
acceptance remain separate gates.

Explicit service executables install SIGINT/SIGTERM handlers after listener
admission. The handler only sets a volatile `sig_atomic_t` stop flag. Listener
polling observes it; active connection reads/writes retain their original
deadline and quotas so an exchange can drain. The next closed-handle accept
closes the listener and returns Number `-1`, including repeated stopped accepts.
It does not hide an accept with a live handle. Default/compiler signal handlers
are unchanged. There is no automatic second-signal force exit or supervisor.

Native C assembly now transfers literal/body buffer fragments directly into the
final buffer instead of materializing two large intermediate strings. Generation
returns before final text assembly, and borrowed name/return-type metadata is
released. The public `lower` result remains a single String with identical
ordering and diagnostics; arena, string, instruction and output limits are not
increased. Exact combined compiler bootstrap is the regression gate for this
allocation-lifetime change.

The native bootstrap verifier records eight uninstrumented execution samples
across seed and regenerated binaries: compiler self-compilation, backend-driver
compilation, compiler C emission and driver C emission. Its C resource probe
uses `wait4` child usage and a monotonic clock, normalizing macOS byte RSS and
Linux KiB RSS into bytes. Wall time includes fork/exec/wait; CPU times and peak
resident bytes belong to the child. Measurements exclude the C toolchain,
Node verifier, aggregate concurrent memory, deployment footprint and long-running
server behavior. The probe has a separate 190-second watchdog, forwards
interruption, kills/reaps timed-out children, and does not change the native
180-second execution deadline or any resource profile. The report identifies
the probe source hash and C build flags. Source grants are immutable snapshots;
changing tracked repository inputs during verification rejects the report.
`physicalResourceAcceptance` remains explicitly false until actual target-host
acceptance criteria and evidence are complete. Probe and strict report-decoding
tests run with `node --test scripts/native-resource-probe.test.mjs`.
Probe setup/supervision failures now emit operation-specific stderr diagnostics
for PID channels, signal setup, clocks, fork, process-group setup and wait calls,
while retaining exit 70 and the existing successful report schema. Tests verify
closed/broken PID-channel diagnostics and 100 alternating fast-leader/background
descendant lifecycles. An earlier background test exited 70 once without a
diagnostic; subsequent focused/full runs pass, but its cause remains unresolved.
These checks improve observability, not proof of race freedom or descendant
containment. Existing native measurements remain tied to their original probe
source hash; no fresh full-runner measurements are implied by these tests.
A test-only C wrapper now calls the real `waitid`, then substitutes `EIO` after
the leader is waitable. The fixture has already started a background descendant
holding inherited pipes. The test requires exit 70, a wait diagnostic, prompt
pipe closure and no successful measurement record. This exercises the
observation-error teardown branch without a production injection option; it
does not emulate every wait failure, prove descendant reaping or explain the
earlier intermittent exit 70.
The forwarding signal handler now saves and restores `errno` around its `kill`
call so it cannot overwrite interrupted code's error state. A test-only C
wrapper forces `kill` to fail with `ESRCH` and checks errno preservation for
group/direct-child forwarding, timeout-to-SIGKILL mapping and the no-child case.
This fixes error-state clobbering, not a proven cause of the earlier exit 70;
fresh target-host measurements and lifecycle acceptance remain separate gates.
Post-observation process-group cleanup now refuses a successful measurement on
unexpected `kill` errors, emits a cleanup diagnostic and still reaps the leader.
`ESRCH` is accepted; Darwin `EPERM` is also accepted because zombie-only groups
retained for accounting return that error even for signal-zero probes. This
exception cannot distinguish every genuine macOS permission refusal and is not
cleanup certification. A test-only wrapper performs real cleanup before
substituting `EIO`, checking exit 70 and no measurement without leaking its
worker. Focused tests pass on macOS and offline Linux ARM64; feature-macro guards
allow the included-source fault wrappers to compile under glibc's strict warnings.
Final measurement publication checks both `fprintf` and `fflush` and returns
exit 70 when either reports failure, after group cleanup and leader reaping.
Tests cover injected write/flush errors and an actual closed stderr descriptor.
A flush failure may leave partial or complete report bytes: callers must still
validate supervisor status, not accept a record solely because it parses.
Diagnostics cannot be guaranteed on a failed stderr channel, and this check
does not certify durable delivery or change default SIGPIPE behavior.
The full script suite subsequently reproduced a fast-leader failure with
`native resource probe parent setpgid: Operation not permitted`. An owned Darwin
zombie-group diagnostic also found `getpgid` can return `ESRCH`; group lookup
alone is not a validated recovery policy. The parent setup race remains open.
The focused macOS rerun also reproduced child `setpgid` returning `EPERM`; both
sides of group establishment need investigation, not just a parent zombie
exception. Report-publication tests pass on both macOS and Linux ARM64, but the
macOS lifecycle regression remains a failing gate.
The subsequent startup-handshake change replaces the competing parent/child
`setpgid` calls. A private pipe keeps the child from executing until the parent
has successfully established its group and written a one-byte admission token.
Group errors now refuse execution without accepting `EACCES` or `ESRCH` as
successful setup. Pipe/group/admission errors stop and reap the waiting child;
both pipe descriptors are closed before exec. The supervisor ignores SIGPIPE
for publication errors, while the executed child restores its default behavior.
Tests cover injected pipe/group/admission failures, descriptor closure, existing
signal/timeout handling and 1000 alternating fast leaders/background workers.
This removes the competing setup calls implicated by the observed failures;
passing repetitions are not proof of all startup race freedom or escaped-group
containment. Darwin cleanup `EPERM` ambiguity and fresh native measurement
acceptance remain separate gates.
Startup fault coverage now includes a real broken-reader pipe: a test-only
wrapper kills the waiting child, observes its exit without reaping, then performs
the actual admission write. The supervisor returns 70 rather than dying of
SIGPIPE, emits a startup-publication diagnostic and never executes the command.
Additional wrappers deliver SIGINT/SIGTERM immediately after pipe creation
(before fork) and after group setup (before admission), 25 repetitions for each
combination. They require cancellation status, no command output, an untimed-out
resource record and prompt pipe closure. Cancellation may be represented by
explicit child exit or signal termination; both must match supervisor status.
These are test-only interleavings, not proof of every scheduling outcome, syscall
failure or escaped descendant. No production fault-injection interface is added.
Three further records cover nested-module compilation, lowering and execution;
the sample executable uses the default profile. Sample source/library hashes
and `exactNestedImportExecution` are included in the evidence report.

A four-profile probe is available as `node scripts/native-self-profile.mjs`
(after refreshing release bytecode and generated native C). On the current
compiler, a one-billion instruction ceiling and 8 MiB stdout ceiling permit
exact full self-reproduction in the unchanged 16 MiB arena at 66229568 charged
steps. Large string requests (at least 4096 bytes) now split from the trailing
edge of the selected free block, leaving its leading remainder available for
small strings. Owners/views never move; descriptor failure precedes mutation and
exact fit needs no descriptor. The previous leading-only allocator failed a
469072-byte request despite 15589754 free bytes and required a diagnostic 64 MiB
arena to finish. Placement now resolves that measured workload, not all possible
fragmentation. The enlarged instruction/output ceilings are diagnostic variants,
not changed production defaults or physical-memory acceptance. The script
records all four results and requires actual compiler-contract success as well
as exact output; focused
tests run with `node --test scripts/native-self-profile.test.mjs`. See
`docs/production-readiness.md` for the measured source hash and reproduction
commands. A diagnostic-only
generated C trace previously placed the failing call in `validateIfConditions:source:calls:`,
reached through `bytecodeText` and `emitBytecode`. Field lookahead eliminated
full-suffix materialization in syntax/top-level field scans and advanced the
probe beyond its previous `syntaxDiagnostic` stop. Forward declaration-scope
capture then advances it beyond static-call validation. Function-call scopes are
now captured lazily without ordinary suffix copies. Diagnostic instrumentation
now measures 43607334 charged steps before function-call validation, including
20964426 in static-call validation. Exact-delimited cache membership avoids
repeated token cursor creation. Reusing current function names then advances the
probe past returned-call validation. Condition capture is now bounded for
ordinary scopes/tails. Overlapping scopes now restart over the original token
stream without copying the suffix, including lazy lookup at its saved position.
Condition scopes are now captured lazily at their first `if`; the final unused
scope is retained for cache compatibility. The latest probe enters static
validation at 22499455 steps, function validation at 35372053 and condition
validation at 40634233 (preceding condition entry 40898101). Validation and
emission share one explicit combined name scan; direct emission scans fresh input.
Declaration lookahead replaces three per-token pending flags with identical
malformed-token behavior. Scope-demand condition capture now completes condition
validation. Emission now starts at 45309894 steps. Native normalized cursor views
previously saved 436117 emission-entry instructions on unchanged compiler input.
Shared exact-line name membership now avoids ordinary catalog scans throughout
validation/emission; its 694981 earlier emission entry uses slightly changed source
and is phase evidence rather than a fixed-input benchmark. Field emission completes
and reaches initializer scanning at 45614483. The bounded character-search cache
saved 6742 emission-entry steps on unchanged compiler input. Per-cursor line bounds
reuse now saves another 409476 on unchanged input, with original cold byte-scan
charges and one tick per hit. The first candidate charged all cold lookups too
and regressed by 340050; it was rejected and the cold-cost test prevents recurrence.
The fresh generated C matches the diagnostic candidate after diagnostics/trailing
whitespace removal.
Static/function call validation now checks EOF directly, retaining final scope
cleanup and previous-token state. Comparing the prior and updated compiler
binaries against identical current compiler input saves 343423 emission-entry
steps (47373921 to 47030498). Differential host tests reconstruct the old loops
and compare diagnostics/caches/cursor exhaustion, saving more than 50000 steps
per pass on 20000 tokens. Conservative CR-free metadata then saves another
455698 emission-entry steps on unchanged compiler input (47030498 to 46574800).
Initializer entry advances by 1234531 steps (48113942 to 46879411). The sole
class initializer completes, and diagnostic capture of its 6563-byte constructor
bytecode matches the persisted host artifact exactly. Class-message emission
starts at 48976961. The unchanged 50-million-step budget still exhausts at
50000001 in message-body call-argument emission (`bytecodeCallPushes:`).
Empty-concat identity then saves 118916 emission-entry steps on identical input
(46574800 to 46455884 in the paired instrumented run). Initializer entry advances
from 46879411 to 46760473 and class-message entry from 48976961 to 48857384.
At the same 50000001-step exhaustion, allocation requests fall from 279334 to
238865 and cumulative requested string bytes from 7348938 to 5335285. Both
partial runs collect 14 times; these are cumulative requests, not peak-memory or
full-workload acceptance. Generated C differs only by the identity branch.
Balanced first-character keyword dispatch halves host classification work over
28672 differential inputs (2233900 to 1108100). Prior and updated native
compiler binaries run against identical current compiler input reach emission
at 46617934 and 45648991 respectively, saving 968943 steps. Initializer entry
is 45953580 and class-message entry 48056498. These paired measurements use
cleared environments, explicit source grants and bytecode-printing mode; the
changed compiler input must not be compared directly with preceding phase
samples as a fixed-input benchmark. At 50000001, the latest failure is in
`bytecodeNextSemicolonStatement:buffer:` within nested `bytecodeIfOpen:` and
else/body emission. Two-entry native lookahead offsets then save 339097
emission-entry steps on unchanged compiler input (45648991 to 45309894).
Initializer entry is 45614483 and class-message entry 47717401. Static-validation
entry is unchanged; function-validation entry advances by 263868. At 50000001,
the latest named frame is `bytecodeNextStatement:` within nested if/else/body
emission. Full artifact emission remains incomplete.

The language-owned compiler's transient arity cache is now partitioned into
selector buckets that preserve exact/colon-extension dependencies. Matched
native probes on identical modified compiler input enter emission at 42550705
before and 42550886 after (181 more instructions), but reach
`lexCursor:buffer:` publication at 49599666 and 49265239 (334427 saved). At the
unchanged ceiling, publication entries increase from 83 to 90, not completed
messages. The optimized failure is uncached `bytecodeMessageArity:` lookup within
value-message/return emission. This compiler-input revision is not comparable
to earlier phase samples as a fixed-input benchmark. Fresh candidate bytecode
and C match release artifacts exactly; the uninstrumented self probe still
rejects without a complete artifact. Native-server, full self-reproduction,
output-profile and physical-memory/timing acceptance remain open.

Cold compiler arity queries now lazily index ordered declarations and extend the
index during matching publications. Changed input tables rebuild it; CR-bearing
tables retain linear lookup to preserve terminal-CR normalization. Exact/prefix
precedence and reset semantics remain unchanged. On identical modified compiler
input, emission entry costs 588 more instructions (43114476 to 43115064), while
matched `bytecodeAllowedDatabaseSelector:` publication saves 87109 (49841962 to
49754853). The unchanged budget admits 83 publication entries instead of 78;
these are not completed messages. This source revision is larger, so comparison
with preceding revision counts would not be a fixed-input benchmark. The latest
diagnostic leaf is nested else/if statement emission; the uninstrumented compiler
still rejects without a complete artifact. The isolated indexed lookup costs
172 host instructions, but index construction and extra retained storage remain
part of full workload timing/physical-memory acceptance, not a readiness claim.
Contiguous buffer views avoid eligible
allocations/copies. Direct scope exhaustion checks avoid per-token language
wrapper calls and recover 241306 condition-entry steps; source changed, so this is
phase-entry evidence rather than a fixed-input native benchmark. Direct condition
exhaustion checks preserve final cache capture and save more than 50000 steps in
a same-input differential test. Scope-demand capture saves 67006 instructions on
100 static-only declarations while preserving final cache state and scope-dependent
checks. Bounded field capture now retains one cursor and collects only the
declaration through its first semicolon, avoiding repeated remaining-class copies.
Canonical field-index membership now avoids the language record scan and retains
fallback handling for unusual record/name forms. Cursor joins retain rooted views
for already-normalized spans and copy when CRLF normalization is required. The
8 MiB join limit still applies to both paths. Returned remaining/call spans survive
70000 temporary allocations after cursor/source release under sanitizers. The
latest exhaustion is in class-message emission. Constructor bytecode is verified,
but full class/artifact emission and native self-reproduction remain unproven.
Full compiler-scale
memory and instruction acceptance remain open. The earlier
pre-sharing probe reached emission name collection; this is not a completed
native phase gate. Earlier source-changing phase entries are not fixed-input
benchmarks; the latest cursor-view comparison uses unchanged compiler input.
Reducing message-body emission cost is the next target.
Full compiler-scale
resource acceptance and native self-reproduction remain open.

### Explicit Native Grants

`Clock.now` and `Id.new` now lower under `capability time_random`. Applications
select wall-clock and OS-entropy authority independently with
`--time-random system none`, `--time-random none system`, or
`--time-random system system`. Missing, duplicate, invalid and undeclared grants
fail closed; denied providers cannot be called. Compiler/application `--`
separation also applies to this grant. See
[Native Clock And Identifiers](native-time-random.md) for contracts, fault tests
and the remaining default-host/platform boundaries.

Generated programs accept `--config KEY VALUE` and `--source LOGICAL_PATH HOST_FILE`
triples. Config values are explicit arguments, not environment lookups. Each
source grant snapshots one explicitly selected regular UTF-8 file before language
execution; no language-controlled path reaches `open`. `Config.get` fails on an
absent key. `File.exists` reports granted logical paths only; `File.read` fails
on an ungranted path. Immutable source views survive string collection.

Configuration/filesystem declarations are required for their calls and grants.
Unknown/duplicate declarations, duplicate grants, malformed arguments and
unsupported capabilities fail closed. Each declared capability requires at
least one grant. Grants are validated before constants or language entry runs.

There are at most 256 config bindings and 256 source snapshots. Config keys/values
and source content have separate aggregate 8 MiB byte ceilings, additional to the
16 MiB reclaimable arena. OS argument limits may be lower. Logical paths have at
most 4096 Unicode scalars and reject absolute paths, empty/dot/parent components,
backslashes, colons and controls. Explicitly authorized host locators may be
absolute and have a 16384-byte limit. The final component uses `O_NOFOLLOW`;
parent directory symlinks are not a root-confinement guarantee. Non-regular files,
invalid UTF-8 and observed size changes fail. Same-size concurrent writes are
not guaranteed to form an atomic snapshot. Snapshots are freed at process exit.

```sh
env -i ./build/native-capabilities --config native.mode native \
  --source examples/hello.oox examples/hello.oox
```

Sanitizer tests cover provider execution and rejection/count/byte boundaries.
Optimized test execution additionally emits the actual native compiler and
checks small-input bytecode reproduction under the unchanged host deadline;
debug emission of the full compiler exceeds that deadline. CI independently
emits/builds/runs the native compiler against `hello.oox`.

Integer parsing reads the entire length-aware byte span, accepts an optional
ASCII sign and leading zeros, and rejects empty/sign-only input, non-ASCII
digits, whitespace, trailing NUL, and signed 64-bit overflow. Accumulation is
unsigned and checked before multiplication; the negative endpoint is handled
without negating `INT64_MIN`. `parse` terminates on invalid spelling; `parseOr`
returns the Number fallback on invalid spelling but always validates both
operand kinds. Each scanned digit consumes a native instruction-budget tick.
Parsing does not allocate arena bytes or use locale-sensitive C conversion.

Operands and locals use shared 1024-value banks. Each function has a fixed
256-slot binding map and one reused 257-value argument array; generated
instruction count does not add per-instruction argument arrays or local value
storage to the C frame. Host compiler/ABI overhead still needs platform resource
acceptance.

Classes, fields, and selectors use numeric identities, with 256 class/field
names and 512 selectors. Class members lower to direct functions with an implicit `self` binding;
that binding shares the 256-local-name budget. Method/initializer arities are
checked at entry. Wrong receiver kinds, absent fields/selectors, and constructor
arity failures terminate without falling back to the host VM.

There are 1024 non-moving object slots, each with 256 field-value slots and
declaration flags. Object identity is a separate monotonically increasing
signed 64-bit counter; reusing storage does not reuse identity. Exhaustion
collects and retries once, then reports an object-budget error when all slots
remain reachable. A bounded worklist traces object fields, including strings,
shared references, and cycles, before sweeping objects and string blocks.
Constructors and message helpers root receivers and arguments during field
initialization and nested calls. Discarded cycles can be reclaimed. This fixed
layout adds bounded object-bank storage but is not compiler/server physical
memory acceptance.

Object printing follows bytecode's `<Object #identity>` display, not the source
runtime's `<ClassName>` display. That existing source/bytecode display parity
gap remains open; field/message result parity and identity retention are tested
separately.

Strings are byte spans, not zero-terminated C strings. Embedded NUL, UTF-8
scalars, combining sequences, CRLF, and empty strings retain their spelling.
Literal scalar arrays live in static read-only storage. Module constants are
materialized once before entry execution; loads copy immutable spans.
Character/line views borrow stable arena bytes and survive function returns.
Concatenation and number/codepoint conversion allocate into a fixed 16 MiB
non-moving heap, collecting unreachable allocations before rejecting when full. Each composed string
is capped at 8 MiB, and each decoded literal at 1,048,576 Unicode scalars.
There are at most 65536 allocation/free-block descriptors. Allocation uses a
rotating free-block search; descriptor or contiguous-byte exhaustion triggers
mark/sweep and adjacent-free-block coalescing, then one allocation retry.
Roots include all module constants, active operand/local bank entries,
argument arrays for calls in progress, and reachable object fields. Views preserve their backing allocation
identity, including empty views; they do not own separate buffers. Return
values are pushed before another allocation can collect them. No relocation
or reference-count provider is used. Collection and metadata scans charge the
instruction/deadline budget. Empty new strings need no allocation descriptor.
Fragmentation can still reject a request despite sufficient total free bytes;
views pin whole backing allocations. These limits and tests do not establish
compiler-scale physical-memory or long-running server acceptance.
Output counts UTF-8 bytes plus newlines, not scalar count.

The emitter now consumes each function body with one cursor and assembles code
in a buffer instead of reconstructing the cursor/output prefix per instruction.
The backend files live beside runtime helpers to reuse a sibling import without
relaxing parent-directory import rejection.

Run the string/HTML example after building:

```sh
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-strings-emit.ooxh > build/native-strings.c
cc -std=c11 -O2 build/native-strings.c -o build/native-strings
./build/native-strings
```

The sample prints the HTML heading, scalar `128512`, ` site`, `alpha`, `true`,
parsed minimum integer `-9223372036854775808`, and overflow fallback `73`.

The storage sample preserves borrowed and returned slices while discarding
over 150 MiB of cumulative allocations, then performs 70000 number-to-string
allocations to exercise descriptor reuse:

```sh
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-storage-emit.ooxh > build/native-storage.c
cc -std=c11 -O2 build/native-storage.c -o build/native-storage
./build/native-storage
```

Its expected output is `A`, `A`, and `reclaimed`, on separate lines.

The object sample exercises scalar field defaults, aliased mutation, nested
receiver dispatch, reachable cycles, and 5000 discarded self-cyclic objects:

```sh
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-objects-emit.ooxh > build/native-objects.c
cc -std=c11 -O2 build/native-objects.c -o build/native-objects
./build/native-objects
```

Its expected output is `changed!`, `second`, `2`, `2`, and `1`.

The buffer sample exercises exhaustion, append-after-exhaustion, reset,
separator-free text, and 1500 discarded buffers while retaining the original:

```sh
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-buffers-emit.ooxh > build/native-buffers.c
cc -std=c11 -O2 build/native-buffers.c -o build/native-buffers
./build/native-buffers
```

Its expected lines are `true`, `2`, `first`, `second`, `true`, `third`,
`firstsecondthird`, and `first`.

The cursor sample checks Unicode traversal, source EOF, CRLF normalization,
relative lookahead, nested call capture without consumption, and retained
cursor state across 3000 temporary cursor allocations:

```sh
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-cursors-emit.ooxh > build/native-cursors.c
cc -std=c11 -O2 build/native-cursors.c -o build/native-cursors
./build/native-cursors
```

Its expected lines are `65`, `65`, `128512`, `true`, `0`, `prefix`, `rparen`,
`true`, `lparen`, `lparen`, and `false`.

The JSON sample exercises nested copy semantics, independent extracted objects,
array-to-text extraction and retained values across temporary container collection:

```sh
./bin/oox vm-bootstrap runtime/native-driver.oox --harness media/native-json-emit.ooxh > build/native-json.c
cc -std=c11 -O2 build/native-json.c -o build/native-json
./build/native-json
```

Expected lines are `after`, `independent`, `true`, and
`{"child":{"name":"before"},"values":[7,{"name":"after"}]}`.

It prints `<h1>Objective Oxide</h1>`, `128512`, ` site`, `alpha`, and `true`.

The monotonic 180-second deadline is checked every 1024 instructions. Blocking
OS writes are not cancellable by this guard. This is a separate native profile,
not proof of equivalent ScalarVm encoded-character limits, physical-memory
acceptance, configurable deployment budgets, or production-safe execution.
C stack usage and target compiler optimization remain resource acceptance work.

## Verification And Remaining Gates

`compiler-native-c`, `native-numbers`, `native-strings`, `native-storage`, and
`native-objects` package harnesses
cover source and executable-compiler-produced emission, rejection, reset, and
sample behavior. The engine test
`native_c_backend_runs_compiler_output_without_a_vm` first compiles the backend
through `.oox` compiler code, emits C, invokes `cc`, and executes the result with
an empty environment under address and undefined-behavior sanitization. It
compares native output with the host VM across 275 strings, including all
codepoints 0..255, supplementary/maximal scalars, combining sequences, NUL,
CRLF and whitespace. It checks surviving return/local aliases, exact arena
admission, 8 MiB composition rejection, exact 65536-byte output followed by
rejection of another newline, wrong kinds, malformed literal escapes, numeric
endpoints, and deterministic recovery. This test requires `cc` and its sanitizer
runtimes.

The same differential test checks native `Number.parse` and `Number.parseOr`
against the host VM over signs, leading zeros, both integer endpoints,
overflow, sign-only/empty strings, whitespace, exponent/decimal/hex spelling,
Unicode digits, and embedded NUL. Sanitized failure cases cover strict parse
errors and wrong operand kinds, including a non-Number fallback paired with
both valid and invalid text. Lowering rejects incorrect arities before C
execution. The packaged string sample also exercises both number operations.

Storage pressure coverage retains local slices, returned views, pending
operand values, and constants across repeated collection while allocating
over 150 MiB cumulatively. A separate 70000-allocation test exceeds descriptor
capacity, forcing metadata reclamation before the byte heap fills. Existing
8 MiB composition and live-heap exhaustion failures still run under sanitizers.

Class differential coverage executes real compiler-produced nested borrowed
message arguments, scalar/implicit Unit field defaults, class-specific selector
dispatch, shared mutation, reachable graphs, unreachable self-cycles, and
monotonic identity preservation across slot reuse. Dynamic strings held only
in object fields survive repeated collection. Failure cases check wrong
receiver kinds, missing fields/selectors, arity errors, live graph exhaustion,
duplicate/malformed class metadata, and recovery.

Buffer sanitizer coverage compares aliases, cursor exhaustion/reset,
append-after-exhaustion, Unicode, NUL, join/text and display against the host VM.
It retains buffers only through object fields and strings only through tokens,
then verifies returned strings and exhausted empty values across collection.
It allocates 70000 temporary buffers and 70000 subsequent strings, accepts
65536 live entries and rejects the next, accepts exactly 8 MiB of token bytes
and rejects an additional empty token's separator, and checks wrong kinds/arity.

Cursor differential sanitizer coverage checks Unicode/NUL and distinct EOF
values, blank lines/CRLF/lone CR/trailing LF, shared positions/display, negative
and signed-endpoint lookahead, remaining text, nested/unclosed call capture,
field-only input roots, returned views after cursor reclamation, temporary
slot reuse, live-slot exhaustion, wrong kinds/arities and unsupported selectors.

JSON differential sanitizer coverage verifies shared aliases, key ordering,
control/NUL/Unicode escaping, integer endpoints, Bool/string/number getters,
copied children and object extraction, array extraction, self-snapshots,
field-only key/value roots and returned spans, 70000 temporary containers and
70000 subsequent strings, collection during deep copies, exact 128-container
depth and next-depth rejection, live container/entry exhaustion, escaped byte
limits, missing/wrong fields, wrong receiver/value kinds, arity and selector
failures. A focused bootstrap test also verifies local JSON reads/encoding and
self-insertion use the same dispatch contract as general JSON sends.

The platform CI matrix also emits the packaged sample through the executable
compiler, compiles it with `cc`, and checks exact output with an empty
environment. It now generates fresh compiler/driver C seeds and runs the full
two-generation native bootstrap verifier on both macOS and Linux using Node 22.
The JSON evidence artifact records platform/architecture, C seed hashes, all
four compiler/backend source hashes and exact regeneration results. Three
negative verifier tests reject stale compiler bytecode, stale driver bytecode
and changed regenerated C without emitting a success report. The diagnostic
instrumentation tests run in the same step. Adding these CI checks is not
evidence that Linux has passed; an actual completed Linux run remains required.

Linux evidence, fragmentation/resource acceptance, remaining collections, object-display
parity, protocols/indirect function invocation, source mappings,
configurable limits/cancellation, initial native seed provisioning, portable
OS adapters, native server execution, and native release/install integration
remain open. Native compiler and backend regeneration now pass from explicit C seeds,
but this is not a fully self-hosted Rust-free toolchain or production-ready site
runtime. It establishes a direct native execution path to extend toward
that end state.

Local verification on 2026-10-03: 375 engine tests, 64 CLI tests, and 283
package checks pass; 103 sources typecheck. Exact compiler/package reproduction,
isolated installation verification, release audit, and a six-request compiled
HTTP smoke pass (model hydration skipped). Numeric, string, storage, object,
buffer, cursor, JSON, compiler-shaped program-table, and capability examples are independently rebuilt
from the fresh release artifacts and run from `/private/tmp` with an empty environment;
macOS linkage inspection lists only `libSystem`. Linux and full native/compiler
acceptance remain open.

The packaged buffer, cursor, JSON, program-table and capability samples also pass address/undefined-behavior-sanitized
execution. These checks prove the bounded native value/container profile, not native
compiler self-reproduction or production site readiness. The optimized native
backend sanitizer test additionally emits/builds the real compiler and verifies
small-input bytecode reproduction. Independent optimized compiler execution
matches hello's artifact plus exactly one print transport newline.
