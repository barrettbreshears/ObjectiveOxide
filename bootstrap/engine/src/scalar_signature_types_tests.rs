use super::*;

fn signature_type_cases() -> Vec<String> {
    let mut cases = Vec::new();
    for base in [
        "Number",
        "String",
        "Unit",
        "Object",
        "Json",
        "Bytes",
        "Function",
        "TokenBuffer",
        "SourceCursor",
        "TokenCursor",
        "_",
        "A1",
        "mutType",
        "Result<Number, String>",
        "Box<&mut Json, &String>",
    ] {
        for prefix in ["", "&", "&mut ", " ", "& ", "&&", "&mut  "] {
            for suffix in ["", " ", "\r", "\n", ">", "<>"] {
                cases.push(format!("{prefix}{base}{suffix}"));
            }
        }
    }
    cases.extend(
        [
            "",
            "mut",
            "fn",
            "true",
            "class",
            "&mut",
            "A.B",
            "A::B",
            "雪",
            "A\0B",
            "0A",
            "()",
            "Foo<>",
            "Foo<A,B>",
            "Foo<A,  B>",
            "Foo<A,\tB>",
            "Foo< A>",
            "Foo<A >",
            "Foo<A,>",
            "Foo<, A>",
            "Foo<A, B>",
            "Foo<A, Box<&mut B, &C>>",
        ]
        .map(str::to_owned),
    );
    for depth in [0, 1, 31, 32, 33] {
        cases.push(format!(
            "{}Number{}",
            "Box<".repeat(depth),
            ">".repeat(depth)
        ));
    }
    for length in [4095, 4096, 4097] {
        cases.push("X".repeat(length));
    }
    cases.sort();
    cases.dedup();
    cases
}

fn check_signature_driver(entry: &str, driver: &str, data: &str, label: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let make = |input: &str| {
        let mut program = crate::imports::load_import_program(&root.join(entry)).unwrap();
        program
            .items
            .retain(|item| !matches!(item, Item::Function(f) if f.name == "main"));
        program.items.extend(
            Parser::new(&driver.replace("CASE_INPUT", input))
                .unwrap()
                .parse_program()
                .unwrap()
                .items,
        );
        typecheck_program(&program).unwrap();
        program
    };
    let reference = make("Config.get(\"cases\")");
    let settings = HashMap::from([
        ("cases".into(), data.to_owned()),
        ("runtime.max_instruction_steps".into(), "200000000".into()),
    ]);
    let mut runtime = Runtime::with_options(
        &reference,
        RuntimeOptions {
            settings: settings.clone(),
            ..RuntimeOptions::default()
        },
    );
    runtime.run_main().unwrap();
    assert_eq!(runtime.output, vec!["ok"]);
    assert_eq!(
        execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&reference), settings)
            .unwrap(),
        vec!["ok"]
    );
    let program = make("File.read(Config.get(\"case\"))");
    let summary = compiler_bytecode_summary(&program);
    let bytecode = format!(
        "oox-bytecode 1\nmodule {label}.oox\ncapability filesystem\ncapability configuration\n{}",
        summary.lines().skip(1).collect::<Vec<_>>().join("\n")
    );
    let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
    let emitter = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
    let BytecodeValue::String(code) = vm
        .send_bytecode_message(emitter, "lower:", vec![BytecodeValue::String(bytecode)])
        .unwrap()
    else {
        panic!("expected C")
    };
    assert!(code.starts_with("#define _POSIX_C_SOURCE"), "{code}");
    let dir = env::temp_dir().join(format!(
        "oxide-{label}-{}-{}",
        std::process::id(),
        now_epoch_ms()
    ));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("test.c"), &code).unwrap();
    fs::write(dir.join("input"), data).unwrap();
    for sanitized in [false, true] {
        let binary = dir.join("test");
        let mut cc = std::process::Command::new("cc");
        cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
        if sanitized {
            cc.args([
                "-fsanitize=address,undefined",
                "-fno-sanitize-recover=all",
                "-fno-omit-frame-pointer",
            ]);
        }
        if cfg!(target_os = "linux") && code.contains("#define OOX_LINK_CRYPTO 1\n") {
            cc.arg("-lcrypto");
        }
        let built = cc
            .arg(dir.join("test.c"))
            .arg("-o")
            .arg(&binary)
            .output()
            .unwrap();
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        let result = std::process::Command::new(&binary)
            .args([
                "--resource-profile",
                "compiler",
                "--config",
                "case",
                "input",
                "--source",
                "input",
            ])
            .arg(dir.join("input"))
            .env_clear()
            .env("ASAN_OPTIONS", "symbolize=0")
            .env("UBSAN_OPTIONS", "halt_on_error=1")
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(result.stderr.is_empty());
        assert_eq!(result.stdout, b"ok\n");
        eprintln!("{label} sanitized={sanitized} passed");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn scalar_signature_types_match_reference_parser_and_native_profiles() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let cases = signature_type_cases();
        let data = cases.iter().map(|text| serde_json::json!({"text": text, "valid": parse_callback_type(text).is_ok()}).to_string()).collect::<Vec<_>>().join("\n");
        let driver = r#"fn main() {
            let parser = ScalarSignatureTypes;
            let cases = TokenCursor.new(CASE_INPUT);
            while true {
                if [cases isEmpty] { println("ok"); return; }
                let record = Json.parse([cases next]);
                let actual = [parser valid: [record string: "text"]];
                if [record bool: "valid"] {
                    if actual {} else { Runtime.fail("signature type rejected reference-valid input"); }
                    if String.isEmpty([parser diagnostic]) {} else { Runtime.fail("stale signature diagnostic"); }
                } else {
                    if actual { Runtime.fail("signature type accepted reference-invalid input"); }
                    if String.isEmpty([parser diagnostic]) { Runtime.fail("missing signature diagnostic"); }
                }
            }
        }"#;
        check_signature_driver("runtime/signature-types.oox", driver, &data, "signature-types");
        eprintln!("signature type comparisons={}", cases.len());
    }).unwrap().join().unwrap();
}

