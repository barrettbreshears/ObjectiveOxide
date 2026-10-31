use super::*;

#[test]
fn native_json_encoded_numbers_preserve_u64_float_text_and_gc() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let mut cases = Vec::new();
        for text in ["0", "-0", "1", "-1", "9007199254740993", "9223372036854775807", "-9223372036854775808", "9223372036854775808", "18446744073709551615"] {
            cases.push((text.to_string(), true, text.parse::<i64>().ok().map(|n| n.to_string()).unwrap_or_else(|| text.into()), text.parse::<i64>().is_ok()));
        }
        for text in ["-0.0", "1.0", "0.125", "1e-6", "1e20", "1.7976931348623157e308", "5e-324", "2.2250738585072014e-308", "-1e300", "1e-999"] {
            cases.push((text.to_string(), false, text.to_string(), false));
        }
        let mut seed = 179u64;
        for _ in 0..256 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let value = f64::from_bits(seed);
            if !value.is_finite() { continue; }
            let text = serde_json::Number::from_f64(value).unwrap().to_string();
            assert!(text.contains('.') || text.contains('e') || text.contains('E'), "{text}");
            cases.push((text.clone(), false, text, false));
        }
        let fixture_data = cases.iter().map(|(text, integer, expected, getter)| format!("{{{},{},{},{}}}", serde_json::to_string(text).unwrap(), i32::from(*integer), serde_json::to_string(expected).unwrap(), i32::from(*getter))).collect::<Vec<_>>().join(",\n");
        let backend = crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let backend = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(code) = vm.send_bytecode_message(backend, "lower:", vec![BytecodeValue::String("oox-bytecode 1\nmodule numeric-storage.oox\nentry main\nfn main\nend\n".into())]).unwrap() else { panic!("expected C") };
        assert!(code.starts_with("#define _POSIX_C_SOURCE"), "{code}");
        let code = code.replace("int main(int argc,char **argv)", "int generated_main(int argc,char **argv)");
        let fixture = r#"
