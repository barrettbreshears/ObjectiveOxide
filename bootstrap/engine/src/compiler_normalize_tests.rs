use super::*;

#[test]
fn compiler_flow_normalization_native_preserves_unusual_rows() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");
        let method=|name:&str| {
            let start=source.find(&format!("    msg {name} ")).unwrap();
            let end=start+source[start..].find("\n    msg ").unwrap();
            source[start..end].to_owned()
        };
        let member=method("has").replace("msg has name: &String entries entries: &String","fn member(name: &String, entries: &String)");
        let slow=method("meet").replace("msg meet left: &String right right: &String","fn slow(left: &String, right: &String, order: &String)")
            .replace("self.order","order").replace("[self has: name entries: left]","member(name,left)").replace("[self has: name entries: right]","member(name,right)");
        let fast=method("normalize").replace("msg normalize state: &String","fn fast(state: &String, order: &String)")
            .replace("self.order","order").replace("[self meet: state right: order]","slow(state,order,order)")
            .replace("[self not: [rows isEmpty]]", "inverse([rows isEmpty])")
            .replace("[self has: name entries: state]","member(name,state)").replace("[self has: name entries: order]","member(name,order)");
        let rows=["","\n","a","a\n","a\nb\n","b\na\na\n","a\r\nb\n","a\rb\n","a\n\nb\n","é\n雪\n","a\0b\n","\0\n"," a\n","a \n"];
        let mut main=String::from("fn main() {");
        for order in rows {for state in rows {
            main.push_str(&format!("verify({},{});",serde_json::to_string(state).unwrap(),serde_json::to_string(order).unwrap()));
        }}
        let long=(0..520).map(|i|format!("n{i}\n")).collect::<String>();
        for state in [long.clone(), format!("{}\n{}\n", "x".repeat(130), "n1"), format!("{}\n\n", "n1\n".repeat(50)), format!("{}last", "n1\n".repeat(50))] {
            for order in ["n1\nn519\n", "n1\n\n", "missing\n"] {
                main.push_str(&format!("verify({},{});",serde_json::to_string(&state).unwrap(),serde_json::to_string(order).unwrap()));
            }
        }
        main.push_str("let pool = Json.array(); let i = 0; while Number.isPositive(Number.subtract(1022, i)) { let value = Json.object(); [pool appendJson: value]; i = Number.add(i, 1); } verify(\"a\\n\", \"a\\n\"); println(\"normalization 196 passed\");}");
        let text=format!("fn inverse(value: Bool) -> Bool {{ if value {{ return false; }} return true; }}\n{member}\n{slow}\n{fast}\nfn verify(state: &String, order: &String) {{let expected=slow(state,order,order);let actual=fast(state,order);if String.equals(expected,actual) {{}} else {{Runtime.fail(\"normalization mismatch\");}}}}\n{main}");
        let program=Parser::new(&text).unwrap().parse_program().unwrap();
        let summary=compiler_bytecode_summary(&program);
        let bytecode=format!("oox-bytecode 1\nmodule normalization.oox\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        let backend=crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let object=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(object,"lower:",vec![BytecodeValue::String(bytecode)]).unwrap() else {panic!("expected C")};
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        let directory=env::temp_dir().join(format!("oxide-normalization-{}-{}",std::process::id(),now_epoch_ms()));
        fs::create_dir(&directory).unwrap();
        let path=directory.join("test.c");let binary=directory.join("test");fs::write(&path,code).unwrap();
        for sanitized in [false,true] {
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"}else{"-O2"}]);
            if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let output=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();
            assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
            let output=std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());
            assert_eq!(String::from_utf8(output.stdout).unwrap(),"normalization 196 passed\n");
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_flow_normalization_matches_intersection_for_arbitrary_rows() {
    let source=include_str!("../../../compiler/ooxc.oox");
    compiler_typecheck_for_host(source).unwrap();
    let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(source).unwrap().parse_program().unwrap()),HashMap::new()).unwrap();
    let flow=vm.construct_bytecode_object("CompilerLocalFlow",vec![]).unwrap();
    let rows=["","\n","a","a\n","a\nb\n","b\na\na\n","a\r\nb\n","a\rb\n","a\n\nb\n","é\n雪\n","a\0b\n","\0\n"," a\n","a \n"];
    for order in rows {
        vm.set_bytecode_object_field(flow.clone(),"order",BytecodeValue::String(order.into())).unwrap();
        for state in rows {
            let expected=vm.send_bytecode_message(flow.clone(),"meet:right:",vec![BytecodeValue::String(state.into()),BytecodeValue::String(order.into())]).unwrap();
            let actual=vm.send_bytecode_message(flow.clone(),"normalize:",vec![BytecodeValue::String(state.into())]).unwrap();
            assert_eq!(actual,expected,"order={order:?} state={state:?}");
        }
    }
}
