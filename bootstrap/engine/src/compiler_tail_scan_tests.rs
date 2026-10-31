use super::*;

pub(super) fn without_flow_reachability_index(source: &str) -> String {
    let replacements = [
        ("    var seen: Json;", "    var seen: String;", 1),
        ("self.seen = Json.object();", "self.seen = \"\";", 2),
        ("[self.seen bool: key]", "[self has: key entries: self.seen]", 2),
        // Publishing now happens after the budget check, for both new and
        // revisited nodes. Model an idempotent set in the legacy String index.
        ("[self.seen setBool: key value: true];", "if String.contains(String.concat(\"\\n\", self.seen), String.concat(\"\\n\", String.concat(key, \"\\n\"))) {} else { self.seen = String.concat(self.seen, String.concat(key, \"\\n\")); }", 1),
        ("            [self.seen setBool: key value: false];\n", "", 1),
        ("        if Number.isPositive(Number.subtract(0, index)) {\n            return;\n        }\n", "", 1),
    ];
    let mut baseline=source.to_owned();
    for (from,to,count) in replacements {assert_eq!(source.matches(from).count(),count);baseline=baseline.replace(from,to);}
    baseline
}

#[test]
fn compiler_frame_word_span_preserves_boundaries_and_reduces_work() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let helper = Parser::new("fn frameWordCursor(text: &String) -> SourceCursor { return SourceCursor.new(text); }").unwrap().parse_program().unwrap();
    let mut program = Parser::new(source).unwrap().parse_program().unwrap();
    program.items.extend(helper.items);
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
    let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
    let mut observations = 0;
    for text in ["", "param value", "store_local _scope12_value\r\n", "load_local é雪 value", "send_local a.b:c", "\tload_local a", "a\0b c", "éabc x", "nameé雪 x", "param\u{2003}name", "load_locally x"].into_iter().map(str::to_owned).chain([16383,16384,16385].into_iter().map(|n| "x".repeat(n))).chain(std::iter::once(format!("param {}", "x".repeat(16385)))) {
        let mut results = Vec::new();
        for fast in [false,true] {
            vm.instruction_steps=0;vm.execution_started_at=Instant::now();
            let cursor=vm.call("frameWordCursor",vec![BytecodeValue::String(text.clone())]).unwrap();
            let mut result=Vec::new();
            for _ in 0..2 {
                let value=if fast { vm.send_bytecode_message(compiler.clone(),"packagePlanFrameWord:bounded:",vec![cursor.clone(),BytecodeValue::Bool(text.len()<=16384)]) }
                    else { vm.send_bytecode_message(compiler.clone(),"packagePlanWord:",vec![cursor.clone()]) }.unwrap();
                result.push(format_bytecode_value(&value));
                result.push(format_bytecode_value(&vm.send_bytecode_message(cursor.clone(),"position",vec![]).unwrap()));
                result.push(format_bytecode_value(&vm.send_bytecode_message(cursor.clone(),"peek",vec![]).unwrap()));
                vm.send_bytecode_message(cursor.clone(),"next",vec![]).unwrap();
            }
            results.push(result);
        }
        assert_eq!(results[0],results[1],"input bytes={}",text.len());observations+=1;
    }
    let start = source.find("    msg checkLinkedLocalNames ").unwrap();
    let end = start + source[start..].find("\n    msg ").unwrap();
    let method = &source[start..end];
    let call = "[self packagePlanWord: words]";
    assert_eq!(method.matches(call).count(), 3);
    let cursor = "                            [words resetTo: instruction];\n";
    assert_eq!(method.matches(cursor).count(), 1);
    let bounded = "                            let bounded = Number.isPositive(Number.subtract(16385, Bytes.length(Bytes.fromUtf8(instruction))));\n";
    let older = method.replace(call, "[self packagePlanFrameWord: words bounded: bounded]").replace(cursor, &format!("{cursor}{bounded}"));
    let baseline = format!("{}{}{}", &source[..start], older, &source[end..]);
    let body=format!("fn main\nparam value\n{}load_local value\nreturn_unit\nend", "load_const 1\ncall Number.add 2\npop\n".repeat(256));
    let mut outcomes=Vec::new();let mut costs=Vec::new();
    for variant in [&baseline,source] {
        let program=Parser::new(variant).unwrap().parse_program().unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let compiler=vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let start=vm.instruction_steps;
        outcomes.push(vm.send_bytecode_message(compiler,"checkLinkedLocalNames:",vec![BytecodeValue::String(body.clone())]).unwrap());costs.push(vm.instruction_steps-start);
    }
    assert_eq!(outcomes[0],BytecodeValue::String("".into()));assert_eq!(outcomes[0],outcomes[1]);
    assert!(costs[1]<costs[0],"frame parsing costs={costs:?}");
    eprintln!("frame word observations={observations} baseline={} spans={}",costs[0],costs[1]);
}

