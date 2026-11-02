# Bounded short-string character membership

Native `String.contains` now indexes repeated searches for a single ASCII byte
in strings of 4–128 bytes. A 16-slot, two-way cache copies each key and its ASCII
membership table. It retains no source pointers or owners and has a compile-time
16 KiB bound. Longer strings, non-ASCII needles and multi-byte needles use the
existing search paths. Empty needles retain their previous behavior.

Cache probes and table construction consume instruction ticks. This changes no
instruction limit, execution deadline or string limit. It applies to the generic
string operation, not a compiler-specific shortcut.

A disposable compiler-body probe measured 86,019,733 instructions. The promoted
source, including its compile-time cache-size assertion, measures 86,020,715 with
the same no-inline O2 diagnostic settings. Against the qualified 86,559,748
control, that saves 539,033 and remains 6,020,715 over the existing 80-million
limit. This diagnostic does not prove admission or production readiness.

Focused verification compares cached and frozen searches with an independent
byte substring oracle, tests boundary lengths and embedded NUL/Unicode bytes,
forces collisions/address reuse and frees/collects source storage. Optimized and
sanitizer builds both pass 266,000 comparisons. Repeated-search pressure uses
10,015 ticks versus 300,000 for the frozen scanner. Exact compiler/backend
bytecode and C self-reproduction passes with local O0 bootstrap executables.
The full pipeline passes 112 checks across optimized and sanitizer profiles,
plus eight retained executions. Producer: `build/verified-pipeline-PPMAn2`, receipt
`342da041078bce14f7d3d3cc228d9f581970274d4629c4582a15b310c6130e7e`.
The promoted-source measurement completes successfully. Build passes for 243
sources/four models. Native package verification reproduces 243 artifacts
(30,839,644 bytes per profile), passes optimized and sanitizer coordination and
publication, and passes ten refusal checks. It does not lower and execute every
application artifact. All 413 package tests pass. Fresh admission remains 138/146,
with the same eight budget failures. No production gate closes.
The current read-only release audit remains 19/29: seven prior report/boundary/
installation failures and three stale release inventory counts. It confirms
compiler self-reproduction and 243 package artifacts; no release refresh,
installation, deployment or live-provider call occurred.
Evidence is retained under
`build/verification/native-short-members/`.
