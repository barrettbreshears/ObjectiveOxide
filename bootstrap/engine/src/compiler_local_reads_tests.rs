use super::*;

#[test]
fn compiler_frame_name_index_preserves_boundaries() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let start = source.find("    msg checkLinkedLocalNames body:").unwrap();
    let end = start + source[start..].find("    msg bytecodeDebugMetadata").unwrap();
    let mut reference = source.to_owned();
    reference.replace_range(start..end, include_str!("compiler_frame_names_reference.txt"));
    let inputs = frame_name_inputs();
    let mut results = Vec::new();
    for text in [reference.as_str(), source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut values = Vec::new();
        for body in &inputs {
            vm.instruction_steps = 0;
            vm.execution_started_at = Instant::now();
            values.push(vm.send_bytecode_message(compiler.clone(), "checkLinkedLocalNames:",vec![BytecodeValue::String(body.clone())]).unwrap());
        }
        results.push(values);
    }
    for (index, (reference, candidate)) in results[0].iter().zip(&results[1]).enumerate() { assert_eq!(reference,candidate,"case {index}: {:?}",inputs[index]); }
    eprintln!("frame index comparisons={}",inputs.len());
}

fn frame_name_inputs() -> Vec<String> {
    let mut inputs = Vec::new();
    for (head, close) in [("fn main", "end"), ("msg Box read", "end_msg"), ("init", "end_init")] {
        for name in ["", "x", "self", "雪", "a\0b"] {
            for op in ["param", "store_local", "store_localx", " param", "\tstore_local", "\u{2003}store_local"] {
                inputs.push(format!("{head}\n{op} {name}\nload_local {name}\n{close}\n"));
                inputs.push(format!("{head}\nload_local {name}\n{op} {name}\n"));
            }
        }
    }
    for length in [127,128,129] {
        let name = "a".repeat(length);
        inputs.push(format!("fn main\nstore_local {name}\nload_local {name}\nload_local missing\nend\n"));
    }
    for count in [511,512,513,514] {
        let names = (0..count).map(|i| format!("store_local n{i}\n")).collect::<String>();
        inputs.push(format!("fn main\n{names}load_local n{}\nload_local missing\nend\n",count-1));
    }
    for count in [4095,4096,4097] { inputs.push(format!("fn main\n{}end\n", "push_number 0\n".repeat(count))); }
    inputs
}

#[test]
fn compiler_frame_name_index_native_profiles_match_frozen_reference() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source = include_str!("../../../compiler/ooxc.oox");
        fn method(source: &str, signature: &str) -> String {
            let start = source.find(signature).unwrap();
            let end = start + source[start..].find("\n    }\n").unwrap() + 7;
            source[start..end].to_owned()
        }
        let flow_start = source.find("class CompilerLocalFlow {").unwrap();
        let flow_end = source.find("class OxCompiler:").unwrap();
        let flow = &source[flow_start..flow_end];
        let previous_flow = flow.replace("class CompilerLocalFlow {", "class ReferenceFlow {")
            .replace("Number.subtract(8, self.count)", "Number.subtract(32, self.count)")
            .replace("String.isEmpty([names tokenAt: 0])", "String.isEmpty([names tokenAt: 3])");
        let reference = include_str!("compiler_frame_names_reference.txt").replace("msg checkLinkedLocalNames body:", "msg referenceNames body:")
            .replace("let flow = CompilerLocalFlow;", "let flow = ReferenceFlow;");
        let checker = format!("class NameChecker {{\n    var sourceDiagnostics: Bool;\n    init {{ self.sourceDiagnostics = false; }}\n{}\n{}\n{}\n{}\n{}\n{}\n}}\n", reference,
            method(source,"    msg checkLinkedLocalNames body:"),
            method(source,"    msg packagePlanHasLine cursor:"),
            method(source,"    msg packagePlanWord cursor:"),
            method(source,"    msg hasDeclaredName name:"),
            method(source,"    msg not: Bool"));
        let driver = "fn main() { let checker = NameChecker; let body = File.read(Config.get(\"case\")); let current = [checker checkLinkedLocalNames: body]; let previous = [checker referenceNames: body]; println(String.equals(current, previous)); }";
        let program = Parser::new(&format!("{flow}\n{previous_flow}\n{checker}\n{driver}")).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let summary = compiler_bytecode_summary(&program);
        let bytecode = format!("oox-bytecode 1\nmodule frame-names.oox\ncapability filesystem\ncapability configuration\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let emitter = vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code) = vm.send_bytecode_message(emitter,"lower:",vec![BytecodeValue::String(bytecode)]).unwrap() else { panic!("expected C"); };
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        let dir = env::temp_dir().join(format!("oxide-frame-names-{}-{}",std::process::id(),now_epoch_ms()));
        fs::create_dir(&dir).unwrap(); fs::write(dir.join("test.c"),code).unwrap();
        let inputs = frame_name_inputs();
        for sanitized in [false,true] {
            let binary = dir.join("test");
            let mut cc = std::process::Command::new("cc");
            cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);
            if sanitized { cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]); }
            let built = cc.arg(dir.join("test.c")).arg("-o").arg(&binary).output().unwrap();
            assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
            for (index,input) in inputs.iter().enumerate() {
                fs::write(dir.join("input"),input).unwrap();
                let result = std::process::Command::new(&binary).args(["--config","case","input","--source","input"])
                    .arg(dir.join("input")).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
                assert!(result.status.success(),"case {index}: {}",String::from_utf8_lossy(&result.stderr));
                assert!(result.stderr.is_empty(),"{}",String::from_utf8_lossy(&result.stderr));
                assert_eq!(result.stdout,b"true\n","case {index}");
            }
            eprintln!("frame names native sanitized={sanitized} comparisons={}",inputs.len());
        }
        fs::remove_dir_all(dir).unwrap();
    }).unwrap().join().unwrap();
}

