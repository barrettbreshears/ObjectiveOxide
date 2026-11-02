use super::*;

#[test]
fn compiler_linked_call_scan_preserves_predecessors_and_diagnostic_priority() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let integrated_source=include_str!("../../../compiler/ooxc.oox");
        // Keep the earlier standalone-scan cost/cursor regression and compare
        // its frozen behavior with the current fused production path below.
        let patches: Vec<(String,String)> = serde_json::from_str(include_str!("compiler_primed_fused_candidate.json")).unwrap();
        let mut standalone_source=integrated_source.to_owned();
        for (before,after) in patches.into_iter().skip(2).rev() {
            assert_eq!(standalone_source.matches(&after).count(),1);
            standalone_source=standalone_source.replace(&after,&before);
        }
        let source=standalone_source.as_str();
        let start=source.find("        let calls = TokenCursor.new(tokens);").unwrap();
        let end=start+source[start..].find("        let unsupported =").unwrap();
        let current=&source[start..end];
        assert!(current.contains("[calls advanceUntil: \"\" prefix: \"ident \"]"));
        let former=include_str!("compiler_linked_call_scan_reference.txt");
        let reference=format!("{}{}{}",&source[..start],former,&source[end..]);
        fn helper(name:&str,body:&str)->String {
            let body=body.replace("checking = true;","let checking = true;")
                .replace("[self identifierName:","[compiler identifierName:")
                .replace("[self hasDeclaredName:","[compiler hasDeclaredName:")
                .replace("self.bytecodeFunctionNames","compiler.bytecodeFunctionNames")
                .replace("self.bytecodeClassNames","compiler.bytecodeClassNames")
                .replace("return String.concat(\"unknown linked function \", name);","self.position = [calls position]; self.prior = [calls previous]; return String.concat(\"unknown linked function \", name);");
            format!("class {name} {{ var position: Number; var prior: String; msg check tokens: &String compiler compiler: &OxCompiler -> String {{ {body} self.position = [calls position]; self.prior = [calls previous]; return \"\"; }} }}")
        }
        let program=Parser::new(&format!("{source}\n{}\n{}",helper("FormerLinkedScan",former),helper("CurrentLinkedScan",current))).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let compilers=(0..2).map(|_|vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap()).collect::<Vec<_>>();
        let scanners=["FormerLinkedScan","CurrentLinkedScan"].map(|name|vm.construct_bytecode_object(name,vec![]).unwrap());
        for c in &compilers {
            vm.set_bytecode_object_field(c.clone(),"bytecodeFunctionNames",BytecodeValue::String("known\nmain\n".into())).unwrap();
            vm.set_bytecode_object_field(c.clone(),"bytecodeClassNames",BytecodeValue::String("Box\n".into())).unwrap();
        }
        let mut raw=vec!["".into(),"\n".into(),"\r\n".into(),"dot".into(),"fn".into(),"ident ".into(),"number 1\nlparen".into()];
        for prefix in ["","fn\n","dot\n","fn\n\n","dot\n\n","ident prior\n","\n","\0\n","fn\r\n","dot\r\n","ident 雪\n","msg\n","init\n"] {
            for name in ["known","missing","Box","println",""] {for tail in ["","lparen","lparen\nrparen","dot\nident member\nlparen","lparen\nrparen\n\0\n"] {for ending in ["\n","\r\n"] {
                raw.push(format!("{prefix}ident {name}\n{tail}").replace('\n',ending));
            } } }
        }
        raw.push(format!("{}ident known\nlparen\nrparen", "number 0\n".repeat(4096)));
        let mut costs=[0,0];
        for _ in 0..2 {for (index,tokens) in raw.iter().enumerate() {
            let mut snapshots=Vec::new();
            for side in 0..2 {
                vm.instruction_steps=0;vm.execution_started_at=Instant::now();
                let result=vm.send_bytecode_message(scanners[side].clone(),"check:compiler:",vec![BytecodeValue::String(tokens.clone()),compilers[side].clone()]).unwrap();
                if index+1==raw.len() {costs[side]+=vm.instruction_steps;}
                snapshots.push(vec![result,vm.bytecode_object_field(scanners[side].clone(),"position").unwrap(),vm.bytecode_object_field(scanners[side].clone(),"prior").unwrap()]);
            }
            assert_eq!(snapshots[0],snapshots[1],"tokens={tokens:?}");
        } }
        let mut vms=[reference.as_str(),integrated_source].map(|text|BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()),HashMap::new()).unwrap());
        for v in &mut vms {v.max_call_depth=256;}
        let mut inputs=Vec::new();
        for call in ["known();","missing();","Box();","println(\"ok\");","String.concat(\"a\",\"b\");","missing(); other();"] {
            for prefix in ["","Number.add(true,1);","if true {}","let local=1;"] {
                inputs.push(format!("class Box {{}} fn known() {{}} fn main() {{{prefix}{call}}}"));
            }
        }
        inputs.extend(["fn main() {missing(); return true;}".into(),"fn main( {missing();}".into(),"class Box {msg go {println(\"x\");}} fn main() {let value=Box; [value go];}".into()]);
        for input in &inputs {
            let mut snapshots=Vec::new();
            for v in &mut vms {
                let c=v.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();v.instruction_steps=0;v.execution_started_at=Instant::now();
                let tokens=v.send_bytecode_message(c.clone(),"lex:",vec![BytecodeValue::String(input.clone())]).unwrap();
                let result=v.send_bytecode_message(c.clone(),"checkLinkedTokens:",vec![tokens]).unwrap();
                let mut fields=vec![result];for name in ["unknownType","bytecodeFunctionNames","bytecodeClassNames","validationLocalScope","validationConditionError"] {fields.push(v.bytecode_object_field(c.clone(),name).unwrap());}snapshots.push(fields);
            }
            assert_eq!(snapshots[0],snapshots[1],"source={input}");
        }
        assert!(costs[1]*4<costs[0],"linked discovery costs: {costs:?}");
        eprintln!("linked discovery raw={} integrated={} reference={} candidate={}",raw.len()*2,inputs.len(),costs[0],costs[1]);
    }).unwrap().join().unwrap();
}

