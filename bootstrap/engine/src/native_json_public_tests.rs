use super::*;

#[test]
fn native_json_public_parse_matches_source_and_bytecode_and_guards_process_shapes() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut native=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();let backend=native.construct_bytecode_object("NativeC",vec![]).unwrap();
        let mut lower=|artifact:String|{let BytecodeValue::String(c)=native.send_bytecode_message(backend.clone(),"lower:",vec![BytecodeValue::String(artifact)]).unwrap() else {panic!("expected C")};assert!(c.starts_with("#define _POSIX_C_SOURCE"),"{c}");c};
        let artifact=|program:&Program|format!("oox-bytecode 1\nmodule public-json.oox\n{}",compiler_bytecode_summary(program).lines().skip(1).collect::<Vec<_>>().join("\n"));
        let inputs=["null","true","false",r#""\u0000\ud83d\ude00""#,"0","-0","1.00","1e+2","9007199254740993","-9223372036854775808","18446744073709551615","18446744073709551616","-9223372036854775809","1e-999","[]",r#"{"b":null,"a":[1.00,true,{"x":"é"}],"\u0062":false}"#,r#"{"\u0000":1,"a\u0000b":2}"#];
        let mut source=String::from("fn encode(value: &Json) -> String { return [value encode]; }\nfn keep(value: Json) -> Json { return value; }\nfn main() {\n");let mut expected=String::new();
        for token in ["-0", "1.00E+02", "18446744073709551615", "1e-9999", "1e9999", "true", " 1", "1 ", "01", "1e+"] {
            source.push_str(&format!("println(Json.numberEncoding({}));\n",serde_json::to_string(token).unwrap()));
            expected.push_str(&json_number_encoding(token).unwrap());expected.push('\n');
        }
        for (i,input) in inputs.iter().enumerate(){let value:serde_json::Value=serde_json::from_str(input).unwrap();let encoded=value.to_string();source.push_str(&format!("let doc{i}=keep(Json.parse({})); println(encode(doc{i})); let holder{i}=Json.object(); [holder{i} setJson: \"v\" value: doc{i}]; println([holder{i} encode]); let array{i}=Json.array(); [array{i} appendJson: doc{i}]; println([array{i} encode]); println(doc{i});\n",serde_json::to_string(input).unwrap()));expected.push_str(&format!("{encoded}\n{{\"v\":{encoded}}}\n[{encoded}]\n{encoded}\n"));}
        source.push_str("let doc=Json.parse(\"{\\\"a\\\":{\\\"x\\\":1},\\\"b\\\":[null,true]}\"); let copy=[doc object: \"a\"]; let alias=doc; [copy setNumber: \"x\" value: 2]; [alias setBool: \"live\" value: true]; println([alias encode]); println([copy encode]); println([alias array: \"b\"]); }\n");expected.push_str("{\"a\":{\"x\":1},\"b\":[null,true],\"live\":true}\n{\"x\":2}\n[null,true]\n");
        let program=Parser::new(&source).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();let mut ast=Runtime::with_options(&program,RuntimeOptions::default());ast.run_main().unwrap();assert_eq!(ast.output.join("\n")+"\n",expected);let bytes=artifact(&program);assert_eq!(execute_bytecode_for_host(&bytes).unwrap().join("\n")+"\n",expected);let public_c=lower(bytes);
        let directory=env::temp_dir().join(format!("oxide-json-public-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        let schema_bytes="oox-bytecode 1\nmodule schema.oox\ncapability process\ncapability filesystem\nentry main\nfn main\npush_string \"x\"\npush_string \"x\"\npush_string \"x\"\npush_number 1000\npush_number 4096\npush_string \"x\"\npush_string \"x\"\ncall Process.runTextWithSourceDirectory 7\npop\nend\n";
        let schema_c=lower(schema_bytes.into()).replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)");
        let schema_fixture=r#"
#include <assert.h>
static void no_effects(void){assert(process_source_fd==-1);for(unsigned i=0;i<sizeof(process_arguments)/sizeof(process_arguments[0]);++i)assert(process_arguments[i]==NULL);assert(process_gate[0]==-1&&process_gate[1]==-1);}
int main(int argc,char **argv){assert(argc==3);assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;assert(atexit(no_effects)==0);V roots[1]={0};Frame q={0};enter(&q,roots);q.arity=1;roots[0]=json_parse_document(argument(argv[2]));
 if(!strcmp(argv[1],"source"))process_run_text_source_directory(argument("missing"),roots[0],argument("missing"),val(1,1000),val(1,4096),argument("missing"),argument("forwarded"));
 else process_run_text(argument("missing"),roots[0],argument("missing"),val(1,1000),val(1,4096));return 99;}
"#;
        for sanitized in [false,true] {
            let compile=|name:&str,code:&str|{let path=directory.join(format!("{name}.c"));let binary=directory.join(name);fs::write(&path,code).unwrap();let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized{"-O1"}else{"-O2"}]);if sanitized{cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}let result=cc.arg(path).arg("-o").arg(&binary).output().unwrap();assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));binary};
            let run=|binary:&Path,args:&[&str]|std::process::Command::new(binary).args(args).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            let binary=compile("public",&public_c);let output=run(&binary,&[]);assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(),expected);
            let binary=compile("schema",&format!("{schema_c}\n{schema_fixture}"));
            for mode in ["plain","source"] {for input in ["null","false","1","1.0",r#""text""#,"{}","[\"ok\",null]","[\"ok\",1]","[\"ok\",1.5]","[\"ok\",{}]","[\"ok\",[\"nested\"]]","[\"ok\",\"\\u0000\"]"] {let output=run(&binary,&[mode,input]);assert_eq!(output.status.code(),Some(1),"{mode} {input}: {}",String::from_utf8_lossy(&output.stderr));assert!(output.stdout.is_empty());let expected=if !input.starts_with('['){"process arguments require JSON array"}else if input.contains("u0000"){"invalid process argument or argument budget"}else{"expected String"};assert_eq!(String::from_utf8(output.stderr).unwrap(),format!("native-error: {expected}\n"));}}
            eprintln!("public JSON sanitized={sanitized} root_documents={} output_lines={} process_shape_refusals=24",inputs.len(),expected.lines().count());
        }
        // Source-owned parsing uses the same numeric conversion contract.
        let scalar=crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();let mut scalar=BytecodeVm::parse(&compiler_bytecode_summary(&scalar),HashMap::new()).unwrap();scalar.max_call_depth=256;let runner=scalar.construct_bytecode_object("ScalarVm",vec![BytecodeValue::Number(10000)]).unwrap();
        let program=Parser::new("fn main() { let doc=Json.parse(\"1.00\"); println([doc encode]); println(Json.numberEncoding(\"-0\")); println(Json.numberEncoding(\"1e9999\")); }").unwrap().parse_program().unwrap();let result=scalar.send_bytecode_message(runner,"execute:",vec![BytecodeValue::String(artifact(&program))]).unwrap();assert_eq!(result,BytecodeValue::String("1.0\n-0.0\n\n".into()));
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
