use super::*;
use std::collections::BTreeMap;

type Binding<'a> = (usize, &'a str, bool);

fn metadata(profiles: &[(usize, &str)], bindings: &[Binding<'_>]) -> String {
    profiles.iter().map(|(scope, key)| serde_json::json!({"scope":scope,"key":key,"kind":"profile"}).to_string())
        .chain(bindings.iter().enumerate().map(|(index, (scope, key, secret))|
            serde_json::json!({"scope":scope,"key":key,"kind":if *secret {"secret"}else{"setting"},"index":index}).to_string()))
        .collect::<Vec<_>>().join("\n")
}

fn reference(
    profiles: &[(usize, &str)],
    rows: &[Binding<'_>],
    selected: Option<&str>,
) -> Option<BTreeMap<String, usize>> {
    let scope = match selected {
        None => None,
        Some(name) => Some(profiles.iter().find(|(_, key)| *key == name)?.0),
    };
    let mut settings = BTreeMap::new();
    let mut secrets = BTreeMap::new();
    for (index, (candidate, key, secret)) in rows.iter().enumerate().filter(|(_, row)| row.0 == 0) {
        let _ = candidate;
        if *secret {
            secrets.insert((*key).to_owned(), index);
        } else {
            settings.insert((*key).to_owned(), index);
        }
    }
    if let Some(scope) = scope {
        for (index, (_, key, _)) in rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.0 == scope && !row.2)
        {
            settings.insert((*key).to_owned(), index);
            secrets.remove(*key);
        }
        for (index, (_, key, _)) in rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.0 == scope && row.2)
        {
            secrets.insert((*key).to_owned(), index);
        }
    }
    for key in secrets.keys() {
        settings.remove(key);
    }
    settings.extend(secrets);
    Some(settings)
}

#[test]
fn package_configuration_selection_matches_independent_overlay_reference() {
    let profiles = [(1, "local"), (2, "inactive")];
    for key in ["ab", "ba", "雪", "a\"b\\c\n\0"] {
        for base in 0..4 {
            for overlay in 0..4 {
                let mut rows = Vec::new();
                for (scope, mode) in [(0, base), (1, overlay), (2, 3)] {
                    if mode == 1 || mode == 3 {
                        rows.push((scope, key, false));
                    }
                    if mode == 2 || mode == 3 {
                        rows.push((scope, key, true));
                    }
                }
                for selected in [None, Some("local"), Some("inactive")] {
                    let report =
                        package_configuration_for_host(&metadata(&profiles, &rows), selected)
                            .unwrap();
                    assert_eq!(report["valid"], true, "{}", report["error"]);
                    assert_eq!(
                        serde_json::from_value::<BTreeMap<String, usize>>(
                            report["bindings"].clone()
                        )
                        .unwrap(),
                        reference(&profiles, &rows, selected).unwrap()
                    );
                }
            }
        }
    }
    for profiles in [vec![(1, "local"), (2, "local")], vec![(1, "")]] {
        let rows = [
            (0, "key", false),
            (1, "key", false),
            (1, "key", false),
            (2, "key", true),
        ];
        let rows = if profiles.len() == 1 {
            &rows[..3]
        } else {
            &rows[..]
        };
        let selected = Some(profiles[0].1);
        let report = package_configuration_for_host(&metadata(&profiles, rows), selected).unwrap();
        assert_eq!(report["valid"], true);
        assert_eq!(
            serde_json::from_value::<BTreeMap<String, usize>>(report["bindings"].clone()).unwrap(),
            reference(&profiles, rows, selected).unwrap()
        );
    }
}

