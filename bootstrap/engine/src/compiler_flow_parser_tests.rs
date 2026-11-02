use super::*;
#[test]
fn compiler_flow_presence_set_preserves_graph_results() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let candidate = source.replace("            [self.seen setBool: key value: false];\n", "").replace("[self.seen bool:", "[self.seen has:");
    let mut inputs = vec![String::new(), "return_unit\nload_local b\n".into(), "jump missing\n".into(), "label a\nlabel a\n".into(), "label loop\njump loop\n".into(), "send x\n".repeat(4096), "send x\n".repeat(4097)];
    for head in ["", "store_local a\n", "jump end\n", "jump_if_false end\n"] {
        for tail in ["load_local a\n", "load_local b\n", "store_local b\nload_local b\n", "return_value\nload_local b\n"] { inputs.push(format!("{head}{tail}label end\nload_local a\n")); }
    }
    let mut snapshots = Vec::new();
    for text in [source, candidate.as_str()] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut values = Vec::new();
        for body in &inputs { for project in [false, true] { for bits in [false, true] {
            vm.set_bytecode_object_field(flow.clone(), "preferBits", BytecodeValue::Bool(bits)).unwrap();
            vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
            values.push(vm.send_bytecode_message(flow.clone(), "checkBody:initial:names:project:", vec![BytecodeValue::String(body.clone()),BytecodeValue::String("a\n".into()),BytecodeValue::String("a\nb\n".into()),BytecodeValue::Bool(project)]).unwrap());
            for field in ["operations", "operands", "labels", "states", "seen"] {
                let BytecodeValue::Json(object) = vm.bytecode_object_field(flow.clone(),field).unwrap() else { panic!("expected JSON"); };
                let mut snapshot = object.borrow().clone();
                if field == "seen" { snapshot.as_object_mut().unwrap().retain(|_, value| value == &JsonValue::Bool(true)); }
                values.push(BytecodeValue::Json(Rc::new(RefCell::new(snapshot))));
            }
            for field in ["count", "updates", "labelNames", "error"] { values.push(vm.bytecode_object_field(flow.clone(),field).unwrap()); }
        }}}
        snapshots.push(values);
    }
    assert_eq!(snapshots[0], snapshots[1]);
}

#[test]
fn compiler_flow_projected_operands_preserve_graph_and_refusal_order() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let operand = r#"            let operand = "";
            if String.contains("ljs", String.firstChar(operation)) {
                if String.equals(operation, "load_const") {} else {
                    operand = [self word: words];
                }
            }
"#;
    assert_eq!(source.matches(operand).count(), 1);
    let stripped = source.replace(operand, "");
    let guard = "            if Number.isPositive(Number.subtract(originalCount, 4095)) {";
    let reference = stripped.replace(guard, &format!("{operand}{guard}"));
    let candidate = stripped.replace("            if retain {\n            let key = Number.toString(self.count);", &format!("            if retain {{\n{operand}            let key = Number.toString(self.count);"));
    assert_ne!(reference, candidate);
    let pressure = "send receiver ignored\n".repeat(4096);
    let mut inputs = vec![String::new(), pressure.clone(), "send receiver ignored\n".repeat(4097)];
    for operation in ["load_local", "send_local", "store_local", "label", "jump", "jump_if_false", "return_value", "return_unit", "send", "load_field", "store_field", "load_const", "load_local雪", "jump\0", "", "雪"] {
        for whitespace in [" ", "\t", "\r", "\u{2003}"] {
            inputs.push(format!("store_local a\n{whitespace}{operation}{whitespace}b\nlabel b\nload_local a\n"));
        }
    }
    inputs.extend(["jump missing\nlabel a\nlabel a\n".into(), "return_unit\nload_local b\n".into(), "label a\njump a\n".into(), "store_local\nload_local\n".into()]);
    let mut snapshots = Vec::new();
    let mut costs = Vec::new();
    for text in [&reference, &candidate] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut values = Vec::new();
        let mut cost = 0;
        for body in &inputs {
            for project in [false, true] {
                vm.instruction_steps = 0;
                vm.execution_started_at = Instant::now();
                values.push(vm.send_bytecode_message(flow.clone(), "checkBody:initial:names:project:", vec![BytecodeValue::String(body.clone()), BytecodeValue::String("a\n".into()), BytecodeValue::String("a\nb\n".into()), BytecodeValue::Bool(project)]).unwrap());
                if body == &pressure && project { cost = vm.instruction_steps; }
                for field in ["operations", "operands", "labels", "states", "seen"] {
                    let BytecodeValue::Json(object) = vm.bytecode_object_field(flow.clone(), field).unwrap() else { panic!("expected graph JSON"); };
                    values.push(BytecodeValue::Json(Rc::new(RefCell::new(object.borrow().clone()))));
                }
                for field in ["count", "updates", "labelNames", "error"] { values.push(vm.bytecode_object_field(flow.clone(), field).unwrap()); }
            }
        }
        snapshots.push(values);
        costs.push(cost);
    }
    assert_eq!(snapshots[0], snapshots[1]);
    assert!(costs[1] < costs[0], "{costs:?}");
    eprintln!("projected operand comparisons={} reference={} candidate={}", inputs.len() * 2, costs[0], costs[1]);
}

