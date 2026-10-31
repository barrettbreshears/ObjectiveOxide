# Native condition typechecking

The language-owned compiler uses the same Boolean condition validation for
`if` and `while`. It reports the actual statement kind in a type mismatch, for
example `while condition expects Bool but got Number`. Loop conditions no
longer bypass that shared validation in linked compiler checks or ordinary
compilation.

Regression coverage includes numeric and string literals, inferred locals,
function return types, nested loops, valid Boolean loops and checker reuse after
a rejection. The linked-policy harness executes in source and VM modes. Existing
condition tests also verify bounded suffix capture, lazy scope capture and
preserved diagnostics; the scope baseline rewrite does not depend on which
statement kinds the validator admits.

This closes a specific semantic gap. It does not establish full native linked
typechecking, ownership parity or removal of the default Rust host. Package
verification must retain its incomplete-typechecking flags until those broader
contracts are independently proven.

The current checkpoint passes five focused condition tests, the semantic-policy
harness in source and VM execution, and the policy executable built through the
actual staged native compiler. All 411 package and 935 tooling tests pass, as do
112 bootstrap and eight retained-executable checks. The complete native package
sweep and optimized/sanitizer directory publications match all 237 artifacts;
the release audit still has eight failures. Evidence is retained under
`build/verification/native-while-conditions/`.
