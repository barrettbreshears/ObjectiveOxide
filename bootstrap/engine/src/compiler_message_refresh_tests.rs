use super::*;

#[test]
fn compiler_message_local_refresh_cache_preserves_diagnostics_scopes_and_reuse() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let text=include_str!("../../../compiler-message-returns.oox");
        let mut reference=text.replace("import \"compiler/ooxc.oox\";\n","").replace("class NativeMessageReturnCheck", "class RefreshReference");
        // Freeze the former row-by-row walks as well as the uncached refresh.
        // This compares diagnostics and local state across scope and object reuse.
        reference=reference.replace("            [cursor advanceUntil: \"class\\nprotocol\\nmsg\"];\n", "");
        reference=reference.replace("            let skipped = [cursor advanceUntil: \"colon\\narrow\\nlbrace\\nrbrace\\nlet\\nreturn\\nif\\nwhile\\nlbracket\" prefix: \"ident \"];\n            if Number.isPositive(skipped) { previous = [cursor previous]; }\n", "");
        assert!(!reference.contains("let skipped = [cursor advanceUntil:"));
        let start=reference.find("    msg refresh compiler: &OxCompiler {").unwrap();
        let end=start+reference[start..].find("    msg expression tokens:").unwrap();
        let uncached=r#"    msg refresh compiler: &OxCompiler {
        compiler.validationLocalTypes = Json.object();
        compiler.validationLocalTypeNames = "";
        compiler.validationLocalInitializerNames = "";
        let level = 0;
        while Number.isPositive(Number.subtract(Number.add(self.depth, 1), level)) {
            let key = Number.toString(level);
            let names = TokenCursor.new([self.scopes string: key]);
            while [compiler packagePlanHasLine: names] {
                let name = [names next];
                let valueType = [self.bindings string: String.concat(key, String.concat(":", name))];
                [compiler.validationLocalTypes setString: name value: String.concat("cached\n", valueType)];
                compiler.validationLocalTypeNames = String.concat(compiler.validationLocalTypeNames, String.concat(name, "\n"));
            }
            level = Number.add(level, 1);
        }
    }

