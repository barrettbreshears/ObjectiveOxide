use super::*;

#[test]
fn compiler_flow_bit_order_final_row_guard_preserves_preparation() {
    let current = include_str!("../../../compiler/ooxc.oox");
    let before = "            if [self has: name entries: self.order] {} else { return false; }";
    let after = "            if [names isEmpty] {\n                if [self has: name entries: self.order] {} else { return false; }\n            }";
    let reference = current.replace(after, before);
    let source = reference.as_str();
    assert_eq!(source.matches(before).count(), 1);
    let candidate = source.replace(before, after);
    let mut inputs = vec![String::new()];
    for first in ["a", "_", "1", "", "雪", "a\rb", "a\0b"] {
        for separator in ["\n", "\r\n"] {
            for tail in ["", "a", "b", "b\n", "b\n\n", "\n", "a\n"] {
                inputs.push(format!("{first}{separator}{tail}"));
            }
        }
    }
    for count in [1, 7, 8, 62, 63, 64] {
        let names = (0..count).map(|index| format!("local{index}\n")).collect::<String>();
        inputs.push(names.clone()); inputs.push(names.trim_end().to_owned());
    }
    inputs.push(format!("{}\n", "a".repeat(8191)));
    inputs.push(format!("{}\n", "a".repeat(8192)));
    let mut outputs = Vec::new();
    let mut pressure = Vec::new();
    for text in [source, candidate.as_str()] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut results = Vec::new();
        for names in &inputs { for initial in ["", "a\n", "local0\nlocal62\n"] { for count in [7, 8] {
            vm.set_bytecode_object_field(flow.clone(), "order", BytecodeValue::String(names.clone())).unwrap();
            vm.set_bytecode_object_field(flow.clone(), "count", BytecodeValue::Number(count)).unwrap();
            vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
            results.push(vm.send_bytecode_message(flow.clone(), "prepareBits:", vec![BytecodeValue::String(initial.into())]).unwrap());
            if names.starts_with("local0\n") && names.lines().count() == 63 && names.ends_with('\n') && initial.is_empty() && count == 8 { pressure.push(vm.instruction_steps); }
            for field in ["bits", "initialBits"] {
                let value = vm.bytecode_object_field(flow.clone(), field).unwrap();
                results.push(match value { BytecodeValue::Json(value) => BytecodeValue::Json(Rc::new(RefCell::new(value.borrow().clone()))), other => other });
            }
        }}}
        outputs.push(results);
    }
    assert_eq!(outputs[0], outputs[1]);
    assert!(pressure[1] < pressure[0], "{pressure:?}");
    eprintln!("bit order comparisons={} pressure={pressure:?}", inputs.len()*6);
}

fn flow_direct_condition_reference(flow: &str) -> String {
    let mut reference=flow.to_owned();
    let patches:Vec<(String,String)>=serde_json::from_str(include_str!("compiler_flow_direct_conditions_candidate.json")).unwrap();
    for (before,after) in patches.into_iter().rev() {
        assert!(reference.contains(&after));
        reference=reference.replace(&after,&before);
    }
    reference
}