fn local_reads_reference() -> String {
    let mut source = include_str!("../../../compiler/ooxc.oox").to_owned();
    let start = source.find("    msg checkLinkedLocalNames body:").unwrap();
    let end = source[start..].find("    msg bytecodeDebugMetadata").unwrap() + start;
    source.replace_range(start..end, include_str!("compiler_local_reads_reference.txt"));
    source
}

#[test]
fn compiler_local_read_collection_matches_full_frame_scan() {
    let current = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
    let reference = Parser::new(&local_reads_reference()).unwrap().parse_program().unwrap();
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
    eprintln!("local read collection fixtures={} candidate_steps={actual_steps} reference_steps={expected_steps}", fixtures.len());
    assert!(actual_steps < expected_steps, "candidate={actual_steps} reference={expected_steps}");
}

#[test]
fn emitted_local_proofs_match_full_flow_including_refusals() {
    let text = include_str!("../../../compiler/ooxc.oox");
    let program = Parser::new(text).unwrap().parse_program().unwrap();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
    let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
    let mut cases = frame_name_inputs();
    for start in ["", "param x\n", "store_local x\n", "return_unit\n"] {
        for branch in ["jump_if_false", "jump_if_true", "jump"] {
            for left in ["", "store_local x\n", "load_local y\n", "return_value\n"] {
                for right in ["", "store_local x\n", "return_unit\n"] {
                    let body = format!("{start}{branch} else\n{left}jump done\nlabel else\n{right}label done\n");
                    cases.push(format!("fn f\n{body}send_local x read 0\nend\n"));
                    cases.push(format!("msg test\nlabel top\n{body}load_local x\njump top\nend_msg\n"));
                }
            }
        }
    }
    for count in [60, 61, 62, 63, 64] {
        let names = (0..count).map(|i| format!("store_local x{i}\n")).collect::<String>();
        cases.push(format!("fn main\n{names}load_local x{}\nend\n", count - 1));
    }
    cases.extend([
        "init\nload_local self\nend_init\nfn b\nload_local self\nend\n".into(),
        "fn f\nparam x\nlabel again\nlabel again\nend\n".into(),
        "fn f\njump missing\nend\nfn g\nload_local x\nend\n".into(),
        "fn f\nstore_local $shadow_1\nload_local $shadow_1\nend\n".into(),
        "fn f\njump skip\nstore_local x\nlabel top\nload_local x\nlabel skip\njump top\nend\n".into(),
        "fn f\njump_if_false join\nstore_local x\njump join\nlabel join\nload_local x\nend\n".into(),
        "fn f\nstore_local x\njump_if_false join\nlabel join\njump join\nend\n".into(),
        "fn f\njump_if_false target\nstore_local x\nlabel target\nload_local x\nend".into(),
        "fn f\nload_local missing\nend\nfn bad\n".into(),
    ]);
    let mut fast_steps = 0;
    let mut reference_steps = 0;
    for (index, input) in cases.iter().enumerate() {
        let mut check = |selector| {
            vm.instruction_steps = 0;
            vm.execution_started_at = Instant::now();
            let result = vm.send_bytecode_message(compiler.clone(), selector, vec![BytecodeValue::String(input.clone())]).unwrap();
            (result, vm.instruction_steps)
        };
        let (expected, cost) = check("checkLinkedLocalNames:");
        let (actual, optimized) = check("checkEmittedLocalNames:");
        assert_eq!(actual, expected, "frame {index}: {input}");
        if expected == BytecodeValue::String(String::new()) {
            fast_steps += optimized;
            reference_steps += cost;
        }
    }
    eprintln!("{} frames, valid frame costs {fast_steps} vs {reference_steps}", cases.len());
    assert!(fast_steps < reference_steps);
}
