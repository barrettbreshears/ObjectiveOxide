use super::*;

#[test]
fn native_json_scalar_storage_dispatch_snapshots_gc_and_capacity() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let bridge = r#"
fn encode(value: &Json) -> String { return [value encode]; }
fn has(value: &Json, key: &String) -> Bool { return [value has: key]; }
fn set(target: &Json, value: &Json) { [target setJson: "item" value: value]; }
fn append(target: &Json, value: &Json) { [target appendJson: value]; }
fn print(value: &Json) { println(value); }
fn keep(value: Json) -> Json { return value; }
fn main() {}
"#;
        let program = Parser::new(bridge).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let summary = compiler_bytecode_summary(&program);
        let artifact = format!("oox-bytecode 1\nmodule scalar-storage.oox\n{}", summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        assert_eq!(artifact.lines().filter(|l| l.starts_with("fn ")).collect::<Vec<_>>(), ["fn encode", "fn has", "fn set", "fn append", "fn print", "fn keep", "fn main"]);
        let backend = crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let backend = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(code) = vm.send_bytecode_message(backend, "lower:", vec![BytecodeValue::String(artifact)]).unwrap() else { panic!("expected C") };
        assert!(code.starts_with("#define _POSIX_C_SOURCE"), "{code}");
        let code = code.replace("int main(int argc,char **argv)", "int generated_main(int argc,char **argv)");
        let fixture = r#"
#include <assert.h>
static V text(const char *s){V v=val(3,0);v.bytes=(unsigned char *)s;v.length=strlen(s);v.no_cr=1;return v;}
static void same(V value,const char *s){assert(value.kind==3);assert(value.length==strlen(s));assert(!memcmp(value.bytes,s,value.length));}
int main(int argc,char **argv){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V roots[8]={0};Frame q={0};enter(&q,roots);q.arity=8;
 if(argc>1&&(!strcmp(argv[1],"capacity")||!strcmp(argv[1],"full-set"))){
  V keep[1024]={0};Frame full={0};enter(&full,keep);full.arity=1024;keep[0]=new_json(8);
  for(unsigned i=1;i<1024;++i)keep[i]=new_json_scalar(val(1,i));
  V args[2]={keep[0],keep[1]};f2(args,2);assert(number(json_get(keep[0],text("item"),1))==1);
  if(!strcmp(argv[1],"full-set")){puts("full heap setter passed");return 0;}
  new_json_scalar(val(0,0));return 99;
 }
 roots[0]=new_json_scalar(val(0,0));
 if(argc>1){
  if(!strcmp(argv[1],"has")){V args[2]={roots[0],text("item")};f1(args,2);}
  else if(!strcmp(argv[1],"set"))json_set(roots[0],text("item"),text("x"),3);
  else if(!strcmp(argv[1],"append"))json_append(roots[0],text("x"),3);
  else if(!strcmp(argv[1],"invalid"))new_json_scalar(val(4,0));
  else if(!strcmp(argv[1],"field")){roots[2]=new_json(8);V args[2]={roots[2],roots[0]};f2(args,2);json_get(roots[2],text("item"),3);}
  else if(!strcmp(argv[1],"depth")){
   roots[6]=new_json(8);json_set(roots[6],text("item"),roots[0],8);
   for(unsigned i=0;i<128;++i){roots[5]=new_json(8);json_set(roots[5],text("next"),roots[6],8);roots[6]=roots[5];}
  }
  return 99;
 }
 const char *expected[]={"null","-9223372036854775808","false","\"é\\u0000雪\""};
 for(unsigned i=0;i<4;++i){
  roots[7]=i==0?val(0,0):i==1?val(1,INT64_MIN):i==2?val(2,0):literal((uint32_t[]){233,0,38634},3);
  roots[0]=new_json_scalar(roots[7]);roots[1]=clone_json(roots[0],1);assert(roots[0].number!=roots[1].number);
  V args[2]={roots[0],val(0,0)};same(f0(args,1),expected[i]);f4(args,1);
  V returned=f5(args,1);assert(returned.kind==30&&returned.number==roots[0].number);
  roots[2]=new_json(8);args[0]=roots[2];args[1]=roots[0];f2(args,2);
  assert(json_has(roots[2],text("item")).number==1);
  V stored=json_entries[json_find(json(roots[2]),text("item"))].value;assert(stored.kind==roots[7].kind);
  if(i!=0){V read=json_get(roots[2],text("item"),roots[7].kind);if(i==3){assert(read.length==6&&!memcmp(read.bytes,"é\0雪",6));}else assert(read.number==roots[7].number);}
  roots[3]=new_json(9);args[0]=roots[3];args[1]=roots[0];f3(args,2);
  char array[96];assert(snprintf(array,sizeof(array),"[%s]",expected[i])>0);same(json_encode(roots[3]),array);
 }
 roots[7]=literal((uint32_t[]){9731,0,233},3);roots[6]=new_json_scalar(roots[7]);roots[7]=val(0,0);
 for(unsigned i=0;i<5000;++i){roots[4]=new_json_scalar(text("temporary"));}
 collect();V args[2]={roots[6],val(0,0)};same(f0(args,1),"\"☃\\u0000é\"");
 args[0]=roots[1];same(f0(args,1),expected[3]);
 json_entries[json(roots[0])->head].value=text("changed");args[0]=roots[0];same(f0(args,1),"\"changed\"");
 args[0]=roots[1];same(f0(args,1),expected[3]);
 V retained=json_get(roots[2],text("item"),3);assert(retained.length==6&&!memcmp(retained.bytes,"é\0雪",6));
 same(json_encode(roots[3]),"[\"é\\u0000雪\"]");
 roots[0]=new_json_scalar(val(0,0));roots[6]=new_json(8);json_set(roots[6],text("item"),roots[0],8);
 for(unsigned i=0;i<127;++i){roots[5]=new_json(8);json_set(roots[5],text("next"),roots[6],8);roots[6]=roots[5];}
 roots[7]=json_encode(roots[6]);assert(roots[7].length==1156);
 puts("native JSON scalar storage passed");return 0;
}
"#;
        let directory = env::temp_dir().join(format!("oxide-json-scalars-{}-{}", std::process::id(), now_epoch_ms())); fs::create_dir(&directory).unwrap();
        for sanitized in [false, true] {
            let path = directory.join("test.c"); let binary = directory.join("test"); fs::write(&path, format!("{code}\n{fixture}")).unwrap();
            let mut cc = std::process::Command::new("cc"); cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
            if sanitized { cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]); }
            let built = cc.arg(&path).arg("-o").arg(&binary).output().unwrap(); assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
            let run = |args: &[&str]| std::process::Command::new(&binary).args(args).env_clear().env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1").output().unwrap();
            let output = run(&[]); assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); assert!(output.stderr.is_empty());
            assert_eq!(String::from_utf8(output.stdout).unwrap(), "null\n-9223372036854775808\nfalse\n\"é\\u0000雪\"\nnative JSON scalar storage passed\n");
            let output = run(&["full-set"]);assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(output.stdout,b"full heap setter passed\n");
            for (mode, error) in [("has","JSON key presence requires object"),("set","JSON setter requires object"),("append","JSON append requires array"),("invalid","invalid JSON scalar value"),("field","JSON field kind mismatch"),("depth","JSON depth budget exceeded"),("capacity","JSON container budget exceeded")] {
                let output = run(&[mode]); assert_eq!(output.status.code(),Some(1),"{mode}"); assert!(output.stdout.is_empty(),"{mode}");
                assert_eq!(String::from_utf8(output.stderr).unwrap(),format!("native-error: {error}\n"),"{mode}");
            }
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