#[test]
fn scalar_signature_loader_limits_refusals_and_reset_match_native_profiles() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let module = |metadata: &str, count: usize| format!("oox-bytecode 1\nmodule signature.oox\nentry main\nfn target\nsignature {metadata}\n{}return_unit\nend\nfn main\npush_string \"BODY_RAN\"\ncall println 1\npop\nend", (0..count).map(|i| format!("param p{i}\n")).collect::<String>());
        let metadata = |parameters: &str, result: &str| serde_json::json!({"parameters":parameters,"result":result}).to_string();
        let mut cases = Vec::new();
        for ty in ["Number", "&String", "&mut Json", "Result<Number, String>", "Box<&mut Json, &String>"] {
            cases.push((module(&metadata(ty,"()"),1), "BODY_RAN\n".to_owned()));
        }
        for ty in ["Number ", "& String", "Foo<>", "Result<Number,String>", "class", "雪", "A\0B"] {
            cases.push((module(&metadata(ty,"()"),1), "runtime-error\ninvalid scalar function signature type".to_owned()));
            cases.push((module(&metadata("",ty),0), "runtime-error\ninvalid scalar function signature type".to_owned()));
        }
        for (parameters,error) in [("Number\n", "empty scalar function parameter type"),("Number\n\nString", "empty scalar function parameter type"),("Number\r\nString", "invalid scalar function signature type")] {
            cases.push((module(&metadata(parameters,"()"),1),format!("runtime-error\n{error}")));
        }
        let deep=format!("{}Number{}","Box<".repeat(33),">".repeat(33));
        cases.push((module(&metadata(&deep,"()"),1),"runtime-error\nscalar function signature type depth exceeded".into()));
        cases.push((module(&metadata(&"X".repeat(4097),"()"),1),"runtime-error\nscalar function signature type byte limit exceeded".into()));
        for count in [256,257] {
            let params=vec!["Number";count].join("\n");
            cases.push((module(&metadata(&params,"()"),count),if count==256 {"BODY_RAN\n".into()} else {"runtime-error\nscalar function signature parameter limit exceeded".into()}));
        }
        let compact=metadata("", "()");
        for size in [32768,32769] {
            let padded=format!("{compact}{}"," ".repeat(size-compact.len()));
            cases.push((module(&padded,0),if size==32768 {"BODY_RAN\n".into()} else {"runtime-error\nscalar function signature metadata limit exceeded".into()}));
        }
        for (text, expected) in &cases {
            assert_eq!(BytecodeVm::parse(text,HashMap::new()).is_ok(),expected=="BODY_RAN\n","reference acceptance mismatch");
        }
        let data=cases.iter().map(|(module,expected)|serde_json::json!({"module":module,"expected":expected}).to_string()).collect::<Vec<_>>().join("\n");
        let good="oox-bytecode 1\nmodule recovery.oox\nentry main\nfn target\nsignature {\"parameters\":\"Number\",\"result\":\"Number\"}\nparam value\nload_local value\nreturn_value\nend\nfn main\npush_number 7\ncall target 1\ncall println 1\npop\nend";
        let driver=format!(r#"fn main() {{
            let vm = ScalarVm limit: 10000;
            let cases = TokenCursor.new(CASE_INPUT);
            while true {{
                if [cases isEmpty] {{ println("ok"); return; }}
                let record = Json.parse([cases next]);
                let actual = [vm execute: [record string: "module"]];
                if String.equals(actual,[record string: "expected"]) {{}} else {{ Runtime.fail("signature loader outcome mismatch"); }}
                if String.equals([vm execute: {}],"7\n") {{}} else {{ Runtime.fail("signature loader reset failed"); }}
            }}
        }}"#,serde_json::to_string(good).unwrap());
        check_signature_driver("runtime/scalar-vm.oox", &driver, &data, "signature-loader");
        eprintln!("signature loader cases={} with reset after every case", cases.len());
    }).unwrap().join().unwrap();
}
