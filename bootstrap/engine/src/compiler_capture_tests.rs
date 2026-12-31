use super::*;

fn capture_vm() -> BytecodeVm {
    let mut program = Parser::new("fn main() {}")
        .unwrap()
        .parse_program()
        .unwrap();
    for source in [
        include_str!("../../../compiler/ooxc.oox"),
        include_str!("../../../runtime/json-string-codec.oox"),
        include_str!("../../../runtime/import-graph.oox"),
        include_str!("../../../runtime/source-path.oox"),
        include_str!("../../../runtime/source-syntax.oox"),
        include_str!("../../../runtime/json-syntax-parser.oox"),
        include_str!("../../../runtime/compiler-stage-receipt.oox"),
        include_str!("../../../oox-captured-bytecode.oox"),
        include_str!("../../../oox-source-collector.oox"),
        include_str!("../../../oox-captured-compiler.oox"),
    ] {
        program.items.extend(
            Parser::new(source)
                .unwrap()
                .parse_program()
                .unwrap()
                .items
                .into_iter()
                .filter(|item| {
                    !matches!(item, crate::ast::Item::Import(_))
                        && !matches!(item, crate::ast::Item::Function(f) if f.name == "main")
                }),
        );
    }
    program
        .items
        .retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(
        Parser::new(include_str!("../../../oox-captured-compiler.oox"))
            .unwrap()
            .parse_program()
            .unwrap()
            .items
            .into_iter()
            .filter(|item| matches!(item, crate::ast::Item::Function(f) if f.name == "main")),
    );
    typecheck_program(&program).unwrap();
    BytecodeVm::parse(
        &compiler_bytecode_summary(&program),
        HashMap::from([("runtime.max_call_depth".into(), "256".into())]),
    )
    .unwrap()
}

fn capture_string(value: &str) -> BytecodeValue {
    BytecodeValue::String(value.into())
}
fn capture_json(value: JsonValue) -> BytecodeValue {
    BytecodeValue::Json(Rc::new(RefCell::new(value)))
}
fn capture_send(
    vm: &mut BytecodeVm,
    receiver: &BytecodeValue,
    selector: &str,
    args: Vec<BytecodeValue>,
) -> Result<BytecodeValue, String> {
    vm.instruction_steps = 0;
    vm.execution_started_at = Instant::now();
    vm.send_bytecode_message(receiver.clone(), selector, args)
}

