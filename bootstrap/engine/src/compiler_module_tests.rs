use super::*;

fn module_compilers() -> [String; 2] {
    let source = include_str!("../../../compiler/ooxc.oox");
    let start = source
        .find("        let header = String.concat(\"oox-bytecode 1\\nmodule ")
        .unwrap();
    let end = start + source[start..].find("\n    }").unwrap();
    let old = "        return String.concat(\"oox-bytecode 1\\nmodule \", String.concat(path, String.concat(\"\\n\", String.concat(dependencies, String.concat(metadata, String.concat(constantMetadata, String.concat(debugLocations, bytecodeBody)))))));";
    let mut baseline = source.to_owned();
    baseline.replace_range(start..end, old);
    [&baseline, source]
        .map(|text| compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()))
}

#[test]
fn compiler_module_fragments_preserve_exact_bytes_and_reuse() {
    let artifacts = module_compilers();
    let mut vms = artifacts
        .iter()
        .map(|artifact| BytecodeVm::parse(artifact, HashMap::new()).unwrap())
        .collect::<Vec<_>>();
    let owners = vms
        .iter_mut()
        .map(|vm| {
            vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
                .unwrap()
        })
        .collect::<Vec<_>>();
    let fragments = [
        "",
        "\n",
        "a",
        "\r\n",
        "\0",
        "é雪",
        "\"\\\t",
        "entry main\nfn main\nend\n",
    ];
    for index in 0..64 {
        let args = [
            format!("module-{index}.oox"),
            if index % 2 == 0 {
                "root.oox\nchild.oox\n".into()
            } else {
                "root.oox\n".into()
            },
            if index % 3 == 0 {
                "filesystem\nconfiguration\n".into()
            } else {
                String::new()
            },
            fragments[index % fragments.len()].into(),
            fragments[(index / 2) % fragments.len()].into(),
            fragments[(index / 3) % fragments.len()].repeat(index + 1),
        ]
        .map(BytecodeValue::String)
        .to_vec();
        let mut outputs = Vec::new();
        for (vm, owner) in vms.iter_mut().zip(&owners) {
            vm.instruction_steps = 0;
            vm.execution_started_at = Instant::now();
            outputs.push(
                vm.send_bytecode_message(
                    owner.clone(),
                    "bytecodeModule:imports:capabilities:constants:debug:body:",
                    args.clone(),
                )
                .unwrap(),
            );
        }
        assert_eq!(outputs[0], outputs[1], "fragment case {index}");
    }
}

#[test]
fn compiler_module_fragments_preserve_large_artifact_without_separator_insertion() {
    let artifacts = module_compilers();
    let constants = "constant string \"literal\\n\"\n".repeat(8192);
    let debug = "debug location fn main 1 1\n".repeat(1024);
    let body = "push_string \"value\"\npop\n".repeat(16384);
    let expected = format!("oox-bytecode 1\nmodule large.oox\n{constants}{debug}{body}");
    for artifact in artifacts {
        let mut vm = BytecodeVm::parse(&artifact, HashMap::new()).unwrap();
        let owner = vm
            .construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
            .unwrap();
        let args = ["large.oox", "root.oox\n", "", &constants, &debug, &body]
            .map(|v| BytecodeValue::String(v.into()))
            .to_vec();
        assert_eq!(
            vm.send_bytecode_message(
                owner,
                "bytecodeModule:imports:capabilities:constants:debug:body:",
                args
            )
            .unwrap(),
            BytecodeValue::String(expected.clone())
        );
    }
}

#[test]
fn compiler_module_fragments_preserve_composition_limit_and_overflow_errors() {
    let artifacts = module_compilers();
    let header = "oox-bytecode 1\nmodule edge.oox\n";
    let limit = MAX_STRING_COMPOSITION_BYTES;
    for (path, constants, debug, body, accepted) in [
        (
            "edge.oox".to_owned(),
            String::new(),
            String::new(),
            "x".repeat(limit - header.len()),
            true,
        ),
        (
            "edge.oox".to_owned(),
            String::new(),
            String::new(),
            "x".repeat(limit - header.len() + 1),
            false,
        ),
        (
            "edge.oox".to_owned(),
            "x".repeat(limit - header.len() - 2),
            "y".into(),
            "z".into(),
            true,
        ),
        (
            "edge.oox".to_owned(),
            "x".repeat(limit - header.len() - 1),
            "y".into(),
            "z".into(),
            false,
        ),
        (
            "p".repeat(limit),
            String::new(),
            String::new(),
            String::new(),
            false,
        ),
        (
            "edge.oox".to_owned(),
            "x".repeat(limit),
            String::new(),
            String::new(),
            false,
        ),
        (
            "edge.oox".to_owned(),
            String::new(),
            "x".repeat(limit),
            "y".into(),
            false,
        ),
    ] {
        let mut outputs = Vec::new();
        for artifact in &artifacts {
            let mut vm = BytecodeVm::parse(artifact, HashMap::new()).unwrap();
            let owner = vm
                .construct_bytecode_object(
                    "OxCompiler",
                    vec![BytecodeValue::String("oox-ir".into())],
                )
                .unwrap();
            let args = [&path, "root.oox\n", "", &constants, &debug, &body]
                .map(|v| BytecodeValue::String(v.into()))
                .to_vec();
            let result = vm.send_bytecode_message(
                owner,
                "bytecodeModule:imports:capabilities:constants:debug:body:",
                args,
            );
            assert_eq!(result.is_ok(), accepted);
            if accepted {
                let BytecodeValue::String(text) = result.as_ref().unwrap() else {
                    panic!("expected module")
                };
                assert_eq!(text.len(), limit);
            } else {
                assert!(result
                    .as_ref()
                    .unwrap_err()
                    .contains("String.concat output exceeds"));
            }
            outputs.push(result);
        }
        assert_eq!(outputs[0], outputs[1]);
    }
}
