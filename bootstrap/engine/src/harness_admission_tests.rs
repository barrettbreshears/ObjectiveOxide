use super::*;

#[test]
fn harness_admission_refusal_privacy_bounds_and_recovery() {
    for source in [
        "PRIVATE_CANARY x", "check PRIVATE_CANARY x", "expect-output \"PRIVATE_CANARY\"",
        "check parse x\nexpect-output \"PRIVATE_CANARY\"", "name \"PRIVATE_CANARY",
        "set private \"PRIVATE_CANARY\"\nset private \"other\"",
        "check bootstrap-vm-error x\nexpect-error-prefix \"PRIVATE_CANARY\"\nexpect-error-prefix \"again\"",
        "check conformance-error x\nexpect-error \"PRIVATE_CANARY\"\nexpect-error \"again\"",
        "check conformance-limit x\nexpect-source-error-prefix \"PRIVATE_CANARY\"\nexpect-source-error-prefix \"again\"",
        "check conformance-limit x\nexpect-bytecode-error-prefix \"PRIVATE_CANARY\"\nexpect-bytecode-error-prefix \"again\"",
        "name \"PRIVATE_CANARY\" trailing", "name \"\\ud800\"",
    ] {
        let report = harness_admission_for_host(source).unwrap();
        assert_eq!(report["valid"], false, "{source}");
        assert!(!report["error"].as_str().unwrap().contains("PRIVATE_CANARY"));
        assert!(report.get("settings").is_none());
        assert!(report.get("checks").is_none());
        let recovered = harness_admission_for_host("").unwrap();
        assert_eq!(recovered["valid"], true);
        assert_eq!(recovered["checks"], "");
        assert_eq!(recovered["settings"], serde_json::json!({}));
    }
    let maximum = format!("#{}", "x".repeat(8 * 1024 * 1024 - 1));
    assert_eq!(harness_admission_for_host(&maximum).unwrap()["valid"], true);
    assert!(harness_admission_for_host(&(maximum + "x")).is_err());
    let paths = format!("check typecheck {}", "x.oox ".repeat(1024));
    assert_eq!(harness_admission_for_host(&paths).unwrap()["valid"], true);
    assert_eq!(
        harness_admission_for_host(&(paths + "extra.oox")).unwrap()["valid"],
        false
    );
}

#[test]
fn harness_admission_language_vm_and_sanitized_native_parity() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let directory = env::temp_dir().join(format!("oxide-harness-admission-{:032x}", rand::random::<u128>()));
        fs::create_dir(&directory).unwrap();
        let mut source = String::new();
        for dependency in [include_str!("../../../runtime/source-path.oox"), include_str!("../../../runtime/native-package-manifest.oox"),
            include_str!("../../../runtime/json-string-codec.oox"), include_str!("../../../runtime/harness-admission.oox")] {
            source.push_str(&dependency.split("\nfn main()").next().unwrap().lines().filter(|line| !line.starts_with("import ")).collect::<Vec<_>>().join("\n"));
            source.push('\n');
        }
        source.push_str("fn main() { let policy = NativeHarnessAdmission; println([[policy parse: File.read(Config.get(\"input\"))] encode]); println([[policy parse: \"\"] encode]); }");
        let fixture = directory.join("fixture.oox"); fs::write(&fixture, source).unwrap();
        let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        let mut runtime = Runtime::with_options(&compiler, RuntimeOptions { settings: HashMap::from([("compiler.input".into(), fixture.to_string_lossy().into_owned()),
            ("compiler.mode".into(), "bytecode-value".into())]), ..RuntimeOptions::default() }.for_compiler_invocation());
        let Value::String(artifact) = runtime.run_main().unwrap() else { panic!("expected artifact") };
        assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let receiver = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(c) = vm.send_bytecode_message(receiver, "lower:", vec![BytecodeValue::String(artifact.clone())]).unwrap() else { panic!("expected C") };
        assert!(!c.starts_with("compiler-error"), "{c}");
        let c_path = directory.join("fixture.c"); let binary = directory.join("fixture"); fs::write(&c_path, c).unwrap();
        let built = Command::new("cc").args(["-std=c11", "-O1", "-fsanitize=address,undefined", "-fno-sanitize-recover=all"]).arg(&c_path).arg("-o").arg(&binary).output().unwrap();
        assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
        let cases = vec![String::new(), "name \"\"\nset a \"雪\\n\\u0000\"\ncheck run a.oox ignored.oox\nexpect-output \"\"\nexpect-output-prefix \"ok\"\ncheck vm a.oox\nexpect-output \"ok\"\ncheck bootstrap-vm a.oox\nexpect-output-prefix \"yes\"\n".into(),
            "check parse a.oox\ncheck bootstrap-vm-error a.oox\nexpect-error-prefix \"\"\ncheck conformance a.oox\ncheck conformance-error a.oox\nexpect-error \"exact\"\ncheck conformance-limit a.oox\nexpect-source-error-prefix \"source\"\nexpect-bytecode-error-prefix \"vm\"\n".into(),
            format!("check typecheck {}", "a.oox ".repeat(1024)), format!("check typecheck {}", "a.oox ".repeat(1025)),
            "set private \"PRIVATE_CANARY\"\nset private \"again\"".into(), "check parse a.oox\nexpect-output \"PRIVATE_CANARY\"".into(),
            "name \"\\ud800\"".into(), format!("#{}", "x".repeat(8 * 1024 * 1024 - 1))];
        let input = directory.join("input");
        for text in cases {
            fs::write(&input, &text).unwrap();
            let expected = vec![harness_admission_for_host(&text).unwrap(), harness_admission_for_host("").unwrap()];
            let mut vm = BytecodeVm::parse(&artifact, HashMap::from([("input".into(), input.to_string_lossy().into_owned())])).unwrap();
            vm.call("main", vec![]).unwrap();
            assert_eq!(vm.output.iter().map(|line| serde_json::from_str::<JsonValue>(line).unwrap()).collect::<Vec<_>>(), expected);
            let output = Command::new(&binary).current_dir(&directory).env_clear().env("ASAN_OPTIONS", "symbolize=0")
                .args(["--source", "input"]).arg(&input).args(["--config", "input", "input"]).output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); assert!(output.stderr.is_empty());
            assert_eq!(String::from_utf8(output.stdout).unwrap().lines().map(|line| serde_json::from_str::<JsonValue>(line).unwrap()).collect::<Vec<_>>(), expected);
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