pub(super) fn without_collected_jump_targets(source: &str) -> String {
        let collected = r#"        while [self not: [jumpTargets isEmpty]] {
            if [self.labels has: [self.operands string: [jumpTargets next]]] {} else {
                return "unknown linked local flow label";
            }
        }
"#;
        let original = r#"        let index = 0;
        while Number.isPositive(Number.subtract(self.count, index)) {
            let key = Number.toString(index);
            let operation = [self.operations string: key];
            let jump = String.equals(operation, "jump");
            if String.startsWith(operation, "jump_if_") {
                jump = true;
            }
            if jump {
                if [self not: [self has: [self.operands string: key] entries: self.labelNames]] {
                    return "unknown linked local flow label";
                }
            }
            index = Number.add(index, 1);
        }
"#;
        assert_eq!(source.matches(collected).count(), 1);
        let baseline = source.replace("        let jumpTargets = TokenBuffer.new();\n", "")
            .replace("            let jump = String.equals(operation, \"jump\");\n            if String.startsWith(operation, \"jump_if_\") { jump = true; }\n            if jump { [jumpTargets append: key]; }\n", "")
            .replace(collected, original);
        assert!(!baseline.contains("jumpTargets"));
        baseline
}

#[test]
fn compiler_flow_projection_and_operation_scan_preserve_graph_and_limits() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let historical = super::compiler_flow_operation_index_tests::historical_operation_membership(include_str!("../../../compiler/ooxc.oox"));
        let source = historical.as_str();
        let inline = r#"                retain = String.contains("\nload_local\nsend_local\nstore_local\nlabel\njump\nreturn_value\nreturn_unit\n", String.concat("\n", String.concat(operation, "\n")));"#;
        let legacy = r#"                retain = [self has: operation entries: "load_local\nsend_local\nstore_local\nlabel\njump\nreturn_value\nreturn_unit\n"];"#;
        let parser = r##"            let operation = [words takeAsciiWhile: "!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~"];
            if String.isEmpty(operation) {
                operation = [self word: words];
            } else {
                if [words isEmpty] {} else {
                    if String.isWhitespace([words peek]) {} else {
                        [words resetTo: [input previous]];
                        operation = [self word: words];
                    }
                }
            }
