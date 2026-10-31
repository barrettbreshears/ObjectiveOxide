use super::*;

#[test]
fn compiler_argument_tail_elision_preserves_final_type_checks_and_priority() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let changes: Vec<(String, String)> = serde_json::from_str(include_str!("compiler_argument_tail_reference.json")).unwrap();
    let mut previous = source.to_owned();
    for (old, new) in changes { assert_eq!(previous.matches(&new).count(), 1); previous = previous.replacen(&new, &old, 1); }
    let mut engines = [&previous, source].map(|text| {
        compiler_typecheck_for_host(text).unwrap();
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap()
    });
    let mut inputs = vec!["".to_owned(), "rparen".into(), "number 1\nrparen".into(), "string text\nrparen".into(), "true\nrparen".into(),
        "number 1\ncomma\nstring two\nrparen".into(), "string wrong\ncomma\nnumber 2\nrparen".into(),
        "ident String\ndot\nident concat\nlparen\nstring a\ncomma\nstring b\nrparen\ncomma\nnumber 3\nrparen".into(),
        "lbracket\nident missing\nident read\nrbracket\ncomma\nstring last\nrparen".into(),
        "ident unknown\ncomma\nnumber 1\nrparen".into(), "number 1\ncomma\nnumber 2\ncomma\nstring bad\nrparen".into(),
        "number 1\nlparen\nlbracket\ncomma\nrbracket\nrparen".into()];
    inputs.extend(inputs.clone().iter().map(|s| s.replace('\n', "\r\n")));
    let mut cases = 0;
    for input in &inputs {
        for expected in ["", "Number", "String", "Bool", "Any", "Unknown", "Number\nString", "String\nNumber\nBool", "String\r\nNumber\r\n", "Any\nAny\n"] {
            for method in ["bytecodeValidateFunctionArguments:expected:callee:source:", "bytecodeValidateStaticArguments:expected:callee:source:"] {
                for prior in ["", "prior diagnostic"] {
                    let mut results = Vec::new();
                    for vm in &mut engines {
                        vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
                        let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
                        vm.set_bytecode_object_field(compiler.clone(), "unknownType", BytecodeValue::String(prior.into())).unwrap();
                        vm.send_bytecode_message(compiler.clone(), method, vec![BytecodeValue::String(input.clone()), BytecodeValue::String(expected.into()), BytecodeValue::String("fixture".into()), BytecodeValue::String("".into())]).unwrap();
                        results.push(vm.bytecode_object_field(compiler, "unknownType").unwrap());
                    }
                    assert_eq!(results[0], results[1], "{method} expected={expected:?} input={input:?} prior={prior:?}");
                    if input == "string text\nrparen" && expected == "Number" && prior.is_empty() { assert_eq!(results[1], BytecodeValue::String("function fixture argument expects Number but got String".into())); }
                    if !prior.is_empty() { assert_eq!(results[1], BytecodeValue::String(prior.into())); }
                    cases += 1;
                }
            }
        }
    }
    let nested = format!("{}number 1{}\nrparen", "ident Number\ndot\nident add\nlparen\n".repeat(128), "\nrparen".repeat(128));
    let mut costs = Vec::new();
    for vm in &mut engines {
        vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
        let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        vm.send_bytecode_message(compiler.clone(), "bytecodeValidateStaticArguments:expected:callee:source:", vec![BytecodeValue::String(nested.clone()), BytecodeValue::String("Number".into()), BytecodeValue::String("fixture".into()), BytecodeValue::String("".into())]).unwrap();
        assert_eq!(vm.bytecode_object_field(compiler, "unknownType").unwrap(), BytecodeValue::String("".into()));
        costs.push(vm.instruction_steps);
    }
    assert!(costs[1] < costs[0], "{costs:?}");
    eprintln!("argument tail paired cases={cases} nested_steps={costs:?}");
}
