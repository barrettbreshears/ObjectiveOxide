# Native caller profiling

Pass `--retain-failure` to retain the private scratch directory when a diagnostic
fails. Its path is emitted on stderr as a `native-entry-cost-retained-failure`
JSON record. Successful runs still clean up; without the flag, failures also
clean up. This changes neither deadlines nor instruction budgets. Inspect the
retained candidate and generated C before paying to repeat the setup.

The disposable entry-cost diagnostic can attribute one generated helper's
exclusive instruction ticks to its immediate generated callers:

```sh
node scripts/native-entry-cost-diagnostic.mjs --local-build DIRECTORY RECEIPT_SHA256 \
  oox-compiler-body.oox --profile-caller 'OxCompiler::msg::hasDeclaredName:records:'
```

It can also be combined with the existing `--compiler-source PATH SHA256`
experiment option. The target must match a function name in the generated
bytecode inventory. Anonymous provider frames are skipped when finding the
callee and its caller. Root/unattributed callers appear as `null`. These are
exclusive callee ticks, including its anonymous provider work, not invocation
counts or inclusive descendant costs. Caller totals must reconcile exactly with
the selected function's tick total; malformed, duplicate, unknown and
unreconciled records are refused.

Use this report to locate expensive callers, then measure candidate improvements
with the ordinary diagnostic **without** `--profile-caller`. Added profiling
literals/globals can shift native string-cache addresses and therefore change
pointer-hashed cache collisions. The caller profile is not a directly comparable
resource measurement. In the initial compiler run, its count was 89,155,246;
the ordinary control reproduced the qualified 89,160,850 exactly, with identical
ordinary diagnostic C hashes. Both completed reports were identical. The target
accounted for 4,798,042 ticks in the caller layout, led by receiver-message
validation and member registration.

Instrumentation changes only a temporary diagnostic executable. Production
budgets and release artifacts are unchanged. Ordinary acceptance still requires
the actual production-budget entry run; neither a caller profile nor a completed
expanded-budget diagnostic proves admission or production readiness.

If native optimization exceeds the diagnostic build deadline, the optional
`--no-inline-build` switch adds `-fno-inline-functions` to the O2 builds of the
disposable entry tools and diagnostic executable. The report records the exact
`nativeBuildFlags`. It changes no source, instruction limit or execution
deadline, and does not change release build flags. Compare candidates against a
fresh control using the same setting: compiler flags can change string pooling
and pointer-hashed cache collisions, even when generated C is identical.
