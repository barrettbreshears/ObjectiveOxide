use super::*;

#[test]
fn native_short_members_match_reference_and_lifetimes() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let emitter = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(code) = vm.send_bytecode_message(emitter, "lower:", vec![BytecodeValue::String("oox-bytecode 1\nmodule membership\nentry main\nfn main\nreturn_unit\nend".into())]).unwrap() else { panic!("expected C") };
        assert!(code.contains("short membership cache bound"));
        let code = code.replace("int main(int argc,char **argv)", "int generated_main(int argc,char **argv)");
        let reference = include_str!("native_short_members_reference.c");
        let fixture = r#"
#include <assert.h>
static V text(const void *p,size_t n){V v=val(3,0);v.bytes=(unsigned char *)p;v.length=n;return v;}
static int oracle(V a,V b){if(!b.length)return 1;if(b.length>a.length)return 0;for(size_t i=0;i<=a.length-b.length;++i)if(!memcmp(a.bytes+i,b.bytes,b.length))return 1;return 0;}
int main(void){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 unsigned char data[256],needle[8];uint64_t seed=UINT64_C(0xacfdeb12985437);unsigned checks=0;
 for(unsigned trial=0;trial<2000;++trial){size_t n=trial%140;
  for(size_t i=0;i<n;++i){seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;data[i]=(unsigned char)seed;}
  V haystack=text(data,n);
  for(unsigned query=0;query<128;++query){needle[0]=(unsigned char)query;V b=text(needle,1);int wanted=oracle(haystack,b);
   memset(contains_cache,0,sizeof(contains_cache));assert(reference_contains_search(haystack,b).number==wanted);
   assert(contains_search(haystack,b).number==wanted);assert(contains_search(haystack,b).number==wanted);++checks;
  }
  for(unsigned query=0;query<5;++query){size_t m=query;for(size_t j=0;j<m;++j)needle[j]=data[j];V b=text(needle,m);assert(contains_search(haystack,b).number==oracle(haystack,b));++checks;}
 }
 /* Copied keys must survive frees, collection and address reuse. */
 for(unsigned trial=0;trial<1000;++trial){unsigned char *p=malloc(128);assert(p);memset(p,(int)(trial%128),128);V a=text(p,128);needle[0]=(unsigned char)(trial%128);assert(contains_search(a,text(needle,1)).number);free(p);collect();}
 const char *alphabet="(){}[]:;,.&=<>";V a=text(alphabet,strlen(alphabet));uint64_t begin=steps;
 for(unsigned i=0;i<10000;++i){needle[0]=(unsigned char)('a'+i%26);assert(!contains_search(a,text(needle,1)).number);}uint64_t cached=steps-begin;
 begin=steps;for(unsigned i=0;i<10000;++i){needle[0]=(unsigned char)('a'+i%26);memset(contains_cache,0,sizeof(contains_cache));assert(!reference_contains_search(a,text(needle,1)).number);}uint64_t scanned=steps-begin;
 assert(cached<scanned/4);printf("short-members comparisons=%u cached=%" PRIu64 " reference=%" PRIu64 "\n",checks,cached,scanned);return 0;
}
"#;
        let dir = env::temp_dir().join(format!("oxide-short-members-{}-{}", std::process::id(), now_epoch_ms()));
        fs::create_dir(&dir).unwrap(); fs::write(dir.join("test.c"), format!("{code}\n{reference}\n{fixture}")).unwrap();
        for sanitized in [false, true] {
            let mut cc = std::process::Command::new("cc"); cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
            if sanitized { cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]); }
            let result = cc.arg(dir.join("test.c")).arg("-o").arg(dir.join("test")).output().unwrap();
            assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
            let result = std::process::Command::new(dir.join("test")).env_clear().env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1").output().unwrap();
            assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr)); assert!(result.stderr.is_empty());
            eprintln!("sanitized={sanitized} {}", String::from_utf8_lossy(&result.stdout));
        }
        fs::remove_dir_all(dir).unwrap();
    }).unwrap().join().unwrap();
}
