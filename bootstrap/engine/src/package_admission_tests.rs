use super::*;

fn accepted(text: &str) -> JsonValue {
    let report = package_manifest_for_host(text).unwrap();
    assert_eq!(report["valid"], true, "{}", report["error"]);
    report["graph"].clone()
}

#[test]
fn package_admission_graph_profiles_and_repository() {
    let text = "name \"site\"\nversion \"1\"\nsource \"stdlib/core.oox\"\nsource \"compiler/tool.oox\"\nsource \"examples/demo.oox\"\napplication \"app.oox\"\nmain \"app.oox\"\nasset \"media/site.css\"\nharness \"test.ooxh\"\nserve_harness \"serve.ooxh\"\ntypecheck_set \"shared.oox\" \"linked.oox\"\nset port \"3000\"\nsecret token \"BASE_TOKEN\"\nmodel text \"ollama://fixture\"\nprofile \"local\"\nset port \"4000\"\nsecret token \"LOCAL_TOKEN\"\nprofile \"production\"\nset port \"5000\"\nactive_profile \"production\"\n";
    let graph = accepted(text);
    assert_eq!(
        graph["sources"],
        serde_json::json!([
            "stdlib/core.oox",
            "compiler/tool.oox",
            "examples/demo.oox",
            "app.oox"
        ])
    );
    assert_eq!(
        graph["sourceRoles"],
        serde_json::json!({"stdlib/core.oox":"library", "compiler/tool.oox":"compiler", "examples/demo.oox":"example", "app.oox":"application"})
    );
    assert_eq!(
        graph["coreSources"],
        serde_json::json!(["stdlib/core.oox", "compiler/tool.oox"])
    );
    assert_eq!(
        graph["entrySources"],
        serde_json::json!(["examples/demo.oox", "app.oox"])
    );
    assert_eq!(
        graph["linkedSources"],
        serde_json::json!(["shared.oox", "linked.oox"])
    );
    assert_eq!(
        graph["typecheckSets"],
        serde_json::json!([["shared.oox", "linked.oox"]])
    );
    assert_eq!(graph["active_profile"], "production");
    assert_eq!(graph["profiles"][0]["secrets"]["token"], "LOCAL_TOKEN");
    assert_eq!(graph["profiles"][1]["settings"]["port"], "5000");
    assert_eq!(graph["settings"]["port"], "3000");
    assert_eq!(graph["secrets"]["token"], "BASE_TOKEN");
    let manifest = include_str!("../../../oox.pkg");
    let repository = accepted(manifest);
    assert_eq!(repository["name"], "objective-oxide");
    // Check every repository declaration in order, including its role.
    // A main directive selects a source and must not add another entry.
    let mut sources = Vec::new();
    let mut entries = Vec::new();
    for line in manifest.lines() {
        let Some((role, path)) = line.trim().split_once(char::is_whitespace) else {
            continue;
        };
        if matches!(role, "compiler" | "library" | "application" | "example") {
            let path = path.trim().trim_matches('"');
            assert_eq!(repository["sourceRoles"][path], role, "{path}");
            sources.push(path);
            if matches!(role, "application" | "example") {
                entries.push(path);
            }
        }
    }
    assert_eq!(repository["sources"], serde_json::json!(sources));
    assert_eq!(repository["entrySources"], serde_json::json!(entries));
    for source in ["runtime/source-syntax.oox", "oox-source-collector.oox", "oox-captured-compiler.oox", "oox-captured-bytecode.oox", "oox-compiler-capture.oox"] {
        assert!(repository["sources"].as_array().unwrap().iter().any(|path| path == source));
    }
    assert!(repository["sources"].as_array().unwrap().iter().any(|path| path == "runtime/package-analysis.oox"));
    assert_eq!(accepted("profile local\n")["active_profile"], "local");
    assert_eq!(accepted("set key \"\"\n")["settings"]["key"], "");
}

#[test]
fn package_admission_bounds_refusals_privacy_and_fresh_state() {
    let mut maximum = "name fixture\n#".to_owned();
    maximum.extend(std::iter::repeat_n(' ', 1048576 - maximum.len()));
    assert_eq!(accepted(&maximum)["name"], "fixture");
    assert!(
        package_manifest_for_host(&(maximum + " "))
            .unwrap_err()
            .contains("1048576")
    );
    assert_eq!(
        package_manifest_for_host("set key \"PRIVATE_CANARY\0\"\n").unwrap_err(),
        "package manifest contains NUL"
    );
    let settings = (0..4096)
        .map(|index| format!("set k{index} v\n"))
        .collect::<String>();
    assert_eq!(
        accepted(&settings)["settings"].as_object().unwrap().len(),
        4096
    );
    let cases = [
        "PRIVATE_CANARY value\n".to_owned(),
        "name \"PRIVATE_CANARY".to_owned(),
        "name \"PRIVATE_CANARY\"suffix\n".into(),
        "name one\nname PRIVATE_CANARY\n".into(),
        "source app.oox\nexample app.oox\n".into(),
        "main app.oox\n".into(),
        "active_profile PRIVATE_CANARY\n".into(),
        "typecheck_set app.oox app.oox\n".into(),
        "profile local\nset key public\nsecret key PRIVATE_CANARY\n".into(),
        format!("set key \"{}\"\n", "x".repeat(4097)),
        format!("{settings}set excess PRIVATE_CANARY\n"),
        (0..33).map(|index| format!("profile p{index}\n")).collect(),
        (0..65)
            .map(|index| format!("typecheck_set s{index}.oox\n"))
            .collect(),
    ];
    for text in cases {
        let report = package_manifest_for_host(&text).unwrap();
        assert_eq!(report["valid"], false);
        assert!(report.get("graph").is_none());
        assert!(!report["error"].as_str().unwrap().contains("PRIVATE_CANARY"));
        assert_eq!(accepted("name recovered\n")["name"], "recovered");
        assert!(accepted("")["settings"].as_object().unwrap().is_empty());
    }
    assert_eq!(
        accepted(
            &(0..32)
                .map(|i| format!("profile p{i}\n"))
                .collect::<String>()
        )["profiles"]
            .as_array()
            .unwrap()
            .len(),
        32
    );
    assert_eq!(
        accepted(
            &(0..64)
                .map(|i| format!("typecheck_set s{i}.oox\n"))
                .collect::<String>()
        )["typecheckSets"]
            .as_array()
            .unwrap()
            .len(),
        64
    );
}

