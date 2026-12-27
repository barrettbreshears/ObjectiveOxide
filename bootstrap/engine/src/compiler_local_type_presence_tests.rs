use super::*;

#[test]
fn compiler_receiver_index_candidate_matches_published_tables_and_native_profiles() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        assert!(source.contains(include_str!("compiler_receiver_index_candidate.txt").trim_end()));
        let reference=include_str!("compiler_receiver_index_reference.txt").replace("msg validateBytecodeReceiverMessage receiver:","msg referenceReceiver receiver:");
        let candidate=include_str!("compiler_receiver_index_candidate.txt").replace("msg validateBytecodeReceiverMessage receiver:","msg candidateReceiver receiver:");
        let source=source.replacen("    msg validateBytecodeReceiverMessage receiver:",&format!("{reference}\n{candidate}\n    msg validateBytecodeReceiverMessage receiver:"),1);
        let mut program=Parser::new(&source).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let objects=(0..2).map(|_|vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap()).collect::<Vec<_>>();
        let publications=vec![("work".to_owned(),"0"),("take:".into(),"1"),("take:with:".into(),"2"),("value".into(),"0"),("value:".into(),"1"),("".into(),"0"),("雪:".into(),"1"),("line\nbreak:".into(),"1"),("line\rright:".into(),"1"),("trailing\r".into(),"0"),("work".into(),"2"),("a".repeat(129),"1"),("b".repeat(257),"2")];
        for object in &objects {for (name,arity) in &publications {vm.send_bytecode_message(object.clone(),"indexCurrentClassMessage:arity:",vec![BytecodeValue::String(name.clone()),BytecodeValue::String((*arity).into())]).unwrap();}}
        let mut selectors=publications.iter().map(|(name,_)|name.clone()).collect::<Vec<_>>();selectors.extend(["take","missing","take:with:extra:","\n","\r","line", "length","get:"].map(str::to_owned));
        let mut queries=Vec::new();
        for name in selectors {for class in ["","C"] {for receiver in ["self","other"] {for arity in ["0","1","2","bad"] {for prior in ["","prior failure"] {queries.push((name.clone(),class.to_owned(),receiver.to_owned(),arity.to_owned(),prior.to_owned()));}}}}}
        let mut safe_queries=Vec::new();let mut fatal_cases=0;
        for query in &queries {
            let (name,class,receiver,arity,prior)=query;
            let mut values=Vec::new();
            for (side,method) in ["referenceReceiver:selector:arity:","candidateReceiver:selector:arity:"].into_iter().enumerate() {
                vm.instruction_steps=0;vm.execution_started_at=Instant::now();vm.set_bytecode_object_field(objects[side].clone(),"bytecodeCurrentClass",BytecodeValue::String(class.clone())).unwrap();vm.set_bytecode_object_field(objects[side].clone(),"bytecodeMessageError",BytecodeValue::String(prior.clone())).unwrap();
                let result=vm.send_bytecode_message(objects[side].clone(),method,vec![BytecodeValue::String(receiver.clone()),BytecodeValue::String(name.clone()),BytecodeValue::String(arity.clone())]);
                values.push((result,vm.bytecode_object_field(objects[side].clone(),"bytecodeMessageError").unwrap()));
            }
            assert_eq!(values[0],values[1],"selector={name:?} class={class:?} receiver={receiver:?} arity={arity:?} prior={prior:?}");
            if values[0].0.is_ok() {safe_queries.push(query);} else {fatal_cases+=1;}
        }
        assert!(fatal_cases>0 && !safe_queries.is_empty());
        let native_queries=safe_queries.iter().step_by(17).copied().collect::<Vec<_>>();let mut input=serde_json::Map::new();input.insert("publications".into(),serde_json::json!(publications.len()));input.insert("queries".into(),serde_json::json!(native_queries.len()));
        for (index,(name,arity)) in publications.iter().enumerate() {input.insert(format!("p{index}"),serde_json::json!(name));input.insert(format!("pa{index}"),serde_json::json!(arity));}
        for (index,(name,class,receiver,arity,prior)) in native_queries.iter().enumerate() {for (prefix,value) in [("s",name),("c",class),("r",receiver),("a",arity),("e",prior)] {input.insert(format!("{prefix}{index}"),serde_json::json!(value));}}
        let driver=r#"fn main() {
            let reference=OxCompiler target: "oox-ir";
            let candidate=OxCompiler target: "oox-ir";
            let data=Json.parse(File.read(Config.get("input")));
            let index=0;
            while Number.isPositive(Number.subtract([data number: "publications"],index)) {
                let key=Number.toString(index);let name=[data string: String.concat("p",key)];let arity=[data string: String.concat("pa",key)];
                [reference indexCurrentClassMessage: name arity: arity];[candidate indexCurrentClassMessage: name arity: arity];index=Number.add(index,1);
            }
            let mode=Config.get("mode");
            if String.equals(mode,"fatal-reference") {reference.bytecodeCurrentClass="C";[reference referenceReceiver: "self" selector: "line" arity: "1"];Runtime.fail("fatal oracle did not fail");}
            if String.equals(mode,"fatal-candidate") {candidate.bytecodeCurrentClass="C";[candidate candidateReceiver: "self" selector: "line" arity: "1"];Runtime.fail("fatal oracle did not fail");}
            index=0;
            while Number.isPositive(Number.subtract([data number: "queries"],index)) {
                let key=Number.toString(index);let name=[data string: String.concat("s",key)];let className=[data string: String.concat("c",key)];let receiver=[data string: String.concat("r",key)];let arity=[data string: String.concat("a",key)];let prior=[data string: String.concat("e",key)];
                reference.bytecodeCurrentClass=String.concat(className,"");candidate.bytecodeCurrentClass=String.concat(className,"");reference.bytecodeMessageError=String.concat(prior,"");candidate.bytecodeMessageError=String.concat(prior,"");
                [reference referenceReceiver: receiver selector: name arity: arity];[candidate candidateReceiver: receiver selector: name arity: arity];
                if String.equals(reference.bytecodeMessageError,candidate.bytecodeMessageError) {} else {Runtime.fail("receiver diagnostic mismatch");}
                index=Number.add(index,1);
            }
            println("ok");
        }"#;
        program.items.retain(|item|!matches!(item,Item::Function(f) if f.name=="main"));program.items.extend(Parser::new(driver).unwrap().parse_program().unwrap().items);typecheck_program(&program).unwrap();program.items.retain(|item|!matches!(item,Item::Protocol(_)));
        let summary=compiler_bytecode_summary(&program);let bytecode=format!("oox-bytecode 1\nmodule receiver-index.oox\ncapability filesystem\ncapability configuration\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();let emitter=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(emitter,"lower:",vec![BytecodeValue::String(bytecode)]).unwrap() else {panic!("expected C")};assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");drop(vm);
        let dir=env::temp_dir().join(format!("oxide-receiver-index-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();fs::write(dir.join("test.c"),&code).unwrap();fs::write(dir.join("input"),serde_json::to_vec(&input).unwrap()).unwrap();
        for sanitized in [false,true] {
            let binary=dir.join("test");let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            cc.arg(dir.join("test.c")).arg("-o").arg(&binary);
            if cfg!(target_os="linux") && code.contains("#define OOX_LINK_CRYPTO 1\n") {cc.arg("-lcrypto");}
            let built=cc.output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));let result=std::process::Command::new(&binary).args(["--resource-profile","compiler","--config","input","input","--config","mode","normal","--source","input"]).arg(dir.join("input")).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());assert_eq!(result.stdout,b"ok\n");eprintln!("native receiver index sanitized={sanitized} queries={}",native_queries.len());
            let mut errors=Vec::new();
            for mode in ["fatal-reference","fatal-candidate"] {let failed=std::process::Command::new(&binary).args(["--resource-profile","compiler","--config","input","input","--config","mode",mode,"--source","input"]).arg(dir.join("input")).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();assert_eq!(failed.status.code(),Some(1));assert!(failed.stdout.is_empty());let text=String::from_utf8(failed.stderr).unwrap();assert!(text.to_lowercase().contains("json")&&!text.contains("fatal oracle did not fail"),"{text}");errors.push(text);}
            assert_eq!(errors[0],errors[1]);
        }
        eprintln!("receiver index frozen queries={} fatal_cases={fatal_cases}",queries.len());fs::remove_dir_all(dir).unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_return_type_batch_candidate_matches_frozen_scanner_and_native_profiles() {
    assert!(include_str!("../../../compiler/ooxc.oox").contains(include_str!("compiler_return_type_scan_candidate.txt").trim_end()));
    let reference=include_str!("compiler_return_type_scan_reference.txt").replace("msg returnTypeFrom", "msg reference");
    let candidate=include_str!("compiler_return_type_scan_candidate.txt").replace("msg returnTypeFrom", "msg candidate");
    let membership=include_str!("compiler_return_type_membership_reference.txt");
    let scanner=format!("class ReturnScanner {{ msg identifierName token: &String -> String {{ return String.afterFirstChar(String.afterFirstChar(String.afterFirstChar(String.afterFirstChar(String.afterFirstChar(String.afterFirstChar(token)))))); }} {membership} {reference} {candidate} }}");
    let mut cases=Vec::new();
    for prefix in ["","ident method\n","ident p\ncolon\nident Number\n","ident p\ncolon\namp\nmut\nident String\n"] {for head in ["arrow","lbrace","semicolon","ident x",""] {for tail in ["","ident Number","ident 雪","number 1","ident X\nlbrace","arrow\nident Bool"] {for ending in ["","\n","\r\n","\r"] {
        cases.push(format!("{prefix}{head}\n{tail}").replace('\n',ending));
    }}}}
    cases.extend(["arrow\nident \0".into(),"\n\narrow\nident Number\n".into(),"ident x\r\narrow\r\nident Bool\r\n".into(),format!("{}arrow\nident String", "ident parameter\n".repeat(4096))]);
    let mut program=Parser::new(&format!("{scanner}\nfn main() {{}}")).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
    let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
    let object=vm.construct_bytecode_object("ReturnScanner",vec![]).unwrap();
    for input in &cases {
        let mut values=Vec::new();
        for selector in ["reference:","candidate:"] {vm.instruction_steps=0;vm.execution_started_at=Instant::now();values.push(vm.send_bytecode_message(object.clone(),selector,vec![BytecodeValue::String(input.clone())]).unwrap());}
        assert_eq!(values[0],values[1],"input={input:?}");
    }
    let driver=r#"fn main() {
        let scanner=ReturnScanner;
        let tokens=File.read(Config.get("input"));
        let reference=[scanner reference: tokens];
        let candidate=[scanner candidate: tokens];
        if String.equals(reference,candidate) {} else {Runtime.fail("return type mismatch");}
        println("ok");
    }"#;
    program.items.retain(|item|!matches!(item,Item::Function(f) if f.name=="main"));program.items.extend(Parser::new(driver).unwrap().parse_program().unwrap().items);typecheck_program(&program).unwrap();
    let summary=compiler_bytecode_summary(&program);let bytecode=format!("oox-bytecode 1\nmodule return-scan.oox\ncapability filesystem\ncapability configuration\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();let emitter=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
    let BytecodeValue::String(code)=vm.send_bytecode_message(emitter,"lower:",vec![BytecodeValue::String(bytecode)]).unwrap() else {panic!("expected C")};assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");drop(vm);
    let native_cases=cases.iter().step_by(31).chain(cases.iter().rev().take(4)).collect::<Vec<_>>();
    let dir=env::temp_dir().join(format!("oxide-return-scan-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();fs::write(dir.join("test.c"),&code).unwrap();
    for sanitized in [false,true] {
        let binary=dir.join("test");let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
        let built=cc.arg(dir.join("test.c")).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
        for input in &native_cases {fs::write(dir.join("input"),input).unwrap();let result=std::process::Command::new(&binary).args(["--resource-profile","compiler","--config","input","input","--source","input"]).arg(dir.join("input")).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());assert_eq!(result.stdout,b"ok\n");}
        eprintln!("native return scan sanitized={sanitized} cases={}",native_cases.len());
    }
    eprintln!("return scan frozen comparisons={}",cases.len());fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiler_linked_policy_fusion_preserves_priority_and_cursor() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let insertion = source.find("    msg bytecodeUnsupportedTokens tokens:").unwrap();
    let fixture = include_str!("compiler_linked_policy_fusion_candidate.txt");
    let reference = &fixture[fixture.find("    msg referenceLinkedPolicy").unwrap()..];
    let candidate = format!("{}{}{}", &source[..insertion], reference, &source[insertion..]);
    let program = Parser::new(&candidate).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
    let compiler = vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
    let fragments = ["", "ident known\nlparen\nrparen\n", "ident missing\nlparen\nrparen\n", "fn\nident missing\nlparen\n", "ident println\nlparen\n", "ident Thing\nlparen\n", "ident String\ndot\nident concat\nlparen\n", "ident String\ndot\nident wrong\nlparen\n", "ident root\ndot\nident field\ndot\nident call\nlparen\n", "ident root\ndot\nfn\nident missing\nlparen\n", "ident self\ndot\nfn\nident missing\nlparen\n", "ident root\ndot\nident field\ndot\nfn\n", "ident 雪\ndot\nident \0\nlparen\n", "ident root\ndot\n"];
    let mut count = 0;
    for left in fragments { for right in fragments { for separator in ["", "\n", "\r\n"] {
        let tokens = format!("{left}{separator}{right}");
        let mut snapshots = Vec::new();
        for method in ["referenceLinkedPolicy:","linkedCallPolicy:"] {
            let sentinel = BytecodeValue::TokenCursor(Rc::new(RefCell::new(TokenCursorValue {tokens:vec!["sentinel".into()],cursor:0})));
            vm.set_bytecode_object_field(compiler.clone(),"tokenCursor",sentinel).unwrap();
            vm.set_bytecode_object_field(compiler.clone(),"bytecodeFunctionNames",BytecodeValue::String("known\n".into())).unwrap();
            vm.set_bytecode_object_field(compiler.clone(),"bytecodeClassNames",BytecodeValue::String("Thing\n".into())).unwrap();
            vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
            let value = vm.send_bytecode_message(compiler.clone(),method,vec![BytecodeValue::String(tokens.clone())]).unwrap();
            let cursor = vm.bytecode_object_field(compiler.clone(),"tokenCursor").unwrap();
            let position = vm.send_bytecode_message(cursor.clone(),"position",vec![]).unwrap();
            let remaining = vm.send_bytecode_message(cursor.clone(),"remaining",vec![]).unwrap();
            let previous = vm.send_bytecode_message(cursor,"previous",vec![]).unwrap();
            snapshots.push(vec![value,position,remaining,previous]);
        }
        assert_eq!(snapshots[0],snapshots[1],"{tokens:?}"); count+=1;
    }}}
    eprintln!("linked policy comparisons={count}");
}


fn without_condition_dispatch(source: &str) -> String {
    let method=source.find("    msg bytecodeValidateCalls tokens:").unwrap();
    let anchor="            } else {\n                if conditions {\n";
    let start=method+source[method..].find(anchor).unwrap()+"            } else {\n".len();
    let end=start+source[start..].find("                let declaration = false;\n").unwrap();
    let block=&source[start..end];
    assert!(block.starts_with("                if conditions {\n"));
    let restored=block.lines().map(|line|format!("{}\n",line.strip_prefix("    ").unwrap())).collect::<String>();
    let removed=format!("{}{}",&source[..start],&source[end..]);
    let after="            let token = [cursor next];\n";
    let position=method+removed[method..].find(after).unwrap()+after.len();
    format!("{}{}{}",&removed[..position],restored,&removed[position..])
}

#[test]
fn compiler_condition_dispatch_preserves_diagnostics_cursor_and_predecessors() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        let reference=without_condition_dispatch(source);
        let mut snapshots=Vec::new();let mut costs=Vec::new();
        for text in [reference.as_str(),source] {
            let program=Parser::new(text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
            let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();let mut values=Vec::new();let mut cost=0;
            let fixtures=["", "fn target(value: Number) -> Number {return value;} fn main(){target(1);}","fn target(value: Number) -> Number {return value;} fn main(){target(\"bad\"); Number.add(1);}","fn main(){let value=true; Number.add(value,1); if 1 {} while \"x\" {} }", "class Holder {init {let value=1; String.isEmpty(value);} msg test {if true { Number.add(\"x\", 1); }}}", "fn main(){ Number.add(Number.add(1,2),3); Tool.named(1); }", "fn main(){ Unknown.member(); object.target(1); target(2); }", "fn main(){let result=Function.invokeAs(target,contract,1);}"];
            for input in fixtures {
                let tokens=vm.send_bytecode_message(compiler.clone(),"lex:",vec![BytecodeValue::String(input.into())]).unwrap();
                for static_checks in [false,true] {for function_checks in [false,true] {for conditions in [false,true] {for previous in ["","fn","dot"] {
                    vm.send_bytecode_message(compiler.clone(),"bytecodeCollectNames:",vec![tokens.clone()]).unwrap();
                    vm.set_bytecode_object_field(compiler.clone(),"unknownType",BytecodeValue::String(String::new())).unwrap();
                    vm.set_bytecode_object_field(compiler.clone(),"validationConditionError",BytecodeValue::String("keep".into())).unwrap();
                    vm.set_bytecode_object_field(compiler.clone(),"bytecodeValidateCallConditions",BytecodeValue::Bool(conditions)).unwrap();
                    vm.set_bytecode_object_field(compiler.clone(),"bytecodePreviousToken",BytecodeValue::String("retained".into())).unwrap();
                    values.push(vm.send_bytecode_message(compiler.clone(),"bytecodeValidateCalls:source:static:functions:previous:",vec![tokens.clone(),tokens.clone(),BytecodeValue::Bool(static_checks),BytecodeValue::Bool(function_checks),BytecodeValue::String(previous.into())]).unwrap());
                    for field in ["unknownType","validationConditionError","bytecodePreviousToken","validationLocalScope","validationLocalInitializerNames"] {values.push(vm.bytecode_object_field(compiler.clone(),field).unwrap());}
                    let cursor=vm.bytecode_object_field(compiler.clone(),"tokenCursor").unwrap();values.push(vm.send_bytecode_message(cursor.clone(),"position",vec![]).unwrap());values.push(vm.send_bytecode_message(cursor,"remaining",vec![]).unwrap());
                }}}}
            }
            for tokens in ["semicolon\ndot\nident target\nlparen\nrparen\n", "\n\nfn\nident target\nlparen\nrparen\nlbrace\nrbrace\n", "string ident x\nident \n\0\n\r\n", "if\nbool true\nlbrace\nrbrace\n", "msg\ninit\nwhile\nbool false\nlbrace\nrbrace\n"] {
                vm.send_bytecode_message(compiler.clone(),"bytecodeCollectNames:",vec![BytecodeValue::String(tokens.into())]).unwrap();
                values.push(vm.send_bytecode_message(compiler.clone(),"bytecodeValidateCalls:source:static:functions:previous:",vec![BytecodeValue::String(tokens.into()),BytecodeValue::String(tokens.into()),BytecodeValue::Bool(true),BytecodeValue::Bool(true),BytecodeValue::String("fn".into())]).unwrap());
                for field in ["unknownType","validationConditionError","bytecodePreviousToken","validationLocalScope"] {values.push(vm.bytecode_object_field(compiler.clone(),field).unwrap());}
            }
            vm.set_bytecode_object_field(compiler.clone(),"bytecodeValidateCallConditions",BytecodeValue::Bool(true)).unwrap();vm.instruction_steps=0;
            let pressure="ident value\n".repeat(2048);
            vm.send_bytecode_message(compiler,"bytecodeValidateCalls:source:static:functions:previous:",vec![BytecodeValue::String(pressure.clone()),BytecodeValue::String(pressure),BytecodeValue::Bool(true),BytecodeValue::Bool(true),BytecodeValue::String("".into())]).unwrap();cost+=vm.instruction_steps;
            snapshots.push(values);costs.push(cost);
        }
        assert_eq!(snapshots[0],snapshots[1]);assert!(costs[1]<costs[0],"{costs:?}");eprintln!("call prefix cases=197 reference={} candidate={}",costs[0],costs[1]);
    }).unwrap().join().unwrap();
}


