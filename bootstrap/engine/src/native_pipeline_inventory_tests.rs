use super::*;
use sha2::Digest;

#[test]
fn native_package_publication_preflights_exact_filename_byte_limit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-package-compiler.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new("fn main() { let compiler = NativePackageCompiler; let sources = [compiler sources: Config.get(\"manifest\")]; println([sources count]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    for bytes in [255, 256] {
        let path = format!("{}.oox", "a".repeat(bytes - ".oox.ooxbc".len()));
        let manifest = format!("name \"boundary\"\nexample \"{path}\"\n");
        let settings = HashMap::from([("manifest".into(), manifest), ("package.output".into(), "/private/output".into())]);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions {settings: settings.clone(), ..RuntimeOptions::default()});
        let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
        if bytes == 255 {
            runtime.run_main().unwrap();vm.call("main", vec![]).unwrap();
            assert_eq!(runtime.output, vec!["1"]);assert_eq!(vm.output, runtime.output);
        } else {
            assert!(runtime.run_main().unwrap_err().to_string().contains("artifact filename limit exceeded"));
            assert!(vm.call("main", vec![]).unwrap_err().contains("artifact filename limit exceeded"));
            assert!(runtime.output.is_empty());assert!(vm.output.is_empty());
        }
    }
}

#[test]
fn native_package_publication_uses_existing_names_and_literal_output_locators() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-package-compiler.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new("fn main() { let compiler = NativePackageCompiler; println([compiler artifact: \"compiler/ooxc.oox\"]); println([compiler artifact: \"lib/module.oox\"]); let args = [compiler workerArguments: \"lib/module.oox\"]; println([args encode]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let settings = HashMap::from([("package.output".into(), "/private/output space; literal".into()), ("package.work".into(), "/private/work".into()), ("package.capture".into(), "/private/capture".into()), ("package.body".into(), "/private/body".into())]);
    let mut runtime = Runtime::with_options(&program, RuntimeOptions {settings: settings.clone(), ..RuntimeOptions::default()});
    runtime.run_main().unwrap();
    assert_eq!(execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&program), settings).unwrap(), runtime.output);
    assert_eq!(&runtime.output[..2], ["ooxc.oox.ooxbc", "lib__module.oox.ooxbc"]);
    let args: Vec<String> = serde_json::from_str(&runtime.output[2]).unwrap();
    assert_eq!(args[4], "publish");
    assert_eq!(&args[args.len()-3..], ["--config", "compiler.artifact.output", "/private/output space; literal/lib__module.oox.ooxbc"]);
}

#[test]
fn native_package_worker_arguments_preserve_literal_locators_and_receipt_mode() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-package-compiler.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new("fn main() { let compiler = NativePackageCompiler; let args = [compiler workerArguments: \"main.oox\"]; println([args encode]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let work = "/private/work space; literal";
    let settings = HashMap::from([("package.capture".into(), "/private/capture tool".into()), ("package.body".into(), "/private/body tool".into()), ("package.work".into(), work.into())]);
    let mut runtime = Runtime::with_options(&program, RuntimeOptions {settings: settings.clone(), ..RuntimeOptions::default()});
    runtime.run_main().unwrap();
    assert_eq!(execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&program), settings).unwrap(), runtime.output);
    let args: Vec<String> = serde_json::from_str(&runtime.output[0]).unwrap();
    assert_eq!(args, vec!["--resource-profile", "compiler", "--config", "compiler.mode", "receipt", "--config", "compiler.input", "main.oox", "--execute", "compiler.pipeline.capture", "/private/capture tool", "--execute", "compiler.pipeline.body", "/private/body tool", "--execute-directory", "compiler.lowering.work", work, "--output", "compiler.pipeline.entry", "/private/work space; literal/compiler-entry.txt", "--output", "compiler.pipeline.receipt", "/private/work space; literal/compiler-capture.json"]);
}

