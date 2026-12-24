use super::*;

fn reference_source() -> String {
    let mut source = include_str!("../../../compiler/ooxc.oox").to_owned();
    let start = source.find("    msg bytecodeValidateCalls tokens:").unwrap();
    let end = source[start..].find("    msg bytecodeFunctionParameterTypesFor").unwrap() + start;
    source.replace_range(start..end, include_str!("compiler_condition_pass_reference.txt"));
    for tokens in ["lexical", "tokens"] {
        let pending = "if String.isEmpty(self.unknownType) { self.unknownType = String.concat(self.validationConditionError, \"\"); }";
        let replacement = format!("[self validateIfConditions: {tokens} source: {tokens} calls: false];");
        source = source.replacen(pending, &replacement, 1);
    }
    source
}

#[test]
fn compiler_try_local_and_static_result_execute() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let source = "class Box { msg value -> Result<Number, String> { return Result.ok(3); } msg failure -> Result<Number, String> { return Result.err(\"failure\"); } } fn local(x: Result<Number, String>) -> Result<Number, String> { let n = try x; return Result.ok(n); } fn direct() -> Result<Number, String> { let n = try Result.ok(7); return Result.ok(n); } fn direct_error() -> Result<Number, String> { let n = try Result.err(\"failure\"); return Result.ok(n); } fn message(b: Box) -> Result<Number, String> { let n = try [b value]; return Result.ok(n); } fn message_error(b: Box) -> Result<Number, String> { let n = try [b failure]; return Result.ok(n); } fn main() {}";
        assert!(typecheck_program(&Parser::new(source).unwrap().parse_program().unwrap()).is_ok());
        let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        let mut host = BytecodeVm::parse(&compiler_bytecode_summary(&compiler), HashMap::new()).unwrap();
        host.max_call_depth = 256;
        let instance = host.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        host.set_bytecode_object_field(instance.clone(), "bytecodeUseConstants", BytecodeValue::Bool(false)).unwrap();
        let tokens = host.send_bytecode_message(instance.clone(), "lex:", vec![BytecodeValue::String(source.into())]).unwrap();
        let BytecodeValue::String(code) = host.send_bytecode_message(instance, "bytecode:", vec![tokens]).unwrap() else { panic!("expected bytecode") };
        let mut program = BytecodeVm::parse(&code, HashMap::new()).unwrap_or_else(|error| panic!("{error}: {code}"));
        for value in [BytecodeValue::Result { value: Some(Box::new(BytecodeValue::Number(9))), error: None }, BytecodeValue::Result { value: None, error: Some(Box::new(BytecodeValue::String("failure".into()))) }] {
            assert_eq!(program.call("local", vec![value.clone()]).unwrap(), value);
        }
        assert_eq!(program.call("direct", vec![]).unwrap(), BytecodeValue::Result { value: Some(Box::new(BytecodeValue::Number(7))), error: None });
        let failure = BytecodeValue::Result { value: None, error: Some(Box::new(BytecodeValue::String("failure".into()))) };
        assert_eq!(program.call("direct_error", vec![]).unwrap(), failure);
        let object = program.construct_bytecode_object("Box", vec![]).unwrap();
        assert_eq!(program.call("message", vec![object.clone()]).unwrap(), BytecodeValue::Result { value: Some(Box::new(BytecodeValue::Number(3))), error: None });
        assert_eq!(program.call("message_error", vec![object]).unwrap(), failure);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_condition_call_walk_preserves_full_linked_diagnostics() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source = include_str!("../../../compiler/ooxc.oox");
        compiler_typecheck_for_host(source).expect("compiler source ownership and types");
        let reference = reference_source();
        let mut vms = [reference.as_str(),source].map(|text| BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()),HashMap::new()).unwrap());
        for vm in &mut vms {vm.max_call_depth=256;}
        let mut inputs = Vec::new();
        for value in ["true", "1", "\"text\""] {
            for condition in ["x", "f(x)", "Number.add(1,2)", "String.isEmpty(x)", "String.equals(x,\"a\")", "true", "1", "[box flag]"] {
                for prefix in ["", "Number.add(true,1);", "f(1);", "if true {let x=false;}"] {
                    for keyword in ["if","while"] {
                        inputs.push(format!("fn f(value: Bool) -> Bool {{return value;}} class Box {{msg flag -> Bool {{return true;}}}} fn main() {{let box=Box; let x={value}; {prefix} {keyword} {condition} {{println(\"body\");}}}}"));
                    }
                }
            }
        }
        inputs.extend([
            "fn main() {if 1 {} Number.add(true,1);}".into(),
            "fn f(value: Bool) {} fn main() {if 1 {} f(1);}".into(),
            "fn main() {if 1 {} while false {} if true {}}".into(),
            "fn main() {if if true {}}".into(),
            "fn main() {}".into(),
            "fn bad() -> Number {return true;} fn main() {if 1 {}}".into(),
            "fn f() -> Number {return 1;} fn main() {if f() {}}".into(),
            "class Box {var x: Bool; msg check {if self.x {}}} fn main() {}".into(),
            "fn main() {if true {if false {}} while true {if 1 {}}}".into(),
            "fn main() {let x=true; if x {} } fn later() {let x=1; if x {}}".into(),
        ]);
        let mut costs=[0usize;2];
        for (index,input) in inputs.iter().enumerate() {
            let lexer=vms[0].construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let tokens=vms[0].send_bytecode_message(lexer,"lex:",vec![BytecodeValue::String(input.clone())]).unwrap();
            let mut outputs=Vec::new();
            for (side,vm) in vms.iter_mut().enumerate() {
                let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
                vm.instruction_steps=0; vm.execution_started_at=Instant::now();
                outputs.push(vm.send_bytecode_message(compiler,"checkLinkedTokens:",vec![tokens.clone()]).unwrap());
                costs[side]+=vm.instruction_steps;
            }
            assert_eq!(outputs[0],outputs[1],"fixture {index}: {input}");
        }
        eprintln!("condition fusion fixtures={} reference_steps={} candidate_steps={}",inputs.len(),costs[0],costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
#[ignore = "paired full compilation under ordinary production budgets"]
fn compiler_condition_call_walk_preserves_production_compilation() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        let reference=reference_source();
        let artifacts=[reference.as_str(),source].map(|text|compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()));
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        for input in ["compiler/ooxc.oox","oox-staged-compiler.oox"] {
            let mut outputs=Vec::new();let mut costs=Vec::new();
            for artifact in &artifacts {
                let mut vm=BytecodeVm::parse(artifact,HashMap::from([
                    ("compiler.input".into(),root.join(input).to_string_lossy().into_owned()),
                    ("compiler.mode".into(),"bytecode-value".into()),
                    ("runtime.max_call_depth".into(),"256".into()),
                ])).unwrap();
                assert_eq!(vm.max_instruction_steps,MAX_BYTECODE_INSTRUCTIONS);
                assert_eq!(vm.max_execution_duration,Duration::from_millis(30000));
                let BytecodeValue::String(output)=vm.call("main",vec![]).unwrap() else {panic!("expected bytecode")};
                assert!(output.starts_with("oox-bytecode 1\n"),"{output}");
                costs.push(vm.instruction_steps);outputs.push(output);
            }
            assert_eq!(outputs[0],outputs[1],"{input}");
            assert!(costs[1]<costs[0],"{input}: {costs:?}");
            eprintln!("condition fusion input={input} reference_steps={} current_steps={} bytes={}",costs[0],costs[1],outputs[0].len());
        }
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_try_non_result_parity_gap_is_characterized() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let input = "fn number() -> Number { return 1; } fn main() { let value = try number(); }";
        let program = Parser::new(input).unwrap().parse_program().unwrap();
        let reference = typecheck_program(&program).unwrap_err().to_string();
        assert!(reference.contains("try expects"), "{reference}");
        let valid = "fn value() -> Result<Number, String> { return Result.ok(1); } fn run() -> Result<Number, String> { let n = try value(); return Result.ok(n); } fn main() {}";
        assert!(typecheck_program(&Parser::new(valid).unwrap().parse_program().unwrap()).is_ok());
        let incompatible = "fn value() -> Result<Number, Number> { return Result.ok(1); } fn run() -> Result<Number, String> { let n = try value(); return Result.ok(n); } fn main() {}";
        let error = typecheck_program(&Parser::new(incompatible).unwrap().parse_program().unwrap()).unwrap_err().to_string();
        assert!(error.contains("type mismatch"), "{error}");
        let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&compiler), HashMap::new()).unwrap();
        vm.max_call_depth = 256;
        let number_mismatch = "type mismatch: expected `Result<Number, String>`, got `Result<Never, Number>`";
        for (source, expected) in [
            (
                r#"fn run() -> Result<Number, String> { let x = Result.err(1); let y = try x; return Result.ok(y); } fn main() {}"#,
                number_mismatch,
            ),
            (
                r#"fn run() -> Result<Number, String> { let x = Result.err("failure"); let y = try x; return Result.ok(y); } fn main() {}"#,
                "",
            ),
            (
                r#"fn run() -> Result<Number, String> { let x = Result.ok(1); let y = try x; return Result.ok(y); } fn main() {}"#,
                "",
            ),
            (
                r#"fn run() -> Result<Number, String> { let x = Result.err("ok"); if true { let x = Result.err(1); let y = try x; println(y); } return Result.ok(1); } fn main() {}"#,
                number_mismatch,
            ),
            (
                r#"fn run() -> Result<Number, String> { let x = Result.err("ok"); if true { let x = Result.err(1); println(x); } let y = try x; return Result.ok(y); } fn main() {}"#,
                "",
            ),
            (
                r#"fn run() -> Result<Number, String> { let x = Result.err(true); let y = try x; return Result.ok(y); } fn main() {}"#,
                "type mismatch: expected `Result<Number, String>`, got `Result<Never, Bool>`",
            ),
            (
                r#"fn main() { let x = Result.ok(1); let y = try x; }"#,
                "type mismatch: expected `Unit`, got `Result<Never, Never>`",
            ),
            (
                r#"fn run() -> Result<Number, String> { let x = Result.err(1); let n = try 1; let y = try x; return Result.ok(y); } fn main() {}"#,
                "try expects `Result<T, E>`, got `Number`",
            ),
        ] {
            let program = Parser::new(source).unwrap().parse_program().unwrap();
            let reference = typecheck_program(&program).err().map(|e| e.to_string()).unwrap_or_default();
            assert_eq!(reference, expected, "reference checker: {source}");

            let instance = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let tokens = vm.send_bytecode_message(instance.clone(), "lex:", vec![BytecodeValue::String(source.into())]).unwrap();
            let linked = vm.send_bytecode_message(instance, "checkLinkedTokens:", vec![tokens]).unwrap();
            assert_eq!(linked, BytecodeValue::String(expected.into()), "linked checker: {source}");
        }
        let literal = "fn main() { let value = try 1; }";
        let local_number = "fn run(x: Number) -> Result<Number, String> { let value = try x; return Result.ok(value); } fn main() {}";
        let local_error_mismatch = "fn run(x: Result<Number, Number>) -> Result<Number, String> { let value = try x; return Result.ok(value); } fn main() {}";
        let local_result = "fn run(x: Result<Number, String>) -> Result<Number, String> { let value = try x; return Result.ok(value); } fn main() {}";
        let local_shadow = "fn run(x: Result<Number, String>) -> Result<Number, String> { if true { let x = 1; println(x); } let value = try x; return Result.ok(value); } fn main() {}";
        let local_shadow_invalid = "fn run(x: Result<Number, String>) -> Result<Number, String> { if true { let x = 1; let value = try x; println(value); } return Result.ok(1); } fn main() {}";
        let initializer_shadow_invalid = "fn run(x: Number) -> Result<Number, String> { if true { let x = try x; println(x); } return Result.ok(1); } fn main() {}";
        let local_call_invalid = "fn number() -> Number { return 1; } fn run() -> Result<Number, String> { let x = number(); let y = try x; return Result.ok(y); } fn main() {}";
        let local_static_invalid = "fn run() -> Result<Number, String> { let x = Number.add(1, 2); let y = try x; return Result.ok(y); } fn main() {}";
        let local_call_bad_error = "fn value() -> Result<Number, Number> { return Result.err(1); } fn run() -> Result<Number, String> { let x = value(); let y = try x; return Result.ok(y); } fn main() {}";
        let local_call_valid = "fn value() -> Result<Number, String> { return Result.ok(1); } fn run() -> Result<Number, String> { let x = value(); let y = try x; return Result.ok(y); } fn main() {}";
        let local_call_nested_bad = "fn value() -> Result<Number, Result<Number, String>> { return Result.ok(1); } fn run() -> Result<Number, Result<Number, Number>> { let x = value(); let y = try x; return Result.ok(y); } fn main() {}";
        let static_bad = "fn main() { let value = try Number.add(1, 2); }";
        let static_good = "fn run() -> Result<Number, String> { let value = try Result.ok(1); return Result.ok(value); } fn main() {}";
        let static_error_bad = "fn run() -> Result<Number, String> { let value = try Result.err(1); return Result.ok(value); } fn main() {}";
        let static_error_good = "fn run() -> Result<Number, String> { let value = try Result.err(\"failure\"); return Result.ok(value); } fn main() {}";
        let static_unit_bad = "fn main() { let value = try Result.ok(1); }";
        let nested = "fn value(x: Result<Number, Result<Number, String>>) -> Result<Number, Result<Number, String>> { return x; } fn run(x: Result<Number, Result<Number, String>>) -> Result<Number, Result<Number, String>> { let n = try value(x); return Result.ok(n); } fn main() {}";
        let nested_bad = "fn value(x: Result<Number, Result<Number, String>>) -> Result<Number, Result<Number, String>> { return x; } fn run(x: Result<Number, Result<Number, String>>) -> Result<Number, Result<Number, Number>> { let n = try value(x); return Result.ok(n); } fn main() {}";
        let method = "fn value() -> Result<Number, String> { return Result.ok(1); } class Box { msg run -> Result<Number, String> { let n = try value(); return Result.ok(n); } } fn main() {}";
        let method_bad = "fn value() -> Result<Number, Number> { return Result.ok(1); } class Box { msg run -> Result<Number, String> { let n = try value(); return Result.ok(n); } } fn main() {}";
        assert!(typecheck_program(&Parser::new(local_shadow).unwrap().parse_program().unwrap()).is_ok());
        assert!(typecheck_program(&Parser::new(local_shadow_invalid).unwrap().parse_program().unwrap()).is_err());
        let shadow_instance = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let shadow_tokens = vm.send_bytecode_message(shadow_instance.clone(), "lex:", vec![BytecodeValue::String(local_shadow_invalid.into())]).unwrap();
        let shadow_result = vm.send_bytecode_message(shadow_instance, "checkLinkedTokens:", vec![shadow_tokens]).unwrap();
        assert_eq!(shadow_result, BytecodeValue::String("try expects `Result<T, E>`, got `Number`".into()), "linked checker behavior changed; update this parity characterization");
        assert!(typecheck_program(&Parser::new(initializer_shadow_invalid).unwrap().parse_program().unwrap()).is_err());
        let init_instance = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let init_tokens = vm.send_bytecode_message(init_instance.clone(), "lex:", vec![BytecodeValue::String(initializer_shadow_invalid.into())]).unwrap();
        let init_result = vm.send_bytecode_message(init_instance, "checkLinkedTokens:", vec![init_tokens]).unwrap();
        assert_eq!(init_result, BytecodeValue::String("try expects `Result<T, E>`, got `Number`".into()), "linked checker behavior changed; update this parity characterization");
        for (source, expected) in [(local_call_invalid, "try expects `Result<T, E>`, got `Number`"), (local_static_invalid, "try expects `Result<T, E>`, got `Number`"), (local_call_bad_error, "type mismatch: expected `Result<Number, String>`, got `Result<Never, Number>`"), (local_call_nested_bad, "type mismatch: expected `Result<Number, Result<Number, Number>>`, got `Result<Never, Result<Number, String>>`")] {
            assert!(typecheck_program(&Parser::new(source).unwrap().parse_program().unwrap()).is_err());
            let instance = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let tokens = vm.send_bytecode_message(instance.clone(), "lex:", vec![BytecodeValue::String(source.into())]).unwrap();
            let result = vm.send_bytecode_message(instance, "checkLinkedTokens:", vec![tokens]).unwrap();
            assert_eq!(result, BytecodeValue::String(expected.into()));
        }
        assert!(typecheck_program(&Parser::new(local_call_valid).unwrap().parse_program().unwrap()).is_ok());
        let valid_instance = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let valid_tokens = vm.send_bytecode_message(valid_instance.clone(), "lex:", vec![BytecodeValue::String(local_call_valid.into())]).unwrap();
        let valid_result = vm.send_bytecode_message(valid_instance, "checkLinkedTokens:", vec![valid_tokens]).unwrap();
        assert_eq!(valid_result, BytecodeValue::String("".into()));
        for (source, expect_reference_ok, linked_error) in [(input, false, Some("try expects `Result<T, E>`, got `Number`")), (literal, false, Some("try expects `Result<T, E>`, got `Number`")), (local_number, false, Some("try expects `Result<T, E>`, got `Number`")), (local_error_mismatch, false, Some("type mismatch: expected `Result<Number, String>`, got `Result<Never, Number>`")), (local_result, true, None), (local_shadow, true, None), (static_bad, false, Some("try expects `Result<T, E>`, got `Number`")), (static_good, true, None), (static_error_good, true, None), (static_unit_bad, false, Some("type mismatch: expected `Unit`, got `Result<Never, Never>`")), (static_error_bad, false, Some("type mismatch: expected `Result<Number, String>`, got `Result<Never, Number>`")), (valid, true, None), (incompatible, false, Some("type mismatch: expected `Result<Number, String>`, got `Result<Never, Number>`")), (nested, true, None), (nested_bad, false, Some("type mismatch: expected `Result<Number, Result<Number, Number>>`, got `Result<Never, Result<Number, String>>`")), (method, true, None), (method_bad, false, Some("type mismatch: expected `Result<Number, String>`, got `Result<Never, Number>`"))] {
            let reference_result = typecheck_program(&Parser::new(source).unwrap().parse_program().unwrap());
            assert_eq!(reference_result.is_ok(), expect_reference_ok);
            let instance = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let tokens = vm.send_bytecode_message(instance.clone(), "lex:", vec![BytecodeValue::String(source.into())]).unwrap();
            let result = vm.send_bytecode_message(instance, "checkLinkedTokens:", vec![tokens]).unwrap();
            assert_eq!(result, BytecodeValue::String(linked_error.unwrap_or("").into()), "linked checker behavior changed; update this parity characterization");
            eprintln!("reference={reference_result:?}; linked={result:?}");
        }
    }).unwrap().join().unwrap();
}