#[test]
fn compiler_parameter_batches_preserve_cache_priority_and_lookup_cursor() {
    let source=include_str!("../../../compiler/ooxc.oox");
    let batch="            [cursor advanceUntil: \"fn\"];\n";
    assert_eq!(source.matches(batch).count(),2);
    let reference=source.replace(batch, "");
    let rows=["", "fn", "fn\nident a\nlparen\nrparen", "ident fn", "string fn", "fn\nfn\nident b", "class\nident C\nlbrace\nfn\nident nested\nrbrace", "fn\nnumber 1", "fn\nident 雪", "fn\nident ", "fn\nident a\nnumber 1\nfn\nident a\nnumber 2", "\0"];
    let mut snapshots=Vec::new();
    for text in [reference.as_str(),source] {
        let program=Parser::new(text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut values=Vec::new();
        for left in rows { for right in rows { for sep in ["\n","\r\n"] {
            let input=format!("{left}{sep}{right}");
            for name in ["a","b","nested","雪","missing","","a\nb","a\r"] { for _ in 0..2 {
                vm.execution_started_at=Instant::now();vm.instruction_steps=0;
                values.push(vm.send_bytecode_message(compiler.clone(),"bytecodeFunctionParameterTokensFor:name:",vec![BytecodeValue::String(input.clone()),BytecodeValue::String(name.into())]).unwrap());
                let cursor=vm.bytecode_object_field(compiler.clone(),"lookupTokenCursor").unwrap();
                values.push(vm.send_bytecode_message(cursor.clone(),"position",vec![]).unwrap());
                values.push(vm.send_bytecode_message(cursor,"remaining",vec![]).unwrap());
            }}
            for field in ["bytecodeFunctionParameterSource","bytecodeFunctionParameterKeys"] {values.push(vm.bytecode_object_field(compiler.clone(),field).unwrap());}
            let BytecodeValue::Json(object)=vm.bytecode_object_field(compiler.clone(),"bytecodeFunctionParameterTokens").unwrap() else {panic!("cache");};
            values.push(BytecodeValue::Json(Rc::new(RefCell::new(object.borrow().clone()))));
        }}}
        snapshots.push(values);
    }
    assert_eq!(snapshots[0],snapshots[1]);
}

#[test]
fn compiler_function_name_batches_preserve_names_and_cache() {
    let source=include_str!("../../../compiler/ooxc.oox");
    let start=source.find("    msg functionNames tokens:").unwrap();
    let candidate=format!("{}{}",&source[..start],source[start..].replacen("        while scanning {\n","        while scanning {\n            [cursor advanceUntil: \"fn\"];\n",1));
    let rows=["", "fn", "fn\nident a", "ident fn", "string fn", "fn\nfn\nident b", "class\nident C\nlbrace\nfn\nident nested\nrbrace", "fn\nnumber 1", "fn\nident 雪", "fn\nident ", "fn\nident a\nfn\nident a", "\0"];
    let mut snapshots=Vec::new();
    for text in [source,candidate.as_str()] {
        let program=Parser::new(text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut values=Vec::new();
        for left in rows { for right in rows { for sep in ["\n","\r\n"] {
            let input=format!("{left}{sep}{right}");
            for _ in 0..2 {values.push(vm.send_bytecode_message(compiler.clone(),"functionNames:",vec![BytecodeValue::String(input.clone())]).unwrap());}
            for field in ["functionNamesSource","functionNamesValue"] {values.push(vm.bytecode_object_field(compiler.clone(),field).unwrap());}
        }}}
        snapshots.push(values);
    }
    assert_eq!(snapshots[0],snapshots[1]);
}

#[test]
fn compiler_unsupported_batches_preserve_refusals_and_cursor_position() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let start = source.find("    msg bytecodeUnsupportedTokens tokens:").unwrap();
    let reference = format!("{}{}", &source[..start],source[start..].replacen("            [cursor advanceUntil: \"\" prefix: \"ident \"];\n", "",1));
    let rows = ["", "ident self", "ident String", "ident unknown", "ident field", "ident length", "dot", "lparen", "rparen", "number 1", "string ident x", "\0", "ident 雪", "class", "ident Config\ndot\nident get\nlparen", "ident self\ndot\ndot", "ident x\ndot\nident field\ndot\nnumber 1", "ident x\ndot\nident field\ndot\nident next\nlparen"];
    let mut inputs = Vec::new();
    for left in rows { for right in rows { for sep in ["\n", "\r\n"] { inputs.push(format!("{left}{sep}{right}")); }}}
    inputs.push("lparen\nrparen\nnumber 1\nstring ignored\n".repeat(4000));
    let mut snapshots = Vec::new(); let mut costs = Vec::new();
    for text in [reference.as_str(), source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap(); typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut values = Vec::new(); let mut cost = 0;
        for (index,input) in inputs.iter().enumerate() {
            vm.instruction_steps=0; vm.execution_started_at=Instant::now();
            values.push(vm.send_bytecode_message(compiler.clone(),"bytecodeUnsupportedTokens:",vec![BytecodeValue::String(input.clone())]).unwrap());
            if index == inputs.len()-1 { cost=vm.instruction_steps; }
            let cursor=vm.bytecode_object_field(compiler.clone(),"tokenCursor").unwrap();
            values.push(vm.send_bytecode_message(cursor,"position",vec![]).unwrap());
        }
        snapshots.push(values); costs.push(cost);
    }
    assert_eq!(snapshots[0],snapshots[1]); assert!(costs[1]*10<costs[0],"{costs:?}");
}

#[test]
fn compiler_syntax_batches_preserve_diagnostics_and_cursor_position() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let batch = "            [cursor advanceUntil: \"fn\\nclass\\nprotocol\\nmsg\\nimport\\nvar\\nunterminated_string\" prefix: \"unexpected \"];\n";
    assert_eq!(source.matches(batch).count(), 1);
    let reference = source.replace(batch, "");
    let rows = ["", "ident fn", "string unexpected @", "number 1", "lbrace", "rbrace", "fn", "class", "protocol", "msg", "import", "var", "unterminated_string", "unexpected @", "unexpected ", "fn\nident main\nlparen\nrparen", "var\nident field\ncolon\nident String", "ident 雪", "\0", "while", "imported"];
    let mut inputs = Vec::new();
    for left in rows { for right in rows { for sep in ["\n", "\r\n"] { inputs.push(format!("{left}{sep}{right}")); }}}
    inputs.push("ident ignored\nlparen\nrparen\nnumber 1\n".repeat(4000));
    let mut snapshots = Vec::new();
    let mut costs = Vec::new();
    for text in [reference.as_str(), source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut values = Vec::new();
        let mut cost = 0;
        for (index,input) in inputs.iter().enumerate() {
            vm.instruction_steps=0; vm.execution_started_at=Instant::now();
            values.push(vm.send_bytecode_message(compiler.clone(),"syntaxDiagnostic:",vec![BytecodeValue::String(input.clone())]).unwrap());
            if index == inputs.len()-1 { cost=vm.instruction_steps; }
            let cursor=vm.bytecode_object_field(compiler.clone(),"tokenCursor").unwrap();
            values.push(vm.send_bytecode_message(cursor,"position",vec![]).unwrap());
        }
        snapshots.push(values); costs.push(cost);
    }
    assert_eq!(snapshots[0],snapshots[1]);
    assert!(costs[1]*10<costs[0],"{costs:?}");
}