#[test]
fn native_pipeline_receipt_mode_requires_no_artifact_publication_grant() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-compiler-pipeline.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new("fn main() { let pipeline = NativeCompilerPipeline; let args = [pipeline bodyArguments: Config.get(\"digest\") mode: Config.get(\"mode\")]; println([args encode]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    for mode in ["receipt", "bytecode", "compile", "publish"] {
        let settings = HashMap::from([("digest".into(), "a".repeat(64)), ("mode".into(), mode.into()), ("compiler.artifact.output".into(), "/private/artifact.ooxbc".into())]);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions {settings: settings.clone(), ..RuntimeOptions::default()});
        runtime.run_main().unwrap();
        assert_eq!(execute_bytecode_for_host_with_settings(&artifact, settings).unwrap(), runtime.output);
        let args: Vec<String> = serde_json::from_str(&runtime.output[0]).unwrap();
        let position = args.iter().position(|a| a == "compiler.mode").unwrap();
        assert_eq!(args[position + 1], if mode == "compile" {"stage"} else {mode});
        assert_eq!(args.iter().any(|a| a == "--output"), mode == "compile" || mode == "publish");
        if mode == "publish" { assert_eq!(args.last().unwrap(), "/private/artifact.ooxbc"); }
        assert!(!args.iter().any(|a| a == "--execute"));
        assert!(args.windows(2).any(|a| a == ["compiler.capture.expected_sha256", &"a".repeat(64)]));
    }
}

#[test]
fn native_pipeline_framing_preserves_exact_text_and_refuses_invalid_envelopes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-compiler-pipeline.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new("fn main() { let pipeline = NativeCompilerPipeline; println([pipeline text: Config.get(\"input\")]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    for (input, expected) in [
        ("\n", Some("")), ("hello\n", Some("hello")),
        ("hello\n\n", Some("hello\n")), ("\n\n", Some("\n")),
        ("é雪\nline\n", Some("é雪\nline")), ("\0\n", Some("\0")),
        ("", None), ("hello", None), ("hello\r\n", None), ("a\rb\n", None),
    ] {
        let settings = HashMap::from([("input".into(), input.into())]);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions {settings: settings.clone(), ..RuntimeOptions::default()});
        let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
        if let Some(expected) = expected {
            runtime.run_main().unwrap();
            vm.call("main", vec![]).unwrap();
            assert_eq!(runtime.output, vec![expected.to_string()]);
            assert_eq!(vm.output, runtime.output);
        } else {
            assert!(runtime.run_main().unwrap_err().to_string().contains("invalid compiler pipeline output framing"));
            assert!(vm.call("main", vec![]).unwrap_err().contains("invalid compiler pipeline output framing"));
            assert!(runtime.output.is_empty());
            assert!(vm.output.is_empty());
        }
    }
}

#[test]
fn bytecode_function_references_respect_local_and_parameter_shadowing() {
    let source = r#"
        fn marker() -> String { return "function"; }
        fn echo(marker: String) -> String { return marker; }
        class Holder {
            var value: String;
            init marker: String { self.value = marker; }
            msg echo marker: String -> String { return marker; }
            msg read -> String { return self.value; }
        }
        fn main() {
            println(echo("parameter"));
            let holder = Holder marker: "initializer";
            println([holder read]);
            println([holder echo: "message"]);
            if true { let marker = "branch"; println(marker); }
            let callback = marker;
            let marker = "local";
            println(marker);
            let main = "entry-local";
            println(main);
        }
    "#;
    let program = Parser::new(source).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let mut runtime = Runtime::new(&program);
    runtime.run_main().unwrap();
    let artifact = compiler_bytecode_summary(&program);
    assert!(artifact.contains("push_function marker"));
    assert_eq!(execute_bytecode_for_host_with_settings(&artifact, HashMap::new()).unwrap(), runtime.output);
    assert_eq!(runtime.output, vec!["parameter", "initializer", "message", "branch", "local", "entry-local"]);
}