// Model the successful collector publication from immutable test snapshots; no
// directory host is substituted or added to the production adapter.
fn captured_fixture(vm: &mut BytecodeVm, files: &[(&str, &str)]) -> BytecodeValue {
    fn visit(
        path: &str,
        files: &[(&str, &str)],
        preorder: &mut Vec<String>,
        postorder: &mut Vec<String>,
    ) {
        if preorder.iter().any(|p| p == path) {
            return;
        }
        preorder.push(path.into());
        let text = files.iter().find(|(p, _)| *p == path).unwrap().1;
        let base = path
            .rsplit_once('/')
            .map(|(p, _)| format!("{p}/"))
            .unwrap_or_default();
        for item in Parser::new(text).unwrap().parse_program().unwrap().items {
            if let crate::ast::Item::Import(i) = item {
                visit(&format!("{base}{}", i.path), files, preorder, postorder);
            }
        }
        postorder.push(path.into());
    }
    let mut preorder = Vec::new();
    let mut postorder = Vec::new();
    visit("main.oox", files, &mut preorder, &mut postorder);
    let mut paths = JsonMap::new();
    let compiler = vm
        .construct_bytecode_object("OxCompiler", vec![capture_string("oox-ir")])
        .unwrap();
    let mut indices = JsonMap::new();
    let mut snapshots = JsonMap::new();
    for (index, path) in preorder.iter().enumerate() {
        let text = files.iter().find(|(p, _)| *p == path).unwrap().1;
        let imports = Parser::new(text)
            .unwrap()
            .parse_program()
            .unwrap()
            .items
            .into_iter()
            .filter_map(|i| match i {
                crate::ast::Item::Import(i) => Some(i.path),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        paths.insert(index.to_string(), JsonValue::String(path.clone()));
        indices.insert(path.clone(), JsonValue::String(index.to_string()));
        let BytecodeValue::String(lexical) =
            capture_send(vm, &compiler, "lex:", vec![capture_string(text)]).unwrap()
        else {
            panic!("expected lexical tokens")
        };
        snapshots.insert(index.to_string(), serde_json::json!({"path":path,"text":text,"imports":imports,"lexical":lexical,"bytes":text.len(),"identity":format!("fixture:{index}")}));
    }
    let collector = vm
        .construct_bytecode_object("NativeSourceCollector", vec![])
        .unwrap();
    for (field, value) in [
        ("paths", capture_json(JsonValue::Object(paths))),
        ("indices", capture_json(JsonValue::Object(indices))),
        ("snapshots", capture_json(JsonValue::Object(snapshots))),
        ("knownPaths", capture_string(&(preorder.join("\n") + "\n"))),
        ("nextIndex", BytecodeValue::Number(preorder.len() as i64)),
        (
            "emittedPaths",
            capture_string(&(postorder.join("\n") + "\n")),
        ),
        ("successful", BytecodeValue::Bool(true)),
        ("error", capture_string("")),
    ] {
        vm.set_bytecode_object_field(collector.clone(), field, value)
            .unwrap();
    }
    collector
}

fn compile_captured_files(vm: &mut BytecodeVm, files: &[(&str, &str)]) -> String {
    let collector = captured_fixture(vm, files);
    let adapter = vm
        .construct_bytecode_object("CapturedCompiler", vec![])
        .unwrap();
    let BytecodeValue::Json(prepared) = capture_send(
        vm,
        &adapter,
        "prepare:entry:",
        vec![collector, capture_string("main.oox")],
    )
    .unwrap() else {
        panic!("expected prepared capture")
    };
    let prepared = prepared.borrow();
    assert_eq!(prepared["error"], "");
    let compiler = vm
        .construct_bytecode_object("CapturedBytecodeCompiler", vec![])
        .unwrap();
    let BytecodeValue::String(output) = capture_send(
        vm,
        &compiler,
        "compile:entry:discovery:debug:",
        vec![
            capture_string(prepared["lexical"].as_str().unwrap()),
            capture_string("main.oox"),
            capture_string(prepared["discovery"].as_str().unwrap()),
            capture_string(prepared["debug"].as_str().unwrap()),
        ],
    )
    .unwrap() else {
        panic!("expected bytecode or a compiler diagnostic")
    };
    output
}

#[test]
fn captured_body_rejects_duplicate_top_level_names_across_imports() {
    let mut vm = capture_vm();
    for (local, imported) in [
        ("fn Shared() {}", "fn Shared() {}"),
        ("class Shared {}", "class Shared {}"),
        ("protocol Shared {}", "protocol Shared {}"),
        ("class Shared {}", "fn Shared() {}"),
        ("fn Shared() {}", "protocol Shared {}"),
    ] {
        let entry = format!(r#"import "lib.oox"; {local} fn main() {{}}"#);
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", &entry), ("lib.oox", imported)]),
            "compiler-error\nduplicate declaration Shared",
            "{local} with {imported}"
        );
    }
    let entry = r#"import "lib.oox"; class First { msg shared {} } fn main() {}"#;
    let library = "class Second { msg shared {} } fn main() {}";
    let artifact = compile_captured_files(&mut vm, &[("main.oox", entry), ("lib.oox", library)]);
    assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
    assert_eq!(artifact.lines().filter(|line| *line == "fn main").count(), 1);
}

#[test]
fn captured_body_checks_declarations_and_shared_borrow_roots() {
    let mut vm = capture_vm();
    for source in [
        "class Box { var value: Result<Missing, String>; } fn main() {}",
        "class Box { init value: Missing {} } fn main() {}",
        "class Box { msg get -> Missing {} } fn main() {}",
        "protocol P { msg set value: Missing; } fn main() {}",
        "fn check(x: Result<String, Result<Number>>) {} fn main() {}",
        "fn check(x: &mut Result<Number, Box<Number>>) {} class Box {} fn main() {}",
        "fn work(j: Job<Bytes>) {} fn main() {}",
        "fn work(j: Job<Result<&Json, &mut Bytes>>) {} fn main() {}",
        r#"fn main() { let item = "a"; usePair(item, item); }
           fn usePair(a: &mut String, b: &String) {}"#,
        r#"fn usePair(s: String, a: &String, b: &mut String) {}
           fn main() { let item = "a"; usePair(String.concat(item, item), item, item); }"#,
        "class Pair { var a: String; var b: String; }
         fn usePair(a: &String, b: &mut String) {}
         fn main() { let pair = Pair; usePair(pair.a, pair.b); }",
        "fn usePair(a: &Result<Number,String>, b: &mut Result<Number,String>) {}
         fn main() { let value = Result.ok(1); usePair(value, value); }",
    ] {
        let reference = compiler_typecheck_for_host(source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", source)]),
            format!("compiler-error\n{reference}"),
            "{source}"
        );
    }

    let library = "fn usePair(a: &String, b: &mut String) {}";
    let main = r#"fn main() { let item = "one"; usePair(item, item); }"#;
    let reference = compiler_typecheck_for_host(&format!("{main} {library}")).unwrap_err();
    assert_eq!(
        compile_captured_files(
            &mut vm,
            &[
                ("main.oox", &format!("import \"lib.oox\"; {main}")),
                ("lib.oox", library),
            ]
        ),
        format!("compiler-error\n{reference}")
    );
}

#[test]
fn captured_body_checks_constructors_messages_and_fields() {
    let mut vm = capture_vm();
    for source in [
        "class C { init name: String {} } fn main() { let c = C name: 1; }",
        "class C {} class Other { msg missing {} } fn main() { let c = C; [c missing]; }",
        "class C { msg set v: String {} } fn main() { let c = C; [c set: 1]; }",
        "class C { msg draw x: Number y y: Number {} }
         fn main() { let c = C; [c draw: 1 z: 2]; }",
        "fn main() { let x = 1; println(x.noField); }",
        r#"class C { var n: Number; } fn main() { let c = C; c.n = "no"; }"#,
    ] {
        let reference = compiler_typecheck_for_host(source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", source)]),
            format!("compiler-error\n{reference}"),
            "{source}"
        );
    }
    let source = r#"class C {
        var n: Number;
        init name: String {}
        msg draw x: Number y y: Number {}
        msg reset { self.n = 0; }
    }
    fn main() { let c = C name: "ok"; [c reset]; c.n = 1; [c draw: 1 y: 2]; println(c.n); }"#;
    compiler_typecheck_for_host(source).unwrap();
    let actual = compile_captured_files(&mut vm, &[("main.oox", source)]);
    assert!(actual.starts_with("oox-bytecode 1\n"), "{actual}");
}

#[test]
fn captured_body_resolves_imported_members_on_parameters_and_aliases() {
    let mut vm = capture_vm();
    let panel = "class Panel {
        var count: Number;
        init title: String count: Number {}
        msg set text: String {}
        msg draw x: Number label text: String {}
    }";
    let mut compile = |main: &str| {
        compile_captured_files(
            &mut vm,
            &[
                ("main.oox", &format!(r#"import "panel.oox"; {main}"#)),
                ("panel.oox", panel),
            ],
        )
    };
    for main in [
        r#"fn main() { let p = Panel title: "ok" count: false; }"#,
        "fn show(p: &Panel, n: Number) { [p set: n]; } fn main() {}",
        "fn show(p: &Panel) { let alias = p; [alias draw: 1 label: false]; } fn main() {}",
        r#"fn main() { let p = Panel title: "ok" count: 1; [p draw: 1 text: "x"]; }"#,
        r#"fn main() { let p = Panel title: "ok" count: 1; let alias = p; println(alias.absent); }"#,
        "fn change(p: &mut Panel, n: Bool) { p.count = n; } fn main() {}",
    ] {
        let reference = compiler_typecheck_for_host(&format!("{panel} {main}")).unwrap_err();
        assert_eq!(
            compile(main),
            format!("compiler-error\n{reference}"),
            "{main}"
        );
    }
    // Initializer arguments are positional. Message labels form the selector.
    for main in [
        r#"fn main() { let p = Panel title: "ok" other: 1; let alias = p;
                       alias.count = 2; [alias draw: 1 label: "x"]; println(alias.count); }"#,
        "fn show(p: &Panel, text: String) { [p set: text]; println(p.count); } fn main() {}",
    ] {
        compiler_typecheck_for_host(&format!("{panel} {main}")).unwrap();
        let actual = compile(main);
        assert!(actual.starts_with("oox-bytecode 1\n"), "{main}: {actual}");
    }
}

#[test]
fn captured_body_checks_job_callback_signatures_on_job_receivers() {
    let mut vm = capture_vm();
    let watch = r#"fn main() { let job = Job.start("x"); [job onComplete: notify]; }"#;
    for callback in [
        "fn notify() {}",
        "fn notify(j: Job<String>, extra: Number) {}",
        "fn notify(j: Job<Number>) {}",
        "fn notify(j: Job<String>) -> String { return [j result]; }",
    ] {
        let source = format!("{watch} {callback}");
        let reason = compiler_typecheck_for_host(&source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", &source)]),
            format!("compiler-error\n{reason}"),
            "{source}"
        );
    }
    for source in [
        format!("{watch} fn notify(j: &Job<String>) {{}}"),
        format!("{watch} fn notify(j: Object) {{}}"),
        "fn notify(j: Job<Result<Number, String>>) {}
         fn watch(j: &mut Job<Result<Number, String>>) { [j onComplete: notify]; }
         fn main() {}"
            .into(),
        r#"class Sink { msg onComplete text: String {} }
           fn main() { let s = Sink; [s onComplete: "done"]; }"#
            .into(),
    ] {
        compiler_typecheck_for_host(&source).unwrap();
        let output = compile_captured_files(&mut vm, &[("main.oox", &source)]);
        assert!(output.starts_with("oox-bytecode 1\n"), "{source}: {output}");
    }
}

#[test]
fn captured_body_tracks_constructor_and_message_ownership() {
    let mut vm = capture_vm();
    let sink = r#"class Sink {
        init name: String {}
        msg take text: String {}
        msg read text: &String {}
        msg title -> String { return "text"; }
        msg merge a: &String with b: &mut String {}
    }"#;
    for caller in [
        r#"fn main() { let x = "a"; let s = Sink name: x; println(x); }"#,
        r#"fn main() { let s = Sink name: "a"; let x = "x"; [s take: x]; println(x); }"#,
        r#"fn main() { let s = Sink name: "a"; let x = [s title]; let y = x; println(x); }"#,
        r#"fn main() { let s = Sink name: "a"; let x = "x"; [s merge: x with: x]; }"#,
        "fn f(x: &String) { let s = Sink name: x; } fn main() {}",
        "fn f(s: &Sink, x: &String) { [s take: x]; } fn main() {}",
    ] {
        let source = format!("{sink} {caller}");
        let reason = compiler_typecheck_for_host(&source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", &source)]),
            format!("compiler-error\n{reason}"),
            "{caller}"
        );
    }
    for source in [
        format!(
            r#"{sink} fn main() {{ let s = Sink name: "a"; let x = [s title]; [s read: x]; [s take: x]; }}"#
        ),
        r#"class C { msg take value: Result<Number, String> {} }
           fn failure() -> Result<Never, String> { return Result.err("error"); }
           fn main() { let c = C; let x = failure(); [c take: x]; }"#
            .into(),
    ] {
        compiler_typecheck_for_host(&source).unwrap();
        let output = compile_captured_files(&mut vm, &[("main.oox", &source)]);
        assert!(output.starts_with("oox-bytecode 1\n"), "{source}: {output}");
    }
}

