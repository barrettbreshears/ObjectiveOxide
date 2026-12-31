use super::*;

fn pipeline_contract_program(main: &str) -> crate::ast::Program {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-compiler-pipeline.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new(main).unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    program
}

#[test]
fn pipeline_collector_limits_preserve_canonical_bounds() {
    let program = pipeline_contract_program(r#"fn main() {
        let pipeline = NativeCompilerPipeline;
        println([pipeline limit: "collector.depth" fallback: 128 minimum: 1 maximum: 128]);
    }"#);
    let artifact = compiler_bytecode_summary(&program);
    for (value, expected) in [("", Some("128")), ("1", Some("1")), ("128", Some("128")), ("0", None), ("129", None), ("01", None), ("1.0", None), ("private-canary", None)] {
        let settings = HashMap::from([("collector.depth".into(), value.into())]);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
        let result = runtime.run_main();
        let vm = execute_bytecode_for_host_with_settings(&artifact, settings);
        if let Some(expected) = expected {
            result.unwrap();
            assert_eq!(runtime.output, vec![expected]);
            assert_eq!(vm.unwrap(), vec![expected]);
        } else {
            assert!(result.unwrap_err().to_string().contains("invalid native import limit setting"));
            let error = vm.unwrap_err();
            assert!(error.contains("invalid native import limit setting"));
            assert!(!error.contains("private-canary"));
            assert!(runtime.output.is_empty());
        }
    }
}

