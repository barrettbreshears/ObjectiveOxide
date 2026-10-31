use super::*;

const BUILTINS: &[&str] = &[
    "reset",
    "next",
    "peek",
    "isEmpty",
    "position",
    "remaining",
    "callTokens",
    "count",
    "join",
    "text",
    "encode",
    "method",
    "path",
    "body",
];

fn compiler() -> Program {
    Parser::new(include_str!("../../../compiler/ooxc.oox"))
        .unwrap()
        .parse_program()
        .unwrap()
}

#[test]
fn compiler_builtin_selector_arity_beats_prefixes_but_not_exact_custom_records() {
    let program = compiler();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
    let owner = vm
        .construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
        .unwrap();
    for selector in BUILTINS
        .iter()
        .copied()
        .chain(["execute:parameters:", "future"])
    {
        let builtin = vm
            .send_bytecode_message(
                owner.clone(),
                "bytecodeBuiltinMessageArity:",
                vec![BytecodeValue::String(selector.into())],
            )
            .unwrap();
        let expected = match &builtin {
            BytecodeValue::String(value) if !value.is_empty() => value.clone(),
            _ => "4".into(),
        };
        vm.set_bytecode_object_field(
            owner.clone(),
            "bytecodeMessageSelectors",
            BytecodeValue::String(format!("{selector}:other:\n")),
        )
        .unwrap();
        vm.set_bytecode_object_field(
            owner.clone(),
            "bytecodeMessageArities",
            BytecodeValue::String("4\n".into()),
        )
        .unwrap();
        vm.send_bytecode_message(
            owner.clone(),
            "invalidateBytecodeTransientMessageArity:",
            vec![BytecodeValue::String(selector.into())],
        )
        .unwrap();
        vm.set_bytecode_object_field(
            owner.clone(),
            "bytecodeMessageError",
            BytecodeValue::String(String::new()),
        )
        .unwrap();
        vm.send_bytecode_message(
            owner.clone(),
            "validateBytecodeMessage:arity:",
            vec![
                BytecodeValue::String(selector.into()),
                BytecodeValue::String(expected.clone()),
            ],
        )
        .unwrap();
        assert_eq!(
            vm.bytecode_object_field(owner.clone(), "bytecodeMessageError")
                .unwrap(),
            BytecodeValue::String(String::new()),
            "{selector}"
        );
        assert_eq!(
            vm.send_bytecode_message(
                owner.clone(),
                "cachedBytecodeMessageArity:",
                vec![BytecodeValue::String(selector.into())]
            )
            .unwrap(),
            BytecodeValue::String(format!("*{expected}"))
        );
    }
    for malformed in ["", "reset\nnext", "reset\r", "next\n", "res", "reset:"] {
        assert_eq!(
            vm.send_bytecode_message(
                owner.clone(),
                "bytecodeBuiltinMessageArity:",
                vec![BytecodeValue::String(malformed.into())]
            )
            .unwrap(),
            BytecodeValue::String(String::new())
        );
    }
    vm.set_bytecode_object_field(
        owner.clone(),
        "bytecodeMessageSelectors",
        BytecodeValue::String("reset\nreset:other:\n".into()),
    )
    .unwrap();
    vm.set_bytecode_object_field(
        owner.clone(),
        "bytecodeMessageArities",
        BytecodeValue::String("3\n4\n".into()),
    )
    .unwrap();
    vm.send_bytecode_message(
        owner.clone(),
        "invalidateBytecodeTransientMessageArity:",
        vec![BytecodeValue::String("reset".into())],
    )
    .unwrap();
    vm.set_bytecode_object_field(
        owner.clone(),
        "bytecodeMessageError",
        BytecodeValue::String(String::new()),
    )
    .unwrap();
    vm.send_bytecode_message(
        owner.clone(),
        "validateBytecodeMessage:arity:",
        vec![
            BytecodeValue::String("reset".into()),
            BytecodeValue::String("3".into()),
        ],
    )
    .unwrap();
    assert_eq!(
        vm.bytecode_object_field(owner, "bytecodeMessageError")
            .unwrap(),
        BytecodeValue::String(String::new())
    );
}

const PROGRAM: &str = r#"
class Clashes {
    msg reset first: Number second second: Number third third: Number fourth fourth: Number {}
    msg next: Number {}
    msg peek: Number {}
    msg isEmpty: Number {}
    msg position: Number {}
    msg remaining: Number {}
    msg callTokens: Number {}
    msg count: Number {}
    msg join: Number {}
    msg text: Number {}
    msg encode: Number {}
    msg method: Number {}
    msg path: Number {}
    msg body: Number {}
}
class Custom {
    msg reset: Number -> Number { return value; }
    msg value -> Number { return 7; }
    msg exercise -> Number { return [self value]; }
}
fn main() {
    let buffer = TokenBuffer.new();
    [buffer append: "alpha"]; [buffer append: "beta"]; [buffer reset];
    println([buffer next]); println([buffer count]); println([buffer isEmpty]);
    println([buffer join]); println([buffer text]);
    let cursor = TokenCursor.new("one\ntwo");
    println([cursor peek]); println([cursor next]); println([cursor position]); println([cursor remaining]); println([cursor callTokens]);
    let chars = SourceCursor.new("ab"); println([chars peek]); println([chars next]); println([chars position]);
    let json = Json.object(); [json setString: "k" value: "v"]; println([json encode]);
    let custom = Custom; println([custom value]); println([custom reset: 9]); println([custom exercise]);
}
"#;

