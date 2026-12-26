# Runtime operation inventory (OOX-73)

[Shared inputs](README.md) · [Scalar VM](../scalar-runtime.md) · [Native C](../native-c-backend.md)

The phase 2 owner is `compiler-runtime`. The default Rust interpreter walks
parsed source. Its separate bytecode VM loads and executes modules. The
language [ScalarVm](../../runtime/scalar-vm.oox) executes child bytecode.
The [C emitter](../../runtime/native-c.oox) lowers a module ahead of time.
Executing ScalarVm on a Rust parent still depends on Rust. The manifest
harness `harnesses/runtime-conformance-core.ooxh` samples construction, a
message, arithmetic and a branch.

## Public surface and dispatch

The named value targets below appear in Rust typing, the child dispatcher
and C lowering. The test compares exact static names and checks the typed
receiver and declared selector sets separately. Each row lists the next
qualification. No provider grants follow from a type declaration.

| Protocol | Declared selectors | Targets, constraints and coverage | Next |
| --- | --- | --- | --- |
| `NumberValidator` | `isPositive:`, `parseOr:fallback:` | `Number.isPositive`, `Number.parseOr`, `Number.parse`, `Number.toString`, `Number.add`, `Number.subtract`, `Number.bitAnd`. Check signed 64-bit range, saturation and invalid digits with `native-numbers.ooxh` and `scalar_number_formatting_preserves_signed_integer_boundaries`. | OOX-84 |
| `StringFactory` | `concat:right:`, `firstLine:`, `afterFirstLine:`, `startsWith:prefix:`, `contains:needle:`, `equals:right:`, `isEmpty:` | `String.concat`, `String.firstLine`, `String.afterFirstLine`, `String.startsWith`, `String.contains`, `String.equals`, `String.isEmpty`, plus `String.compare`. Rust composition stops at 8 MiB. Check CRLF, NUL and ordering in `runtime-string-concat.ooxh` and `runtime-string-order.ooxh`. | OOX-84 |
| `StringFactory` | `firstChar:`, `afterFirstChar:`, `isWhitespace:`, `isIdentifierStart:`, `isIdentifierContinue:`, `isDigit:` | `String.firstChar`, `String.afterFirstChar`, `String.isWhitespace`, `String.isIdentifierStart`, `String.isIdentifierContinue`, `String.isDigit`, plus `String.codepoint`, `String.fromCodepoint`. Check scalar boundaries in `native-strings.ooxh`. | OOX-84 |
| Built-in Bytes | No protocol | `Bytes.empty`, `Bytes.fromUtf8`, `Bytes.fromByte`, `Bytes.length`, `Bytes.at`, `Bytes.concat`, `Bytes.sha256`, `Bytes.hmacSha256`, `Bytes.verifyHmacSha256`. Native primitives provide allocation and digest operations. Child binary records cap at 1,024 and 8 MiB total per execution. See `scalar_binary_bytes_storage_admission_is_transactional_and_resets`. | OOX-84, OOX-87 |
| `TokenBufferFactory` | `new` | `TokenBuffer.new`. Rust buffer ceiling 8 MiB. Child defaults to 1,024 allocations and 65,536 characters. | OOX-87 |
| `TokenBuffer` | `append:`, `next`, `reset`, `count`, `isEmpty`, `join`, `text` | Preserve aliases and cursor position across reset. Check `scalar_buffer_entries_preserve_aliases_limits_and_recovery`. | OOX-87 |
| `SourceCursorFactory` | `new:` | `SourceCursor.new`. Child cursor limits default to 1,024 allocations and 65,536 characters. | OOX-87 |
| `SourceCursor` | `peek`, `next`, `isEmpty`, `position`, `takeAsciiWhile:`, `resetTo:` | Compare character and byte offsets, reset and stale roots in `scalar_compact_source_cursors_preserve_aliases_unicode_limits_and_reset`. | OOX-87 |
| `TokenCursorFactory` | `new:` | `TokenCursor.new`. Check token views under cursor quotas in `native-cursors.ooxh`. | OOX-87 |
| `TokenCursor` | `peek`, `next`, `isEmpty`, `position`, `remaining`, `advance:`, `advanceUntil:`, `callTokens`, `tokenAt:`, `callTokensAfter:`, `prefix:` | Dispatch also includes `previous`, `takeUntil:`, `advanceUntil:prefix:`. Preserve aliases, bounded views and work metering in `cursor_span_generated_native_preserves_views_gc_rejections_and_work_metering`. | OOX-87 |
| `JsonFactory` | `object`, `array`, `parse:` | `Json.object`, `Json.array`, `Json.parse`, plus `Json.numberEncoding`. Child defaults include 1,024 items, 65,536 characters and depth 32. Test `runtime-json-parse.ooxh`. | OOX-85 |
| `JsonReadable` | `string:`, `number:`, `bool:`, `object:`, `array:` | Typed dispatch also has `has:`. The reference types `array:` as String. Qualify absent and mistyped keys with `runtime-json-object.ooxh`. | OOX-85 |
| `JsonWritable` | `setString:value:`, `setNumber:value:`, `setBool:value:`, `setJson:value:`, `appendString:`, `appendNumber:`, `appendJson:`, `encode` | Check mutation, snapshots and failed allocation rollback in `runtime-json-alias.ooxh` and `scalar_json_parse_failures_do_not_commit_heap_allocations`. | OOX-85 |
| `Describable` | `description` | Implementing class owns dispatch. Test user-defined lookup against `runtime-object-state.ooxh`. | OOX-86 |
| `Runnable` | `run` | Class message distinct from the CLI command. Check receiver arity and identity with `runtime-call-frames.ooxh`. | OOX-86 |
| `AuditTrail` | `record:action:target:` | Rust source and VM `Audit.record` validate three strings before writing. No static child or native target. | **R1** — qualify one confined append with `audit_append_refuses_contended_lock_without_writing_and_recovers` before changing the host. |

