use super::*;

const SOURCE: &str = r#"
fn change(alias: &SourceCursor, input: &String) { [alias resetTo: input]; }
fn main() {
    let cursor = SourceCursor.new(String.concat("old", "-owned"));
    let retained = [cursor takeAsciiWhile: "old-wne"];
    change(cursor, String.concat("é雪", String.concat(String.fromCodepoint(0), "tail")));
    println([cursor position]);
    println([cursor next]);
    println([cursor position]);
    println([cursor next]);
    println([cursor next]);
    [cursor resetTo: ""];
    println([cursor position]);
    println([cursor isEmpty]);
    println([cursor next]);
    change(cursor, String.concat("new", "-source"));
    let remaining = 2000;
    while Number.isPositive(remaining) {
        let discarded = SourceCursor.new(Number.toString(remaining));
        [discarded next];
        remaining = Number.subtract(remaining, 1);
    }
    println([cursor takeAsciiWhile: "new-sourc"]);
    println(retained);
}
"#;

fn expected() -> Vec<String> {
    [
        "0",
        "é",
        "1",
        "雪",
        "\0",
        "0",
        "true",
        "\0",
        "new-source",
        "old-owned",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn artifact(source: &str) -> String {
    let program = Parser::new(source).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let summary = compiler_bytecode_summary(&program);
    format!(
        "oox-bytecode 1\nmodule cursor-reset.oox\n{}",
        summary.lines().skip(1).collect::<Vec<_>>().join("\n")
    )
}

#[test]
fn cursor_reset_host_vm_scalar_aliases_and_refusals() {
    let program = Parser::new(SOURCE).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let mut runtime = Runtime::new(&program);
    runtime.run_main().unwrap();
    assert_eq!(runtime.output, expected());
    let code = artifact(SOURCE);
    assert_eq!(execute_bytecode_for_host(&code).unwrap(), expected());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut scalar =
        crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
    scalar
        .items
        .retain(|item| !matches!(item,Item::Function(f) if f.name=="main"));
    scalar.items.extend(Parser::new("fn main() { let vm = ScalarVm limit: 100000; [vm cursorLimits: 3000 characters: 32]; println([vm execute: Config.get(\"module\")]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&scalar).unwrap();
    let settings = HashMap::from([("module".into(), artifact(&SOURCE.replace("2000", "16")))]);
    let output =
        execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&scalar), settings)
            .unwrap();
    assert_eq!(output, vec![expected().join("\n") + "\n"]);
    let mut runtime = Runtime::with_options(
        &scalar,
        RuntimeOptions {
            settings: HashMap::from([("module".into(), artifact(&SOURCE.replace("2000", "16")))]),
            ..RuntimeOptions::default()
        },
    );
    runtime.run_main().unwrap();
    assert_eq!(runtime.output, output);
    let mut vm = BytecodeVm::parse("entry main\nfn main\nend", HashMap::new()).unwrap();
    let value = Rc::new(RefCell::new(SourceCursorValue {
        characters: vec!['a', 'b'],
        cursor: 1,
    }));
    let receiver = BytecodeValue::SourceCursor(value.clone());
    for args in [
        vec![],
        vec![BytecodeValue::Number(3)],
        vec![
            BytecodeValue::String("x".into()),
            BytecodeValue::String("y".into()),
        ],
    ] {
        assert!(vm
            .send_bytecode_message(receiver.clone(), "resetTo:", args)
            .is_err());
        assert_eq!(value.borrow().cursor, 1);
        assert_eq!(value.borrow().characters, vec!['a', 'b']);
    }
    for input in ["", "abc", "é雪😀", "\0\r\n", "a\0é"] {
        assert_eq!(
            vm.send_bytecode_message(
                receiver.clone(),
                "resetTo:",
                vec![BytecodeValue::String(input.into())]
            )
            .unwrap(),
            BytecodeValue::Unit
        );
        assert_eq!(value.borrow().cursor, 0);
        assert_eq!(value.borrow().characters, input.chars().collect::<Vec<_>>());
    }
}

#[test]
fn cursor_reset_scalar_limits_and_type_metadata() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut scalar =
        crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
    scalar
        .items
        .retain(|item| !matches!(item,Item::Function(f) if f.name=="main"));
    scalar.items.extend(Parser::new("fn main() { let vm = ScalarVm limit: 1000; [vm cursorLimits: 1 characters: 32]; println([vm execute: Config.get(\"module\")]); }").unwrap().parse_program().unwrap().items);
    typecheck_program(&scalar).unwrap();
    let prefix = "oox-bytecode 1\nmodule reset\nentry main\nfn main\npush_string \"\"\ncall SourceCursor.new 1\nstore_local c\n";
    let mut good = prefix.to_owned();
    for _ in 0..16 {
        good.push_str("push_string \"é雪\"\nsend_local c resetTo: 1\npop\n");
    }
    good.push_str("send_local c next 0\ncall println 1\npop\nsend_local c position 0\ncall println 1\npop\nend\n");
    let cases = vec![
        (good, "é\n1\n".to_owned()),
        (
            format!(
                "{prefix}push_string \"{}\"\nsend_local c resetTo: 1\nend\n",
                "x".repeat(33)
            ),
            "scalar cursor character budget exceeded".into(),
        ),
        (
            format!("{prefix}push_number 3\nsend_local c resetTo: 1\nend\n"),
            "scalar source cursor reset expected String".into(),
        ),
        (
            format!("{prefix}send_local c resetTo: 0\nend\n"),
            "scalar cursor message arity mismatch".into(),
        ),
        (
            format!("{prefix}push_string \"x\"\npush_string \"y\"\nsend_local c resetTo: 2\nend\n"),
            "scalar cursor message arity mismatch".into(),
        ),
    ];
    let artifact = compiler_bytecode_summary(&scalar);
    for (module, expected) in cases {
        let settings = HashMap::from([("module".into(), module)]);
        let mut runtime = Runtime::with_options(
            &scalar,
            RuntimeOptions {
                settings: settings.clone(),
                ..RuntimeOptions::default()
            },
        );
        runtime.run_main().unwrap();
        let output = execute_bytecode_for_host_with_settings(&artifact, settings).unwrap();
        assert_eq!(runtime.output, output);
        assert!(output[0].contains(&expected), "{output:?}");
    }
    for source in [
        "fn main() { let c = SourceCursor.new(\"a\"); [c resetTo: 3]; }",
        "fn main() { let c = TokenCursor.new(\"a\"); [c resetTo: \"b\"]; }",
    ] {
        let program = Parser::new(source).unwrap().parse_program().unwrap();
        assert!(typecheck_program(&program).is_err());
        assert!(Runtime::new(&program).run_main().is_err());
    }
}

#[test]
fn cursor_reset_generated_native_preserves_owned_views_and_refusals() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let program = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let backend = vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let mut cases = vec![(artifact(SOURCE),None)];
        for (kind,args,n,error) in [("SourceCursor","",0,"cursor arity mismatch"),("SourceCursor","push_number 3\n",1,"expected String"),("SourceCursor","push_string \"x\"\npush_string \"y\"\n",2,"cursor arity mismatch"),("TokenCursor","push_string \"x\"\n",1,"unknown token cursor selector")] {
            cases.push((format!("oox-bytecode 1\nmodule reset\nentry main\nfn main\npush_string \"a\"\ncall {kind}.new 1\n{args}send resetTo: {n}\nend\n"),Some(error)));
        }
        let dir = env::temp_dir().join(format!("oox-reset-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();
        for (code,error) in cases {
            let BytecodeValue::String(c) = vm.send_bytecode_message(backend.clone(),"lower:",vec![BytecodeValue::String(code)]).unwrap() else {panic!()};
            assert!(c.starts_with("#define _POSIX_C_SOURCE"),"{c}");
            let path=dir.join("main.c");let binary=dir.join("main");fs::write(&path,c).unwrap();
            for sanitized in [false,true] {
                let mut cc=Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);
                if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all"]);}
                let built=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
                let output=Command::new(&binary).output().unwrap();
                if let Some(error)=error {assert!(!output.status.success());assert_eq!(String::from_utf8(output.stderr).unwrap(),format!("native-error: {error}\n"));}
                else {assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(),expected().join("\n")+"\n");}
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn cursor_reset_generated_native_reclaims_obsolete_sources_within_existing_arena() {
    thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let program =
                crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
            let mut vm =
                BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
            let backend = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
            let BytecodeValue::String(c) = vm
                .send_bytecode_message(
                    backend,
                    "lower:",
                    vec![BytecodeValue::String(artifact("fn main() {}"))],
                )
                .unwrap()
            else {
                panic!()
            };
            let marker = "V source=string(a[1]);*c=(Cursor)";
            assert_eq!(c.matches(marker).count(), 1);
            let selector = c[..c.find(marker).unwrap()]
                .rsplit("if(s==")
                .next()
                .unwrap()
                .split(')')
                .next()
                .unwrap();
            selector.parse::<u32>().unwrap();
            assert_eq!(c.matches("int main(int argc,char **argv)").count(), 1);
            let base = c.replace(
                "int main(int argc,char **argv)",
                "int generated_main(int argc,char **argv)",
            );
            let probe = format!(
                r#"{base}
#include <assert.h>
int main(void){{
 clock_gettime(CLOCK_MONOTONIC,&started);
 V values[2]={{val(0,0),val(0,0)}};Frame frame={{0}};
 enter(&frame,values);frame.arity=2;
 unsigned char *first=reserve(8);memcpy(first,"retained",8);
 values[1]=span(first,8);values[0]=new_cursor(values[1],6);
 int64_t identity=values[0].number;
 for(unsigned i=0;i<40;++i){{
  unsigned char *p=reserve(2097152);memset(p,'x',2097152);
  V args[2]={{values[0],span(p,2097152)}};
  assert(cursor_dispatch({selector},args,2).kind==0);
  assert(cursor_position(values[0])==0&&values[0].number==identity);
  assert(cursor(values[0])->source.length==2097152);
 }}
 collect();assert(cursor_identity==1);
 assert(!memcmp(values[1].bytes,"retained",8));
 assert(cursor_next(values[0],1).bytes[0]=='x');
 puts("reset-arena-ok");return 0;
}}
"#
            );
            let dir = env::temp_dir().join(format!(
                "oox-reset-arena-{}-{}",
                std::process::id(),
                now_epoch_ms()
            ));
            fs::create_dir(&dir).unwrap();
            let path = dir.join("main.c");
            let binary = dir.join("main");
            fs::write(&path, probe).unwrap();
            for sanitized in [false, true] {
                let mut cc = Command::new("cc");
                cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
                if sanitized {
                    cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all"]);
                }
                let built = cc.arg(&path).arg("-o").arg(&binary).output().unwrap();
                assert!(
                    built.status.success(),
                    "{}",
                    String::from_utf8_lossy(&built.stderr)
                );
                let output = Command::new(&binary).output().unwrap();
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                assert!(output.stderr.is_empty());
                assert_eq!(output.stdout, b"reset-arena-ok\n");
            }
            fs::remove_dir_all(dir).unwrap();
        })
        .unwrap()
        .join()
        .unwrap();
}
