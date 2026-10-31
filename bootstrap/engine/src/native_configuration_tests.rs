use super::*;

#[test]
fn native_configuration_set_preserves_authority_limits_and_owned_roots() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let directory = env::temp_dir().join(format!("oxide-native-config-{}-{}", std::process::id(), now_epoch_ms()));
        fs::create_dir(&directory).unwrap();
        let source = r#"fn main() {
            let mode = Config.get("mode");
            if String.equals(mode, "write") {
                Config.set("public", String.concat("man", "aged"));
                println(Config.get("public"));
                Config.set("fresh", "new"); println(Config.has("fresh"));
                Config.set("fresh", "replacement"); println(Config.get("fresh"));
                Config.set("empty", ""); println(String.isEmpty(Config.get("empty")));
                Config.set("雪\n\u0000", "unicode"); println(Config.get("雪\n\u0000"));
                Config.set("session", "public-prefix"); println(Config.get("session"));
            }
            if String.equals(mode, "reject") { Config.set(Config.get("key"), "replacement"); }
        }"#;
        let program = Parser::new(source).unwrap().parse_program().unwrap();
        typecheck_program(&program).unwrap();
        let expected = ["managed", "true", "replacement", "true", "unicode", "public-prefix"];
        let options = RuntimeOptions { settings: HashMap::from([("mode".into(), "write".into()), ("public".into(), "seed".into())]), ..RuntimeOptions::default() };
        let mut reference = Runtime::with_options(&program, options.clone()); reference.run_main().unwrap(); assert_eq!(reference.output, expected);
        let mut bytecode = BytecodeVm::parse_with_options(&compiler_bytecode_summary(&program), options).unwrap(); bytecode.call("main", vec![]).unwrap(); assert_eq!(bytecode.output, expected);
        let path = directory.join("fixture.oox"); fs::write(&path, source).unwrap();
        let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
        let mut runtime = Runtime::with_options(&compiler, RuntimeOptions { settings: HashMap::from([("compiler.input".into(), path.to_string_lossy().into_owned()), ("compiler.mode".into(), "bytecode-value".into())]), ..RuntimeOptions::default() }.for_compiler_invocation());
        let Value::String(artifact) = runtime.run_main().unwrap() else { panic!("bytecode required") };
        assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
        let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
        let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
        let native = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
        let BytecodeValue::String(c_source) = vm.send_bytecode_message(native.clone(), "lower:", vec![BytecodeValue::String(artifact.clone())]).unwrap() else { panic!("C required") };
        assert!(c_source.starts_with("#define _POSIX_C_SOURCE"), "{c_source}");
        let without_capability = artifact.lines().filter(|line| *line != "capability configuration").collect::<Vec<_>>().join("\n");
        let BytecodeValue::String(refused) = vm.send_bytecode_message(native.clone(), "lower:", vec![BytecodeValue::String(without_capability)]).unwrap() else { panic!("diagnostic required") };
        assert!(refused.contains("requires capability configuration"), "{refused}");
        let set_only = "oox-bytecode 1\nmodule configuration-authority\nentry main\nfn main\npush_string \"public\"\npush_string \"value\"\ncall Config.set 2\npop\nreturn_unit\nend\n";
        let BytecodeValue::String(refused) = vm.send_bytecode_message(native.clone(), "lower:", vec![BytecodeValue::String(set_only.into())]).unwrap() else { panic!("diagnostic required") };
        assert!(refused.contains("Config.set requires capability configuration"), "{refused}");
        let BytecodeValue::String(recovered) = vm.send_bytecode_message(native, "lower:", vec![BytecodeValue::String(artifact)]).unwrap() else { panic!("C required") };
        assert_eq!(recovered, c_source, "backend must recover after a refused capability");
        let secret = directory.join("credential"); fs::write(&secret, "private-fixture").unwrap();
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&secret, fs::Permissions::from_mode(0o600)).unwrap(); }
        for sanitized in [false, true] {
            let c_path = directory.join("fixture.c"); let executable = directory.join("fixture");
            let instrumented = c_source.replace("int main(int argc,char **argv)", "int generated_main(int argc,char **argv)");
            fs::write(&c_path, format!("{instrumented}\n{CONFIGURATION_FIXTURE}")).unwrap();
            let mut cc = std::process::Command::new("cc"); cc.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
            if sanitized { cc.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]); }
            let compiled = cc.arg(&c_path).arg("-o").arg(&executable).output().unwrap(); assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
            let run = |args: &[&str]| std::process::Command::new(&executable).env_clear().env("ASAN_OPTIONS", "symbolize=0").env("UBSAN_OPTIONS", "halt_on_error=1").args(args).output().unwrap();
            let output = run(&["--config", "mode", "write", "--config", "public", "seed"]); assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); assert!(output.stderr.is_empty()); assert_eq!(String::from_utf8(output.stdout).unwrap(), expected.join("\n") + "\n");
            for key in ["session.secret", "payment.webhook_secret", "payment.provider_secret", "server.admin_token", "custom", "session.ttl_ms", "csrf.ttl_ms", "payment.provider_api_url", "session.", "csrf.", "payment."] {
                let output = run(&["--config", "mode", "reject", "--config", "key", key, "--secret", "custom", secret.to_str().unwrap()]);
                let message = if ["session.secret", "payment.webhook_secret", "payment.provider_secret", "server.admin_token", "custom"].contains(&key) { "secret bindings cannot be changed through Config.set" } else { "trusted runtime policy cannot be changed through Config.set" };
                assert_eq!(output.status.code(), Some(1)); assert!(output.stdout.is_empty()); assert_eq!(String::from_utf8(output.stderr).unwrap(), format!("native-error: {message}\n"));
            }
            for mode in ["roots", "replace-at-capacity", "replace-byte-budget"] { let output = run(&[mode]); assert!(output.status.success(), "{mode}: {}", String::from_utf8_lossy(&output.stderr)); assert!(output.stderr.is_empty()); assert_eq!(output.stdout, b"configuration fixture passed\n"); }
            for (mode, message) in [("binding-limit", "configuration grant limit exceeded"), ("byte-limit", "configuration grant byte limit exceeded"), ("wrong-key", "expected String"), ("wrong-value", "expected String")] { let output = run(&[mode]); assert_eq!(output.status.code(), Some(1)); assert!(output.stdout.is_empty()); assert_eq!(String::from_utf8(output.stderr).unwrap(), format!("native-error: {message}\n")); }
            eprintln!("native Config.set sanitized={sanitized}: public parity, 11 protected writes, roots, replacement and limits pass");
        }
        fs::remove_dir_all(directory).unwrap();
    }).unwrap().join().unwrap();
}

