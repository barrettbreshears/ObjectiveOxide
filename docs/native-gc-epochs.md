# Native entry marking epochs

Token-buffer entries and JSON entries now store a 32-bit collection epoch in
their existing mark-word space. Collection advances a shared epoch before
tracing roots. Tracing assigns that epoch to reachable entries; sweeping frees
live entries whose tag differs. Buffer and JSON container marking, object and
string tracing, allocation order and pool sizes remain unchanged.

Normal collection no longer clears 65,536 buffer-entry tags and the JSON
entry high-water range before marking. At `UINT32_MAX`, a bounded clearing pass
resets both tag tables before epoch one is reused. Inactive slots are initialized
with tag zero when allocated. No entry can survive a wrap solely because it
retains an old epoch-one mark.

The paired native fixture runs the previous full-reset collector and the epoch
collector in optimized and address/undefined sanitizer profiles. It verifies
identical collection counts, live-entry sets and retained values through pool
reuse, nested JSON, parsed source views, consumed/reset buffers and cursor views.
It crosses the signed 32-bit boundary and forces epoch wrap with stale marks.
Both versions retain exactly 65,536 entries and refuse the next allocation with
the existing buffer/JSON diagnostics. Compile-time checks preserve entry sizes.

The focused run makes 19 collections in each version. Work falls from 2,968,180
to 1,692,231 steps with identical retained entry slots and values. The qualified
source-bound workload falls from 130,037,909 to 125,072,208 instructions.

The retained checkpoint is `build/verification/native-gc-epochs/`. Six GC-focused
tests, nine native JSON tests, 265 compiler tests, 411 package tests and 434 native
message checks pass. Both package profiles reproduce 238 artifacts (27,598,164
bytes each), with ten refusal checks passing. Compiler/backend bytecode and C
reproduce exactly; executable bootstrap passes 112 checks plus eight retained
executions. Entry acceptance remains 134/142; release audit remains 21/29.
Formatting still reports 17 files. This does not close the wider
compiler, zero-Rust or production gates in `finish-plan.md`.