#[test]
fn package_configuration_selection_bounds_refusal_and_recovery() {
    let keys = (0..4096)
        .map(|index| format!("k{index:04}"))
        .collect::<Vec<_>>();
    let rows = keys
        .iter()
        .map(|key| (0, key.as_str(), false))
        .collect::<Vec<_>>();
    let report = package_configuration_for_host(&metadata(&[], &rows), None).unwrap();
    assert_eq!(report["valid"], true);
    assert_eq!(report["bindings"].as_object().unwrap().len(), 4096);
    for text in [
        metadata(&[], &[(1,"key",false)]),
        metadata(&[(1,"local")], &[]),
        (0..4097).map(|i|serde_json::json!({"scope":0,"kind":"setting","key":i.to_string(),"index":i}).to_string()).collect::<Vec<_>>().join("\n"),
        "{\"kind\":\"PRIVATE_CANARY\",\"scope\":0}".into(),
        "{\"kind\":\"setting\",\"scope\":-9223372036854775808,\"key\":\"a\",\"index\":0}".into(),
        "{\"kind\":\"setting\",\"scope\":0,\"key\":\"a\",\"index\":4096}".into(),
        "{\"kind\":\"profile\",\"scope\":1,\"key\":\"local\"}\n{\"kind\":\"profile\",\"scope\":1,\"key\":\"local\"}".into(),
        "{\"kind\":\"setting\",\"scope\":0,\"key\":\"a\",\"index\":0}\n{\"kind\":\"secret\",\"scope\":0,\"key\":\"b\",\"index\":0}".into(),
    ] {
        let report=package_configuration_for_host(&text,Some("PRIVATE_CANARY")).unwrap();
        assert_eq!(report["valid"],false);
        assert!(report.get("bindings").is_none());
        assert!(!report["error"].as_str().unwrap().contains("PRIVATE_CANARY"));
        assert_eq!(package_configuration_for_host("",None).unwrap()["bindings"],serde_json::json!({}));
    }
    for text in [
        "{",
        "[]",
        "{\"kind\":false}",
        r#"{"kind":"setting","scope":0,"key":"a","index":0,}"#,
        r#"{"kind":"setting","scope":0,"key":"a","index":0}x"#,
        r#"{"kind":"setting","scope":0,"key":"a","index":0,"\u006bey":"b"}"#,
        r#"{"kind":"setting","scope":0.0,"key":"a","index":0}"#,
        r#"{"kind":"setting","scope":0,"key":"a","index":1e0}"#,
        r#"{"kind":"setting","scope":0,"key":"a","index":-0}"#,
        r#"{"kind":"setting","scope":0,"key":"a","index":0,"unknown":"PRIVATE_CANARY"}"#,
        r#"{"kind":"setting" "scope":0,"key":"a","index":0}"#,
        r#"{"kind":"setting","scope":0,"key":"a","index":0,,}"#,
    ] {
        assert!(package_configuration_for_host(text, None).is_err());
    }
    assert!(package_configuration_for_host(&"x".repeat(8 * 1024 * 1024 + 1), None).is_err());
    assert!(package_configuration_for_host("\0", None).is_err());
    assert!(package_configuration_for_host("", Some(&"x".repeat(16385))).is_err());
}