#[test]
fn compiler_flow_normalized_state_cache_preserves_states_and_reduces_work() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let cached = r#"                let cached = String.equals(self.order, self.normalizedOrder);
                if cached {
                    cached = String.equals(state, self.normalizedState);
                }
                if cached {
                    next = String.concat(state, "");
                } else {
                    next = [self normalize: state];
                    self.normalizedOrder = String.concat(self.order, "");
                    self.normalizedState = String.concat(next, "");
                }
"#;
    assert_eq!(source.matches(cached).count(), 1);
    let baseline = source.replace(cached, "                next = [self normalize: state];\n");
    let fixtures = [
        ("load_local a\nreturn_unit", "b\na\nunknown\n", "a\nb\n"),
        ("store_local a\nload_local a\nreturn_unit", "", "a\na\n"),
        ("jump_if_false other\nstore_local a\njump done\nlabel other\nstore_local b\nlabel done\nload_local a\nreturn_unit", "", "a\nb\n"),
        ("store_local a\nlabel loop\njump_if_false done\nstore_local b\njump loop\nlabel done\nload_local a\nreturn_unit", "", "b\na\n"),
        ("return_unit\nload_local missing", "", ""),
    ];
    let linear = format!("{}load_local a\nreturn_unit", "push_number 1\npop\n".repeat(512));
    let names = (0..32).map(|i| format!("item{i}\n")).collect::<String>() + "a\n";
    let mut observations = Vec::new();
    let mut costs = Vec::new();
    for variant in [&baseline, source] {
        let program = Parser::new(variant).unwrap().parse_program().unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut results = Vec::new();
        for (body, initial, order) in fixtures.into_iter().chain(std::iter::once((linear.as_str(), "a\n", names.as_str()))).cycle().take(12) {
            let start = vm.instruction_steps;
            let result = vm.send_bytecode_message(flow.clone(), "check:initial:names:", vec![BytecodeValue::String(body.into()), BytecodeValue::String(initial.into()), BytecodeValue::String(order.into())]).unwrap();
            let steps = vm.instruction_steps - start;
            let mut snapshot = vec![format_bytecode_value(&result)];
            for field in ["states", "seen", "error", "updates", "count"] {
                snapshot.push(format_bytecode_value(&vm.bytecode_object_field(flow.clone(), field).unwrap()));
            }
            results.push(snapshot);
            if body == linear { costs.push(steps); }
        }
        observations.push(results);
    }
    assert_eq!(observations[0], observations[1]);
    assert_eq!(costs.len(), 4);
    assert!(costs[2] < costs[0] / 2, "normalization cache costs: {costs:?}");
    assert_eq!(costs[0], costs[1]);assert_eq!(costs[2], costs[3]);
    eprintln!("normalization baseline={} cached={}", costs[0], costs[2]);
}


fn argument_dispatch_baseline(source: &str) -> String {
    let start = source
        .find("    msg bytecodeAfterFirstArgument tokens:")
        .unwrap();
    let end = start
        + source[start..]
            .find("    msg bytecodeValidateStringArgument ")
            .unwrap();
    let old = r#"    msg bytecodeAfterFirstArgument tokens: &String -> String {
        let cursor = TokenCursor.new(tokens);
        let parentheses = 0;
        let brackets = 0;
        let scanning = true;
        while scanning {
            if [cursor isEmpty] { return ""; }
            let token = [cursor next];
            if String.contains("comma\nlparen\nrparen\nlbracket\nrbracket", token) {
                if Number.isPositive(parentheses) {
                } else {
                    if Number.isPositive(brackets) {
                    } else {
                        if String.equals(token, "comma") { return [cursor remaining]; }
                        if String.equals(token, "rparen") { return ""; }
                    }
                }
                if String.equals(token, "lparen") { parentheses = Number.add(parentheses, 1); }
                if String.equals(token, "rparen") { parentheses = Number.subtract(parentheses, 1); }
                if String.equals(token, "lbracket") { brackets = Number.add(brackets, 1); }
                if String.equals(token, "rbracket") { brackets = Number.subtract(brackets, 1); }
            }
        }
        return "";
    }

