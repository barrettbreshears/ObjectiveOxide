use super::*;

#[test]
fn compiler_name_early_first_row_preserves_logical_rows() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let original = "        if String.isEmpty(name) {\n            canonical = false;\n        }";
    let early = "        if String.isEmpty(name) {\n            canonical = false;\n        } else {\n            if String.equals(name, String.firstLine(entries)) { return true; }\n        }";
    assert_eq!(source.matches(early).count(), 1);
    let reference = source.replace(early, original).replace("        if canonical {\n            let framed", "        if canonical {\n            if String.equals(name, String.firstLine(entries)) { return true; }\n            let framed");
    let mut outputs = Vec::new();
    for text in [reference.as_str(), source] {
        let program = Parser::new(text).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&program), HashMap::new()).unwrap();
        let compiler = vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap();
        let mut values = Vec::new();
        for first in ["", "a", "ab", "a\rb", "a\r", "雪", "\0", " a", "a "] {
            for separator in ["", "\n", "\r\n", "\r"] {
                for tail in ["", "a", "a\nb", "\na\n", "雪\n\0"] {
                    let rows = format!("{first}{separator}{tail}");
                    for name in ["", "a", "ab", "a\rb", "a\r", "雪", "\0", " a", "a ", "a\nb"] {
                        values.push(vm.send_bytecode_message(compiler.clone(), "hasDeclaredName:records:",vec![BytecodeValue::String(name.into()), BytecodeValue::String(rows.clone())]).unwrap());
                    }
                }
            }
        }
        outputs.push(values);
    }
    assert_eq!(outputs[0], outputs[1]);
}

pub(super) fn without_name_view(source: &str) -> String {
    let method=source.find("    msg hasDeclaredName name:").unwrap();
    let start=method+source[method..].find("        if canonical {\n").unwrap();
    let end=start+source[start..].find("        let records = TokenCursor.new(entries);").unwrap();
    assert!(source[start..end].contains("Bytes.fromUtf8(entries)"));
    let previous=r#"        if canonical {
            let terminated = String.concat(entries, "\n");
            let record = String.concat(name, "\n");
            if String.startsWith(terminated, record) { return true; }
            return String.contains(terminated, String.concat("\n", record));
        }
"#;
    let early = "        if String.isEmpty(name) {\n            canonical = false;\n        } else {\n            if String.equals(name, String.firstLine(entries)) { return true; }\n        }";
    let original = "        if String.isEmpty(name) {\n            canonical = false;\n        }";
    let prefix = source[..start].replace(early, original);
    format!("{}{}{}",prefix,previous,&source[end..])
}

#[test]
fn compiler_name_view_matches_previous_and_independent_row_model() {
    let source=include_str!("../../../compiler/ooxc.oox");
    let reference=without_name_view(source);
    let mut vms=[reference.as_str(),source].map(|text|BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()),HashMap::new()).unwrap());
    let objects=vms.iter_mut().map(|vm|vm.construct_bytecode_object("OxCompiler",vec![BytecodeValue::String("oox-ir".into())]).unwrap()).collect::<Vec<_>>();
    let mut values=vec![String::new()];
    for _ in 0..3 {
        let previous=values.clone();
        for prefix in previous {for suffix in ["a","\n","\r","\0","雪"] {values.push(format!("{prefix}{suffix}"));}}
        values.sort();values.dedup();
    }
    let mut cases=0;
    for entries in &values {for name in &values {
        let expected=BytecodeValue::Bool(entries.lines().any(|row|row==name));
        for side in 0..2 {
            vms[side].instruction_steps=0;vms[side].execution_started_at=Instant::now();
            let actual=vms[side].send_bytecode_message(objects[side].clone(),"hasDeclaredName:records:",vec![BytecodeValue::String(name.clone()),BytecodeValue::String(entries.clone())]).unwrap();
            assert_eq!(actual,expected,"side={side} name={name:?} entries={entries:?}");
        }
        cases+=1;
    } }
    for suffix in ["","\n","\r\n"] {
        let entries=format!("{}last{suffix}",(0..4096).map(|i|format!("local_{i}\n")).collect::<String>());
        for name in ["local_0","local_4095","local_409","last","missing","","last\r","local_0\nlocal_1"] {
            let expected=BytecodeValue::Bool(entries.lines().any(|row|row==name));
            for side in 0..2 {
                vms[side].instruction_steps=0;vms[side].execution_started_at=Instant::now();
                let actual=vms[side].send_bytecode_message(objects[side].clone(),"hasDeclaredName:records:",vec![BytecodeValue::String(name.into()),BytecodeValue::String(entries.clone())]).unwrap();
                assert_eq!(actual,expected,"side={side} name={name:?}");
            }
            cases+=1;
        }
    }
    eprintln!("name view independent/reference comparisons={cases}");
}

#[test]
fn compiler_name_view_native_profiles_match_and_reduce_repeated_lookup_work() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let source=include_str!("../../../compiler/ooxc.oox");let previous=without_name_view(source);
        fn extract(source:&str,name:&str)->String {
            let start=source.find("    msg hasDeclaredName name:").unwrap();
            let end=start+source[start..].find("\n    msg registerMember ").unwrap();
            source[start..end].replace("    msg hasDeclaredName name: &String records entries: &String -> Bool",&format!("fn {name}(name: &String, entries: &String) -> Bool"))
        }
        let program=Parser::new(&format!("{}\n{}\nfn main() {{}}",extract(source,"current"),extract(&previous,"previous"))).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let summary=compiler_bytecode_summary(&program);
        assert_eq!(summary.lines().filter(|l|l.starts_with("fn ")).collect::<Vec<_>>(),["fn current","fn previous","fn main"]);
        let bytecode=format!("oox-bytecode 1\nmodule name-view.oox\n{}",summary.lines().skip(1).collect::<Vec<_>>().join("\n"));
        let backend=crate::imports::load_import_program(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let object=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(code)=vm.send_bytecode_message(object,"lower:",vec![BytecodeValue::String(bytecode)]).unwrap()else{panic!("expected C");};
        assert!(code.starts_with("#define _POSIX_C_SOURCE"),"{code}");
        let code=code.replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)");
        let fixture=r#"
