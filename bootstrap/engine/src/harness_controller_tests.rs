use super::*;

fn plan(expectations: &[(&str, &str)]) -> Vec<(String, String)> {
    expectations
        .iter()
        .map(|(kind, value)| (kind.to_string(), value.to_string()))
        .collect()
}

fn acknowledge(controller: &mut HarnessController) -> serde_json::Value {
    let current = controller.current().unwrap();
    controller
        .advance(current["action"].as_str().unwrap(), true, true, &[], "", "")
        .unwrap()
}

#[test]
fn harness_controller_output_matches_independent_original_contract() {
    let expected = vec![
        vec![],
        vec![("exact", "")],
        vec![("prefix", "")],
        vec![("exact", "a")],
        vec![("prefix", "a")],
        vec![("exact", "a"), ("prefix", "b")],
        vec![("exact", "雪\0")],
        vec![("exact", "a\rb")],
        vec![("exact", "a\nb")],
    ];
    let actual = vec![
        vec![],
        vec![""],
        vec!["a"],
        vec!["ab"],
        vec!["a", "b"],
        vec!["a\nb"],
        vec!["a\nb\n"],
        vec!["a\r\nb\r\n"],
        vec!["a\rb"],
        vec!["\n"],
        vec!["雪\0"],
        vec!["a\n", ""],
        vec!["a", "\n", "b"],
    ];
    for kind in ["run", "vm", "bootstrap-vm"] {
        for expectations in &expected {
            for chunks in &actual {
                let output = if kind == "bootstrap-vm" {
                    chunks.clone()
                } else {
                    chunks
                        .iter()
                        .flat_map(|chunk| chunk.lines())
                        .collect::<Vec<_>>()
                };
                let reference = output.len() == expectations.len()
                    && output
                        .iter()
                        .zip(expectations)
                        .all(|(actual, (mode, expected))| {
                            if *mode == "prefix" {
                                actual.starts_with(expected)
                            } else {
                                actual == expected
                            }
                        });
                let mut controller =
                    HarnessController::new(kind, &plan(expectations), None, None, None).unwrap();
                if kind != "run" {
                    acknowledge(&mut controller);
                }
                let current = controller.current().unwrap();
                let report = controller
                    .advance(
                        current["action"].as_str().unwrap(),
                        true,
                        true,
                        &chunks.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                        "",
                        "",
                    )
                    .unwrap();
                assert_eq!(
                    report["action"] == "passed",
                    reference,
                    "{kind} {expectations:?} {chunks:?}: {report}"
                );
            }
        }
    }
}