"#;
    format!("{}{}{}", &source[..start], old, &source[end..])
}

#[test]
fn compiler_argument_dispatch_preserves_nested_and_malformed_boundaries() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let baseline = argument_dispatch_baseline(source);
    let artifacts = [&baseline, source].map(|text| {
        compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap())
    });
    let mut vms = artifacts
        .iter()
        .map(|artifact| BytecodeVm::parse(artifact, HashMap::new()).unwrap())
        .collect::<Vec<_>>();
    let receivers = vms
        .iter_mut()
        .map(|vm| {
            vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
                .unwrap()
        })
        .collect::<Vec<_>>();
    let rows = [
        "comma",
        "lparen",
        "rparen",
        "lbracket",
        "rbracket",
        "ident value",
        "",
        "paren",
        "\0",
        "é",
        "comma extra",
    ];
    let mut observations = 0;
    for n in 0..rows.len().pow(4) {
        let mut n = n;
        let mut input = String::new();
        for _ in 0..4 {
            input.push_str(rows[n % rows.len()]);
            input.push('\n');
            n /= rows.len();
        }
        input.push_str("comma\nident tail\n\n");
        for input in [input.clone(), input.replace('\n', "\r\n")] {
            let results = vms
                .iter_mut()
                .zip(&receivers)
                .map(|(vm, receiver)| {
                    vm.instruction_steps = 0;
                    vm.execution_started_at = Instant::now();
                    vm.send_bytecode_message(
                        receiver.clone(),
                        "bytecodeAfterFirstArgument:",
                        vec![BytecodeValue::String(input.clone())],
                    )
                    .unwrap()
                })
                .collect::<Vec<_>>();
            assert_eq!(results[0], results[1], "{input:?}");
            observations += 1;
        }
    }
    for (open, close) in [("lparen", "rparen"), ("lbracket", "rbracket")] {
        let input = format!(
            "{}number 1\n{}comma\nident tail",
            format!("{open}\n").repeat(2048),
            format!("{close}\n").repeat(2048)
        );
        let mut costs = Vec::new();
        for (vm, receiver) in vms.iter_mut().zip(&receivers) {
            vm.instruction_steps = 0;
            vm.execution_started_at = Instant::now();
            assert_eq!(
                vm.send_bytecode_message(
                    receiver.clone(),
                    "bytecodeAfterFirstArgument:",
                    vec![BytecodeValue::String(input.clone())]
                )
                .unwrap(),
                BytecodeValue::String("ident tail".into())
            );
            costs.push(vm.instruction_steps);
        }
        assert!(costs[1] < costs[0], "{open}: {costs:?}");
        eprintln!("argument boundary {open} steps={costs:?}");
    }
    eprintln!("argument dispatch differential observations={observations}");
}