#include <assert.h>
static V text(const unsigned char *s,size_t n){V v=val(3,0);v.bytes=(unsigned char *)s;v.length=n;return v;}
int main(void){
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V roots[2]={0};Frame q={0};enter(&q,roots);q.arity=2;
 const unsigned char *samples[]={(unsigned char *)"",(unsigned char *)"a",(unsigned char *)"a\n",(unsigned char *)"\na\n",(unsigned char *)"a\nb",(unsigned char *)"a\r\n",(unsigned char *)"a\rb\n",(unsigned char *)"\0\n",(unsigned char *)"雪\n",(unsigned char *)"a\nb\n",(unsigned char *)"a\n\n",(unsigned char *)"é"};
 size_t sizes[]={0,1,2,3,3,3,4,2,4,4,3,2};
 for(unsigned i=0;i<12;++i)for(unsigned j=0;j<12;++j){roots[0]=text(samples[i],sizes[i]);roots[1]=text(samples[j],sizes[j]);assert(f0(roots,2).number==f1(roots,2).number);}
 unsigned char *entries=malloc(65536);assert(entries);size_t length=0;
 for(unsigned i=0;i<4096;++i)length+=(size_t)sprintf((char *)entries+length,"local_%u\n",i);
 roots[0]=text((unsigned char *)"warmup",6);roots[1]=text(entries,length);(void)f0(roots,2);(void)f1(roots,2);
 uint64_t costs[2];
 for(unsigned method=0;method<2;++method){uint64_t before=steps;
  for(unsigned i=0;i<192;++i){const char *name=i%3==0?"local_0":i%3==1?"local_4095":"missing";roots[0]=text((const unsigned char *)name,strlen(name));roots[1]=text(entries,length);V result=method?f1(roots,2):f0(roots,2);assert(result.number==(i%3!=2));}
  costs[method]=steps-before;
 }
 printf("%" PRIu64 " %" PRIu64 "\n",costs[0],costs[1]);free(entries);return 0;
}
"#;
        let dir=env::temp_dir().join(format!("oxide-name-view-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&dir).unwrap();
        for sanitized in [false,true] {
            let path=dir.join("test.c");let binary=dir.join("test");fs::write(&path,format!("{code}\n{fixture}")).unwrap();
            let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized {"-O1"}else{"-O2"}]);if sanitized {cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
            let built=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(built.status.success(),"{}",String::from_utf8_lossy(&built.stderr));
            let result=std::process::Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap();
            assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stderr));assert!(result.stderr.is_empty());
            let costs=String::from_utf8(result.stdout).unwrap().split_whitespace().map(|s|s.parse::<u64>().unwrap()).collect::<Vec<_>>();assert_eq!(costs.len(),2);assert!(costs[0]<costs[1],"native name lookup costs: {costs:?}");
            eprintln!("name view native sanitized={sanitized} candidate={} previous={}",costs[0],costs[1]);
        }
        fs::remove_dir_all(dir).unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn function_return_lookup_skips_to_declarations_without_changing_results() {
    let source = include_str!("../../../compiler/ooxc.oox");
    let start = source.find("    msg functionReturnTypeFor tokens:").unwrap();
    let end = start + source[start..].find("\n    msg functionParameterTypesFor ").unwrap();
    let method = &source[start..end];
    let needle = "            [signatureCursor advanceUntil: \"fn\"];\n";
    assert_eq!(method.matches(needle).count(), 1);
    let reference = format!("{}{}{}", &source[..start], method.replace(needle, ""), &source[end..]);
    let mut vms = [reference.as_str(), source].map(|text| BytecodeVm::parse(&compiler_bytecode_summary(&Parser::new(text).unwrap().parse_program().unwrap()), HashMap::new()).unwrap());
    let objects = vms.iter_mut().map(|vm| vm.construct_bytecode_object("OxCompiler", vec![BytecodeValue::String("oox-ir".into())]).unwrap()).collect::<Vec<_>>();
    for tokens in ["", "fn", "fn\nident a", "ident fn\nfn\nident a\nlparen\nrparen\nlbrace\n", "fn\nident a\nlparen\nrparen\narrow\nident String\nlbrace\n", "fn\nident a\nlparen\nrparen\nlbrace\nfn\nident a\nlparen\nrparen\narrow\nident Bool\nlbrace\n", "junk\nfn\nident 雪\nlparen\nrparen\narrow\nident Number\nlbrace\n"] {
        for name in ["", "a", "雪", "missing", "a\nfn"] {
            let mut results = Vec::new();
            for side in 0..2 {
                vms[side].instruction_steps = 0;
                vms[side].execution_started_at = Instant::now();
                results.push(vms[side].send_bytecode_message(objects[side].clone(), "functionReturnTypeFor:name:", vec![BytecodeValue::String(tokens.into()), BytecodeValue::String(name.into())]).unwrap());
            }
            assert_eq!(results[0], results[1], "tokens={tokens:?} name={name:?}");
        }
    }
}