#[test]
fn compiler_name_wrappers_preserve_membership_fallbacks_and_boundaries() {
    // Keep this historical wrapper comparison independent of row-view lookup;
    // compiler_name_view_tests exercises the production lookup and its bounds.
    let historical = compiler_name_view_tests::without_name_view(include_str!("../../../compiler/ooxc.oox"));
    let source = historical.as_str();
    let body = "let terminated = String.concat(entries, \"\\n\");\n        let record = String.concat(name, \"\\n\");\n        if String.startsWith(terminated, record) { return true; }\n        return String.contains(terminated, String.concat(\"\\n\", record));";
    let indented = body.replace("\n        ", "\n            ");
    assert_eq!(source.matches(body).count(), 1);
    assert_eq!(source.matches(&indented).count(), 1);
    let reference = source.replace(body, "return [self validationHasName: name records: String.concat(entries, \"\\n\")];")
        .replace(&indented, "return [self validationHasName: name records: String.concat(entries, \"\\n\")];");
    let mut outputs = Vec::new();
    let mut costs = Vec::new();
    for text in [&reference, source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut values = Vec::new();
        for entries in ["", "\n", "a", "a\n", "ab\na", "a\nab", "a\nb\n", "a\na\n", "a\r\nb\r\n", "a\rb\n", "\0\n雪\né", "\na\n\n", " a\na \n"] {
            for name in ["", "a", "ab", "b", "a\n", "a\r", "a\nb", "\0", "雪", "é", " a", "a "] {
                for selector in ["hasDeclaredName:records:", "hasInstructionName:records:"] {
                    values.push(vm.send_bytecode_message(compiler.clone(), selector, vec![BytecodeValue::String(name.into()), BytecodeValue::String(entries.into())]).unwrap());
                }
            }
        }
        let entries = format!("{}last", "alphabet\n".repeat(4096));
        let before = vm.instruction_steps;
        for _ in 0..32 {
            for name in ["alphabet", "last", "missing"] {
                for selector in ["hasDeclaredName:records:", "hasInstructionName:records:"] {
                    values.push(vm.send_bytecode_message(compiler.clone(), selector, vec![BytecodeValue::String(name.into()), BytecodeValue::String(entries.clone())]).unwrap());
                }
            }
        }
        costs.push(vm.instruction_steps - before);
        outputs.push(values);
    }
    assert_eq!(outputs[0], outputs[1]);
    assert!(costs[1] < costs[0], "wrapper costs: {costs:?}");
    eprintln!("name wrapper comparisons={} reference={} candidate={}", outputs[0].len(), costs[0], costs[1]);
}

