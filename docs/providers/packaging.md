# Package and release operations (OOX-83)

[ABI index](README.md) · [Package system](../package-system.md)
· [Command dispatch](../../bootstrap/engine/src/main.rs)

The phase 5 owner is `release-engineering`. The manifest harness is
`harnesses/compiler-bootstrap-package-plan.ooxh`. Rust still orchestrates all
commands below by default. A language policy may accept inputs while Rust
performs the I/O, runs that policy and publishes the result. The identifiers
in the last column each describe one remaining check. Existing OOX tasks
cover shared dependencies.

## Admission and boundaries

- **P1** — verify the ordinary manifest handoff against
  `package_admission_graph_profiles_and_repository`. Language
  [NativePackageManifest](../../runtime/native-package-manifest.oox) owns
  name, version, role, main, assets, harnesses, serve harness and linked
  sets. Rust reads at most 1 MiB of regular UTF-8 input, rejects NUL and
  decodes the graph. Standalone language parsing defaults to 262,144
  characters. Limits are 4,096 characters per token, 4,096 directives,
  32 profiles and 64 linked sets. The regression compares every source role,
  ordered path and entry against the repository manifest.
- **P2** — compare the declared import forest with
  `runtime_import_graph_enforces_package_boundary`. Language traversal
  owns graph order, identity reuse and cycles. Rust resolves real paths,
  reads and parses. Declared packages allow 1,024 files, 8 MiB per file
  and 32 MiB total. Unrestricted source imports have their own bounds.
- **P3** — verify selected configuration indices before resolving any
  secrets using `package_configuration_selection_refuses_forged_indices_keys_and_status`.
  Language selection handles profiles, settings and references. The Rust
  host resolves private values and model dependencies. Follow OOX-92,
  OOX-93 and OOX-114 for service integration.

| Protocol | Declared selectors | Implementation and coverage | Next |
| --- | --- | --- | --- |
| `Package` | `name`, `version`, `dependencies` | Manifest fields and model bindings are available to the command host. No general Package receiver dispatch. Test `package_manifest_records_explicit_source_roles`. | P1 |
| `Dependency` | `name`, `locator`, `status` | Compare declarations with the [model registry](models.md). The generic protocol does not supply a resolver. | OOX-113 |
| `Formatter` | `format:` | Rust formats ASTs and directive files. Check `formats_oox_source_from_ast`. | P9 |
| `DiagnosticsReporter` | `error:line:message:`, `warning:line:message:` | Rust reports parser and checker diagnostics through the CLI and editor transport. Compare locations with the [compiler worklist](../compiler-contracts.md). | P11 |
| `LanguageServer` | `hover:line:column:`, `complete:line:column:`, `definition:line:column:` | Rust newline-JSON requests include hover, completion and definition. The protocol spelling complete differs from completion. | P11 |

## Command dispatch and qualification