#[test]
fn compiler_argument_dispatch_preserves_complete_outputs_at_production_limits() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let directory = env::temp_dir().join(format!(
        "oxide-argument-dispatch-{:032x}",
        rand::random::<u128>()
    ));
    fs::create_dir(&directory).unwrap();
    let path = directory.join("compiler.oox");
    let current = include_str!("../../../compiler/ooxc.oox");
    let baseline = argument_dispatch_baseline(current);
    let mut compilers = Vec::new();
    for text in [&baseline, current] {
        fs::write(&path, text).unwrap();
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        let mut vm = BytecodeVm::parse(
            &compiler_bytecode_summary(&program),
            HashMap::from([
                ("compiler.input".into(), path.to_string_lossy().into_owned()),
                ("compiler.mode".into(), "bytecode-value".into()),
                ("runtime.max_call_depth".into(), "8192".into()),
            ]),
        )
        .unwrap();
        assert_eq!(vm.max_instruction_steps, 50000000);
        assert_eq!(vm.max_execution_duration, Duration::from_millis(30000));
        let BytecodeValue::String(artifact) = vm.call("main", vec![]).unwrap() else {
            panic!("compiler artifact required")
        };
        assert!(artifact.starts_with("oox-bytecode 1\n"));
        compilers.push(artifact);
    }
    for input in [
        "compiler/ooxc.oox",
        "oox-native.oox",
        "oox-staged-compiler.oox",
    ] {
        let mut outputs = Vec::new();
        let mut costs = Vec::new();
        for artifact in &compilers {
            let mut vm = BytecodeVm::parse(
                artifact,
                HashMap::from([
                    (
                        "compiler.input".into(),
                        root.join(input).to_string_lossy().into_owned(),
                    ),
                    ("compiler.mode".into(), "bytecode-value".into()),
                    ("runtime.max_call_depth".into(), "8192".into()),
                ]),
            )
            .unwrap();
            assert_eq!(vm.max_instruction_steps, 50000000);
            assert_eq!(vm.max_execution_duration, Duration::from_millis(30000));
            let BytecodeValue::String(output) = vm.call("main", vec![]).unwrap() else {
                panic!("bytecode required")
            };
            assert!(output.starts_with("oox-bytecode 1\n"), "{input}: {output}");
            costs.push(vm.instruction_steps);
            outputs.push(output);
        }
        assert_eq!(outputs[0], outputs[1], "{input}");
        assert!(costs[1] < costs[0], "{input}: {costs:?}");
        eprintln!(
            "argument dispatch complete input={input} steps={costs:?} bytes={}",
            outputs[1].len()
        );
    }
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn compiler_argument_control_filter_preserves_malformed_depth_and_reduces_work() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let start = source
        .find("    msg bytecodeAfterFirstArgument tokens:")
        .unwrap();
    let end = start
        + source[start..]
            .find("    msg bytecodeValidateStringArgument ")
            .unwrap();
    let method = &source[start..end];
    let guard = "            if String.contains(\"comma\\nlparen\\nrparen\\nlbracket\\nrbracket\", token) {\n";
    let a = method.find(guard).unwrap();
    let b = method
        .rfind("            }\n        }\n        return")
        .unwrap();
    let body = method[a + guard.len()..b]
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let baseline = format!(
        "{}{}{}\n{}{}",
        &source[..start],
        &method[..a],
        body,
        &method[b + "            }\n".len()..],
        &source[end..]
    );
    let artifacts = [&baseline, source]
        .map(|s| compiler_bytecode_summary(&Parser::new(s).unwrap().parse_program().unwrap()));
    let mut vms = artifacts
        .iter()
        .map(|s| BytecodeVm::parse(s, HashMap::new()).unwrap())
        .collect::<Vec<_>>();
    let receivers = vms
        .iter_mut()
        .map(|vm| {
            vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
                .unwrap()
        })
        .collect::<Vec<_>>();
    let rows = [
        "comma",
        "lparen",
        "rparen",
        "lbracket",
        "rbracket",
        "ident value",
        "",
        "paren",
        "\0",
    ];
    let mut observations = 0;
    for number in 0..rows.len().pow(4) {
        let mut remainder = number;
        let mut input = String::new();
        for _ in 0..4 {
            input.push_str(rows[remainder % rows.len()]);
            input.push('\n');
            remainder /= rows.len();
        }
        input.push_str("comma\nident tail");
        for input in [input.clone(), input.replace('\n', "\r\n")] {
            let outputs = vms
                .iter_mut()
                .zip(&receivers)
                .map(|(vm, receiver)| {
                    vm.send_bytecode_message(
                        receiver.clone(),
                        "bytecodeAfterFirstArgument:",
                        vec![BytecodeValue::String(input.clone())],
                    )
                    .unwrap()
                })
                .collect::<Vec<_>>();
            assert_eq!(outputs[0], outputs[1], "{input:?}");
            observations += 1;
        }
    }
    let mut costs = Vec::new();
    for (vm, receiver) in vms.iter_mut().zip(&receivers) {
        let before = vm.instruction_steps;
        let output = vm
            .send_bytecode_message(
                receiver.clone(),
                "bytecodeAfterFirstArgument:",
                vec![BytecodeValue::String(format!(
                    "{}comma\nident tail",
                    "ident value\n".repeat(4096)
                ))],
            )
            .unwrap();
        assert_eq!(output, BytecodeValue::String("ident tail".into()));
        costs.push(vm.instruction_steps - before);
    }
    assert!(
        costs[1] * 100 < costs[0] * 70,
        "argument filter costs: {costs:?}"
    );
    eprintln!("argument filter observations={observations} costs={costs:?}");
}

