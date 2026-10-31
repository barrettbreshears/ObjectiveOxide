use super::*;

const FIXTURE: &str = r#"
fn consume(cursor: &SourceCursor, alphabet: &String) -> String {
    return [cursor takeAsciiWhile: alphabet];
}
fn retained() -> String {
    let cursor = SourceCursor.new(String.concat("heap", "-root"));
    return [cursor takeAsciiWhile: "heap-rot"];
}
fn main() {
    let heap = retained();
    let cursor = SourceCursor.new("ab12é雪\u0000\r\nZ");
    let alphabet = "abba12";
    let kept = consume(cursor, alphabet);
    println(kept);
    println(alphabet);
    println([cursor position]);
    println([cursor takeAsciiWhile: ""]);
    println([cursor peek]);
    println([cursor next]);
    println([cursor next]);
    println([cursor takeAsciiWhile: String.fromCodepoint(0)]);
    println([cursor takeAsciiWhile: "\r\n"]);
    println([cursor position]);
    println([cursor takeAsciiWhile: "Z"]);
    println([cursor isEmpty]);
    println([cursor takeAsciiWhile: "Z"]);
    let count = 16;
    while Number.isPositive(count) {
        let temporary = SourceCursor.new(String.concat(Number.toString(count), "-overwrite"));
        [temporary takeAsciiWhile: "0123456789-overwit"];
        count = Number.subtract(count, 1);
    }
    println(kept);
    println(heap);
}
"#;

fn fixture() -> String {
    FIXTURE.replace("\\u0000", "\0")
}

fn artifact(source: &str) -> String {
    let program = Parser::new(source).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let summary = compiler_bytecode_summary(&program);
    format!(
        "oox-bytecode 1\nmodule cursor-span.oox\n{}",
        summary.lines().skip(1).collect::<Vec<_>>().join("\n")
    )
}

fn expected() -> Vec<String> {
    [
        "ab12",
        "abba12",
        "4",
        "",
        "é",
        "é",
        "雪",
        "\0",
        "\r\n",
        "9",
        "Z",
        "true",
        "",
        "ab12",
        "heap-root",
    ]
    .map(str::to_owned)
    .to_vec()
}

#[test]
fn cursor_span_source_vm_and_scalar_preserve_aliases_and_unicode_boundaries() {
    let text = fixture();
    let program = Parser::new(&text).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let mut source = Runtime::new(&program);
    source.run_main().unwrap();
    assert_eq!(source.output, expected());
    let module = artifact(&text);
    assert_eq!(execute_bytecode_for_host(&module).unwrap(), expected());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut scalar =
        crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
    scalar
        .items
        .retain(|item| !matches!(item, Item::Function(f) if f.name == "main"));
    scalar.items.extend(Parser::new("fn main() { let vm = ScalarVm limit: 100000; println([vm execute: Config.get(\"test.module\")]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&scalar).unwrap();
    let settings = HashMap::from([("test.module".into(), module)]);
    let mut source = Runtime::with_options(
        &scalar,
        RuntimeOptions {
            settings: settings.clone(),
            ..RuntimeOptions::default()
        },
    );
    source.run_main().unwrap();
    let actual =
        execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&scalar), settings)
            .unwrap();
    assert_eq!(source.output, actual);
    assert_eq!(actual, vec![expected().join("\n") + "\n"]);
}

#[test]
fn cursor_span_exhaustive_ascii_model_and_invalid_arguments_do_not_move() {
    let input = (0..=127)
        .map(char::from)
        .chain(['é', '雪'])
        .collect::<Vec<_>>();
    let mut cases = 0;
    for start in 0..=input.len() {
        for alphabet in [
            String::new(),
            (0..=127).map(char::from).collect(),
            "abc012_\r\n\0".into(),
            "é".into(),
            "abc雪".into(),
        ] {
            let mut value = SourceCursorValue {
                characters: input.clone(),
                cursor: start,
            };
            let actual = source_cursor_take_ascii_while(&mut value, &alphabet);
            if !alphabet.is_ascii() {
                assert!(actual.unwrap_err().contains("alphabet must be ASCII"));
                assert_eq!(value.cursor, start);
            } else {
                let expected = input[start..]
                    .iter()
                    .take_while(|c| c.is_ascii() && alphabet.contains(**c))
                    .collect::<String>();
                assert_eq!(actual.unwrap(), expected);
                assert_eq!(value.cursor, start + expected.chars().count());
            }
            cases += 1;
        }
    }
    let mut vm = BytecodeVm::parse("entry main\nfn main\nend", HashMap::new()).unwrap();
    let cursor = BytecodeValue::SourceCursor(Rc::new(RefCell::new(SourceCursorValue {
        characters: vec!['a', 'b'],
        cursor: 1,
    })));
    for args in [
        vec![],
        vec![BytecodeValue::Number(1)],
        vec![BytecodeValue::String("aé".into())],
        vec![
            BytecodeValue::String("a".into()),
            BytecodeValue::String("b".into()),
        ],
    ] {
        assert!(
            vm.send_bytecode_message(cursor.clone(), "takeAsciiWhile:", args)
                .is_err()
        );
        assert_eq!(
            vm.send_bytecode_message(cursor.clone(), "position", vec![])
                .unwrap(),
            BytecodeValue::Number(1)
        );
    }
    for text in [
        "fn main() { let c = SourceCursor.new(\"a\"); [c takeAsciiWhile: true]; }",
        "fn main() { let c = TokenCursor.new(\"a\"); [c takeAsciiWhile: \"a\"]; }",
    ] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        assert!(typecheck_program(&program).is_err());
        assert!(Runtime::new(&program).run_main().is_err());
    }
    eprintln!("ASCII span model cases={cases}");
}