"##;
        assert_eq!(source.matches(parser).count(), 1);
        assert_eq!(source.matches(inline).count(), 1);
        let reference = source.replace(parser, "            let operation = [self word: words];\n").replace(inline, legacy)
            .replace("            if Number.isPositive(Number.subtract(originalCount, 4095)) {", "            let key = Number.toString(self.count);\n            if Number.isPositive(Number.subtract(originalCount, 4095)) {")
            .replace("            if retain {\n            let key = Number.toString(self.count);", "            if retain {");
        let pressure = "push_number 0\n".repeat(4096);
        let mut inputs = vec![String::new(), pressure.clone(), "push_number 0\n".repeat(4097)];
        for op in ["load_local", "send_local", "store_local", "label", "jump", "return_value", "return_unit", "jump_if_false", "jump_if_true", "jump_if_weird", "load", "local", "load_localx", "xload_local", "return", "return_unitx", "push_number", "load_const", "", "\0"] {
            for whitespace in [" ", "\t", "\r", "\u{2003}"] {
                inputs.push(format!("store_local a\n{whitespace}{op}{whitespace}a\nlabel a\nload_local a\n"));
            }
        }
        inputs.extend(["jump missing\nlabel a\nlabel a\n".into(), "return_unit\njump missing\n".into(), "jump\nlabel\nreturn_unit\n".into(), "jump x\0y\nlabel x\0y\n".into()]);
        for operation in ["load_local", "load_local雪", "雪load_local", "load_local\0", "LOAD_LOCAL", "load-local", "", "é", "\0"] {
            for separator in ["", " ", "\t", "\r", "\u{2003}"] {
                inputs.push(format!("{operation}{separator}a\nstore_local b\nload_local b\n"));
            }
        }
        let mut snapshots = Vec::new();
        let mut costs = Vec::new();
        for text in [&reference, source] {
            let program = Parser::new(text).unwrap().parse_program().unwrap();
            typecheck_program(&program).unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
            let mut values = Vec::new();
            let mut cost = 0;
            for body in &inputs {
                for project in [false, true] {
                    vm.instruction_steps = 0;
                    vm.execution_started_at = Instant::now();
                    values.push(vm.send_bytecode_message(flow.clone(), "checkBody:initial:names:project:", vec![BytecodeValue::String(body.clone()), BytecodeValue::String("a\n".into()), BytecodeValue::String("a\nb\n".into()), BytecodeValue::Bool(project)]).unwrap());
                    if body == &pressure && project { cost = vm.instruction_steps; }
                    for field in ["operations", "operands", "labels", "states", "seen"] {
                        let BytecodeValue::Json(object) = vm.bytecode_object_field(flow.clone(), field).unwrap() else { panic!("expected graph JSON"); };
                        values.push(BytecodeValue::Json(Rc::new(RefCell::new(object.borrow().clone()))));
                    }
                    for field in ["count", "updates", "labelNames", "error"] { values.push(vm.bytecode_object_field(flow.clone(), field).unwrap()); }
                }
            }
            snapshots.push(values);
            costs.push(cost);
        }
        assert_eq!(snapshots[0], snapshots[1]);
        assert!(costs[1] < costs[0], "{costs:?}");
        eprintln!("projection membership cases={} reference={} candidate={}", inputs.len() * 2, costs[0], costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_collected_jump_targets_preserve_graph_state_and_diagnostics() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let source = include_str!("../../../compiler/ooxc.oox");
        let baseline = without_collected_jump_targets(source);
        let straightline = "push_number 0\n".repeat(4096);
        let mut inputs = vec![String::new(), straightline.clone(), "jump target\n".repeat(4097)];
        // The index list must not impose TokenBuffer's byte limit on operand text.
        inputs.push(format!("jump {}\n", "x".repeat(2049)).repeat(4096));
        for padding in [0, 1, 32, 128] {
            for body in [
                "label done\nreturn_unit\n", "jump done\nload_local missing\nlabel done\nreturn_unit\n",
                "jump_if_false done\nstore_local a\nlabel done\nload_local a\n",
                "store_local a\nlabel loop\nload_local a\njump_if_true loop\nreturn_unit\n",
                "return_unit\njump missing\n", "jump missing\nlabel x\nlabel x\n",
                "jump\nlabel\nreturn_unit\n", "jump_if_weird target\nlabel target\n",
                "\tjump\u{2003}target\nlabel target\nreturn_unit\n", "jump x\0y\nlabel x\0y\n",
                "label x\nlabel xx\njump xxx\n", "jump_if_false \nlabel target\n",
            ] {
                inputs.push(format!("{}{body}", "push_number 0\n".repeat(padding)));
            }
        }
        let mut snapshots = Vec::new();
        let mut costs = Vec::new();
        for text in [&baseline, source] {
            let program = Parser::new(text).unwrap().parse_program().unwrap();
            typecheck_program(&program).unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
            let mut values = Vec::new();
            let mut steps = 0;
            for body in &inputs {
                for selector in ["check:initial:names:", "checkCompact:initial:names:"] {
                    for names in ["", "a\nb\nc\nd\n", "a\r\nb\r\n"] {
                        vm.instruction_steps = 0;
                        vm.execution_started_at = Instant::now();
                        values.push(vm.send_bytecode_message(flow.clone(), selector, vec![BytecodeValue::String(body.clone()), BytecodeValue::String("a\n".into()), BytecodeValue::String(names.into())]).unwrap());
                        if body == &straightline { steps += vm.instruction_steps; }
                        for field in ["operations", "operands", "labels", "states", "seen"] {
                            let BytecodeValue::Json(object) = vm.bytecode_object_field(flow.clone(), field).unwrap() else { panic!("expected graph JSON"); };
                            values.push(BytecodeValue::Json(Rc::new(RefCell::new(object.borrow().clone()))));
                        }
                        for field in ["count", "updates", "labelNames", "error"] {
                            values.push(vm.bytecode_object_field(flow.clone(), field).unwrap());
                        }
                    }
                }
            }
            snapshots.push(values);
            costs.push(steps);
        }
        assert_eq!(snapshots[0], snapshots[1]);
        assert!(costs[1] < costs[0], "{costs:?}");
        eprintln!("collected jump cases={} straightline reference={} collected={}", inputs.len() * 6, costs[0], costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_flow_parser_projection_preserves_exact_resource_boundaries() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(source).unwrap().parse_program().unwrap()), HashMap::new()).unwrap();
    let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
    for (instructions, locals, projected) in [(4096,3,true),(4096,4,false),(3276,4,true),(3277,4,false),(0,4,true)] {
        let body = "push_number 0\n".repeat(instructions);
        let names = (0..locals).map(|i|format!("n{i}\n")).collect::<String>();
        for compact in [false,true] {
            vm.instruction_steps=0;
            vm.execution_started_at=Instant::now();
            let selector=if compact {"checkCompact:initial:names:"} else {"check:initial:names:"};
            let result=vm.send_bytecode_message(flow.clone(),selector,vec![BytecodeValue::String(body.clone()),BytecodeValue::String("".into()),BytecodeValue::String(names.clone())]).unwrap();
            assert_eq!(result,BytecodeValue::String("".into()));
            assert_eq!(vm.bytecode_object_field(flow.clone(),"count").unwrap(),BytecodeValue::Number(if compact && projected {0}else{instructions as i64}));
        }
    }
    for selector in ["check:initial:names:","checkCompact:initial:names:"] {
        let result=vm.send_bytecode_message(flow.clone(),selector,vec![BytecodeValue::String("push_number 0\n".repeat(4097)),BytecodeValue::String("".into()),BytecodeValue::String("".into())]).unwrap();
        assert_eq!(result,BytecodeValue::String("linked local flow instruction budget exceeded".into()));
    }
}

