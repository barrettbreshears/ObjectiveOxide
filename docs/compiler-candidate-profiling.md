# Candidate compiler profiling

The cost diagnostic accepts an optional pinned compiler source without changing
the working-tree compiler or rebuilding the verified producer:

```text
node scripts/native-entry-cost-diagnostic.mjs --local-build BUILD RECEIPT_SHA256 ENTRY --compiler-source CANDIDATE_PATH CANDIDATE_SHA256
```

Use an entry whose admitted closure contains `compiler/ooxc.oox`, such as
`oox-compiler-body.oox`. The diagnostic refuses other closures in candidate mode.
The same candidate bytes compile the entry checker and replace the compiler in
the checked package snapshot. Its own analysis cost is therefore included.

The existing producer remains bound to the physical working tree. Both physical
inputs and the candidate are checked before and after every child invocation.
Candidate files must be regular, singly linked, no larger than 8 MiB, and match
the supplied SHA-256. Symlinks, changed bytes and missing/malformed pins fail.

`inputSha256` describes effective inputs. Candidate reports additionally expose
`physicalInputSha256` and `sourceExperiment`, including the candidate's path and
digest. `candidateSelfReproductionVerified` remains false. The ordinary 80-million
budget and disposable 400-million diagnostic budget are unchanged. Reports remain
diagnostic-only and do not claim production acceptance or full typechecking.

First measure an unchanged compiler snapshot to check the experimental route,
then measure the candidate with the same producer. A worthwhile full-workload
reduction is a prerequisite for promotion, not sufficient release evidence.
After promotion, run compiler conformance, exact self-reproduction, fresh pipeline,
entry/package checks and the relevant release verification. All four
[production gates](finish-plan.md) still apply.

Focused tests: `node --test scripts/native-entry-source-snapshot.test.mjs scripts/native-entry-cost-profile.test.mjs`.
