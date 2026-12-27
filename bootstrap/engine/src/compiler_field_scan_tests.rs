use super::*;

#[test]
fn compiler_primed_fused_policy_preserves_linked_diagnostic_priority() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let patches: Vec<(String,String)> = serde_json::from_str(include_str!("compiler_primed_fused_candidate.json")).unwrap();
    let mut reference = source.to_owned();
    for (before,after) in patches.into_iter().rev() { assert_eq!(reference.matches(&after).count(),1); reference=reference.replace(&after,&before); }
    let inputs = [
        "class A { var a: Number; } fn main() { let value = A; println(Number.add(value.a, 1)); }",
        "class A { var a: Bool; } fn main() { let value = A; println(Number.add(value.a, 1)); }",
        "class A { var a: String; } fn main() { let value = A; println(String.concat(value.a, \"x\")); }",
        "class A { var a: Number; } fn main() { let value = A; println(String.concat(value.a, \"x\")); }",
        "class A { var a: Bool; var a: Number; } fn main() { missing(); Number.wrong(); }",
        "class A { var a: String; } class A { var b: Number; } fn main() { missing(); }",
        "fn main() { Number.wrong(); missing(); }",
        "fn main() { missing(); Number.wrong(); }",
        "class A { var a: Bool; msg value -> Number { return Number.add(self.a, 1); } } fn main() {}",
        "class A { var a: Number; msg value -> Number { return Number.add(self.a, 1); } } fn main() {}",
    ];
    let mut snapshots=Vec::new();
    for text in [reference.as_str(),source] {
        let program=Parser::new(text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
        // This interpreter runs the compiler as a correctness oracle; native
        // production admission keeps its existing resource profile.
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::from([("runtime.max_call_depth".into(),"128".into())])).unwrap();
        let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut values=Vec::new();
        for input in inputs {
            vm.instruction_steps=0;vm.execution_started_at=Instant::now();
            let tokens=vm.send_bytecode_message(compiler.clone(),"lex:",vec![BytecodeValue::String(input.into())]).unwrap();
            values.push(vm.send_bytecode_message(compiler.clone(),"checkLinkedTokens:",vec![tokens]).unwrap());
            values.push(vm.bytecode_object_field(compiler.clone(),"unknownType").unwrap());
        }
        snapshots.push(values);
    }
    assert_eq!(snapshots[0],snapshots[1]);
    assert!(snapshots[0].iter().any(|v| matches!(v,BytecodeValue::String(s) if !s.is_empty())),"fixtures must exercise real refusals");
    eprintln!("combined linked-policy observations={}",snapshots[0].len());
}

#[test]
fn compiler_declaration_field_priming_matches_lazy_queries_across_sources() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let mut reference = source.to_owned();
    let patches: Vec<(String,String)> = serde_json::from_str(include_str!("compiler_primed_fields_candidate.json")).unwrap();
    for (before,after) in patches.into_iter().rev() { assert_eq!(reference.matches(&after).count(),1); reference = reference.replace(&after,&before); }
    let (inputs,long_name) = field_priming_inputs();
    let mut snapshots = Vec::new();
    let mut costs = Vec::new();
    for text in [reference.as_str(),source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap(); typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut values = Vec::new(); let mut work = 0;
        for input in &inputs {
            vm.instruction_steps=0; vm.execution_started_at=Instant::now();
            let BytecodeValue::String(tokens) = vm.send_bytecode_message(compiler.clone(),"lex:",vec![BytecodeValue::String(input.clone())]).unwrap() else { panic!("expected tokens"); };
            for tokens in [tokens.clone(),tokens.replace("\n","\r\n")] {
            vm.instruction_steps=0; vm.execution_started_at=Instant::now();
            vm.set_bytecode_object_field(compiler.clone(),"declarationMetadataOnly",BytecodeValue::Bool(true)).unwrap();
            vm.send_bytecode_message(compiler.clone(),"parseTopLevelJson:",vec![BytecodeValue::String(tokens.clone())]).unwrap();
            let BytecodeValue::Number(retained) = vm.bytecode_object_field(compiler.clone(),"argumentFieldCount").unwrap() else { panic!("expected count"); };
            assert!(retained<=512,"field retention exceeded its existing limit");
            vm.set_bytecode_object_field(compiler.clone(),"declarationMetadataOnly",BytecodeValue::Bool(false)).unwrap();
            values.push(vm.send_bytecode_message(compiler.clone(),"bytecodeDiagnostic:",vec![BytecodeValue::String(String::new())]).unwrap());
            for class in ["A","B","雪"] { for field in ["a","b","flag","missing","f0","f511","f512",long_name.as_str()] {
                values.push(vm.send_bytecode_message(compiler.clone(),"argumentFieldType:field:source:",vec![BytecodeValue::String(class.into()),BytecodeValue::String(field.into()),BytecodeValue::String(tokens.clone())]).unwrap());
            }}
            work += vm.instruction_steps;
            }
        }
        snapshots.push(values); costs.push(work);
    }
    assert_eq!(snapshots[0],snapshots[1]);
    eprintln!("field priming observations={} work={costs:?}",snapshots[0].len());
}

