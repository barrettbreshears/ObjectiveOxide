# Language VM integer parsing

`ScalarVm` dispatches `Number.parseOr(String, Number)` in child bytecode. The
existing language-owned signed integer parser is shared with `Number.parse`.
Optional ASCII signs and leading zeros are accepted; whitespace, non-ASCII
digits, decimal/exponent syntax, empty/sign-only input and signed 64-bit overflow
produce the caller's fallback. Both argument types are checked even when the
source parses successfully. Source type errors take precedence over fallback
type errors. Stack, execution and allocation failures remain errors; fallback
does not clear a failed VM or bypass admission.

`Number.parse` retains its strict invalid-integer refusal. Parsing accumulates
negative values so the minimum signed integer remains representable. No new
host operation, credential access, provider authority or resource limit is added.

Focused fixtures compare 63 parse/fallback combinations with an independent
signed-integer model, plus five type/stack refusals and VM reset/recovery. They
run with the existing binary-value suite in source, reference-bytecode and
optimized/sanitized native profiles. The native host smoke separately compiles a
child through the `.oox` compiler and executes valid, overflow, minimum-value and
whitespace cases. Verification results are recorded in the finish plan; source
implementation alone is not platform or production qualification.
