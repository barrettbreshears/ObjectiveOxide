use super::*;

#[test]
fn native_json_index_preserves_collisions_clones_gc_and_reduces_lookup_work() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let program=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&program),HashMap::new()).unwrap();
        let backend=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(backend,"lower:",vec![BytecodeValue::String("oox-bytecode 1\nmodule indexed-json\nentry main\nfn main\nend\n".into())]).unwrap() else {panic!("expected C")};
        let mut code=code.replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)");
        // Isolate the historical lookup/recent-insertion optimization from
        // deferred ordering, which has separate current-kernel coverage.
        if code.contains("static void json_order(Json *j)") {
            let start=code.rfind("static V json_set(V receiver,").unwrap();
            let end=code[start..].find("static V json_append(").unwrap()+start;
            let historical=include_str!("native_json_order_reference.c").replace("static V reference_json_set(","static V json_set(");
            code.replace_range(start..end,&historical);
        }
        let start=code.find("static V json_get(").unwrap();
        let end=start+code[start..].find('\n').unwrap();
        let legacy=r#"static V json_get(V receiver,V key,int kind){key=string(key);Json *j=json(receiver);for(unsigned e=j->head;e;e=json_entries[e].next){tick();if(j->kind==8&&equal(json_entries[e].key,key).number){V value=json_entries[e].value;if(value.kind!=kind)die("JSON field kind mismatch");if(kind==8)return clone_json(value,1);if(kind==9)return json_encode(value);return value;}}die("JSON field missing");return val(0,0);}"#;
        let cursor="if(j->recent&&compare(json_entries[j->recent].key,key).number<0){previous=j->recent;e=json_entries[previous].next;}";
        assert_eq!(code.matches(cursor).count(),1);
        let baseline=format!("{}{}{}",&code[..start],legacy,&code[end..]).replace(cursor,"");
        let fixture=r#"
