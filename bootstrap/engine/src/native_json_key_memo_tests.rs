use super::*;

#[test]
fn native_json_key_memo_preserves_hashes_lifetimes_and_metering() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let object=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let module="oox-bytecode 1\nmodule hash\nentry main\nfn main\nreturn_unit\nend";
        let BytecodeValue::String(code)=vm.send_bytecode_message(object,"lower:",vec![BytecodeValue::String(module.into())]).unwrap() else {panic!("C expected")};
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        let fixture=r#"
#include <assert.h>
static V key_value(unsigned char *p,size_t n){V v=val(3,0);v.bytes=p;v.length=n;return v;}
static unsigned reference_bucket(V key,int meter){uint32_t h=2166136261u;for(size_t i=0;i<key.length;++i){if(meter)tick();h=(h^key.bytes[i])*16777619u;}return h&63u;}
int main(void){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 assert(sizeof(json_key_memo)<=70u*1024u);
 uint64_t seed=UINT64_C(0xfedcba987654321);unsigned char data[4096];unsigned checks=0;
 for(unsigned i=0;i<32768;++i){size_t length=i%257;if(i%17==0)length=257;if(i%97==0)length=4096;
  for(size_t j=0;j<length;++j){seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;data[j]=(unsigned char)seed;}
  V key=key_value(data,length);unsigned expected=reference_bucket(key,0);
  assert(json_key_bucket(key)==expected);assert(json_key_bucket(key)==expected);checks+=2;
  if(length>4){data[1]^=0x81;expected=reference_bucket(key,0);assert(json_key_bucket(key)==expected);checks++;}
 }
 for(unsigned i=0;i<1024;++i){unsigned char *p=malloc(127);assert(p);memset(p,(unsigned char)i,127);V key=key_value(p,127);assert(json_key_bucket(key)==reference_bucket(key,0));free(p);checks++;}
 uint64_t before=steps;assert(json_key_bucket(key_value(NULL,0))==(2166136261u&63u));assert(steps==before);
 memset(data,'x',257);V long_key=key_value(data,257);before=steps;json_key_bucket(long_key);json_key_bucket(long_key);assert(steps-before==514);
 V hot=key_value(data,128);assert(json_key_bucket(hot)==reference_bucket(hot,0));before=steps;
 for(unsigned i=0;i<1000;++i)assert(json_key_bucket(hot)==reference_bucket(hot,0));uint64_t cached=steps-before;assert(cached==1000);
 before=steps;for(unsigned i=0;i<1000;++i)reference_bucket(hot,1);uint64_t previous=steps-before;assert(previous==128000);
 printf("json-key checks=%u cached=%" PRIu64 " previous=%" PRIu64 "\n",checks,cached,previous);return 0;
}
"#;
        let directory=env::temp_dir().join(format!("oxide-json-key-memo-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        let path=directory.join("test.c");let binary=directory.join("test");
        fs::write(&path,format!("{}\n{fixture}",code.replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)"))).unwrap();
        for sanitized in [false,true] {
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"}else{"-O2"}]);
            if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let output=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
            let output=std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());
            let stdout=String::from_utf8(output.stdout).unwrap();assert!(stdout.contains("cached=1000 previous=128000"),"{stdout}");eprintln!("sanitized={sanitized} {stdout}");
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
