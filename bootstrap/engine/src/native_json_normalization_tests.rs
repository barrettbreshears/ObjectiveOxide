use super::*;

#[test]
fn json_number_encoding_boundaries_and_refusals() {
    let exact = format!("0e{}", "0".repeat(MAX_STRING_COMPOSITION_BYTES - 2));
    assert_eq!(json_number_encoding(&exact).unwrap(), "0.0");
    assert!(json_number_encoding(&(exact + "0")).unwrap_err().contains("byte limit"));
    for invalid in ["", "1\0", "1\0e2", "1e9999", " 1", "1 ", "[]", "1e+"] {
        assert_eq!(json_number_encoding(invalid).unwrap(), "", "{invalid:?}");
    }
    for instruction in ["call Json.numberEncoding 0", "push_number 1\ncall Json.numberEncoding 1"] {
        let module = format!("oox-bytecode 1\nmodule number-refusal.oox\nentry main\nfn main\n{instruction}\nend\n");
        assert!(execute_bytecode_for_host(&module).is_err());
    }
}

#[test]
fn native_json_numeric_normalization_matches_pinned_provider() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let directory=env::temp_dir().join(format!("oxide-json-normalization-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        let mut bits=Vec::new();
        for exponent in 0..2047u64 {
            for fraction in [0,1,2,3,(1u64<<51)-1,1<<51,(1<<51)+1,(1<<52)-3,(1<<52)-2,(1<<52)-1] {
                for sign in [0,1u64<<63] {bits.push(sign|(exponent<<52)|fraction);}
            }
        }
        let mut seed=179u64;
        for _ in 0..100000 {seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);if f64::from_bits(seed).is_finite(){bits.push(seed);}}
        let formatter_rows=bits.iter().map(|bits|format!("{bits:016x}\t{}\n",serde_json::Number::from_f64(f64::from_bits(*bits)).unwrap())).collect::<String>();
        let formatter_path=directory.join("formatter.tsv");fs::write(&formatter_path,formatter_rows).unwrap();
        let mut tokens:Vec<String>=["0","-0","0.0","-0.0","1.00","1e+2","1e-5","1e-6","1e15","1e16","9007199254740993","9223372036854775807","9223372036854775808","-9223372036854775808","-9223372036854775809","18446744073709551615","18446744073709551616","-18446744073709551615","-18446744073709551616","1.7976931348623157e308","2.2250738585072014e-308","5e-324","1e-999","-1e-999","0e2147483647","-0e2147483648","0e-2147483649","1e-2147483648","1e-2147483649","0e999999999999999999999999","-0e999999999999999999999999","100.0000000000000000000000000000000000000000000000000000000000"].into_iter().map(str::to_owned).collect();
        for length in [65,100,1000,10000] {
            tokens.push(format!("1{}e-{length}","0".repeat(length)));
            tokens.push(format!("-0.{}1","0".repeat(length)));
            tokens.push(format!("0.{}1e{length}","0".repeat(length)));
            tokens.push(format!("0e{}1","0".repeat(length)));
        }
        for i in 0..10000 {
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let f=f64::from_bits(seed);if f.is_finite(){tokens.push(serde_json::Number::from_f64(f).unwrap().to_string());}
            let significand=seed;seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            tokens.push(format!("{}{}.{seed:020}e{:+}",if i%2==0{"-"}else{""},significand,(seed%700)as i64-350));
        }
        let mut parser_rows=String::new();let mut accepted=0;let mut rejected=Vec::new();
        for input in tokens {
            match serde_json::from_str::<serde_json::Value>(&input) {
                Ok(value)=>{let n=value.as_number().unwrap();parser_rows.push_str(&format!("{input}\t{value}\t{}\n",if n.as_i64().is_some(){1}else{31}));accepted+=1;}
                Err(_)=>{if rejected.len()<16{rejected.push(input);}}
            }
        }
        for input in ["1e309","-1e309","1e2147483648","1e999999999999999999999999999","-1e999999999999999999999999999"] {assert!(serde_json::from_str::<serde_json::Value>(input).is_err());rejected.push(input.into());}
        let parser_path=directory.join("parser.tsv");fs::write(&parser_path,parser_rows).unwrap();
        let backend=crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();let backend=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(backend,"lower:",vec![BytecodeValue::String("oox-bytecode 1\nmodule numeric-normalization.oox\nentry main\nfn main\nend\n".into())]).unwrap() else {panic!("expected C")};
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");let code=code.replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)");
        let fixture=r#"
