# Native JSON number storage

The native provider now stores exact unsigned integers and encoded fraction/
exponent payloads in addition to ordinary signed Numbers. This is an internal
representation layer. It is not a public `Json.parse` implementation, a decimal
to-float conversion policy or a shortest-number formatter.

## Representation contract

`json_number_value` accepts prepared numeric text and its integer/floating kind.
It validates JSON number grammar, kind compatibility and numeric range. Integers
within i64 become ordinary Number payloads. Positive integers above i64 through
`u64::MAX` retain their exact digits in an immutable encoded-number payload;
they never pass through floating point. Signed overflow and values above u64
are rejected by this integer constructor. The public parser separately classifies
overflowing input integers as floating values according to the reference provider.

Floating representations require a fraction or exponent and a finite native
conversion. Their supplied text is retained exactly, including negative zero.
Underflowing text remains text; this constructor does not normalize it to zero.
Syntax validation and finite-range validation do not prove canonicalization or
equivalence to parsing that text with the source/bytecode JSON providers.

Prepared representations are bounded to 64 bytes, enough for canonical u64 and
shortest finite f64 representations. This bound is not a maximum JSON input-number
length. The public parser validates longer source lexemes and normalizes their
values into compact representations separately.

JSON scalar identities, objects and arrays encode these payloads as numbers,
without quotes. Signed integer getters retain exact values above 2^53 when they
fit i64. Typed integer getters reject wide unsigned and floating payloads.
`has:` remains value-independent. Container setters/appends, clones and scalar
identities retain the immutable payload's ownership. Garbage collection marks
the backing storage; it must remain live even when no String reference exists.

## Verification and open work

Optimized and address/undefined-behavior sanitizer fixtures cover 275 prepared
representations: signed boundaries, integers above 2^53, u64 boundaries, fixed
and exponent forms, negative zero, underflow text and 256 finite f64 serialization
samples. They verify encoding, getters, aliases, snapshots, owned backing storage
and 5,000-record churn. Each build also checks 21 refusals for grammar, kind,
size/range and inappropriate integer getters. Existing scalar/index/GC regressions
and unchanged generation-budget tests pass.

The 256 f64 samples originate from provider serialization, not from native JSON
parsing. Text is intentionally supplied already encoded. Public native parsing
now has separate [normalization and parsed-value tests](native-json-number-normalization.md);
these original storage samples alone do not establish parsed-number parity.

Source-bound evidence is retained in `build/verification/native-json-numbers/`.
The staged bootstrap passes 112 checks plus eight retained executions. All 238
package artifacts reproduce in both publication profiles (26,834,722 bytes each).
The 411 package, 434 native semantic and 935 tooling checks pass. The release
audit still fails eight of 29 gates; native entry coverage remains 107/142.
These results do not establish production readiness.