#[test]
fn captured_body_tracks_moves_into_named_functions() {
    let mut vm = capture_vm();
    let take = "fn take(value: String) {}";
    for caller in [
        r#"fn main() { let item = "a"; take(item); println(item); }"#,
        r#"fn main() { let item = "a"; if true { take(item); } println(item); }"#,
        r#"fn main() { let item = "a"; take(item); item = String.concat(item, "b"); }"#,
        r#"fn pair(a: &String, b: String) {} fn main() { let x = "a"; pair(x, x); }"#,
        r#"fn pair(a: String, b: &String) {} fn main() { let x = "a"; pair(x, x); }"#,
        r#"fn wrap(v: String) -> String { return v; }
           fn main() { let x = "a"; take(wrap(x)); println(x); }"#,
        "class Box { var text: String; }
         fn forward(box: &Box) { let alias = box.text; take(alias); } fn main() {}",
        "class Box { msg forward item: &String { take(item); } } fn main() {}",
        "fn forward(item: &String) { take(item); } fn main() {}",
        "fn forward(item: &mut String) { take(item); } fn main() {}",
    ] {
        let source = format!("{caller} {take}");
        let reference = compiler_typecheck_for_host(&source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", &source)]),
            format!("compiler-error\n{reference}"),
            "{source}"
        );
    }

    let library = "fn save(label: &String, value: String) {}";
    let main = r#"fn main() { let key = "k"; let item = "v"; save(key, item); println(key); println(item); }"#;
    let reference = compiler_typecheck_for_host(&format!("{main} {library}")).unwrap_err();
    assert_eq!(
        compile_captured_files(
            &mut vm,
            &[
                ("main.oox", &format!("import \"lib.oox\"; {main}")),
                ("lib.oox", library),
            ]
        ),
        format!("compiler-error\n{reference}")
    );

    for source in [
        r#"fn take(value: String) {}
           fn main() { let item = "a"; take(item); item = "b"; take(item); }"#,
        r#"fn wrap(value: String) -> String { return value; }
           fn main() { let item = "a"; item = wrap(item); println(item); }"#,
        r#"fn take(value: String) {}
           fn main() { let item = "a"; if true { take(item); } else { println(item); } }"#,
        "fn copy(n: Number) {} fn forward(n: &Number) { copy(n); println(n); }
         fn main() { let n = 1; copy(n); forward(n); }",
        r#"fn read(value: &String) {}
           fn main() { let item = "a"; read(item); read(item); println(item); }"#,
    ] {
        compiler_typecheck_for_host(source).unwrap();
        let actual = compile_captured_files(&mut vm, &[("main.oox", source)]);
        assert!(actual.starts_with("oox-bytecode 1\n"), "{source}: {actual}");
    }
}