pub(super) fn without_call_prefix_scan(source: &str) -> String {
    // Remove the bulk advance and its predecessor update together. The stop
    // list belongs to the compiler and can grow as new expressions are checked.
    let advance = source
        .lines()
        .find(|line| line.trim_start().starts_with("let skipped = [cursor advanceUntil: "))
        .expect("call validation prefix scan");
    let skip = format!(
        r#"{advance}
            if functionChecks {{
                if Number.isPositive(skipped) {{ previous = [cursor previous]; }}
            }}
"#
    );
    assert_eq!(source.matches(&skip).count(), 1);
    source.replace(&skip, "")
}

#[test]
fn compiler_call_prefix_scan_preserves_diagnostics_cursor_and_predecessors() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        let reference=without_call_prefix_scan(source);
        let mut snapshots=Vec::new();let mut costs=Vec::new();
        for text in [&reference,source] {
            let program=Parser::new(text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
            let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();let mut values=Vec::new();let mut cost=0;
            let mut cases = 0;
            let fixtures = [
                "",
                "fn target(value: Number) -> Number {return value;} fn main(){target(1);}",
                "fn target(value: Number) -> Number {return value;} fn main(){target(\"bad\"); Number.add(1);}",
                "fn main(){let value=true; Number.add(value,1); if 1 {} while \"x\" {} }",
                "class Holder {init {let value=1; String.isEmpty(value);} msg test {if true { Number.add(\"x\", 1); }}}",
                "fn main(){ Number.add(Number.add(1,2),3); Tool.named(1); }",
                "fn main(){ Unknown.member(); object.target(1); target(2); }",
                "fn main(){let result=Function.invokeAs(target,contract,1);}",
                "fn run() -> Result<Number, String> { let x = Result.err(1); let n = try x; return Result.ok(n); }",
            ];
            for input in fixtures {
                let tokens=vm.send_bytecode_message(compiler.clone(),"lex:",vec![BytecodeValue::String(input.into())]).unwrap();
                for static_checks in [false,true] {for function_checks in [false,true] {for conditions in [false,true] {for previous in ["","fn","dot"] {
                    vm.send_bytecode_message(compiler.clone(),"bytecodeCollectNames:",vec![tokens.clone()]).unwrap();
                    vm.set_bytecode_object_field(compiler.clone(),"unknownType",BytecodeValue::String(String::new())).unwrap();
                    vm.set_bytecode_object_field(compiler.clone(),"validationConditionError",BytecodeValue::String("keep".into())).unwrap();
                    vm.set_bytecode_object_field(compiler.clone(),"bytecodeValidateCallConditions",BytecodeValue::Bool(conditions)).unwrap();
                    vm.set_bytecode_object_field(compiler.clone(),"bytecodePreviousToken",BytecodeValue::String("retained".into())).unwrap();
                    cases += 1;
                    values.push(vm.send_bytecode_message(compiler.clone(),"bytecodeValidateCalls:source:static:functions:previous:",vec![tokens.clone(),tokens.clone(),BytecodeValue::Bool(static_checks),BytecodeValue::Bool(function_checks),BytecodeValue::String(previous.into())]).unwrap());
                    for field in ["unknownType","validationConditionError","bytecodePreviousToken","validationLocalScope","validationLocalInitializerNames"] {values.push(vm.bytecode_object_field(compiler.clone(),field).unwrap());}
                    let cursor=vm.bytecode_object_field(compiler.clone(),"tokenCursor").unwrap();values.push(vm.send_bytecode_message(cursor.clone(),"position",vec![]).unwrap());values.push(vm.send_bytecode_message(cursor,"remaining",vec![]).unwrap());
                }}}}
            }
            for tokens in ["semicolon\ndot\nident target\nlparen\nrparen\n", "\n\nfn\nident target\nlparen\nrparen\nlbrace\nrbrace\n", "string ident x\nident \n\0\n\r\n", "if\nbool true\nlbrace\nrbrace\n", "msg\ninit\nwhile\nbool false\nlbrace\nrbrace\n"] {
                vm.send_bytecode_message(compiler.clone(),"bytecodeCollectNames:",vec![BytecodeValue::String(tokens.into())]).unwrap();
                cases += 1;
                values.push(vm.send_bytecode_message(compiler.clone(),"bytecodeValidateCalls:source:static:functions:previous:",vec![BytecodeValue::String(tokens.into()),BytecodeValue::String(tokens.into()),BytecodeValue::Bool(true),BytecodeValue::Bool(true),BytecodeValue::String("fn".into())]).unwrap());
                for field in ["unknownType","validationConditionError","bytecodePreviousToken","validationLocalScope"] {values.push(vm.bytecode_object_field(compiler.clone(),field).unwrap());}
            }
            vm.set_bytecode_object_field(compiler.clone(),"bytecodeValidateCallConditions",BytecodeValue::Bool(true)).unwrap();vm.instruction_steps=0;
            let pressure="semicolon\nrparen\nlparen\n".repeat(2048);
            vm.send_bytecode_message(compiler,"bytecodeValidateCalls:source:static:functions:previous:",vec![BytecodeValue::String(pressure.clone()),BytecodeValue::String(pressure),BytecodeValue::Bool(true),BytecodeValue::Bool(true),BytecodeValue::String("".into())]).unwrap();cost+=vm.instruction_steps;
            snapshots.push((cases, values));costs.push(cost);
        }
        assert_eq!(snapshots[0],snapshots[1]);assert!(costs[1]*2<costs[0],"{costs:?}");eprintln!("call prefix cases={} reference={} candidate={}",snapshots[1].0,costs[0],costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_declaration_batches_preserve_raw_suffix_depth_and_reuse() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let source = include_str!("../../../compiler/ooxc.oox");
        let start = source.find("    msg skipBlock {").unwrap();
        let end = start + source[start..].find("    msg lower tokens:").unwrap();
        let old = r#"    msg skipBlock {
        self.skipDepth = 1;
        while Number.isPositive(self.skipDepth) {
            if String.isEmpty(self.cursor) {
                self.skipDepth = 0;
            } else {
                let token = String.firstLine(self.cursor);
                self.cursor = String.afterFirstLine(self.cursor);
                if String.equals(token, "lbrace") {
                    self.skipDepth = Number.add(self.skipDepth, 1);
                }
                if String.equals(token, "rbrace") {
                    self.skipDepth = Number.subtract(self.skipDepth, 1);
                }
            }
        }
    }

"#;
        let reference = format!("{}{}{}", &source[..start],old,&source[end..]);
        let pressure = format!("{}rbrace\nident tail\n", "ident filler\n".repeat(4096));
        let mut inputs = vec![String::new(), "\n".into(), "\n\n".into(), pressure.clone()];
        for first in ["", "lbrace", "rbrace", "brace", "rbrace_suffix", "ident rbrace", "string { }", "雪", "\0", "\r"] {
            for rest in ["", "rbrace", "lbrace\nrbrace\nrbrace", "lbrace\nident incomplete", "\nrbrace\n"] {
                for ending in ["", "\n", "\n\n", "\r\n", "\n雪\n", "\n\0\n", "\n\r"] {
                    inputs.push(format!("{first}\n{rest}{ending}"));
                }
            }
        }
        let mut snapshots=Vec::new(); let mut costs=Vec::new();
        for text in [&reference,source] {
            let program=Parser::new(text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
            let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
            let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let mut values=Vec::new();let mut cost=0;
            for input in &inputs {
                for (field,value) in [("cursor",BytecodeValue::String(input.clone())),("skipDepth",BytecodeValue::Number(77)),("unknownType",BytecodeValue::String("keep".into()))] {vm.set_bytecode_object_field(compiler.clone(),field,value).unwrap();}
                vm.instruction_steps=0;vm.execution_started_at=Instant::now();
                values.push(vm.send_bytecode_message(compiler.clone(),"skipBlock",vec![]).unwrap());
                if input==&pressure {cost=vm.instruction_steps;}
                for field in ["cursor","skipDepth","unknownType"] {values.push(vm.bytecode_object_field(compiler.clone(),field).unwrap());}
            }
            snapshots.push(values);costs.push(cost);
        }
        assert_eq!(snapshots[0],snapshots[1]);assert!(costs[1]*2<costs[0],"{costs:?}");
        eprintln!("declaration batch cases={} reference={} candidate={}",inputs.len(),costs[0],costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_statement_batches_preserve_joined_tokens_tail_and_diagnostics() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let source = include_str!("../../../compiler/ooxc.oox");
        let mut reference = source.to_owned();
        for stops in ["semicolon", "lbrace\\nrbrace"] {
            let batch = format!("            let begin = [cursor position];\n            let ordinary = [cursor takeUntil: \"{stops}\"];\n            if Number.isPositive(Number.subtract([cursor position], begin)) {{\n                [tokens append: ordinary];\n            }}\n");
            assert_eq!(reference.matches(&batch).count(), 1);
            reference = reference.replace(&batch, "");
        }
        let pressure = format!("if\ntrue\nlbrace\n{}rbrace\nelse\nlbrace\nrbrace\nident tail", "ident filler\n".repeat(4096));
        let mut inputs = vec![String::new(), pressure.clone(), "let\n\n\nsemicolon\nident tail".into(), "if\ntrue\nlbrace\nlbrace\nrbrace".into()];
        for a in ["", "lbrace", "rbrace", "semicolon", "brace", "lbrace_suffix", "ident lbrace", "string ;", "雪", "\0", "\r"] {
            for b in ["", "lbrace", "rbrace", "semicolon", "ident value", "rbrace_suffix"] {
                inputs.push(format!("if\ntrue\n{a}\n{b}\nlbrace\nrbrace\nelse\nlbrace\nrbrace\nident tail"));
                inputs.push(format!("let\nident value\n{a}\n{b}\nsemicolon\nident tail"));
            }
        }
        inputs.push("if\r\ntrue\r\nlbrace\r\n\r\nident value\r\nrbrace\r\nident tail\r".into());
        let mut snapshots = Vec::new(); let mut costs = Vec::new();
        for text in [&reference, source] {
            let program = Parser::new(text).unwrap().parse_program().unwrap();
            typecheck_program(&program).unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let mut values = Vec::new(); let mut cost = 0;
            for input in &inputs { for selector in ["bytecodeNextStatement:buffer:", "bytecodeNextBlockStatement:buffer:", "bytecodeNextSemicolonStatement:buffer:"] { for skip in [0,1,3] {
                let cursor = BytecodeValue::TokenCursor(Rc::new(RefCell::new(TokenCursorValue {tokens:input.lines().map(str::to_owned).collect(),cursor:0})));
                vm.send_bytecode_message(cursor.clone(), "advance:", vec![BytecodeValue::Number(skip)]).unwrap();
                let buffer = BytecodeValue::TokenBuffer(Rc::new(RefCell::new(TokenBufferValue {tokens:vec!["prefix".into()],cursor:0,bytes:6})));
                vm.set_bytecode_object_field(compiler.clone(), "bytecodeBlockError", BytecodeValue::String(String::new())).unwrap();
                vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
                values.push(vm.send_bytecode_message(compiler.clone(), selector, vec![cursor.clone(),buffer.clone()]).unwrap());
                if input == &pressure && selector == "bytecodeNextStatement:buffer:" && skip == 0 {cost=vm.instruction_steps;}
                values.push(vm.send_bytecode_message(buffer, "join", vec![]).unwrap());
                values.push(vm.send_bytecode_message(cursor.clone(), "position", vec![]).unwrap());
                values.push(vm.send_bytecode_message(cursor, "remaining", vec![]).unwrap());
                values.push(vm.bytecode_object_field(compiler.clone(), "bytecodeBlockError").unwrap());
            }}}
            snapshots.push(values); costs.push(cost);
        }
        assert_eq!(snapshots[0],snapshots[1]);
        assert!(costs[1]*2<costs[0],"{costs:?}");
        eprintln!("statement batch cases={} reference={} candidate={}",inputs.len()*9,costs[0],costs[1]);
    }).unwrap().join().unwrap();
}