#[test]
fn harness_controller_stage_order_error_results_and_fatal_setup() {
    for kind in ["parse", "typecheck"] {
        let mut controller = HarnessController::new(kind, &[], None, None, None).unwrap();
        assert_eq!(controller.current().unwrap()["action"], kind);
        assert_eq!(acknowledge(&mut controller)["action"], "passed");
        assert_eq!(
            controller.advance(kind, true, true, &[], "", "").unwrap()["error"],
            "invalid harness transition"
        );
    }
    for kind in ["unknown", "run\nvm"] {
        assert_eq!(
            HarnessController::new(kind, &[], None, None, None)
                .unwrap()
                .current()
                .unwrap()["action"],
            "failed"
        );
    }
    for (kind, error, source, bytecode) in [
        ("bootstrap-vm-error", None, None, None),
        ("conformance-error", None, None, None),
        ("conformance-limit", None, None, Some("vm")),
        ("conformance-limit", None, Some("source"), None),
    ] {
        let report = HarnessController::new(kind, &[], error, source, bytecode)
            .unwrap()
            .current()
            .unwrap();
        assert_eq!(report["action"], "failed");
        assert!(report["error"].as_str().unwrap().contains("requires"));
    }
    let mut controller = HarnessController::new("run", &[], None, None, None).unwrap();
    assert_eq!(
        controller
            .advance("run-bytecode", true, true, &[], "", "")
            .unwrap()["action"],
        "failed"
    );
    assert_eq!(
        controller
            .advance("run-source", true, true, &[], "", "")
            .unwrap()["action"],
        "failed"
    );
    let mut controller =
        HarnessController::new("conformance-error", &[], Some("expected"), None, None).unwrap();
    assert_eq!(
        controller
            .advance(
                "run-source",
                false,
                false,
                &[],
                "expected",
                "source unavailable"
            )
            .unwrap()["action"],
        "failed"
    );
    let mut controller =
        HarnessController::new("conformance-error", &[], Some("expected"), None, None).unwrap();
    assert_eq!(
        controller
            .advance("run-source", true, true, &[], "", "")
            .unwrap()["error"],
        "source runtime unexpectedly succeeded"
    );
    for (source, bytecode, expected) in [
        ("expected", "expected", "expected"),
        ("", "", ""),
        ("a", "b", "a"),
        ("same", "same", "other"),
    ] {
        let mut controller =
            HarnessController::new("conformance-error", &[], Some(expected), None, None).unwrap();
        assert_eq!(
            controller
                .advance("run-source", true, false, &[], source, "stack")
                .unwrap()["action"],
            "compile-bootstrap"
        );
        acknowledge(&mut controller);
        let report = controller
            .advance("run-bytecode", true, false, &[], bytecode, "stack")
            .unwrap();
        assert_eq!(
            report["action"] == "passed",
            source == bytecode && bytecode == expected
        );
    }
    for (source, bytecode, pass) in [
        ("source limit", "vm limit", true),
        ("bad", "vm limit", false),
        ("source limit", "bad", false),
    ] {
        let mut controller =
            HarnessController::new("conformance-limit", &[], None, Some("source"), Some("vm"))
                .unwrap();
        controller
            .advance("run-source", true, false, &[], source, "stack")
            .unwrap();
        acknowledge(&mut controller);
        assert_eq!(
            controller
                .advance("run-bytecode", true, false, &[], bytecode, "stack")
                .unwrap()["action"]
                == "passed",
            pass
        );
    }
    for (output, pass) in [
        (vec!["a\nb".into()], true),
        (vec!["a".into(), "b".into()], false),
    ] {
        let mut controller = HarnessController::new("conformance", &[], None, None, None).unwrap();
        controller
            .advance("run-source", true, true, &["a\nb".into()], "", "")
            .unwrap();
        acknowledge(&mut controller);
        assert_eq!(
            controller
                .advance("run-bytecode", true, true, &output, "", "")
                .unwrap()["action"]
                == "passed",
            pass
        );
    }
    let mut controller =
        HarnessController::new("bootstrap-vm-error", &[], Some("compiler"), None, None).unwrap();
    assert_eq!(
        controller
            .advance(
                "compile-bootstrap",
                false,
                false,
                &[],
                "compiler error",
                "compiler failed"
            )
            .unwrap()["action"],
        "failed"
    );
    let mut controller = HarnessController::new("run", &[], None, None, None).unwrap();
    assert_eq!(
        controller
            .advance("run-source", true, true, &[], "PRIVATE_CANARY", "")
            .unwrap()["error"],
        "inconsistent harness observation"
    );
}

#[test]
fn harness_controller_cumulative_active_budget_and_bounded_transport() {
    let mut controller = HarnessController::new("run", &[], None, None, None).unwrap();
    let before = controller.work;
    assert_eq!(controller.budget, Duration::from_millis(30000));
    assert_eq!(controller.work_budget, 50000000);
    controller.runtime.execution_started_at = Instant::now() - Duration::from_secs(600);
    assert_eq!(controller.current().unwrap()["action"], "run-source");
    assert!(controller.work > before);
    assert!(controller.runtime.max_execution_steps < controller.work_budget);
    assert!(controller.runtime.max_execution_duration <= controller.budget);
    controller.work_budget = controller.work + 1;
    assert!(controller.current().is_err());
    assert!(controller.poisoned);
    assert!(controller.current().is_err());
    let mut controller = HarnessController::new("parse", &[], None, None, None).unwrap();
    controller.elapsed = controller.budget;
    assert!(controller.current().is_err());
    let chunks = ["雪\0\n", ""];
    let Value::TokenBuffer(buffer) = harness_value_buffer(chunks, 6).unwrap() else {
        panic!("expected buffer")
    };
    assert_eq!(buffer.borrow().tokens, chunks);
    assert!(harness_value_buffer(chunks, 5).is_err());
    let Value::TokenBuffer(empty) = harness_value_buffer([], 0).unwrap() else {
        panic!("expected buffer")
    };
    assert!(empty.borrow().tokens.is_empty());
    let Value::TokenBuffer(one) = harness_value_buffer([""], 0).unwrap() else {
        panic!("expected buffer")
    };
    assert_eq!(one.borrow().tokens, [""]);
    assert!(harness_value_buffer(["\0".repeat(100000).as_str()], 4).is_err());
    let mut controller = HarnessController::new("parse", &[], None, None, None).unwrap();
    assert!(controller
        .advance(&"x".repeat(33), true, true, &[], "", "")
        .is_err());
    assert!(controller.current().is_err());
}

