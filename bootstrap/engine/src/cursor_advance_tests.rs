use super::*;

#[test]
fn compiler_scope_advance_preserves_capture_state_and_reduces_traversal_work() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let forward = "        scopePosition = Number.add(scopePosition, [scope advance: Number.subtract(position, scopePosition)]);\n        if Number.isPositive(Number.subtract(position, scopePosition)) {\n            [self validationScopeAt: token tokens: [cursor remaining]];\n            return scopePosition;\n        }";
    let restart = "            let offset = [restart advance: position];\n            if Number.isPositive(Number.subtract(position, offset)) {\n                return [self validationScopeFor: token cursor: cursor position: position scope: scope captured: captured];\n            }";
    assert_eq!(source.matches(forward).count(), 1);
    assert_eq!(source.matches(restart).count(), 1);
    let baseline = source.replace(forward, "        while Number.isPositive(Number.subtract(position, scopePosition)) {\n            if [scope isEmpty] {\n                [self validationScopeAt: token tokens: [cursor remaining]];\n                return scopePosition;\n            }\n            [scope next];\n            scopePosition = Number.add(scopePosition, 1);\n        }")
        .replace(restart, "            let offset = 0;\n            while Number.isPositive(Number.subtract(position, offset)) {\n                if [restart isEmpty] {\n                    return [self validationScopeFor: token cursor: cursor position: position scope: scope captured: captured];\n                }\n                [restart next];\n                offset = Number.add(offset, 1);\n            }");
    let artifacts = [&baseline, source].map(|text| {
        compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap())
    });
    let mut vms = artifacts
        .iter()
        .map(|artifact| BytecodeVm::parse(artifact, HashMap::new()).unwrap())
        .collect::<Vec<_>>();
    let long = format!(
        "{}ident main\nlbrace\nlet\nident ready\neq\nbool true\nsemicolon\nrbrace",
        "ident unused\n".repeat(4096)
    );
    let inputs = [
        "",
        "\n",
        "ident broken\nlparen",
        "ident main\nlbrace\nlet\nident value\neq\nnumber 1\nsemicolon\nrbrace",
        "ident main\r\nlbrace\r\nlet\r\nident x\r\ncolon\r\nident Number\r\neq\r\nnumber 2\r\nsemicolon\r\nrbrace\r\n",
        "ident nested\nlbrace\nlbrace\nrbrace\nrbrace\n\0",
        long.as_str(),
    ];
    let fields = [
        "validationLocalScope",
        "validationLocalTypeNames",
        "validationLocalInitializerNames",
        "validationLocalTypes",
        "validationLocalInitializers",
    ];
    let mut cases = 0;
    for input in inputs {
        let tokens = input.lines().map(str::to_owned).collect::<Vec<_>>();
        for token in ["fn", "msg", "init", "ident fn", ""] {
            for (position, captured) in [
                (0, 0),
                (2, 0),
                (0, 2),
                (9, 1),
                (-1, 2),
                (3, -2),
                (i64::MAX, 0),
                (4096, 0),
            ] {
                for with_source in [false, true] {
                    for alias in [false, true] {
                        let mut states = Vec::new();
                        let mut costs = Vec::new();
                        for vm in &mut vms {
                            vm.instruction_steps = 0;
                            vm.execution_started_at = Instant::now();
                            let compiler = vm
                                .construct_bytecode_object(
                                    "OxCompiler",
                                    vec![BytecodeValue::String("oox-ir".into())],
                                )
                                .unwrap();
                            vm.set_bytecode_object_field(
                                compiler.clone(),
                                "validationLocalScope",
                                BytecodeValue::String("stale".into()),
                            )
                            .unwrap();
                            let primary = Rc::new(RefCell::new(TokenCursorValue {
                                tokens: tokens.clone(),
                                cursor: 1.min(tokens.len()),
                            }));
                            let secondary = if alias {
                                primary.clone()
                            } else {
                                Rc::new(RefCell::new(TokenCursorValue {
                                    tokens: tokens.clone(),
                                    cursor: 0,
                                }))
                            };
                            let mut args = vec![
                                BytecodeValue::String(token.into()),
                                BytecodeValue::TokenCursor(primary.clone()),
                                BytecodeValue::Number(position),
                                BytecodeValue::TokenCursor(secondary.clone()),
                                BytecodeValue::Number(captured),
                            ];
                            let selector = if with_source {
                                args.push(BytecodeValue::String(input.into()));
                                "validationScopeFor:cursor:position:scope:captured:source:"
                            } else {
                                "validationScopeFor:cursor:position:scope:captured:"
                            };
                            let result = vm
                                .send_bytecode_message(compiler.clone(), selector, args)
                                .unwrap();
                            costs.push(vm.instruction_steps);
                            let values = fields
                                .iter()
                                .map(|field| {
                                    vm.bytecode_object_field(compiler.clone(), field).unwrap()
                                })
                                .collect::<Vec<_>>();
                            states.push((
                                result,
                                values,
                                primary.borrow().cursor,
                                secondary.borrow().cursor,
                            ));
                        }
                        assert_eq!(
                            states[0],
                            states[1],
                            "token={token:?} position={position} captured={captured} source={with_source} alias={alias} input_bytes={}",
                            input.len()
                        );
                        if input == long && position == 4096 && token.is_empty() {
                            assert!(costs[0] > costs[1] * 10, "{costs:?}");
                            eprintln!(
                                "scope advance long traversal steps={costs:?} source={with_source} alias={alias}"
                            );
                        }
                        cases += 1;
                    }
                }
            }
        }
    }
    eprintln!("scope advance differential cases={cases}");
}