## Execution and ownership

| Operation | Owner, limits and test | Next |
| --- | --- | --- |
| Module admission | ScalarVm validates module, imports, capabilities, constants, debug records, classes, fields, initializers, messages, functions, parameters and labels. Defaults are 1,048,576 input characters, 8,192 records and 2,097,152 program characters. Check `scalar_program_admission_limits_are_exact_transactional_and_reset`. | OOX-88 |
| Values and branches | `load_const`, `push_string`, `push_number`, `push_bool`, `pop`, `label`, `jump`, `jump_if_false`. Check Bool conditions, encoded sizes, Unit and empty loops with `scalar_known_bool_sizes_preserve_encoding_limits_and_error_order`. | OOX-84, OOX-88 |
| Frames | `load_local`, `store_local`, `call`, `return_value`, `return_unit`, implicit Unit. Child defaults are depth 64 and 1,024 values or bindings with 262,144 characters each for stack and locals. Check `runtime-stack-budget.ooxh`, `runtime-local-budget.ooxh`, `runtime-return-values.ooxh`. | OOX-86, OOX-88 |
| Object lifetime | `construct`, `load_field`, `store_field`, `send`, `send_local`. Child default 1,024 objects. Native arena and collector must retain roots and reclaim dead slots. Test `native_gc_live_sweep_preserves_slots_reuse_capacities_and_values`, `native_arena_sweep_matches_fragmentation_reuse_and_exhaustion`. | OOX-87 |
| Function values | `push_function`, `signature`, `invoke`, `invokeBorrowed` and argument forms with `with:` labels. Compare checked host and C `Function.invokeAs` and `Function.invokeAsElse` separately from child invocation. Test `function_invoke_as_checks_contracts_types_ownership_and_recovery`. | OOX-86 |
| Results | `Result.ok`, `Result.err`, `isOk`, `isErr`, `valueOr:`, `errorOr:`, `try_unwrap_or_return`. Child nesting stops at 32 wrappers. Test `bytecode_vm_executes_result_branches_and_try_propagation`. | OOX-71, OOX-86 |
| Errors and output | `Runtime.fail`, `println`, stack frames and debug locations. Child output defaults to 65,536 characters. Test `runtime-debug-trace.ooxh` and `runtime-stack-trace.ooxh`. Check explicit recovery separately from cancellation and resource exhaustion. | OOX-88 |
| Host budgets | Rust source and bytecode defaults are 50 million steps or instructions, 30 seconds and 8 MiB output. Depth defaults differ at 256 and 16. Preserve independent native profiles. Test `bytecode_vm_honors_configured_call_depth` and `bytecode_vm_rejects_unbounded_instruction_loops`. | OOX-88 |
| Process boundary | Rust refuses `Process.runText`, `Process.runTextWithSourceDirectory`, `Process.admitExecutable` without a native host. The C adapter requires explicit authority. Up to 64 arguments (61 with forwarding), 65,536 argument bytes, 190,000 ms and 2 MiB captured output. See `native-process-smoke.mjs` and `native-process-admission-smoke.mjs`. | OOX-89 |
| Compiler services | `Compiler.lex`, `Compiler.ast`, `Compiler.lower`, `Compiler.typeCheck`, `Compiler.bytecode`, `Compiler.symbolIndex` are Rust interpreter helpers. No same-name scalar or C targets. Compare the language compiler separately through the [compiler probes](../compiler-contracts.md). | OOX-72 |

See [server](server.md) for API declarations, TCP and HTTP. Follow the
[provider index](README.md) for each capability and its independent grants.

## Platform evidence

At `9fa6f45` on macOS arm64, 19 harness checks and 26 focused release Rust
tests passed. These include native arena and collector checks. Linux and
provider integration remain open. Historical process results in
[the process contract](../native-process.md) refer to their own builds.

```sh
./bin/oox harness harnesses/runtime-conformance-core.ooxh harnesses/runtime-{stack-budget,stack-trace,local-budget,return-values,call-frames,program-limits,string-concat,object-state,debug-trace}.ooxh
RUST_MIN_STACK=16777216 cargo test --release --locked --manifest-path bootstrap/engine/Cargo.toml --lib -- bytecode_vm_applies_string_composition_limit bytecode_vm_executes_result_branches bytecode_vm_honors_configured_call_depth bytecode_vm_rejects_unbounded_ function_invoke_as_checks_ scalar_stack_ scalar_buffer_entries_preserve scalar_cached_sizes scalar_call_frames_preserve scalar_compact_source_cursors scalar_debug_ scalar_local_ scalar_number_and_unit_ scalar_program_admission_ scalar_return_admission_ scalar_known_bool_sizes native_gc_epochs_match_full_resets native_gc_live_sweep native_arena_sweep_matches
```
