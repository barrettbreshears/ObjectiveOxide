# Function-parameter index token batches

The parameter-token index builder and uncached lookup skip token runs up to the
next exact `fn` token. They retain the original consumption of the following
row, duplicate-name priority, parameter-tail snapshots, cache keys and lookup
cursor updates. The existing cursor operation is used; no new host primitive,
admission exemption or resource limit is introduced.

The former scanners and current scanners agree across 4,608 repeated lookups,
including LF/CRLF, malformed declarations, duplicate and missing names, Unicode,
NUL and names containing line breaks. Tests compare returned tails, cursor
position/remaining text, cache metadata and complete cached values.

The isolated native pilot falls from 96,843,270 to 95,984,397 instructions,
saving 858,873 (0.89%). It still exceeds the ordinary 80-million limit by
15,984,397. Pilot measurements do not prove self-reproduction or entry acceptance.
Current qualified local evidence is retained separately in
`build/verification/compiler-parameter-batches/`. No production gate is claimed
complete by this optimization.

Qualification so far: exact executable bytecode/C self-reproduction passes;
fresh pipeline bootstrap passes 112 checks and eight retained runs. Build passes
for 242 sources and four models. Compiler verification has 289 suite passes and
three targeted rerun passes (292 active checks; 23 ignored). The two historical
cache/exhaustion performance tests use their unbatched setup so batching does
not invalidate their separate old thresholds. Current batching is covered by
the 4,608-case frozen comparison above.

The process-group race fixture now reports timeout/signal metadata explicitly.
Its initial failure was a one-second child deadline expiry; warming the local
fixture executable before the stress loop removes cold OS executable-validation
latency from this group-isolation test. All 1,000 measured launches retain the
original one-second deadline, marker count, environment/descriptor checks and
refusal profiles. This does not qualify cold-start latency. The isolated rerun
passes.

Final checks ran sequentially. The fresh producer matches the pilot exactly at
95,984,397 instructions; entry acceptance stays 138/146 with eight budget
failures. All 434 native message checks pass. Native hosts pass 92 checks and
14 refusals; both native package profiles reproduce 242 artifacts (30,096,282
bytes), with ten refusal checks. All 413 package tests, benchmarks, security,
editor metadata and six local requests pass. Release audit remains 21/29.
All four production gates remain open; nothing was installed or deployed.
