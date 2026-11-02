use super::*;

#[test]
fn native_json_deferred_order_matches_reference_and_capacity_refusals() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let emitter=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(mut code)=vm.send_bytecode_message(emitter,"lower:",vec![BytecodeValue::String("oox-bytecode 1\nmodule json-order\nentry main\nfn main\nreturn_unit\nend".into())]).unwrap() else {panic!("expected C")};
        let candidate=include_str!("native_json_order_candidate.c");
        if !code.contains("static void json_order(Json *j)") {
            let start=code.rfind("static V json_set(V receiver,").unwrap();let end=code[start..].find("static V json_append(").unwrap()+start;
            code.replace_range(start..end,candidate);
            code=code.replace("Json *j=json(v);json_byte(p,n,j->kind==8?123:91)","Json *j=json(v);json_order(j);json_byte(p,n,j->kind==8?123:91)");
        } else {assert!(code.contains(candidate.trim()));}
        assert!(code.contains("json_order(j);json_byte"));
        let code=code.replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)");
        let fixture=r#"
#include <assert.h>
static V text(const void *p,size_t n){V v=val(3,0);v.bytes=(unsigned char *)p;v.length=n;return v;}
static V json_order_test_key(unsigned i,unsigned char *bytes){int n=sprintf((char *)bytes,"key%05u",i);return text(bytes,(size_t)n);}
static unsigned check_order(V v){Json *j=json(v);unsigned previous=0,count=0;for(unsigned e=j->head;e;e=json_entries[e].next){assert(++count<=65536);if(previous)assert(compare(json_entries[previous].key,json_entries[e].key).number<0);previous=e;}assert(previous==j->tail);return count;}
static void same_json(V a,V b){V roots[4]={a,b,val(0,0),val(0,0)};Frame frame={0};enter(&frame,roots);frame.arity=4;roots[2]=json_encode(a);roots[3]=json_encode(b);assert(equal(roots[2],roots[3]).number);active=frame.parent;}
static void capacity(int reference,int refuse){
 V roots[1]={new_json(8)};Frame frame={0};enter(&frame,roots);frame.arity=1;
 unsigned char *keys=malloc(65536*16);assert(keys);
 for(unsigned i=0;i<65536;++i){V key=json_order_test_key(i,keys+(size_t)i*16);if(reference)reference_json_set(roots[0],key,val(1,i),1);else json_set(roots[0],key,val(1,i),1);}
 if(refuse){V key=text("overflow",8);if(reference)reference_json_set(roots[0],key,val(1,0),1);else json_set(roots[0],key,val(1,0),1);assert(0);}
 V encoded=json_encode(roots[0]);assert(encoded.length>1000000);assert(check_order(roots[0])==65536);
 for(unsigned i=0;i<65536;++i)assert(json_get(roots[0],json_order_test_key(i,keys+(size_t)i*16),1).number==i);
 printf("capacity=%zu steps=%" PRIu64 "\n",encoded.length,steps);active=frame.parent;free(keys);
}
int main(int argc,char **argv){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 if(argc==2){capacity(argv[1][0]=='r',strstr(argv[1],"refuse")!=NULL);return 0;}
 V roots[6]={0};Frame frame={0};enter(&frame,roots);frame.arity=6;
 unsigned char keys[96][32],unicode[]={0xe9,0x9b,0xaa},nul[]={'a',0,'z'};uint64_t random=UINT64_C(0x91837465ab);unsigned comparisons=0;
 for(unsigned trial=0;trial<128;++trial){
  roots[0]=new_json(8);roots[1]=new_json(8);
  for(unsigned step=0;step<192;++step){random^=random<<13;random^=random>>7;random^=random<<17;unsigned index=(unsigned)(random%96);V key=json_order_test_key(index,keys[index]);V value=val(step%3==0?2:1,(int64_t)(random%10000));if(value.kind==2)value.number%=2;
   reference_json_set(roots[0],key,value,value.kind);json_set(roots[1],key,value,value.kind);
   if(step%13==0){int64_t identity=roots[1].number;same_json(roots[0],roots[1]);assert(roots[1].number==identity);check_order(roots[1]);++comparisons;}
  }
  for(unsigned k=0;k<3;++k){V key=k==0?text("",0):k==1?text(nul,sizeof(nul)):text(unicode,sizeof(unicode));reference_json_set(roots[0],key,val(1,k),1);json_set(roots[1],key,val(1,k),1);}
  roots[2]=new_json(8);roots[3]=new_json(8);
  reference_json_set(roots[2],text("z",1),val(1,1),1);reference_json_set(roots[2],text("a",1),val(2,1),2);
  json_set(roots[3],text("z",1),val(1,1),1);json_set(roots[3],text("a",1),val(2,1),2);
  reference_json_set(roots[0],text("nested",6),roots[2],8);json_set(roots[1],text("nested",6),roots[3],8);
  reference_json_set(roots[2],text("a",1),val(2,0),2);json_set(roots[3],text("a",1),val(2,0),2);
  same_json(roots[0],roots[1]);++comparisons;
  roots[4]=clone_json(roots[0],1);roots[5]=clone_json(roots[1],1);same_json(roots[4],roots[5]);++comparisons;
  collect();same_json(roots[0],roots[1]);++comparisons;
 }
 /* Parsing and explicit canonical output provide a separate ordering oracle. */
 const char document[]="{\"z\":2,\"a\":{\"d\":4,\"b\":3},\"m\":[2,1],\"z\":1}";
 const char canonical[]="{\"a\":{\"b\":3,\"d\":4},\"m\":[2,1],\"z\":1}";
 roots[0]=json_parse_document(text(document,sizeof(document)-1));
 assert(equal(json_encode(roots[0]),text(canonical,sizeof(canonical)-1)).number);
 /* Permuted insertion exercises multiple merge passes and unchanged aliases. */
 roots[0]=new_json(8);roots[1]=new_json(8);unsigned char *wide=malloc(2048*16);assert(wide);uint64_t before=steps;
 for(unsigned i=0;i<2048;++i){unsigned k=(i*1031)&2047;reference_json_set(roots[0],json_order_test_key(k,wide+k*16),val(1,i),1);}uint64_t reference_steps=steps-before;
 before=steps;for(unsigned i=0;i<2048;++i){unsigned k=(i*1031)&2047;json_set(roots[1],json_order_test_key(k,wide+k*16),val(1,i),1);}(void)json_encode(roots[1]);uint64_t indexed_steps=steps-before;
 same_json(roots[0],roots[1]);check_order(roots[1]);assert(indexed_steps<reference_steps);
 printf("json-order comparisons=%u insertion-and-encode=%" PRIu64 " reference-insertion=%" PRIu64 "\n",comparisons,indexed_steps,reference_steps);
 active=frame.parent;free(wide);return 0;
}
"#;
        let dir=env::temp_dir().join(format!("oxide-json-order-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();
        fs::write(dir.join("test.c"),format!("{code}\n{}\n{fixture}",include_str!("native_json_order_reference.c"))).unwrap();
        for sanitized in [false,true] {
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"}else{"-O2"}]);if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let built=cc.arg(dir.join("test.c")).arg("-o").arg(dir.join("test")).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
            for mode in [None,Some("reference"),Some("candidate"),Some("reference-refuse"),Some("candidate-refuse")] {
                let mut command=std::process::Command::new(dir.join("test"));if let Some(mode)=mode {command.arg(mode);}
                let result=command.env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
                if mode.is_some_and(|mode|mode.contains("refuse")) {assert_eq!(result.status.code(),Some(1));assert_eq!(result.stderr,b"native-error: JSON entry budget exceeded\n");}
                else {assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());eprintln!("json-order sanitized={sanitized} mode={mode:?} {}",String::from_utf8_lossy(&result.stdout));}
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }).unwrap().join().unwrap();
}
