use super::*;

#[test]
fn compiler_flow_budget_refusal_native_profiles_preserve_state() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        let start=source.find("class CompilerLocalFlow {").unwrap();
        let end=source.find("class OxCompiler:").unwrap();
        let driver=r#"
fn main() {
    let flow = CompilerLocalFlow;
    [flow check: "return_unit\n" initial: "" names: "a\n"];
    flow.updates = 16384;
    flow.states = Json.object();
    flow.seen = Json.object();
    [flow.seen setBool: "0" value: false];
    [flow offerBits: 0 state: 0];
    [flow offerBits: 0 state: 0];
    println(String.concat(flow.error, ""));
    println([flow.seen bool: "0"]);
    println([flow.states has: "0"]);
    [flow check: "return_unit\n" initial: "" names: "a\n"];
    flow.updates = 16384;
    flow.states = Json.object();
    flow.seen = Json.object();
    [flow.seen setBool: "0" value: false];
    [flow offer: 0 state: ""];
    [flow offer: 0 state: ""];
    println(String.concat(flow.error, ""));
    println([flow.seen bool: "0"]);
    println([flow.states has: "0"]);
    [flow check: "jump_if_false next\nlabel next\nreturn_unit\n" initial: "" names: "a\n"];
    flow.updates = 16384;
    flow.states = Json.object();
    [flow.states setNumber: "0" value: 0];
    flow.seen = Json.object();
    [flow.seen setBool: "0" value: true];
    [flow.seen setBool: "1" value: false];
    [flow.seen setBool: "2" value: false];
    [flow.queue append: "0"];
    println([flow solveBits]);
    println([flow.seen bool: "1"]);
    println([flow.states has: "1"]);
}
"#;
        let program=Parser::new(&format!("{}{driver}",&source[start..end])).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let summary=compiler_bytecode_summary(&program);
        let bytecode=format!("oox-bytecode 1\nmodule flow-budget.oox\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        let backend=crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let emitter=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(emitter,"lower:",vec![BytecodeValue::String(bytecode)]).unwrap()else{panic!("expected C");};
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        let dir=env::temp_dir().join(format!("oxide-flow-budget-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();
        for sanitized in [false,true] {
            let path=dir.join("test.c");let binary=dir.join("test");fs::write(&path,&code).unwrap();
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"}else{"-O2"}]);
            if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let built=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
            let result=std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());
            assert_eq!(String::from_utf8(result.stdout).unwrap(),"linked local flow update budget exceeded\nfalse\nfalse\n".repeat(3));
        }
        fs::remove_dir_all(dir).unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_flow_branch_dispatch_preserves_graph_trace() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        let bits_new=r#"            if terminal {} else {
                if String.equals(operation, "jump") {
                    [self offerBits: [self.labels number: operand] state: state];
                } else {
                    if String.startsWith(operation, "jump_if_") { [self offerBits: [self.labels number: operand] state: state]; }
                    [self offerBits: Number.add(Number.parseOr(bitKey, 0), 1) state: state];
                }
            }
"#;
        let bits_old=r#"            let jump = String.equals(operation, "jump");
            if jump { [self offerBits: [self.labels number: operand] state: state]; }
            if String.startsWith(operation, "jump_if_") { [self offerBits: [self.labels number: operand] state: state]; }
            if [self not: terminal] {
                if [self not: jump] { [self offerBits: Number.add(Number.parseOr(bitKey, 0), 1) state: state]; }
            }
"#;
        assert_eq!(source.matches(bits_new).count(),1);
        let text_new=r#"            if terminal {} else {
                if String.equals(operation, "jump") {
                    [self offer: [self.labels number: operand] state: state];
                } else {
                    if String.startsWith(operation, "jump_if_") { [self offer: [self.labels number: operand] state: state]; }
                    [self offer: Number.add(Number.parseOr(key, 0), 1) state: state];
                }
            }
"#;
        let text_old=r#"            let jump = String.equals(operation, "jump");
            if jump {
                [self offer: [self.labels number: operand] state: state];
            }
            if String.startsWith(operation, "jump_if_") {
                [self offer: [self.labels number: operand] state: state];
            }
            if [self not: terminal] {
                if [self not: jump] {
                    [self offer: Number.add(Number.parseOr(key, 0), 1) state: state];
                }
            }