#[test]
fn compiler_tail_scans_preserve_boundaries_errors_and_reduce_work() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let start = source.find("    msg bytecodeAfterCall tokens:").unwrap();
    let end = start
        + source[start..]
            .find("    msg bytecodeSelfFieldAssignment ")
            .unwrap();
    let current = &source[start..end];
    let closing_check = "                if Number.isPositive(depth) {\n\n                } else {\n                    return [cursor remaining];\n                }\n";
    assert_eq!(current.matches("        while true {").count(), 2);
    assert_eq!(current.matches(closing_check).count(), 2);
    let previous = current
        .replace(
            "        while true {",
            "        while Number.isPositive(depth) {",
        )
        .replace(closing_check, "");
    let baseline = format!("{}{}{}", &source[..start], previous, &source[end..]);
    let mut cases: Vec<(String, String, String, String)> = Vec::new();
    for (selector, open, close, unterminated) in [
        (
            "bytecodeAfterCall:",
            "lparen",
            "rparen",
            "unterminated bytecode call",
        ),
        (
            "bytecodeAfterMessageExpression:",
            "lbracket",
            "rbracket",
            "unterminated bytecode message",
        ),
    ] {
        let prefix = if selector == "bytecodeAfterCall:" {
            "lparen\n"
        } else {
            ""
        };
        for (body, tail, error) in [
            (format!("{close}"), String::new(), ""),
            (
                format!("{close}\nident tail\n{close}\nnumber 7"),
                "ident tail\n".to_owned() + close + "\nnumber 7",
                "",
            ),
        ] {
            cases.push((
                selector.into(),
                format!("{prefix}{body}"),
                tail,
                error.into(),
            ));
        }
        for depth in [1, 2, 8, 64] {
            let body = format!(
                "{}{}{close}\nident tail\n{open}",
                format!("{open}\n").repeat(depth),
                format!("{close}\n").repeat(depth)
            );
            cases.push((
                selector.into(),
                format!("{prefix}{body}"),
                format!("ident tail\n{open}"),
                "".into(),
            ));
            cases.push((
                selector.into(),
                format!(
                    "{prefix}{}{}",
                    format!("{open}\n").repeat(depth),
                    format!("{close}\n").repeat(depth)
                ),
                "".into(),
                unterminated.into(),
            ));
        }
        cases.push((
            selector.into(),
            prefix.into(),
            "".into(),
            unterminated.into(),
        ));
        for token in [
            "",
            "\0",
            "ident \0",
            "string lparen rparen lbracket rbracket",
            "paren",
            "r",
            "lparenSuffix",
            "rparenSuffix",
            "lbracketSuffix",
            "rbracketSuffix",
            " lparen",
            "\u{2003}rparen",
            "number 7",
        ] {
            cases.push((
                selector.into(),
                format!("{prefix}{token}\n{close}\nident tail"),
                "ident tail".into(),
                "".into(),
            ));
            cases.push((
                selector.into(),
                format!("{prefix}{token}"),
                "".into(),
                unterminated.into(),
            ));
        }
        cases.push((
            selector.into(),
            format!("{prefix}{open}\nnumber 1\n{close}\n{close}\nident tail").replace('\n', "\r\n"),
            "ident tail".into(),
            "".into(),
        ));
    }
    for input in [
        "",
        "ident x",
        "rparen",
        "lparenSuffix\nrparen",
        " lparen\nrparen",
        "\0\nlparen\nrparen",
    ] {
        cases.push((
            "bytecodeAfterCall:".into(),
            input.into(),
            "".into(),
            "expected opening parenthesis for bytecode call".into(),
        ));
    }
    cases.push((
        "bytecodeAfterMessageExpression:".into(),
        "".into(),
        "".into(),
        "unterminated bytecode message".into(),
    ));
    let mut outcomes = Vec::new();
    let mut costs = Vec::new();
    for text in [&baseline, source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        let mut vm =
            BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm
            .construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
            .unwrap();
        let fields = [
            "unknownType",
            "bytecodeBodyTail",
            "bytecodeBoundLocals",
            "bytecodeBlockError",
        ];
        for field in fields {
            vm.set_bytecode_object_field(
                compiler.clone(),
                field,
                BytecodeValue::String(format!("prior:{field}")),
            )
            .unwrap();
        }
        let mut results = Vec::new();
        for prior in ["", "prior message error"] {
            for (selector, input, tail, error) in &cases {
                vm.set_bytecode_object_field(
                    compiler.clone(),
                    "bytecodeMessageError",
                    BytecodeValue::String(prior.into()),
                )
                .unwrap();
                let result = vm
                    .send_bytecode_message(
                        compiler.clone(),
                        selector,
                        vec![BytecodeValue::String(input.clone())],
                    )
                    .unwrap();
                assert_eq!(
                    result,
                    BytecodeValue::String(tail.clone()),
                    "{selector} {input:?}"
                );
                let diagnostic = vm
                    .bytecode_object_field(compiler.clone(), "bytecodeMessageError")
                    .unwrap();
                assert_eq!(
                    diagnostic,
                    BytecodeValue::String(if prior.is_empty() {
                        error.clone()
                    } else {
                        prior.into()
                    }),
                    "{selector} {input:?}"
                );
                for field in fields {
                    assert_eq!(
                        vm.bytecode_object_field(compiler.clone(), field).unwrap(),
                        BytecodeValue::String(format!("prior:{field}"))
                    );
                }
                results.push((result, diagnostic));
            }
        }
        let mut measured = Vec::new();
        for (selector, prefix, close) in [
            ("bytecodeAfterCall:", "lparen\n", "rparen"),
            ("bytecodeAfterMessageExpression:", "", "rbracket"),
        ] {
            vm.set_bytecode_object_field(
                compiler.clone(),
                "bytecodeMessageError",
                BytecodeValue::String("".into()),
            )
            .unwrap();
            let input = format!(
                "{prefix}{}{close}\nident exact_tail",
                "ident body\n".repeat(8192)
            );
            let before = vm.instruction_steps;
            let result = vm
                .send_bytecode_message(
                    compiler.clone(),
                    selector,
                    vec![BytecodeValue::String(input)],
                )
                .unwrap();
            measured.push(vm.instruction_steps - before);
            assert_eq!(result, BytecodeValue::String("ident exact_tail".into()));
            assert_eq!(
                vm.bytecode_object_field(compiler.clone(), "bytecodeMessageError")
                    .unwrap(),
                BytecodeValue::String("".into())
            );
        }
        costs.push(measured);
        outcomes.push(results);
    }
    assert_eq!(outcomes[0], outcomes[1]);
    for scanner in 0..2 {
        assert!(
            costs[1][scanner] < costs[0][scanner],
            "tail scanner must reduce instructions: {costs:?}"
        );
    }
    eprintln!(
        "tail scan differential_cases={} previous={:?} current={:?}",
        outcomes[0].len(),
        costs[0],
        costs[1]
    );
}

