# Native cursor stop-list cache

The native runtime replaces repeated linear parsing of a cursor stop list with a
bounded index. The implementation in `runtime/native-c.oox` passes focused,
bootstrap, pipeline and native package checks. Admission remains 138/146; this
does not establish production readiness.

Sixteen direct-mapped slots copy their keys, rather than retaining arena or
caller pointers. Each slot accepts at most 1,024 bytes and 64 logical stop rows.
Lists shorter than 16 bytes, lists with fewer than four rows, and oversized lists
use the frozen linear scan. These are cache eligibility bounds, not language
limits. Hash collisions always compare the full list and full token bytes.
The cache occupies less than 32 KiB. Collection cannot invalidate copied keys.

Matching preserves the original LF splitting: CR is stripped only immediately
before LF; a final unpaired CR remains part of the token. Interior empty rows,
NUL and Unicode remain byte-exact. Prefix matching keeps its original priority.
The candidate changes no compiler policy, cursor API or production resource limit.

The focused test emits the current native runtime and retains frozen cursor scan
functions as an independent reference in disposable generated C. It
compares complete cursor positions, offsets, previous tokens, next tokens and
advance counts, including SourceCursor and TokenCursor. It also exercises random
membership, copied-key lifetime after freeing the original input and collection,
eligibility boundaries and actual whole-cursor metering. Both optimized and
address/undefined-behavior sanitizer profiles must pass.

Both profiles pass 687,500 positive and negative membership comparisons. The
cursor matrix covers 240 combinations of source, stop list, prefix and cursor
type, repeating scans and advancing after each stop.

An isolated 4,096-token, 64-stop pressure case uses 40,961 instructions instead
of 303,104. This is not evidence of package admission or production readiness.
The ordinary optimized instrumented whole-entry measurement hit its existing
600-second native compilation deadline. Paired O1 diagnostic control and
candidate attempts also timed out. A subsequent attempt using O0 only for the
instrumented diagnostic failed earlier, while compiling the unchanged O2 entry
tools. Thus no full-workload candidate result exists; these failures do not
establish either a regression or a saving. No process from these attempts remains
running. Evidence is retained in `build/verification/native-cursor-stop-cache/`.
These failed attempts were superseded by paired O2 measurements using
`-fno-inline-functions` for disposable builds. The same-setting control completes
at 87,520,191 instructions. A 32-byte cache cutoff completes at 86,774,796;
the selected 16-byte cutoff completes at 86,558,130, saving 962,061 instructions.
The control differs by 3,607 from the earlier qualified ordinary diagnostic;
comparisons across these build settings must not mix baselines.

The compiler and backend reproduce exact bytecode and generated C using local O0
bootstrap executables. Actual emitted-runtime frozen-reference tests pass both
native profiles. Generated-function prototypes now carry the same `noinline`
attribute already used by native VM frame helpers, bounding C optimizer work
without changing language semantics or resource limits. A normal O2 compiler-body
probe compiles in 29 seconds; the final emitted body compiles in 21.5 seconds.
O2-built compiler/backend executables emit byte-for-byte identical body C to the
O0 bootstrap. Normal pipeline attempts timed out during concurrent checks, then
the isolated standard pipeline passed all 112 checks and eight retained
executions. All 413 package tests and the final 242-source/four-model build pass.

The fresh retained producer measures 86,559,748 instructions with the diagnostic
no-inline build setting, saving 960,443 against its same-setting control. The
unchanged production budget still leaves 6,559,748 instructions to remove.
The full entry sweep remains 138/146 with the same eight budget failures.

Both native package profiles reproduce 242 bytecode artifacts (30,654,951 bytes),
both publication checks pass, and ten refusal checks pass. The first run timed
out during sanitizer publication; the isolated retry passes under the unchanged
deadline. This check does not lower and execute every application artifact.
The read-only release audit remains 22/29, with stale source-bound reports and
installation consistency still open. All four production gates remain open.
Release optimization settings and all resource limits are unchanged. No
installation, deployment or live-provider call occurred.