#[test]
fn compiler_declaration_field_priming_native_profiles_match_uncached_scanner() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source = include_str!("../../../compiler/ooxc.oox");
        let mut program = Parser::new(&source).unwrap().parse_program().unwrap();
        program.items.retain(|item| !matches!(item,Item::Function(f) if f.name=="main"));
        let driver = r#"fn main() {
            let compiler = OxCompiler target: "oox-ir";
            let tokens = File.read(Config.get("input"));
            compiler.declarationMetadataOnly = true;
            [compiler parseTopLevelJson: String.concat(tokens, "")];
            compiler.declarationMetadataOnly = false;
            let classes = TokenCursor.new("A\nB\n雪");
            let checking = true;
            while checking {
                if [classes isEmpty] { checking = false; } else {
                    let name = [classes next];
                    let fields = TokenCursor.new("a\nb\nflag\nmissing\nf0\nf511\nf512\n__LONG_FIELD__");
                    let scanning = true;
                    while scanning {
                        if [fields isEmpty] { scanning = false; } else {
                            let field = [fields next];
                            let cached = [compiler argumentFieldType: name field: field source: tokens];
                            let reference = [compiler argumentFieldTypeUncached: name field: field source: tokens];
                            if String.equals(cached, reference) {} else { Runtime.fail("primed field mismatch"); }
                        }
                    }
                }
            }
            println("ok");
        }"#.replace("__LONG_FIELD__",&"a".repeat(129));
        program.items.extend(Parser::new(&driver).unwrap().parse_program().unwrap().items);
        typecheck_program(&program).unwrap();
        // Protocol conformance is checked above; the language compiler erases
        // these compile-time-only records before native lowering as well.
        program.items.retain(|item| !matches!(item,Item::Protocol(_)));
        let summary = compiler_bytecode_summary(&program);
        let bytecode = format!("oox-bytecode 1\nmodule field-priming.oox\ncapability filesystem\ncapability configuration\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let emitter = vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code) = vm.send_bytecode_message(emitter,"lower:",vec![BytecodeValue::String(bytecode)]).unwrap() else { panic!("expected C"); };
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        drop(vm);
        let mut lexer = BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let compiler = lexer.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut tokens = Vec::new();
        for input in field_priming_inputs().0 {
            lexer.instruction_steps=0; lexer.execution_started_at=Instant::now();
            let BytecodeValue::String(text) = lexer.send_bytecode_message(compiler.clone(),"lex:",vec![BytecodeValue::String(input)]).unwrap() else { panic!("expected tokens"); };
            tokens.push(text.clone()); tokens.push(text.replace("\n","\r\n"));
        }
        let dir = env::temp_dir().join(format!("oxide-field-priming-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();fs::write(dir.join("test.c"),&code).unwrap();
        for sanitized in [false,true] {
            let binary=dir.join("test");let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);
            if sanitized { cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]); }
            cc.arg(dir.join("test.c")).arg("-o").arg(&binary);
            if cfg!(target_os="linux") && code.contains("#define OOX_LINK_CRYPTO 1\n") {cc.arg("-lcrypto");}
            let built=cc.output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
            for (index,input) in tokens.iter().enumerate() {
                fs::write(dir.join("input"),input).unwrap();
                let result=std::process::Command::new(&binary).args(["--resource-profile","compiler","--config","input","input","--source","input"]).arg(dir.join("input")).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
                assert!(result.status.success(),"case {index}: {}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());assert_eq!(result.stdout,b"ok\n","case {index}");
            }
            eprintln!("native field priming sanitized={sanitized} cases={} comparisons={}",tokens.len(),tokens.len()*24);
        }
        fs::remove_dir_all(dir).unwrap();
    }).unwrap().join().unwrap();
}

