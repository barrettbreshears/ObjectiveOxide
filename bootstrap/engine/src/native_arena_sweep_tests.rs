use super::*;

#[test]
fn native_arena_sweep_matches_fragmentation_reuse_and_exhaustion() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let program = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let backend = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(current) = vm.send_bytecode_message(backend, "lower:", vec![BytecodeValue::String("oox-bytecode 1\nmodule arena\nentry main\nfn main\nreturn_unit\nend".into())]).unwrap() else { panic!("C required") };
        let changes: Vec<(String, String)> = serde_json::from_str(include_str!("native_arena_sweep_reference.json")).unwrap();
        let mut reference = current.clone();
        for (old, new) in changes { assert_eq!(reference.matches(&new).count(), 1); reference = reference.replacen(&new, &old, 1); }
        let directory = env::temp_dir().join(format!("oxide-arena-sweep-{}-{}", std::process::id(), now_epoch_ms()));
        fs::create_dir(&directory).unwrap();
        for sanitized in [false, true] {
            let mut results = Vec::new();
            for code in [&reference, &current] {
                let code = code.replace("int main(int argc,char **argv)", "int generated_main(int argc,char **argv)");
                let path = directory.join("test.c"); let binary = directory.join("test");
                fs::write(&path, format!("{code}\n{ARENA_FIXTURE}")).unwrap();
                let mut cc = std::process::Command::new("cc"); cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
                if sanitized { cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]); }
                let compiled = cc.arg(&path).arg("-o").arg(&binary).output().unwrap();
                assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
                let run = |mode: Option<&str>| { let mut c = std::process::Command::new(&binary); if let Some(mode) = mode { c.arg(mode); } c.env_clear().env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1").output().unwrap() };
                let output = run(None); assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); assert!(output.stderr.is_empty());
                let stdout = String::from_utf8(output.stdout).unwrap();
                let (state, steps) = stdout.rsplit_once("steps=").unwrap();
                results.push((state.to_owned(), steps.trim().parse::<u64>().unwrap()));
                let output = run(Some("exhaustion")); assert_eq!(output.status.code(), Some(1)); assert!(output.stdout.is_empty()); assert_eq!(output.stderr, b"native-error: string arena exhausted\n");
            }
            assert_eq!(results[0].0, results[1].0, "allocator state or retained data changed");
            assert!(results[1].1 < results[0].1, "{results:?}");
            eprintln!("arena sweep sanitized={sanitized} baseline={} current={} state_bytes={}", results[0].1, results[1].1, results[1].0.len());
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}

const ARENA_FIXTURE: &str = r#"
#include <assert.h>
static void state(unsigned round,V *r,unsigned count){
 size_t end=0;unsigned previous=0,seen=0;
 printf("round=%u hints=%u,%u,%u\n",round,slot_hint,free_hint,large_hint);
 for(unsigned i=1;i;i=blocks[i].next){Block *b=&blocks[i];assert(b->used);assert(b->offset==end);assert(!previous||blocks[previous].live||b->live);end+=b->size;assert(end<=sizeof(arena));printf("B:%u,%zu,%zu,%u,%d,%d,%d\n",i,b->offset,b->size,b->next,b->used,b->live,b->marked);previous=i;assert(++seen<=65536);}
 assert(end==sizeof(arena));
 for(unsigned i=0;i<count;++i)if(r[i].kind==3){assert(blocks[r[i].owner].live);assert(r[i].length);printf("R:%u,%u,%zu,%u\n",i,r[i].owner,r[i].length,(unsigned)r[i].bytes[0]);for(size_t j=0;j<r[i].length;++j)assert(r[i].bytes[j]==r[i].bytes[0]);}
}
int main(int argc,char **argv){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V r[128]={0};Frame q={0};enter(&q,r);q.arity=128;
 if(argc>1){r[0]=span(reserve(8388608),8388608);r[1]=span(reserve(8388608),8388608);reserve(1);return 10;}
 for(unsigned pattern=0;pattern<256;++pattern){
  for(unsigned i=0;i<8;++i){size_t size=(i&1)?16384:17;r[i]=span(reserve(size),size);memset(r[i].bytes,(int)(i+1),size);}
  for(unsigned i=0;i<8;++i)if(!(pattern&(1u<<i)))r[i]=val(0,0);
  collect();state(pattern,r,8);
  for(unsigned i=0;i<8;++i)r[i]=val(0,0);collect();
 }
 uint32_t random=UINT32_C(0x5a173e29);
 for(unsigned round=0;round<32;++round){
  for(unsigned i=0;i<128;++i){random=random*UINT32_C(1664525)+UINT32_C(1013904223);if((random&7u)==0){r[i]=val(0,0);continue;}if((random&7u)==1&&r[i].kind==3)continue;size_t size=1+((random>>8)%32768u);r[i]=span(reserve(size),size);memset(r[i].bytes,(int)(1+(random%255u)),size);}
  collect();state(256+round,r,128);
 }
 for(unsigned i=0;i<128;++i)r[i]=val(0,0);collect();state(288,r,128);assert(!blocks[1].live&&blocks[1].size==sizeof(arena)&&!blocks[1].next);
 printf("steps=%" PRIu64 "\n",steps);return 0;
}
"#;