#[test]
fn native_package_compiler_plan_and_pin_guards_match_source_and_vm() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-package-compiler.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new(r#"fn main() {
        let compiler = NativePackageCompiler;
        if String.equals(Config.get("mode"), "plan") {
            let sources = [compiler sources: Config.get("manifest")];
            println([sources join]);
        } else {
            [compiler compile: Config.get("manifest") expected: Config.get("pin")];
        }
    }"#).unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    let manifest = "name \"fixture\"\nversion \"1\"\ncompiler \"compiler.oox\"\nexample \"main.oox\"\nlibrary \"helper.oox\"\ntypecheck_set \"linked.oox\"\n";
    for (text, mode, pin, diagnostic) in [
        (manifest, "plan", "", ""),
        ("name \"empty\"", "plan", "", "native package has no sources"),
        ("source \"../PRIVATE_PATH_CANARY\"", "plan", "", "invalid native package manifest"),
        ("name \"collision\"\nexample \"lib/a.oox\"\nexample \"lib__a.oox\"\n", "plan", "", "native package artifact path collision"),
        (manifest, "compile", "invalid", "invalid package manifest pin"),
        (manifest, "compile", &"0".repeat(64), "package manifest digest mismatch"),
    ] {
        let settings = HashMap::from([("manifest".into(), text.into()), ("mode".into(), mode.into()), ("pin".into(), pin.into())]);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions {settings:settings.clone(),..RuntimeOptions::default()});
        let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
        if diagnostic.is_empty() {
            runtime.run_main().unwrap();vm.call("main", vec![]).unwrap();
            let expected=vec!["compiler.oox\nmain.oox\nhelper.oox".to_string()];assert_eq!(runtime.output,expected);assert_eq!(vm.output,expected);
        } else {
            let error=runtime.run_main().unwrap_err().to_string();assert!(error.contains(diagnostic),"{error}");assert!(!error.contains("PRIVATE_PATH_CANARY"));assert!(runtime.output.is_empty());
            let error=vm.call("main",vec![]).unwrap_err();assert!(error.contains(diagnostic),"{error}");assert!(!error.contains("PRIVATE_PATH_CANARY"));assert!(vm.output.is_empty());
        }
    }
}

