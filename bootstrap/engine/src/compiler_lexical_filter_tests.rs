use super::*;

#[test]
fn compiler_local_prefix_filter_preserves_complete_diagnostics() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let start = source.find("    msg checkLexicalInstructions code:").unwrap();
    let end = start + source[start..].find("    msg bytecodeNextStatement").unwrap();
    let mut reference = source.to_owned();
    reference.replace_range(start..end, include_str!("compiler_local_prefix_reference.txt"));
    let mut engines = [&reference, source].map(|text| {
        compiler_typecheck_for_host(text).unwrap();
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        (vm, compiler)
    });
    let rows = ["", "load_local a", "send_local a read 0", "store_local a", "store_local b", "load_local missing", "store_local missing", "load_local", "store_local", "load_localSuffix a", "send_locally a", "store_localé a", "\tload_local a", " load_local a", "load_local\t雪", "load_local\u{2003}雪", "load_local\0a", "load_local\ra", "jump_if_false done", "jump_if_", " jump_if_false done", "push_string \"load_local missing\"", "load_const 1", "pop"];
    let mut cases = 0;
    for first in rows { for second in rows {
        let code = format!("{first}\n{second}\nload_local a\n");
        for visible in ["", "a\n雪\n", "a\r\n雪\r\n", "\n", "a\0tail\nb\n"] {
            for condition in [false, true] {
                let mut outputs = Vec::new();
                for (vm, compiler) in &mut engines {
                    vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
                    outputs.push(vm.send_bytecode_message(compiler.clone(), "checkLexicalInstructions:locals:declared:condition:", vec![BytecodeValue::String(code.clone()), BytecodeValue::String(visible.into()), BytecodeValue::String("b".into()), BytecodeValue::Bool(condition)]).unwrap());
                }
                assert_eq!(outputs[0], outputs[1], "code={code:?} visible={visible:?} condition={condition}"); cases += 1;
            }
        }
    }}
    let code = format!("{}load_local a", "load_const 1\npop\n".repeat(4096));
    let mut costs = Vec::new();
    for (vm, compiler) in &mut engines {
        vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
        let output = vm.send_bytecode_message(compiler.clone(), "checkLexicalInstructions:locals:declared:condition:", vec![BytecodeValue::String(code.clone()), BytecodeValue::String("a\n".into()), BytecodeValue::String("".into()), BytecodeValue::Bool(false)]).unwrap();
        assert_eq!(output, BytecodeValue::String("".into())); costs.push(vm.instruction_steps);
    }
    assert!(costs[1] < costs[0], "{costs:?}");
    eprintln!("local prefix paired cases={cases} long_steps={costs:?}");
}

#[test]
fn compiler_lexical_filter_matches_original_diagnostics() {
    let source=include_str!("../../../compiler/ooxc.oox");
    compiler_typecheck_for_host(source).unwrap();
    let start=source.find("    msg checkLexicalInstructions code:").unwrap();
    let end=source[start..].find("    msg bytecodeNextStatement").unwrap()+start;
    let mut reference=source.to_owned();
    reference.replace_range(start..end,include_str!("compiler_lexical_filter_reference.txt"));
    let mut vms=[reference.as_str(),source].map(|text|BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()),HashMap::new()).unwrap());
    let rows=["", "load_local a", "send_local a read 0", "store_local a", "store_local b", "load_local missing", "store_local missing", "load_local", "store_local", "load_local  a", "\tload_local missing", "load_localSuffix missing", "push_string \"load_local missing\"", "push_number 1", "jump_if_false done", "jump_if_", "jump_if_suffix whatever", " jump_if_false done", "load_local\t雪", "load_local\0a", "load_local\ra"];
    let mut fixtures=0;let mut costs=[0usize;2];
    for first in rows {for second in rows {for condition in [false,true] {
        let code=format!("{first}\n{second}\nload_local a\n");
        let mut outputs=Vec::new();
        for (side,vm) in vms.iter_mut().enumerate() {
            let object=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            vm.instruction_steps=0;vm.execution_started_at=Instant::now();
            outputs.push(vm.send_bytecode_message(object,"checkLexicalInstructions:locals:declared:condition:",vec![BytecodeValue::String(code.clone()),BytecodeValue::String("a\n雪\n".into()),BytecodeValue::String("b".into()),BytecodeValue::Bool(condition)]).unwrap());
            costs[side]+=vm.instruction_steps;
        }
        assert_eq!(outputs[0],outputs[1],"first={first:?} second={second:?} condition={condition}");fixtures+=1;
    }}}
    let code=format!("{}load_local a\n", "push_number 1\npop\n".repeat(4096));
    let mut long_costs=Vec::new();
    for vm in &mut vms {
        let object=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        vm.instruction_steps=0;vm.execution_started_at=Instant::now();
        let output=vm.send_bytecode_message(object,"checkLexicalInstructions:locals:declared:condition:",vec![BytecodeValue::String(code.clone()),BytecodeValue::String("a\n".into()),BytecodeValue::String("".into()),BytecodeValue::Bool(false)]).unwrap();
        assert_eq!(output,BytecodeValue::String("".into()));long_costs.push(vm.instruction_steps);
    }
    assert!(long_costs[1]<long_costs[0],"{long_costs:?}");
    eprintln!("lexical filtering fixtures={fixtures} reference={} candidate={} long={long_costs:?}",costs[0],costs[1]);
}
