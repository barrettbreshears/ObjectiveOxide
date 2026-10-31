# Native JSON parsing and number normalization

Public `Json.parse` now lowers to the native document materializer. It accepts
every JSON root kind and preserves JSON identities for scalar roots. Parsed
objects/arrays retain existing typed getter, alias and snapshot behavior.
Strict Unicode/document handling and allocation rooting are described in the
[materializer contract](native-json-private-parser.md).

Numeric conversion matches the currently pinned source/bytecode JSON provider
(`serde_json` 1.0.151 with default/std features). Integers through u64 remain exact;
negative zero, negative integers below i64 and integer overflow become floating
values. Fractions/exponents use checked u64 significands, discarded overflow
digits and decimal scaling consistent with that provider. Extremely negative
exponents underflow to signed zero; nonzero positive overflow is refused. This
matches the provider's conversion policy, including its rounding behavior; it
does not silently replace that policy with direct `strtod` input parsing.

Floating formatting selects the closest shortest round-tripping decimal. It
checks precision from one through seventeen digits and adjacent decimal values
at asymmetric binary rounding boundaries. Fixed notation covers decimal exponents
-5 through 15, retains `.0` for integral floating values and preserves signed
zero. Other values use compact scientific notation with an explicit exponent
sign. Conversion requires binary64 and the native process's default C numeric
locale/rounding environment. Native builtins do not change that environment.

The formatter uses bounded stack buffers and constant bounded searches; decimal
input is scanned directly without copying arbitrarily long tokens into temporary
NUL-terminated buffers. The old 64-byte bound applies only to prepared internal
encodings. Input/output remain limited to 8 MiB, the String arena remains 16 MiB,
container depth remains 128, and JSON records/entries remain 1,024/65,536.
No resource profile was raised.
Direct native stress fixtures use the existing 80-million-instruction compiler
profile; the public source-program fixtures also execute through normal startup.
Byte ceilings and instruction/time ceilings remain independent limits.

Optimized and address/undefined-behavior sanitizer tests compare 140,899 finite
floating bit patterns against provider formatting, including every binary64
exponent and adjacent significand boundaries plus deterministic random samples.
Another 19,189 numeric input cases compare parsed encodings and integer-getter
classification, including long tokens, overflow, subnormals and negative zero.
Twenty-one range refusals are checked in each profile.

Public source tests compare 17 root documents and 71 output lines against both
source and bytecode execution, including typed function arguments/returns,
printing, container setters/appends, duplicate keys and detached snapshots.
Key-presence tests now execute parsed null natively. Materializer tests compare
1,397 documents, retain construction GC proofs and exercise exact 8 MiB String
and numeric boundaries, with malformed input and capacity refusals.

## Provider schema audit

The native builtin registry has two effectful Json-input providers:
`Process.runText` and `Process.runTextWithSourceDirectory`. Both require an array
of bounded, valid UTF-8, NUL-free Strings. The schema is now checked without
allocation before grant lookup, argument allocation or child launch; the source
directory variant checks it before descriptor duplication. Synthetic transfer
arguments retain their existing additional count/byte checks before launch.
Twenty-four optimized/sanitizer refusals cover scalar/object roots and invalid
array elements. Exit probes verify no argument buffers, process gate or source
descriptor was acquired. Existing process lifecycle tests remain required.

JSON getters/setters/appends already validate their object/array receiver shapes
before mutation; scalar Json inputs to setters/appends unwrap their payloads.
Directory capture returns JSON and accepts String/Number inputs. Other effectful
providers have no native lowering path; enabling this parser does not add them.

## Source runtime numeric adapter

`Json.numberEncoding(source: &String) -> String` accepts exactly one numeric
token, without surrounding whitespace, and returns its canonical JSON encoding.
Syntax errors, nonnumeric values and numeric overflow return an empty String.
Type/arity errors and resource-limit failures remain ordinary failures. The
operation is pure and retains the existing 8 MiB String bound.

The native adapter shares the document parser's significand, decimal scaling
and binary64 formatter. Its internal syntax/range status does not intercept
resource errors. The document parser maps that status to its existing fatal
document errors; the source runtime maps an empty encoding to its own parser
diagnostic. No `strtod` substitution or generic failure-catching is involved.
ScalarVm uses this adapter after source-owned syntax validation and before
materialization, including numbers nested in objects and arrays.

Full runtime parity, cross-platform qualification, all native entry checks, default
Rust-host removal and production release gates remain unfinished. Native JSON
parsing support does not establish production readiness.

The earlier public-parser checkpoint is retained in
`build/verification/native-json-public/`. Current numeric-adapter evidence is
retained in `build/verification/runtime-number-parity/`; see the
[finish plan](finish-plan.md) for current qualification and remaining gates.
The adapter's optimized/sanitizer tests also compare all 19,189 accepted numeric
inputs directly with the pinned provider and check refusal followed by successful
reuse. Public source/bytecode/native fixtures include the adapter itself; the
source child VM checks both normalized values and recoverable overflow.
