use super::*;

#[test]
fn scalar_forwarding_selection_refusals_and_atomicity() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut program = crate::imports::load_import_program(&root.join("runtime/scalar-configured-vm.oox")).unwrap();
        program.items.retain(|item| !matches!(item, Item::Function(f) if f.name == "main"));
        let driver = r#"fn main() {
            let vm = ScalarVm limit: 10000;
            [vm setting: "keep" value: "original"];
            println(scalarConfiguredForward(vm));
            println([vm.settingsSeed get: "keep"]);
            println([vm.settingsSeed get: "public"]);
            println([vm.secretSeed get: "credential"]);
        }"#;
        program.items.extend(Parser::new(driver).unwrap().parse_program().unwrap().items);
        typecheck_program(&program).unwrap();
        let cases = [
            (None, None, "", "original", "", ""),
            (Some("public"), Some("credential"), "", "", "value", "bound\nfixture-only"),
            (Some("public\nmissing"), Some("credential"), "runtime-error\nscalar setting grant is unavailable", "original", "", ""),
            (Some("credential"), None, "runtime-error\nprivate binding cannot be forwarded as public configuration", "original", "", ""),
            (Some("public\npublic"), None, "runtime-error\nduplicate scalar forwarding name", "original", "", ""),
            (Some("credential"), Some("credential"), "runtime-error\nduplicate scalar forwarding name", "original", "", ""),
            (None, Some("missing"), "runtime-error\nscalar secret grant is unavailable", "original", "", ""),
            (Some(""), Some(""), "", "", "", ""),
        ];
        for (public, private, diagnostic, keep, value, secret) in cases {
            let mut options = RuntimeOptions::default();
            options.settings.insert("public".into(), "value".into());
            options.secrets.insert("credential".into(), "fixture-only".into());
            if let Some(names) = public { options.settings.insert("scalar.settings".into(), names.into()); }
            if let Some(names) = private { options.settings.insert("scalar.secrets".into(), names.into()); }
            let expected = vec![diagnostic, keep, value, secret];
            let mut runtime = Runtime::with_options(&program, options.clone());
            runtime.run_main().unwrap();
            assert_eq!(runtime.output, expected, "public={public:?} private={private:?}");
            assert_eq!(execute_bytecode_for_host_with_options(&compiler_bytecode_summary(&program), options).unwrap(), expected);
        }
    }).unwrap().join().unwrap();
}
