use super::*;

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