#[test]
fn compiler_symbol_alias_preserves_lexer_state_and_reduces_work() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let start = source.find("    msg lexCursor ").unwrap();
    let end = start
        + source[start..]
            .find("    msg lexIdentifierCursor ")
            .unwrap();
    let current = &source[start..end];
    let alias = "        let symbols = self.symbolTokens;\n";
    assert_eq!(current.matches(alias).count(), 1);
    assert_eq!(current.matches("[symbols string: character]").count(), 1);
    let previous = current.replace(alias, "").replace(
        "[symbols string: character]",
        "[self.symbolTokens string: character]",
    );
    let baseline = format!("{}{}{}", &source[..start], previous, &source[end..]);
    let cases = vec![
        "".to_owned(),
        "(){}[]:;,.&=<>".into(),
        "import \"a.oox\"; fn main() { let x = 12; println(\"hi\"); }".into(),
        "// () ignored\nlet café = \"é\";\n\0 -> - /".into(),
        "\"unterminated".into(),
        "\"line\nbreak\"".into(),
        "\"escaped\\\"quote\"".into(),
        "import missing; import \"x.oox\"; // tail".into(),
        "()\r\n{}\t[]\u{2003}:;,.&=<>".into(),
        "();".repeat(6000),
        source.to_owned(),
        include_str!("../../../runtime/native-c.oox").to_owned(),
    ];
    let flags = [
        "lexing",
        "lexChunking",
        "lexImportProjection",
        "lexImportPath",
        "lexImportTerminator",
        "lexStringActive",
        "lexCommentActive",
    ];
    let mut observations = Vec::new();
    let mut costs = Vec::new();
    for text in [&baseline, source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        let mut vm =
            BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let mut results = Vec::new();
        for projection in [false, true] {
            for input in &cases {
                // Independent requests retain the default quotas and deadline.
                vm.instruction_steps = 0;
                vm.execution_started_at = Instant::now();
                let compiler = vm
                    .construct_bytecode_object(
                        "OxCompiler",
                        vec![BytecodeValue::String("oox-ir".into())],
                    )
                    .unwrap();
                let output = if projection {
                    let buffer =
                        BytecodeValue::TokenBuffer(Rc::new(RefCell::new(TokenBufferValue {
                            tokens: vec![],
                            cursor: 0,
                            bytes: 0,
                        })));
                    vm.send_bytecode_message(
                        compiler.clone(),
                        "lexImports:buffer:",
                        vec![BytecodeValue::String(input.clone()), buffer.clone()],
                    )
                    .unwrap();
                    vm.send_bytecode_message(buffer, "join", vec![]).unwrap()
                } else {
                    vm.send_bytecode_message(
                        compiler.clone(),
                        "lex:",
                        vec![BytecodeValue::String(input.clone())],
                    )
                    .unwrap()
                };
                let state =
                    flags.map(|field| vm.bytecode_object_field(compiler.clone(), field).unwrap());
                results.push((output, state));
            }
        }
        vm.instruction_steps = 0;
        vm.execution_started_at = Instant::now();
        let compiler = vm
            .construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
            .unwrap();
        for replacement in ["custom_one", "custom_two"] {
            let mapping =
                BytecodeValue::Json(Rc::new(RefCell::new(serde_json::json!({"(": replacement}))));
            vm.set_bytecode_object_field(compiler.clone(), "symbolTokens", mapping)
                .unwrap();
            let output = vm
                .send_bytecode_message(
                    compiler.clone(),
                    "lex:",
                    vec![BytecodeValue::String("(".into())],
                )
                .unwrap();
            assert_eq!(output, BytecodeValue::String(replacement.into()));
            let state =
                flags.map(|field| vm.bytecode_object_field(compiler.clone(), field).unwrap());
            results.push((output, state));
        }
        vm.instruction_steps = 0;
        vm.execution_started_at = Instant::now();
        let compiler = vm
            .construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
            .unwrap();
        let before = vm.instruction_steps;
        let output = vm
            .send_bytecode_message(
                compiler.clone(),
                "lex:",
                vec![BytecodeValue::String("(){}[]:;,.&=<>".repeat(4096))],
            )
            .unwrap();
        costs.push(vm.instruction_steps - before);
        let BytecodeValue::String(tokens) = &output else {
            panic!("expected tokens")
        };
        assert_eq!(tokens.lines().count(), 14 * 4096);
        let state = flags.map(|field| vm.bytecode_object_field(compiler.clone(), field).unwrap());
        results.push((output, state));
        observations.push(results);
    }
    assert_eq!(observations[0], observations[1]);
    assert!(
        costs[1] < costs[0],
        "symbol alias must reduce instruction work: {costs:?}"
    );
    eprintln!(
        "symbol alias differential_cases={} previous={} current={}",
        observations[0].len(),
        costs[0],
        costs[1]
    );
}
