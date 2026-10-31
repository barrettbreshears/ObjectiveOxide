use super::*;

pub(super) fn without_live_sweep(code: &str) -> String {
    let changes: Vec<(String,String)>=serde_json::from_str(include_str!("native_gc_live_sweep_reference.json")).unwrap();
    let mut reference=code.to_owned();
    for(old,new)in changes.into_iter().rev(){assert_eq!(reference.matches(&new).count(),1,"{new}");reference=reference.replacen(&new,&old,1);}
    reference
}

#[test]
fn native_gc_live_sweep_preserves_slots_reuse_capacities_and_values() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let backend=crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm=BytecodeVm::parse(&compiler_bytecode_summary(&backend),HashMap::new()).unwrap();
        let backend=vm.construct_bytecode_object("NativeC",vec![]).unwrap();
        let BytecodeValue::String(current)=vm.send_bytecode_message(backend,"lower:",vec![BytecodeValue::String("oox-bytecode 1\nmodule gc\nentry main\nfn main\nreturn_unit\nend".into())]).unwrap()else{panic!("C expected")};
        assert!(current.starts_with("#define _POSIX_C_SOURCE"),"{current}");let reference=without_live_sweep(&current);
        let directory=env::temp_dir().join(format!("oxide-live-sweep-{}-{}",std::process::id(),now_epoch_ms()));fs::create_dir(&directory).unwrap();
        for sanitized in [false,true] {
            let mut results=Vec::new();
            for(bitmap,code)in[(false,&reference),(true,&current)]{
                let code=code.replace("static void collect(void){","static unsigned fixture_collections;static void collect(void){++fixture_collections;").replace("int main(int argc,char **argv)","int generated_main(int argc,char **argv)");
                let path=directory.join("test.c");let binary=directory.join("test");fs::write(&path,format!("{code}\n{}",super::native_gc_epoch_tests::GC_FIXTURE)).unwrap();
                let mut cc=std::process::Command::new("cc");cc.args(["-std=c11",if sanitized{"-O1"}else{"-O2"},"-DEPOCH_MODE"]);if bitmap{cc.arg("-DLIVE_SWEEP_MODE");}
                if sanitized{cc.args(["-fsanitize=address,undefined","-fno-sanitize-recover=all","-fno-omit-frame-pointer"]);}
                let output=cc.arg(&path).arg("-o").arg(&binary).output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
                let run=|mode:Option<&str>|{let mut c=std::process::Command::new(&binary);if let Some(mode)=mode{c.arg(mode);}c.env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").output().unwrap()};
                let output=run(None);assert!(output.status.success(),"bitmap={bitmap} {}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());
                let stdout=String::from_utf8(output.stdout).unwrap();let(state,steps)=stdout.trim_end().split_once('\n').unwrap();results.push((state.to_owned(),steps.strip_prefix("steps=").unwrap().parse::<u64>().unwrap()));
                for mode in ["buffer-sparse","json-sparse"]{let output=run(Some(mode));assert!(output.status.success(),"{mode}: {}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(output.stdout,b"sparse last=65536 reused=1\n");}
                for(mode,expected)in[("buffer-limit","buffer entry budget exceeded"),("json-limit","JSON entry budget exceeded")]{let output=run(Some(mode));assert_eq!(output.status.code(),Some(1));assert!(output.stdout.is_empty());assert_eq!(String::from_utf8(output.stderr).unwrap(),format!("native-error: {expected}\n"));}
            }
            assert_eq!(results[0].0,results[1].0);assert!(results[1].1+500000<results[0].1,"{results:?}");eprintln!("live sweep sanitized={sanitized} baseline={} current={} {}",results[0].1,results[1].1,results[1].0);
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}
