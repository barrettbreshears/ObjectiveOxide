# JSON key presence

`[object has: key]` returns a `Bool` indicating whether a JSON object contains
the exact String key. It takes one borrowed String argument and does not insert,
clone or modify a field. An existing field counts regardless of its value or
type, including `false`, zero, an empty string, an array, an object or null.

```oox
let fields = Json.object();
[fields setBool: "ready" value: false];
println([fields has: "ready"]);   // true
println([fields has: "missing"]); // false
```

Empty, Unicode and embedded-NUL keys use exact byte-length comparisons. Hash
collisions require exact equality. Non-object receivers, non-String keys and
incorrect arities are rejected. Existing field getters retain their missing-
field and wrong-kind errors; presence does not validate a field's type.

The source interpreter, bytecode VM, language-owned scalar VM and native C
backend implement the operation. Native lookup uses the existing object hash
index and does not allocate an entry. JSON capacity, encoding, depth and
execution limits are unchanged. The semantic checker recognizes the Boolean
result and String key requirement. Its declaration-signature index now uses
presence checks instead of maintaining a parallel newline-delimited key list.

The cross-backend regression covers constructor-created fields, empty/Unicode/
NUL keys, false/zero/empty values, missing keys, readonly key reuse, alias/clone
independence, invalid receivers, key types, arities and scalar-VM recovery.
Optimized and address/undefined-behavior sanitizer native executions are checked.
Native hash-index regressions additionally exercise 2,048 keys and a directly
materialized null scalar stored in an object, alongside collision, cloning,
collection and capacity cases. Native null encoding is verified through the
[scalar storage primitive](native-json-scalars.md); this does not establish a
public native parsing path.

## Native parsing

The native backend now lowers `Json.parse`. Parsed-object null-field presence
and parsed-null receiver rejection execute on all four backends. The original
internal null-field fixture remains storage evidence; dedicated public parser
and [numeric normalization tests](native-json-number-normalization.md) now cover
materialization. ScalarVm normalization, broader runtime parity and production
readiness remain separate unfinished requirements.

Source-bound checkpoint evidence is saved in
`build/verification/json-key-presence/`. It records the passing bootstrap,
434 semantic checks, 411 package tests, 935 tooling tests and artifact parity
separately from the 35 native entry-budget failures, eight release-audit failures
and the then-unsupported native parsing/materialization gates. That original
checkpoint is historical; it does not describe current parser support.
