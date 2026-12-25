# Uploads and media responses (OOX-81)

[Shared sources and scope](README.md) · [Media API](../media.md)
· [Native binary files](../http-binary-files.md)

The manifest points to `harnesses/core.ooxh`. It parses the media example and
executes the delegate upload. [The HTTP protocols](../../stdlib/http.oox)
and [upload policy](../../stdlib/security.oox) describe a wider surface than
the available dispatch. The bootstrap compiler emits Media calls, but
the interpreter alone implements these static calls. Neither the bytecode VM,
ScalarVm nor the native C emitter provides a Media store.

| Protocol | Declared selectors | Operation and limit | Coverage | Next |
| --- | --- | --- | --- | --- |
| `MediaStore` | `saveBase64:` | `Media.saveBase64` takes data **and** a path and returns the path. Rust validates the path, preflights the raw size, admits the MIME header, decodes and publishes. | `media_base64_exact_and_over_limit_across_block_boundaries`, `media_data_urls_are_validated` | OOX-125 |
| `MediaStore` | `saveBase64WithDelegate:path:delegate:` | `Media.saveBase64WithDelegate` takes data, destination and a delegate. The same save helper returns the decoded byte count for progress. | `examples/delegates.oox` in core | OOX-125 |
| `UploadProgressDelegate` | `uploadStarted:`, `uploadProgress:total:`, `uploadFinished:` | Rust calls started before the save, then reports one progress update with both counts equal, followed by finished. Test write failure after started and callback failure after publication separately. | `source_delegate_callbacks_preserve_state_and_object_identity` and the core upload example | OOX-125 |
| `UploadPolicy` | `maxBytes`, `allowMime:`, `rejectMime:` | Declarations only. The effective policy uses the media.max_bytes setting and a fixed data URL allowlist. There is no runtime policy mutation API. | `media_base64_raw_whitespace_and_header_budget_is_bounded` | OOX-125 |
| `MediaStore` | `mime:` | `Media.mime` maps the extension case-insensitively and defaults to application/octet-stream. It does no content validation. SVG is recognized for serving but absent from the upload allowlist. | `detects_media_mime_types` | OOX-125, OOX-128 |

## Storage and serving boundaries

- **Admission** (OOX-125). Rust defaults to a 16 MiB HTTP request limit
  and 12 MiB of decoded media. [media_base64.rs](../../bootstrap/engine/src/media_base64.rs)
  allows at most four encoded symbols per three decoded bytes rounded up,
  plus 64 KiB of header and whitespace overhead. Check size overflow, padding
  and noncanonical trailing bits before publication.
- **Publication** (OOX-125). The Rust
  [writer](../../bootstrap/engine/src/media_publication.rs) and
  [reader](../../bootstrap/engine/src/media_input.rs) anchor paths under
  `media/`. Refuse parent traversal, symlinks, nonregular files and private
  staging names. Keep `media_publication_write_failure_preserves_target_and_unrelated_staging`
  and `media_descriptor_keeps_admitted_root_after_path_replacement`.
- **Explicit responses** (OOX-128). The `ResponseFactory` selector `file:`
  omits the second argument required by `Response.file` (path, content type).
  Source reads the bytes immediately. The VM records a file marker and path
  for the Rust HTTP adapter. File reads use a fixed 12 MiB limit independently
  of the upload setting. See `media_file_response_compiled_http_redacts_read_failures_and_keeps_binary_bytes`.
- **Automatic route and generated images** (OOX-128). Source GET requests
  under `/media/` use `media_response`. Invalid paths give 403, read errors
  give a redacted 404. Generated PNG results include a data URL, path, served
  URL and MIME. Check `media_response_serves_files_from_media_root_only`
  and `generated_image_result_includes_data_url_path_and_served_url`.
- **Native responses** (OOX-128). Reuse the opt-in
  [httpResponseFile](../../runtime/http-file-response.oox) provider. It reads
  immutable granted snapshots, returns 404 on a missing grant and rejects
  unsafe logical paths. The whole binary message must fit the 8 MiB composition
  bound. Qualify live updates and the normal listener separately with
  `scripts/native-http-files-smoke.mjs`.

## Platform evidence

Two media-type harness checks, 26 Rust tests and two Node corpus tests passed
on macOS arm64. The corpus tests compare MIME parsing and limits. Linux, the
native upload path and production file serving remain unverified.

```sh
./bin/oox harness harnesses/runtime-http-media-type.ooxh
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- media_paths_must_stay_under_media_root media_data_urls_are_validated media_file_response_ media_publication_ media_descriptor_ detects_media_mime_types decodes_base64_media_data generated_image_result_includes_data_url_path_and_served_url
RUST_MIN_STACK=16777216 cargo test --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- media_base64::tests:: media_response_serves_files_from_media_root_only source_delegate_callbacks_preserve_state_and_object_identity
node --test scripts/native-http-media-corpus.test.mjs
```