| Kind | Command | Owner, limit and named check | Next |
| --- | --- | --- | --- |
| CLI | `new` | Rust creates the template and launcher. Verify a fresh directory with `new_project_manifest_declares_runnable_app_shape`. | P4 — run the generated project in isolation. |
| CLI | `host-abi` | Rust reads the versioned family manifest. Check `provider-inventory.test.mjs`. | OOX-134 — reconcile the final adapter list. |
| CLI | `build` | Rust seeds the compiler. The persisted language artifact plans and emits IR and bytecode. Rust verifies order, structure and writes. Libraries may omit main. | P5 — compare native publication with `native-pipeline-package-smoke.mjs` and OOX-91. |
| CLI | `symbols` | Language collectors cap symbols at 4,096 before Rust extraction. Test `package_analysis_collectors_share_source_limits_and_recover`. | P6 — compare the emitted index byte for byte. |
| CLI | `source-digest` | Rust hashes the versioned input stream including ABI and runtime support. See `streamed_package_fingerprints_match_v1_raw_byte_framing`. | P7 — reproduce the fingerprint after one ABI change. |
| CLI | `typecheck`, `typecheck-set` | Rust checks package, linked sets and core symbols. `runtime-native-package-sources.ooxh` checks admission separately. | OOX-72 — qualify linked checks. |
| CLI | `parse`, `compile`, `bytecode` | Source parser and compiler-artifact adapters differ. Check `compiler-bootstrap-package-plan-mixed.ooxh` and `compiler-contracts.mjs`. | OOX-67, OOX-68 — preserve first failure. |
| CLI | `run`, `vm`, `vm-bootstrap`, `vm-artifact` | Rust dispatches source, bytecode and compiler artifact paths. Compare `harnesses/core.ooxh` outcomes and [execution limits](runtime.md). | OOX-70 — verify generated applications separately. |
| CLI | `verify-compiler-artifact` | Rust checks persisted compiler reproduction and package artifacts. | OOX-72 — compare the entire declared output set using `native-pipeline-package-artifacts.test.mjs`. |
| CLI | `harness`, `test` | Language admission and check control, Rust file reads and engine adapters. Harness input up to 8 MiB. | P8 — compare ordered failures and settings isolation with `harnesses/core.ooxh`. |
| CLI | `serve` | Rust loads manifest, main, profile and serve harness. Compare `runtime-http-server.ooxh` with the [server list](server.md). | OOX-95 — verify granted listener startup. |
| CLI | `fmt` | Rust check or write mode, conservative directive handling. | P9 — verify idempotence using `formats_directive_files_conservatively`. |
| CLI | `docs`, `lsp-info` | Rust builds documentation and editor metadata from the graph. Check `release_lsp_evidence_rejects_shadowed_duplicate_keys`. | P10 — verify index and metadata freshness after a declaration change. |
| CLI | `lsp` | Rust owns open, change, close, formatting, diagnostics, document and workspace symbols, workspace diagnostics, semantic tokens and navigation. Limits are 2 MiB per document, 256 documents and 32 MiB total. | P11 — qualify range edits and location preservation in `handle_lsp_request_with_workspace`. |
| CLI | `doctor`, `security-audit` | Rust checks graph and policy including effective profiles. | P12 — compare failures with `security_checks_pass_for_hardened_package`. |
| CLI | `bench` | Rust collects per-source costs and totals. | P13 — reject stale counts with `release_bench_report_requires_exact_sources_bytes_and_totals`. |
| CLI | `load-test` | Rust issues a bounded request schedule. Check deadlines and the 8 MiB response bound. | P14 — verify schedule completeness in `release_load_report_requires_complete_successful_schedule`. |
| CLI | `install` | Rust copies the bundle, launcher, compiler and ABI. Native image preparation has a separate publication path. | P15 — exercise relocation with `installed_package_contents_require_every_source_and_bytecode_artifact`. |
| CLI | `verify-install` | Rust validates layout and stream hashes with 64 KiB reads. See `runtime-native-image-integrity.ooxh`. | OOX-132, OOX-133 — verify trust and execution binding separately. |
| CLI | `release` | Rust gates formatting, doctor, security, build, tests, compiler checks, benchmarks, editor and boundary data, installation and final manifest. | P16 — check that an earlier refusal prevents publication with `release_security_check_rejects_failed_rows`. |
| CLI | `release-refresh` | Rust refreshes local evidence subject to blockers. | P17 — verify stale-input refusal in `release_refresh_blockers`. |
| CLI | `release-audit` | Rust checks required evidence, source identity and report freshness. | P18 — compare missing and invalid reports with `release_csv_files_enforce_exact_limit_type_utf8_and_recovery`. |
| CLI | `staging-audit` | Rust checks submitted operational evidence including recovery chronology. Summary reader ceiling 1 MiB. | P19 — verify inconsistent recovery times in `staging_recovery_timeline_valid`. |

## Platform evidence

The clean macOS arm64 build at `9fa6f45` produced 243 bytecode artifacts.
The manifest lists 146 application entries. The package checks below use the
same production sources and the updated repository regression. Ten harness
checks, five Rust library tests, 37 CLI tests and 174 Node checks passed.
Linux package,
installation, staging and release qualification remain open. No release
metadata was refreshed.

```sh
./bin/oox build
./bin/oox harness harnesses/compiler-bootstrap-package-plan{,-mixed}.ooxh harnesses/runtime-native-{package-manifest,package-sources,image-integrity,image-manifest}.ooxh
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- package_admission_tests:: native_pipeline_inventory_tests::native_package_publication_ package_analysis_tests::
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --bin objective-oxide -- package_manifest_ package_configuration_ package_profiles_ package_analysis_collectors new_project_ formats_ runtime_import_graph_enforces_package_boundary release_csv_ release_lsp_evidence release_symbol_index_check release_bench_ release_load_ release_security_ installed_package_contents_ streamed_package_fingerprints package_digest_changes_when installed_command_comparison install_launcher_execs_
node --test scripts/native-package-*.test.mjs scripts/native-pipeline-package-artifacts.test.mjs
```

SHA-256 is `1051b223a5bff8c578aa71a5f2b9fc924ce1d3fe5eccacdca10621e048956eaf` for
`bootstrap/engine/src/main.rs` and `c4223814568aa39da1f1bb89e9e4d17d732f8c53cddbaf901ef6570b5b0c5c60`
for `runtime/native-package-manifest.oox`.