pub(super) fn without_scope_batches(source: &str) -> String {
        let batch = r#"            let begin = [scopeCursor position];
            let ordinary = [scopeCursor takeUntil: "let\nlbrace\nrbrace"];
            if Number.isPositive(Number.subtract([scopeCursor position], begin)) {
                [scope append: ordinary];
            }
"#;
        assert_eq!(source.matches(batch).count(), 1);
        source.replace(batch, "")
            .replace("        let start = [scopeCursor position];\n", "")
            .replace("return Number.subtract([scopeCursor position], start);", "return [scope count];")
}

#[test]
fn compiler_scope_batches_preserve_capture_cursor_and_initializers() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let source = include_str!("../../../compiler/ooxc.oox");
        let reference = without_scope_batches(source);
        let pressure = format!("ident sample\nlparen\nrparen\nlbrace\n{}rbrace\nident after", "ident filler\n".repeat(2048));
        let mut inputs = vec![String::new(), pressure.clone(), "\n\n\r\n雪\n\0\n".into(), "ident sample\nlbrace\nlet\n".into(), "ident sample\nlbrace\nrbrace\nlet\nident after".into()];
        for text in [
            "fn sample(parameter: String) {let a = 1; let b = a;}",
            "fn sample() {let a = 1; if true {let a = false;} let b = a;}",
            "fn sample() {let a = Function.invokeAs(witness, handler, context);}",
            "fn sample() {let a = Function.invokeAsElse(witness, handler, fallback, context);}",
            "fn sample() {let a = Function.invoke(handler, context); while true {let b = \"value\";}}",
        ] {
            let program = Parser::new(source).unwrap().parse_program().unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let BytecodeValue::String(tokens) = vm.send_bytecode_message(compiler, "lex:", vec![BytecodeValue::String(text.into())]).unwrap() else {panic!("expected tokens")};
            inputs.push(tokens.clone());
            inputs.push(tokens.lines().map(|row|format!("{row}\r\n")).collect::<String>());
            for count in [1, 3, 7, 11] { inputs.push(tokens.lines().take(count).collect::<Vec<_>>().join("\n")); }
        }
        let mut snapshots = Vec::new();
        let mut costs = Vec::new();
        for text in [&reference, source] {
            let program = Parser::new(text).unwrap().parse_program().unwrap();
            typecheck_program(&program).unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let mut values = Vec::new();
            let mut cost = 0;
            for input in &inputs { for kind in ["fn", "msg", "init", "other"] { for skip in [0,1,3] {
                let cursor = BytecodeValue::TokenCursor(Rc::new(RefCell::new(TokenCursorValue {tokens:input.lines().map(str::to_owned).collect(),cursor:0})));
                vm.send_bytecode_message(cursor.clone(), "advance:", vec![BytecodeValue::Number(skip)]).unwrap();
                vm.instruction_steps = 0;
                vm.execution_started_at = Instant::now();
                values.push(vm.send_bytecode_message(compiler.clone(), "validationScopeTokenAt:cursor:", vec![BytecodeValue::String(kind.into()),cursor.clone()]).unwrap());
                if input == &pressure && kind == "fn" && skip == 0 { cost = vm.instruction_steps; }
                values.push(vm.send_bytecode_message(cursor.clone(), "position", vec![]).unwrap());
                values.push(vm.send_bytecode_message(cursor, "remaining", vec![]).unwrap());
                for field in ["validationLocalScope", "validationLocalTypeNames", "validationLocalInitializerNames"] { values.push(vm.bytecode_object_field(compiler.clone(), field).unwrap()); }
                for field in ["validationLocalTypes", "validationLocalInitializers"] {
                    let BytecodeValue::Json(object) = vm.bytecode_object_field(compiler.clone(), field).unwrap() else {panic!("expected JSON")};
                    values.push(BytecodeValue::Json(Rc::new(RefCell::new(object.borrow().clone()))));
                }
            }}}
            snapshots.push(values); costs.push(cost);
        }
        assert_eq!(snapshots[0], snapshots[1]);
        assert!(costs[1] * 2 < costs[0], "{costs:?}");
        eprintln!("scope batch cases={} reference={} candidate={}",inputs.len()*12,costs[0],costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_bulk_whitespace_matches_unicode_scan_oracle() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let candidate = include_str!("../../../compiler/ooxc.oox");
        let bulk = "            [cursor takeAsciiWhile: \" \\t\\r\\n\"];\n            while String.isWhitespace([cursor peek]) {\n                [cursor next];\n                [cursor takeAsciiWhile: \" \\t\\r\\n\"];\n            }";
        assert_eq!(candidate.matches(bulk).count(), 1);
        let reference = candidate.replace(bulk, "            while String.isWhitespace([cursor peek]) {\n                [cursor next];\n            }");
        let whitespace = [' ', '\t', '\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}'];
        let mut inputs = vec![String::new(), candidate.to_owned(), " \t\r\n".repeat(16384), "a \t\r\n".repeat(16390), "a(a){a;a;}".repeat(2048)];
        for a in whitespace {
            for b in whitespace {
                for tail in ["", "next", "\0tail", "\u{200b}tail", "\u{feff}tail", "import \"a.oox\";", "// comment\nfn main() {}"] {
                    inputs.push(format!(" \t{a}\r\n{b}  {tail}"));
                }
            }
        }
        let mut snapshots = Vec::new();
        let mut costs = Vec::new();
        for source in [&reference, candidate] {
            let program = Parser::new(source).unwrap().parse_program().unwrap();
            typecheck_program(&program).unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            vm.max_call_depth = 256;
            let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let mut values = Vec::new();
            let mut steps = 0;
            for input in &inputs {
                for projection in [false, true, false] {
                    vm.instruction_steps = 0;
                    vm.execution_started_at = Instant::now();
                    if projection {
                        let buffer = BytecodeValue::TokenBuffer(Rc::new(RefCell::new(TokenBufferValue { tokens: Vec::new(), cursor: 0, bytes: 0 })));
                        vm.send_bytecode_message(compiler.clone(), "lexImports:buffer:", vec![BytecodeValue::String(input.clone()), buffer.clone()]).unwrap();
                        values.push(vm.send_bytecode_message(buffer, "join", vec![]).unwrap());
                    } else {
                        values.push(vm.send_bytecode_message(compiler.clone(), "lex:", vec![BytecodeValue::String(input.clone())]).unwrap());
                    }
                    steps += vm.instruction_steps;
                    for field in ["lexing", "lexChunking", "lexImportProjection", "lexImportPath", "lexImportTerminator"] {
                        values.push(vm.bytecode_object_field(compiler.clone(), field).unwrap());
                    }
                }
            }
            snapshots.push(values);
            costs.push(steps);
        }
        assert_eq!(snapshots[0], snapshots[1]);
        assert!(costs[1] < costs[0], "{costs:?}");
        eprintln!("bulk whitespace runs={} reference={} bulk={}", inputs.len() * 3, costs[0], costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_bulk_lexemes_match_character_scan_oracle() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let candidate = include_str!("../../../compiler/ooxc.oox");
        let reference = candidate.replace(
            "        let word = String.concat(initial, [cursor takeAsciiWhile: \"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_0123456789\"]);",
            "        let word = initial;\n        while String.isIdentifierContinue([cursor peek]) {\n            word = String.concat(word, [cursor next]);\n        }",
        ).replace(
            "        let number = String.concat(initial, [cursor takeAsciiWhile: \"0123456789\"]);",
            "        let number = initial;\n        while String.isDigit([cursor peek]) {\n            number = String.concat(number, [cursor next]);\n        }",
        );
        assert_ne!(reference, candidate);
        let mut inputs = vec![String::new(), candidate.to_owned(), "a ".repeat(16390), "a".repeat(32768), "9".repeat(32768)];
        for prefix in ["", "import ", "let ", "// ignored\n", "\"string\" "] {
            for word in ["a", "_", "a_09Z", "import", "imported", "fn", "class", "true", "false", "0", "000123", "999999999999999999999999", "12a"] {
                for suffix in ["", " ", "\nnext", "\r\nnext", "\0tail", "é", "雪", "９", "->x", ".field", "//tail"] {
                    inputs.push(format!("{prefix}{word}{suffix}"));
                }
            }
        }
        let mut snapshots = Vec::new();
        let mut costs = Vec::new();
        for source in [&reference, candidate] {
            let program = Parser::new(source).unwrap().parse_program().unwrap();
            typecheck_program(&program).unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            vm.max_call_depth = 256;
            let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let mut values = Vec::new();
            let mut steps = 0;
            for input in &inputs {
                for projection in [false, true, false] {
                    vm.instruction_steps = 0;
                    vm.execution_started_at = Instant::now();
                    if projection {
                        let buffer = BytecodeValue::TokenBuffer(Rc::new(RefCell::new(TokenBufferValue { tokens: Vec::new(), cursor: 0, bytes: 0 })));
                        vm.send_bytecode_message(compiler.clone(), "lexImports:buffer:", vec![BytecodeValue::String(input.clone()), buffer.clone()]).unwrap();
                        values.push(vm.send_bytecode_message(buffer, "join", vec![]).unwrap());
                    } else {
                        values.push(vm.send_bytecode_message(compiler.clone(), "lex:", vec![BytecodeValue::String(input.clone())]).unwrap());
                    }
                    steps += vm.instruction_steps;
                    for field in ["lexing", "lexChunking", "lexImportProjection", "lexImportPath", "lexImportTerminator"] {
                        values.push(vm.bytecode_object_field(compiler.clone(), field).unwrap());
                    }
                }
            }
            snapshots.push(values);
            costs.push(steps);
        }
        assert_eq!(snapshots[0], snapshots[1]);
        assert!(costs[1] < costs[0], "{costs:?}");
        eprintln!("bulk lexeme runs={} reference={} bulk={}", inputs.len() * 3, costs[0], costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_scope_and_parameter_presence_match_name_scan_oracle() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let candidate = include_str!("../../../compiler/ooxc.oox");
        let reference = candidate
            .replace("if [self.bytecodeFunctionParameterTokens has: targetName] {", "if [self validationHasName: targetName records: self.bytecodeFunctionParameterKeys] {")
            .replace("if [self.bytecodeFunctionParameterTokens has: name] {", "if [self validationHasName: name records: self.bytecodeFunctionParameterKeys] {")
            .replace("if [self.validationLocalInitializers has: name] {", "if [self validationHasName: name records: self.validationLocalInitializerNames] {");
        assert_ne!(reference, candidate);
        let mut hosts = Vec::new();
        for source in [&reference, candidate] {
            let program = Parser::new(source).unwrap().parse_program().unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            vm.max_call_depth = 256;
            let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            hosts.push((vm, compiler));
        }
        let mut costs = [0, 0];
        let mut observations = 0;
        for generation in 0..3 {
            let mut source = String::new();
            for i in 0..64 {
                source.push_str(&format!("fn name{i}(value: &String) -> String {{ let local{i} = {generation}; let prefix{i} = \"text\"; if true {{ let local{i} = false; }} return value; }}\n"));
            }
            source.push_str("fn empty() {} fn name1(other: Number) {}\n");
            let mut snapshots = Vec::new();
            for (side, (vm, compiler)) in hosts.iter_mut().enumerate() {
                vm.instruction_steps = 0;
                vm.execution_started_at = Instant::now();
                let tokens = vm.send_bytecode_message(compiler.clone(), "lex:", vec![BytecodeValue::String(source.clone())]).unwrap();
                let start = vm.instruction_steps;
                let mut values = Vec::new();
                for round in 0..3 {
                    for name in (0..72).map(|i| format!("name{i}")).chain(["empty", "missing", "name", "name1x", "a\nb", "a\rb"].into_iter().map(str::to_owned)) {
                        values.push(vm.send_bytecode_message(compiler.clone(), "bytecodeFunctionParameterTokensFor:name:", vec![tokens.clone(), BytecodeValue::String(name)]).unwrap());
                    }
                    if round == 0 {
                        vm.send_bytecode_message(compiler.clone(), "validationScopeAt:tokens:", vec![BytecodeValue::String("fn".into()), tokens.clone()]).unwrap();
                        for field in ["validationLocalScope", "validationLocalInitializerNames", "bytecodeFunctionParameterKeys"] {
                            values.push(vm.bytecode_object_field(compiler.clone(), field).unwrap());
                        }
                        for name in ["local0", "prefix0", "value", "absent"] {
                            values.push(vm.send_bytecode_message(compiler.clone(), "localLiteralType:tokens:", vec![BytecodeValue::String(name.into()), tokens.clone()]).unwrap());
                        }
                    }
                }
                costs[side] += vm.instruction_steps - start;
                snapshots.push(values);
            }
            assert_eq!(snapshots[0], snapshots[1], "generation {generation}");
            observations += snapshots[0].len();
        }
        assert!(costs[1] < costs[0], "{costs:?}");
        eprintln!("scope/parameter presence observations={observations} reference={} indexed={}", costs[0], costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_local_type_presence_preserves_empty_cache_misses_and_reuse() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let mut program=Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        let helpers=r#"
class LocalTypeReference {
 msg lookup name: &String compiler compiler: &OxCompiler source source: &String -> String {
  if String.isEmpty(compiler.validationLocalScope) { return [compiler localLiteralTypeUncached: name tokens: source]; }
  if [compiler validationHasName: name records: compiler.validationLocalTypeNames] { return String.afterFirstLine([compiler.validationLocalTypes string: name]); }
  compiler.validationLocalTypeNames=String.concat(compiler.validationLocalTypeNames,String.concat(name,"\n"));
  [compiler.validationLocalTypes setString: name value: "cached\n"];
  let inferred=[compiler localLiteralTypeIndexed: name tokens: source];
  [compiler.validationLocalTypes setString: name value: String.concat("cached\n",inferred)];return String.concat(inferred,"");
 }
}
fn setup(compiler: &OxCompiler, scope: &String) {compiler.validationLocalScope=String.concat(scope,"");compiler.validationLocalTypes=Json.object();compiler.validationLocalTypeNames="";compiler.validationLocalInitializerNames="";compiler.validationLocalInitializers=Json.object();compiler.validationNullaryReturns=true;compiler.bytecodeClassNames="Thing\n雪\n";}
fn seed(compiler: &OxCompiler, name: &String, valueType: &String) {compiler.validationLocalTypeNames=String.concat(compiler.validationLocalTypeNames,String.concat(name,"\n"));[compiler.validationLocalTypes setString: name value: String.concat("cached\n",valueType)];}
fn main() {}
"#;
        program.items.extend(Parser::new(helpers).unwrap().parse_program().unwrap().items);
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();vm.max_call_depth=256;
        let reference=vm.construct_bytecode_object("LocalTypeReference",vec![]).unwrap();let mut compilers=Vec::new();for _ in 0..2{compilers.push(vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap());}
        let mut observations=0;let mut costs=[0,0];
        for scope in ["","ident value\ncolon\namp\nident Number\nlbrace\nrbrace","lbrace\nrbrace"] {
            for generation in 0..2 {
                for side in 0..2 {
                    vm.instruction_steps=0;vm.execution_started_at=Instant::now();vm.call("setup",vec![compilers[side].clone(),BytecodeValue::String(scope.into())]).unwrap();
                    for i in 0..64 {vm.call("seed",vec![compilers[side].clone(),BytecodeValue::String(format!("local{i}")),BytecodeValue::String(if i%3==0{""}else if generation==0{"String"}else{"Bool"}.into())]).unwrap();}
                    for (name,value) in [("Thing",""),("雪","Number"),("é","String"),("é","Bool"),("a\0b","Json")] {vm.call("seed",vec![compilers[side].clone(),BytecodeValue::String(name.into()),BytecodeValue::String(value.into())]).unwrap();}
                }
                for round in 0..3 {for name in (0..80).map(|i|format!("local{i}")).chain(["value","missing","Thing","雪","é","é","a\0b","a"].into_iter().map(str::to_owned)) {
                    let mut snapshots=Vec::new();for side in 0..2{let start=vm.instruction_steps;let value=if side==0 {vm.send_bytecode_message(reference.clone(),"lookup:compiler:source:",vec![BytecodeValue::String(name.clone()),compilers[side].clone(),BytecodeValue::String("".into())]).unwrap()}else{vm.send_bytecode_message(compilers[side].clone(),"localLiteralType:tokens:",vec![BytecodeValue::String(name.clone()),BytecodeValue::String("".into())]).unwrap()};if !scope.is_empty()&&round>0 {costs[side]+=vm.instruction_steps-start;}snapshots.push(value);}assert_eq!(snapshots[0],snapshots[1],"scope={scope} generation={generation} round={round} name={name:?}");observations+=1;
                }}
                assert_eq!(vm.bytecode_object_field(compilers[0].clone(),"validationLocalTypeNames").unwrap(),vm.bytecode_object_field(compilers[1].clone(),"validationLocalTypeNames").unwrap());
            }
        }
        assert!(costs[1]<costs[0],"{costs:?}");eprintln!("local type presence observations={observations} reference={} indexed={}",costs[0],costs[1]);
    }).unwrap().join().unwrap();
}