"#;
        assert_eq!(source.matches(text_new).count(),1);
        let reference=source.replace(bits_new,bits_old).replace(text_new,text_old);
        let mut snapshots=Vec::new();let mut costs=Vec::new();
        for text in [&reference,source] {
            compiler_typecheck_for_host(text).unwrap();
            let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()),HashMap::new()).unwrap();
            let flow=vm.construct_bytecode_object("CompilerLocalFlow",vec![]).unwrap();
            let mut values=Vec::new();let mut cost=0;
            for padding in [0,40] { for tail in ["load_local a\nreturn_unit\n", "jump done\nload_local b\nlabel done\nreturn_unit\n", "jump_if_false done\nstore_local a\nlabel done\nload_local a\n", "label loop\nstore_local b\njump_if_true loop\nload_local b\n", "return_value\nload_local unknown\n", "jump missing\n", "label same\nlabel same\n", "jump_if_weird end\nlabel end\nreturn_unit\n"] {
                let body=format!("{}{}", "store_local a\n".repeat(padding),tail);
                for names in ["a\nb\nc\nd\n","a\nb\nc\nd", "a\na\n", "a\r\nb\r\n", "雪\n\0\n"] {for initial in ["","a\n","a\nb\nc\nd\n"] {for selector in ["check:initial:names:","checkCompact:initial:names:"] {
                    vm.instruction_steps=0;vm.execution_started_at=Instant::now();
                    let result=vm.send_bytecode_message(flow.clone(),selector,vec![BytecodeValue::String(body.clone()),BytecodeValue::String(initial.into()),BytecodeValue::String(names.into())]).unwrap();
                    cost+=vm.instruction_steps;values.push(format_bytecode_value(&result));
                    for field in ["operations","operands","labels","states","seen","count","updates","labelNames","error","bits","initialBits","normalizedState","normalizedOrder"] {
                        values.push(format_bytecode_value(&vm.bytecode_object_field(flow.clone(),field).unwrap()));
                    }
                } } }
            } }
            snapshots.push(values);costs.push(cost);
        }
        assert_eq!(snapshots[0],snapshots[1]);assert!(costs[1]<costs[0],"dispatch costs: {costs:?}");
        eprintln!("flow dispatch graph comparisons=480 reference={} candidate={}",costs[0],costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_flow_budget_refusal_does_not_publish_unstored_states() {
    let source=include_str!("../../../compiler/ooxc.oox");
    let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(source).unwrap().parse_program().unwrap()),HashMap::new()).unwrap();
    for selector in ["offerBits:state:","offer:state:","solveBits"] {
        let flow=vm.construct_bytecode_object("CompilerLocalFlow",vec![]).unwrap();
        vm.send_bytecode_message(flow.clone(),"check:initial:names:",vec![BytecodeValue::String("return_unit\n".into()),BytecodeValue::String("".into()),BytecodeValue::String("a\n".into())]).unwrap();
        for field in ["states","seen"] {
            let value=if field=="seen" {serde_json::json!({"0":false})}else{serde_json::json!({})};
            vm.set_bytecode_object_field(flow.clone(),field,BytecodeValue::Json(Rc::new(RefCell::new(value)))).unwrap();
        }
        vm.set_bytecode_object_field(flow.clone(),"updates",BytecodeValue::Number(16384)).unwrap();
        for _ in 0..2 {
            let args=if selector=="solveBits" {vec![]}else{vec![BytecodeValue::Number(0),if selector.starts_with("offerBits") {BytecodeValue::Number(0)}else{BytecodeValue::String("".into())}]};
            let result=vm.send_bytecode_message(flow.clone(),selector,args).unwrap();
            if selector=="solveBits" {assert_eq!(result,BytecodeValue::String("linked local flow update budget exceeded".into()));}
            assert_eq!(vm.bytecode_object_field(flow.clone(),"error").unwrap(),BytecodeValue::String("linked local flow update budget exceeded".into()));
            for field in ["states","seen"] {
                let BytecodeValue::Json(value)=vm.bytecode_object_field(flow.clone(),field).unwrap()else{panic!("expected JSON");};
                if field=="seen" {assert_eq!(value.borrow().get("0"),Some(&serde_json::json!(false)),"{selector} published seen after refusal");}
                else {assert!(!value.borrow().as_object().unwrap().contains_key("0"),"{selector} published {field} after refusal");}
            }
        }
    }
    let flow=vm.construct_bytecode_object("CompilerLocalFlow",vec![]).unwrap();
    vm.send_bytecode_message(flow.clone(),"check:initial:names:",vec![BytecodeValue::String("jump_if_false next\nlabel next\nreturn_unit\n".into()),BytecodeValue::String("".into()),BytecodeValue::String("a\n".into())]).unwrap();
    for (field,value) in [("states",serde_json::json!({"0":0})),("seen",serde_json::json!({"0":true,"1":false,"2":false}))] {
        vm.set_bytecode_object_field(flow.clone(),field,BytecodeValue::Json(Rc::new(RefCell::new(value)))).unwrap();
    }
    vm.set_bytecode_object_field(flow.clone(),"updates",BytecodeValue::Number(16384)).unwrap();
    let queue=vm.bytecode_object_field(flow.clone(),"queue").unwrap();
    vm.send_bytecode_message(queue,"append:",vec![BytecodeValue::String("0".into())]).unwrap();
    let diagnostic=vm.send_bytecode_message(flow,"solveBits",vec![]).unwrap();
    assert_eq!(diagnostic,BytecodeValue::String("linked local flow update budget exceeded".into()));
}