#[test]
fn cursor_span_generated_native_preserves_views_gc_rejections_and_work_metering() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let program = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let backend = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(c) = vm.send_bytecode_message(backend.clone(), "lower:", vec![BytecodeValue::String(artifact(&fixture().replace("let count = 16;", "let count = 2000;")))]).unwrap() else {panic!("expected C")};
        assert!(c.starts_with("#define _POSIX_C_SOURCE 200809L\n"), "{c}");
        let base = c.replace("int main(int argc,char **argv)", "int generated_main(int argc,char **argv)");
        let mut probes = vec![
            (c, None),
            (format!(r#"{base}
#include <assert.h>
int main(void){{
 clock_gettime(CLOCK_MONOTONIC,&started);
 unsigned char scratch[128],alphabet[94];
 for(unsigned i=0;i<94;++i)alphabet[i]=(unsigned char)(i+33);
 V a=val(3,0);a.bytes=alphabet;a.length=94;
 steps=0;const unsigned char *members=cursor_ascii_members(a,scratch);
 assert(steps==94&&members[33]&&members[126]&&!members[32]);
 alphabet[0]=32;steps=0;members=cursor_ascii_members(a,scratch);
 assert(steps==94&&members[32]&&!members[33]);
 steps=0;members=cursor_ascii_members(a,scratch);
 assert(steps==0&&members[32]&&!members[33]);
 V empty=val(3,0);empty.bytes=NULL;empty.length=0;
 members=cursor_ascii_members(empty,scratch);assert(!members[32]);
 unsigned char large[129];memset(large,97,sizeof large);
 a.bytes=large;a.length=129;steps=0;
 members=cursor_ascii_members(a,scratch);assert(steps==129&&members[97]);
 steps=0;members=cursor_ascii_members(a,scratch);assert(steps==129&&members[97]);
 return 0;
}}
"#), None),
            (format!("{base}\nint main(void){{clock_gettime(CLOCK_MONOTONIC,&started);uint32_t raw[]={{97,97,97,97,97,97}};V text=literal(raw,6),v=new_cursor(text,6),alphabet=text;alphabet.length=1;steps=0;instruction_limit=4;(void)cursor_take_ascii_while(v,alphabet);return 3;}}\n"), Some("instruction budget exceeded")),
            (format!("{base}\nint main(void){{clock_gettime(CLOCK_MONOTONIC,&started);uint32_t raw[]={{97,97,97,97,97,97}};V text=literal(raw,6),v=new_cursor(text,6);steps=0;instruction_limit=4;(void)cursor_take_ascii_while(v,text);return 3;}}\n"), Some("instruction budget exceeded")),
            (format!("{base}\nint main(void){{clock_gettime(CLOCK_MONOTONIC,&started);uint32_t raw[]={{97}},bad[]={{97,233}};V v=new_cursor(literal(raw,1),6);(void)cursor_take_ascii_while(v,literal(bad,2));return 3;}}\n"), Some("source cursor alphabet must be ASCII")),
            (format!("{base}\nint main(void){{clock_gettime(CLOCK_MONOTONIC,&started);uint32_t raw[]={{97}};V text=literal(raw,1),v=new_cursor(text,6);(void)cursor_take_ascii_while(v,val(1,0));return 3;}}\n"), Some("expected String")),
        ];
        for (kind, arguments, arity, error) in [
            ("SourceCursor", "", 0, "cursor arity mismatch"),
            ("SourceCursor", "push_number 1\n", 1, "expected String"),
            ("SourceCursor", "push_string \"abcé\"\n", 1, "source cursor alphabet must be ASCII"),
            ("TokenCursor", "push_string \"abc\"\n", 1, "unknown token cursor selector"),
        ] {
            let module = format!("oox-bytecode 1\nmodule invalid-span.oox\nentry main\nfn main\npush_string \"abc\"\ncall {kind}.new 1\n{arguments}send takeAsciiWhile: {arity}\nend\n");
            vm.instruction_steps = 0;
            vm.execution_started_at = Instant::now();
            let BytecodeValue::String(c) = vm.send_bytecode_message(backend.clone(), "lower:", vec![BytecodeValue::String(module)]).unwrap() else {panic!("expected C")};
            assert!(c.starts_with("#define _POSIX_C_SOURCE 200809L\n"), "{c}");
            probes.push((c, Some(error)));
        }
        eprintln!("native ASCII span probes={} variants=2", probes.len());
        let directory = env::temp_dir().join(format!("oxide-cursor-span-{}-{}", std::process::id(), now_epoch_ms()));
        fs::create_dir(&directory).unwrap();
        for (c, error) in probes {
            let expected_stdout = if c.contains("#include <assert.h>") { String::new() } else { expected().join("\n") + "\n" };
            let path = directory.join("probe.c");
            let binary = directory.join("probe");
            fs::write(&path, c).unwrap();
            for sanitized in [false, true] {
                let mut command = Command::new("cc");
                command.args(["-std=c11", if sanitized {"-O1"} else {"-O2"}]);
                if sanitized {command.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]);}
                let built = command.arg(&path).arg("-o").arg(&binary).output().unwrap();
                assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
                assert!(built.stderr.is_empty());
                let mut command = Command::new(&binary);
                command.env_clear();
                if sanitized {command.env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1");}
                let output = command.output().unwrap();
                if let Some(error) = error {
                    assert!(!output.status.success());
                    assert!(output.stdout.is_empty());
                    assert_eq!(String::from_utf8(output.stderr).unwrap(), format!("native-error: {error}\n"));
                } else {
                    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
                    assert!(output.stderr.is_empty());
                    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected_stdout);
                }
            }
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
