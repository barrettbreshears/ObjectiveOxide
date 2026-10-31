use super::*;

#[test]
fn compiler_flow_membership_native_preserves_results_and_reduces_copy_work() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let source = include_str!("../../../compiler/ooxc.oox");
        let start = source.find("    msg has name:").unwrap();
        let end = start + source[start..].find("\n    }").unwrap() + 6;
        let fast = source[start..end].replace("msg has name:", "fn fast(name:").replace(" entries entries: &String -> Bool", ", entries: &String) -> Bool");
        let text = format!("{fast}\nfn slow(name: &String, entries: &String) -> Bool {{ return String.contains(String.concat(\"\\n\", entries), String.concat(\"\\n\", String.concat(name, \"\\n\"))); }}\nfn main() {{}}");
        let program = Parser::new(&text).unwrap().parse_program().unwrap();
        let summary = compiler_bytecode_summary(&program);
        let bytecode = format!("oox-bytecode 1\nmodule membership.oox\n{}", summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        assert_eq!(bytecode.lines().filter(|l| l.starts_with("fn ")).collect::<Vec<_>>(), ["fn fast", "fn slow", "fn main"]);
        let backend = crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let object = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(code) = vm.send_bytecode_message(object, "lower:", vec![BytecodeValue::String(bytecode)]).unwrap() else { panic!("expected C") };
        assert!(code.starts_with("#define _POSIX_C_SOURCE"), "{code}");
        let code = code.replace("int main(int argc,char **argv)", "int generated_main(int argc,char **argv)");
        let fixture = r#"
#include <assert.h>
static V text(const unsigned char *s,size_t n){V v=val(3,0);v.bytes=(unsigned char *)s;v.length=n;v.no_cr=0;return v;}
int main(void){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V roots[2]={0};Frame q={0};enter(&q,roots);q.arity=2;
 const unsigned char *samples[]={(unsigned char *)"",(unsigned char *)"a",(unsigned char *)"a\n",(unsigned char *)"\na\n",(unsigned char *)"a\nb\n",(unsigned char *)"\0\n",(unsigned char *)"a\r\n",(unsigned char *)"雪\n"};
 size_t sizes[]={0,1,2,3,4,2,3,4};
 for(unsigned i=0;i<8;++i)for(unsigned j=0;j<8;++j){roots[0]=text(samples[i],sizes[i]);roots[1]=text(samples[j],sizes[j]);assert(f0(roots,2).number==f1(roots,2).number);}
 unsigned char *entries=malloc(65536);assert(entries);size_t length=0;
 for(unsigned i=0;i<4096;++i)length+=(size_t)sprintf((char *)entries+length,"local_%u\n",i);
 uint64_t costs[2];
 for(unsigned method=0;method<2;++method){uint64_t before=steps;
  for(unsigned i=0;i<128;++i){const char *name=i%3==0?"local_0":i%3==1?"local_4095":"missing";roots[0]=text((const unsigned char *)name,strlen(name));roots[1]=text(entries,length);V result=method?f1(roots,2):f0(roots,2);assert(result.number==(i%3!=2));}
  costs[method]=steps-before;
 }
 printf("%" PRIu64 " %" PRIu64 "\n",costs[0],costs[1]);free(entries);return 0;
}
"#;
        let directory = env::temp_dir().join(format!("oxide-flow-membership-{}-{}", std::process::id(), now_epoch_ms()));
        fs::create_dir(&directory).unwrap();
        for sanitized in [false, true] {
            let path = directory.join("test.c"); let binary = directory.join("test");
            fs::write(&path, format!("{code}\n{fixture}")).unwrap();
            let mut cc = std::process::Command::new("cc"); cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
            if sanitized { cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]); }
            let output = cc.arg(&path).arg("-o").arg(&binary).output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            let output = std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1").output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); assert!(output.stderr.is_empty());
            let costs = String::from_utf8(output.stdout).unwrap().split_whitespace().map(|s| s.parse::<u64>().unwrap()).collect::<Vec<_>>();
            assert_eq!(costs.len(), 2); assert!(costs[0] < costs[1], "{costs:?}");
            eprintln!("flow membership native sanitized={sanitized} indexed={} previous={}", costs[0], costs[1]);
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn compiler_flow_membership_matches_original_for_arbitrary_bytes_and_boundaries() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let mut program = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        program.items.extend(Parser::new("fn main() {}").unwrap().parse_program().unwrap().items);
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let flow = vm.construct_bytecode_object("CompilerLocalFlow", vec![]).unwrap();
        let mut values = vec![String::new()];
        for _ in 0..3 {
            let previous = values.clone();
            for prefix in previous {
                for suffix in ["a", "\n", "\r", "\0", "雪"] { values.push(format!("{prefix}{suffix}")); }
            }
            values.sort(); values.dedup();
        }
        let mut comparisons = 0;
        for entries in &values {
            for name in &values {
                vm.instruction_steps = 0; vm.execution_started_at = Instant::now();
                let expected = format!("\n{entries}").contains(&format!("\n{name}\n"));
                let actual = vm.send_bytecode_message(flow.clone(), "has:entries:", vec![BytecodeValue::String(name.clone()), BytecodeValue::String(entries.clone())]).unwrap();
                assert_eq!(actual, BytecodeValue::Bool(expected), "name={name:?} entries={entries:?}");
                comparisons += 1;
            }
        }
        let entries = (0..4096).map(|i| format!("local_{i}\n")).collect::<String>();
        for name in ["local_0", "local_4095", "local_409", "local_4096", "local", "", "local_0\nlocal_1", "\0"] {
            let expected = format!("\n{entries}").contains(&format!("\n{name}\n"));
            assert_eq!(vm.send_bytecode_message(flow.clone(), "has:entries:", vec![BytecodeValue::String(name.into()), BytecodeValue::String(entries.clone())]).unwrap(), BytecodeValue::Bool(expected));
            comparisons += 1;
        }
        eprintln!("flow membership differential comparisons={comparisons}");
    }).unwrap().join().unwrap();
}