#[test]
fn pipeline_source_diagnostics_are_canonical_bounded_and_path_confined() {
    let program = pipeline_contract_program(
        r#"fn main() {
            let pipeline = NativeCompilerPipeline;
            println([pipeline sourceDiagnostic: Config.get("report")]);
        }"#,
    );
    let artifact = compiler_bytecode_summary(&program);
    let syntax = serde_json::json!({
        "path": "src/lib.oox", "line": 2, "column": 3,
        "message": "unexpected character", "token": "@"
    });
    let cycle = serde_json::json!({"path": "main.oox", "message": "import cycle"});
    let mut cases = vec![
        (syntax.to_string(), None),
        (format!("{syntax}\n\n"), None),
        (
            format!("{}\n", syntax.to_string().replace('{', "{\"line\":1,")),
            None,
        ),
    ];
    for (field, value) in [
        ("path", serde_json::json!("../private-canary")),
        ("path", serde_json::json!("/private-canary")),
        ("path", serde_json::json!("src/\nprivate-canary")),
        ("line", serde_json::json!(0)),
        ("column", serde_json::json!(8388609)),
        ("column", serde_json::json!("3")),
        ("message", serde_json::json!("private-canary")),
        ("token", serde_json::json!("private-canary")),
        ("extra", serde_json::json!("private-canary")),
    ] {
        let mut invalid = syntax.clone();
        invalid[field] = value;
        cases.push((format!("{invalid}\n"), None));
    }
    for (message, token) in [
        ("expected expression", "private-canary"),
        ("expected expression\nexpected field name", ""),
        ("invalid integer literal", "12x"),
        ("invalid integer literal", &"1".repeat(129)),
        ("unexpected character", ""),
        ("import cycle", ""),
    ] {
        let mut invalid = syntax.clone();
        invalid["message"] = message.into();
        invalid["token"] = token.into();
        cases.push((format!("{invalid}\n"), None));
    }
    cases.push((format!("{cycle}\n"), Some("main.oox: import cycle")));
    cases.push((
        format!("{syntax}\n"),
        Some("src/lib.oox:2:3: unexpected character `@`"),
    ));
    let missing = serde_json::json!({
        "message": "missing import", "path": "main.oox", "token": "missing.oox"
    });
    let boundary = serde_json::json!({
        "message": "import outside boundary", "path": "main.oox", "token": "../outside.oox"
    });
    let nested_missing = serde_json::json!({
        "message": "missing import", "path": "src/lib.oox", "token": "sub/missing.oox"
    });
    let nested_boundary = serde_json::json!({
        "message": "import outside boundary", "path": "main.oox", "token": "../lib/extra.oox"
    });
    let utf8 = serde_json::json!({
        "length": 1, "message": "invalid UTF-8", "offset": 0, "path": "main.oox"
    });
    for (report, expected) in [
        (&missing, "main.oox: missing import `missing.oox`"),
        (
            &boundary,
            "main.oox: import `../outside.oox` is not declared in this package boundary",
        ),
        (
            &nested_missing,
            "src/lib.oox: missing import `sub/missing.oox`",
        ),
        (
            &nested_boundary,
            "main.oox: import `../lib/extra.oox` is not declared in this package boundary",
        ),
        (
            &utf8,
            "main.oox: invalid utf-8 sequence of 1 bytes from index 0",
        ),
    ] {
        cases.push((format!("{report}\n"), Some(expected)));
    }
    for (base, field) in [
        (&missing, "token"),
        (&boundary, "path"),
        (&utf8, "length"),
        (&utf8, "offset"),
    ] {
        let mut invalid = base.clone();
        invalid.as_object_mut().unwrap().remove(field);
        cases.push((format!("{invalid}\n"), None));
    }
    for (base, field, value) in [
        (&missing, "path", serde_json::json!("../private-canary")),
        (&missing, "token", serde_json::json!("/private-canary")),
        (&missing, "token", serde_json::json!("../private-canary")),
        (&missing, "token", serde_json::json!("a/../private-canary")),
        (&missing, "token", serde_json::json!("a`private-canary")),
        (&missing, "line", serde_json::json!(1)),
        (&boundary, "path", serde_json::json!("src/main.oox")),
        (&boundary, "token", serde_json::json!("private-canary")),
        (&boundary, "token", serde_json::json!("../")),
        (
            &boundary,
            "token",
            serde_json::json!("../../private-canary"),
        ),
        (&boundary, "token", serde_json::json!("..//private-canary")),
        (
            &boundary,
            "token",
            serde_json::json!("../a/../private-canary"),
        ),
        (&boundary, "token", serde_json::json!("../a`private-canary")),
        (&boundary, "offset", serde_json::json!(0)),
        (&utf8, "token", serde_json::json!("private-canary")),
        (&utf8, "path", serde_json::json!("/private-canary")),
        (&utf8, "length", serde_json::json!("1")),
        (&utf8, "offset", serde_json::json!("0")),
    ] {
        let mut invalid = base.clone();
        invalid[field] = value;
        cases.push((format!("{invalid}\n"), None));
    }
    for (length, offset, expected) in [
        (
            0,
            4_194_303,
            Some("main.oox: incomplete utf-8 byte sequence from index 4194303"),
        ),
        (
            1,
            4_194_303,
            Some("main.oox: invalid utf-8 sequence of 1 bytes from index 4194303"),
        ),
        (
            2,
            4_194_301,
            Some("main.oox: invalid utf-8 sequence of 2 bytes from index 4194301"),
        ),
        (
            3,
            4_194_300,
            Some("main.oox: invalid utf-8 sequence of 3 bytes from index 4194300"),
        ),
        (0, 4_194_304, None),
        (1, 4_194_304, None),
        (2, 4_194_302, None),
        (2, 4_194_303, None),
        (3, 4_194_301, None),
        (3, 4_194_302, None),
        (4, 0, None),
        (-1, 0, None),
        (1, -1, None),
    ] {
        let mut report = utf8.clone();
        report["length"] = length.into();
        report["offset"] = offset.into();
        cases.push((format!("{report}\n"), expected));
    }
    for (report, expected) in cases {
        let settings = HashMap::from([("report".into(), report)]);
        let mut runtime = Runtime::with_options(
            &program,
            RuntimeOptions {
                settings: settings.clone(),
                ..RuntimeOptions::default()
            },
        );
        let source = runtime.run_main();
        let vm = execute_bytecode_for_host_with_settings(&artifact, settings);
        if let Some(expected) = expected {
            source.unwrap();
            assert_eq!(runtime.output, [expected]);
            assert_eq!(vm.unwrap(), runtime.output);
        } else {
            assert!(runtime.output.is_empty());
            for error in [source.unwrap_err().to_string(), vm.unwrap_err()] {
                assert!(
                    error.contains("invalid compiler pipeline source diagnostic"),
                    "{error}"
                );
                assert!(!error.contains("private-canary"));
            }
        }
    }
}

