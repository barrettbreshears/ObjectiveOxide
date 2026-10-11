# Native Bootstrap Report Construction

`runtime/native-image-tool-driver.oox` exposes the internal
`operation=emit-bootstrap-report` operation. `NativeImageManifest.bootstrapReport`
constructs the existing thirty-field report, then validates it through
`NativeBootstrapEvidence.verify` before emitting JSON. Failure exits nonzero
without report output. The report schema and twenty measured stage rows are
unchanged.

## Input Contract

The compiler-profile invocation receives explicit `platform` and `architecture`
config values, a `report.resources` text grant containing raw receipt JSON,
fourteen `bootstrap/<path>` byte snapshots from `bootstrapInputs`, and their
expected SHA-256 config values under the same logical names. Existing entry C,
entry bytecode and source-payload grants support cross-payload validation.

The native method verifies every bootstrap snapshot against its expected digest,
retains each actual digest once, derives artifact byte lengths from raw snapshots,
and constructs hash, boundary, fixed build-flag and claim fields itself. Caller
config values cannot override report claim defaults. Physical resource acceptance
remains false. Resources are inserted as raw JSON rather than parsed and encoded
first, allowing the evidence policy to reject duplicate receipt fields.

Node supplies paths, expected input digests and measured receipts, invokes the
native tool, and transports its accepted report to image export and display. It
no longer constructs the report fields or computes their artifact metadata.
Pretty-printing and export serialization remain transport responsibilities.

## Verification And Limits

`node scripts/native-bootstrap-report-smoke.mjs <trusted-native-image>` compiles
the current driver and exercises thirteen cases in both optimized and ASan/UBSan
builds. Cases cover exact report reproduction, ignored claim overrides, missing
and changed inputs, malformed/truncated resources, unsuccessful/timed-out stages,
wrong output lengths, invalid elapsed time/generation/profile and duplicate
receipt fields. Rejection requires no report stdout. CI runs this check and the
cold-to-image-backed bootstrap chain.

The implementation stays within the existing compiler instruction budget;
retaining fingerprints and using the encoded object's suffix avoids repeated
hashing and quadratic JSON-prefix copying. No resource ceiling is raised.

This is policy validation of explicitly granted snapshots and receipts, not
authentication of their producer or independent execution proof. Existing native
bootstrap execution gates establish regeneration before report emission. Host
receipt transport, startup orchestration, cold bootstrap, executable identity
races, child sandboxing and physical-resource acceptance remain separate gates.