fn field_priming_inputs() -> (Vec<String>,String) {
    let fields = (0..513).map(|i|format!("var f{i}: Number; ")).collect::<String>();
    let long_name = "a".repeat(129);
    let long_type = "T".repeat(257);
    let mut inputs = vec![
        "class A { var a: String; var b: Number; var flag: Bool = true; }".to_owned(),
        "class A { var a: Bool; } class B { var b: String; }".into(),
        "class A { var a: Result<String, Number>; var b: Result<Result<Bytes, String>, Bool>; }".into(),
        "class A { var a: String; } class A { var b: Number; }".into(),
        "class A { var a: String; var a: Number; var b: Bool; }".into(),
        "class 雪 { var a: String; } protocol P { msg a -> String; }".into(),
        format!("class A {{ {fields} }}"),
        format!("class A {{ var {long_name}: String; }}"),
        format!("class {long_type} {{ }} class A {{ var a: {long_type}; }}"),
    ];
    inputs.push(inputs[0].clone());
    (inputs,long_name)
}

#[test]
fn compiler_field_position_index_reduces_distinct_field_traversals() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let start = source.find("        let value = \"\";\n        let indexed = String.equals(className, self.argumentClassName);").unwrap();
    let end = source[start..].find("        if Number.isPositive(Number.subtract(512, self.argumentFieldCount))").unwrap() + start;
    let baseline = format!("{}        let value = [self argumentFieldTypeUncached: className field: fieldName source: sourceTokens];\n{}", &source[..start], &source[end..]);
    let fields = (0..64).map(|i| format!("var\nident f{i}\ncolon\nident Number\nsemicolon\n")).collect::<String>();
    let input = format!("class\nident C\nlbrace\nmsg\nident work\nlbrace\n{}rbrace\n{fields}rbrace", "ident body\n".repeat(4096));
    let mut costs = Vec::new();
    let mut cold_costs = Vec::new();
    let mut observations = Vec::new();
    for text in [&baseline, source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let receiver = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let start = vm.instruction_steps;
        let mut results = Vec::new();
        for index in (0..64).rev() {
            results.push(vm.send_bytecode_message(receiver.clone(), "argumentFieldType:field:source:", vec![BytecodeValue::String("C".into()), BytecodeValue::String(format!("f{index}")), BytecodeValue::String(input.clone())]).unwrap());
            if index == 63 { cold_costs.push(vm.instruction_steps - start); }
        }
        costs.push(vm.instruction_steps - start);
        observations.push(results);
    }
    assert_eq!(observations[0], observations[1]);
    assert!(observations[1].iter().all(|value| value == &BytecodeValue::String("Number".into())));
    assert!(costs[1] * 2 < costs[0], "distinct field traversal costs={costs:?}");
    assert!(cold_costs[1] <= cold_costs[0] + 200, "cold field lookup regressed: {cold_costs:?}");
    eprintln!("distinct field traversal costs={costs:?}");
}