const FIXTURE: &str = r#"
class AdvanceProbe { msg advance count: Number -> String { return "object-advance"; } }
fn skip(cursor: &TokenCursor, count: Number) -> Number { return [cursor advance: count]; }
fn main() {
    let cursor = TokenCursor.new(String.concat("first\r\n\r\né\n", String.concat(String.fromCodepoint(0), "last\r")));
    let kept = [cursor prefix: 3];
    [cursor tokenAt: 3];
    println(skip(cursor, 0));
    println([cursor advance: Number.subtract(0, 1)]);
    println([cursor advance: Number.subtract(Number.subtract(0, 9223372036854775807), 1)]);
    println([cursor position]);
    println(skip(cursor, 2));
    println([cursor position]);
    println([cursor peek]);
    println([cursor next]);
    let remaining = [cursor remaining];
    println([cursor advance: 9223372036854775807]);
    println([cursor position]);
    println([cursor isEmpty]);
    println([cursor advance: 1]);
    let count = 2000;
    while Number.isPositive(count) {
        let discarded = TokenCursor.new("temporary\nrows");
        [discarded advance: 1];
        count = Number.subtract(count, 1);
    }
    println(kept);
    println(remaining);
    println([cursor prefix: 9223372036854775807]);
    let empty = TokenCursor.new("");
    println([empty advance: 9223372036854775807]);
    println([empty position]);
    let object = AdvanceProbe;
    println([object advance: 2]);
}
"#;

fn expected() -> Vec<String> {
    [
        "0",
        "0",
        "0",
        "0",
        "2",
        "2",
        "é",
        "é",
        "1",
        "4",
        "true",
        "0",
        "first\n\né",
        "\0last\r",
        "first\n\né\n\0last\r",
        "0",
        "0",
        "object-advance",
    ]
    .map(str::to_owned)
    .to_vec()
}

fn invalid(kind: &str, argument: &str, count: usize) -> String {
    format!(
        "oox-bytecode 1\nmodule invalid-advance.oox\nentry main\nfn main\npush_string \"a\\nb\"\ncall {kind}.new 1\n{argument}send advance: {count}\nend\n"
    )
}

fn named_artifact(source: &str) -> String {
    let program = Parser::new(source).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let summary = compiler_bytecode_summary(&program);
    format!(
        "oox-bytecode 1\nmodule cursor-advance.oox\n{}",
        summary.lines().skip(1).collect::<Vec<_>>().join("\n")
    )
}

