# Native message type checking

## Key-presence lookup (2026-10-30)

The parameter-signature index now uses the readonly `Json.has:` operation and
no longer maintains a parallel newline-delimited key list. The same 280
differential lookups preserve class/protocol precedence, first declarations,
empty signatures and metadata reset. Including construction, the VM fixture
costs 9,382 instructions, compared with 11,860 for the string-membership index
and 146,478 for the original scan.

The checker recognizes `Json.has:` as a Boolean result with one String key.
Four added positive/result/key-type/condition cases bring the optimized and
sanitizer proof to 434 checks. Native entry coverage remains 107 accepted and
35 budget failures. Full semantic parity and production acceptance remain open.
See [JSON key presence](json-key-presence.md) for the backend contract and the
separate unsupported native `Json.parse` gate.
Source-bound results: `build/verification/json-key-presence/`. All 411 package
and 935 tooling tests pass; both native publication profiles reproduce 238
artifacts. Release audit remains 21/29, with eight failures.

## Parameter signature indexing (2026-10-30)

Each check rebuilds its parameter-signature index from the current compiler
metadata. Class declarations are inserted before protocol requirements; the
first declaration of each receiver/selector pair wins. Empty signatures retain
the `known` marker, while missing selectors remain unknown. This avoids repeated
parallel cursor scans and prevents metadata from leaking across checker reuse.
That earlier index used JSON operations with newline-delimited membership;
the key-presence checkpoint above replaces that membership list.

A differential VM regression compares 280 lookups against the previous scan,
including duplicate declarations, class/protocol precedence, empty signatures,
missing and prefix selectors, and changed metadata on reuse. Including index
construction, the fixture costs 11,860 instructions instead of 146,478.
All 418 optimized/sanitizer semantic checks pass. The full native sweep remains
107 accepted entries and 35 instruction-budget failures; a paired trace reaches
argument checking with the same exit/stdout/fatal diagnostic. This optimization
does not establish full semantic parity or production readiness.

Source-bound evidence: `build/verification/native-message-parameter-index/`.
The current 238-source build/benchmark covers 1,711,785 bytes. Both native
publication profiles reproduce 238 artifacts (26,768,217 bytes each), ten refusal
checks pass, and all 411 package tests pass.
After refreshing load, security and editor reports, release audit passes 21/29
checks; eight release metadata/runtime-boundary/installation failures remain.

Earlier native JSON/flow indexing evidence is saved under
`build/verification/native-json-flow-indexing/`: all 418 focused native semantic
checks pass, while the complete entry sweep still has 35 budget failures.
This evidence does not establish complete native semantic parity.

At a message argument boundary, a visible local or parameter followed by the
next selector label retains its bound type. For example, `number` in
`[item take: number with: 2]` is resolved as a variable before considering class
constructor shorthand. This fixes 43 false rejections found by the real package
entry sweep while preserving actual type mismatch and shadowing diagnostics.
Positive, mismatching, local and shadow cases run in the source/VM policy,
focused VM regression and both optimized/sanitized native checking tools.
The key-presence expansion brings the current native semantic proof to 434 checks.

`NativeMessageReturnCheck` runs after `OxCompiler.checkLinkedTokens` in both the
package-entry and linked-set checker tools. Its separate language-owned module,
`compiler-message-returns.oox`, checks return expressions in class messages in
addition to the compiler's existing function checks. The pass captures each
declaration header and tracks local types as declarations are encountered.
Parameters occupy the outer frame; braces create independent frames, and a
closing brace restores the enclosing bindings. Sibling frames start empty.
The compiler's expression cache is refreshed from visible bindings before
initializer and return inference. Protocol requirements remain declarations; their prototypes do not
consume or inherit the next class message's scope.

Known type mismatches identify the class and message, for example
`message C.value returns Number but declares String`. Covered cases include
literals, locals, named parameters, direct function results, nested branches,
values returned by Unit messages and empty returns from value messages.
Shorthand `value` parameters, borrowed scalar parameter types, initializer
aliases, multiple selector parameters and class-field reads are covered.
Nested and same-block shadows are checked at the return's actual lexical scope.
Checker
reuse after rejection is tested, including a protocol followed by a valid class.

