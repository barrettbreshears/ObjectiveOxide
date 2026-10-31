use super::*;

#[test]
fn token_cursor_prefix_scan_and_previous_agree_across_runtimes() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let mut text=String::from(r#"fn seek(rows: &String, stops: &String, prefix: &String) -> String {
            let cursor=TokenCursor.new(rows); let out=TokenBuffer.new();
            [out append: [cursor previous]];
            [out append: Number.toString([cursor advance: 1])]; [out append: [cursor previous]];
            [cursor tokenAt: 2]; [cursor prefix: 2]; [out append: [cursor previous]];
            [out append: Number.toString([cursor advanceUntil: stops prefix: prefix])];
            [out append: [cursor previous]]; [out append: Number.toString([cursor position])]; [out append: [cursor peek]];
            [out append: Number.toString([cursor advanceUntil: stops prefix: prefix])]; [out append: [cursor previous]];
            [cursor next]; [out append: [cursor previous]];
            [out append: [cursor takeUntil: stops]]; [out append: [cursor previous]];
            [out append: Number.toString([cursor position])]; [out append: [cursor remaining]];
            return [out join];
        } fn main() {"#);
        let mut expected=Vec::new();
        for rows in ["","a","a\nb\n","a\r\nb\r\nlast\r","\na\n\nstop\n","fn\nident x\nlbrace\nrbrace\n","雪\n\0\n雪尾\n","lparen\nident x\nrparen\nstop\n"] { for stops in ["","\n","stop\nfn\n","lbrace\r\nrbrace\r\n"] { for prefix in ["","ident ","雪","\0","nomatch"] {
            let literal=|s:&str|serde_json::to_string(s).unwrap().replace("\\u0000","\0");
            text.push_str(&format!("println(seek({},{},{}));",literal(rows),literal(stops),literal(prefix)));
            let tokens=rows.lines().collect::<Vec<_>>();let stop_rows=stops.lines().collect::<Vec<_>>();let mut pos=usize::from(!tokens.is_empty());
            let previous=|p:usize|if p==0 {""} else {tokens[p-1]};
            let mut values=vec![String::new(),pos.to_string(),previous(pos).into(),previous(pos).into()];
            let before=pos;while pos<tokens.len()&&!tokens[pos].starts_with(prefix)&&!stop_rows.contains(&tokens[pos]){pos+=1;}
            values.extend([(pos-before).to_string(),previous(pos).into(),pos.to_string(),tokens.get(pos).unwrap_or(&"").to_string(),"0".into(),previous(pos).into()]);
            pos=(pos+1).min(tokens.len());values.push(previous(pos).into());let before=pos;
            while pos<tokens.len()&&!stop_rows.contains(&tokens[pos]) {pos+=1;}
            values.extend([tokens[before..pos].join("\n"),previous(pos).into(),pos.to_string(),tokens[pos..].join("\n")]);expected.push(values.join("\n"));
        }}}text.push('}');
        let program=Parser::new(&text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
        let mut runtime=Runtime::new(&program);runtime.run_main().unwrap();assert_eq!(runtime.output,expected);
        let module=format!("oox-bytecode 1\nmodule prefix.oox\n{}",compiler_bytecode_summary(&program).lines().skip(1).collect::<Vec<_>>().join("\n"));
        assert_eq!(execute_bytecode_for_host(&module).unwrap(),expected);
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut scalar=crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();scalar.items.retain(|i|!matches!(i,Item::Function(f) if f.name=="main"));
        scalar.items.extend(Parser::new("fn main(){let vm=ScalarVm limit: 1000000;println([vm execute: Config.get(\"test.module\")]);}").unwrap().parse_program().unwrap().items);typecheck_program(&scalar).unwrap();
        let settings=HashMap::from([("test.module".into(),module.clone())]);let wanted=vec![expected.join("\n")+"\n"];
        let mut runtime=Runtime::with_options(&scalar,RuntimeOptions{settings:settings.clone(),..RuntimeOptions::default()});runtime.run_main().unwrap();assert_eq!(runtime.output,wanted);
        assert_eq!(execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&scalar),settings).unwrap(),wanted);
        let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();let backend=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(backend,"lower:",vec![BytecodeValue::String(module)]).unwrap() else {panic!("expected C")};assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        let directory=env::temp_dir().join(format!("oxide-prefix-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();let path=directory.join("test.c");let binary=directory.join("test");fs::write(&path,code).unwrap();
        for sanitized in [false,true] {
            let mut cc=Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"}else{"-O2"}]);if sanitized{cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let output=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
            let output=Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(),expected.join("\n")+"\n");
        }
        for expression in ["[cursor advanceUntil: 1 prefix: \"x\"]","[cursor advanceUntil: \"\" prefix: 1]","[cursor previous: 1]"] {assert!(compiler_typecheck_for_host(&format!("fn main(){{let cursor=TokenCursor.new(\"a\");{expression};}}")).is_err());}
        let state=Rc::new(RefCell::new(TokenCursorValue{tokens:vec!["a".into(),"b".into()],cursor:1}));
        let cursor=BytecodeValue::TokenCursor(state.clone());
        for (selector,args) in [
            ("advanceUntil:prefix:",vec![BytecodeValue::Number(1),BytecodeValue::String("b".into())]),
            ("advanceUntil:prefix:",vec![BytecodeValue::String("".into()),BytecodeValue::Number(1)]),
            ("advanceUntil:prefix:",vec![BytecodeValue::String("".into())]),
            ("previous",vec![BytecodeValue::Number(1)]),
        ] {
            assert!(vm.send_bytecode_message(cursor.clone(),selector,args).is_err());
            assert_eq!(state.borrow().cursor,1);
            assert_eq!(vm.send_bytecode_message(cursor.clone(),"previous",vec![]).unwrap(),BytecodeValue::String("a".into()));
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn token_cursor_stop_rows_source_bytecode_scalar_and_native_agree() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        for taking in [false, true] {
        let rows = ["", "a", "a\nb\n", "\na\n\nb\n", "a\r\nb\r\nlast\r", "雪\né\n\0\n", "ident let\nlet\nlbrace\nrbrace\n", "x\nx\nstop\nx\n"];
        let stops = ["", "\n", "a\nb\n", "last\r", "雪\n\0\n", "let\nlbrace\nrbrace\n", "stop\nstop\n", "a\r\nb\r\n"];
        let mut text = String::from(r#"fn seek(rows: &String, stops: &String) -> String {
            let cursor = TokenCursor.new(rows); let out = TokenBuffer.new();
            [out append: Number.toString([cursor advanceUntil: stops])];
            [out append: Number.toString([cursor position])]; [out append: [cursor peek]];
            [out append: [cursor remaining]]; [out append: Number.toString([cursor advanceUntil: stops])];
            [cursor next]; [out append: Number.toString([cursor advanceUntil: stops])];
            [out append: Number.toString([cursor position])]; [out append: [cursor remaining]];
            return [out join];
        } fn main() {"#);
        if taking {
            text = text.replace("Number.toString([cursor advanceUntil: stops])", "[cursor takeUntil: stops]");
        }
        let mut expected = Vec::new();
        for rows in rows { for stops in stops {
            text.push_str(&format!("println(seek({},{}));", serde_json::to_string(rows).unwrap().replace("\\u0000", "\0"), serde_json::to_string(stops).unwrap().replace("\\u0000", "\0")));
            let tokens = rows.lines().collect::<Vec<_>>(); let stop_rows = stops.lines().collect::<Vec<_>>(); let mut pos = 0;
            while pos < tokens.len() && !stop_rows.contains(&tokens[pos]) {pos += 1;}
            let remaining = |p:usize| tokens[p..].join("\n");
            let mut result = vec![if taking {tokens[..pos].join("\n")} else {pos.to_string()},pos.to_string(),tokens.get(pos).unwrap_or(&"").to_string(),remaining(pos),if taking {String::new()} else {"0".into()}];
            pos = (pos+1).min(tokens.len()); let before = pos;
            while pos < tokens.len() && !stop_rows.contains(&tokens[pos]) {pos += 1;}
            result.extend([if taking {tokens[before..pos].join("\n")} else {(pos-before).to_string()},pos.to_string(),remaining(pos)]);
            expected.push(result.join("\n"));
        }} text.push('}');
        let program = Parser::new(&text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
        let mut source = Runtime::new(&program);source.run_main().unwrap();assert_eq!(source.output,expected);
        let summary=compiler_bytecode_summary(&program);
        let module=format!("oox-bytecode 1\nmodule seek.oox\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        assert_eq!(execute_bytecode_for_host(&module).unwrap(),expected);
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut scalar=crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
        scalar.items.retain(|item|!matches!(item,Item::Function(f) if f.name=="main"));
        scalar.items.extend(Parser::new("fn main() {let vm=ScalarVm limit: 1000000;println([vm execute: Config.get(\"test.module\")]);}").unwrap().parse_program().unwrap().items);
        typecheck_program(&scalar).unwrap();
        let settings=HashMap::from([("test.module".into(),module.clone())]);
        let output=execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&scalar),settings.clone()).unwrap();
        assert_eq!(output,vec![expected.join("\n")+"\n"]);
        let mut source=Runtime::with_options(&scalar,RuntimeOptions{settings,..RuntimeOptions::default()});source.run_main().unwrap();assert_eq!(source.output,output);
        let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let backend=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(backend,"lower:",vec![BytecodeValue::String(module)]).unwrap() else {panic!("expected C")};
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        let directory=env::temp_dir().join(format!("oxide-token-seek-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        let path=directory.join("test.c");let binary=directory.join("test");fs::write(&path,code).unwrap();
        for sanitized in [false,true] {
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"}else{"-O2"}]);
            if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let output=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
            let output=std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(),expected.join("\n")+"\n");
        }
        for expression in ["[cursor advanceUntil: 1]", "[cursor advanceUntil]"] {
            let expression = if taking {expression.replace("advanceUntil", "takeUntil")} else {expression.to_owned()};
            assert!(compiler_typecheck_for_host(&format!("fn main() {{let cursor=TokenCursor.new(\"a\");{expression};}}")).is_err());
        }
        fs::remove_dir_all(directory).unwrap();
        }
    }).unwrap().join().unwrap();
}