#[test]
fn cursor_advance_matches_source_vm_and_scalar_and_preserves_borrowed_state() {
    let program = Parser::new(FIXTURE).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let mut source = Runtime::new(&program);
    source.run_main().unwrap();
    assert_eq!(source.output, expected());
    let artifact = named_artifact(FIXTURE);
    assert_eq!(execute_bytecode_for_host(&artifact).unwrap(), expected());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut scalar =
        crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
    scalar
        .items
        .retain(|item| !matches!(item, Item::Function(function) if function.name == "main"));
    scalar.items.extend(Parser::new("fn main() { let vm = ScalarVm limit: 100000; println([vm execute: Config.get(\"test.module\")]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&scalar).unwrap();
    let scalar_artifact = compiler_bytecode_summary(&scalar);
    // Scalar cursors have a cumulative 1024-allocation cap, unlike the native
    // collector. Keep its parity fixture bounded; native GC uses all 2000.
    let settings = HashMap::from([(
        "test.module".into(),
        named_artifact(&FIXTURE.replace("let count = 2000;", "let count = 16;")),
    )]);
    let mut scalar_source = Runtime::with_options(
        &scalar,
        RuntimeOptions {
            settings: settings.clone(),
            ..RuntimeOptions::default()
        },
    );
    scalar_source.run_main().unwrap();
    let output = execute_bytecode_for_host_with_settings(&scalar_artifact, settings).unwrap();
    assert_eq!(scalar_source.output, output);
    assert_eq!(output, vec![expected().join("\n") + "\n"]);

    let mut vm = BytecodeVm::parse("entry main\nfn main\nend", HashMap::new()).unwrap();
    let cursor = BytecodeValue::TokenCursor(Rc::new(RefCell::new(TokenCursorValue {
        tokens: vec!["a".into(), "".into(), "b\r".into()],
        cursor: 1,
    })));
    for args in [
        vec![],
        vec![BytecodeValue::Bool(true)],
        vec![BytecodeValue::Number(1), BytecodeValue::Number(1)],
    ] {
        assert!(
            vm.send_bytecode_message(cursor.clone(), "advance:", args)
                .is_err()
        );
        assert_eq!(
            vm.send_bytecode_message(cursor.clone(), "position", vec![])
                .unwrap(),
            BytecodeValue::Number(1)
        );
    }
    for bad in [
        "fn main() { let c = TokenCursor.new(\"\"); [c advance: true]; }",
        "fn main() { let c = SourceCursor.new(\"\"); [c advance: 1]; }",
    ] {
        let program = Parser::new(bad).unwrap().parse_program().unwrap();
        assert!(typecheck_program(&program).is_err());
        assert!(Runtime::new(&program).run_main().is_err());
    }
}

#[test]
fn cursor_advance_matches_repeated_next_for_all_clamped_counts() {
    let inputs = [
        "",
        "\n",
        "\r\n",
        "a",
        "a\n",
        "a\n\n",
        "a\r\nb\r\n",
        "a\nb\r",
        "é\n\0\nlast",
        "\r\r\nlast\r",
    ];
    let mut observations = 0;
    for input in inputs {
        let tokens = input.lines().map(str::to_owned).collect::<Vec<_>>();
        for position in 0..=tokens.len() {
            for count in [i64::MIN, -1, 0, 1, 2, 3, 4, i64::MAX] {
                let mut actual = TokenCursorValue {
                    tokens: tokens.clone(),
                    cursor: position,
                };
                let mut expected = actual.clone();
                let mut skipped = 0;
                while skipped < count && expected.cursor < expected.tokens.len() {
                    expected.cursor += 1;
                    skipped += 1;
                }
                assert_eq!(token_cursor_advance(&mut actual, count), skipped);
                assert_eq!(actual, expected);
                observations += 1;
            }
        }
    }
    eprintln!("cursor advance model observations={observations}");
}

#[test]
fn cursor_advance_generated_native_preserves_aliases_gc_errors_and_work_budget() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let native = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let artifact = named_artifact(FIXTURE);
        let mut cases = vec![(artifact, None)];
        cases.extend([
            (invalid("TokenCursor", "", 0), Some("cursor arity mismatch")),
            (invalid("TokenCursor", "push_bool true\n", 1), Some("expected Number")),
            (invalid("SourceCursor", "push_number 1\n", 1), Some("unknown source cursor selector")),
        ]);
        let directory = env::temp_dir().join(format!("oxide-cursor-advance-{}-{}", std::process::id(), now_epoch_ms()));
        fs::DirBuilder::new().create(&directory).unwrap();
        let c_path = directory.join("program.c");
        let binary = directory.join("program");
        for (module, diagnostic) in cases {
            vm.instruction_steps = 0;
            vm.execution_started_at = Instant::now();
            let BytecodeValue::String(c) = vm.send_bytecode_message(native.clone(), "lower:", vec![BytecodeValue::String(module)]).unwrap() else { panic!("expected native source") };
            assert!(c.starts_with("#define _POSIX_C_SOURCE 200809L\n"), "{c}");
            let mut variants = vec![(c.clone(), diagnostic)];
            if diagnostic.is_none() {
                let mut metered = c.replace("int main(int argc,char **argv)", "int generated_main(int argc,char **argv)");
                metered.push_str("\nint main(void){if(clock_gettime(CLOCK_MONOTONIC,&started))return 2;uint32_t text[]={97,10,98,10,99,10};V input=literal(text,6);V value=new_cursor(input,7);steps=0;instruction_limit=4;(void)cursor_advance(value,INT64_MAX);return 3;}\n");
                variants.push((metered, Some("instruction budget exceeded")));
            }
            for (c, diagnostic) in variants {
                fs::write(&c_path, c).unwrap();
                for sanitized in [false, true] {
                    let mut command = Command::new("cc");
                    command.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
                    if sanitized { command.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]); }
                    let built = command.arg(&c_path).arg("-o").arg(&binary).output().unwrap();
                    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
                    assert!(built.stderr.is_empty());
                    let mut command = Command::new(&binary);
                    command.current_dir(&directory).env_clear();
                    if sanitized { command.env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1"); }
                    let output = command.output().unwrap();
                    if let Some(diagnostic) = diagnostic {
                        assert!(!output.status.success());assert!(output.stdout.is_empty());
                        assert_eq!(String::from_utf8(output.stderr).unwrap(), format!("native-error: {diagnostic}\n"));
                    } else {
                        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
                        assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(), expected().join("\n") + "\n");
                    }
                }
            }
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
