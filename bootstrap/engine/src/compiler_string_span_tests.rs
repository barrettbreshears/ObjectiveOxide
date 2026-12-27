use super::*;

const WORD_PREFIX: &str = r##"        let first = [cursor takeAsciiWhile: "!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~"];
        if String.isEmpty(first) {} else {
            if [cursor isEmpty] { return String.concat(first, ""); }
            if String.isWhitespace([cursor peek]) { return String.concat(first, ""); }
        }
"##;

pub(super) fn without_word_fast_returns(source: &str) -> String {
    assert_eq!(source.matches(WORD_PREFIX).count(), 2);
    let mut reference = source.replace(WORD_PREFIX, "");
    for name in ["output", "word"] {
        let append = format!("        if String.isEmpty(first) {{}} else {{ [{name} append: first]; }}\n");
        assert_eq!(reference.matches(&append).count(), 1);
        reference = reference.replace(&append, "");
    }
    reference
}

#[test]
fn compiler_instruction_cursor_reuse_preserves_flow_and_linked_diagnostics() {
    let source = include_str!("../../../compiler/ooxc.oox");
    assert_eq!(source.matches("let words = SourceCursor.new(\"\");").count(),4);
    assert_eq!(source.matches("[words resetTo: line];").count(),1);
    assert_eq!(source.matches("[words resetTo: instruction];").count(),2);
    let reference = source.replace("        let words = SourceCursor.new(\"\");\n","")
        .replace("[words resetTo: [input next]];","let words = SourceCursor.new([input next]);")
        .replace("[words resetTo: line];","let words = SourceCursor.new(line);")
        .replace("[words resetTo: instruction];","let words = SourceCursor.new(instruction);");
    let dense = format!("fn dense\nparam a\n{}load_local a\nreturn_value\nend", "load_const 1\npop\n".repeat(512));
    let fixtures = vec![dense.clone(),"fn missing\nload_local unknown\nreturn_unit\nend".into(),
        "fn one\nstore_local a\nload_local a\nreturn_value\nend\nfn two\nload_local a\nreturn_unit\nend".into(),
        "fn unicode\nparam 雪\nload_local 雪\nreturn_value\nend".into(),
        "fn branch\nparam a\njump_if_false other\nstore_local b\njump done\nlabel other\nlabel done\nload_local b\nreturn_value\nend".into(),
        "fn labels\nlabel x\nlabel x\nreturn_unit\nend".into(),
        format!("fn long\nload_const {}\nreturn_unit\nend","x".repeat(16385)),
        "fn nul\nload_local a\0tail\nreturn_unit\nend".into()];
    let mut results = Vec::new();let mut costs = Vec::new();
    for text in [&reference,source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut observations = Vec::new();
        for body in fixtures.iter().cycle().take(fixtures.len()*2) {
            let before = vm.instruction_steps;
            let output = vm.send_bytecode_message(compiler.clone(),"checkLinkedLocalNames:",vec![BytecodeValue::String(body.clone())]).unwrap();
            observations.push(format_bytecode_value(&output));
            if body == &dense {costs.push(vm.instruction_steps-before);}
        }
        for code in ["", "load_local a", "store_local a\nload_local a", "store_local b", "jump_if_false other\nload_local missing", "load_local 雪", "load_local a\0tail", "\tload_local a\r\nload_local b"] {
            for condition in [false,true] {
                let output = vm.send_bytecode_message(compiler.clone(),"checkLexicalInstructions:locals:declared:condition:",vec![BytecodeValue::String(code.into()),BytecodeValue::String("a\n雪\n".into()),BytecodeValue::String("b".into()),BytecodeValue::Bool(condition)]).unwrap();
                observations.push(format_bytecode_value(&output));
            }
        }
        results.push(observations);
    }
    assert_eq!(results[0],results[1]);assert_eq!(costs.len(),4);
    eprintln!("instruction cursor reuse costs={costs:?}");
}

