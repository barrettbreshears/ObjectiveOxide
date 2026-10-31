# Native JSON key hashing

The native backend memoizes the existing FNV-derived JSON bucket calculation
for keys of at most 256 bytes. The cache contains 64 sets of four entries, with
round-robin replacement within each set. Each entry owns a fixed byte array;
it retains no String pointers, JSON handles or heap allocations. Keys match by
length and all bytes. The set-selection hint cannot establish a match.

The bucket calculation, object lookup, insertion order and JSON semantics are
unchanged. Empty keys retain their existing constant result and metering. Keys
longer than 256 bytes use the existing byte-by-byte calculation. Misses retain
the per-byte instruction/deadline checks; hits perform a metered bounded check.
No instruction, allocation or source-size limit is raised. Static storage is
less than 70 KiB on the supported profiles.

The focused native fixture compares 98,732 results with an independent bucket
implementation under optimized and address/undefined sanitizers. It covers
arbitrary bytes, embedded NUL, same-address mutation, freed input buffers, empty
keys, 256/257-byte boundaries and longer keys. A repeated 128-byte key consumes
1,000 hash-work ticks across 1,000 cached lookups versus 128,000 uncached ticks;
257-byte keys retain their original work count.

The retained checkpoint is `build/verification/native-json-key-memo/`. The full
compiler suite passes 265 tests, package testing passes 411 tests, and native
message checking passes 434 checks. Both package profiles reproduce 238 artifacts
(27,597,054 bytes per profile); ten refusal checks pass. Compiler/backend bytecode
and C reproduce exactly, and executable bootstrap passes 112 checks plus eight
retained executions. Native work falls from 131,117,277 to 130,037,909 instructions.
Entry acceptance remains 134/142, and the release audit remains 21/29. The wider
zero-Rust and production gates in `finish-plan.md` remain open.