#[test]
fn compiler_field_position_index_handles_capacity_reordering_and_source_reuse() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let baseline = without_argument_field_memo(source);
    let fields = (0..514).map(|i| format!("var\nident f{i}\ncolon\nident Number\nsemicolon\n")).collect::<String>();
    let large = format!("class\nident C\nlbrace\n{fields}var\nident f0\ncolon\nident String\nrbrace");
    let mut outputs = Vec::new();
    for text in [&baseline, source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let receiver = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut observations = Vec::new();
        for input in [&large, &large.replace("ident Number", "ident Bool"), &large] {
            for field in ["f513", "f0", "f511", "absent", "f512", "f1", "f513"] {
                observations.push(vm.send_bytecode_message(receiver.clone(), "argumentFieldType:field:source:", vec![BytecodeValue::String("C".into()), BytecodeValue::String(field.into()), BytecodeValue::String(input.clone())]).unwrap());
            }
        }
        outputs.push(observations);
    }
    assert_eq!(outputs[0], outputs[1]);
    assert_eq!(outputs[1][1], BytecodeValue::String("Number".into()));
    assert_eq!(outputs[1][8], BytecodeValue::String("Bool".into()));
}

#[test]
fn compiler_field_memo_preserves_scanner_results_and_reduces_repeated_work() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let baseline = without_argument_field_memo(source);
    compare_field_scanners(&baseline, source, true);
}

pub(super) fn without_argument_field_memo(source: &str) -> String {
    let historical = super::compiler_cursor_seek_tests::historical_scans(source);
    let source = historical.as_str();
    let start = source.find("    msg argumentFieldType ").unwrap();
    let end = source.find("    msg argumentFieldTypeUncached ").unwrap();
    let baseline = format!("{}{}", &source[..start], &source[end..])
        .replacen("msg argumentFieldTypeUncached ", "msg argumentFieldType ", 1);
    baseline
        .replace("    var argumentFieldSource: String;\n", "")
        .replace("    var argumentFieldTypes: Json;\n", "")
        .replace("    var argumentFieldCount: Number;\n", "")
        .replace("        self.argumentFieldSource = \"\";\n", "")
        .replace("        self.argumentFieldTypes = Json.object();\n", "")
        .replace("        self.argumentFieldCount = 0;\n", "")
}

pub(super) fn without_argument_class_cache(source: &str) -> String {
    let mut source = source.to_owned();
    for field in [
        "argumentClassSource",
        "argumentClassName",
        "argumentClassTail",
    ] {
        for fragment in [
            format!("\n    var {field}: String;\n"),
            format!("        self.{field} = \"\";\n"),
        ] {
            assert_eq!(source.matches(&fragment).count(), 1);
            source = source.replacen(&fragment, "", 1);
        }
    }
    for fragment in [
        "        if String.equals(className, self.argumentClassName) {\n            if String.equals(sourceTokens, self.argumentClassSource) {\n                cursor = TokenCursor.new(self.argumentClassTail);\n                selected = true;\n            }\n        }\n",
        "                        if selected {\n                            self.argumentClassSource = String.concat(sourceTokens, \"\");\n                            self.argumentClassName = String.concat(className, \"\");\n                            self.argumentClassTail = [cursor remaining];\n                        }\n",
    ] {
        assert_eq!(source.matches(fragment).count(), 1);
        source = source.replacen(fragment, "", 1);
    }
    source
}

pub(super) fn without_field_control_filter(source: &str) -> String {
    let start = source.find("    msg argumentFieldType ").unwrap();
    let end = source[start..]
        .find("    msg bytecodeStaticReturnType ")
        .unwrap()
        + start;
    let method = &source[start..end];
    let guard = "            if String.contains(\"class\\nvar\\nlbrace\\nrbrace\", token) {\n";
    let guard_start = method.find(guard).unwrap();
    let guard_end = method.rfind("            }\n        }\n    }").unwrap();
    let body = method[guard_start + guard.len()..guard_end]
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "{}{}{}\n{}{}",
        &source[..start],
        &method[..guard_start],
        body,
        &method[guard_end + "            }\n".len()..],
        &source[end..]
    )
}

#[test]
fn compiler_field_control_filter_preserves_arbitrary_rows_and_reduces_work() {
    let source = without_argument_field_memo(include_str!("../../../compiler/ooxc.oox"));
    let baseline = without_field_control_filter(&source);
    compare_field_scanners(&baseline, &source, false);
}

#[test]
fn compiler_field_class_cache_is_exact_source_bound_and_supports_alternating_fields() {
    let source = without_argument_field_memo(include_str!("../../../compiler/ooxc.oox"));
    let baseline = without_argument_class_cache(&source);
    compare_field_scanners(&baseline, &source, true);
}