pub(super) fn legacy_call_validation_source(source: &str) -> String {
    let fixture = include_str!("compiler_call_validation_reference.txt");
    let split = fixture
        .find("    msg bytecodeValidateFunctionCalls ")
        .unwrap();
    let mut result = source.to_owned();
    for (name, method) in [
        ("bytecodeValidateStaticCalls", &fixture[..split]),
        ("bytecodeValidateFunctionCalls", &fixture[split..]),
    ] {
        let start = result.find(&format!("    msg {name} ")).unwrap();
        let end = start + result[start..].find("\n    msg ").unwrap() + 1;
        result.replace_range(start..end, method);
    }
    result
}

#[test]
fn compiler_combined_call_pass_preserves_diagnostics_and_priority() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        let reference=legacy_call_validation_source(source);
        let mut vms=[reference.as_str(),source].map(|text|BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()),HashMap::new()).unwrap());
        for vm in &mut vms {vm.max_call_depth=256;}
        let mut inputs=Vec::new();
        for value in ["1","true","\"text\""] {
            for static_call in ["Number.add(x,1);","String.concat(x,\"a\");","Json.numberEncoding(x);","Tool.named(x);","Number.add(1);","Number.add(1,2);"] {
                for call in ["f(x);","f();","f(1,2);","g(x);","f(g(1));"] {
                    for reverse in [false,true] {
                        let body=if reverse {format!("{call} {static_call}")}else{format!("{static_call} {call}")};
                        inputs.push(format!("fn f(value: Number) -> Number {{return value;}} fn g(value: String) -> String {{return value;}} fn main() {{let x={value}; {body}}}"));
                    }
                }
            }
        }
        inputs.extend([
            "fn main() {}".into(),
            "class Box {var x: Number; msg test {let x=true; Number.add(x,1);} } fn main() {}".into(),
            "fn contract(x: String) -> String {return x;} fn target(x: String) -> String {return x;} fn main() {let x=1; Function.invokeAs(target,contract,x);}".into(),
            "fn f(x: Number) {} fn main() {let x=1; if true {let x=true;} f(x); Number.add(x,1);}".into(),
            format!("fn f(x: Number) {{}} fn main() {{let x=1; {} f(x); Number.add(x,1);}}", "println(\"padding\");".repeat(512)),
        ]);
        let mut costs=[0usize;2];
        for (index,input) in inputs.iter().enumerate() {
            let lexer=vms[0].construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let tokens=vms[0].send_bytecode_message(lexer,"lex:",vec![BytecodeValue::String(input.clone())]).unwrap();
            for prior in ["","earlier failure"] {
                let mut snapshots=Vec::new();
                for (side,vm) in vms.iter_mut().enumerate() {
                    let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
                    vm.send_bytecode_message(compiler.clone(),"bytecodeCollectNames:",vec![tokens.clone()]).unwrap();
                    vm.set_bytecode_object_field(compiler.clone(),"unknownType",BytecodeValue::String(prior.into())).unwrap();
                    vm.instruction_steps=0;vm.execution_started_at=Instant::now();
                    if side==0 {
                        vm.send_bytecode_message(compiler.clone(),"bytecodeValidateStaticCalls:source:",vec![tokens.clone(),tokens.clone()]).unwrap();
                        vm.send_bytecode_message(compiler.clone(),"bytecodeValidateFunctionCalls:source:previous:",vec![tokens.clone(),tokens.clone(),BytecodeValue::String("".into())]).unwrap();
                    } else {
                        vm.send_bytecode_message(compiler.clone(),"bytecodeValidateCalls:source:static:functions:previous:",vec![tokens.clone(),tokens.clone(),BytecodeValue::Bool(true),BytecodeValue::Bool(true),BytecodeValue::String("".into())]).unwrap();
                    }
                    costs[side]+=vm.instruction_steps;
                    snapshots.push(["unknownType","validationLocalScope","bytecodePreviousToken"].map(|field|vm.bytecode_object_field(compiler.clone(),field).unwrap()));
                }
                assert_eq!(snapshots[0],snapshots[1],"fixture {index} prior={prior}: {input}");
            }
        }
        eprintln!("combined calls fixtures={} snapshots={} reference_steps={} candidate_steps={}",inputs.len(),inputs.len()*2,costs[0],costs[1]);
        assert!(costs[1]<costs[0]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_combined_call_pass_matches_full_linked_check() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let anchor="        [self bytecodeValidateCalls: tokens source: tokens static: true functions: true previous: \"\"];";
    assert_eq!(source.matches(anchor).count(), 1);
    let reference=legacy_call_validation_source(source).replace(anchor,"        [self bytecodeValidateStaticCalls: tokens source: tokens];\n        [self bytecodeValidateFunctionCalls: tokens source: tokens previous: \"\"];")
        .replace("            if String.isEmpty(self.unknownType) { self.unknownType = String.concat(self.validationConditionError, \"\"); }", "            [self validateIfConditions: lexical source: lexical calls: false];")
        .replace("        if String.isEmpty(self.unknownType) { self.unknownType = String.concat(self.validationConditionError, \"\"); }", "        [self validateIfConditions: tokens source: tokens calls: false];");
    let mut vms = [reference.as_str(), source].map(|text| {
        BytecodeVm::parse(
            &compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()),
            HashMap::new(),
        )
        .unwrap()
    });
    for input in [
        "fn main() {}",
        "fn f(x: Number) {} fn main() {f(true); Number.add(true,1);}",
        "fn f(x: Number) {} fn main() {Number.add(1,2); f(true);}",
        "fn f(x: Number) {} fn main() {let x=1; f(x); if x {}}",
        "class Box {msg read -> Number {return 1;}} fn main() {}",
    ] {
        let mut results = Vec::new();
        for vm in &mut vms {
            vm.max_call_depth = 256;
            let compiler = vm
                .construct_bytecode_object(
                    "OxCompiler",
                    vec![BytecodeValue::String("oox-ir".into())],
                )
                .unwrap();
            let tokens = vm
                .send_bytecode_message(
                    compiler.clone(),
                    "lex:",
                    vec![BytecodeValue::String(input.into())],
                )
                .unwrap();
            results.push(
                vm.send_bytecode_message(compiler, "checkLinkedTokens:", vec![tokens])
                    .unwrap(),
            );
        }
        assert_eq!(results[0], results[1], "{input}");
    }
}