#[test]
fn harness_controller_large_raw_chunks_and_empty_chunk_cardinality() {
    let large = "a".repeat(5 * 1024 * 1024);
    let mut controller = HarnessController::new("conformance", &[], None, None, None).unwrap();
    controller
        .advance("run-source", true, true, &[large.clone()], "", "")
        .unwrap();
    acknowledge(&mut controller);
    assert_eq!(
        controller
            .advance("run-bytecode", true, true, &[large], "", "")
            .unwrap()["action"],
        "passed"
    );
    assert!(
        controller.work < 10000,
        "raw payload size must not cause scalar decoding work"
    );
    let mut controller = HarnessController::new("run", &[], None, None, None).unwrap();
    assert_eq!(
        controller
            .advance(
                "run-source",
                true,
                true,
                &vec![String::new(); 100000],
                "",
                ""
            )
            .unwrap()["action"],
        "passed"
    );
    assert!(controller.work < controller.work_budget);
}

#[test]
fn harness_controller_transition_decoder_poisoning() {
    for value in [Value::Number(1), Value::String("{".into()),
        Value::String(serde_json::json!({"kind":"native-harness-check-transition","formatVersion":1,"action":"shell","error":""}).to_string()),
        Value::String(serde_json::json!({"kind":"native-harness-check-transition","formatVersion":1,"action":"passed","error":"PRIVATE_CANARY"}).to_string()),
        Value::String(serde_json::json!({"kind":"native-harness-check-transition","formatVersion":2,"action":"passed","error":""}).to_string())] {
        let mut controller = HarnessController::new("parse", &[], None, None, None).unwrap();
        let error = controller.decode(value).unwrap_err();
        assert!(!error.contains("PRIVATE_CANARY")); assert!(controller.poisoned); assert!(controller.current().is_err());
    }
}