#[test]
fn compiler_flow_constant_operand_skip_preserves_state_and_diagnostics() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let skip = "                if String.equals(operation, \"load_const\") {} else {\n                    operand = [self word: words];\n                }";
    assert_eq!(source.matches(skip).count(), 1);
    let reference = source.replace(skip, "                operand = [self word: words];");
    let dense = format!("{}return_unit", "load_const 123456789\npop\n".repeat(1024));
    let fixtures = [
        dense.clone(),
        "load_const 1\nload_local missing\nreturn_unit".into(),
        "load_const 0\njump_if_false other\nstore_local a\njump done\nlabel other\nlabel done\nload_local a\nreturn_unit".into(),
        format!("load_const {}\nreturn_unit", "雪".repeat(1024)),
        format!("load_const {}\nreturn_unit", "x".repeat(16385)),
        "load_const \"unterminated\nreturn_unit".into(),
    ];
    let mut results = Vec::new();
    let mut costs = Vec::new();
    for text in [&reference, source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut observations = Vec::new();
        for body in &fixtures {
            let before = vm.instruction_steps;
            let output = vm.send_bytecode_message(flow.clone(), "check:initial:names:", vec![BytecodeValue::String(body.clone()), BytecodeValue::String(String::new()), BytecodeValue::String("a\n".into())]).unwrap();
            if body == &dense { costs.push(vm.instruction_steps - before); }
            observations.push(format_bytecode_value(&output));
            for field in ["states", "seen", "operations", "count", "updates", "error", "labelNames"] {
                observations.push(format_bytecode_value(&vm.bytecode_object_field(flow.clone(), field).unwrap()));
            }
        }
        results.push(observations);
    }
    assert_eq!(results[0], results[1]);
    assert!(costs[1] < costs[0], "constant operand costs={costs:?}");
    eprintln!("constant operand costs={costs:?}");
}

#[test]
fn compiler_word_fast_returns_preserve_repeated_reads_and_unicode_state() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let reference = without_word_fast_returns(source);
    let helper = "fn wordCursor(text: &String) -> SourceCursor { return SourceCursor.new(text); }";
    let mut inputs = vec![String::new(), " \t\n".into(), "load_local value".into(), "abcé雪😀 rest".into(), "éASCII_tail word".into(), "abc\0def rest".into(), "\\quoted\"[]{} tail".into(), "a".repeat(16385)];
    for ch in (0..=127).map(char::from).chain(['é', '雪', '😀', '\u{a0}', '\u{2003}']) {
        inputs.push(format!("a{ch}b next"));
        inputs.push(format!("{ch}word tail"));
    }
    let mut snapshots = Vec::new();
    let mut costs = Vec::new();
    for text in [&reference, source] {
        let mut program = Parser::new(text).unwrap().parse_program().unwrap();
        program.items.extend(Parser::new(helper).unwrap().parse_program().unwrap().items);
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut observations = Vec::new();
        for input in &inputs {
            for (receiver, selector) in [(&compiler, "packagePlanWord:"), (&flow, "word:")] {
                let cursor = vm.call("wordCursor", vec![BytecodeValue::String(input.clone())]).unwrap();
                for _ in 0..3 {
                    observations.push(vm.send_bytecode_message(receiver.clone(), selector, vec![cursor.clone()]).unwrap());
                    for method in ["position", "peek", "isEmpty", "next"] { observations.push(vm.send_bytecode_message(cursor.clone(), method, vec![]).unwrap()); }
                }
            }
        }
        let mut measured = 0;
        for _ in 0..128 {
            let cursor = vm.call("wordCursor", vec![BytecodeValue::String("load_local value".into())]).unwrap();
            let before = vm.instruction_steps;
            assert_eq!(vm.send_bytecode_message(compiler.clone(), "packagePlanWord:", vec![cursor]).unwrap(), BytecodeValue::String("load_local".into()));
            measured += vm.instruction_steps - before;
        }
        costs.push(measured);
        snapshots.push(observations);
    }
    assert_eq!(snapshots[0], snapshots[1]);
    assert!(costs[1] < costs[0], "word return costs={costs:?}");
    eprintln!("word fast-return inputs={} repeated costs={costs:?}", inputs.len());
}