const CONFIGURATION_FIXTURE: &str = r#"
#include <assert.h>
static V config_text(const char *s){V v=val(3,0);v.bytes=(unsigned char *)s;v.length=strlen(s);v.no_cr=1;return v;}
static V config_owned(const char *s){size_t n=strlen(s);unsigned char *p=reserve(n);memcpy(p,s,n);return span(p,n);}
static void config_same(V v,const char *s){assert(v.kind==3&&v.length==strlen(s)&&!memcmp(v.bytes,s,v.length));}
int main(int argc,char **argv){
 if(argc<2||!strcmp(argv[1],"--config"))return generated_main(argc,argv);
 assert(clock_gettime(CLOCK_MONOTONIC,&started)==0);instruction_limit=80000000;
 V roots[2]={0};Frame q={0};enter(&q,roots);q.arity=2;
 if(!strcmp(argv[1],"roots")){
  roots[0]=config_owned("managed-key");roots[1]=config_owned("managed-value");public_config_set(roots[0],roots[1]);roots[0]=roots[1]=val(0,0);
  for(unsigned round=0;round<32;++round){collect();config_same(public_config_get(config_text("managed-key"),0),"managed-value");assert(public_config_get(config_text("managed-key"),1).number==1);roots[0]=config_owned("garbage-string");roots[0]=val(0,0);}
  public_config_set(config_text("alias"),public_config_get(config_text("managed-key"),0));collect();config_same(public_config_get(config_text("alias"),0),"managed-value");
 }else if(!strcmp(argv[1],"binding-limit")||!strcmp(argv[1],"replace-at-capacity")){
  for(unsigned i=0;i<256;++i){char key[32];snprintf(key,sizeof(key),"key-%u",i);roots[0]=config_owned(key);public_config_set(roots[0],config_text("value"));roots[0]=val(0,0);}
  assert(config_count==256);public_config_set(config_text("key-0"),config_text("replacement"));assert(config_count==256);collect();config_same(public_config_get(config_text("key-0"),0),"replacement");
  if(!strcmp(argv[1],"binding-limit"))public_config_set(config_text("overflow"),config_text("value"));
 }else if(!strcmp(argv[1],"byte-limit")||!strcmp(argv[1],"replace-byte-budget")){
  unsigned char *p=reserve(8388607);memset(p,'x',8388607);roots[0]=span(p,8388607);public_config_set(config_text("k"),roots[0]);roots[0]=val(0,0);assert(config_bytes==8388608);collect();assert(public_config_get(config_text("k"),0).length==8388607);
  if(!strcmp(argv[1],"byte-limit"))public_config_set(config_text("x"),config_text(""));
  public_config_set(config_text("k"),config_text(""));assert(config_bytes==1);public_config_set(config_text("new"),config_text("value"));assert(config_bytes==9);collect();config_same(public_config_get(config_text("new"),0),"value");
 }else if(!strcmp(argv[1],"wrong-key")){public_config_set(val(1,1),config_text("v"));}
 else if(!strcmp(argv[1],"wrong-value")){public_config_set(config_text("k"),val(1,1));}
 else return 10;
 puts("configuration fixture passed");return 0;
}
"#;
