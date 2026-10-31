# Native directory publication

`Directory.publishNew(sourceKey, destinationKey)` publishes a complete private
directory tree to a new destination. Both keys require `--directory-new` grants.
The source must have been created by this process, remain owned by the current
user with mode 0700, and still match its recorded filesystem identity. The
destination must be absent. Existing destinations are never replaced.

The operation synchronizes the source directory before committing a descriptor-
relative exclusive rename. Result `-1` means no commit was acknowledged; `0`
means the rename committed but parent synchronization was not acknowledged;
`1` means commit and both parent synchronizations were acknowledged. A zero
result can leave a complete destination present. It must not trigger an automatic
retry or imply rollback. Successful commit transfers owned child-directory
authority to the destination and consumes the source creation authority.

On macOS this uses `renameatx_np` with `RENAME_EXCL`, the exclusive-renaming
facility described by [Apple](https://developer.apple.com/documentation/foundation/urlresourcekey/volumesupportsexclusiverenamingkey?language=objc).
The Linux implementation uses `renameat2` with `RENAME_NOREPLACE`, documented
in the [Linux manual pages](https://www.kernel.org/pub/linux/docs/man-pages/book/man-pages-6.17.pdf).
Unsupported systems fail without a replacement fallback. Local macOS testing
does not establish Linux or physical-storage acceptance.

## Package coordinator

With `package.transaction=true`, set `package.output` to the absolute staging
path and grant that path as `package.stage`. Grant a separate absent final path
as `package.destination`. The coordinator creates the stage, binds each worker's
output-directory snapshot to its identity and mode, and compiles the complete
package before publishing the directory. A successful commit emits a
`native-package-directory-commit` receipt before the package completion receipt.
The verifier requires explicit committed-publication mode to accept that record.

A failed worker leaves the private partial stage unpromoted. A destination that
already exists is preserved. Parents must be trusted; this is atomic namespace
publication, not a hostile-parent race defense, crash-recovery protocol, storage
durability guarantee, or production-readiness declaration.

Run the optimized and sanitizer package fixtures with:

```sh
node scripts/native-pipeline-package-smoke.mjs --local-build /absolute/saved-build TRUSTED_BUILD_RECEIPT_SHA256
```

This verification uses local temporary fixtures and performs no installation,
deployment, compiler-image activation or live-provider calls.