#[test]
fn captured_body_joins_moves_and_borrowed_bindings_at_block_exit() {
    let mut vm = capture_vm();
    for source in [
        r#"fn main() { let a = String.concat("a", "b"); let b = a; println(a); }"#,
        r#"fn value() -> String { return "v"; }
           fn main() { let a = value(); while false { let b = a; } println(a); }"#,
        r#"class Box { var text: String; }
           fn main() { let box = Box; let a = "a"; box.text = a; println(a); }"#,
        "class Box { var text: String; }
         fn store(x: &String) { let box = Box; box.text = x; } fn main() {}",
        r#"fn get(flag: Bool, x: &String) -> String {
               let y = "a"; if flag { y = x; } return y;
           } fn main() {}"#,
        r#"fn get() -> String { let a = "a"; return a; println(a); } fn main() {}"#,
    ] {
        let reference = compiler_typecheck_for_host(source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", source)]),
            format!("compiler-error\n{reference}"),
            "{source}"
        );
    }
}

#[test]
fn captured_body_matches_call_return_and_condition_diagnostics() {
    let mut vm = capture_vm();
    for source in [
        "fn main() { missing(); }",
        "fn greet(name: String) {} fn main() { greet(); }",
        "fn greet(name: String) {} fn main() { greet(4); }",
        r#"fn main() { String.concat("a", 1); }"#,
        "fn main() { Clock.now(1); }",
        "fn title() -> String { return 1; } fn main() {}",
        "fn main() { println(Unknown.call()); }",
        "fn main() { let c = 5; if c { println(c); } }",
    ] {
        let reference = compiler_typecheck_for_host(source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", source)]),
            format!("compiler-error\n{reference}"),
            "{source}"
        );
    }
}

#[test]
fn captured_body_checks_arguments_before_reporting_an_unknown_target() {
    let mut vm = capture_vm();
    for source in [
        "fn main() { Unknown.call(missing()); }",
        "fn main() { outer(inner()); }",
        "fn main() { Unknown.call(inner(), Other.bad()); }",
        "fn main() { Unknown.call(Number.add(1, Clock.now(2))); }",
        r#"fn main() { Unknown.call(String.concat("private", 2)); }"#,
        "fn main() { Unknown.call(undeclared); }",
        "fn read(name: String) {} fn main() { Unknown.call(read(2)); }",
        "fn read(name: String) {} fn main() { Unknown.call(read()); }",
        "fn main() { Unknown.call(Clock.now()); later(); }",
        "fn main() { Unknown.call(Other.missing()); }",
    ] {
        let reference = compiler_typecheck_for_host(source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", source)]),
            format!("compiler-error\n{reference}"),
            "{source}"
        );
    }
}

