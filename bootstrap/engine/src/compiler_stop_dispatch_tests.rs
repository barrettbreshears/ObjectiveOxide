use super::*;

fn versions() -> [String; 2] {
    let mut source = include_str!("../../../compiler/ooxc.oox").to_owned();
    let patches: Vec<(String, String)> = serde_json::from_str(include_str!("compiler_stop_dispatch_candidate.json")).unwrap();
    for (before, after) in &patches {
        if source.contains(after) { source = source.replace(after, before); }
        assert_eq!(source.matches(before).count(), 1);
    }
    let mut candidate = source.clone();
    for (before, after) in patches { candidate = candidate.replace(&before, &after); }
    [source, candidate]
}

#[test]
fn compiler_stop_dispatch_matches_frozen_scans_and_native_profiles() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let versions = versions();
        let mut cases = Vec::new();
        for a in ["", "lbrace", "rbrace", "let", "var", "class", "brace", "lbrace_suffix", "ident x", "雪", "\0", "\r"] {
            for b in ["", "lbrace", "rbrace", "let\nident x\neq\nnumber 1\nsemicolon"] {
                for kind in ["block", "skip", "scope", "position", "type"] {
                    let body = format!("{a}\n{b}\nclass\nident C\nlbrace\nvar\nident field\ncolon\nident String\nsemicolon\nlbrace\nrbrace\nrbrace\nident tail");
                    cases.push(serde_json::json!({"kind":kind,"body":body}).to_string());
                }
            }
        }
        for body in ["fn\r\nident f\r\nlbrace\r\nlet\r\nident x\r\neq\r\nident Function\r\ndot\r\nident invokeAs\r\nlparen\r\nrparen\r\nsemicolon\r\nrbrace\r\n", "rbrace\nrbrace\nlbrace\nlet\nident x\neq\nnumber 1\nsemicolon\nlet\nident x\neq\nnumber 2\nsemicolon\nrbrace", "", "lbrace\n", "lbrace\nlet\nident x\neq\nident Function\ndot\nident invokeAsElse\nlparen\nrparen\nsemicolon\nrbrace"] {
            for kind in ["block", "skip", "scope", "position", "type"] { cases.push(serde_json::json!({"kind":kind,"body":body}).to_string()); }
        }
        let data = cases.join("\n");
        let driver = r#"fn main() {
            let cases = TokenCursor.new(Config.get("cases"));
            while true {
                if [cases isEmpty] { return; }
                let record = Json.parse([cases next]);
                let body = [record string: "body"];
                let kind = [record string: "kind"];
                let compiler = OxCompiler target: "oox-ir";
                let cursor = TokenCursor.new(body);
                let buffer = TokenBuffer.new();
                [buffer append: "prefix"];
                let result = Json.object();
                if String.equals(kind, "block") { [compiler bytecodeNextBlockStatement: cursor buffer: buffer]; }
                if String.equals(kind, "skip") { [compiler skipBlock: cursor]; }
                if String.equals(kind, "scope") { [result setNumber: "value" value: [compiler validationScopeTokenAt: "fn" cursor: cursor]]; }
                if String.equals(kind, "position") { [result setNumber: "value" value: [compiler argumentFieldPosition: "C" field: "field" source: body]]; }
                if String.equals(kind, "type") { [result setString: "value" value: [compiler argumentFieldTypeUncached: "C" field: "field" source: body]]; }
                [result setString: "buffer" value: [buffer join]];
                [result setNumber: "position" value: [cursor position]];
                [result setString: "remaining" value: [cursor remaining]];
                [result setString: "error" value: compiler.bytecodeBlockError];
                [result setString: "scope" value: compiler.validationLocalScope];
                [result setString: "initializers" value: [compiler.validationLocalInitializers encode]];
                println([result encode]);
            }
        }"#;
        let make = |source: &str, native: bool| {
            let source = source[source.find("class CompilerLocalFlow {").unwrap()..].replace("class OxCompiler: CompilerBootstrap {", "class OxCompiler {");
            let mut program = Parser::new(&source).unwrap().parse_program().unwrap();
            program.items.retain(|item| !matches!(item, Item::Function(f) if f.name == "main"));
            let driver = if native { driver.replace("Config.get(\"cases\")", "File.read(Config.get(\"cases\"))") } else { driver.to_owned() };
            program.items.extend(Parser::new(&driver).unwrap().parse_program().unwrap().items);
            typecheck_program(&program).unwrap(); program
        };
        let settings = HashMap::from([("cases".into(), data.clone()), ("runtime.max_instruction_steps".into(), "200000000".into())]);
        let reference = execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&make(&versions[0], false)), settings.clone()).unwrap();
        let actual = execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&make(&versions[1], false)), settings).unwrap();
        assert_eq!(reference, actual);
        let native = compiler_bytecode_summary(&make(&versions[1], true));
        let native = format!("oox-bytecode 1\nmodule dispatch.oox\ncapability configuration\ncapability filesystem\n{}", native.lines().skip(1).collect::<Vec<_>>().join("\n"));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let emitter = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(code) = vm.send_bytecode_message(emitter, "lower:", vec![BytecodeValue::String(native)]).unwrap() else { panic!("expected C") };
        assert!(code.starts_with("#define _POSIX_C_SOURCE"), "{code}");
        let dir = env::temp_dir().join(format!("oxide-stop-dispatch-{}-{}", std::process::id(), now_epoch_ms()));
        fs::create_dir(&dir).unwrap(); fs::write(dir.join("test.c"), &code).unwrap(); fs::write(dir.join("input"), data).unwrap();
        for sanitized in [false, true] {
            let mut cc = std::process::Command::new("cc");cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
            if sanitized { cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all"]); }
            let built = cc.arg(dir.join("test.c")).arg("-o").arg(dir.join("test")).output().unwrap(); assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
            let result = std::process::Command::new(dir.join("test")).args(["--resource-profile", "compiler", "--config", "cases", "input", "--source", "input"]).arg(dir.join("input")).env_clear().env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1").output().unwrap();
            assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr)); assert!(result.stderr.is_empty());
            assert_eq!(String::from_utf8(result.stdout).unwrap(), format!("{}\n", reference.join("\n")));
            eprintln!("stop dispatch sanitized={sanitized} comparisons={}", cases.len());
        }
        fs::remove_dir_all(dir).unwrap();
    }).unwrap().join().unwrap();
}
