# Compiler type and message caches

`OxCompiler.localLiteralType:tokens:` now tests the existing JSON cache directly
for presence. A cached unknown type is stored as `cached\n`, so presence must
remain distinct from a cache miss. The parallel name list is still maintained
for scope bookkeeping; its internal writers keep it consistent with the map.
Outside an active validation scope, uncached inference remains unchanged.

`NativeMessageReturnCheck` now reuses its visible-local table between expressions
when the visible bindings have not changed. One pending binding can update the
table incrementally when the compiler's cached name list remains unchanged.
Multiple binds and closing a nonempty or unknown scope force a full rebuild;
opening or closing an empty block preserves valid state. Each method resets the
cache and binds `self` again, so reuse never crosses method/context boundaries.
Fresh instances initialize their cache flags explicitly. The checker records the compiler's
local-name snapshot: inference helpers can memoize a previously unknown name,
and that mutation forces the next refresh to rebuild the original visible set.
This avoids retaining fallback-name cache entries across expression boundaries.

The message-expression shadowing check uses the same cache-presence primitive.
Assignments retain their declared type and do not alter bindings; a mismatched
assignment still emits the original diagnostic. Nested scopes rebuild in the
same outer-to-inner order, preserving shadowing and first-error behavior.
No parser, semantic rule, resource ceiling or release gate is removed.

Message return types are now indexed during the existing parameter-index pass.
Each winning receiver/selector uses the same JSON entry for a tagged normalized
return type and its original parameter signature; no second dictionary or extra
entry per method is introduced. Parameter lookups preserve the previous public
helper result, including known empty signatures. Class records take precedence
over protocol records, and the first duplicate wins. A known empty/borrowed
return is distinguished from a missing message, so unresolved-message diagnostics
and the builtin `Json.has:` fallback retain their original behavior. The index is
rebuilt for every check.

Focused differential tests compare 1,584 local-type lookups with the former
name-list implementation, including empty cached types, misses, prefix-confusable
names, Unicode/NUL keys, inactive scopes and compiler reuse. Repeated active
lookups use 11,264 VM instructions versus 22,488 in that fixture.
Another 538 diagnostic pairs and type-table/name snapshots compare the refresh cache with the former rebuild
behavior across nested scopes, shadowing, assignments, returns and reuse. Two
helper-miss probes verify the name snapshot invalidation. The repeated-message
fixture measures its instruction savings separately. A return-index oracle checks
840 result/diagnostic pairs across metadata replacement, duplicate precedence,
empty/borrowed/generic returns and existing error state. Including index builds,
it uses 62,019 VM instructions versus 524,186 for the former metadata scans.

These are component measurements. They do not prove that a previously failing
native entry now completes; native entry coverage and production acceptance must
be established independently by the unchanged-budget entry sweep.

Field lookup also maintains a lazy index of token positions for the current
class and exact source snapshot. Traversal resumes after the last examined
field; earlier positions are reused without rewalking method bodies. The index
stores at most 512 distinct raw field-name tokens. At capacity it falls back to
the original scanner. It records positions, not speculative field types, so an
unrelated malformed declaration cannot trigger type parsing merely because the
index passed it. The original scanner remains the independent differential
oracle and the fallback for newline-bearing queries.

Source replacement invalidates the index. Class changes restart its cursor;
first-field and first-class precedence, brace depth, CRLF handling and empty
results follow the existing scanner. Fourteen focused field tests include
2,820 arbitrary-row comparisons and capacity/source-reuse probes. A 64-field
fixture with an intervening method body uses 174,100 instructions versus
4,421,413 with the previous query memo alone. This fixture measures repeated
traversal savings, not package acceptance. The complete native sweep remains
the authority for gate movement.
Cold queries continue through the original scanner. The position index starts
from its cached class boundary on later queries, avoiding a second walk of the
source prefix. An earlier cold-index variant passed semantic probes but failed
the executable bootstrap budget; that variant is not acceptance evidence.