#[test]
fn captured_body_reports_tool_handler_types_and_full_call_arities() {
    let mut vm = capture_vm();
    for source in [
        r#"fn main() { Tool.register("x", 1); }"#,
        r#"fn main() { Tool.register("x", missing); }"#,
        r#"fn main() { let value = false; Tool.register("x", value); }"#,
        r#"fn main() { Tool.register("x", String.concat("a", "b")); }"#,
        r#"fn handle() -> Number { return 3; } fn main() { Tool.register("x", handle()); }"#,
        "fn main() { Clock.now(1,2,3,4,5,6,7,8,9,10); }",
        "fn f(n: Number) {} fn main() { f(1,2,3,4,5,6,7,8,9,10,11); }",
        "fn main() { Clock.now(1,2,3,4,5,6,7,8,9,Number.add(10,11)); }",
    ] {
        let reference = compiler_typecheck_for_host(source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", source)]),
            format!("compiler-error\n{reference}"),
            "{source}"
        );
    }
    for handler in ["handle", "provide()"] {
        let source = format!(
            r#"fn handle(text: String) -> String {{ return text; }}
               fn provide() -> Function {{ return handle; }}
               fn main() {{ Tool.register("x", {handler}); }}"#
        );
        compiler_typecheck_for_host(&source).unwrap();
        let output = compile_captured_files(&mut vm, &[("main.oox", &source)]);
        assert!(output.starts_with("oox-bytecode 1\n"), "{output}");
        assert!(output.contains("call Tool.register 2"), "{output}");
    }
}

#[test]
fn captured_body_reports_only_the_unknown_target_in_imported_calls() {
    let mut vm = capture_vm();
    let entry = r#"import "lib.oox"; fn main() { run(); }"#;
    for target in ["absent", "Unknown.call"] {
        let library = format!(r#"fn run() {{ {target}("private-argument", 12345); }}"#);
        let reference = compiler_typecheck_for_host(&format!("{entry} {library}")).unwrap_err();
        assert_eq!(reference, format!("unknown function `{target}`"));
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", entry), ("lib.oox", &library)]),
            format!("compiler-error\n{reference}"),
            "{target}"
        );
    }
}