#[test]
fn staged_layout_policy_requires_exact_paths_modes_and_single_link_files() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/staged-image-layout.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    let base = program.items.clone();
    program.items.extend(Parser::new("fn main() { let policy = NativeImageIntegrity; println([policy pipelinePaths]); }").unwrap().parse_program().unwrap().items);
    let mut runtime = Runtime::new(&program); runtime.run_main().unwrap();
    let mut paths: Vec<String> = runtime.output[0].lines().map(str::to_owned).collect();
    paths.extend(["", "bin", "share", "src", "src/compiler", "src/runtime", "manifest.json"].map(str::to_owned));
    let entries = paths.iter().map(|path| {
        let directory = ["", "bin", "share", "src", "src/compiler", "src/runtime"].contains(&path.as_str());
        serde_json::json!({"path":path,"kind":if directory {"directory"} else {"file"},"mode":if directory {448} else if path.starts_with("bin/") {493} else {384},"links":if directory {2} else {1},"identity":"1:2","bytes":1,"uid":0,"gid":0,"mtime":"0:0","ctime":"0:0"})
    }).collect::<Vec<_>>();
    assert_eq!(entries.len(),39);
    let original = serde_json::json!({"formatVersion":1,"entries":entries});
    program.items=base;
    program.items.extend(Parser::new("fn main() { let policy = StagedImageLayout; println([policy verify: Config.get(\"snapshot\")]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact=compiler_bytecode_summary(&program);
    let mut cases=vec![(original.to_string(),"")];
    let mut public=original.clone();
    for record in public["entries"].as_array_mut().unwrap() {record["mode"]=serde_json::json!(if record["kind"]=="directory"||record["path"].as_str().unwrap().starts_with("bin/"){365}else{292});}
    cases.push((public.to_string(),""));
    for (key,value,diagnostic) in [
        ("mode",serde_json::json!(511),"invalid staged file permissions"),
        ("mode",serde_json::json!(2541),"invalid staged file permissions"),
        ("links",serde_json::json!(2),"invalid staged file links"),
        ("kind",serde_json::json!("other"),"invalid staged layout kind"),
        ("path",serde_json::json!("PRIVATE_PATH_CANARY"),"unexpected staged layout path"),
        ("bytes",serde_json::json!("1"),"invalid staged layout metadata"),
    ] {let mut changed=original.clone();changed["entries"][0][key]=value;cases.push((changed.to_string(),diagnostic));}
    let mut missing=original.clone();missing["entries"].as_array_mut().unwrap().pop();cases.push((missing.to_string(),"invalid staged layout inventory"));
    let mut duplicate=original.clone();duplicate["entries"][38]=duplicate["entries"][0].clone();cases.push((duplicate.to_string(),"duplicate staged layout path"));
    cases.push((original.to_string().replace("\"formatVersion\":1","\"formatVersion\":1,\"formatVersion\":1"),"invalid staged layout JSON"));
    for (text,diagnostic) in cases {
        let settings=HashMap::from([("snapshot".into(),text)]);
        let mut runtime=Runtime::with_options(&program,RuntimeOptions{settings:settings.clone(),..RuntimeOptions::default()});
        runtime.run_main().unwrap();assert_eq!(runtime.output,vec![diagnostic.to_string()]);
        assert_eq!(execute_bytecode_for_host_with_settings(&artifact,settings).unwrap(),vec![diagnostic.to_string()]);
    }
}

#[test]
fn staged_inventory_digest_is_bound_in_source_and_vm_without_payload_grants() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-image-integrity.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    let base = program.items.clone();
    program.items.extend(Parser::new("fn main() { let policy = NativeImageIntegrity; println([policy pipelinePaths]); }").unwrap().parse_program().unwrap().items);
    let mut runtime = Runtime::new(&program);
    runtime.run_main().unwrap();
    let paths: Vec<String> = runtime.output[0].lines().map(str::to_owned).collect();
    assert_eq!(paths.len(), 32);
    let payload_hash = format!("{:x}", Sha256::digest(b"fixture"));
    let mut compiler_paths: Vec<_> = paths.iter().filter(|p| !["bin/oox", "share/bootstrap-verification.json"].contains(&p.as_str())).cloned().collect();
    compiler_paths.sort();
    assert_eq!(compiler_paths.len(), 30);
    let rows = compiler_paths.iter().map(|p| format!("{p}\t7\t{payload_hash}\n")).collect::<String>();
    let inventory = format!("{:x}", Sha256::digest(rows.as_bytes()));
    let original = serde_json::json!({"formatVersion":4,"kind":"objective-oxide-native-compiler","platform":"darwin","architecture":"arm64","entrypoint":"bin/oox-native","commandEntrypoint":"bin/oox","installedRustCommandReplaced":false,"modes":["bytecode","lower","compile"],"commands":["bytecode","compile","lower","build","run","serve"],"files":paths.iter().map(|path|serde_json::json!({"path":path,"bytes":7,"sha256":payload_hash})).collect::<Vec<_>>()});
    program.items = base;
    program.items.extend(Parser::new(r#"fn main() {
        let policy = NativeImageIntegrity;
        let verifier = [policy pipelineInventory: Config.get("inventory")];
        println([verifier verify: Config.get("manifest") expected: Config.get("expected") platform: "darwin" architecture: "arm64"]);
    }"#).unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    let mut cases = vec![(original.clone(), inventory.clone(), "")];
    let mut reversed = original.clone(); reversed["files"].as_array_mut().unwrap().reverse();
    cases.push((reversed, inventory.clone(), ""));
    let mut changed = original.clone(); changed["files"][1]["sha256"] = serde_json::json!("0".repeat(64));
    cases.push((changed, inventory.clone(), "staged compiler inventory pin mismatch"));
    let mut excluded = original.clone();
    for record in excluded["files"].as_array_mut().unwrap() {
        if ["bin/oox", "share/bootstrap-verification.json"].contains(&record["path"].as_str().unwrap()) { record["sha256"] = serde_json::json!("0".repeat(64)); }
    }
    cases.push((excluded, inventory.clone(), ""));
    cases.push((original.clone(), "0".repeat(64), "staged compiler inventory pin mismatch"));
    cases.push((original.clone(), "invalid".into(), "invalid staged inventory pin"));
    let mut excessive = original.clone(); for record in excessive["files"].as_array_mut().unwrap() { record["bytes"] = serde_json::json!(600000); }
    cases.push((excessive, inventory.clone(), "staged retained snapshot byte limit exceeded"));
    let mut batch = original.clone(); batch["files"][0]["bytes"] = serde_json::json!(8388608);
    cases.push((batch, inventory.clone(), "staged snapshot exceeds native batch budget"));
    let mut missing = original.clone(); missing["files"].as_array_mut().unwrap().pop();
    cases.push((missing, inventory.clone(), "invalid image file inventory"));
    let mut duplicate = original.clone(); duplicate["files"][31] = duplicate["files"][30].clone();
    cases.push((duplicate, inventory.clone(), "duplicate image path"));
    for (document, pin, diagnostic) in cases {
        let text = document.to_string();
        let settings = HashMap::from([("manifest".into(), text.clone()), ("expected".into(), format!("{:x}", Sha256::digest(text.as_bytes()))), ("inventory".into(), pin)]);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
        runtime.run_main().unwrap();
        assert_eq!(runtime.output, vec![diagnostic.to_string()]);
        assert_eq!(execute_bytecode_for_host_with_settings(&artifact, settings).unwrap(), vec![diagnostic.to_string()]);
    }
}

#[test]
fn staged_image_tool_refuses_unknown_operations_in_source_and_vm() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let program = crate::imports::load_import_program(&root.join("runtime/staged-image-tool-driver.oox")).unwrap();
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    for operation in ["", "verify", "publish-image", "PRIVATE_OPERATION_CANARY"] {
        let settings = HashMap::from([("operation".into(), operation.into())]);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
        let error = runtime.run_main().unwrap_err().to_string();
        assert!(error.contains("unsupported staged image operation"), "{error}");
        assert!(!error.contains("PRIVATE_OPERATION_CANARY"));
        assert!(runtime.output.is_empty());
        let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
        let error = vm.call("main", vec![]).unwrap_err();
        assert!(error.contains("unsupported staged image operation"), "{error}");
        assert!(!error.contains("PRIVATE_OPERATION_CANARY"));
        assert!(vm.output.is_empty());
    }
}

