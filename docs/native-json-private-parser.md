# Native JSON document materializer

`json_parse_document` constructs native JSON heap values directly from document
text and now backs public `Json.parse` lowering. This document retains the path
used during private implementation. Number conversion and provider schema checks
are described in the [normalization contract](native-json-number-normalization.md).

The implementation consumes one complete document, allows only JSON whitespace,
and rejects missing separators, trailing commas/data, raw controls, malformed
UTF-8, invalid escapes and unpaired surrogates. It decodes surrogate pairs and
embedded NUL, including keys. Object insertion uses decoded keys and replaces
duplicate values; the existing sorted list gives deterministic encoding. Arrays
retain order. Scalar roots receive JSON identities while nested scalar values
remain raw payloads compatible with existing typed getters and snapshot setters.

Private insertion links each newly parsed subtree directly rather than cloning
it. Each recursive frame roots its container, pending key and child; an outer
frame roots input backing through every allocation. String decoding validates and
counts bytes before reserving exact storage, then decodes into that reservation.
Public setters and `object:` getters continue to copy snapshots.

Existing limits remain unchanged: 8 MiB input/String and encoded output, 16 MiB
String arena, 128 container levels, 1,024 live JSON records, 65,536 entries and
the existing instruction profiles. The private builder accepts exact container
and entry capacity and rejects the next allocation. Scalar roots also consume a
JSON record and one entry. Diagnostics never include input JSON text.

The numeric path normalizes parsed values against the pinned source/bytecode
provider. It handles signed zero, u64 overflow, fractions, exponents and numeric
lexemes through the full input limit. The 64-byte prepared-storage bound does
not limit input numeric tokens. ScalarVm lexeme-preserving behavior remains a
separate recorded discrepancy.

`native_json_parse_tests.rs` compares 1,397 documents with the existing JSON
provider's parsed encoding in optimized and address/undefined-behavior sanitizer
builds. Reference documents cover all root kinds, including floating-point numbers,
Unicode samples and exact encoding boundaries, escaped keys, duplicate keys,
integer boundaries and nested
mixtures. Thirty-six malformed documents, five resource refusals and two numeric
range refusals run in each profile. Separate executions accept exactly 8 MiB of
quoted String input/output and an 8 MiB fractional token. Inputs above the limit
and oversized encoded output are refused.
Fixtures also verify detached snapshots, null setters, 3,000-document churn,
exact capacity/depth, and garbage collection during construction. Before any
post-parse allocation, the pressure fixture asserts that the input backing and
the first already-built child were marked and remain live.

The [materialization plan](native-json-materialization-plan.md) records broader
runtime and platform qualification requirements.

Historical private-parser evidence is retained in `build/verification/native-json-private-parser/`.
Both seeds reproduce exact bytecode/C. The staged bootstrap passes 112 checks
and eight retained executions; both native publication profiles reproduce all
238 artifacts (26,866,517 bytes each) with ten refusal checks. The 411 package,
434 native semantic and 935 tooling checks pass. Entry acceptance remains
107/142, and release audit passes only 21/29. These are local verification
results, not production, deployment or zero-Rust acceptance.
