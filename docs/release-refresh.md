# Refresh existing local release evidence

`bin/oox release-refresh` refreshes an existing release record and its runtime
boundary without installing or deploying anything. It first runs the same audit
checks used by `release-audit`. Only the six stale package/count fields, runtime
boundary and installation mismatch may be failing. Every other failed check,
including an unknown future gate, blocks publication. Missing release records,
wrong status/identity, failed compiler reproduction, mismatched package artifacts
or stale benchmark/load/security/editor evidence must be resolved first.

The package digest is compared before and after verification. Existing generators
then publish the runtime boundary and release record atomically per file. The
installed command, launcher, bundle and install manifest are untouched. The
installation audit retains its existing checks and can continue to fail.

This command does not run the broader `release` command, formatting, installation,
deployment or promotion. It is an evidence refresh, not a replacement for those
qualification gates. The legacy release record's `status=ready` is required to
already exist; it describes that record and does not prove the zero-Rust product
is production-ready. Run `bin/oox release-audit` afterward to inspect the actual
remaining failures. The original audit criteria and score denominator are unchanged.