#[test]
fn captured_body_distinguishes_known_host_calls_from_unknown_targets() {
    let mut vm = capture_vm();
    for (target, args) in [
        ("Compiler.lex", r#""source""#),
        ("Compiler.ast", r#""source""#),
        ("Compiler.lower", r#""source""#),
        ("Compiler.typeCheck", r#""source""#),
        ("Compiler.bytecode", r#""source""#),
        ("Compiler.symbolIndex", r#""source""#),
        ("Http.post", r#""url", "body", "token""#),
        ("Model.dependency", r#""name""#),
        ("Tool.registerRemote", r#""name", "url", "token""#),
        ("Service.registry", ""),
        ("Service.route", r#""name""#),
        ("Service.check", r#""name""#),
    ] {
        let source = format!("fn main() {{ {target}({args}); }}");
        compiler_typecheck_for_host(&source).unwrap();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", &source)]),
            format!("compiler-error\nunsupported bootstrap bytecode static call: {target}"),
            "{target}"
        );
    }
}

#[test]
fn captured_body_matches_protocol_requirement_diagnostics() {
    let mut vm = capture_vm();
    for source in [
        "protocol P { msg run; } class C: P {} fn main() {}",
        "protocol P { msg set v: String; } class C: P { msg set v: Number {} } fn main() {}",
        "class C: Missing {} fn main() {}",
        "protocol P { msg set v: String; }
         class C: P { msg set v: String extra n: Number {} } fn main() {}",
        "class A: Show {} protocol Show { msg display; } fn main() {}",
    ] {
        let reference = compiler_typecheck_for_host(source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", source)]),
            format!("compiler-error\n{reference}"),
            "{source}"
        );
    }
}

#[test]
fn captured_body_resolves_lexical_names_and_forward_declarations() {
    let mut vm = capture_vm();
    for source in [
        "fn main() { absent(2); }",
        "fn main() { let v = v; }",
        "fn main() { while false { let n = 1; } println(n); }",
        "fn main() { if true { let n = 1; } n = 2; }",
        "fn main() { if true { let local = 1; } println(local); }",
        r#"fn f() { println(x); } fn main() { let x = "x"; f(); }"#,
    ] {
        let reference = compiler_typecheck_for_host(source).unwrap_err();
        assert_eq!(
            compile_captured_files(&mut vm, &[("main.oox", source)]),
            format!("compiler-error\n{reference}"),
            "{source}"
        );
    }
    for source in [
        "fn main() { let v = 1; if true { let v = 2; println(v); } printValue(v); }
         fn printValue(n: Number) { println(n); }",
        "class A: Show { msg display v: &String { println(v); } }
         protocol Show { msg display v: &String; } fn main() {}",
        "class Pair { var a: String; var b: String; }
         fn usePair(a: &String, b: &mut String) {}
         fn main() { let x = Pair; let y = Pair; usePair(x.a, y.b); usePair(y.a, x.b); }",
        r#"fn concat(a: &String, b: &mut String) {}
           fn main() { let item = "a"; println(String.concat(item, item)); }"#,
        r#"fn println(a: &String, b: &mut String) {}
           fn main() { let item = "a"; println(item, item); }"#,
    ] {
        compiler_typecheck_for_host(source).unwrap();
        let actual = compile_captured_files(&mut vm, &[("main.oox", source)]);
        assert!(actual.starts_with("oox-bytecode 1\n"), "{source}: {actual}");
    }
}

#[test]
fn compiler_capture_preserves_complete_output_without_rereading_sources() {
    let mut vm = capture_vm();
    let adapter = vm
        .construct_bytecode_object("CapturedCompiler", vec![])
        .unwrap();
    let cases: Vec<Vec<(&str, &str)>> = vec![
        vec![("main.oox", "fn main() -> String { return \"simple\"; }")],
        vec![
            (
                "main.oox",
                "import \"lib.oox\";\nfn main() -> String { return value(); }",
            ),
            (
                "lib.oox",
                "fn value() -> String { return \"library\"; }\nfn main() { println(\"remove\"); }",
            ),
        ],
        vec![
            (
                "main.oox",
                "import \"left.oox\"; import \"right.oox\";\nfn main() -> String { return shared(); }",
            ),
            (
                "left.oox",
                "import \"shared.oox\";\nfn left() {}\nfn main() {}",
            ),
            ("right.oox", "import \"shared.oox\";\nfn right() {}"),
            (
                "shared.oox",
                "fn shared() -> String { return \"diamond\"; }",
            ),
        ],
        vec![
            (
                "main.oox",
                "// é雪\r\nimport \"nested/child.oox\";\r\nfn main() -> String { return child(); }\r\n",
            ),
            (
                "nested/child.oox",
                "import \"value.oox\";\r\nfn child() -> String { if true { return value(); } else { return \"no\"; } }",
            ),
            (
                "nested/value.oox",
                "\r\nfn value() -> String { return \"é雪\"; }",
            ),
        ],
        vec![
            ("main.oox", "import \"lib.oox\";\nfn main() {}"),
            (
                "lib.oox",
                "// stripped main leaves only entry main\nfn main() {}",
            ),
        ],
        vec![("main.oox", "fn main() { if 1 {} }")],
        vec![
            ("main.oox", "import \"a..b.oox\";\nfn main() {}"),
            ("a..b.oox", "fn helper() {}"),
        ],
        vec![
            ("main.oox", "import \"lib.oox\";\nfn main() {}"),
            ("lib.oox", "fn main() { println(\"start\\\nfn ghost(\"); }"),
        ],
        vec![
            ("main.oox", "import \"lib.oox\";\nfn main() {}"),
            (
                "lib.oox",
                "fn helper() {}\nfn main() { println(\"start\\\nfn ghost(\"); }",
            ),
        ],
    ];
    for (index, files) in cases.iter().enumerate() {
        let directory = env::temp_dir().join(format!(
            "oox-capture-parity-{}-{}-{index}",
            std::process::id(),
            now_epoch_ms()
        ));
        fs::create_dir(&directory).unwrap();
        for (path, text) in files {
            let full = directory.join(path);
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(full, text).unwrap();
        }
        let legacy = vm
            .construct_bytecode_object("OxCompiler", vec![capture_string("oox-ir")])
            .unwrap();
        let expected = capture_send(
            &mut vm,
            &legacy,
            "bytecodeText:",
            vec![capture_string(
                &directory.join("main.oox").to_string_lossy(),
            )],
        )
        .unwrap();
        let BytecodeValue::String(expected) = expected else {
            panic!("expected bytecode text")
        };
        let expected = expected.replace(&format!("{}/", directory.display()), "");
        let expected_lexical = capture_send(
            &mut vm,
            &legacy,
            "bytecodeLexWithImports:",
            vec![capture_string(
                &directory.join("main.oox").to_string_lossy(),
            )],
        )
        .unwrap();
        let collector = captured_fixture(&mut vm, files);
        fs::remove_dir_all(&directory).unwrap();
        let actual = capture_send(
            &mut vm,
            &adapter,
            "compile:entry:",
            vec![collector.clone(), capture_string("main.oox")],
        )
        .unwrap();
        assert_eq!(
            actual,
            capture_string(&expected),
            "complete artifact case {index}"
        );
        if index < 5 {
            assert!(expected.starts_with("oox-bytecode 1\n"), "{expected}");
        } else if index < 7 {
            assert!(expected.starts_with("compiler-error\n"), "{expected}");
        }
        if index == 2 {
            assert!(expected.contains("import left.oox\nimport shared.oox\nimport right.oox\n"));
            let debug = expected
                .lines()
                .filter(|l| l.starts_with("debug "))
                .collect::<Vec<_>>();
            assert_eq!(
                debug,
                vec![
                    "debug main main.oox 2",
                    "debug left left.oox 2",
                    "debug shared shared.oox 1",
                    "debug right right.oox 2"
                ]
            );
        }
        vm.set_bytecode_object_field(adapter.clone(), "visited", capture_string(""))
            .unwrap();
        vm.set_bytecode_object_field(adapter.clone(), "error", capture_string(""))
            .unwrap();
        let actual_lexical = capture_send(
            &mut vm,
            &adapter,
            "lexical:path:root:",
            vec![
                collector.clone(),
                capture_string("main.oox"),
                BytecodeValue::Bool(true),
            ],
        )
        .unwrap();
        assert_eq!(
            actual_lexical, expected_lexical,
            "exact lexical delimiters case {index}"
        );
        let again = capture_send(
            &mut vm,
            &adapter,
            "compile:entry:",
            vec![collector.clone(), capture_string("main.oox")],
        )
        .unwrap();
        assert_eq!(actual, again, "reuse case {index}");
        let BytecodeValue::Json(prepared) = capture_send(
            &mut vm,
            &adapter,
            "prepare:entry:",
            vec![collector, capture_string("main.oox")],
        )
        .unwrap() else {
            panic!("expected prepared capture")
        };
        let prepared = prepared.borrow().clone();
        let error = prepared["error"].as_str().unwrap();
        if !error.is_empty() {
            assert_eq!(expected, format!("compiler-error\n{error}"));
            assert!(prepared.get("lexical").is_none());
            continue;
        }
        assert_eq!(prepared["kind"], "oox-compiler-capture");
        assert_eq!(prepared["formatVersion"], 1);
        use sha2::Digest;
        let mut digest = format!("{:x}", Sha256::digest(b"oox-compiler-source-graph 1\n"));
        for path in prepared["discovery"].as_str().unwrap().lines() {
            let text = files.iter().find(|(p, _)| *p == path).unwrap().1;
            let body = format!("{:x}", Sha256::digest(text.as_bytes()));
            digest = format!(
                "{:x}",
                Sha256::digest(format!("{digest}\n{path}\n{body}\n").as_bytes())
            );
        }
        assert_eq!(prepared["sourceGraphSha256"], digest);
        let compiler = vm
            .construct_bytecode_object("CapturedBytecodeCompiler", vec![])
            .unwrap();
        let actual = capture_send(
            &mut vm,
            &compiler,
            "compile:entry:discovery:debug:",
            vec![
                capture_string(prepared["lexical"].as_str().unwrap()),
                capture_string("main.oox"),
                capture_string(prepared["discovery"].as_str().unwrap()),
                capture_string(prepared["debug"].as_str().unwrap()),
            ],
        )
        .unwrap();
        // Captured body diagnostics follow Rust even when the original file
        // adapter above retains the linked checker's wording.
        let prepared_expected = match files.as_slice() {
            [(_, source)] if expected.starts_with("compiler-error\n") => {
                let reason = compiler_typecheck_for_host(source).unwrap_err();
                format!("compiler-error\n{reason}")
            }
            _ => expected,
        };
        assert_eq!(
            actual,
            capture_string(&prepared_expected),
            "prepared complete artifact case {index}"
        );
        let wrong = capture_send(
            &mut vm,
            &compiler,
            "compile:entry:discovery:debug:",
            vec![
                capture_string(prepared["lexical"].as_str().unwrap()),
                capture_string("other.oox"),
                capture_string(prepared["discovery"].as_str().unwrap()),
                capture_string(prepared["debug"].as_str().unwrap()),
            ],
        )
        .unwrap();
        assert_eq!(
            wrong,
            capture_string("compiler-error\ncaptured entry does not match discovery")
        );
    }
}

#[test]
fn compiler_capture_refuses_failed_or_mismatched_publication() {
    let mut vm = capture_vm();
    let adapter = vm
        .construct_bytecode_object("CapturedCompiler", vec![])
        .unwrap();
    let collector = captured_fixture(&mut vm, &[("main.oox", "fn main() {}")]);
    let wrong = capture_send(
        &mut vm,
        &adapter,
        "compile:entry:",
        vec![collector.clone(), capture_string("other.oox")],
    )
    .unwrap();
    assert_eq!(
        wrong,
        capture_string("compiler-error\ncaptured entry does not match discovery")
    );
    vm.set_bytecode_object_field(
        collector.clone(),
        "error",
        capture_string("expected expression"),
    )
    .unwrap();
    let failed = capture_send(
        &mut vm,
        &adapter,
        "compile:entry:",
        vec![collector, capture_string("main.oox")],
    )
    .unwrap();
    assert_eq!(
        failed,
        capture_string("compiler-error\nexpected expression")
    );
    let missing = captured_fixture(
        &mut vm,
        &[
            ("main.oox", "import \"child.oox\"; fn main() {}"),
            ("child.oox", "fn child() {}"),
        ],
    );
    vm.set_bytecode_object_field(missing.clone(), "knownPaths", capture_string("main.oox\n"))
        .unwrap();
    let refused_missing = capture_send(
        &mut vm,
        &adapter,
        "compile:entry:",
        vec![missing, capture_string("main.oox")],
    )
    .unwrap();
    assert_eq!(
        refused_missing,
        capture_string("compiler-error\nnative compiler capture missing")
    );
    let unpublished = vm
        .construct_bytecode_object("NativeSourceCollector", vec![])
        .unwrap();
    let refused = capture_send(
        &mut vm,
        &adapter,
        "compile:entry:",
        vec![unpublished, capture_string("main.oox")],
    );
    assert!(
        refused.is_err()
            || matches!(refused, Ok(BytecodeValue::String(ref s)) if s.starts_with("compiler-error\n"))
    );
}

#[test]
fn compiler_capture_publisher_refuses_failed_and_non_capture_values_before_publication() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let program =
        crate::imports::load_import_program(&root.join("oox-compiler-capture.oox")).unwrap();
    typecheck_program(&program).unwrap();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
    let publisher = vm
        .construct_bytecode_object("CompilerCapturePublisher", vec![])
        .unwrap();
    for (value, error) in [
        (
            serde_json::json!({"error":"expected expression"}),
            "expected expression",
        ),
        (
            serde_json::json!({"error":"","kind":"other","formatVersion":1}),
            "invalid compiler capture publication",
        ),
        (
            serde_json::json!({"error":"","kind":"oox-compiler-capture","formatVersion":2}),
            "invalid compiler capture publication",
        ),
    ] {
        assert_eq!(
            capture_send(&mut vm, &publisher, "publish:", vec![capture_json(value)]).unwrap(),
            capture_string("")
        );
        assert_eq!(
            vm.bytecode_object_field(publisher.clone(), "error")
                .unwrap(),
            capture_string(error)
        );
    }
    let core = include_str!("../../../oox-captured-bytecode.oox");
    assert!(!core.contains("File."));
    assert!(!core.contains("Directory."));
    assert!(!core.contains("Process."));
    assert!(!core.contains("SourceSyntax"));
    assert!(!core.contains("SourceCollector"));
    assert!(!core.contains("Json.parse("));
}

#[test]
fn compiler_capture_receipt_verification_is_language_owned_and_precedes_compilation() {
    use sha2::Digest;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut program =
        crate::imports::load_import_program(&root.join("oox-captured-bytecode.oox")).unwrap();
    program.items.extend(
        Parser::new("fn main() {}")
            .unwrap()
            .parse_program()
            .unwrap()
            .items,
    );
    let seed = compiler_bytecode_summary(&program);
    let mut vm = BytecodeVm::parse(&seed, HashMap::new()).unwrap();
    let compiler = vm
        .construct_bytecode_object("OxCompiler", vec![capture_string("oox-ir")])
        .unwrap();
    let source = " fn main() {}";
    let BytecodeValue::String(tokens) =
        capture_send(&mut vm, &compiler, "lex:", vec![capture_string(source)]).unwrap()
    else {
        panic!("expected tokens")
    };
    let lexical = format!("\n{tokens}");
    let discovery = "main.oox\n";
    let core = vm
        .construct_bytecode_object("CapturedBytecodeCompiler", vec![])
        .unwrap();
    let expected = capture_send(
        &mut vm,
        &core,
        "compile:entry:discovery:debug:",
        vec![
            capture_string(&lexical),
            capture_string("main.oox"),
            capture_string(discovery),
            capture_string(""),
        ],
    )
    .unwrap();
    let BytecodeValue::String(expected) = expected else {
        panic!("expected bytecode")
    };
    let hash = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
    let graph = hash(
        format!(
            "{}\nmain.oox\n{}\n",
            hash(b"oox-compiler-source-graph 1\n"),
            hash(source.as_bytes())
        )
        .as_bytes(),
    );
    let metadata = serde_json::json!({"kind":"oox-compiler-capture","formatVersion":1,"entry":"main.oox","sourceGraphSha256":graph,
        "lexicalSha256":hash(lexical.as_bytes()),"lexicalBytes":lexical.len(),"discoverySha256":hash(discovery.as_bytes()),"discoveryBytes":discovery.len(),"debugSha256":hash(b""),"debugBytes":0});
    let valid = format!("{metadata}\n");
    let mut invalid = Vec::new();
    for (field, value) in [
        ("kind", serde_json::json!("other")),
        ("formatVersion", serde_json::json!(2)),
        ("entry", serde_json::json!("other.oox")),
        ("sourceGraphSha256", serde_json::json!("z".repeat(64))),
        ("lexicalSha256", serde_json::json!("0".repeat(64))),
        ("lexicalBytes", serde_json::json!(-1)),
        ("unexpected", serde_json::json!("PRIVATE_CAPTURE_CANARY")),
    ] {
        let mut value_map = metadata.clone();
        value_map[field] = value;
        invalid.push(format!("{value_map}\n"));
    }
    let mut missing = metadata.clone();
    missing.as_object_mut().unwrap().remove("debugBytes");
    invalid.push(format!("{missing}\n"));
    invalid.push(valid.trim_end().to_owned());
    invalid.push(format!(
        "{},\"debugBytes\":0}}\n",
        valid.trim_end().strip_suffix('}').unwrap()
    ));
    invalid.push(format!(
        "{}\n",
        serde_json::to_string_pretty(&metadata).unwrap()
    ));
    invalid.push(" ".repeat(65537));
    program
        .items
        .retain(|item| !matches!(item, crate::ast::Item::Function(f) if f.name == "main"));
    program.items.extend(Parser::new("fn main() -> String { let compiler = CapturedBytecodeCompiler; return [compiler compileCapture: Config.get(\"capture.receipt\") entry: \"main.oox\" lexical: Config.get(\"capture.lexical\") discovery: Config.get(\"capture.discovery\") debug: \"\"]; }").unwrap().parse_program().unwrap().items);
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    let invalid_count = invalid.len();
    for receipt in std::iter::once(valid.clone())
        .chain(invalid)
        .chain(std::iter::once(valid.clone()))
    {
        let settings = HashMap::from([
            ("capture.receipt".into(), receipt.clone()),
            ("capture.lexical".into(), lexical.clone()),
            ("capture.discovery".into(), discovery.into()),
        ]);
        let mut source = Runtime::with_options(
            &program,
            RuntimeOptions {
                settings: settings.clone(),
                ..RuntimeOptions::default()
            },
        );
        let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
        if receipt == valid {
            assert_eq!(source.run_main().unwrap(), Value::String(expected.clone()));
            assert_eq!(vm.call("main", vec![]).unwrap(), capture_string(&expected));
        } else {
            let error = source.run_main().unwrap_err().message;
            assert!(
                error.contains("invalid compiler capture receipt"),
                "{error}"
            );
            assert!(!error.contains("PRIVATE_CAPTURE_CANARY"));
            let error = vm.call("main", vec![]).unwrap_err();
            assert!(
                error.contains("invalid compiler capture receipt"),
                "{error}"
            );
            assert!(!error.contains("PRIVATE_CAPTURE_CANARY"));
        }
        assert!(source.output.is_empty());
        assert!(vm.output.is_empty());
    }
    eprintln!("language capture receipt refusals={invalid_count} runtimes=2 recovery=true");
}
