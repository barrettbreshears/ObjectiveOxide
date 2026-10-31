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
