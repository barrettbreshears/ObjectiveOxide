use super::*;

fn artifact(program: &Program) -> String {
    let summary = compiler_bytecode_summary(program);
    format!("oox-bytecode 1\nmodule json-has.oox\n{}", summary.lines().skip(1).collect::<Vec<_>>().join("\n"))
}

#[test]
fn json_has_matches_ast_bytecode_scalar_and_native_without_mutation() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let cases = [
            (r#"fn main() {
                let doc = Json.object();
                [doc setString: "empty" value: ""]; [doc setNumber: "zero" value: 0]; [doc setBool: "no" value: false];
                let nested = Json.object(); [nested setNumber: "x" value: 1]; [doc setJson: "nested" value: nested];
                let array = Json.array(); [doc setJson: "array" value: array];
                [doc setNumber: "é" value: 1]; [doc setNumber: "" value: 9];
                [doc setNumber: String.concat("a", String.concat(String.fromCodepoint(0), "b")) value: 2];
                let before = [doc encode];
                println([doc has: "missing"]); println(String.equals(before, [doc encode]));
                println([doc has: "empty"]); println([doc has: "zero"]); println([doc has: "no"]);
                println([doc has: "null"]); println([doc has: "nested"]); println([doc has: "array"]);
                println([doc has: "é"]); println([doc has: ""]);
                println([doc has: String.concat("a", String.concat(String.fromCodepoint(0), "b"))]);
                println([doc has: "a"]);
                let holder = Json.object(); [holder setJson: "copy" value: doc];
                let copy = [holder object: "copy"]; [doc setBool: "later" value: true];
                println([copy has: "later"]); println([doc has: "later"]);
                [doc setBool: "later" value: false]; println([doc has: "later"]);
            }"#, Some("false\ntrue\ntrue\ntrue\ntrue\nfalse\ntrue\ntrue\ntrue\ntrue\ntrue\nfalse\nfalse\ntrue\ntrue\n")),
            ("fn main() { let doc = Json.object(); let key = \"a\"; println([doc has: key]); println(key); [doc setNumber: key value: 1]; println([doc has: key]); println(key); }", Some("false\na\ntrue\na\n")),
            ("fn main() { let doc = Json.parse(\"{\\\"null\\\":null}\"); println([doc has: \"null\"]); println([doc has: \"missing\"]); }", Some("true\nfalse\n")),
            ("fn main() { let doc = Json.array(); println([doc has: \"x\"]); }", None),
            ("fn main() { let doc = Json.parse(\"null\"); println([doc has: \"x\"]); }", None),
            ("fn main() { let doc = Json.object(); println([doc has: 1]); }", None),
        ];
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut native = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let backend = native.construct_bytecode_object("NativeC", vec![]).unwrap();
        let scalar = crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
        let mut scalar = BytecodeVm::parse(&compiler_bytecode_summary(&scalar), HashMap::new()).unwrap();
        scalar.max_call_depth = 256;
        let runner = scalar.construct_bytecode_object("ScalarVm", vec![BytecodeValue::Number(10000)]).unwrap();
        let directory = env::temp_dir().join(format!("oxide-json-has-{}-{}", std::process::id(), now_epoch_ms()));
        fs::create_dir(&directory).unwrap();
        for (index, (source, expected)) in cases.iter().enumerate() {
            let program = Parser::new(source).unwrap().parse_program().unwrap();
            if index + 1 == cases.len() { assert!(typecheck_program(&program).is_err()); }
            else { typecheck_program(&program).unwrap(); }
            let mut ast = Runtime::with_options(&program, RuntimeOptions::default());
            let ast_result = ast.run_main();
            let bytecode = artifact(&program);
            let bytecode_result = execute_bytecode_for_host(&bytecode);
            scalar.instruction_steps = 0; scalar.execution_started_at = Instant::now();
            let interpreted = scalar.send_bytecode_message(runner.clone(), "execute:", vec![BytecodeValue::String(bytecode.clone())]).unwrap();
            let BytecodeValue::String(interpreted) = interpreted else { panic!("expected scalar result") };
            if let Some(expected) = expected {
                ast_result.unwrap(); assert_eq!(ast.output.join("\n") + "\n", *expected);
                assert_eq!(bytecode_result.unwrap().join("\n") + "\n", *expected);
                assert_eq!(interpreted, *expected);
            } else {
                assert!(ast_result.is_err()); assert!(bytecode_result.is_err());
                assert!(interpreted.contains("scalar JSON"), "{interpreted}");
            }
            let BytecodeValue::String(c) = native.send_bytecode_message(backend.clone(), "lower:", vec![BytecodeValue::String(bytecode)]).unwrap() else { panic!("expected C") };
            assert!(c.starts_with("#define _POSIX_C_SOURCE"), "{c}");
            for sanitized in [false, true] {
                let path = directory.join("test.c"); let binary = directory.join("test"); fs::write(&path, &c).unwrap();
                let mut cc = std::process::Command::new("cc"); cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
                if sanitized { cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]); }
                let built = cc.arg(&path).arg("-o").arg(&binary).output().unwrap();
                assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
                let result = std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1").output().unwrap();
                if let Some(expected) = expected {
                    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr)); assert!(result.stderr.is_empty());
                    assert_eq!(String::from_utf8(result.stdout).unwrap(), *expected);
                } else {
                    assert_eq!(result.status.code(), Some(1)); assert!(result.stdout.is_empty());
                    assert!(String::from_utf8(result.stderr).unwrap().starts_with("native-error:"));
                }
            }
        }
        for (arity, pushes) in [(0, ""), (2, "push_string \"a\"\npush_string \"b\"\n")] {
            let module = format!("oox-bytecode 1\nmodule arity.oox\nentry main\nfn main\ncall Json.object 0\nstore_local doc\n{pushes}send_local doc has: {arity}\nend");
            assert!(execute_bytecode_for_host(&module).is_err());
            let result = scalar.send_bytecode_message(runner.clone(), "execute:", vec![BytecodeValue::String(module.clone())]).unwrap();
            let BytecodeValue::String(result) = result else { panic!("expected scalar refusal") };
            assert!(result.contains("scalar JSON has arity mismatch"), "{result}");
            let BytecodeValue::String(c) = native.send_bytecode_message(backend.clone(), "lower:", vec![BytecodeValue::String(module)]).unwrap() else { panic!("expected C") };
            assert!(c.starts_with("#define _POSIX_C_SOURCE"), "{c}");
            for sanitized in [false, true] {
                let path = directory.join("arity.c"); let binary = directory.join("arity"); fs::write(&path, &c).unwrap();
                let mut cc = std::process::Command::new("cc"); cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
                if sanitized { cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]); }
                let built = cc.arg(&path).arg("-o").arg(&binary).output().unwrap(); assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
                let result = std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1").output().unwrap();
                assert_eq!(result.status.code(), Some(1)); assert!(result.stdout.is_empty());
                assert_eq!(String::from_utf8(result.stderr).unwrap(), "native-error: JSON arity mismatch\n");
            }
        }
        // Reuse after failed inputs must retain neither an error nor prior fields.
        let program = Parser::new("fn main() { let doc = Json.object(); println([doc has: \"later\"]); }").unwrap().parse_program().unwrap();
        let result = scalar.send_bytecode_message(runner, "execute:", vec![BytecodeValue::String(artifact(&program))]).unwrap();
        assert_eq!(result, BytecodeValue::String("false\n".into()));
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