#[test]
#[ignore = "paired whole-compiler comparison uses ordinary budgets; run explicitly"]
fn compiler_combined_call_pass_preserves_production_compilation() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        let mut reference=legacy_call_validation_source(source);
        for tokens in ["tokens","lexical"] {
            let call=format!("[self bytecodeValidateCalls: {tokens} source: {tokens} static: true functions: true previous: \"\"];");
            assert_eq!(reference.matches(&call).count(),1);
            reference=reference.replace(&call,&format!("[self bytecodeValidateStaticCalls: {tokens} source: {tokens}];\n[self bytecodeValidateFunctionCalls: {tokens} source: {tokens} previous: \"\"] ;"));
        }
        reference=reference.replace("            if String.isEmpty(self.unknownType) { self.unknownType = String.concat(self.validationConditionError, \"\"); }", "            [self validateIfConditions: lexical source: lexical calls: false];")
            .replace("        if String.isEmpty(self.unknownType) { self.unknownType = String.concat(self.validationConditionError, \"\"); }", "        [self validateIfConditions: tokens source: tokens calls: false];");
        let artifacts=[reference.as_str(),source].map(|text|compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()));
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        for input in ["compiler/ooxc.oox","oox-staged-compiler.oox"] {
            let bytes=fs::read(root.join(input)).unwrap();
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
            assert_eq!(fs::read(root.join(input)).unwrap(),bytes);
            assert!(costs[1]<costs[0],"{input}: {costs:?}");
            eprintln!("combined production input={input} reference_steps={} current_steps={} bytes={}",costs[0],costs[1],outputs[0].len());
        }
    }).unwrap().join().unwrap();
}
