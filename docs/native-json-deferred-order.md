# Deferred canonical JSON ordering

Native object setters append new entries after indexed duplicate lookup.
Encoding checks key order and, when necessary, uses an iterative linked-list
merge sort before writing canonical JSON. Arrays retain their insertion order.
Existing keys are overwritten in place. Hash chains and object identities remain
unchanged by sorting; cloned objects still own independent nested values.

The sort uses constant auxiliary space and meters sorted checks, split walks and
merge steps. No container, entry, depth, string, instruction or output limit is
raised. The global 65,536-entry limit and refusal of the next entry are verified
against the frozen setter in optimized and sanitizer profiles. Both paths store
and read every field under the existing 80-million instruction limit.

Focused tests pass 2,304 serialization/copy/collection comparisons per profile,
including overwrites, empty/NUL/Unicode keys, nested values, aliases and a separate
canonical-document oracle. A 2,048-field permuted insertion case uses 157,590
ticks including encoding versus 862,333 for reference insertion alone.
All ten native JSON regression tests pass. The old lookup-index benchmark restores
its historical ordered setter so its original isolation and assertions remain
intact; current deferred-order behavior is tested separately.

A disposable full compiler-body measurement decreases from 85,352,138 to
84,553,320, saving 798,818 instructions. This still exceeds the unchanged
80-million limit. Exact local compiler/backend bytecode and C self-reproduction
passes. The current-source pipeline passes 112 checks and eight retained
executions. Producer: `build/verified-pipeline-dTcl3s`, receipt
`dfc988a86dd1ff069cbc87cf6a1063930a49d932c262ce4291bf63507d993436`.
Promoted-source confirmation measures 84,553,953 instructions, saving 798,185
against the qualified 85,352,138 control and leaving 4,553,953 over the unchanged
limit. The disposable probe differs by 633 ticks and is not the qualified result.
Build passes for 243 sources/four models. Native package verification reproduces
all 243 artifacts (30,845,674 bytes/profile), both optimized/sanitizer coordination
and publication checks, and ten refusal checks. It does not lower and execute
every application artifact. Fresh admission remains 141/146 with the same five
budget failures. The current read-only release audit is 19/29 with ten failures;
compiler self-reproduction and all 243 package artifacts pass. All 413 package tests pass.
No production gate has closed.
Evidence: `build/verification/native-json-deferred-order/`.

A separate 24-to-64-byte substring-cache probe saved only 17,581 instructions
while increasing static cache storage. It was not promoted or semantically
qualified; that cache retains its existing size.