#[test]
fn harness_controller_language_vm_and_sanitized_native() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let directory=env::temp_dir().join(format!("oxide-harness-controller-{:032x}",rand::random::<u128>()));fs::create_dir(&directory).unwrap();
        let mut source=String::new();
        for dependency in [include_str!("../../../runtime/json-string-codec.oox"),include_str!("../../../runtime/harness-controller.oox")] {
            source.push_str(&dependency.split("\nfn main()").next().unwrap().lines().filter(|line| !line.starts_with("import ")).collect::<Vec<_>>().join("\n"));source.push('\n');
        }
        source.push_str(r#"fn main() {
            let controller = NativeHarnessController;
            let codec = JsonStringCodec characters: 8388608;
            let expected = TokenBuffer.new();
            let rows = TokenCursor.new(File.read(Config.get("expected")));
            while [controller not: [rows isEmpty]] { [expected append: [rows next]]; [expected append: [codec decode: [rows next]]]; }
            let large = File.read(Config.get("large"));
            let different = File.read(Config.get("different"));
            [controller configure: Config.get("kind") output: expected errorDeclared: String.equals(Config.get("errorDeclared"), "true") error: File.read(Config.get("error")) sourceDeclared: String.equals(Config.get("sourceDeclared"), "true") sourcePrefix: File.read(Config.get("source")) bytecodeDeclared: String.equals(Config.get("bytecodeDeclared"), "true") bytecodePrefix: File.read(Config.get("bytecode"))];
            println([[controller result] encode]);
            let events = TokenCursor.new(File.read(Config.get("events")));
            while true {
                if [events isEmpty] { [controller configure: "parse" output: TokenBuffer.new() errorDeclared: false error: "" sourceDeclared: false sourcePrefix: "" bytecodeDeclared: false bytecodePrefix: ""]; println([[controller result] encode]); return; }
                let stage = [events next]; let available = String.equals([events next], "true"); let succeeded = String.equals([events next], "true");
                let encodedOutput = [codec decode: [events next]];
                let output = TokenBuffer.new();
                if String.equals(encodedOutput, "@large") { [output append: large]; } else {
                    if String.equals(encodedOutput, "@different") { [output append: different]; } else {
                    let chunks = TokenCursor.new(encodedOutput); while [controller not: [chunks isEmpty]] { [output append: [codec decode: [chunks next]]]; }
                    }
                }
                let error = [codec decode: [events next]]; let diagnostic = [codec decode: [events next]];
                [controller advance: stage available: available succeeded: succeeded output: output error: error diagnostic: diagnostic]; println([[controller result] encode]);
            }
        }"#);
        let fixture=directory.join("fixture.oox");fs::write(&fixture,source).unwrap();
        let compiler=Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        let mut runtime=Runtime::with_options(&compiler,RuntimeOptions{settings:HashMap::from([("compiler.input".into(),fixture.to_string_lossy().into_owned()),("compiler.mode".into(),"bytecode-value".into())]),..RuntimeOptions::default()}.for_compiler_invocation());
        let Value::String(artifact)=runtime.run_main().unwrap()else{panic!("expected artifact")};assert!(artifact.starts_with("oox-bytecode 1\n"),"{artifact}");
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();let receiver=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(c)=vm.send_bytecode_message(receiver,"lower:",vec![BytecodeValue::String(artifact.clone())]).unwrap()else{panic!("expected C")};assert!(!c.starts_with("compiler-error"),"{c}");
        let c_path=directory.join("fixture.c");let binary=directory.join("fixture");fs::write(&c_path,c).unwrap();
        let built=Command::new("cc").args(["-std=c11","-O1","-fsanitize=address,undefined","-fno-sanitize-recover=all"]).arg(&c_path).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
        type Event<'a> = (&'a str,bool,bool,Vec<String>,&'a str,&'a str);
        let ok=|stage| (stage,true,true,vec![],"","");
        let large = "a".repeat(5 * 1024 * 1024);
        let cases:Vec<(&str,Vec<(String,String)>,Option<&str>,Option<&str>,Option<&str>,Vec<Event<'_>>)>=vec![
            ("parse",Vec::new(),None,None,None,vec![ok("parse")]), ("typecheck",Vec::new(),None,None,None,vec![ok("typecheck")]),
            ("run",plan(&[("exact","a"),("prefix","b")]),None,None,None,vec![("run-source",true,true,vec!["a\r\nb\n".into()],"","")]),
            ("vm",plan(&[("exact","雪\0")]),None,None,None,vec![ok("compile-legacy"),("run-source",true,true,vec!["雪\0\n".into()],"","")]),
            ("bootstrap-vm",plan(&[("exact","")]),None,None,None,vec![ok("compile-bootstrap"),("run-bytecode",true,true,vec!["".into()],"","")]),
            ("bootstrap-vm-error",Vec::new(),Some("expected"),None,None,vec![ok("compile-bootstrap"),("run-bytecode",true,false,vec![],"expected error","stack")]),
            ("conformance",Vec::new(),None,None,None,vec![("run-source",true,true,vec!["a\nb".into()],"",""),ok("compile-bootstrap"),("run-bytecode",true,true,vec!["a\nb".into()],"","")]),
            ("conformance-error",Vec::new(),Some(""),None,None,vec![("run-source",true,false,vec![],"","stack"),ok("compile-bootstrap"),("run-bytecode",true,false,vec![],"","stack")]),
            ("conformance-limit",Vec::new(),None,Some("source"),Some("vm"),vec![("run-source",true,false,vec![],"source limit","stack"),ok("compile-bootstrap"),("run-bytecode",true,false,vec![],"vm limit","stack")]),
            ("run",Vec::new(),None,None,None,vec![ok("run-bytecode"),ok("run-source")]),
            ("parse",Vec::new(),None,None,None,vec![ok("parse"),ok("parse")]),
            ("run",plan(&[("exact","")]),None,None,None,vec![("run-source",true,true,vec!["".into()],"","")]),
            ("conformance",Vec::new(),None,None,None,vec![("run-source",true,true,vec!["a\nb".into()],"",""),ok("compile-bootstrap"),("run-bytecode",true,true,vec!["a".into(),"b".into()],"","")]),
            ("conformance-error",Vec::new(),Some("expected"),None,None,vec![ok("run-source")]),
            ("conformance-error",Vec::new(),Some("expected"),None,None,vec![("run-source",false,false,vec![],"expected","unavailable")]),
            ("bootstrap-vm-error",Vec::new(),Some("expected"),None,None,vec![("compile-bootstrap",false,false,vec![],"expected compiler error","compiler failed")]),
            ("bootstrap-vm-error",Vec::new(),Some("expected"),None,None,vec![ok("compile-bootstrap"),ok("run-bytecode")]),
            ("bootstrap-vm-error",Vec::new(),None,None,None,vec![]), ("run\nvm",Vec::new(),None,None,None,vec![]),
            ("run",plan(&[("unknown", "")]),None,None,None,vec![]),
            ("conformance",Vec::new(),None,None,None,vec![("run-source",true,true,vec![large.clone()],"",""),ok("compile-bootstrap"),("run-bytecode",true,true,vec![large.clone()],"","")]),
            ("conformance",Vec::new(),None,None,None,vec![("run-source",true,true,vec!["a".repeat(3*1024*1024)],"",""),ok("compile-bootstrap"),("run-bytecode",true,true,vec![format!("{}b","a".repeat(3*1024*1024-1))],"","")]),
        ];
        for(kind,expected,error,source_prefix,bytecode_prefix,events)in cases{
            let large_size=events.iter().flat_map(|event| &event.3).find(|value| value.len()>1024*1024).map_or(0,String::len);
            let different=if events.iter().flat_map(|event| &event.3).any(|value|value.len()>1024*1024&&value.ends_with('b')){format!("{}b","a".repeat(large_size-1))}else{String::new()};
            let mut controller=HarnessController::new(kind,&expected,error,source_prefix,bytecode_prefix).unwrap();let mut reports=vec![controller.current().unwrap()];
            let mut encoded=Vec::new();for(stage,available,succeeded,output,error,diagnostic)in events{
                reports.push(controller.advance(stage,available,succeeded,&output,error,diagnostic).unwrap());
                encoded.extend([stage.to_string(),available.to_string(),succeeded.to_string(),serde_json::to_string(&if output.first().is_some_and(|value| value.len() > 1024 * 1024) { if output[0].ends_with('b'){"@different".to_string()}else{"@large".to_string()} } else { output.iter().map(|value| serde_json::to_string(value).unwrap()).collect::<Vec<_>>().join("\n") }).unwrap(),serde_json::to_string(error).unwrap(),serde_json::to_string(diagnostic).unwrap()]);
            }
            reports.push(HarnessController::new("parse", &[],None,None,None).unwrap().current().unwrap());
            let expected = expected.iter().flat_map(|(mode, value)| [mode.clone(), serde_json::to_string(value).unwrap()]).collect::<Vec<_>>().join("\n");
            let inputs=[("expected",expected),("error",error.unwrap_or("").into()),("source",source_prefix.unwrap_or("").into()),("bytecode",bytecode_prefix.unwrap_or("").into()),("events",encoded.join("\n")),("large","a".repeat(large_size)),("different",different)];
            let mut settings=HashMap::from([("kind".into(),kind.into()),("errorDeclared".into(),error.is_some().to_string()),("sourceDeclared".into(),source_prefix.is_some().to_string()),("bytecodeDeclared".into(),bytecode_prefix.is_some().to_string())]);
            for(name,text)in &inputs{let path=directory.join(name);fs::write(&path,text).unwrap();settings.insert(name.to_string(),path.to_string_lossy().into_owned());}
            let mut vm=BytecodeVm::parse(&artifact,settings).unwrap();vm.call("main",vec![]).unwrap();assert_eq!(vm.output.iter().map(|v|serde_json::from_str::<JsonValue>(v).unwrap()).collect::<Vec<_>>(),reports);
            let mut command=Command::new(&binary);command.current_dir(&directory).env_clear().env("ASAN_OPTIONS","symbolize=0");for(name,_)in &inputs{command.args(["--source",name]).arg(directory.join(name)).args(["--config",name,name]);}
            command.args(["--config","kind",kind,"--config","errorDeclared",if error.is_some(){"true"}else{"false"},"--config","sourceDeclared",if source_prefix.is_some(){"true"}else{"false"},"--config","bytecodeDeclared",if bytecode_prefix.is_some(){"true"}else{"false"}]);
            let output=command.output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap().lines().map(|v|serde_json::from_str::<JsonValue>(v).unwrap()).collect::<Vec<_>>(),reports);
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