#[test]
fn compiler_word_spans_preserve_unicode_and_cursor_remainders() {
    let independent = without_word_fast_returns(include_str!("../../../compiler/ooxc.oox"));
    let source = independent.as_str();
    let mut baseline = source.to_owned();
    let alphabet_line = source.lines().find(|line| line.contains("let plain = [cursor takeAsciiWhile:") && line.contains("\\\\")).unwrap();
    assert_eq!(source.matches(alphabet_line).count(), 2);
    baseline = baseline.replace(&format!("{alphabet_line}\n"), "");
    for name in ["output", "word"] {
        let fast = format!("            if String.isEmpty(plain) {{ [{name} append: [cursor next]]; }} else {{ [{name} append: plain]; }}");
        assert_eq!(baseline.matches(&fast).count(), 1);
        baseline = baseline.replace(&fast, &format!("            [{name} append: [cursor next]];"));
    }
    let helpers = "fn cursor(text: &String) -> SourceCursor { return SourceCursor.new(text); }";
    let mut cases = vec![String::new(), " abc tail".into(), "abc\0é雪😀 rest".into(), "a".repeat(4096)];
    for ch in (0..=127).map(char::from).chain(['é', '雪', '\u{a0}', '\u{2003}']) {
        cases.push(format!("a{ch}b tail"));
        cases.push(format!("{ch}word tail"));
    }
    let mut results = Vec::new();
    for text in [&baseline, source] {
        let mut program = Parser::new(text).unwrap().parse_program().unwrap();
        program.items.extend(Parser::new(helpers).unwrap().parse_program().unwrap().items);
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut observations = Vec::new();
        for input in &cases {
            for (receiver, selector) in [(&compiler, "packagePlanWord:"), (&flow, "word:")] {
                let cursor = vm.call("cursor", vec![BytecodeValue::String(input.clone())]).unwrap();
                let value = vm.send_bytecode_message(receiver.clone(), selector, vec![cursor.clone()]).unwrap();
                let position = vm.send_bytecode_message(cursor.clone(), "position", vec![]).unwrap();
                let mut rest = String::new();
                while vm.send_bytecode_message(cursor.clone(), "isEmpty", vec![]).unwrap() == BytecodeValue::Bool(false) {
                    let BytecodeValue::String(ch) = vm.send_bytecode_message(cursor.clone(), "next", vec![]).unwrap() else { panic!("expected character") };
                    rest.push_str(&ch);
                }
                observations.push((value, position, rest));
            }
        }
        results.push(observations);
    }
    assert_eq!(results[0], results[1]);
}

const FAST: &str = r#"            let plain = [cursor takeAsciiWhile: " !#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_`abcdefghijklmnopqrstuvwxyz{|}~"];
            if String.isEmpty(plain) {} else {
                text = String.concat(text, plain);
            }
"#;

