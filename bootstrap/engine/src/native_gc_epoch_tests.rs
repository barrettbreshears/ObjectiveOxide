use super::*;

pub(super) const GC_FIXTURE: &str = r#"
#include <assert.h>
typedef struct {V token;unsigned next;int live,marked;} OldEntry;
typedef struct {int live,marked;V key,value;unsigned next,hash_next;} OldJsonEntry;
_Static_assert(sizeof(Entry)==sizeof(OldEntry),"buffer pool storage changed");
_Static_assert(sizeof(JsonEntry)==sizeof(OldJsonEntry),"JSON pool storage changed");
static V text(const char *s){V v=val(3,0);v.bytes=(unsigned char *)s;v.length=strlen(s);v.no_cr=1;return v;}
static void same(V a,const char *b){a=string(a);assert(a.length==strlen(b));assert(!memcmp(a.bytes,b,a.length));}
static void check_entry_bits(void){
#ifdef LIVE_SWEEP_MODE
 _Static_assert(sizeof(buffer_entry_live)+sizeof(json_entry_live)==16384,"bitmap storage changed");
 for(unsigned i=1;i<=65536;++i){assert(!!entries[i].live==!!(buffer_entry_live[(i-1)/64]&(UINT64_C(1)<<((i-1)%64))));assert(!!json_entries[i].live==!!(json_entry_live[(i-1)/64]&(UINT64_C(1)<<((i-1)%64))));}
#endif
}
static void check_roots(V *r){reset_buffer(r[0]);for(unsigned i=0;i<32;++i)same(next_buffer(r[0]),"buffer-owned");same(next_buffer(r[0]),"");same(json_encode(r[1]),"{\"child\":[{\"s\":\"nested-owned\"}],\"s\":\"json-owned\"}");same(r[3],"cursor-owned");same(json_encode(r[8]),"{\"parsed\":\"source-owned\"}");check_entry_bits();}
int main(int argc,char **argv){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V r[10]={0};Frame q={0};enter(&q,r);q.arity=10;
 if(argc>1&&(!strcmp(argv[1],"buffer-sparse")||!strcmp(argv[1],"json-sparse"))){
  int is_json=!strcmp(argv[1],"json-sparse");V keep[65]={0};Frame m={0};enter(&m,keep);m.arity=65;
  for(unsigned b=0;b<64;++b){keep[b]=is_json?new_json(9):new_buffer();for(unsigned i=0;i<1024;++i){if(is_json)json_append(keep[b],val(1,1),1);else append_buffer(keep[b],text("x"));}}
  for(unsigned b=0;b<63;++b)keep[b]=val(0,0);collect();check_entry_bits();
  for(unsigned i=1;i<=65536;++i)assert(!!(is_json?json_entries[i].live:entries[i].live)==(i>64512));
  keep[64]=is_json?new_json(9):new_buffer();if(is_json)json_append(keep[64],val(1,2),1);else append_buffer(keep[64],text("new"));
  unsigned reused=is_json?json(keep[64])->head:buffer(keep[64])->head;assert(reused==1);check_entry_bits();collect();check_entry_bits();
  assert(is_json?json_entries[65536].live:entries[65536].live);printf("sparse last=65536 reused=%u\n",reused);return 0;
 }
 if(argc>1){
  if(!strcmp(argv[1],"buffer-limit")){r[0]=new_buffer();for(unsigned i=0;i<65536;++i)append_buffer(r[0],text("x"));collect();check_entry_bits();assert(buffer_count(r[0])==65536);append_buffer(r[0],text("overflow"));}
  else{r[1]=new_json(8);unsigned char *p=reserve(65536u*10u);for(unsigned i=0;i<65536;++i)snprintf((char *)p+i*10u,10,"k%08u",i);r[9]=span(p,65536u*10u);for(unsigned i=0;i<65536;++i){r[7]=r[9];r[7].bytes+=i*10u;r[7].length=9;json_set(r[1],r[7],val(1,i),1);}collect();check_entry_bits();json_set(r[1],text("overflow"),val(1,0),1);}
  return 10;
 }
 r[0]=new_buffer();for(unsigned i=0;i<32;++i)append_buffer(r[0],concat(text("buffer-"),text("owned")));
 r[1]=new_json(8);r[2]=new_json(9);r[5]=new_json(8);json_set(r[5],text("s"),concat(text("nested-"),text("owned")),3);json_append(r[2],r[5],8);json_set(r[1],text("child"),r[2],8);json_set(r[1],text("s"),concat(text("json-"),text("owned")),3);r[2]=r[5]=val(0,0);
 r[4]=new_cursor(concat(text("before\ncursor-"),text("owned\nafter")),7);cursor_next(r[4],1);r[3]=cursor_next(r[4],0);
 r[9]=concat(text("{\"parsed\":"),text("\"source-owned\"}"));assert(r[9].owner);r[8]=json_parse_document(r[9]);r[9]=val(0,0);
 for(unsigned round=0;round<8;++round){
  for(unsigned i=0;i<1100;++i){r[6]=new_buffer();r[7]=concat(text("dead-buffer-"),text("value"));append_buffer(r[6],r[7]);r[5]=new_json(8);json_set(r[5],text("dead"),r[7],3);}
  r[5]=r[6]=r[7]=val(0,0);collect();check_roots(r);
 }
#ifdef EPOCH_MODE
 gc_epoch=INT32_MAX-1;
#endif
 collect();check_roots(r);collect();check_roots(r);
#ifdef EPOCH_MODE
 assert(gc_epoch==UINT32_C(0x80000000));
#endif
 r[6]=new_buffer();append_buffer(r[6],concat(text("stale-"),text("buffer")));unsigned dead_buffer=buffer(r[6])->head;
 r[5]=new_json(8);json_set(r[5],text("dead"),concat(text("stale-"),text("json")),3);unsigned dead_json=json(r[5])->head;
 entries[dead_buffer].marked=1;json_entries[dead_json].marked=1;r[4]=r[5]=r[6]=val(0,0);
#ifdef EPOCH_MODE
 gc_epoch=UINT32_MAX;
#endif
 collect();assert(!entries[dead_buffer].live);assert(!json_entries[dead_json].live);check_roots(r);
#ifdef EPOCH_MODE
 assert(gc_epoch==1);for(unsigned e=buffer(r[0])->head;e;e=entries[e].next)assert(entries[e].marked==gc_epoch);
#endif
 unsigned buffers_live=0,buffer_entries=0,jsons_live=0,json_entries_live=0;
 for(unsigned i=1;i<=1024;++i){buffers_live+=!!buffers[i].live;jsons_live+=!!jsons[i].live;}
 for(unsigned i=1;i<=65536;++i){buffer_entries+=!!entries[i].live;json_entries_live+=!!json_entries[i].live;}
 printf("collections=%u buffers=%u tokens=%u jsons=%u fields=%u B:",fixture_collections,buffers_live,buffer_entries,jsons_live,json_entries_live);
 for(unsigned i=1;i<=1024;++i)if(buffers[i].live)printf("%u,",i);printf(" T:");
 for(unsigned i=1;i<=65536;++i)if(entries[i].live)printf("%u,",i);printf(" J:");
 for(unsigned i=1;i<=1024;++i)if(jsons[i].live)printf("%u,",i);printf(" E:");
 for(unsigned i=1;i<=65536;++i)if(json_entries[i].live)printf("%u,",i);putchar('\n');
 printf("steps=%" PRIu64 "\n",steps);return 0;
}
"#;