#[test]
fn staged_bootstrap_evidence_binds_receipt_and_inventory_in_source_and_vm() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/staged-bootstrap-evidence.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new(r#"fn main() {
        let evidence = StagedBootstrapEvidence;
        println([evidence verify: Config.get("evidence") receipt: Config.get("receipt") inventory: Config.get("inventory") platform: "darwin" architecture: "arm64"]);
    }"#).unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    let original = serde_json::json!({"formatVersion":1,"kind":"objective-oxide-staged-bootstrap","platform":"darwin","architecture":"arm64","buildReceiptSha256":"a".repeat(64),"compilerInventorySha256":"b".repeat(64),"stages":4,"checks":84,"secondGenerationExecuted":true,"exactReproduction":true,"physicalResourceAcceptance":false,"producerAuthenticated":false,"installed":false,"deployed":false,"imageExported":false,"productionAccepted":false});
    let mut cases = vec![(original.to_string(), "")];
    for (field,value,diagnostic) in [
        ("buildReceiptSha256",serde_json::json!("0".repeat(64)),"staged evidence receipt mismatch"),
        ("compilerInventorySha256",serde_json::json!("0".repeat(64)),"staged evidence inventory mismatch"),
        ("secondGenerationExecuted",serde_json::json!(false),"incomplete staged bootstrap proof"),
        ("checks",serde_json::json!("84"),"invalid staged evidence check count"),
        ("productionAccepted",serde_json::json!(true),"invalid staged acceptance claim"),
    ] {let mut changed=original.clone();changed[field]=value;cases.push((changed.to_string(),diagnostic));}
    for (text,diagnostic) in cases {
        let settings=HashMap::from([("evidence".into(),text),("receipt".into(),"a".repeat(64)),("inventory".into(),"b".repeat(64))]);
        let mut runtime=Runtime::with_options(&program,RuntimeOptions {settings:settings.clone(),..RuntimeOptions::default()});
        runtime.run_main().unwrap();assert_eq!(runtime.output,vec![diagnostic.to_string()]);
        assert_eq!(execute_bytecode_for_host_with_settings(&artifact,settings).unwrap(),vec![diagnostic.to_string()]);
    }
}