#[test]
fn pipeline_build_rejects_invalid_inputs_without_private_diagnostics() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-pipeline-build.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new(r#"fn main() {
        let builder = NativePipelineBuild;
        [builder run: Config.get("input")];
    }"#).unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    for (input, diagnostic) in [("private-canary", "native build requires valid C output"), ("#define _POSIX_C_SOURCE 200809L\n", "unsupported native build platform")] {
        let settings = HashMap::from([("input".into(), input.into()), ("build.platform".into(), "private-canary".into())]);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
        let error = runtime.run_main().unwrap_err().to_string();
        assert!(error.contains(diagnostic), "{error}");
        assert!(!error.contains("private-canary"));
        assert!(runtime.output.is_empty());
        let error = execute_bytecode_for_host_with_settings(&artifact, settings).unwrap_err();
        assert!(error.contains(diagnostic), "{error}");
        assert!(!error.contains("private-canary"));
    }
}

#[test]
fn pipeline_receipts_are_canonical_unique_bounded_and_recoverable() {
    let program = pipeline_contract_program(r#"fn main() {
        let schema = CompilerStageReceipt;
        let metadata = Json.object();
        if String.equals(Config.get("kind"), "capture") {
            metadata = [schema capture: Config.get("receipt") entry: "main.oox"];
        } else {
            metadata = [schema body: Config.get("receipt") entry: "main.oox"];
        }
        println([metadata string: "kind"]);
    }"#);
    let artifact = compiler_bytecode_summary(&program);
    let hash = "a".repeat(64);
    let capture = format!("{{\"kind\":\"oox-compiler-capture\",\"formatVersion\":1,\"entry\":\"main.oox\",\"sourceGraphSha256\":\"{hash}\",\"lexicalSha256\":\"{hash}\",\"lexicalBytes\":0,\"discoverySha256\":\"{hash}\",\"discoveryBytes\":0,\"debugSha256\":\"{hash}\",\"debugBytes\":0}}\n");
    let body = format!("{{\"kind\":\"oox-compiler-body\",\"formatVersion\":1,\"entry\":\"main.oox\",\"sha256\":\"{hash}\",\"bytes\":128}}\n");
    for (kind, raw) in [("capture", capture), ("body", body)] {
        let parsed: JsonValue = serde_json::from_str(&raw).unwrap();
        let valid = format!("{parsed}\n");
        let mut invalid = vec![valid.trim_end().to_owned(), valid.clone()+"\n", serde_json::to_string_pretty(&parsed).unwrap()+"\n", " ".repeat(65537)];
        for (field,value) in [("kind",serde_json::json!("wrong")),("formatVersion",serde_json::json!("1")),("entry",serde_json::json!("private-canary")),("unexpected",serde_json::json!("private-canary"))] {
            let mut value_json=parsed.clone();value_json[field]=value;invalid.push(value_json.to_string()+"\n");
        }
        let duplicate=valid.trim_end().strip_suffix('}').unwrap().to_owned()+",\"formatVersion\":1}\n";invalid.push(duplicate);
        if kind=="capture" {
            let mut missing=parsed.clone();missing.as_object_mut().unwrap().remove("debugBytes");invalid.push(format!("{missing}\n"));
            invalid.push(valid.replace("\"debugBytes\":0", "\"debugBytes\":8388609"));
            invalid.push(valid.replace("\"lexicalBytes\":0", "\"lexicalBytes\":1.0"));
        } else {
            invalid.push(valid.replace("\"bytes\":128", "\"bytes\":0"));
            invalid.push(valid.replace("\"bytes\":128", "\"bytes\":8388609"));
            invalid.push(valid.replace(&hash, &hash.to_uppercase()));
        }
        let expected=vec![format!("oox-compiler-{kind}")];
        for text in invalid {
            let settings=HashMap::from([("kind".into(),kind.into()),("receipt".into(),text)]);
            let mut runtime=Runtime::with_options(&program,RuntimeOptions{settings:settings.clone(),..RuntimeOptions::default()});
            let error=runtime.run_main().unwrap_err().to_string();assert!(error.contains("invalid compiler pipeline"),"{error}");assert!(!error.contains("private-canary"));assert!(runtime.output.is_empty());
            let error=execute_bytecode_for_host_with_settings(&artifact,settings).unwrap_err();assert!(error.contains("invalid compiler pipeline"),"{error}");assert!(!error.contains("private-canary"));
            let settings=HashMap::from([("kind".into(),kind.into()),("receipt".into(),valid.clone())]);
            let mut runtime=Runtime::with_options(&program,RuntimeOptions{settings:settings.clone(),..RuntimeOptions::default()});runtime.run_main().unwrap();assert_eq!(runtime.output,expected);
            assert_eq!(execute_bytecode_for_host_with_settings(&artifact,settings).unwrap(),expected);
        }
    }
}

