use super::*;

fn module(body: &str) -> String {
    format!("oox-bytecode 1\nmodule byte-files.oox\nentry main\nfn main\n{body}\nend")
}

fn fixture() -> (Program, Vec<String>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
    program.items.retain(|item| !matches!(item, Item::Function(f) if f.name == "main"));
    let read = module("push_string \"payload.bin\"\ncall File.existsBytes 1\ncall println 1\npop\npush_string \"payload.bin\"\ncall File.exists 1\ncall println 1\npop\npush_string \"compiler/ooxc.oox\"\ncall File.existsBytes 1\ncall println 1\npop\npush_string \"payload.bin\"\ncall File.readBytes 1\ncall Bytes.sha256 1\ncall println 1\npop\npush_string \"note.txt\"\ncall File.readBytes 1\ncall Bytes.sha256 1\ncall println 1\npop");
    let raw_text = module("push_string \"payload.bin\"\ncall File.read 1");
    let missing = module("push_string \"compiler/ooxc.oox\"\ncall File.readBytes 1");
    let unsafe_path = module("push_string \"../escape\"\ncall File.existsBytes 1");
    let wrong_type = module("push_number 1\ncall File.readBytes 1");
    let driver = format!(r#"fn main() {{
        let vm = ScalarVm limit: 10000;
        [vm sourceLimits: 2 characters: 4096];
        let bytes = Bytes.empty();
        let i = 0;
        while Number.isPositive(Number.subtract(256, i)) {{
            bytes = Bytes.concat(bytes, Bytes.fromByte(i)); i = Number.add(i, 1);
        }}
        println([vm sourceBytes: "payload.bin" content: bytes]);
        println([vm source: "note.txt" content: String.concat("雪", String.fromCodepoint(0))]);
        println([vm sourceBytes: "extra.bin" content: Bytes.empty()]);
        println([vm source: "extra.txt" content: "no"]);
        println([vm source: "payload.bin" content: "no"]);
        println([vm sourceBytes: "note.txt" content: bytes]);
        [vm push: [vm stringValue: "payload.bin"]];
        [vm call: "File.readBytes 1"];
        let saved = [vm pop];
        println([vm sourceBytes: "payload.bin" content: Bytes.fromByte(9)]);
        [vm push: saved]; [vm call: "Bytes.sha256 1"];
        println([vm display: [vm pop]]);
        println(vm.byteFileCount); println(vm.byteFileBytes);
        println([vm execute: {}]);
        println([vm execute: {}]);
        println([vm execute: {}]);
        println([vm execute: {}]);
        println([vm execute: {}]);
        println([vm execute: {}]);
        println([vm sourceBytes: "payload.bin" content: Bytes.empty()]);
        println([vm execute: {}]);
        println([vm execute: {}]);
    }}"#, serde_json::to_string(&read).unwrap(), serde_json::to_string(&raw_text).unwrap(), serde_json::to_string(&missing).unwrap(), serde_json::to_string(&unsafe_path).unwrap(), serde_json::to_string(&wrong_type).unwrap(), serde_json::to_string(&read).unwrap(), serde_json::to_string(&read).unwrap(), serde_json::to_string(&raw_text).unwrap());
    program.items.extend(Parser::new(&driver).unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let octets = (0..=255).collect::<Vec<u8>>();
    let read_output = format!("true\nfalse\nfalse\n{}\n{}\n", sha256_bytes(&[9]).unwrap(), sha256_bytes("雪\0".as_bytes()).unwrap());
    let expected = vec!["".into(), "".into(), "settings binding budget exceeded".into(), "settings binding budget exceeded".into(), "duplicate source grant".into(), "duplicate source grant".into(), "".into(), sha256_bytes(&octets).unwrap(), "1".into(), "1".into(), read_output.clone(), "runtime-error\nscalar File: source grant is not text".into(), "runtime-error\nscalar File: source file not granted".into(), "runtime-error\nscalar File: unsafe source path".into(), "runtime-error\nscalar File expected String path".into(), read_output, "".into(), format!("true\nfalse\nfalse\n{}\n{}\n",sha256_bytes(&[]).unwrap(),sha256_bytes("雪\0".as_bytes()).unwrap()), "runtime-error\nscalar File: source grant is not text".into()];
    (program, expected)
}