#[test]
fn staged_inventory_profile_rejects_invalid_manifests_in_source_and_vm() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program = crate::imports::load_import_program(&root.join("runtime/native-image-integrity.oox")).unwrap();
    program.items.retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new(r#"fn main() {
        let verifier = NativeImageIntegrity;
        let pipeline = [verifier pipeline];
        if String.equals(Config.get("profile"), "selected") {
            pipeline = [verifier pipelineFile: "../escape"];
        }
        println([pipeline verify: "{" expected: Bytes.sha256(Bytes.fromUtf8("{")) platform: "darwin" architecture: "arm64"]);
        if String.equals(Config.get("profile"), "legacy") {
            println([verifier verify: Config.get("manifest") expected: Config.get("expected") platform: "darwin" architecture: "arm64"]);
        } else {
            println([pipeline verify: Config.get("manifest") expected: Config.get("expected") platform: "darwin" architecture: "arm64"]);
        }
    }"#).unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    let original = serde_json::json!({"formatVersion":4,"kind":"objective-oxide-native-compiler","platform":"darwin","architecture":"arm64","entrypoint":"bin/oox-native","commandEntrypoint":"bin/oox","installedRustCommandReplaced":false,"modes":["bytecode","lower","compile"],"commands":["bytecode","compile","lower","build","run","serve"],"files":[]});
    let mut cases = vec![(original.to_string(), "pipeline", "invalid image file inventory")];
    for (field, value, diagnostic) in [
        ("formatVersion", serde_json::json!(3), "unsupported image manifest format"),
        ("formatVersion", serde_json::json!("4"), "unsupported image manifest format"),
        ("kind", serde_json::json!("private-canary"), "invalid image manifest kind"),
        ("installedRustCommandReplaced", serde_json::json!(true), "invalid image Rust boundary claim"),
        ("entrypoint", serde_json::json!("bin/old"), "invalid image entrypoint"),
        ("extra", serde_json::json!("private-canary"), "invalid image manifest schema"),
    ] {
        let mut value_json = original.clone(); value_json[field] = value;
        cases.push((value_json.to_string(), "pipeline", diagnostic));
    }
    cases.push((original.to_string(), "legacy", "unsupported image manifest format"));
    cases.push((original.to_string(), "selected", "invalid image snapshot selection"));
    cases.push((original.to_string().replace("\"formatVersion\":4", "\"formatVersion\":4,\"formatVersion\":4"), "pipeline", "invalid image manifest schema"));
    for (text, profile, diagnostic) in cases {
        let settings = HashMap::from([("manifest".into(), text.clone()), ("expected".into(), format!("{:x}", Sha256::digest(text.as_bytes()))), ("profile".into(), profile.into())]);
        let mut runtime = Runtime::with_options(&program, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
        runtime.run_main().unwrap();
        let expected = vec!["invalid image manifest JSON".to_string(), diagnostic.to_string()];
        assert_eq!(runtime.output, expected);
        assert_eq!(execute_bytecode_for_host_with_settings(&artifact, settings).unwrap(), expected);
    }
}