#[test]
fn compiler_flow_direct_conditions_candidate_native_profiles_match() {
    let source=include_str!("../../../compiler/ooxc.oox");
    let flow=&source[source.find("class CompilerLocalFlow {").unwrap()..source.find("class OxCompiler:").unwrap()];
    let historical=super::compiler_flow_operation_index_tests::historical_operation_membership(flow);
    let flow=historical.as_str();
    let reference=flow_direct_condition_reference(flow);
    let indexed=flow.replace("class CompilerLocalFlow", "class IndexedLabelFlow");
    let mut driver=String::from("fn main() { let reference=CompilerLocalFlow; let candidate=IndexedLabelFlow; ");
    let mut cases=vec!["jump a\nlabel a".to_owned(),"label a\nlabel a".into(),"jump missing".into(),"label\nlabel".into(),"jump\nlabel".into(),"load_local x\njump missing".into(),"label 雪\njump_if_false 雪\nreturn_unit".into(),"jump a\r\nlabel a\r\n".into(),"jump\t a\nlabel a".into(),"return_unit\njump missing".into()];
    cases.extend([" \tstore_local x\nload_local x\nreturn_unit".into(),"\u{2003}store_local x\nload_local x".into(),"\u{2003}push_number 1\nreturn_unit".into()]);
    let padding=(0..8).map(|index|format!("label pad{index}\n")).collect::<String>();
    cases.push(format!("{padding}store_local x\nload_local x\njump_if_false pad0\nreturn_unit"));
    cases.push(format!("{padding}jump_if_false done\nstore_local x\nlabel done\nload_local x"));
    for count in [4095,4096,4097] {cases.push(format!("{}label a\nlabel a", "push_unit\n".repeat(count)));}
    for body in &cases {for selector in ["check","checkCompact"] {
        let text=serde_json::to_string(body).unwrap();
        driver.push_str(&format!("let a=[reference {selector}: {text} initial: \"\" names: \"x\\n\"]; let b=[candidate {selector}: {text} initial: \"\" names: \"x\\n\"]; if String.equals(a,b) {{}} else {{Runtime.fail(\"label diagnostic mismatch\");}} if String.equals(reference.labelNames,candidate.labelNames) {{}} else {{Runtime.fail(\"label state mismatch\");}} "));
    }}
    driver.push_str("println(\"ok\"); }");
    let program=Parser::new(&format!("{reference}\n{indexed}\n{driver}")).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
    let summary=compiler_bytecode_summary(&program);
    let bytecode=format!("oox-bytecode 1\nmodule label-index.oox\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
    let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
    let emitter=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
    let BytecodeValue::String(code)=vm.send_bytecode_message(emitter,"lower:",vec![BytecodeValue::String(bytecode)]).unwrap() else {panic!("expected C")};assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");drop(vm);
    let dir=env::temp_dir().join(format!("oxide-direct-conditions-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();fs::write(dir.join("test.c"),&code).unwrap();
    for sanitized in [false,true] {
        let binary=dir.join("test");let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);
        if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
        let built=cc.arg(dir.join("test.c")).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
        let result=std::process::Command::new(&binary).args(["--resource-profile","compiler"]).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());assert_eq!(result.stdout,b"ok\n");
        eprintln!("native direct conditions sanitized={sanitized} comparisons={}",cases.len()*2);
    }
    fs::remove_dir_all(dir).unwrap();
}


#[test]
fn compiler_flow_direct_conditions_candidate_preserves_graphs_and_diagnostics() {
    let source=include_str!("../../../compiler/ooxc.oox");
    let flow=&source[source.find("class CompilerLocalFlow {").unwrap()..source.find("class OxCompiler:").unwrap()];
    let historical=super::compiler_flow_operation_index_tests::historical_operation_membership(flow);
    let flow=historical.as_str();
    let reference=flow_direct_condition_reference(flow);
    let direct=flow.replace("class CompilerLocalFlow", "class DirectConditionFlow");
    let program=Parser::new(&format!("{reference}\n{direct}\nfn main() {{}}")).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
    let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
    let objects=["CompilerLocalFlow","DirectConditionFlow"].map(|name|vm.construct_bytecode_object(name,vec![]).unwrap());
    let mut inputs=Vec::new();
    for prefix in ["","store_local a\n","load_local a\n","return_unit\n"] {for tail in ["","load_local a\n","store_local b\nload_local b\n","jump done\nload_local missing\nlabel done\n","jump_if_false done\nstore_local a\nlabel done\nload_local a\n","label loop\nstore_local a\njump_if_true loop\nreturn_value\n","jump missing\n","label x\nlabel x\n","send_local a go 0\n"] {
        inputs.push(format!("{prefix}{tail}"));
    }}
    inputs.extend(["\tstore_local\u{2003}a\nload_local a".into(),"jump\nlabel\nreturn_unit".into(),"store_local 雪\nload_local 雪".into()]);
    for operation in ["push_number 1","load_const 0","call f 0","send take: 1","store_field field","send_localx a","return_unitx","雪","\0",""] {
        for prefix in [""," ","\t","\u{2003}"] {inputs.push(format!("{prefix}{operation}\nstore_local a\nload_local a\nreturn_unit\n"));}
    }
    let mut cases=0;
    for body in &inputs {for names in ["","a\n","a\nb\n","a\r\n","雪\n"] {for initial in ["","a\n"] {for selector in ["check:initial:names:","checkCompact:initial:names:"] {
        let mut snapshots=Vec::new();
        for object in &objects {
            vm.instruction_steps=0;vm.execution_started_at=Instant::now();
            let result=vm.send_bytecode_message(object.clone(),selector,vec![BytecodeValue::String(body.clone()),BytecodeValue::String(initial.into()),BytecodeValue::String(names.into())]).unwrap();
            let mut snapshot=vec![format_bytecode_value(&result)];
            for name in ["operations","operands","labels","states","seen","count","updates","labelNames","error"] {snapshot.push(format_bytecode_value(&vm.bytecode_object_field(object.clone(),name).unwrap()));}
            snapshots.push(snapshot);
        }
        assert_eq!(snapshots[0],snapshots[1],"selector={selector} names={names:?} initial={initial:?} body={body:?}");cases+=1;
    }}}}
    eprintln!("direct condition graph comparisons={cases}");
}

#[test]
fn compiler_flow_label_index_candidate_native_profiles_match() {
    let source=include_str!("../../../compiler/ooxc.oox");
    let flow=&source[source.find("class CompilerLocalFlow {").unwrap()..source.find("class OxCompiler:").unwrap()];
    let reference=flow.replace("[self.labels has: operand]", "[self has: operand entries: self.labelNames]")
        .replace("[self.labels has: [self.operands string: [jumpTargets next]]]", "[self has: [self.operands string: [jumpTargets next]] entries: self.labelNames]");
    assert_ne!(flow,reference);
    let indexed=flow.replace("class CompilerLocalFlow", "class IndexedLabelFlow");
    let mut driver=String::from("fn main() { let reference=CompilerLocalFlow; let candidate=IndexedLabelFlow; ");
    let mut cases=vec!["jump a\nlabel a".to_owned(),"label a\nlabel a".into(),"jump missing".into(),"label\nlabel".into(),"jump\nlabel".into(),"load_local x\njump missing".into(),"label 雪\njump_if_false 雪\nreturn_unit".into(),"jump a\r\nlabel a\r\n".into(),"jump\t a\nlabel a".into(),"return_unit\njump missing".into()];
    for count in [4095,4096,4097] {cases.push(format!("{}label a\nlabel a", "push_unit\n".repeat(count)));}
    for body in &cases {for selector in ["check","checkCompact"] {
        let text=serde_json::to_string(body).unwrap();
        driver.push_str(&format!("let a=[reference {selector}: {text} initial: \"\" names: \"x\\n\"]; let b=[candidate {selector}: {text} initial: \"\" names: \"x\\n\"]; if String.equals(a,b) {{}} else {{Runtime.fail(\"label diagnostic mismatch\");}} if String.equals(reference.labelNames,candidate.labelNames) {{}} else {{Runtime.fail(\"label state mismatch\");}} "));
    }}
    driver.push_str("println(\"ok\"); }");
    let program=Parser::new(&format!("{reference}\n{indexed}\n{driver}")).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
    let summary=compiler_bytecode_summary(&program);
    let bytecode=format!("oox-bytecode 1\nmodule label-index.oox\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
    let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
    let emitter=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
    let BytecodeValue::String(code)=vm.send_bytecode_message(emitter,"lower:",vec![BytecodeValue::String(bytecode)]).unwrap() else {panic!("expected C")};assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");drop(vm);
    let dir=env::temp_dir().join(format!("oxide-label-index-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();fs::write(dir.join("test.c"),&code).unwrap();
    for sanitized in [false,true] {
        let binary=dir.join("test");let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);
        if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
        let built=cc.arg(dir.join("test.c")).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
        let result=std::process::Command::new(&binary).args(["--resource-profile","compiler"]).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());assert_eq!(result.stdout,b"ok\n");
        eprintln!("native label index sanitized={sanitized} comparisons={}",cases.len()*2);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiler_flow_label_index_candidate_preserves_diagnostics_and_graph_state() {
    let source=include_str!("../../../compiler/ooxc.oox");
    let end=source.find("class OxCompiler:").unwrap();
    let flow=&source[source.find("class CompilerLocalFlow {").unwrap()..end];
    let reference=flow.replace("[self.labels has: operand]", "[self has: operand entries: self.labelNames]")
        .replace("[self.labels has: [self.operands string: [jumpTargets next]]]", "[self has: [self.operands string: [jumpTargets next]] entries: self.labelNames]");
    assert_ne!(flow,reference);
    let indexed=flow.replace("class CompilerLocalFlow", "class IndexedLabelFlow");
    let program=Parser::new(&format!("{reference}\n{indexed}\nfn main() {{}}")).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
    let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
    let objects=["CompilerLocalFlow","IndexedLabelFlow"].map(|name|vm.construct_bytecode_object(name,vec![]).unwrap());
    let mut bodies=Vec::new();
    for label in ["", "a", "ab", "雪", "\0", "a\rb", "a\nb"] {
        for gap in [" ","\t","\u{2003}"] {for suffix in ["", "\n"] {
            bodies.push(format!("jump{gap}{label}\nlabel{gap}{label}{suffix}"));
            bodies.push(format!("label{gap}{label}\nlabel{gap}{label}{suffix}"));
            bodies.push(format!("jump missing\nlabel{gap}{label}{suffix}"));
            bodies.push(format!("load_local x\njump{gap}{label}\nlabel{gap}{label}{suffix}"));
        }}
    }
    bodies.extend(["label a\njump_if_false a\nreturn_unit".into(),"jump b\nlabel a\nlabel b\nload_local x".into(),"return_unit\njump missing".into()]);
    for count in [4095,4096,4097] {bodies.push(format!("{}label x\nlabel x\n", "push_unit\n".repeat(count)));}
    let mut cases=0;
    for _ in 0..2 {for body in &bodies {for selector in ["check:initial:names:","checkCompact:initial:names:"] {
        let mut snapshots=Vec::new();
        for object in &objects {
            vm.instruction_steps=0;vm.execution_started_at=Instant::now();
            let result=vm.send_bytecode_message(object.clone(),selector,vec![BytecodeValue::String(body.clone()),BytecodeValue::String(String::new()),BytecodeValue::String("x\n".into())]).unwrap();
            let mut snapshot=vec![format_bytecode_value(&result)];
            for name in ["operations","operands","labels","states","seen","count","updates","labelNames","error"] {snapshot.push(format_bytecode_value(&vm.bytecode_object_field(object.clone(),name).unwrap()));}
            snapshots.push(snapshot);
        }
        assert_eq!(snapshots[0],snapshots[1],"selector={selector} body={body:?}");cases+=1;
    }}}
    eprintln!("label index diagnostic and graph comparisons={cases}");
}

#[test]
fn compiler_small_frame_bitset_selection_matches_string_solver() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let reference = source.replace("Number.subtract(8, self.count)", "Number.subtract(32, self.count)")
        .replace("String.isEmpty([names tokenAt: 0])", "String.isEmpty([names tokenAt: 3])");
    assert_ne!(source, reference);
    let mut inputs = Vec::new();
    for names in ["", "a\n", "a\nb\n", "a\nb\nc\n", "a\nb\nc\nd\n", "a\na\n", "雪\n", "a\r\n"] {
        for padding in [0, 4, 7, 8, 15, 31, 32] {
            for tail in ["load_local a\n", "store_local a\nload_local a\n", "jump done\nload_local a\nlabel done\n", "jump_if_false done\nstore_local a\nlabel done\nload_local a\n", "label loop\nstore_local a\njump_if_false loop\nload_local a\n", "jump missing\n", "label x\nlabel x\n"] {
                let labels = (0..padding).map(|i| format!("label pad{i}\n")).collect::<String>();
                inputs.push((format!("{labels}{tail}"), names.to_owned()));
            }
        }
    }
    let mut results = Vec::new();
    let mut bitset_selections = Vec::new();
    for text in [reference.as_str(), source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut values = Vec::new();
        let mut selected = 0;
        for (body, names) in &inputs {
            for initial in ["", "a\n"] {
                vm.instruction_steps = 0;
                vm.execution_started_at = Instant::now();
                values.push(vm.send_bytecode_message(flow.clone(), "checkCompact:initial:names:", vec![BytecodeValue::String(body.clone()), BytecodeValue::String(initial.into()), BytecodeValue::String(names.clone())]).unwrap());
                let BytecodeValue::Json(states) = vm.bytecode_object_field(flow.clone(), "states").unwrap() else { panic!("expected states"); };
                if states.borrow().as_object().unwrap().values().any(|value| value.is_number()) { selected += 1; }
            }
        }
        results.push(values);
        bitset_selections.push(selected);
    }
    for (index, (reference, candidate)) in results[0].iter().zip(&results[1]).enumerate() {
        assert_eq!(reference, candidate, "case {}: {:?}", index, inputs[index / 2]);
    }
    assert!(bitset_selections[1] > bitset_selections[0], "new solver selection must actually execute: {bitset_selections:?}");
    eprintln!("small frame bitset diagnostic comparisons={} selections={bitset_selections:?}", results[0].len());
}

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
            (7, "a\nb\nc\nd\n".to_owned(), false),
            (8, "a\nb\nc\nd\n".to_owned(), true),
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
