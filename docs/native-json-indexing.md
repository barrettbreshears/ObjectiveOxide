# Native JSON lookup indexing

`Json.has:` now exposes readonly key presence through this index. Missing keys
return false; presence ignores the stored value kind, including false, zero,
empty strings and a zero-kind internal fixture. The operation adds no entries
or collection ownership links.
[JSON key presence](json-key-presence.md) documents the contract and tests.
Native scalar storage now supports null encoding through the internal
[scalar primitive](native-json-scalars.md). Public `Json.parse` and complete
number/value materialization remain unsupported production gates.

## Verified checkpoint (2026-10-30)

That historical checkpoint passed 112 staged bootstrap checks, eight retained executions,
411 package tests, 935 tooling tests, 418 native semantic checks and 22 native
graph checks. Both native JSON regressions, seven flow tests and seven compiler
budget tests pass at unchanged limits. The build and benchmark cover 238 sources
(1,710,759 bytes). Native optimized and sanitizer publication fixtures reproduce
all 238 artifacts (26,762,973 bytes per profile); ten refusal checks pass.
All recorded source bindings were rechecked before saving evidence under
`build/verification/native-json-flow-indexing/`.

Native entry acceptance remains 107/142: the same 35 entries exceed the native
instruction budget. The primitive speedups below have not closed that gate.
Full native semantic parity, default host removal and production acceptance
remain incomplete. Nothing was installed, deployed or exported as a persistent
compiler image; no live provider was called.

The fresh release audit passes 21 of 29 gates. Six failures concern recorded
release package/count metadata; runtime-boundary and installation evidence also
remain mismatched. The paired native profile now reaches
`NativeMessageReturnCheck.parameters:selector:compiler:` at instruction
80,000,001, preserving the original exit, stdout and fatal diagnostic. Earlier
profiles stopped inside flow analysis. Reaching a later phase establishes
progress, not acceptance of any additional entry.

The native C runtime retains each JSON object's sorted entry list for canonical
encoding and adds 64 bucket heads for key lookup. Each entry carries a separate
hash-chain link. Lookups and updates of existing keys use the index; insertion
still maintains the sorted list. A retained insertion cursor can skip earlier
entries only when the new key sorts strictly after that cursor's key; otherwise
search starts at the head. Arrays continue to use their entry list and
retain their ordering and encoding. No language operation or host ABI signature
changes.

Keys are hashed over their exact byte length, including embedded NUL and UTF-8
bytes. Hash collisions still require exact key equality. Cloning reconstructs
the destination object's index, container reuse clears it, and garbage
collection continues to own entries through the sorted list. The index links
do not add ownership or retain unreachable values. JSON container, entry,
encoding, depth and execution limits remain unchanged.

Native regressions compare indexed and linear lookups in optimized and
address/undefined-behavior sanitizer builds. They cover 2,048 keys, updates,
deliberate collisions, nested clones, array fields, empty/NUL/Unicode keys,
canonical encoding, garbage collection and reuse. Missing-field and wrong-kind
diagnostics remain identical. The three-pass lookup workload drops from
6,306,816 to 135,510 charged native instructions in each build profile.
The existing exact-capacity/high-water regression also passes, including all
65,536 entry slots and refusal of one additional live entry.
The sequential numeric-key insertion workload drops from 1,122,000 to 54,499
instructions. A nonmonotonic insertion permutation also preserves key/value
results and sorted order. Cloning seeds the cursor from the copied list, and
container reuse clears it together with the lookup index.

This change targets the flow tables that remain expensive in native entry
checking. A larger-budget host diagnostic had identified field-type scans as a
later cost, but a paired native trace showed exhaustion in flow analysis before
that pass. Native JSON's previous linked-list lookups also performed quadratic
work in those flow tables. Complete package and bootstrap acceptance must be
verified independently; these primitive regressions alone do not prove it.

Flow reachability now initializes one Boolean record per instruction, reads
that record when propagating states and marks it true on the first visit.
Unreachable instructions remain explicitly false. The instruction/update caps
are unchanged, and invalid offers outside the nonnegative instruction range
leave the flow state untouched. A differential baseline retains the previous
string membership representation; 540 snapshot comparisons and the 6,192-case
independent fixed-point oracle preserve diagnostics, states, reachability and
worklist behavior for checked control-flow graphs.