#[test]
fn compiler_string_span_preserves_tokens_cursor_and_projection_state() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let source = include_str!("../../../compiler/ooxc.oox");
        assert_eq!(source.matches(FAST).count(), 1);
        let baseline = source.replace(FAST, "");
        let helpers = "fn main() {} fn cursor(text: &String) -> SourceCursor { return SourceCursor.new(text); } fn buffer() -> TokenBuffer { return TokenBuffer.new(); }";
        let mut cases = ["", "\"tail", "abc\"tail", "a\\\"b\"tail", "a\\\\b\"tail", "a\\n\"tail", "a\nrest", "a\\\nrest", "a\r\t\0é雪😀\"tail", "unterminated\\", "éASCII😀END\"remaining"].into_iter().map(str::to_owned).collect::<Vec<_>>();
        cases.push(format!("{}\"tail", (0..128).map(|i| char::from_u32(i).unwrap()).collect::<String>()));
        let symbols = ["a", " ", "_", "\"", "\\", "\n", "\r", "\t", "\0", "é", "雪", "😀", "#", "[", "]", "`"];
        let mut seed = 17u64;
        for _ in 0..64 {
            let mut text = String::new();
            for _ in 0..64 { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1); text.push_str(symbols[(seed >> 32) as usize % symbols.len()]); }
            cases.push(text);
        }
        let large = format!("{}\"tail", "static int sample(void) { return 123; } ".repeat(512));
        cases.push(large.clone());
        let mut outputs = Vec::new(); let mut costs = Vec::new();
        for compiler_source in [&baseline, source] {
            let mut program = Parser::new(compiler_source).unwrap().parse_program().unwrap();
            program.items.extend(Parser::new(helpers).unwrap().parse_program().unwrap().items);
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
            let mut observations = Vec::new();
            for text in &cases {
                for projection in [false, true] {
                    for initial in ["", "prefix\\"] {
                        vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
                        vm.set_bytecode_object_field(compiler.clone(), "lexImportProjection", BytecodeValue::Bool(projection)).unwrap();
                        vm.set_bytecode_object_field(compiler.clone(), "lexImportPath", BytecodeValue::Bool(true)).unwrap();
                        vm.set_bytecode_object_field(compiler.clone(), "lexStringActive", BytecodeValue::Bool(false)).unwrap();
                        let cursor = vm.call("cursor", vec![BytecodeValue::String(text.clone())]).unwrap();
                        let buffer = vm.call("buffer", vec![]).unwrap();
                        let start = vm.instruction_steps;
                        vm.send_bytecode_message(compiler.clone(), "lexStringCursor:value:buffer:", vec![cursor.clone(), BytecodeValue::String(initial.into()), buffer.clone()]).unwrap();
                        if text == &large && !projection && initial.is_empty() { costs.push(vm.instruction_steps - start); }
                        let mut observation = vec![vm.send_bytecode_message(buffer, "join", vec![]).unwrap()];
                        observation.push(vm.send_bytecode_message(cursor.clone(), "position", vec![]).unwrap());
                        let mut remaining = String::new();
                        while vm.send_bytecode_message(cursor.clone(), "isEmpty", vec![]).unwrap() == BytecodeValue::Bool(false) {
                            let BytecodeValue::String(character) = vm.send_bytecode_message(cursor.clone(), "next", vec![]).unwrap() else { panic!("expected character") };
                            remaining.push_str(&character);
                        }
                        observation.push(BytecodeValue::String(remaining));
                        for field in ["lexImportProjection", "lexImportPath", "lexStringActive"] { observation.push(vm.bytecode_object_field(compiler.clone(), field).unwrap()); }
                        observations.push(observation);
                    }
                }
            }
            outputs.push(observations);
        }
        assert_eq!(outputs[0], outputs[1]); assert_eq!(costs.len(), 2);
        assert!(costs[1] * 4 < costs[0], "string lexer costs {costs:?}");
        eprintln!("string lexer snapshots={} baseline={} spans={}", outputs[0].len(), costs[0], costs[1]);
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_bytecode_strings_decode_escapes_like_the_reference_lexer() {
    use crate::lexer::{TokenKind, lex};

    let source = include_str!("../../../compiler/ooxc.oox");
    let program = Parser::new(source).unwrap().parse_program().unwrap();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
    let compiler = vm
        .construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())])
        .unwrap();
    vm.set_bytecode_object_field(
        compiler.clone(),
        "bytecodeUseConstants",
        BytecodeValue::Bool(false),
    )
    .unwrap();
    // A JSON parser would silently change several of these source escapes.
    for literal in [
        "",
        r#"雪\n\r\t\"\\end"#,
        r"a\q",
        r"a\\q",
        r"a\\\q",
        r"\b\f\/\u0041\uD800",
        r"\雪\🚀\q尾",
        r"\0\1\9\z",
    ] {
        let tokens = lex(&format!("\"{literal}\"")).unwrap();
        let TokenKind::String(expected) = &tokens[0].kind else {
            panic!("expected a string token");
        };
        let instruction = vm
            .send_bytecode_message(
                compiler.clone(),
                "bytecodePush:",
                vec![BytecodeValue::String(format!("string {literal}"))],
            )
            .unwrap();
        assert_eq!(
            instruction,
            BytecodeValue::String(format!(
                "push_string {}",
                serde_json::to_string(expected).unwrap()
            )),
            "literal {literal:?}"
        );
    }
}
