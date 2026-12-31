# Native Source Collection

`oox-source-collector.oox` supplies a native-only filesystem collector using
`NativeImportGraph`, `SourcePath`, `SourceSyntax` and descriptor-bound
`Directory.captureSourceBounded`. With capture diagnostics enabled, it calls
[`Directory.tryCaptureSourceBounded`](native-c-backend.md#descriptor-bound-source-capture)
under the same grant. `oox-captured-compiler.oox` is an additive compiler entry that consumes
this collection for tokens and debug input. The default host and existing native
entry have not been migrated to it.

A native orchestrator can explicitly forward its held source-directory grant
with `Process.runTextWithSourceDirectory` while keeping the child in a separate
working directory. The child receives a startup-bound descriptor, not the
physical project path or authority inferred from its cwd. See
[Native Process Execution](native-process.md) for descriptor ownership, startup
preparation and per-process quota rules. This primitive is not the completed
capture/body/lowering pipeline.

## Admission And Order

For each previously unseen root-relative path, the collector reads one immutable
snapshot under `min(per-source limit, remaining graph bytes)`. `SourceSyntax`
lexes the original text and parses the entire parent before exposing its decoded
top-level import paths. A malformed suffix after an import therefore refuses
before reading that child. The compiler's lossy token projection is not used as
source-syntax authority.

The parser follows the existing Rust lexer/parser grammar, including unknown
string escapes, escaped physical newlines, literal carriage returns, ASCII-only
identifiers/whitespace, integer overflow, keyword constructors, message selectors,
generic/borrowed types, protocols, initializers and statement forms. This step
checks syntax only. The standalone collector reports a short reason. The
[pipeline](#capture-diagnostics) can request source locations for refusals.
Use `validateSource` on untrusted text. The token-only `validate` helper skips
the source lexer.

The graph owns depth/count/byte admission, active-cycle refusal and dependency-
first publication. Repeated identical resolved paths reuse their first snapshot;
each successful record contains `path`, exact `text`, UTF-8 `bytes`, and the
provider's `device:inode` identity. Successful snapshots also retain decoded
`imports` and the compiler-compatible `lexical` projection. Logical paths, not inode identities, determine
deduplication: hard links with different paths remain distinct sources. Symlinks,
absolute paths, dot/empty components, `..`, backslashes, colons and controls are
not admitted. No canonicalization or path escape fallback is attempted.

Policy or syntax failure returns an empty source array, including when an earlier
sibling was already visited. Fatal provider refusals produce no result report.
Captured text is used directly; it is not reread for publication. This does not
make multiple captures an atomic project snapshot or authenticate their content.

## Limits

The collector accepts positive depth up to 128 and source count up to 4,096;
per-source bytes may be zero through 4 MiB and total bytes zero through 8 MiB.
The provider's existing cumulative 8 MiB/4,096-capture budget is shared with other
snapshots in the same process and is not reset by a new collection. The parser
also limits input to 8 MiB, tokens to 262,144, and recursive parse frames to 128.
It flushes lexical token batches at 16,384 rather than raising native buffer
capacity. Host instruction, time, memory and call-depth limits can refuse earlier.
An input larger than 8 MiB hits existing `Bytes` admission before the language can
return its own byte-limit diagnostic; this boundary is tested separately.

Nested generic types use one recursive call per type. The outer call restores
the incoming syntax depth on success and failure. The VM differential test
uses the compiler's 256-call limit to accept 128 nested type names and reject
129 at the parser limit. Block and message nesting can still reach the host
call limit earlier.

## Native Interface

When compiled through the existing native backend, the collector's entry point
requires `--config collector.entry <relative-path>` and
`--source-directory project <explicit-root>`. Optional configuration keys are
`collector.depth`, `collector.sources`, `collector.sourceBytes` and
`collector.totalBytes`; defaults are the maxima above. Supplied numeric settings
must use canonical integer spelling. An empty optional value uses the default.
Configuration is read only, and private credential grants are neither needed nor
forwarded. This component does not install a new command.

The JSON report has kind `native-source-collection`, format version 1, an `error`
string and a `sources` array. Callers must check that `error` is empty before
using sources: policy/syntax diagnostics are reports, not nonzero process exits.
Provider and invalid-setting refusals remain fatal native diagnostics.

Run `node scripts/native-source-collector-smoke.mjs` for the private fixture
pipeline. Its 223 checks per profile include every prefix of a program with
imports, a class and a function, plus the exact and one-over limits for
import depth, nested types and token count. It uses the C-seeded native
compiler/backend and checks normal plus
ASan/UBSan execution, real compiler-source admission, exact byte allowance,
deduplicated postorder, parent-before-child refusal, no partial result after an
earlier sibling, cycles, depth/count admission, zero-byte files, unsafe/missing/
symlink paths and fresh-process recovery. Ordinary runs use an empty environment;
sanitized runs add only `ASAN_OPTIONS=symbolize=0` and
`UBSAN_OPTIONS=halt_on_error=1`, matching existing fixture conventions. Memory and
UB checks remain active, sanitizer recovery is disabled and stderr must be empty.
The server-platforms CI workflow runs this smoke check after building package
artifacts and native compiler/backend C, and retains its report and stderr.
Updating that workflow is not evidence of a completed remote or Linux run.

## Capture diagnostics

The staged pipeline requests `compiler.capture.diagnostics=1` from the
capture worker. On a lexical or grammar error the worker uses the failing
token index to replay the same immutable string with the same lexer. The
second scan counts Unicode scalars from one, treats CR and tabs as one
column each and starts a new line on LF outside strings. It never follows
an import, stores a second token stream or rereads the source file. An
unfinished string points to its opening quote. A syntax error at EOF points
just past the last character, including any trailing whitespace or comment.
The collector keeps its existing short error for independent callers.

When requested, the worker can return a source refusal instead of a capture
receipt. It writes `oox-source-diagnostic 1`, LF, one canonical JSON object
and a final LF. The worker completes with empty stderr and publishes none
of the lexical, discovery or debug files. A syntax report contains the
logical `path`, positive `line` and `column`, fixed `message` and `token`.
For syntax errors, only an unexpected scalar or an overflowing decimal of up
to 128 digits can supply token text. Longer integers retain the location and reason.
A cycle report contains only `path` and `message`. Its path identifies the
source already active on the import stack.

For a missing import the report names the logical importer in `path` and
the decoded import spelling in `token`. The collector saves both at the
resolution step so a missing child of `dir/lib.oox` reports the spelling
used in that file. A root-level importer may also report a refused path
with a single leading `../` and a valid relative suffix. The collector
never looks up that path. Both import reports disallow backticks in the
spelling. Missing entry files and other unsafe paths stay generic.

An invalid UTF-8 report names the affected source and contains `offset`
and `length`. The offset counts bytes from zero. A zero length identifies
an incomplete sequence at EOF. Other lengths range from one to three.
The pipeline checks that the affected bytes fit the 4 MiB source limit.
The provider checks the allowance and file stability before decoding.

The pipeline validates the child status and output before interpreting a
report. It requires unique keys, the exact canonical encoding, a safe
relative path and a known message with the corresponding token shape.
It then exits with status 1 and a single `native-error` diagnostic on
stderr. It never publishes a capture receipt or starts the body compiler
for these refusals. Arbitrary worker stderr, process failures, symlinks and
other I/O errors still produce a generic stage error. Successful captures use the
unchanged receipt protocol below.

## Preparation Handoff

`oox-compiler-capture.oox` is a native preparation entry, not a replacement for
the public compiler command. `CapturedCompiler.prepare:` consumes the admitted
immutable graph and produces the exact dependency-ordered compiler tokens,
entry-first discovery metadata and legacy debug records. The existing
`CapturedCompiler.compile:` path keeps its previous validation order. The
independent `CapturedBytecodeCompiler` in `oox-captured-bytecode.oox` performs
body validation/emission without importing a collector or raw grammar parser,
and without reopening source files.

The body compiler checks top-level function, class and protocol names for
duplicates after the collector removes imported entry points. Separate
classes may use the same message name. It collects class and protocol names before checking declared
types, including nested `Result` and `Job` arguments. It checks claimed
protocols against declaration metadata, tracks lexical locals during emission
and validates named calls against the captured graph before publishing the
module. A helper outside that graph cannot satisfy a call.

The body opts into source diagnostics before checking declarations.
An unknown static call reports the qualified target without argument
values. Recognized host operations that lack a bootstrap implementation
still produce an unsupported-call error. Bootstrap compilation and the
explicit linked reporter keep their existing messages. The
[semantic checks](compiler-contracts.md#semantic-refusals) compare the
source command's refusal with Rust before any artifact is published.

`CapturedDispatch` indexes the fields, initializers, message signatures
and named functions in the captured graph. Initializer arguments match by
position. A message must match the receiver type and the complete selector,
including later labels. A function passed to `Job<T>.onComplete:` must
accept one compatible job argument and return `Unit`. A class can declare
its own unrelated `onComplete:` message.

The checker follows typed parameters, local aliases, known return types
and field projections as it reads expressions. It records assignments and
ownership transfers by token position so a nested call can move a local
before the next argument reads it. Two fields on one local share a root.
Shared borrows can overlap. An exclusive borrow ends at the end of the call.

`CapturedOwnership` starts with fresh bindings for each function, initializer
and message. A direct assignment takes effect at the semicolon, after the
right-hand side has been checked. Each branch begins with the same incoming
bindings. A possible move or borrow survives the join, including a move
inside a loop that might execute zero times. The pass tracks direct
transfers of known owned values and catches escapes of borrowed locals
through returns, field stores and owning arguments. See the [type and
dispatch checks](compiler-contracts.md#types-signatures-and-dispatch-oox-68)
and [ownership cases](compiler-contracts.md#ownership-and-control-flow-oox-69)
for the measured scope and remaining limitations.

The preparation entry takes `collector.entry`, the existing collector limit
settings and a `--source-directory project` grant. It requires three explicitly
granted, non-executable destinations:

```
--output compiler.capture.lexical <lexical-file>
--output compiler.capture.discovery <discovery-file>
--output compiler.capture.debug <debug-file>
```

Each file retains the existing 8 MiB publication bound. The output is plain
UTF-8, not a JSON-escaped bundle or a token stream squeezed through stdout.
Only after all three publications return exactly 1 does the producer print a
small JSON receipt with kind `oox-compiler-capture`, format version 1, entry,
each role's byte count/SHA-256 and `sourceGraphSha256`. The latter starts with
SHA-256 of `oox-compiler-source-graph 1\n` and folds each discovery-ordered source
as SHA-256 of `previousDigest\npath\nsourceDigest\n`. Source digests cover the
exact captured UTF-8 bytes, not later filesystem contents or inode identities.

The receipt is the commit acknowledgement, not an atomic multi-file rename.
Failed later publications may leave earlier files visible. A consumer must
require a successful trusted producer run with empty stderr, validate receipt
kind/version/entry and all role sizes/hashes, then consume immutable snapshots.
A receipt establishes syntax/capture, not successful semantic compilation.
`CompilerCapturePublisher` and the body compiler are trusted in-memory APIs;
arbitrary caller-created JSON or tokens are not external admission evidence.

`CapturedBytecodeCompiler.compileCapture:` owns receipt validation in `.oox`.
It uses the unique-key language JSON parser, not a host JSON parser, with a
65,536-byte receipt limit, 64 items and depth 4. It admits only the ten protocol
fields and requires the exact canonical receipt plus one LF, including role
byte counts and hashes over the supplied immutable text. Missing zero-length
fields, duplicate keys, extra fields, altered framing and noncanonical encodings
are refused before body compilation with a fixed diagnostic. The source-graph
digest must be 64 lowercase hexadecimal characters; its presence does not
authenticate an untrusted producer. Public readback still needs an explicit
authority and immutable-snapshot contract; ordinary output grants remain
write-only and must not silently become read grants.

Run `node scripts/native-compiler-capture-smoke.mjs` for native preparation and
isolated body-stage comparisons. Each normal and ASan/UBSan variant runs 52
checks, including diagnostic framing without publication for a malformed
parent and child, exact reproduction of both stage units, Unicode entry paths,
source mutation after capture, a 2,100,038-byte lexical payload larger than the
2 MiB stdout limit, digest substitution, malformed parents/children, missing
output grants and symlink refusal. Receipt policy executes in the production
body core. The actual `oox-compiler-body.oox` production entry now consumes
explicit read-only artifact snapshots and verifies bytecode publication; no
generated test body driver substitutes for it. See
[Native Artifact Inputs](native-artifact-inputs.md) for its bounds and authority.
Both variants keep the compiler resource profile unchanged. The sequencing
script remains verification orchestration, not the public command.
Trusted production orchestration, the staged command, image inventory and the
required full staged self-build remain integration gates; this component does
not certify their completion.

## Remaining Integration

The captured compiler preserves the legacy DFS token separators and library-main
stripping, entry-first discovery metadata, and debug locations from captured,
unstripped source text. Reversing postorder is not equivalent for shared imports.
It uses the same compiler body validation/emission method as the file-backed
entry, with no `File.read` fallback. Collection publication, entry identity and
missing-capture errors are checked before consuming records.

`SourceSyntax.compilerTokens` publishes only after complete raw-source admission.
Its grammar stream remains separate from its compiler projection: placeholders
admit escaped physical newlines without confusing them with token separators,
while the compiler projection preserves exact literal spelling. Only import
strings need decoded values. ASCII primitives replace per-character language
wrappers without broadening identifier or whitespace admission. Failed validation
publishes neither imports nor compiler tokens; reuse clears both publications.

Consecutive identifier continuations, digits and exact ASCII whitespace now use
`SourceCursor.takeAsciiWhile:` with alphabets selected by the language-owned
lexer. Unicode boundaries, integer overflow checks, lexical token limits and
whole-parent grammar admission are unchanged. Native alphabet validation and
source scanning are still metered; this does not widen a compiler budget or
turn failed staged self-reproduction into an optional check.

Run `node scripts/native-captured-compiler-smoke.mjs` for complete legacy-output
comparisons using only a source-directory grant during captured compilation.
The check first regenerates the current compiler from the retained C seed and
requires exact self-reproduction. Fixtures cover shared imports, independent
branches, library mains, CRLF/Unicode, semantic refusal, empty libraries, the real
compiler source and malformed-parent refusal before a missing child. Normal and
ASan/UBSan runs retain the existing compiler resource profile and strict stderr
checks. This is not installation, image export, or default-host migration.

The compiler's field scanner conservatively filters irrelevant rows and keeps
one exact-source/class-bound declaration position, not a global field-type memo.
Different source contents or class names cannot reuse that position. Existing
malformed-depth behavior and first-class precedence remain tested. Argument scans
also filter only irrelevant rows; delimiter/depth rules and limits are unchanged.

Routing the existing native command/image and default launcher through captured
loading remains open. Whole-compiler regeneration and all existing resource gates
must pass for each changed source state. Default Rust-host removal, current Linux and
physical-resource evidence, sustained soaks, staging/clean-host/model acceptance,
and release/install acceptance remain separate requirements. This module alone
does not establish production readiness or zero-Rust completion.