#[test]
fn package_admission_language_vm_and_sanitized_native_parity() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let directory = env::temp_dir().join(format!("oxide-package-policy-{:032x}", rand::random::<u128>()));
        fs::create_dir(&directory).unwrap();
        let source = format!("{}\n{}\nfn main() {{ let text = File.read(Config.get(\"input\")); if String.equals(Config.get(\"mode\"), \"default\") {{ let parser = NativePackageManifest; let report = [parser parse: text]; println([report encode]); }} else {{ println(nativePackageManifestForHost(text)); }} }}",
            include_str!("../../../runtime/source-path.oox").strip_suffix("\nfn main() {\n\n}\n").unwrap(),
            include_str!("../../../runtime/native-package-manifest.oox").strip_prefix("import \"source-path.oox\";\n").unwrap());
        let fixture = directory.join("fixture.oox");
        fs::write(&fixture, source).unwrap();
        let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        let mut runtime = Runtime::with_options(&compiler, RuntimeOptions { settings: HashMap::from([
            ("compiler.input".into(), fixture.to_string_lossy().into_owned()),
            ("compiler.mode".into(), "bytecode-value".into()),
        ]), ..RuntimeOptions::default() }.for_compiler_invocation());
        let Value::String(artifact) = runtime.run_main().unwrap() else { panic!("expected artifact") };
        assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut backend_vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let receiver = backend_vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(generated) = backend_vm.send_bytecode_message(receiver, "lower:", vec![BytecodeValue::String(artifact.clone())]).unwrap() else { panic!("expected C") };
        assert!(!generated.starts_with("compiler-error"), "{generated}");
        let c = directory.join("fixture.c"); let binary = directory.join("fixture");
        fs::write(&c, generated).unwrap();
        let built = Command::new("cc").args(["-std=c11", "-O1", "-fsanitize=address,undefined", "-fno-sanitize-recover=all"])
            .arg(&c).arg("-o").arg(&binary).output().unwrap();
        assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
        let mut host_max = "name fixture\n#".to_owned();
        host_max.extend(std::iter::repeat_n(' ', 1048576 - host_max.len()));
        let mut default_max = "#".to_owned(); default_max.push_str(&"雪".repeat(262143));
        let cases = vec![
            ("host", include_str!("../../../oox.pkg").to_owned(), true),
            ("host", host_max, true),
            ("host", (0..4096).map(|i| format!("set k{i} v\n")).collect(), true),
            ("host", (0..32).map(|i| format!("profile p{i}\n")).collect(), true),
            ("host", (0..64).map(|i| format!("typecheck_set s{i}.oox\n")).collect(), true),
            ("host", "name \"PRIVATE_CANARY".into(), false),
            ("host", "PRIVATE_CANARY value\n".into(), false),
            ("host", "profile local\nset key a\nsecret key PRIVATE_CANARY\n".into(), false),
            ("default", default_max.clone(), true),
            ("default", default_max + "x", false),
        ];
        let input = directory.join("manifest");
        for (mode, text, valid) in cases {
            fs::write(&input, &text).unwrap();
            let settings = HashMap::from([("input".into(), input.to_string_lossy().into_owned()), ("mode".into(), mode.into())]);
            let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
            vm.call("main", vec![]).unwrap();
            assert_eq!(vm.output.len(), 1);
            let expected: JsonValue = serde_json::from_str(&vm.output[0]).unwrap();
            assert_eq!(expected["valid"], valid);
            if mode == "host" { assert_eq!(expected, package_manifest_for_host(&text).unwrap()); }
            let result = Command::new(&binary).current_dir(&directory).env_clear().env("ASAN_OPTIONS", "symbolize=0")
                .args(["--config", "input", "manifest", "--config", "mode", mode, "--source", "manifest"])
                .arg(&input).output().unwrap();
            assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
            assert!(result.stderr.is_empty());
            assert_eq!(serde_json::from_slice::<JsonValue>(&result.stdout).unwrap(), expected);
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
