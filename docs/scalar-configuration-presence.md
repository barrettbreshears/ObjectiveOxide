# Language-VM configuration presence

`ScalarVm` now dispatches `Config.has` with exactly one String argument. It reads
only the current execution's `StringSettings` state, returns a Boolean, and
returns false for an absent key. Empty values still count as present. Empty and
Unicode/newline keys use the existing encoded settings representation.

The four reserved credential names refuse presence checks with the same public
configuration protection used by the reference runtimes. The check precedes the
lookup, so a refusal does not reveal whether a credential was seeded. Private
secret dispatch was absent at this checkpoint and was subsequently implemented
with [explicit private snapshots](scalar-private-secrets.md). Neither operation
inherits ambient/parent configuration.

The existing configuration driver/harness now verifies present/missing keys,
empty values, empty/Unicode keys, mutation followed by presence, reset between
executions, parent-setting isolation, wrong argument type/arity, stack underflow,
all reserved names and recovery. Its 24 observable outputs agree in AST and
bytecode reference execution.

`scripts/native-configuration-vm-smoke.mjs` uses the source-valid retained compiler
and backend to build that driver and a generated Boolean-branch fixture. Both
execute without Rust, in optimized and address/undefined sanitizer profiles,
under the ordinary native instruction budget. The branch fixture verifies both
true and false results as actual Boolean conditions. Inputs and the generated
fixture are hashed; no installation, deployment or image export is performed.

The unchanged compiler bootstrap may be reused only after its receipt is checked
against current compiler inputs. Application/package outputs must be regenerated
for the changed VM and driver. Local qualification passes: 267 compiler tests
(23 ignored), 411 package tests, 434 native message checks, and both native
package profiles reproducing 238 artifacts (27,659,626 bytes each), including ten
refusal checks. Build, benchmarks, security, editor metadata and six local server
requests pass. The native driver/type fixture contributes 50 observations across
four optimized/sanitizer runs. The existing compiler bootstrap's source binding
is valid and reused; no new fixed-point claim is made for unchanged inputs.

Current compiler work is 119,663,004 instructions; entry acceptance remains
134/142, release audit remains 21/29 and formatting reports 17 files. Evidence is
retained in `build/verification/scalar-config-has/`. This closes one language-VM
operation gap. Private-secret dispatch was added subsequently; profile/platform
conformance and all four production gates remain open.