#include <assert.h>
static V text(const char *s){V v=val(3,0);v.bytes=(unsigned char *)s;v.length=strlen(s);v.no_cr=1;return v;}
static void same(V actual,const char *expected,const char *input){assert(actual.bytes);if(actual.length!=strlen(expected)||memcmp(actual.bytes,expected,actual.length)){fprintf(stderr,"mismatch input=%s expected=%s actual=%.*s\n",input,expected,(int)actual.length,actual.bytes);exit(91);}}
int main(int argc,char **argv){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V roots[3]={0};Frame q={0};enter(&q,roots);q.arity=3;
 {unsigned char bytes[]={'1',0,'2'};V invalid=text("1");invalid.bytes=bytes;invalid.length=3;same(json_number_encoding(invalid),"","embedded NUL");}
 if(argc==3&&!strcmp(argv[1],"reject")){json_parse_document(text(argv[2]));return 99;}
 if(argc==3&&!strcmp(argv[1],"encoding-limit")){V source=text("1");source.length=8388609;json_number_encoding(source);return 99;}
 if(argc==3&&!strcmp(argv[1],"encoding-kind")){json_number_encoding(val(1,1));return 99;}
 if(argc==3&&!strcmp(argv[1],"encoding-reject")){same(json_number_encoding(text(argv[2])),"",argv[2]);same(json_number_encoding(text("1.00")),"1.0","recovery");return 0;}
 assert(argc==3);FILE *file=fopen(argv[1],"r");assert(file);char *line=NULL;size_t capacity=0,formatted=0,parsed=0;
 while(getline(&line,&capacity,file)>0){char *tab=strchr(line,'\t');assert(tab);*tab++=0;tab[strcspn(tab,"\n")]=0;uint64_t bits=strtoull(line,NULL,16);double value;memcpy(&value,&bits,8);roots[0]=json_float_value(value);same(roots[0],tab,line);roots[0]=val(0,0);++formatted;}fclose(file);
 file=fopen(argv[2],"r");assert(file);
 while(getline(&line,&capacity,file)>0){char *expected=strchr(line,'\t');assert(expected);*expected++=0;char *kind=strchr(expected,'\t');assert(kind);*kind++=0;roots[0]=json_parse_document(text(line));V raw=json_scalar_value(roots[0]);assert(raw.kind==atoi(kind));roots[1]=json_encode(roots[0]);same(roots[1],expected,line);roots[2]=clone_json(roots[0],1);same(json_encode(roots[2]),expected,line);same(json_number_encoding(text(line)),expected,line);for(unsigned i=0;i<3;++i)roots[i]=val(0,0);++parsed;}fclose(file);free(line);
 printf("normalization passed: formatter=%zu parsed=%zu\n",formatted,parsed);return 0;
}
"#;
        for sanitized in [false,true] {
            let source=directory.join("test.c");let binary=directory.join("test");fs::write(&source,format!("{code}\n{fixture}")).unwrap();let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized{"-O1"}else{"-O2"}]);if sanitized{cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let output=cc.arg(&source).arg("-o").arg(&binary).output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
            let output=std::process::Command::new(&binary).args([&formatter_path,&parser_path]).env_clear().env("ASAN_OPTIONS","symbolize=0:detect_leaks=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(output.status.success(),"stdout={} stderr={}",String::from_utf8_lossy(&output.stdout),String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap(),format!("normalization passed: formatter={} parsed={accepted}\n",bits.len()));
            for input in &rejected {let output=std::process::Command::new(&binary).args(["reject",input]).env_clear().env("ASAN_OPTIONS","symbolize=0:detect_leaks=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();assert_eq!(output.status.code(),Some(1),"{input}: {}",String::from_utf8_lossy(&output.stderr));assert!(output.stdout.is_empty());assert_eq!(String::from_utf8(output.stderr).unwrap(),"native-error: JSON floating number out of range\n");}
            for input in rejected.iter().map(String::as_str).chain(["", "-", "+1", "01", "1.", "1e", "1e+", "1x", " 1", "1 ", "1\n", "true", "null", "[]", "{}", "NaN", "Infinity", "1e999999999x"]) {
                let output=std::process::Command::new(&binary).args(["encoding-reject",input]).env_clear().env("ASAN_OPTIONS","symbolize=0:detect_leaks=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
                assert!(output.status.success(),"{input:?}: {}",String::from_utf8_lossy(&output.stderr));assert!(output.stdout.is_empty());assert!(output.stderr.is_empty());
            }
            for (mode,error) in [("encoding-limit","string byte limit exceeded"),("encoding-kind","expected String")] {
                let output=std::process::Command::new(&binary).args([mode,"unused"]).env_clear().env("ASAN_OPTIONS","symbolize=0:detect_leaks=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
                assert_eq!(output.status.code(),Some(1));assert!(output.stdout.is_empty());assert_eq!(String::from_utf8(output.stderr).unwrap(),format!("native-error: {error}\n"));
            }
            eprintln!("normalization sanitized={sanitized} formatter_cases={} parsed_cases={accepted} range_refusals={}",bits.len(),rejected.len());
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
