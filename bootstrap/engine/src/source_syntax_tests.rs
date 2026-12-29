use super::*;

#[test]
fn source_syntax_spans_preserve_exact_scanner_state_and_reduce_work() {
    let current = include_str!("../../../runtime/source-syntax.oox");
    let baseline = current
        .replace("[self.characters takeAsciiWhile: \" \\r\\t\"];", "")
        .replace("                [self.characters takeAsciiWhile: \" \\r\\t\\n\"];", "")
        .replace("let word = String.concat(character, [self.characters takeAsciiWhile: \"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_0123456789\"]);", "let word = String.concat(character, \"\"); while String.isIdentifierContinue([self.characters peek]) { word = String.concat(word, [self.characters next]); }")
        .replace("let digits = String.concat(character, [self.characters takeAsciiWhile: \"0123456789\"]);", "let digits = String.concat(character, \"\"); while String.isDigit([self.characters peek]) { digits = String.concat(digits, [self.characters next]); }");
    assert!(!baseline.contains("takeAsciiWhile:"));
    let mut vms = [&baseline, current].map(|source| {
        let program = Parser::new(&format!("{source}\nfn main() {{}}" )).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::from([("runtime.max_call_depth".into(), "256".into())])).unwrap();
        let parser = vm.construct_bytecode_object("SourceSyntax", vec![]).unwrap();
        (vm, parser)
    });
    let complete = "import \"é雪.oox\"; class C { var field: Number; msg get -> Number { return 123; } } fn main() { let a_b0 = C; println(\"a\\nb\"); }";
    let mut inputs = complete.char_indices().map(|(i, _)| complete[..i].to_owned()).collect::<Vec<_>>();
    inputs.push(complete.into());
    for c in (0..=127).map(char::from).chain(['é', '雪', '\u{a0}', '\u{2003}']) {
        for text in [format!("fn a{c}() {{}}"), format!("fn main() {{ return 12{c}3; }}"), format!("import \"ok\";{c}fn main() {{}}"), format!("//{c}\r\nfn main() {{}}") ] {
            inputs.push(text);
        }
    }
    inputs.push(format!("{}fn {}() {{ return {}; }}", " \r\t\n".repeat(2048), "a".repeat(2048), "0".repeat(2048)));
    for (index, input) in inputs.iter().enumerate() {
        let mut states = Vec::new();
        let mut costs = Vec::new();
        for (vm, parser) in &mut vms {
            vm.instruction_steps = 0;
            vm.execution_started_at = Instant::now();
            let diagnostic = vm.send_bytecode_message(parser.clone(), "validateSource:", vec![BytecodeValue::String(input.clone())]).unwrap();
            costs.push(vm.instruction_steps);
            let projection = vm.send_bytecode_message(parser.clone(), "compilerTokens", vec![]).unwrap();
            let BytecodeValue::TokenBuffer(imports) = vm.send_bytecode_message(parser.clone(), "imports", vec![]).unwrap() else { panic!("expected imports") };
            states.push((diagnostic, projection, imports.borrow().tokens.clone()));
        }
        assert_eq!(states[0], states[1], "scanner differential input {index}");
        if index + 1 == inputs.len() {
            assert!(costs[1] * 2 < costs[0], "{costs:?}");
            eprintln!("source scanner long-span instructions {} -> {}", costs[0], costs[1]);
        }
    }
    eprintln!("source scanner exact state cases={}", inputs.len());
}

fn frontend() -> (BytecodeVm, BytecodeValue) {
    let source = format!(
        "{}\nfn main() {{}}\n",
        include_str!("../../../runtime/source-syntax.oox")
    );
    let program = Parser::new(&source).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let mut vm = BytecodeVm::parse(
        &compiler_bytecode_summary(&program),
        HashMap::from([("runtime.max_call_depth".into(), "256".into())]),
    )
    .unwrap();
    let parser = vm
        .construct_bytecode_object("SourceSyntax", vec![])
        .unwrap();
    (vm, parser)
}

