# Native JSON scalar storage

The native runtime now has an internal JSON scalar identity for null, Boolean,
String and signed-integer payloads. This is storage/encoding infrastructure for
`Json.parse`, which remains unsupported. The newer
[encoded number layer](native-json-number-storage.md) also retains wide unsigned
and prepared fraction/exponent payloads. Neither layer introduces a public scalar
constructor or establish full JSON materialization or number parity.

## Representation and behavior

Scalar JSON records use the existing JSON heap and entry allocator. They retain
JSON type/identity through generated function parameter and return checks,
message dispatch, `encode` and printing. They do not become ordinary language
scalars. Cloning creates a separate JSON identity while sharing immutable
String storage safely.

The JSON writer now emits null values. Scalar roots encode without an extra
array/object layer. `setJson:` and `appendJson:` unwrap scalar payloads before
storage, so later typed getters see the actual String, Boolean or Number kind.
Null fields remain present to `has:` and fail typed getters. Snapshot behavior
survives later scalar-record payload replacement in the internal fixture.

Scalar setters/appends reject scalar receivers, and `has:` remains object-only.
Malformed scalar construction is refused. Scalar wrappers do not count as JSON
syntax containers for nesting depth. Storage ceilings remain 1,024 JSON heap
records and 65,536 entries; one scalar identity uses one of each. Storing a
scalar in an existing container does not allocate another JSON heap record.
String, encoding and execution limits are unchanged.

The garbage collector marks scalar records and their payloads through the same
root/trace/sweep machinery as containers. Identity reuse clears old entries and
metadata. A String reachable only through a scalar record remains live during
collection and container churn.

## Evidence and remaining gate

The native fixture lowers typed `.oox` bridge functions and calls those generated
functions with provider-created JSON scalar identities. Optimized and
address/undefined-behavior sanitizer builds verify parameter/return typing,
dispatch, printing, all four payload kinds, null fields/arrays, typed getters,
snapshots, owned NUL/Unicode String retention, 5,000-record churn, 128-container
nesting, refusal at 129, full-heap scalar setters and refusal of record 1,025.
Existing JSON index and high-water/exact-entry-capacity regressions also pass.

These original provider/storage tests are separate from the subsequent public
native `Json.parse` implementation. Strict parsing, Unicode/duplicate keys and
[number normalization](native-json-number-normalization.md) now have dedicated
materialization evidence. Parsed-null key-presence fixtures execute natively
rather than accepting compilation refusal. ScalarVm numeric normalization and
broader runtime/platform parity remain open.

Source-bound evidence: `build/verification/native-json-scalars/`. Fresh bootstrap
verification passes 112 checks plus eight retained executions; 434 native
semantic, 935 tooling and 411 package tests pass. Both publication profiles
reproduce 238 artifacts (26,824,422 bytes each), with ten refusal checks passing.
Native entry coverage is still 107/142, and release audit remains 21/29. The
remaining failures are not accepted by this storage checkpoint.
