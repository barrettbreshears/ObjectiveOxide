use super::*;

#[test]
fn number_bit_and_source_bytecode_and_scalar_agree() {
    let values=[i64::MIN,i64::MIN+1,-1,0,1,0x5555555555555555,i64::MAX];
    let mut text=String::from("fn main() {");let mut expected=Vec::new();
    for left in values {for right in values {
        text.push_str(&format!("println(Number.toString(Number.bitAnd(Number.parse(\"{left}\"),Number.parse(\"{right}\"))));"));
        expected.push((left&right).to_string());
    }}text.push('}');
    let program=Parser::new(&text).unwrap().parse_program().unwrap();typecheck_program(&program).unwrap();
    let mut source=Runtime::new(&program);source.run_main().unwrap();assert_eq!(source.output,expected);
    let summary=compiler_bytecode_summary(&program);
    let module=format!("oox-bytecode 1\nmodule bit-and.oox\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
    assert_eq!(execute_bytecode_for_host(&module).unwrap(),expected);
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut scalar=crate::imports::load_import_program(&root.join("runtime/scalar-vm.oox")).unwrap();
    scalar.items.retain(|item|!matches!(item,Item::Function(f) if f.name=="main"));
    scalar.items.extend(Parser::new("fn main() {let vm=ScalarVm limit: 100000;println([vm execute: Config.get(\"test.module\")]);}").unwrap().parse_program().unwrap().items);
    typecheck_program(&scalar).unwrap();
    let settings=HashMap::from([("test.module".into(),module)]);
    let output=execute_bytecode_for_host_with_settings(&compiler_bytecode_summary(&scalar),settings.clone()).unwrap();
    assert_eq!(output,vec![expected.join("\n")+"\n"]);
    let mut source=Runtime::with_options(&scalar,RuntimeOptions{settings,..RuntimeOptions::default()});
    source.run_main().unwrap();assert_eq!(source.output,output);
    for bad in ["Number.bitAnd(1)","Number.bitAnd(true,1)","Number.bitAnd(1,\"a\")"] {
        assert!(compiler_typecheck_for_host(&format!("fn main() {{{bad};}}")).is_err(),"{bad}");
    }
    for code in ["push_number 1\ncall Number.bitAnd 1", "push_bool true\npush_number 1\ncall Number.bitAnd 2", "push_number 1\npush_string \"a\"\ncall Number.bitAnd 2"] {
        assert!(execute_bytecode_for_host(&format!("entry main\nfn main\n{code}\npop\nend")).is_err());
    }
}

#[test]
fn number_bit_and_native_signed_edges_and_refusals() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let program=Parser::new("fn intersect(left: Number,right: Number) -> Number {return Number.bitAnd(left,right);} fn main() {}").unwrap().parse_program().unwrap();
        let summary=compiler_bytecode_summary(&program);
        let module=format!("oox-bytecode 1\nmodule bit-and.oox\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let backend=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(backend.clone(),"lower:",vec![BytecodeValue::String(module)]).unwrap() else {panic!("expected C")};
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        let bad="oox-bytecode 1\nmodule bad\nentry main\nfn main\npush_number 1\ncall Number.bitAnd 1\npop\nend";
        let result=vm.send_bytecode_message(backend,"lower:",vec![BytecodeValue::String(bad.into())]).unwrap();
        assert!(format_bytecode_value(&result).contains("Number.bitAnd arity"));
        let fixture=r#"
#include <assert.h>
int main(int argc,char **argv){(void)argv;assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;V roots[2]={0};Frame q={0};enter(&q,roots);q.arity=2;
if(argc>1){roots[0]=val(2,1);roots[1]=val(1,1);(void)f0(roots,2);return 3;}
int64_t values[]={INT64_MIN,INT64_MIN+1,-1,0,1,INT64_C(0x5555555555555555),INT64_MAX};
for(unsigned i=0;i<7;++i)for(unsigned j=0;j<7;++j){roots[0]=val(1,values[i]);roots[1]=val(1,values[j]);V r=f0(roots,2);assert(r.kind==1);assert((uint64_t)r.number==((uint64_t)values[i]&(uint64_t)values[j]));}
uint64_t seed=UINT64_C(0x123456789abcdef);for(unsigned i=0;i<100000;++i){seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;uint64_t a=seed;seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;uint64_t b=seed;int64_t x,y;memcpy(&x,&a,8);memcpy(&y,&b,8);roots[0]=val(1,x);roots[1]=val(1,y);V r=f0(roots,2);assert(r.kind==1);assert((uint64_t)r.number==(a&b));}puts("bitAnd 100049 passed");return 0;}
"#;
        let directory=env::temp_dir().join(format!("oxide-bit-and-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        let path=directory.join("test.c");let binary=directory.join("test");
        fs::write(&path,format!("{}\n{fixture}",code.replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)"))).unwrap();
        for sanitized in [false,true] {
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"}else{"-O2"}]);
            if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let output=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
            let output=std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(),"bitAnd 100049 passed\n");
            let output=std::process::Command::new(&binary).arg("bad").env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(!output.status.success());assert!(String::from_utf8_lossy(&output.stderr).contains("Function parameter type mismatch"),"{}",String::from_utf8_lossy(&output.stderr));
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