#include <assert.h>
static V index_text(const char *s){V v=val(3,0);v.bytes=(unsigned char *)s;v.length=strlen(s);v.no_cr=1;return v;}
int main(int argc,char **argv){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V roots[8]={0};Frame q={0};enter(&q,roots);q.arity=8;roots[0]=new_json(8);
 uint64_t insert_before=steps;
 for(unsigned i=0;i<2048;++i){roots[1]=number_text(i);json_set(roots[0],roots[1],val(1,i),1);}
 uint64_t insert_work=steps-insert_before;
 uint64_t before=steps;
 for(unsigned pass=0;pass<3;++pass)for(unsigned i=0;i<2048;++i){roots[1]=number_text(i);assert(number(json_get(roots[0],roots[1],1))==(int64_t)i);}
 uint64_t lookup_work=steps-before;
 for(unsigned i=0;i<2048;++i){roots[1]=number_text(i);assert(json_has(roots[0],roots[1]).number==1);}
 assert(json_has(roots[0],index_text("missing")).number==0);
 roots[7]=new_json(8);roots[6]=new_json_scalar(val(0,0));json_set(roots[7],index_text("null"),roots[6],8);
 assert(json_has(roots[7],index_text("null")).number==1);
 assert(json_has(roots[7],index_text("absent")).number==0);
 roots[6]=json_encode(roots[7]);assert(roots[6].length==13&&!memcmp(roots[6].bytes,"{\"null\":null}",13));
 unsigned previous=0;for(unsigned e=json(roots[0])->head;e;e=json_entries[e].next){if(previous)assert(compare(json_entries[previous].key,json_entries[e].key).number<0);previous=e;}
 roots[2]=clone_json(roots[0],1);json_set(roots[2],index_text("0"),val(1,100),1);
 assert(number(json_get(roots[0],index_text("0"),1))==0);
 roots[3]=new_json(8);json_set(roots[3],index_text("nested"),roots[2],8);
 json_set(roots[2],index_text("0"),val(1,900),1);roots[4]=json_get(roots[3],index_text("nested"),8);
 assert(number(json_get(roots[4],index_text("0"),1))==100);
 roots[6]=new_json(9);json_append(roots[6],val(1,1),1);json_append(roots[6],val(1,2),1);json_set(roots[3],index_text("array"),roots[6],8);
 roots[7]=json_get(roots[3],index_text("array"),9);assert(roots[7].length==5&&!memcmp(roots[7].bytes,"[1,2]",5));
 roots[5]=new_json(8);unsigned collisions=0,candidate=0;
 for(;collisions<20;++candidate){roots[1]=number_text(candidate);if(json_key_bucket(roots[1])==0){json_set(roots[5],roots[1],val(1,candidate+7),1);++collisions;}}
 for(unsigned i=0;i<candidate;++i){roots[1]=number_text(i);if(json_key_bucket(roots[1])==0)assert(number(json_get(roots[5],roots[1],1))==(int64_t)i+7);}
 unsigned char raw_key[]={97,0,98};V nul=val(3,0);nul.bytes=raw_key;nul.length=3;nul.no_cr=1;
 json_set(roots[5],nul,val(1,17),1);json_set(roots[5],index_text(""),val(1,18),1);json_set(roots[5],index_text("\xc3\xa9"),val(1,19),1);
 assert(number(json_get(roots[5],nul,1))==17);assert(number(json_get(roots[5],index_text(""),1))==18);assert(number(json_get(roots[5],index_text("\xc3\xa9"),1))==19);
 for(unsigned i=0;i<2200;++i){roots[6]=new_json(8);json_set(roots[6],index_text("temporary"),val(1,i),1);}
 collect();assert(number(json_get(roots[4],index_text("0"),1))==100);assert(number(json_get(roots[5],nul,1))==17);
 roots[6]=new_json(8);assert(json(roots[6])->recent==0);assert(json_find(json(roots[6]),index_text("temporary"))==0);json_set(roots[6],index_text("z"),val(1,1),1);json_set(roots[6],index_text("a"),val(1,2),1);roots[7]=json_encode(roots[6]);
 assert(roots[7].length==13&&!memcmp(roots[7].bytes,"{\"a\":2,\"z\":1}",13));
 roots[6]=new_json(8);for(unsigned i=0;i<64;++i){unsigned key=(i*17)%64;roots[1]=number_text(key);json_set(roots[6],roots[1],val(1,key+333),1);}
 for(unsigned i=0;i<64;++i){roots[1]=number_text(i);assert(number(json_get(roots[6],roots[1],1))==(int64_t)i+333);}
 previous=0;for(unsigned e=json(roots[6])->head;e;e=json_entries[e].next){if(previous)assert(compare(json_entries[previous].key,json_entries[e].key).number<0);previous=e;}
 if(argc>1){if(!strcmp(argv[1],"missing"))json_get(roots[0],index_text("absent"),1);else json_get(roots[0],index_text("0"),3);return 99;}
 printf("%" PRIu64 " %" PRIu64 "\n",lookup_work,insert_work);return 0;
}
"#;
        let directory=env::temp_dir().join(format!("oxide-json-index-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        for sanitized in [false,true] {
            let mut costs=Vec::new();
            for source in [&baseline,&code] {
                let path=directory.join("index.c");let binary=directory.join("index");fs::write(&path,format!("{source}\n{fixture}")).unwrap();
                let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized{"-O1"}else{"-O2"}]);
                if sanitized{cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
                let built=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
                let run=|args:&[&str]|std::process::Command::new(&binary).args(args).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
                let output=run(&[]);assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());costs.push(String::from_utf8(output.stdout).unwrap().split_whitespace().map(|s|s.parse::<u64>().unwrap()).collect::<Vec<_>>());
                for (arg,message) in [("missing","JSON field missing"),("kind","JSON field kind mismatch")] {
                    let output=run(&[arg]);assert_eq!(output.status.code(),Some(1));assert!(output.stdout.is_empty());assert_eq!(String::from_utf8(output.stderr).unwrap(),format!("native-error: {message}\n"));
                }
            }
            assert!(costs.iter().all(|c|c.len()==2));
            assert!(costs[1][0]<costs[0][0]/4,"JSON lookup costs {costs:?}");
            assert!(costs[1][1]<costs[0][1]/4,"JSON insertion costs {costs:?}");
            eprintln!("native JSON indexed sanitized={sanitized} baseline={:?} indexed={:?}",costs[0],costs[1]);
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
