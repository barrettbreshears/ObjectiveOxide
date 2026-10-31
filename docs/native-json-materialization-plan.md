# Native JSON materialization gate

The native backend now lowers public `Json.parse`. Its native document
materializer constructs objects, arrays and scalar roots, validates
complete-document framing, decodes strict UTF-8/escapes/surrogate pairs, and
inserts decoded keys directly with last-value duplicate behavior. Its recursive
builders root containers, keys, children and source backing through allocation.
It avoids snapshot cloning during construction; public snapshot setters remain
separate.

Number conversion now follows the pinned source/bytecode provider, including
negative zero, integer overflow to floating point, decimal/exponent normalization
and numeric lexemes through the existing 8 MiB input limit. Formatting matches
140,899 finite bit patterns; 19,189 parsed numbers match reference encodings in
optimized/sanitizer tests. Public source programs verify typed calls, all root
kinds, snapshots and setters. Process argument schemas are checked before
allocation, handle duplication and launch. See the
[numeric and schema contract](native-json-number-normalization.md).

ScalarVm still preserves numeric lexemes (`1.00` remains `1.00` rather than
`1.0`); a regression records that discrepancy. Full runtime parity, platform
qualification and production acceptance remain separate gates. Executable
compiler bootstrap and bytecode artifact parity alone do not prove them.

## Required implementation

- Accept every JSON root kind: object, array, string, number, Boolean and null.
  Scalar JSON roots must retain JSON identity/type behavior for `encode`, setters
  and appends; they cannot become ordinary language scalars that reject JSON
  operations. Extend dispatch, printing, cloning and GC marking consistently.
- Preserve the existing JSON API: typed getters reject wrong kinds, `object:`
  returns detached snapshots, `array:` returns compact text, aliases share
  setters, and nested setters/appends capture snapshots. Scalar JSON inputs to
  `setJson:`/`appendJson:` must materialize their values rather than opaque wrappers
  that break subsequent typed getters.
- Parse strict JSON whitespace, grammar and escapes. Reject raw controls,
  malformed UTF-8, lone surrogates, malformed numbers and trailing data. Decode
  escaped keys before lookup; duplicate decoded keys retain last-value behavior.
  Keep lexicographic object encoding, exact NUL/Unicode keys and array order.
- Cover signed and unsigned integer boundaries, fractions and exponents. Do not
  pass integers above 2^53 through floating point or silently narrow parsing to
  i64. Check parsed-value encoding against the actual source/bytecode providers;
  the syntax parser's lexeme-preservation contract alone does not prove materialized
  number parity. Record existing scalar-VM numeric differences rather than hiding
  them or declaring those cases accepted.
- Root every in-progress container, key, child and source view during allocation.
  A parse-owned insertion path should avoid repeatedly cloning whole subtrees.
  New scalar/number representations must participate in mark/trace/sweep and
  identity reuse correctly. Preserve public snapshot behavior separately.
- Retain the existing input/string, output, depth, heap/container/entry and
  execution ceilings. Count depth by JSON syntax, including root containers.
  Reject before publishing incomplete results. Diagnostics must not echo private
  JSON data. No resource-limit increase counts as acceptance.
- Before exposing scalar roots to source programs, audit every provider that
  consumes Json. Object/array schemas must reject scalar roots before effects;
  accepting Json at a generated type boundary is not schema validation.

## Required evidence

Cross-backend fixtures must cover all roots, nested mixtures, decoded-key
duplicates, aliases, snapshots, null fields, exact integer boundaries, floats,
escapes, Unicode, invalid syntax and typed-getter failures. Generated native C
must pass optimized and address/undefined-behavior sanitizer executions. Exercise
GC pressure, reuse, high water, exact capacity and refusal beyond each bound.

Regenerate seeds only after exact bytecode/C fixed points pass. Then rerun staged
bootstrap and retained execution, package build and tests, native semantic and
entry sweeps, independent native package artifact/publication checks, benchmark,
source-bound server/security/editor checks and release audit. Bytecode parity is
not proof that all application artifacts lower to C or execute natively.

## Compiler headroom prerequisite

ASCII-span string lexing reduces the native-backend VM generation check from
49,879,429 to 47,078,448 instructions under the unchanged 50-million limit.
This provides additional room for provider code, but the actual parser must still
pass that generation check; its eventual size cannot be assumed acceptable.