"#;
        reference=format!("{}{}{}",&reference[..start],uncached,&reference[end..]);
        let mut program=crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler-message-returns.oox")).unwrap();
        program.items.extend(Parser::new(&format!("{reference}\nfn main() {{}}\n")).unwrap().parse_program().unwrap().items);
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();vm.max_call_depth=256;
        let mut compilers=Vec::new();let mut checkers=Vec::new();
        for class in ["RefreshReference","NativeMessageReturnCheck"] {compilers.push(vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap());checkers.push(vm.construct_bytecode_object(class,vec![]).unwrap());}
        let mut cases=Vec::new();
        for initial in ["1","true","\"text\"","Json.object()"] {
            for inner in ["1","false","\"inner\"","Json.array()"] {
                for result in ["Number","Bool","String","Json"] {
                    for body in [
                        "let alias=value; if true { let value=INNER; println(value); } return alias;",
                        "if true { let value=INNER; return value; } return value;",
                        "value=INNER; value=INITIAL; return value;",
                        "if true { let alias=value; if false { let value=INNER; println(value); } println(alias); } return value;",
                    ] {cases.push(format!("class C {{ msg value -> {result} {{ let value={initial}; {} }} }}",body.replace("INNER",inner).replace("INITIAL",initial)));}
                }
            }
        }
        for body in [
            "let value=1; if true {} [server take: value]; while false {} return value;",
            "let value=1; if true { if false {} [server take: value]; } return value;",
            "let value=1; if true { let value=\"shadow\"; if false {} println(value); } if false {} return value;",
            "let value=1; if true { [server take: missing]; } if false {} return value;",
            "let value=1; [server take: value]; [server take: value]; return value;",
            "let value=\"x\"; [server take: value]; return value;",
            "if [server flag] {} while [server flag] {} return [server number];",
            "let value=1; [server take: missing]; [server take: missing]; return value;",
            "let Server=1; let alias=Server; return alias;",
            "let alias=Server; if true { let Server=\"x\"; println(Server); } return [alias number];",
            "let value=self.field; [server take: value]; return self.field;",
            "let value=1; if true { let value=\"x\"; [server take: value]; } [server take: value]; return value;",
        ] {cases.push(format!("class Server {{ msg number -> Number {{ return 1; }} msg flag -> Bool {{ return true; }} msg take value: Number -> Number {{ return value; }} }} class C {{ var field: Number; msg value server: Server -> Number {{ {body} }} }}"));}
        let mut hot=String::from("class Server { msg take value: Number -> Number { return value; } } class C { msg value server: Server -> Number {");
        for i in 0..32{hot.push_str(&format!("let local{i}={i};"));}
        for _ in 0..48{hot.push_str("[server take: local31];");}hot.push_str("return local31; } }");cases.push(hot);
        let mut hot_costs=[0,0];let mut observations=0;
        for generation in 0..2 {
            for (index,source) in cases.iter().enumerate() {
                let mut snapshots=Vec::new();
                for side in 0..2 {
                    vm.instruction_steps=0;vm.execution_started_at=Instant::now();
                    let tokens=vm.send_bytecode_message(compilers[side].clone(),"lex:",vec![BytecodeValue::String(source.clone())]).unwrap();
                    let initial=vm.send_bytecode_message(compilers[side].clone(),"checkLinkedTokens:",vec![tokens.clone()]).unwrap();
                    let start=vm.instruction_steps;
                    let diagnostic=if initial==BytecodeValue::String("".into()){vm.send_bytecode_message(checkers[side].clone(),"check:compiler:",vec![tokens,compilers[side].clone()]).unwrap()}else{initial};
                    if index+1==cases.len(){hot_costs[side]+=vm.instruction_steps-start;assert_eq!(diagnostic,BytecodeValue::String("".into()));}
                    let mut snapshot=vec![format_bytecode_value(&diagnostic)];
                    for field in ["validationLocalTypes","validationLocalTypeNames","validationLocalInitializerNames"] {
                        snapshot.push(format_bytecode_value(&vm.bytecode_object_field(compilers[side].clone(),field).unwrap()));
                    }
                    snapshots.push(snapshot);
                }
                assert_eq!(snapshots[0],snapshots[1],"generation={generation} source={source}");observations+=1;
            }
        }
        let mut names=Vec::new();
        for side in 0..2 {
            vm.instruction_steps=0;vm.execution_started_at=Instant::now();
            vm.set_bytecode_object_field(compilers[side].clone(),"validationLocalScope",BytecodeValue::String("lbrace\nrbrace".into())).unwrap();
            vm.send_bytecode_message(checkers[side].clone(),"refresh:",vec![compilers[side].clone()]).unwrap();
            let before=vm.bytecode_object_field(compilers[side].clone(),"validationLocalTypeNames").unwrap();
            vm.send_bytecode_message(compilers[side].clone(),"localLiteralType:tokens:",vec![BytecodeValue::String("missing".into()),BytecodeValue::String("".into())]).unwrap();
            assert_ne!(vm.bytecode_object_field(compilers[side].clone(),"validationLocalTypeNames").unwrap(),before);
            vm.send_bytecode_message(checkers[side].clone(),"refresh:",vec![compilers[side].clone()]).unwrap();
            let after=vm.bytecode_object_field(compilers[side].clone(),"validationLocalTypeNames").unwrap();assert_eq!(after,before);names.push(after);
        }
        assert_eq!(names[0],names[1]);
        let mut transitions=Vec::new();
        for side in 0..2 {
            let mut snapshots=Vec::new();
            for (name,value_type) in [("delta","Number"),("delta","String"),("next","Bool"),("extra","Json")] {
                vm.send_bytecode_message(checkers[side].clone(),"bind:type:",vec![BytecodeValue::String(name.into()),BytecodeValue::String(value_type.into())]).unwrap();
                if name=="next" {
                    vm.send_bytecode_message(checkers[side].clone(),"bind:type:",vec![BytecodeValue::String("batch".into()),BytecodeValue::String("Number".into())]).unwrap();
                }
                if name=="extra" {
                    vm.send_bytecode_message(compilers[side].clone(),"localLiteralType:tokens:",vec![BytecodeValue::String("another_missing".into()),BytecodeValue::String("".into())]).unwrap();
                }
                vm.send_bytecode_message(checkers[side].clone(),"refresh:",vec![compilers[side].clone()]).unwrap();
                for field in ["validationLocalTypes","validationLocalTypeNames","validationLocalInitializerNames"] {
                    snapshots.push(format_bytecode_value(&vm.bytecode_object_field(compilers[side].clone(),field).unwrap()));
                }
                for field in ["refreshName","refreshType"] {
                    assert_eq!(vm.bytecode_object_field(checkers[side].clone(),field).unwrap(),BytecodeValue::String("".into()));
                }
            }
            transitions.push(snapshots);
        }
        assert_eq!(transitions[0],transitions[1]);
        for name in ["line\nbreak","line\r"] {
            let mut errors=Vec::new();
            for class in ["RefreshReference","NativeMessageReturnCheck"] {
                let mut isolated=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
                let compiler=isolated.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
                let checker=isolated.construct_bytecode_object(class,vec![]).unwrap();
                isolated.set_bytecode_object_field(checker.clone(),"scopes",BytecodeValue::Json(Rc::new(RefCell::new(serde_json::json!({"0":""}))))).unwrap();
                isolated.set_bytecode_object_field(checker.clone(),"bindings",BytecodeValue::Json(Rc::new(RefCell::new(serde_json::json!({}))))).unwrap();
                isolated.set_bytecode_object_field(checker.clone(),"depth",BytecodeValue::Number(0)).unwrap();
                isolated.send_bytecode_message(checker.clone(),"bind:type:",vec![BytecodeValue::String("self".into()),BytecodeValue::String("C".into())]).unwrap();
                isolated.send_bytecode_message(checker.clone(),"refresh:",vec![compiler.clone()]).unwrap();
                isolated.send_bytecode_message(checker.clone(),"bind:type:",vec![BytecodeValue::String(name.into()),BytecodeValue::String("Number".into())]).unwrap();
                errors.push(isolated.send_bytecode_message(checker,"refresh:",vec![compiler]).unwrap_err());
            }
            assert_eq!(errors[0],errors[1]);
        }
        assert!(hot_costs[1]<hot_costs[0],"{hot_costs:?}");
        eprintln!("message refresh observations={observations} helper_miss_rebuilds=2 hot_reference={} hot_cached={}",hot_costs[0],hot_costs[1]);
    }).unwrap().join().unwrap();
}