fn check(vm: &mut BytecodeVm, parser: &BytecodeValue, source: &str) {
    let expected = Parser::new(source).and_then(|mut p| p.parse_program());
    vm.instruction_steps = 0;
    vm.execution_started_at = Instant::now();
    let result = vm
        .send_bytecode_message(
            parser.clone(),
            "validateSource:",
            vec![BytecodeValue::String(source.into())],
        )
        .unwrap();
    let BytecodeValue::String(error) = result else {
        panic!("expected diagnostic string")
    };
    assert_eq!(
        error.is_empty(),
        expected.is_ok(),
        "source={source:?} native={error:?} rust={:?}",
        expected.as_ref().err()
    );
    if let Err(reference) = &expected {
        let report = vm
            .send_bytecode_message(
                parser.clone(),
                "sourceDiagnostic:path:",
                vec![
                    BytecodeValue::String(source.into()),
                    BytecodeValue::String("lib/雪.oox".into()),
                ],
            )
            .unwrap();
        let BytecodeValue::String(report) = report else {
            panic!("expected a source diagnostic")
        };
        let data: JsonValue = serde_json::from_str(&report).unwrap();
        let mut message = data["message"].as_str().unwrap().to_owned();
        let token = data["token"].as_str().unwrap();
        if !token.is_empty() {
            message.push_str(&format!(" `{token}`"));
        }
        assert_eq!(data["path"], "lib/雪.oox");
        assert_eq!(data["line"], reference.line, "{source:?}");
        assert_eq!(data["column"], reference.column, "{source:?}");
        assert_eq!(message, reference.message, "{source:?}");
        assert_eq!(
            vm.send_bytecode_message(parser.clone(), "compilerTokens", vec![])
                .unwrap(),
            BytecodeValue::String(String::new())
        );
    }
    let imports = vm
        .send_bytecode_message(parser.clone(), "imports", vec![])
        .unwrap();
    let BytecodeValue::TokenBuffer(imports) = imports else {
        panic!("expected import buffer")
    };
    let wanted: Vec<String> = expected
        .ok()
        .map(|p| {
            p.items
                .into_iter()
                .filter_map(|i| match i {
                    crate::ast::Item::Import(i) => Some(i.path),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(imports.borrow().tokens, wanted, "imports for {source:?}");
}

#[test]
fn source_syntax_matches_rust_grammar_and_publishes_imports_atomically() {
    let (mut vm, parser) = frontend();
    let cases = [
        "",
        "import \"ok.oox\";",
        "import \"ok.oox\"; nonsense",
        "import \"ok.oox\"; fn main() { let x = ; }",
        "fn main() { 1 = true; return; }",
        "fn f(a: &mut Box<Box<String>>) -> Number { return 1; }",
        "class C: A, B { var x: String = \"v\"; init a: Number, b: String, {} msg go x: Number other y: String -> String { return y; } }",
        "protocol P { msg go x: Number other: String; msg done; }",
        "protocol P { msg done -> String; }",
        "fn main() { let x = try f(); if true {} else {} while false {} }",
        "fn main() { let x = C name: \"x\" count: 1; [x go: y other: [self get]]; }",
        "fn main() { [C name: x]; C: x; }",
        "fn main() { f(1,); }",
        "fn f(a: A,) {}",
        "fn main() { return -1; }",
        "fn main() { return 9223372036854775807; }",
        "fn main() { return 9223372036854775808; }",
        "fn main() { return 0000000000000000000000001; }",
        "fn café() {}",
        "fn\u{a0}main() {}",
        "fn main() {\0}",
        "import \"a\\nb\\rc\\td\\q\\\\\\\"\";",
        "import \"a\rb\";",
        "import \"a\\\nb\";",
        "import \"a\nb\";",
        "fn main() { return \"x\\\"; }",
        "// comment\r\nfn main(){}",
        "// 雪\r\n\tfn f() { println(\"雪🦀\"); @ }",
        "fn f() { println(\"a\\\nb\"); / }",
        "fn f() { println(\"é\") // 雪\r\n   }",
        "fn f() {\n    // truncated\n\t",
        "fn f() { let n = 0009223372036854775808; }",
        "/* no */",
        "fn main(){ if true{} else if true{} }",
    ];
    for case in cases {
        check(&mut vm, &parser, case);
    }
    let complete = "import \"first.oox\"; class C { init x: Number {} msg go a: String other b: Number -> String { if true { return a; } else { return \"b\"; } } } fn main() { let c = C x: 1; [c go: \"x\" other: 2]; }";
    for (index, _) in complete.char_indices() {
        check(&mut vm, &parser, &complete[..index]);
    }
    check(&mut vm, &parser, complete);
    eprintln!("source syntax focused + truncations passed");
}

#[test]
fn source_syntax_raw_literals_retain_only_import_values_and_recover() {
    let (mut vm, parser) = frontend();
    let source = format!(
        "import \"a\\nb\\q.oox\"; // comment\nimport \"é雪.oox\";\nfn main() {{ {} }}",
        "println(\"ordinary\\n\\r\\t\\q\\\\\\\"\");".repeat(1024)
    );
    check(&mut vm, &parser, &source);
    let BytecodeValue::Json(values) = vm.bytecode_object_field(parser.clone(), "values").unwrap()
    else {
        panic!("expected decoded import table")
    };
    let retained = values
        .borrow()
        .as_object()
        .unwrap()
        .values()
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(retained.len(), 2);
    assert!(retained.contains(&JsonValue::String("a\nbq.oox".into())));
    assert!(retained.contains(&JsonValue::String("é雪.oox".into())));
    for malformed in [
        "import \"ok.oox\"; fn main() { println(\"bad\nline\"); }",
        "import \"ok.oox\"; fn main() { println(\"bad\\",
        "import \"ok.oox\"; fn main() { println(\"valid\"); let x = ; }",
    ] {
        check(&mut vm, &parser, malformed);
    }
    check(&mut vm, &parser, "fn main() { println(\"ordinary\"); }");
    let BytecodeValue::Json(values) = vm.bytecode_object_field(parser.clone(), "values").unwrap()
    else {
        panic!("expected decoded import table")
    };
    assert!(values.borrow().as_object().unwrap().is_empty());
    for character in (0..=127)
        .map(char::from)
        .chain(['é', '雪', '\u{a0}', '\u{2003}'])
    {
        check(&mut vm, &parser, &format!("fn {character}() {{}}"));
        check(&mut vm, &parser, &format!("fn a{character}() {{}}"));
    }
}

#[test]
fn source_syntax_compiler_projection_matches_legacy_for_package_and_literal_boundaries() {
    let mut program = Parser::new(include_str!("../../../compiler/ooxc.oox"))
        .unwrap()
        .parse_program()
        .unwrap();
    program.items.extend(
        Parser::new(include_str!("../../../runtime/source-syntax.oox"))
            .unwrap()
            .parse_program()
            .unwrap()
            .items,
    );
    typecheck_program(&program).unwrap();
    let mut vm = BytecodeVm::parse(
        &compiler_bytecode_summary(&program),
        HashMap::from([("runtime.max_call_depth".into(), "256".into())]),
    )
    .unwrap();
    let parser = vm
        .construct_bytecode_object("SourceSyntax", vec![])
        .unwrap();
    let compiler = vm
        .construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
        .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut inputs = vec![
        String::new(),
        "fn main() { println(\"é雪\\n\\r\\t\\q\\\\\\\"\"); }".into(),
        "fn main() { println(\"a\\\nb\"); }".into(),
        "fn main() { println(\"a\rb\"); }".into(),
        "// comment\r\nfn main() { return 000000000000001; }\r\n".into(),
    ];
    let manifest = fs::read_to_string(root.join("oox.pkg")).unwrap();
    for line in manifest.lines() {
        let Some((role, path)) = line.trim().split_once(' ') else {
            continue;
        };
        if matches!(
            role,
            "main" | "library" | "compiler" | "source" | "example" | "application"
        ) {
            let path = path.trim().trim_matches('"');
            if path.ends_with(".oox") {
                inputs.push(fs::read_to_string(root.join(path)).unwrap());
            }
        }
    }
    for (index, source) in inputs.iter().enumerate() {
        check(&mut vm, &parser, source);
        let actual = vm
            .send_bytecode_message(parser.clone(), "compilerTokens", vec![])
            .unwrap();
        vm.instruction_steps = 0;
        vm.execution_started_at = Instant::now();
        let expected = vm
            .send_bytecode_message(
                compiler.clone(),
                "lex:",
                vec![BytecodeValue::String(source.clone())],
            )
            .unwrap();
        assert_eq!(actual, expected, "compiler projection input {index}");
    }
    check(
        &mut vm,
        &parser,
        "import \"ok.oox\"; fn main() { let x = ; }",
    );
    assert_eq!(
        vm.send_bytecode_message(parser.clone(), "compilerTokens", vec![])
            .unwrap(),
        BytecodeValue::String(String::new())
    );
    check(&mut vm, &parser, "fn main() {}");
    assert_ne!(
        vm.send_bytecode_message(parser.clone(), "compilerTokens", vec![])
            .unwrap(),
        BytecodeValue::String(String::new())
    );
    eprintln!("compiler projection exact inputs={}", inputs.len());
}

#[test]
fn source_syntax_matches_declared_package_sources_without_traversal() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let manifest = fs::read_to_string(root.join("oox.pkg")).unwrap();
    let mut paths = std::collections::BTreeSet::new();
    for line in manifest.lines() {
        let Some((role, path)) = line.trim().split_once(' ') else {
            continue;
        };
        if !matches!(
            role,
            "main" | "library" | "compiler" | "source" | "example" | "application"
        ) {
            continue;
        }
        let path = path
            .trim()
            .strip_prefix('"')
            .and_then(|p| p.strip_suffix('"'))
            .unwrap();
        if path.ends_with(".oox") {
            paths.insert(path.to_owned());
        }
    }
    paths.insert("runtime/source-syntax.oox".into());
    assert!(!paths.is_empty() && paths.len() <= 2048);
    let (mut vm, parser) = frontend();
    let mut bytes = 0;
    for path in &paths {
        let mut full = root.clone();
        for component in Path::new(path).components() {
            let std::path::Component::Normal(component) = component else {
                panic!("unsafe package path")
            };
            full.push(component);
            assert!(
                !fs::symlink_metadata(&full)
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
        }
        let metadata = fs::metadata(&full).unwrap();
        assert!(metadata.is_file() && metadata.len() <= 8 * 1024 * 1024);
        bytes += metadata.len();
        assert!(bytes <= 64 * 1024 * 1024);
        let source = fs::read_to_string(&full).unwrap();
        check(&mut vm, &parser, &source);
        assert_eq!(fs::read_to_string(&full).unwrap(), source);
    }
    assert_eq!(fs::read_to_string(root.join("oox.pkg")).unwrap(), manifest);
    eprintln!("source syntax package files={} bytes={bytes}", paths.len());
}

#[test]
fn source_syntax_enforces_own_limits_and_recovers() {
    thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let (mut vm, parser) = frontend();
            // Nested types must reach the parser's bound on the compiler profile.
            assert_eq!(vm.max_call_depth, 256);
            assert_eq!(vm.max_instruction_steps, 50_000_000);
            assert_eq!(vm.max_execution_duration, Duration::from_millis(30_000));
            let accepted = format!(
                "fn f(x: {}String{}) {{}}",
                "Box<".repeat(127),
                ">".repeat(127)
            );
            check(&mut vm, &parser, &accepted);
            // Bytes admission enforces 8 MiB before the language can inspect length.
            // This host refusal is distinct from the parser's diagnostic result.
            vm.instruction_steps = 0;
            vm.execution_started_at = Instant::now();
            let oversized = vm
                .send_bytecode_message(
                    parser.clone(),
                    "validateSource:",
                    vec![BytecodeValue::String(" ".repeat(8 * 1024 * 1024 + 1))],
                )
                .unwrap_err();
            assert!(
                oversized.contains("bytes byte limit exceeded"),
                "{oversized}"
            );
            let BytecodeValue::TokenBuffer(imports) = vm
                .send_bytecode_message(parser.clone(), "imports", vec![])
                .unwrap()
            else {
                panic!("expected imports")
            };
            assert!(imports.borrow().tokens.is_empty());
            check(&mut vm, &parser, "import \"recovered.oox\"; fn main() {}");
            let too_nested = format!(
                "import \"must-not-publish\"; fn f(x: {}String{}) {{}}",
                "Box<".repeat(128),
                ">".repeat(128)
            );
            for (source, expected) in [
                (too_nested, "source syntax nesting limit exceeded"),
                (";".repeat(262145), "source syntax token limit exceeded"),
            ] {
                vm.instruction_steps = 0;
                vm.execution_started_at = Instant::now();
                let result = vm
                    .send_bytecode_message(
                        parser.clone(),
                        "validateSource:",
                        vec![BytecodeValue::String(source)],
                    )
                    .unwrap();
                assert_eq!(result, BytecodeValue::String(expected.into()));
                let BytecodeValue::TokenBuffer(imports) = vm
                    .send_bytecode_message(parser.clone(), "imports", vec![])
                    .unwrap()
                else {
                    panic!("expected imports")
                };
                assert!(imports.borrow().tokens.is_empty());
                check(&mut vm, &parser, "import \"recovered.oox\"; fn main() {}");
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