#[test]
fn pipeline_refuses_modes_paths_and_child_failures_before_following_stages() {
    let program=pipeline_contract_program(r#"fn main() {
        let pipeline = NativeCompilerPipeline;
        if String.equals(Config.get("operation"), "compile") {
            [pipeline compile: Config.get("entry") mode: Config.get("mode")];
        } else {
            let child = Json.parse(Config.get("child"));
            println([pipeline child: child stage: "capture"]);
        }
    }"#);
    let artifact=compiler_bytecode_summary(&program);
    let mut cases=vec![HashMap::from([("operation".into(),"compile".into()),("entry".into(),"main.oox".into()),("mode".into(),"build".into())]),HashMap::from([("operation".into(),"compile".into()),("entry".into(),"../private-canary".into()),("mode".into(),"compile".into())])];
    for (key,value) in [("exitCode",serde_json::json!(7)),("signal",serde_json::json!(15)),("cancelledSignal",serde_json::json!(2)),("timedOut",serde_json::json!(true)),("stderr",serde_json::json!("private-canary"))] {
        let mut child=serde_json::json!({"exitCode":0,"signal":0,"cancelledSignal":0,"timedOut":false,"stderr":"","stdout":"private-canary"});child[key]=value;
        cases.push(HashMap::from([("operation".into(),"child".into()),("child".into(),child.to_string())]));
    }
    for settings in cases {
        let mut runtime=Runtime::with_options(&program,RuntimeOptions{settings:settings.clone(),..RuntimeOptions::default()});let error=runtime.run_main().unwrap_err().to_string();
        assert!(!error.contains("private-canary"));assert!(!error.contains("requires native"),"{error}");assert!(runtime.output.is_empty());
        let error=execute_bytecode_for_host_with_settings(&artifact,settings).unwrap_err();assert!(!error.contains("private-canary"));assert!(!error.contains("requires native"),"{error}");
    }
}