Assignments inside class messages now preserve the declared or inferred target
type. The checker resolves local and parameter targets from visible bindings,
walks declared field types for member chains, and compares a known right-hand
type using the compiler's assignability rule. It reports, for example,
`message C.value assignment to item.n expects Number but got String`.
Aliases, function results, shadowed locals, restored outer locals, nested fields
and compatible `Object` assignments are covered. Member selectors are consumed
as part of their root assignment rather than interpreted as separate targets.
Declarations introduce bindings; assignment does not silently change their type.

Message-send expressions now obtain their result type from the inferred receiver
and complete selector. Class message declarations and protocol requirements are
looked up independently; a selector on another class does not supply the result.
Default Unit results, selector labels, nested message receivers, nested argument
syntax, field receivers and aliases are covered. The result feeds return,
initializer and assignment checks. An analyzed send with a known user-class or
protocol receiver and no matching selector is rejected.

Known message argument types are compared with the exact receiver/selector's
class or protocol parameter signature. Diagnostics identify the argument
position, receiver, full selector, expected value type and actual value type.
Borrowed scalar signatures use their underlying value type for this check;
ownership and mutable-borrow legality remain separate, unaccepted work.
Compatible `Object` arguments remain valid. Standalone sends and nested sends
inside ordinary call arguments are traversed, including calls whose results
are ignored. Nested message operands are consumed once by the active cursor;
other argument syntax is scanned without conflating inner selector labels with
the outer selector.

Known `if` and `while` condition types inside messages must be Bool. Conditions
use the same visible lexical bindings and message-result inference as returns
and assignments. Number and Unit send results, aliases and shadowed locals are
rejected in Boolean positions; valid Boolean sends and restored outer bindings
remain accepted. Earlier core diagnostics retain priority. Unknown condition
types still do not establish full typechecking acceptance.

Generic declarations retain the checker's existing base-type representation;
borrowed return declarations remain unresolved. Builtin and dynamic receiver
contracts are not inferred from unrelated user-defined messages.

This module belongs to the linked semantic checker. Ordinary artifact generation
does not acquire full linked checking through this change. Package receipts
continue to report incomplete typechecking, and unknown expression types remain
an explicit coverage gap. Ownership, message-send result inference and complete
control-flow return guarantees require further work.

The compiler core and its resource limits remain unchanged from the preceding
verified checkpoint. This checker is loaded by the semantic tools rather than
embedded in every artifact-generation entry point. Standalone function
prototypes are still outside the linked checker's bytecode admission coverage;
the message tests cover protocol prototypes and ordinary function boundaries.

## Verification

```sh
node scripts/native-message-returns-smoke.mjs --local-build /absolute/saved-build TRUSTED_BUILD_RECEIPT_SHA256
```

The saved receipt must be independently trusted. The fixture checks its current
source bindings, freezes checker dependencies, and compiles the real entry and
linked-set tools through the staged native compiler. Both optimized and
sanitizer profiles execute 209 checks: 104 cases through each tool plus a
native checker-reuse fixture. Cross-file cases bind a helper function's return
type from a separate source. Successful reports must retain their incomplete
typechecking flags. Inputs and compiler bindings are checked again afterward.

The local checkpoint passes all 418 native checks, 411 package tests and 935
tooling tests. The current compiler passes a fresh 112-check staged bootstrap
proof and eight retained executions after the current compiler optimizations.
All 238 package artifacts match independent references in receipt
and atomic directory publication runs, including sanitizer profiles. The release
audit remains 21/29. Evidence is retained in
`build/verification/native-frame-word-parsing/`; previous checkpoints remain
under `build/verification/native-flow-normalization/`,
`build/verification/native-entry-graph/`,
`build/verification/native-message-conditions/`,
`build/verification/native-message-arguments/`,
`build/verification/native-message-results/`,
`build/verification/native-message-assignments/`,
`build/verification/native-message-scopes/` and
`build/verification/native-message-returns/`. This is local verification; no
installation, deployment, compiler-image activation or live-provider call occurs.

Full ownership and borrow-mutability checks, function/initializer assignment
parity, unknown target and right-hand expression types, builtin/dynamic message
contracts, full generic compatibility and complete return-flow guarantees still need
acceptance. These focused checks do not prove complete native typechecking.