#[test]
fn compiler_flow_bitset_matches_string_solver() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let mut program = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        program.items.extend(Parser::new("fn main() {}").unwrap().parse_program().unwrap().items);
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut comparisons = 0;
        for count in [4, 16, 63, 64] {
            let canonical = (0..count).map(|i| format!("v{i}\n")).collect::<String>();
            for names in [canonical.clone(), format!("{canonical}v0\n"), canonical.trim_end().to_owned(), format!("{canonical}雪\n"), format!("{canonical}\n"), canonical.replace('\n', "\r\n")] {
                for initial in [String::new(), canonical.clone(), "v0\nv2\nunknown\n".into()] {
                    for tail in ["load_local v0\nreturn_unit\n", "load_local v3\nreturn_unit\n", "send_local unknown\nreturn_unit\n", "store_local unknown\nload_local unknown\nreturn_unit\n", "label loop\nstore_local v2\njump_if_false loop\nload_local v2\nreturn_unit\n", "jump missing\n", "label end\nlabel end\n"] {
                        let body = format!("jump_if_false end\nstore_local v0\n{}label end\n{tail}", "store_local v1\n".repeat(40));
                        let args = vec![BytecodeValue::String(body), BytecodeValue::String(initial.clone()), BytecodeValue::String(names.clone())];
                        vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
                        let expected = vm.send_bytecode_message(flow.clone(), "check:initial:names:", args.clone()).unwrap();
                        vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
                        let actual = vm.send_bytecode_message(flow.clone(), "checkCompact:initial:names:", args).unwrap();
                        assert_eq!(actual, expected, "count={count} names={names:?} initial={initial:?} tail={tail:?}");
                        if count <= 63 && names == canonical && !tail.contains("missing") && !tail.contains("label end") {
                            let BytecodeValue::Json(states) = vm.bytecode_object_field(flow.clone(), "states").unwrap() else { panic!("states object"); };
                            assert!(matches!(states.borrow().get("0"), Some(JsonValue::Number(_))), "eligible fixture must execute bitset solver");
                        }
                        comparisons += 1;
                    }
                }
            }
        }
        for (nodes, names, eligible) in [
            (31, "a\nb\nc\nd\n".to_owned(), false),
            (32, "a\nb\nc\nd\n".to_owned(), true),
            (32, format!("{}\nb\nc\nd\n", "a".repeat(8185)), true),
            (32, format!("{}\nb\nc\nd\n", "a".repeat(8186)), false),
        ] {
            vm.set_bytecode_object_field(flow.clone(), "count", BytecodeValue::Number(nodes)).unwrap();
            vm.set_bytecode_object_field(flow.clone(), "order", BytecodeValue::String(names)).unwrap();
            vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
            assert_eq!(vm.send_bytecode_message(flow.clone(), "prepareBits:", vec![BytecodeValue::String(String::new())]).unwrap(), BytecodeValue::Bool(eligible));
        }
        vm.send_bytecode_message(flow.clone(), "checkCompact:initial:names:", vec![BytecodeValue::String("store_local a\n".repeat(40)), BytecodeValue::String(String::new()), BytecodeValue::String("a\nb\nc\nd\n".into())]).unwrap();
        for (updates, expected) in [(16383, ""), (16384, "linked local flow update budget exceeded")] {
            vm.set_bytecode_object_field(flow.clone(), "updates", BytecodeValue::Number(updates)).unwrap();
            vm.set_bytecode_object_field(flow.clone(), "seen", BytecodeValue::Json(Rc::new(RefCell::new(serde_json::json!({"0": false}))))).unwrap();
            vm.set_bytecode_object_field(flow.clone(), "error", BytecodeValue::String(String::new())).unwrap();
            vm.send_bytecode_message(flow.clone(), "offerBits:state:", vec![BytecodeValue::Number(0), BytecodeValue::Number(0)]).unwrap();
            assert_eq!(vm.bytecode_object_field(flow.clone(), "error").unwrap(), BytecodeValue::String(expected.into()));
        }
        eprintln!("bitset/string flow comparisons={comparisons}; eligibility and update boundaries passed");
    }).unwrap().join().unwrap();
}