#[test]
fn compiler_selector_prefix_collisions_execute_in_source_vm_and_sanitized_native() {
    thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let directory =
                env::temp_dir().join(format!("oxide-selector-{:032x}", rand::random::<u128>()));
            fs::create_dir(&directory).unwrap();
            let path = directory.join("fixture.oox");
            fs::write(&path, PROGRAM).unwrap();
            let parsed = Parser::new(PROGRAM).unwrap().parse_program().unwrap();
            typecheck_program(&parsed).unwrap();
            let mut source = Runtime::new(&parsed);
            source.run_main().unwrap();
            let expected = source.take_output();
            let program = compiler();
            let mut runtime = Runtime::with_options(
                &program,
                RuntimeOptions {
                    settings: HashMap::from([
                        ("compiler.input".into(), path.to_string_lossy().into_owned()),
                        ("compiler.mode".into(), "bytecode-value".into()),
                    ]),
                    ..RuntimeOptions::default()
                }
                .for_compiler_invocation(),
            );
            let Value::String(artifact) = runtime.run_main().unwrap() else {
                panic!("expected bytecode")
            };
            assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
            let mut vm = BytecodeVm::parse(&artifact, HashMap::new()).unwrap();
            vm.call("main", vec![]).unwrap();
            assert_eq!(vm.output, expected);
            assert!(artifact.contains("send_local buffer reset 0"));
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let backend =
                crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
            let mut vm =
                BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
            let receiver = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
            let BytecodeValue::String(c) = vm
                .send_bytecode_message(receiver, "lower:", vec![BytecodeValue::String(artifact)])
                .unwrap()
            else {
                panic!("expected C")
            };
            assert!(!c.starts_with("compiler-error"), "{c}");
            let c_path = directory.join("fixture.c");
            let binary = directory.join("fixture");
            fs::write(&c_path, c).unwrap();
            let built = Command::new("cc")
                .args([
                    "-std=c11",
                    "-O1",
                    "-fsanitize=address,undefined",
                    "-fno-sanitize-recover=all",
                ])
                .arg(&c_path)
                .arg("-o")
                .arg(&binary)
                .output()
                .unwrap();
            assert!(
                built.status.success(),
                "{}",
                String::from_utf8_lossy(&built.stderr)
            );
            let output = Command::new(&binary)
                .current_dir(&directory)
                .env_clear()
                .env("ASAN_OPTIONS", "symbolize=0")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(output.stderr.is_empty());
            assert_eq!(
                String::from_utf8(output.stdout).unwrap(),
                format!("{}\n", expected.join("\n"))
            );
            fs::remove_dir_all(directory).unwrap();
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn compiler_selector_fix_preserves_self_prefix_diagnostics_and_compiler_reuse() {
    let program = compiler();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
    vm.max_call_depth = 256;
    let owner = vm
        .construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
        .unwrap();
    for source in [
        "class Owner { msg reset first: Number second second: Number third third: Number fourth fourth: Number {} msg bad { [self reset]; } } fn main() {}",
        "class Owner { msg reset: Number {} msg bad { [self reset]; } } fn main() {}",
    ] {
        let BytecodeValue::String(tokens) = vm
            .send_bytecode_message(owner.clone(), "lex:", vec![BytecodeValue::String(source.into())])
            .unwrap()
        else {
            panic!("expected tokens")
        };
        let BytecodeValue::String(result) = vm
            .send_bytecode_message(
                owner.clone(),
                "bytecode:",
                vec![BytecodeValue::String(tokens)],
            )
            .unwrap()
        else {
            panic!("expected result")
        };
        assert!(
            result.starts_with("compiler-error\nmessage reset expects "),
            "{result}"
        );
    }
    let BytecodeValue::String(tokens) = vm
        .send_bytecode_message(
            owner.clone(),
            "lex:",
            vec![BytecodeValue::String(PROGRAM.into())],
        )
        .unwrap()
    else {
        panic!("expected tokens")
    };
    let BytecodeValue::String(result) = vm
        .send_bytecode_message(owner, "bytecode:", vec![BytecodeValue::String(tokens)])
        .unwrap()
    else {
        panic!("expected bytecode")
    };
    assert!(result.contains("send_local buffer reset 0"), "{result}");
}