fn projection_reference() -> String {
    let mut source = include_str!("../../../compiler/ooxc.oox").to_owned();
    let start = source.find("class CompilerLocalFlow {").unwrap();
    let end = source.find("class OxCompiler:").unwrap();
    source.replace_range(start..end, include_str!("compiler_flow_parser_reference.txt"));
    source.replace("[flow checkCompact:", "[flow check:")
}

#[test]
fn compiler_flow_parser_projection_matches_full_instruction_graph() {
    let current = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
    let reference = Parser::new(&projection_reference()).unwrap().parse_program().unwrap();
    let mut actual = BytecodeVm::parse(&compiler_bytecode_summary(&current), HashMap::new()).unwrap();
    let mut expected = BytecodeVm::parse(&compiler_bytecode_summary(&reference), HashMap::new()).unwrap();
    let a = actual.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
    let e = expected.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
    let mut fixtures = Vec::new();
    for padding in ["", "push_number 0\npop\n", "push_string \"label jump load_local\"\npop\n"] {
        for initial in ["", "param x\n", "param y\n"] {
            for first in ["", "store_local x\n", "store_local y\n", "load_local x\n", "send_local x ping 0\n", "return_unit\n"] {
                for tail in ["store_local x\nload_local x\n", "jump done\nstore_local x\nlabel done\nload_local x\n", "label loop\nload_local x\nstore_local x\njump_if_false loop\n", "jump_if_false right\nstore_local x\njump done\nlabel right\nstore_local y\nlabel done\nload_local x\n", "return_value\nload_local missing\n", "jump nowhere\n", "label same\nlabel same\n"] {
                    fixtures.push(format!("fn main\n{initial}{padding}{first}{padding}{tail}{padding}end\n"));
                }
            }
        }
    }
    for rows in [4095, 4096, 4097] {
        fixtures.push(format!("fn main\n{}end\n", "push_number 0\n".repeat(rows)));
    }
    let many_names = (0..20).map(|index| format!("store_local n{index}\n")).collect::<String>();
    fixtures.push(format!("fn main\n{many_names}label loop\n{}load_local n0\njump_if_false loop\nend\n", "push_number 0\n".repeat(1024)));
    fixtures.extend([
        "msg Box read\nload_local self\nreturn_unit\nend_msg\n".into(),
        "init\nparam x\nload_local x\nend_init\n".into(),
        "fn main\nstore_local x\n\tload_local x\nreturn_unit\nend\n".into(),
        "fn main\n\tload_local x\nstore_local x\nend\n".into(),
        "fn main\n store_local x\nload_local x\nend\n".into(),
        "fn main\n\u{2003}jump nowhere\nend\n".into(),
        "fn main\n\rlabel repeat\nlabel repeat\nend\n".into(),
        "fn main\nload_local missing\n".into(),
        "fn main\nstore_local\nload_local\nend\n".into(),
    ]);
    let mut actual_steps = 0usize;
    let mut expected_steps = 0usize;
    for (index, body) in fixtures.iter().enumerate() {
        actual.instruction_steps = 0;
        expected.instruction_steps = 0;
        let found = actual.send_bytecode_message(a.clone(), "checkLinkedLocalNames:", vec![BytecodeValue::String(body.clone())]).unwrap();
        actual_steps += actual.instruction_steps;
        let wanted = expected.send_bytecode_message(e.clone(), "checkLinkedLocalNames:", vec![BytecodeValue::String(body.clone())]).unwrap();
        expected_steps += expected.instruction_steps;
        assert_eq!(found, wanted, "fixture {index}: {body}");
    }
    eprintln!("flow projection fixtures={} candidate_steps={actual_steps} reference_steps={expected_steps}", fixtures.len());
    assert!(actual_steps < expected_steps);
}