#[test]
fn scalar_byte_file_snapshots_preserve_binary_authority_aliases_and_recovery() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let (program, expected) = fixture();
        let mut source = Runtime::new(&program); source.run_main().unwrap();
        assert_eq!(source.output, expected);
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        vm.call("main", vec![]).unwrap(); assert_eq!(vm.output, expected);
    }).unwrap().join().unwrap();
}

#[test]
fn scalar_byte_file_snapshots_native_profiles() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let (program, expected) = fixture();
        let summary = compiler_bytecode_summary(&program);
        let artifact = format!("oox-bytecode 1\nmodule byte-file-fixture.oox\n{}", summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let native = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(code) = vm.send_bytecode_message(native, "lower:", vec![BytecodeValue::String(artifact)]).unwrap() else { panic!("expected C"); };
        assert!(code.starts_with("#define _POSIX_C_SOURCE"), "{code}");
        let directory = env::temp_dir().join(format!("oxide-byte-files-{}-{}", std::process::id(), now_epoch_ms())); fs::create_dir(&directory).unwrap();
        let path = directory.join("fixture.c"); fs::write(&path, code).unwrap();
        for sanitized in [false,true] {
            let binary = directory.join("fixture"); let mut cc = std::process::Command::new("cc");
            cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);
            if sanitized { cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]); }
            cc.arg(&path).arg("-o").arg(&binary);
            if cfg!(target_os="linux") { cc.arg("-lcrypto"); }
            let result = cc.output().unwrap(); assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));
            let result = std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr)); assert!(result.stderr.is_empty());
            assert_eq!(String::from_utf8(result.stdout).unwrap(),expected.iter().map(|s|format!("{s}\n")).collect::<String>());
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn scalar_byte_file_snapshot_quota_replacement_is_atomic() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let (program, _) = fixture();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let object = vm.construct_bytecode_object("ScalarVm",vec![BytecodeValue::Number(1000)]).unwrap();
        let data = BytecodeValue::Bytes(Rc::new(vec![255;8388608]));
        let grant = |vm: &mut BytecodeVm, path: &str, value: BytecodeValue| vm.send_bytecode_message(object.clone(),"sourceBytes:content:",vec![BytecodeValue::String(path.into()),value]).unwrap();
        assert_eq!(grant(&mut vm,"large.bin",data.clone()),BytecodeValue::String("".into()));
        assert_eq!(grant(&mut vm,"extra.bin",BytecodeValue::Bytes(Rc::new(vec![1]))),BytecodeValue::String("source byte budget exceeded".into()));
        assert_eq!(vm.bytecode_object_field(object.clone(),"byteFileCount").unwrap(),BytecodeValue::Number(1));
        assert_eq!(vm.bytecode_object_field(object.clone(),"byteFileBytes").unwrap(),BytecodeValue::Number(8388608));
        assert_eq!(grant(&mut vm,"large.bin",BytecodeValue::Bytes(Rc::new(vec![1]))),BytecodeValue::String("".into()));
        assert_eq!(vm.bytecode_object_field(object.clone(),"byteFileBytes").unwrap(),BytecodeValue::Number(1));
        assert_eq!(grant(&mut vm,"extra.bin",data),BytecodeValue::String("source byte budget exceeded".into()));
        assert_eq!(vm.bytecode_object_field(object.clone(),"byteFileCount").unwrap(),BytecodeValue::Number(1));
        assert_eq!(grant(&mut vm,"second.bin",BytecodeValue::Bytes(Rc::new(vec![2;8388607]))),BytecodeValue::String("".into()));
        assert_eq!(grant(&mut vm,"large.bin",BytecodeValue::Bytes(Rc::new(vec![3;2]))),BytecodeValue::String("source byte budget exceeded".into()));
        assert_eq!(vm.bytecode_object_field(object.clone(),"byteFileCount").unwrap(),BytecodeValue::Number(2));
        assert_eq!(vm.bytecode_object_field(object.clone(),"byteFileBytes").unwrap(),BytecodeValue::Number(8388608));
        let entry = vm.send_bytecode_message(object,"byteFile:",vec![BytecodeValue::String("large.bin".into())]).unwrap();
        let BytecodeValue::Bytes(bytes) = vm.bytecode_object_field(entry,"content").unwrap() else { panic!("expected unchanged bytes"); };
        assert_eq!(bytes.as_slice(), &[1]);
    }).unwrap().join().unwrap();
}
