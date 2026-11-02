use super::*;

// Keep older optimization tests anchored to their own historical boundary.
pub(super) fn historical_operation_membership(source: &str) -> String {
    let mut source = source.to_owned();
    let patches: Vec<(String, String)> = serde_json::from_str(include_str!("compiler_flow_operation_index_candidate.json")).unwrap();
    for (before, after) in patches.iter().rev() {
        if source.contains(after) { source = source.replace(after, before); }
        assert_eq!(source.matches(before).count(), 1);
    }
    source
}

fn versions() -> [String; 2] {
    let mut source = include_str!("../../../compiler/ooxc.oox").to_owned();
    let patches: Vec<(String, String)> = serde_json::from_str(include_str!("compiler_flow_operation_index_candidate.json")).unwrap();
    for (before, after) in patches.iter().rev() {
        if source.contains(after) { source = source.replace(after, before); }
        assert_eq!(source.matches(before).count(), 1);
    }
    let mut candidate = source.clone();
    for (before, after) in patches { candidate = candidate.replace(&before, &after); }
    [source, candidate]
}

fn cases() -> Vec<String> {
    let mut cases = vec![String::new(), "push_number 0\n".repeat(4096), "push_number 0\n".repeat(4097)];
    for operation in ["load_local", "send_local", "store_local", "label", "jump", "return_value", "return_unit", "jump_if_false", "jump_if_true", "jump_if_", "load_localx", "send", "load_const", "", "雪", "\0", "jump_if_\0"] {
        for prefix in ["", " ", "\t", "\r", "\u{2003}"] { for gap in [" ", "\t", "\u{2003}"] {
            cases.push(format!("store_local a\n{prefix}{operation}{gap}b\nlabel b\nload_local a\n"));
        }}
    }
    cases.extend(["jump missing\nlabel a\nlabel a\n".into(), "label a\njump a\n".into(), "return_unit\nload_local b\n".into()]);
    for length in [127,128,129,255,256,257,1024,8192] {
        for prefix in ["ordinary_", "jump_if_"] {
            cases.push(format!("{}{} b\nlabel b\n",prefix,"x".repeat(length)));
        }
    }
    cases
}

#[test]
fn compiler_flow_operation_index_preserves_graphs_and_refusals() {
    let cases = cases(); let mut snapshots = Vec::new(); let mut costs = Vec::new();
    for source in versions() {
        let program = Parser::new(&source).unwrap().parse_program().unwrap(); typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap(); let mut results = Vec::new();
        for (index, body) in cases.iter().enumerate() { for project in [false, true] { for bits in [false, true] {
            vm.set_bytecode_object_field(flow.clone(), "preferBits", BytecodeValue::Bool(bits)).unwrap();
            vm.instruction_steps=0; vm.execution_started_at=Instant::now();
            results.push(vm.send_bytecode_message(flow.clone(), "checkBody:initial:names:project:", vec![BytecodeValue::String(body.clone()), BytecodeValue::String("a\n".into()), BytecodeValue::String("a\nb\n".into()), BytecodeValue::Bool(project)]).unwrap());
            if index==1 && project && !bits { costs.push(vm.instruction_steps); }
            for field in ["operations", "operands", "labels", "states", "seen"] {
                let BytecodeValue::Json(value)=vm.bytecode_object_field(flow.clone(),field).unwrap() else {panic!("expected map")};
                results.push(BytecodeValue::Json(Rc::new(RefCell::new(value.borrow().clone()))));
            }
            for field in ["count", "updates", "labelNames", "error"] {results.push(vm.bytecode_object_field(flow.clone(),field).unwrap());}
        }}}
        snapshots.push(results);
    }
    assert_eq!(snapshots[0],snapshots[1]); assert!(costs[1]<costs[0],"{costs:?}");
    eprintln!("operation-index graph comparisons={} pressure={costs:?}",cases.len()*4);
}

#[test]
fn compiler_flow_operation_index_native_profiles() {
    let versions=versions();
    let flow=|source:&str|source[source.find("class CompilerLocalFlow {").unwrap()..source.find("class OxCompiler:").unwrap()].to_owned();
    let reference=flow(&versions[0]); let indexed=flow(&versions[1]).replace("class CompilerLocalFlow {","class IndexedFlow {");
    let inputs=cases();
    let data=inputs.iter().map(|body|serde_json::json!({"body":body}).to_string()).collect::<Vec<_>>().join("\n");
    let mut driver=String::from("fn main() {let reference=CompilerLocalFlow; let candidate=IndexedFlow; let inputs=TokenCursor.new(File.read(Config.get(\"cases\"))); while true {if [inputs isEmpty] {println(\"ok\");return;} let record=Json.parse([inputs next]);let body=[record string: \"body\"];");
    for selector in ["check","checkCompact"] {
        driver.push_str(&format!("let a=[reference {selector}: body initial: \"a\\n\" names: \"a\\nb\\n\"]; let b=[candidate {selector}: body initial: \"a\\n\" names: \"a\\nb\\n\"]; if String.equals(a,b) {{}} else {{Runtime.fail(\"flow diagnostic changed\");}}"));
        for field in ["operations","operands","labels","states","seen"] {driver.push_str(&format!("if String.equals([reference.{field} encode],[candidate.{field} encode]) {{}} else {{Runtime.fail(\"flow graph changed\");}}"));}
    }
    driver.push_str("}}");
    let program=Parser::new(&format!("{reference}\n{indexed}\n{driver}")).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
    let summary=compiler_bytecode_summary(&program); let summary=format!("oox-bytecode 1\nmodule flow-index.oox\ncapability filesystem\ncapability configuration\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
    let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();let emitter=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
    let BytecodeValue::String(code)=vm.send_bytecode_message(emitter,"lower:",vec![BytecodeValue::String(summary)]).unwrap() else {panic!("expected C")};assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
    let dir=env::temp_dir().join(format!("oxide-flow-operation-index-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();fs::write(dir.join("test.c"),code).unwrap();fs::write(dir.join("input"),data).unwrap();
    for sanitized in [false,true] {
        let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all"]);}
        let built=cc.arg(dir.join("test.c")).arg("-o").arg(dir.join("test")).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
        let result=std::process::Command::new(dir.join("test")).args(["--resource-profile","compiler","--config","cases","input","--source","input"]).arg(dir.join("input")).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());assert_eq!(result.stdout,b"ok\n");
        eprintln!("operation-index native sanitized={sanitized} comparisons={}",inputs.len()*2);
    }
    fs::remove_dir_all(dir).unwrap();
}