#include <assert.h>
static V text(const char *s){V v=val(3,0);v.bytes=(unsigned char *)s;v.length=strlen(s);v.no_cr=1;return v;}
static void same(V v,const char *s){assert(v.kind==3&&v.length==strlen(s)&&!memcmp(v.bytes,s,v.length));}
typedef struct {const char *input;int integer;const char *encoded;int getter;} Case;
static Case cases[]={CASE_DATA};
int main(int argc,char **argv){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V roots[8]={0};Frame q={0};enter(&q,roots);q.arity=8;
 if(argc>1){
  if(!strcmp(argv[1],"u64-get")||!strcmp(argv[1],"float-get")){
   roots[0]=new_json_scalar(json_number_value(text(!strcmp(argv[1],"u64-get")?"18446744073709551615":"1.0"),!strcmp(argv[1],"u64-get")));
   roots[2]=new_json(8);json_set(roots[2],text("n"),roots[0],8);json_get(roots[2],text("n"),1);return 99;
  }
  if(!strcmp(argv[1],"nul")){unsigned char bad[]={'1',0,'2'};V value=text("1");value.bytes=bad;value.length=3;json_number_value(value,1);return 99;}
  if(!strcmp(argv[1],"limit")){char value[66];memset(value,'1',65);value[65]=0;json_number_value(text(value),1);return 99;}
  if(!strcmp(argv[1],"kind")){json_number_value(text("1"),2);return 99;}
  if(argc!=4)return 98;json_number_value(text(argv[2]),atoi(argv[3]));return 99;
 }
 for(unsigned i=0;i<sizeof(cases)/sizeof(cases[0]);++i){
  Case c=cases[i];roots[7]=json_number_value(text(c.input),c.integer);assert(roots[7].kind==(c.getter?1:31));
  roots[0]=new_json_scalar(roots[7]);roots[1]=clone_json(roots[0],1);same(json_encode(roots[0]),c.encoded);same(json_encode(roots[1]),c.encoded);
  roots[2]=new_json(8);json_set(roots[2],text("n"),roots[0],8);assert(json_has(roots[2],text("n")).number==1);
  if(c.getter){same(number_text(number(json_get(roots[2],text("n"),1))),c.encoded);}
  char object[96];assert(snprintf(object,sizeof(object),"{\"n\":%s}",c.encoded)>0);same(json_encode(roots[2]),object);
  roots[3]=new_json(9);json_append(roots[3],roots[0],8);char array[96];assert(snprintf(array,sizeof(array),"[%s]",c.encoded)>0);same(json_encode(roots[3]),array);
 }
 roots[7]=literal((uint32_t[]){'1','8','4','4','6','7','4','4','0','7','3','7','0','9','5','5','1','6','1','5'},20);unsigned owner=roots[7].owner;assert(owner);
 roots[6]=json_number_value(roots[7],1);roots[0]=new_json_scalar(roots[6]);roots[1]=clone_json(roots[0],1);
 roots[2]=new_json(8);json_set(roots[2],text("n"),roots[0],8);roots[3]=new_json(9);json_append(roots[3],roots[0],8);roots[6]=roots[7]=val(0,0);
 for(unsigned i=0;i<5000;++i)roots[4]=new_json_scalar(val(0,0));collect();assert(blocks[owner].live&&blocks[owner].marked);
 same(json_encode(roots[0]),"18446744073709551615");same(json_encode(roots[1]),"18446744073709551615");same(json_encode(roots[3]),"[18446744073709551615]");
 json_entries[json(roots[0])->head].value=json_number_value(text("1.5"),0);same(json_encode(roots[0]),"1.5");same(json_encode(roots[1]),"18446744073709551615");same(json_encode(roots[2]),"{\"n\":18446744073709551615}");
 printf("numeric storage passed: %zu\n",sizeof(cases)/sizeof(cases[0]));return 0;
}
"#.replace("CASE_DATA", &fixture_data);
        let directory = env::temp_dir().join(format!("oxide-json-numbers-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        for sanitized in [false,true] {
            let path=directory.join("test.c");let binary=directory.join("test");fs::write(&path,format!("{code}\n{fixture}")).unwrap();
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized{"-O1"}else{"-O2"}]);
            if sanitized{cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let built=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
            let run=|args:&[&str]|std::process::Command::new(&binary).args(args).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            let output=run(&[]);assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(),format!("numeric storage passed: {}\n",cases.len()));
            for (args,error) in [
                (vec!["u64-get"],"JSON field kind mismatch"),(vec!["float-get"],"JSON field kind mismatch"),(vec!["nul"],"invalid JSON number"),(vec!["limit"],"JSON number representation limit exceeded"),(vec!["kind"],"invalid JSON number kind"),
                (vec!["bad","01","1"],"invalid JSON number"),(vec!["bad","-","1"],"invalid JSON number"),(vec!["bad","+1","1"],"invalid JSON number"),(vec!["bad","1.","0"],"invalid JSON number"),(vec!["bad","1e+","0"],"invalid JSON number"),(vec!["bad","1x","1"],"invalid JSON number"),(vec!["bad"," 1","1"],"invalid JSON number"),(vec!["bad","1 ","1"],"invalid JSON number"),(vec!["bad","0x10","1"],"invalid JSON number"),(vec!["bad","NaN","0"],"invalid JSON number"),(vec!["bad","1.0","1"],"JSON integer representation required"),(vec!["bad","1","0"],"JSON floating representation required"),
                (vec!["bad","18446744073709551616","1"],"JSON integer out of range"),(vec!["bad","-9223372036854775809","1"],"JSON integer out of range"),(vec!["bad","1e309","0"],"JSON floating number out of range"),(vec!["bad","-1e309","0"],"JSON floating number out of range"),
            ]{
                let output=run(&args);assert_eq!(output.status.code(),Some(1),"{args:?}");assert!(output.stdout.is_empty());assert_eq!(String::from_utf8(output.stderr).unwrap(),format!("native-error: {error}\n"),"{args:?}");
            }
            eprintln!("numeric storage sanitized={sanitized} cases={} refusals=21",cases.len());
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
