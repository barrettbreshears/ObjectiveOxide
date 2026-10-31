use super::*;

#[test]
fn native_json_private_materializer_decodes_documents_and_roots_builders() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let mut cases = vec!["null".to_string(), "true".into(), "false".into(), "0".into(), "-1".into(), "9223372036854775807".into(), "-9223372036854775808".into(), "18446744073709551615".into(), "[]".into(), "{}".into(), r#" { "z": null, "a": [true,false,"",{"x":1}], "\u0061":2 } "#.into(), r#"{"\u0000":1,"":2,"é":3,"a\u0000b":4}"#.into(), r#""\"\\\/\b\f\n\r\t\u0000\ud83d\ude00""#.into()];
        cases.push(serde_json::to_string("\u{7f}\u{80}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}").unwrap());
        cases.push(r#""\ud800\udc00\udbff\udfff\u007f\u0080\u07ff\u0800\ud7ff\ue000\uffff""#.into());
        for number in ["-0", "1.00", "1e+2", "-0.0", "18446744073709551616", "-9223372036854775809", "1e-999", "0e99999999999999999999999"] { cases.push(number.into()); }
        cases.push("1".repeat(70));
        cases.push(format!("0.{}1", "0".repeat(10000)));
        for c in (0..=0x10ffff).step_by(997) {
            if let Some(c) = char::from_u32(c) {
                let value = serde_json::json!({"value":c.to_string(), "nested":[null, true, c as u32]});
                cases.push(value.to_string());
            }
        }
        for i in 0..256 {
            cases.push(format!(r#"{{"b":{},"a":[{},{{"x":"\u{:04x}"}}],"b":{}}}"#, i, i-128, i, 255-i));
        }
        let rows=cases.iter().map(|s| {
            let parsed:serde_json::Value=serde_json::from_str(s).unwrap();
            format!("{{{},{}}}",serde_json::to_string(s).unwrap(),serde_json::to_string(&parsed.to_string()).unwrap())
        }).collect::<Vec<_>>().join(",\n");
        let bad:Vec<Vec<u8>>=vec![b"".to_vec(),b" ".to_vec(),b"[1,]".to_vec(),b"{\"x\":1,}".to_vec(),b"[1 2]".to_vec(),b"{x:1}".to_vec(),b"{\"x\" 1}".to_vec(),b"true false".to_vec(),b"nullx".to_vec(),b"[".to_vec(),b"{".to_vec(),b"\"".to_vec(),b"\"\n\"".to_vec(),b"\"\\x00\"".to_vec(),b"\"\\u000\"".to_vec(),b"\"\\uZZZZ\"".to_vec(),b"\"\\ud800\"".to_vec(),b"\"\\udc00\"".to_vec(),b"\"\\ud800\\u0041\"".to_vec(),b"\"\\ud800\\ud800\"".to_vec(),vec![34,0,34],vec![34,0xc0,0x80,34],vec![34,0xed,0xa0,0x80,34],vec![34,0xf4,0x90,0x80,0x80,34],vec![34,0xf0,0x80,0x80,0x80,34],vec![34,0xe0,0x80,0x80,34],vec![34,0xe2,0x82,34],vec![34,0x80,34],vec![34,0xff,34],vec![0xef,0xbb,0xbf,123,125],b"[]\0".to_vec(),b"[01]".to_vec(),b"[1.]".to_vec(),b"[1e+]".to_vec(),b"[+1]".to_vec(),b"[NaN]".to_vec()];
        let bad_rows=bad.iter().map(|b|format!("{{(unsigned char[]){{{}}},{}}}",b.iter().map(u8::to_string).collect::<Vec<_>>().join(","),b.len())).collect::<Vec<_>>().join(",\n");
        let backend=crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let backend=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(backend,"lower:",vec![BytecodeValue::String("oox-bytecode 1\nmodule parser-private.oox\nentry main\nfn main\nend\n".into())]).unwrap() else {panic!("expected C")};
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        let code=code.replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)");
        let fixture=r#"
#include <assert.h>
static V text(const char *s){V v=val(3,0);v.bytes=(unsigned char *)s;v.length=strlen(s);v.no_cr=1;return v;}
static V owned(const char *s){size_t n=strlen(s);unsigned char *out=reserve(n);memcpy(out,s,n);return span(out,n);}
static void same(V value,const char *s){assert(value.kind==3&&value.length==strlen(s)&&!memcmp(value.bytes,s,value.length));}
static struct {const char *input,*output;} cases[]={ROWS};
static struct {unsigned char *bytes;size_t length;} invalid[]={BAD_ROWS};
int main(int argc,char **argv){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V roots[8]={0};Frame q={0};enter(&q,roots);q.arity=8;
 if(argc>1){
  if(!strcmp(argv[1],"input-limit")){V input=text("null");input.length=8388609;json_parse_document(input);return 99;}
  if(!strcmp(argv[1],"bytes-exact")){size_t n=8388608;char *input=malloc(n+1);assert(input);input[0]='"';memset(input+1,'a',n-2);input[n-1]='"';input[n]=0;roots[0]=json_parse_document(text(input));same(json_encode(roots[0]),input);free(input);puts("byte limits passed");return 0;}
  if(!strcmp(argv[1],"numeric-exact")){size_t n=8388608;char *input=malloc(n+1);assert(input);input[0]='0';input[1]='.';memset(input+2,'0',n-2);input[n]=0;roots[0]=json_parse_document(text(input));same(json_encode(roots[0]),"0.0");free(input);puts("byte limits passed");return 0;}
  if(!strcmp(argv[1],"output-limit")){size_t n=8388606;char *input=malloc(n+1);assert(input);memset(input,'a',n);input[n]=0;roots[0]=new_json(9);json_append(roots[0],text(input),3);json_encode(roots[0]);return 99;}
  if(!strcmp(argv[1],"bad")){unsigned index=(unsigned)atoi(argv[2]);V input=val(3,0);input.bytes=invalid[index].bytes;input.length=invalid[index].length;json_parse_document(input);return 99;}
  if(!strcmp(argv[1],"depth")){char input[260];memset(input,'[',129);memset(input+129,']',129);input[258]=0;json_parse_document(text(input));return 99;}
  if(!strcmp(argv[1],"containers")){char *input=malloc(4098);unsigned n=0;input[n++]='[';for(unsigned i=0;i<1024;++i){if(i)input[n++]=',';input[n++]='{';input[n++]='}';}input[n++]=']';input[n]=0;json_parse_document(text(input));return 99;}
  if(!strcmp(argv[1],"entries")){size_t n=65537*5+2;char *input=malloc(n);size_t p=0;input[p++]='[';for(unsigned i=0;i<65537;++i){if(i)input[p++]=',';memcpy(input+p,"null",4);p+=4;}input[p++]=']';input[p]=0;json_parse_document(text(input));return 99;}
  if(!strcmp(argv[1],"overflow")){json_parse_document(text("1e309"));return 99;}
  if(!strcmp(argv[1],"exponent-overflow")){json_parse_document(text("1e99999999999999999999999"));return 99;}
  return 98;
 }
 for(unsigned i=0;i<sizeof(cases)/sizeof(cases[0]);++i){roots[0]=owned(cases[i].input);roots[1]=json_parse_document(roots[0]);same(json_encode(roots[1]),cases[i].output);roots[2]=clone_json(roots[1],1);same(json_encode(roots[2]),cases[i].output);}
 roots[1]=json_parse_document(text("{\"a\":{\"x\":1},\"b\":[null,true]}"));roots[2]=json_get(roots[1],text("a"),8);json_set(roots[2],text("x"),val(1,2),1);same(json_encode(roots[1]),"{\"a\":{\"x\":1},\"b\":[null,true]}");same(json_get(roots[1],text("b"),9),"[null,true]");
 roots[3]=json_parse_document(text("null"));json_set(roots[1],text("c"),roots[3],8);assert(json_has(roots[1],text("c")).number);same(json_encode(roots[1]),"{\"a\":{\"x\":1},\"b\":[null,true],\"c\":null}");
 roots[3]=json_parse_document(text("[1.00,1e+2,-0.0]"));same(json_encode(roots[3]),"[1.0,100.0,-0.0]");
 for(unsigned i=0;i<8;++i)roots[i]=val(0,0);collect();
 size_t bytes=80*(32768+3)+1;char *large=malloc(bytes+1);size_t p=0;large[p++]='[';for(unsigned i=0;i<80;++i){if(i)large[p++]=',';large[p++]='"';memset(large+p,'a'+i%26,32768);p+=32768;large[p++]='"';}large[p++]=']';large[p]=0;assert(p==bytes);
 roots[0]=owned(large);unsigned input_owner=roots[0].owner;reserve(8388608);reserve(4194304);roots[1]=json_parse_document(roots[0]);assert(blocks[input_owner].live&&blocks[input_owner].marked);V first=json_entries[json(roots[1])->head].value;assert(first.owner&&blocks[first.owner].live&&blocks[first.owner].marked);same(json_encode(roots[1]),large);roots[0]=val(0,0);for(unsigned i=0;i<3000;++i)roots[2]=json_parse_document(text("{\"churn\":[null,\"value\"]}"));collect();same(json_encode(roots[1]),large);free(large);
 for(unsigned i=0;i<8;++i)roots[i]=val(0,0);collect();char depth[257];memset(depth,'[',128);memset(depth+128,']',128);depth[256]=0;roots[0]=json_parse_document(text(depth));same(json_encode(roots[0]),depth);
 roots[0]=val(0,0);collect();char *containers=malloc(4096);p=0;containers[p++]='[';for(unsigned i=0;i<1023;++i){if(i)containers[p++]=',';containers[p++]='{';containers[p++]='}';}containers[p++]=']';containers[p]=0;roots[0]=json_parse_document(text(containers));same(json_encode(roots[0]),containers);free(containers);
 roots[0]=val(0,0);collect();char *entries=malloc(65536*5+2);p=0;entries[p++]='[';for(unsigned i=0;i<65536;++i){if(i)entries[p++]=',';memcpy(entries+p,"null",4);p+=4;}entries[p++]=']';entries[p]=0;roots[0]=json_parse_document(text(entries));same(json_encode(roots[0]),entries);free(entries);
 printf("private parser passed: %zu\n",sizeof(cases)/sizeof(cases[0]));return 0;
}
"#.replace("BAD_ROWS",&bad_rows).replace("ROWS",&rows);
        let directory=env::temp_dir().join(format!("oxide-json-parser-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        for sanitized in [false,true] {
            let source=directory.join("test.c");let binary=directory.join("test");fs::write(&source,format!("{code}\n{fixture}")).unwrap();
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized{"-O1"}else{"-O2"}]);if sanitized{cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let output=cc.arg(&source).arg("-o").arg(&binary).output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
            let run=|args:&[&str]|std::process::Command::new(&binary).args(args).env_clear().env("ASAN_OPTIONS","symbolize=0:detect_leaks=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            let output=run(&[]);assert!(output.status.success(),"stdout={} stderr={}",String::from_utf8_lossy(&output.stdout),String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(),format!("private parser passed: {}\n",cases.len()));
            for mode in ["bytes-exact","numeric-exact"]{let output=run(&[mode]);assert!(output.status.success(),"{mode}: {}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(),"byte limits passed\n");}
            for i in 0..bad.len(){let output=run(&["bad",&i.to_string()]);assert_eq!(output.status.code(),Some(1),"bad case {i}: {}",String::from_utf8_lossy(&output.stderr));assert!(output.stdout.is_empty());let stderr=String::from_utf8(output.stderr).unwrap();assert!(stderr=="native-error: invalid JSON document\n"||stderr=="native-error: invalid JSON number\n","case {i}: {stderr}");}
            for (mode,error) in [("depth","JSON depth budget exceeded"),("containers","JSON container budget exceeded"),("entries","JSON entry budget exceeded"),("input-limit","string byte limit exceeded"),("output-limit","JSON encoding byte limit exceeded"),("overflow","JSON floating number out of range"),("exponent-overflow","JSON floating number out of range")] {
                let output=run(&[mode]);assert_eq!(output.status.code(),Some(1),"{mode}: {}",String::from_utf8_lossy(&output.stderr));assert!(output.stdout.is_empty());assert_eq!(String::from_utf8(output.stderr).unwrap(),format!("native-error: {error}\n"));
            }
            eprintln!("native parser sanitized={sanitized} reference_cases={} syntax_refusals={} bound_refusals=5 numeric_range_refusals=2 exact_byte_boundaries=2",cases.len(),bad.len());
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