#[test]
fn package_configuration_selection_language_vm_and_sanitized_native() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let directory=env::temp_dir().join(format!("oxide-package-configuration-{:032x}",rand::random::<u128>()));fs::create_dir(&directory).unwrap();
        let dependencies = [include_str!("../../../runtime/json-string-codec.oox"), include_str!("../../../runtime/json-syntax-parser.oox")].map(|source| source.split("\nfn main()").next().unwrap().lines().filter(|line| !line.starts_with("import ")).collect::<Vec<_>>().join("\n")).join("\n");
        let source=format!("{}\n{}\n{}\n{}\nfn main() {{ println(nativePackageConfigurationForHost(File.read(Config.get(\"input\")),Config.get(\"selected\"),String.equals(Config.get(\"requested\"),\"true\"))); }}",
            dependencies,
            include_str!("../../../runtime/source-path.oox").strip_suffix("\nfn main() {\n\n}\n").unwrap(),
            include_str!("../../../runtime/native-package-manifest.oox").strip_prefix("import \"source-path.oox\";\n").unwrap(),
            include_str!("../../../runtime/package-configuration.oox").lines().filter(|line| !line.starts_with("import ")).collect::<Vec<_>>().join("\n"));
        let fixture=directory.join("fixture.oox");fs::write(&fixture,source).unwrap();
        let compiler=Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        let mut runtime=Runtime::with_options(&compiler,RuntimeOptions{settings:HashMap::from([("compiler.input".into(),fixture.to_string_lossy().into_owned()),("compiler.mode".into(),"bytecode-value".into())]),..RuntimeOptions::default()}.for_compiler_invocation());
        let Value::String(artifact)=runtime.run_main().unwrap()else{panic!("expected artifact")};assert!(artifact.starts_with("oox-bytecode 1\n"),"{artifact}");
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();let receiver=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(c)=vm.send_bytecode_message(receiver,"lower:",vec![BytecodeValue::String(artifact.clone())]).unwrap()else{panic!("expected C")};assert!(!c.starts_with("compiler-error"),"{c}");
        let c_path=directory.join("fixture.c");let binary=directory.join("fixture");fs::write(&c_path,c).unwrap();
        let built=Command::new("cc").args(["-std=c11","-O1","-fsanitize=address,undefined","-fno-sanitize-recover=all"]).arg(&c_path).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
        let profiles=[(1,"local"),(2,"inactive")];let rows=[(0,"ab",false),(0,"ba",true),(1,"ab",true),(1,"ba",false),(2,"ab",true),(1,"雪\n\0",false)];
        let keys=(0..4096).map(|i|format!("k{i:04}")).collect::<Vec<_>>();let maximum=keys.iter().map(|k|(0,k.as_str(),false)).collect::<Vec<_>>();
        let selected_maximum=keys[..4095].iter().map(|k|(1,k.as_str(),false)).collect::<Vec<_>>();
        let cases=vec![(metadata(&profiles,&rows),None),(metadata(&profiles,&rows),Some("local")),(metadata(&profiles,&rows),Some("inactive")),(metadata(&profiles,&rows),Some("PRIVATE_CANARY")),(metadata(&[],&maximum),None),(metadata(&[(1,"local")],&selected_maximum),Some("local")),(String::new(),None)];
        let input=directory.join("metadata");
        for(text,selected)in cases{
            fs::write(&input,&text).unwrap();let expected=package_configuration_for_host(&text,selected).unwrap();
            let settings=HashMap::from([("input".into(),input.to_string_lossy().into_owned()),("selected".into(),selected.unwrap_or("").into()),("requested".into(),selected.is_some().to_string())]);
            let mut vm=BytecodeVm::parse(&artifact,settings).unwrap();vm.call("main",vec![]).unwrap();assert_eq!(serde_json::from_str::<JsonValue>(&vm.output[0]).unwrap(),expected);
            let output=Command::new(&binary).current_dir(&directory).env_clear().env("ASAN_OPTIONS","symbolize=0").args(["--source","metadata"]).arg(&input).args(["--config","input","metadata","--config","selected",selected.unwrap_or(""),"--config","requested",if selected.is_some(){"true"}else{"false"}]).output().unwrap();
            assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(serde_json::from_slice::<JsonValue>(&output.stdout).unwrap(),expected);
        }
        for text in [r#"{"kind":"setting","scope":0,"key":"PRIVATE_CANARY","index":0,}"#,
            r#"{"kind":"setting","scope":0,"key":"PRIVATE_CANARY","index":0,"\u006bey":"b"}"#,
            r#"{"kind":"setting","scope":0,"key":"PRIVATE_CANARY","index":1e0}"#] {
            fs::write(&input,text).unwrap();
            let output=Command::new(&binary).current_dir(&directory).env_clear().env("ASAN_OPTIONS","symbolize=0").args(["--source","metadata"]).arg(&input).args(["--config","input","metadata","--config","selected","","--config","requested","false"]).output().unwrap();
            assert!(!output.status.success());assert!(output.stdout.is_empty());
            let error=String::from_utf8_lossy(&output.stderr);assert!(error.contains("invalid configuration record"),"{error}");assert!(!error.contains("PRIVATE_CANARY"));assert!(!error.contains("Sanitizer"));
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
