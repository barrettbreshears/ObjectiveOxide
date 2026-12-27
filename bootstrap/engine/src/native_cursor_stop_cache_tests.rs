use super::*;

#[test]
fn native_cursor_stop_cache_candidate_matches_frozen_scans_and_bounds() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let program = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let emitter = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(code) = vm.send_bytecode_message(emitter, "lower:", vec![BytecodeValue::String("oox-bytecode 1\nmodule stop-cache\nentry main\nfn main\nreturn_unit\nend".into())]).unwrap() else { panic!("expected C") };
        assert!(code.contains("stops.length<16||stops.length>1024"));
        assert_eq!(code.matches("int found=cursor_stop_has(token,stops,memo);").count(), 2);
        let originals = include_str!("native_cursor_stop_cache_reference.c");
        let candidate = code.replace("int main(int argc,char **argv)", "int generated_main(int argc,char **argv)");
        let fixture = r#"
#include <assert.h>
static V stop_text(const void *p,size_t n){V v=val(3,0);v.bytes=(unsigned char *)p;v.length=n;return v;}
static int reference_has(V token,V stops){size_t p=0;while(p<stops.length){size_t end=p;while(end<stops.length&&stops.bytes[end]!=10)++end;size_t n=end-p;if(end<stops.length&&n&&stops.bytes[end-1]==13)--n;if(n==token.length&&(!n||!memcmp(token.bytes,stops.bytes+p,n)))return 1;p=end<stops.length?end+1:end;}return 0;}
static void compare_scans(V text,V stops,V prefix,int kind){
 V roots[2]={0};Frame frame={0};enter(&frame,roots);frame.arity=2;
 for(unsigned mode=0;mode<2;++mode){roots[0]=new_cursor(text,kind);roots[1]=new_cursor(text,kind);
  for(unsigned turn=0;turn<4;++turn){
   V a=mode?reference_cursor_advance_until_prefix(roots[0],stops,prefix):reference_cursor_advance_until(roots[0],stops);
   V b=mode?cursor_advance_until_prefix(roots[1],stops,prefix):cursor_advance_until(roots[1],stops);
   assert(a.number==b.number);Cursor *x=cursor(roots[0]),*y=cursor(roots[1]);assert(x->position==y->position&&x->offset==y->offset&&x->previous==y->previous);
   assert(equal(cursor_previous(x),cursor_previous(y)).number);assert(equal(cursor_next(roots[0],0),cursor_next(roots[1],0)).number);
   cursor_next(roots[0],1);cursor_next(roots[1],1);
  }
 }active=frame.parent;
}
static void compare_row_cache(void){
 /* Reuse a slot across byte lengths, sliced views, NUL, CRLF and stale allocations. */
 unsigned char bytes[192];
 for(size_t pass=0;pass<2;++pass)for(size_t length=0;length<=96;++length){
  unsigned char *p=bytes+pass;
  memset(p,'a',128);
  p[3]=0;p[27]=13;p[length]=10;
  for(size_t size=length;size<=length+16;++size){
   V view=stop_text(p,size);Cursor c={0};c.source=view;
   size_t next=0;V row=cursor_line(&c,0,&next);
   size_t expected=length-(length<size&&length&&p[length-1]==13);
   assert(row.bytes==p&&row.length==expected&&next==length+(length<size));
   assert(!memcmp(row.bytes,p,expected));
  }
 }
 memset(bytes,'b',128);bytes[62]=10;
 V source=stop_text(bytes,128);uint64_t start=steps;
 assert(cursor_line_end(source,0)==62);assert(steps-start==62);
 unsigned char *copy=malloc(128);assert(copy);memcpy(copy,bytes,128);
 start=steps;assert(cursor_line_end(stop_text(copy,128),0)==62);assert(steps-start==1);
 free(copy);
 bytes[62]='b';bytes[63]=10;
 start=steps;assert(cursor_line_end(source,0)==63);assert(steps-start==63);
 bytes[2]=10;assert(cursor_line_end(source,0)==2);
 assert(cursor_line_end(source,3)==63);
}
int main(void){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 compare_row_cache();
 assert(sizeof(cursor_stop_memos)<=32u*1024u);
 unsigned char data[2048]={0},token[80];uint64_t seed=UINT64_C(0xfedcba987654321);unsigned checks=0;
 for(unsigned trial=0;trial<12000;++trial){size_t n=trial%1100;
  for(size_t i=0;i<n;++i){seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;data[i]=(seed%11==0)?10:(seed%13==0)?13:(unsigned char)seed;}
  V stops=stop_text(data,n);CursorStopMemo *memo=cursor_stop_memo(stops);
  for(unsigned query=0;query<5;++query){size_t size=query==0?0:(trial+query)%80;for(size_t i=0;i<size;++i)token[i]=data[(i+query)% (n?n:1)];V needle=stop_text(token,size);assert(cursor_stop_has(needle,stops,memo)==reference_has(needle,stops));++checks;}
  for(size_t p=0;p<n;){size_t end=p;while(end<n&&data[end]!=10)++end;size_t size=end-p;if(end<n&&size&&data[end-1]==13)--size;V needle=stop_text(data+p,size);assert(reference_has(needle,stops));assert(cursor_stop_has(needle,stops,memo));++checks;p=end<n?end+1:end;}
 }
 const char *rows[]={"","a\r\nb\n\nstop\nlast\r","fn\nident x\nlbrace\nrbrace\n","\xc3\xa9\n\0\nstop\n"};
 size_t row_sizes[]={0,strlen(rows[1]),strlen(rows[2]),11};
 const char *sets[]={"","\n","stop\nfn\n","lbrace\r\nrbrace\r\n", "first_long_token\nsecond_long_token\nstop\n\nfn\nlbrace\nlast\r"};
 for(unsigned r=0;r<4;++r)for(unsigned s=0;s<5;++s)for(unsigned k=6;k<=7;++k)for(unsigned p=0;p<3;++p){const char *prefix=p==0?"":p==1?"ident ":"missing";compare_scans(stop_text(rows[r],row_sizes[r]),stop_text(sets[s],strlen(sets[s])),stop_text(prefix,strlen(prefix)),k);}
 unsigned char *owned=malloc(128);assert(owned);memset(owned,'x',128);owned[31]=owned[63]=owned[95]=10;V retained=stop_text(owned,128);assert(cursor_stop_memo(retained));free(owned);collect();
 memset(data,'x',128);data[31]=data[63]=data[95]=10;retained=stop_text(data,128);CursorStopMemo *memo=cursor_stop_memo(retained);assert(memo&&cursor_stop_has(stop_text(data,31),retained,memo));
 size_t n=0;for(unsigned i=0;i<64;++i)n+=(size_t)sprintf((char *)data+n,"stop%02u\n",i);V stops=stop_text(data,n);memo=cursor_stop_memo(stops);assert(memo);V missing=stop_text("missing",7);
 uint64_t before=steps;for(unsigned i=0;i<1000;++i)assert(!cursor_stop_has(missing,stops,memo));uint64_t indexed=steps-before;
 before=steps;for(unsigned i=0;i<1000;++i){size_t p=0;while(p<stops.length){tick();while(p<stops.length&&stops.bytes[p]!=10)++p;if(p<stops.length)++p;}}uint64_t linear=steps-before;assert(indexed<linear/4);
 unsigned char *pressure=malloc(4096*9);assert(pressure);for(unsigned i=0;i<4096;++i)memcpy(pressure+i*9,"ordinary\n",9);
 V roots[2]={0};Frame frame={0};enter(&frame,roots);frame.arity=2;roots[0]=new_cursor(stop_text(pressure,4096*9),7);roots[1]=new_cursor(stop_text(pressure,4096*9),7);
 before=steps;reference_cursor_advance_until(roots[0],stops);uint64_t scan_linear=steps-before;
 before=steps;cursor_advance_until(roots[1],stops);uint64_t scan_indexed=steps-before;
 assert(cursor(roots[0])->position==4096&&cursor(roots[1])->position==4096);assert(scan_indexed<scan_linear/2);
 active=frame.parent;free(pressure);
 n=0;for(unsigned i=0;i<65;++i)n+=(size_t)sprintf((char *)data+n,"x\n");assert(!cursor_stop_memo(stop_text(data,n)));
 printf("stop-cache checks=%u chains=%" PRIu64 "/%" PRIu64 " scans=%" PRIu64 "/%" PRIu64 "\n",checks,indexed,linear,scan_indexed,scan_linear);return 0;
}
"#;
        let directory=env::temp_dir().join(format!("oxide-stop-cache-{}-{}",std::process::id(),now_epoch_ms()));
        fs::create_dir(&directory).unwrap();
        fs::write(directory.join("test.c"),format!("{candidate}\n{originals}\n{fixture}")).unwrap();
        for sanitized in [false,true] {
            let binary=directory.join("test");
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"} else {"-O2"}]);
            if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let built=cc.arg(directory.join("test.c")).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
            let result=std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());
            eprintln!("sanitized={sanitized} {}",String::from_utf8_lossy(&result.stdout));
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