fn compare_field_scanners(baseline: &str, source: &str, cached: bool) {
    let artifacts = [baseline, source].map(|text| {
        compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap())
    });
    let mut vms = artifacts
        .iter()
        .map(|text| BytecodeVm::parse(text, HashMap::new()).unwrap())
        .collect::<Vec<_>>();
    let receivers = vms
        .iter_mut()
        .map(|vm| {
            vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
                .unwrap()
        })
        .collect::<Vec<_>>();
    let declaration =
        "class\nident C\nlbrace\nvar\nident value\ncolon\nident String\nsemicolon\nrbrace";
    let mut inputs = vec![
        String::new(),
        declaration.into(),
        declaration.replace('\n', "\r\n"),
        declaration.replace("ident String", "ident Number"),
        format!("rbrace\n{declaration}"),
        format!("class\nident C\nlbrace\nrbrace\n{declaration}"),
        format!("fn\nident f\nlbrace\n{declaration}\nrbrace"),
        "class\nident C\nlbrace\nvar\nident value".into(),
    ];
    // Substrings deliberately enter the conservative filter, but must never be
    // treated as structural tokens. Include rows consumed as malformed names.
    for row in [
        "",
        "c",
        "class",
        "var",
        "lbrace",
        "rbrace",
        "brace",
        "class\0",
        "ident 雪",
        "ident C\0",
        "number 0",
        "string class",
        "colon",
    ] {
        inputs.push(format!("{row}\n{declaration}"));
        inputs.push(format!(
            "class\nident C\nlbrace\n{row}\nvar\nident value\ncolon\nident String\nrbrace"
        ));
        inputs.push(format!("class\n{row}\nlbrace\nrbrace\n{declaration}"));
    }
    let mut observations = 0;
    for input in inputs.iter().chain(inputs.iter().rev()) {
        for class in ["C", "Missing", "", "C\0", "C\n", "C\r"] {
            for field in ["value", "missing", "", "value\0", "value\n"] {
                let outputs = vms
                    .iter_mut()
                    .zip(&receivers)
                    .map(|(vm, receiver)| {
                        vm.send_bytecode_message(
                            receiver.clone(),
                            "argumentFieldType:field:source:",
                            [class, field, input]
                                .into_iter()
                                .map(|s| BytecodeValue::String(s.into()))
                                .collect(),
                        )
                        .unwrap()
                    })
                    .collect::<Vec<_>>();
                assert_eq!(outputs[0], outputs[1], "{class:?} {field:?} {input:?}");
                observations += 1;
            }
        }
    }
    let mut costs = Vec::new();
    for (vm, receiver) in vms.iter_mut().zip(&receivers) {
        let mut measurements = Vec::new();
        for input in [
            format!("{}{declaration}", "ignored\n".repeat(4096)),
            format!(
                "class\nident C\nlbrace\nmsg\nident work\nlbrace\n{}rbrace\nvar\nident value\ncolon\nident String\nrbrace",
                "ident ignored\n".repeat(4096)
            ),
        ] {
            let before = vm.instruction_steps;
            for field in if cached {
                vec!["value", "missing"].repeat(16)
            } else {
                vec!["value"]
            } {
                let output = vm
                    .send_bytecode_message(
                        receiver.clone(),
                        "argumentFieldType:field:source:",
                        vec![
                            BytecodeValue::String("C".into()),
                            BytecodeValue::String(field.into()),
                            BytecodeValue::String(input.clone()),
                        ],
                    )
                    .unwrap();
                assert_eq!(
                    output,
                    BytecodeValue::String(if field == "value" { "String" } else { "" }.into())
                );
            }
            measurements.push(vm.instruction_steps - before);
        }
        costs.push(measurements);
    }
    for index in if !cached { 0..2 } else if baseline.contains("argumentClassSource") { 1..2 } else { 0..1 } {
        assert!(
            costs[1][index] * 100 < costs[0][index] * 80,
            "field filter costs: {costs:?}"
        );
    }
    eprintln!(
        "field cached={cached} observations={observations} baseline={:?} current={:?}",
        costs[0], costs[1]
    );
}