#[test]
fn staged_backend_requires_the_exact_input_digest_before_lowering() {
    use sha2::Digest;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let program =
        crate::imports::load_import_program(&root.join("runtime/native-staged-backend.oox"))
            .unwrap();
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    let directory = env::temp_dir().join(format!(
        "oxide-backend-digest-{:032x}",
        rand::random::<u128>()
    ));
    fs::create_dir(&directory).unwrap();
    let input = directory.join("input.ooxbc");
    for bytes in [
        "oox-bytecode 1\nmodule input\nentry main\nfn main\nend\n",
        "oox-bytecode 1\r\nmodule input\r\nentry main\r\nfn main\r\nend\r\n",
    ] {
        fs::write(&input, bytes).unwrap();
        let hash = format!("{:x}", Sha256::digest(bytes.as_bytes()));
        for expected in [
            String::new(),
            "0".repeat(64),
            hash.to_uppercase(),
            hash[..63].to_string(),
        ] {
            assert_ne!(expected, hash);
            let settings = HashMap::from([
                ("native.input".into(), input.to_string_lossy().into_owned()),
                ("native.expected_sha256".into(), expected),
            ]);
            let mut runtime = Runtime::with_options(
                &program,
                RuntimeOptions {
                    settings: settings.clone(),
                    ..RuntimeOptions::default()
                },
            );
            assert!(
                runtime
                    .run_main()
                    .unwrap_err()
                    .message
                    .contains("native backend input digest mismatch")
            );
            assert!(runtime.output.is_empty());
            assert!(
                execute_bytecode_for_host_with_settings(&artifact, settings)
                    .unwrap_err()
                    .contains("native backend input digest mismatch")
            );
        }
    }
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn staged_compiler_rejects_unimplemented_modes_without_invoking_providers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let program =
        crate::imports::load_import_program(&root.join("oox-staged-compiler.oox")).unwrap();
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    for mode in [
        "invalid",
        "build",
        "build-bytecode",
        "create-build-destination",
        "publish-build-destination",
    ] {
        let settings = HashMap::from([("compiler.mode".into(), mode.into())]);
        let expected = vec!["compiler-error\nunsupported staged compiler mode".to_owned()];
        let mut runtime = Runtime::with_options(
            &program,
            RuntimeOptions {
                settings: settings.clone(),
                ..RuntimeOptions::default()
            },
        );
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, expected);
        assert_eq!(
            execute_bytecode_for_host_with_settings(&artifact, settings).unwrap(),
            expected
        );
    }
}

#[test]
fn native_backend_contract_rejects_before_publication_and_resets_diagnostics() {
    let source = include_str!("../../../runtime/native-compiler-backend.oox");
    let source = format!(
        "{}{}",
        &source[..source.find("fn main()").unwrap()],
        r#"
fn main() {
    let backend = NativeCompilerBackend;
    println([backend lower: "wrong" timeout: 1000]);
    println(backend.error);
    println([backend lower: Config.get("test.bytecode") timeout: Number.parseOr(Config.get("test.timeout"), 0)]);
    println(backend.error);
}
"#
    );
    let program = Parser::new(&source).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    let valid = "oox-bytecode 1\n";
    let mut cases = vec![
        (
            String::new(),
            "1000",
            "native backend requires bytecode version 1",
        ),
        (
            "oox-bytecode 2\n".into(),
            "1000",
            "native backend requires bytecode version 1",
        ),
    ];
    for timeout in [
        "0",
        "-1",
        "-9223372036854775808",
        "170001",
        "9223372036854775807",
    ] {
        cases.push((valid.into(), timeout, "invalid native backend deadline"));
    }
    for (bytecode, timeout, error) in cases {
        let settings = HashMap::from([
            ("test.bytecode".into(), bytecode),
            ("test.timeout".into(), timeout.into()),
        ]);
        let expected = vec![
            "".to_owned(),
            "native backend requires bytecode version 1".into(),
            "".into(),
            error.into(),
        ];
        let mut runtime = Runtime::with_options(
            &program,
            RuntimeOptions {
                settings: settings.clone(),
                ..RuntimeOptions::default()
            },
        );
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, expected);
        assert_eq!(
            execute_bytecode_for_host_with_settings(&artifact, settings).unwrap(),
            expected
        );
    }
    for (size, error) in [
        (4194305, "File.publishBytes requires native output grants"),
        (8388609, "bytes byte limit exceeded"),
    ] {
        let bytecode = format!("{valid}{}", "é".repeat((size - valid.len()) / 2));
        assert_eq!(bytecode.len(), size);
        let settings = HashMap::from([
            ("test.bytecode".into(), bytecode),
            ("test.timeout".into(), "1000".into()),
        ]);
        let mut runtime = Runtime::with_options(
            &program,
            RuntimeOptions {
                settings: settings.clone(),
                ..RuntimeOptions::default()
            },
        );
        assert!(runtime.run_main().unwrap_err().message.contains(error));
        assert!(
            execute_bytecode_for_host_with_settings(&artifact, settings)
                .unwrap_err()
                .contains(error)
        );
    }
}
