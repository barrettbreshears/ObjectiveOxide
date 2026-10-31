# Native allocated-entry sweeping

Buffer and JSON entry pools each maintain a fixed 8 KiB allocation bitmap.
Allocation sets a bit; collection visits set bits in ascending slot order,
retains entries marked with the current epoch, and clears freed slots and bits.
Allocator searches, pool capacities, root tracing and epoch wrap are unchanged.
The additional static storage is 16,384 bytes. Trailing-zero lookup is called
only for nonzero words.

The paired fixture compares the preceding full sweep with allocated-slot
sweeping in optimized and address/undefined sanitizer builds. It checks exact
live slots, retained values and collection counts, bitmap/live-flag agreement,
reuse after collection, sparse entries at slot 65,536, full-pool retention and
unchanged overflow refusals. The shared epoch fixture also exercises wrap.
Fixture work falls from 1,692,231 to 381,369 steps across 19 collections.

The source-bound real compiler workload uses 121,943,919 instructions, down
3,128,289 from 125,072,208. It still exceeds the unchanged 80-million admission
limit by 41,943,919. Entry acceptance remains 134/142.

Seven GC-focused and nine native JSON tests pass, along with 265 compiler tests
(23 ignored), 411 package tests and 434 native message checks. Bytecode and C
reproduce exactly; bootstrap passes 112 checks plus eight retained executions.
Both native package profiles reproduce 238 artifacts (27,601,174 bytes each),
with ten refusal checks. Build, benchmarks, security, editor metadata and six
local server requests pass. Release audit remains 21/29; formatting reports 17
files. Evidence is retained in `build/verification/native-gc-live-sweep/`.
All four production gates in `finish-plan.md` remain open.