#[test]
fn native_gc_epochs_match_full_resets_through_reuse_and_wrap() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let backend=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(current)=vm.send_bytecode_message(backend,"lower:",vec![BytecodeValue::String("oox-bytecode 1\nmodule gc\nentry main\nfn main\nreturn_unit\nend".into())]).unwrap() else {panic!("expected C")};
        assert!(current.starts_with("#define _POSIX_C_SOURCE"),"{current}");
        let changes: Vec<(String,String)>=serde_json::from_str(include_str!("native_gc_epoch_reference.json")).unwrap();
        let mut reference=super::native_gc_live_sweep_tests::without_live_sweep(&current);
        for (old,new) in changes.into_iter().rev() {assert_eq!(reference.matches(&new).count(),1,"{new}");reference=reference.replacen(&new,&old,1);}
        let fixture=GC_FIXTURE;
        let directory=env::temp_dir().join(format!("oxide-gc-epoch-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        for sanitized in [false,true] {
            let mut results=Vec::new();
            for (epoch,code) in [(false,&reference),(true,&current)] {
                let path=directory.join("test.c");let binary=directory.join("test");
                let code=code.replace("static void collect(void){","static unsigned fixture_collections;static void collect(void){++fixture_collections;").replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)");
                fs::write(&path,format!("{code}\n{fixture}")).unwrap();
                let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"}else{"-O2"}]);if epoch{cc.args(["-DEPOCH_MODE","-DLIVE_SWEEP_MODE"]);}
                if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
                let output=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
                let output=std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
                assert!(output.status.success(),"epoch={epoch} {}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());
                let stdout=String::from_utf8(output.stdout).unwrap();let (state,steps)=stdout.trim_end().split_once('\n').unwrap();
                results.push((state.to_owned(),steps.strip_prefix("steps=").unwrap().parse::<u64>().unwrap()));
                for (mode,expected) in [("buffer-limit","buffer entry budget exceeded"),("json-limit","JSON entry budget exceeded")] {
                    let output=std::process::Command::new(&binary).arg(mode).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
                    assert!(!output.status.success());assert!(output.stdout.is_empty());
                    assert_eq!(String::from_utf8(output.stderr).unwrap(),format!("native-error: {expected}\n"),"epoch={epoch} mode={mode}");
                }
            }
            assert_eq!(results[0].0,results[1].0);assert!(results[1].1+500000<results[0].1,"{results:?}");
            eprintln!("GC epochs sanitized={sanitized} {} baseline={} current={}",results[0].0,results[0].1,results[1].1);
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
