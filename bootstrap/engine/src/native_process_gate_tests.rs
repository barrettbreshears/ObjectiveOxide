use super::*;

const APPLICATION: &str = r#"
fn main() {
    let arguments = Json.array();
    let result = Process.runText("child", arguments, "work", 1000, 4096);
    println([result number: "exitCode"]);
    println([result number: "signal"]);
    println([result bool: "timedOut"]);
    println([result number: "cancelledSignal"]);
    if String.isEmpty([result string: "stdout"]) {} else { Runtime.fail("unexpected child output"); }
    if String.isEmpty([result string: "stderr"]) {} else { Runtime.fail("unexpected child diagnostics"); }
}
"#;

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = env::temp_dir().join(format!(
            "oxide-process-gate-{:032x}",
            rand::random::<u128>()
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&path).unwrap();
        fs::create_dir(path.join("work")).unwrap();
        fs::write(path.join("work/sentinel"), b"owned working directory").unwrap();
        Self(path)
    }

    fn child(&self) -> PathBuf {
        let source = self.0.join("child.c");
        fs::write(
            &source,
            r#"
#define _POSIX_C_SOURCE 200809L
#ifdef __APPLE__
#define _DARWIN_C_SOURCE 1
#endif
#include <dirent.h>
#include <fcntl.h>
#include <stdlib.h>
#include <unistd.h>
extern char **environ;
int main(void){
    if(environ&&environ[0])return 41;
    if(getpgrp()!=getpid())return 42;
    if(access("sentinel",F_OK))return 43;
#ifdef __APPLE__
    DIR *handles=opendir("/dev/fd");
#else
    DIR *handles=opendir("/proc/self/fd");
#endif
    if(!handles)return 44;
    int listing=dirfd(handles);struct dirent *entry;
    while((entry=readdir(handles))){
        char *end;long fd=strtol(entry->d_name,&end,10);
        if(end!=entry->d_name&&!*end&&fd>2&&fd!=listing)return 45;
    }
    if(closedir(handles))return 46;
    int marker=open("executed",O_WRONLY|O_CREAT|O_APPEND,0600);
    if(marker<0)return 47;
    if(write(marker,"x",1)!=1)return 48;
    return close(marker)?49:0;
}
"#,
        )
        .unwrap();
        let binary = self.0.join("child");
        build(&source, &binary, false);
        binary
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn lower(directory: &Path) -> String {
    let program = Parser::new(APPLICATION).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let path = directory.join("fixture.oox");
    fs::write(&path, APPLICATION).unwrap();
    let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox"))
        .unwrap()
        .parse_program()
        .unwrap();
    let mut runtime = Runtime::with_options(
        &compiler,
        RuntimeOptions {
            settings: HashMap::from([
                ("compiler.input".into(), path.to_string_lossy().into_owned()),
                ("compiler.mode".into(), "bytecode-value".into()),
            ]),
            ..RuntimeOptions::default()
        }
        .for_compiler_invocation(),
    );
    let Value::String(artifact) = runtime.run_main().unwrap() else {
        panic!("expected language compiler bytecode")
    };
    assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
    let receiver = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
    let BytecodeValue::String(generated) = vm
        .send_bytecode_message(receiver, "lower:", vec![BytecodeValue::String(artifact)])
        .unwrap()
    else {
        panic!("expected native C")
    };
    assert!(
        generated.starts_with("#define _POSIX_C_SOURCE"),
        "{generated}"
    );
    generated
}

fn build(source: &Path, binary: &Path, sanitized: bool) {
    let mut command = Command::new("cc");
    command.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
    if sanitized {
        command.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all"]);
    }
    let output = command.arg(source).arg("-o").arg(binary).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn replace_once(source: &str, before: &str, after: &str) -> String {
    assert_eq!(
        source.matches(before).count(),
        1,
        "missing or ambiguous anchor: {before}"
    );
    source.replacen(before, after, 1)
}

fn with_cleanup_probe(source: &str) -> String {
    let mut source = replace_once(
        source,
        "int main(int argc,char **argv){",
        "int generated_main(int argc,char **argv){",
    );
    source.push_str(
        r#"
const char *__asan_default_options(void){return "symbolize=0";}
#ifndef GATE_TEST_EXTRA_CHECK
#define GATE_TEST_EXTRA_CHECK() ((void)0)
#endif
static void gate_test_reaped(void){
    GATE_TEST_EXTRA_CHECK();
    if(process_gate[0]!=-1||process_gate[1]!=-1){fputs("gate-test: barrier descriptor not closed\n",stderr);_Exit(96);}
    int status;errno=0;
    if(waitpid(-1,&status,WNOHANG)!=-1||errno!=ECHILD){
        fputs("gate-test: child not reaped\n",stderr);_Exit(97);
    }
}
int main(int argc,char **argv){
    struct sigaction initial={0};initial.sa_handler=SIG_DFL;sigemptyset(&initial.sa_mask);
    if(sigaction(SIGINT,&initial,NULL)||sigaction(SIGTERM,&initial,NULL)||sigaction(SIGPIPE,&initial,NULL))return 98;
    if(atexit(gate_test_reaped))return 99;
    return generated_main(argc,argv);
}
"#,
    );
    source
}

#[derive(Clone, Copy)]
enum Expected {
    Output(&'static str),
    Either(&'static str, &'static str),
    Failure(&'static str),
}

#[cfg(unix)]
fn run_case(
    fixture: &Fixture,
    child: &Path,
    label: &str,
    source: &str,
    sanitized: bool,
    expected: Expected,
    executed: bool,
) {
    use std::os::unix::process::ExitStatusExt;
    let marker = fixture.0.join("work/executed");
    for path in [&marker, &fixture.0.join("waiting")] {
        if path.exists() {
            fs::remove_file(path).unwrap();
        }
    }
    let name = format!("{label}-{}", if sanitized { "sanitized" } else { "normal" });
    let path = fixture.0.join(format!("{name}.c"));
    fs::write(&path, with_cleanup_probe(source)).unwrap();
    let binary = fixture.0.join(&name);
    build(&path, &binary, sanitized);
    let out_path = fixture.0.join(format!("{name}.stdout"));
    let err_path = fixture.0.join(format!("{name}.stderr"));
    let mut process = Command::new(binary)
        .current_dir(&fixture.0)
        .env_clear()
        .args(["--execute", "child"])
        .arg(child)
        .args(["--process-directory", "work"])
        .arg(fixture.0.join("work"))
        .stdout(fs::File::create(&out_path).unwrap())
        .stderr(fs::File::create(&err_path).unwrap())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        if let Some(status) = process.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            // Let production cleanup kill/reap its own held child before falling
            // back to killing the fixture process. This is a test watchdog only.
            unsafe { libc::kill(process.id() as libc::pid_t, libc::SIGTERM) };
            let cleanup_deadline = Instant::now() + Duration::from_secs(2);
            while process.try_wait().unwrap().is_none() && Instant::now() < cleanup_deadline {
                thread::sleep(Duration::from_millis(10));
            }
            let _ = process.kill();
            let _ = process.wait();
            panic!("{name}: process fixture exceeded watchdog");
        }
        thread::sleep(Duration::from_millis(5));
    };
    let stdout = fs::read(&out_path).unwrap();
    let stderr = fs::read_to_string(&err_path).unwrap();
    assert_eq!(status.signal(), None, "{name}: {stderr}");
    match expected {
        Expected::Output(expected) => {
            assert!(status.success(), "{name}: {stderr}");
            assert_eq!(stdout, expected.as_bytes(), "{name}");
            assert!(stderr.is_empty(), "{name}: {stderr}");
        }
        Expected::Either(first, second) => {
            assert!(status.success(), "{name}: {stderr}");
            assert!(
                stdout == first.as_bytes() || stdout == second.as_bytes(),
                "{name}: {stdout:?}"
            );
            assert!(stderr.is_empty(), "{name}: {stderr}");
        }
        Expected::Failure(expected) => {
            assert_eq!(status.code(), Some(1), "{name}: {stderr}");
            assert!(stdout.is_empty(), "{name}: {stdout:?}");
            assert_eq!(stderr, format!("native-error: {expected}\n"), "{name}");
        }
    }
    if executed {
        assert_eq!(fs::read(marker).unwrap(), b"x", "{name}");
    } else {
        assert!(!marker.exists(), "{name}: child executed without release");
    }
    eprintln!("process-gate case={label} sanitized={sanitized} passed");
}

#[test]
#[cfg(unix)]
fn native_process_fork_time_consumes_original_deadline_before_release() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let fixture = Fixture::new();
        let child = fixture.child();
        let generated = lower(&fixture.0);
        let signature = "static V process_run_text_impl(";
        let shim = r#"
static pid_t gate_test_late_fork(void){
    pid_t child=fork();
    if(child>0){
        struct timespec delay={1,100000000};
        while(nanosleep(&delay,&delay)<0&&errno==EINTR){}
    }
    return child;
}
"#;
        let delayed = replace_once(&generated, signature, &format!("{shim}{signature}"));
        let delayed = replace_once(&delayed,
            "pid_t child=fork();if(child<0)",
            "pid_t child=gate_test_late_fork();if(child<0)");
        // APPLICATION still requests 1000 ms. Delaying the parent's fork return
        // beyond that deadline must never release the child to execute, even
        // though fork itself cannot be interrupted by the provider watchdog.
        for sanitized in [false, true] {
            run_case(&fixture, &child, "fork-consumes-deadline", &delayed, sanitized,
                Expected::Either("0\n9\ntrue\n0\n", "126\n0\ntrue\n0\n"), false);
        }
    }).unwrap().join().unwrap();
}

#[test]
#[cfg(unix)]
fn native_process_gate_orders_release_and_preserves_refusal_cleanup() {
    thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let fixture = Fixture::new();
            let child = fixture.child();
            let generated = lower(&fixture.0);
            assert!(generated.contains("if(!process_gate_wait())_exit(126);"));
            let parent = "static int process_parent_group(pid_t child){return !setpgid(child,child)||getpgid(child)==child;}";
            let entered = "static int process_gate_wait(void){";
            let announce = r#"static int process_gate_wait(void){
 int fixture_marker=open("waiting",O_WRONLY|O_CREAT|O_TRUNC,0600);
 if(fixture_marker<0||close(fixture_marker))_exit(92);
"#;
            let wait_for_child = r#"
 for(unsigned i=0;access("waiting",F_OK)&&i<100;i++){struct timespec delay={0,1000000};nanosleep(&delay,NULL);}
 if(access("waiting",F_OK))die("fixture child did not reach barrier");
"#;
            let delayed = replace_once(&generated, entered, announce);
            let delayed = replace_once(
                &delayed,
                parent,
                &format!(r#"static int process_parent_group(pid_t child){{
{wait_for_child}
 struct timespec delay={{0,25000000}};nanosleep(&delay,NULL);
 siginfo_t observed={{0}};
 if(waitid(P_PID,(id_t)child,&observed,WEXITED|WNOWAIT|WNOHANG)||observed.si_pid||!access("work/executed",F_OK))die("fixture child escaped barrier");
 return !setpgid(child,child)||getpgid(child)==child;
}}"#),
            );
            let wrong = replace_once(&generated, "unsigned char token='G';int flags=0;", "unsigned char token='X';int flags=0;");
            let release_start = generated.find("static int process_gate_release(uint64_t start,int64_t ms){").unwrap();
            let release_end = generated[release_start..].find("static uint64_t process_nanos(void)").unwrap() + release_start;
            let mut missing = generated.clone();
            missing.replace_range(release_start..release_end, "static int process_gate_release(uint64_t start,int64_t ms){int closed=close(process_gate[0]);process_gate[0]=-1;return !closed;}\n");
            let unverified = replace_once(&generated, parent, "static int gate_test_setpgid(pid_t p,pid_t g){(void)p;(void)g;errno=EPERM;return -1;}\nstatic pid_t gate_test_getpgid(pid_t child){return child+1;}\nstatic int process_parent_group(pid_t child){return !gate_test_setpgid(child,child)||gate_test_getpgid(child)==child;}");
            let unavailable = unverified.replace("return child+1;", "(void)child;errno=ESRCH;return -1;");
            let cancelled = replace_once(&generated, "process_pid=(sig_atomic_t)child;", "process_pid=(sig_atomic_t)child;raise(SIGTERM);");
            let cancel_during = replace_once(&generated, parent, "static int process_parent_group(pid_t child){(void)child;raise(SIGTERM);errno=EPERM;return 0;}");
            let cancel_after = replace_once(&generated, parent, "static int process_parent_group(pid_t child){int result=!setpgid(child,child)||getpgid(child)==child;raise(SIGTERM);return result;}");
            let expired = replace_once(&generated, "process_pid=(sig_atomic_t)child;", "process_pid=(sig_atomic_t)child;{struct timespec delay={1,100000000};nanosleep(&delay,NULL);}");
            let expired_after = replace_once(&generated, parent, "static int process_parent_group(pid_t child){int result=!setpgid(child,child)||getpgid(child)==child;struct timespec delay={1,100000000};nanosleep(&delay,NULL);return result;}");
            let early_close = replace_once(&generated, entered, r#"static int process_gate_wait(void){
 close(process_gate[0]);close(process_gate[1]);process_gate[0]=process_gate[1]=-1;
 int fixture_marker=open("waiting",O_WRONLY|O_CREAT|O_TRUNC,0600);if(fixture_marker<0||close(fixture_marker))_exit(92);
 for(;;)pause();
"#);
            let early_close = replace_once(&early_close, parent, &format!("static int process_parent_group(pid_t child){{{wait_for_child}return !setpgid(child,child)||getpgid(child)==child;}}"));
            let denied = replace_once(&unavailable, "errno=EPERM;return -1;", "errno=EACCES;return -1;");
            let vanished = replace_once(&unavailable, "errno=EPERM;return -1;", "errno=ESRCH;return -1;");
            let release = "static int process_gate_release(uint64_t start,int64_t ms){";
            let send = "sent=send(process_gate[0],&token,1,flags);";
            let cancel_send = replace_once(&generated, release, &format!(r#"
static unsigned gate_test_sends;
static ssize_t gate_test_send(int fd,const void *bytes,size_t size,int flags){{
 (void)fd;(void)bytes;(void)size;(void)flags;++gate_test_sends;
 raise(SIGTERM);errno=EINTR;return -1;
}}
#define GATE_TEST_EXTRA_CHECK() do{{if(gate_test_sends!=1)_Exit(95);}}while(0)
{release}"#));
            let cancel_send = replace_once(&cancel_send, send, "sent=gate_test_send(process_gate[0],&token,1,flags);");
            let expire_send = replace_once(&generated, release, &format!(r#"
static unsigned gate_test_sends;
static uint64_t gate_test_clock_offset;
static ssize_t gate_test_send(int fd,const void *bytes,size_t size,int flags){{
 (void)fd;(void)bytes;(void)size;(void)flags;
 if(++gate_test_sends==3)gate_test_clock_offset=UINT64_C(1000000000);
 errno=EINTR;return -1;
}}
#define GATE_TEST_EXTRA_CHECK() do{{if(gate_test_sends!=3)_Exit(95);}}while(0)
{release}"#));
            let expire_send = replace_once(&expire_send, send, "sent=gate_test_send(process_gate[0],&token,1,flags);");
            // Advance the observed monotonic time after three interrupted attempts;
            // retain the original 1000ms deadline and every production retry tick.
            let expire_send = replace_once(&expire_send,
                "return (uint64_t)t.tv_sec*1000000000+(uint64_t)t.tv_nsec;",
                "return (uint64_t)t.tv_sec*1000000000+(uint64_t)t.tv_nsec+gate_test_clock_offset;");
            let cases = [
                ("parent-eacces-unavailable", denied, Expected::Failure("process group setup failed"), false),
                ("parent-esrch-unavailable", vanished, Expected::Failure("process group setup failed"), false),
                ("release-eintr-cancel", cancel_send, Expected::Output("0\n9\nfalse\n15\n"), false),
                // At expiry the parent closes the barrier before killing the child.
                // Either explicit EOF refusal (126) or SIGKILL is legitimate; both
                // require timedOut=true, no execution marker, and complete reaping.
                ("release-eintr-deadline", expire_send, Expected::Either("0\n9\ntrue\n0\n", "126\n0\ntrue\n0\n"), false),
                ("normal", generated, Expected::Output("0\n0\nfalse\n0\n"), true),
                ("parent-delay", delayed, Expected::Output("0\n0\nfalse\n0\n"), true),
                ("wrong-token", wrong, Expected::Output("126\n0\nfalse\n0\n"), false),
                ("missing-token", missing, Expected::Output("126\n0\nfalse\n0\n"), false),
                ("parent-unverified", unverified, Expected::Failure("process group setup failed"), false),
                ("parent-unavailable", unavailable, Expected::Failure("process group setup failed"), false),
                ("cancel-before-group", cancelled, Expected::Output("0\n9\nfalse\n15\n"), false),
                ("cancel-during-group", cancel_during, Expected::Output("0\n9\nfalse\n15\n"), false),
                ("cancel-after-group", cancel_after, Expected::Output("0\n9\nfalse\n15\n"), false),
                ("deadline-before-group", expired, Expected::Output("0\n9\ntrue\n0\n"), false),
                ("deadline-after-group", expired_after, Expected::Output("0\n9\ntrue\n0\n"), false),
                ("closed-release-peer", early_close, Expected::Failure("process barrier release failed"), false),
            ];
            for sanitized in [false, true] {
                for (label, source, expected, executed) in &cases {
                    run_case(&fixture, &child, label, source, sanitized, *expected, *executed);
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
#[cfg(unix)]
fn native_process_stop_preserves_errno_and_chains_prior_handlers() {
    thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let fixture = Fixture::new();
            let generated = lower(&fixture.0);
            // This shim only records calls and changes errno. No signal is ever
            // sent to the fabricated positive PID used by this isolated probe.
            let generated = replace_once(
                &generated,
                "static void process_kill(pid_t child){kill(-child,SIGKILL);kill(child,SIGKILL);}",
                "static unsigned gate_test_kills;static void process_kill(pid_t child){if(child!=1234)_Exit(91);++gate_test_kills;errno=ESRCH;}",
            );
            let mut generated = replace_once(
                &generated,
                "int main(int argc,char **argv){",
                "int generated_main(int argc,char **argv){",
            );
            generated.push_str(r#"
#include <assert.h>
const char *__asan_default_options(void){return "symbolize=0";}
static unsigned gate_test_ints,gate_test_terms;
static void gate_test_prior_int(int n){assert(n==SIGINT);++gate_test_ints;errno=EIO;}
static void gate_test_prior_term(int n){assert(n==SIGTERM);++gate_test_terms;errno=EACCES;}
int main(void){
 unsigned cases=0;
 for(unsigned owned=0;owned<2;++owned)for(unsigned kind=0;kind<4;++kind)for(unsigned term=0;term<2;++term){
  int n=term?SIGTERM:SIGINT;
  process_pid=owned?1234:0;process_cancelled=0;
  gate_test_kills=gate_test_ints=gate_test_terms=0;
  process_previous_int=(struct sigaction){0};process_previous_term=(struct sigaction){0};
  if(kind==0){process_previous_int.sa_handler=SIG_DFL;process_previous_term.sa_handler=SIG_DFL;}
  if(kind==1){process_previous_int.sa_handler=SIG_IGN;process_previous_term.sa_handler=SIG_IGN;}
  if(kind==2){process_previous_int.sa_handler=process_stop;process_previous_term.sa_handler=process_stop;}
  if(kind==3){process_previous_int.sa_handler=gate_test_prior_int;process_previous_term.sa_handler=gate_test_prior_term;}
  void (*previous_int)(int)=process_previous_int.sa_handler;
  void (*previous_term)(int)=process_previous_term.sa_handler;
  errno=E2BIG;process_stop(n);
  assert(errno==E2BIG);
  assert(process_cancelled==n);
  assert(process_pid==(owned?1234:0));
  assert(gate_test_kills==owned);
  assert(gate_test_ints==(kind==3&&!term));
  assert(gate_test_terms==(kind==3&&term));
  assert(process_previous_int.sa_handler==previous_int);
  assert(process_previous_term.sa_handler==previous_term);
  ++cases;
 }
 process_pid=0;
 int status;errno=0;assert(waitpid(-1,&status,WNOHANG)==-1&&errno==ECHILD);
 assert(cases==16);puts("process-stop errno cases=16");return 0;
}
"#);
            let path = fixture.0.join("handler.c");
            fs::write(&path, generated).unwrap();
            for sanitized in [false, true] {
                let binary = fixture.0.join(if sanitized {
                    "handler-sanitized"
                } else {
                    "handler-normal"
                });
                build(&path, &binary, sanitized);
                let output = Command::new(&binary)
                    .current_dir(&fixture.0)
                    .env_clear()
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "sanitized={sanitized}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                assert!(output.stderr.is_empty(), "{output:?}");
                assert_eq!(output.stdout, b"process-stop errno cases=16\n");
                eprintln!("process-stop errno sanitized={sanitized} cases=16 passed");
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
#[cfg(unix)]
fn native_process_refuses_unsupported_child_reapers_before_fork() {
    thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let fixture = Fixture::new();
            let child = fixture.child();
            let generated = lower(&fixture.0);
            // Never create a child with unsupported SIGCHLD settings. If the
            // preflight is missing, this stub records the attempt and fails safely.
            let generated = replace_once(
                &generated,
                "static V process_run_text_impl(V executable,V arguments,V directory,V deadline,V limit,int source_fd,V source_key){",
                r#"static pid_t gate_test_fork(void){
 int marker=open("fork-attempted",O_WRONLY|O_CREAT|O_TRUNC,0600);
 if(marker<0||close(marker))_Exit(92);
 errno=EAGAIN;return -1;
}
static V process_run_text_impl(V executable,V arguments,V directory,V deadline,V limit,int source_fd,V source_key){"#,
            );
            let generated = replace_once(
                &generated,
                "pid_t child=fork();",
                "pid_t child=gate_test_fork();",
            );
            let generated = replace_once(
                &generated,
                "int main(int argc,char **argv){",
                "int generated_main(int argc,char **argv){",
            );
            use sha2::Digest;
            let mut failures = Vec::new();
            for (label, setup) in [
                ("ignored", "action.sa_handler=SIG_IGN;"),
                (
                    "no-cld-wait",
                    "action.sa_handler=SIG_DFL;action.sa_flags=SA_NOCLDWAIT;",
                ),
                ("custom", "action.sa_handler=gate_test_reaper;"),
            ] {
                let mut source = generated.clone();
                source.push_str(&format!(r#"
const char *__asan_default_options(void){{return "symbolize=0";}}
static struct sigaction gate_test_expected_reaper;
static void gate_test_reaper(int n){{(void)n;}}
static void gate_test_reaper_unchanged(void){{
 struct sigaction observed={{0}};
 if(sigaction(SIGCHLD,NULL,&observed)||observed.sa_handler!=gate_test_expected_reaper.sa_handler||
    ((observed.sa_flags^gate_test_expected_reaper.sa_flags)&SA_NOCLDWAIT))_Exit(93);
 int status;errno=0;
 if(waitpid(-1,&status,WNOHANG)!=-1||errno!=ECHILD)_Exit(94);
 // LeakSanitizer forks a child on Linux after user exit handlers. Restore
 // normal reaping only after verifying the native host left SIGCHLD intact.
 struct sigaction reset={{0}};reset.sa_handler=SIG_DFL;sigemptyset(&reset.sa_mask);
 if(sigaction(SIGCHLD,&reset,NULL))_Exit(98);
}}
int main(int argc,char **argv){{
 struct sigaction initial={{0}};initial.sa_handler=SIG_DFL;sigemptyset(&initial.sa_mask);
 if(sigaction(SIGINT,&initial,NULL)||sigaction(SIGTERM,&initial,NULL)||sigaction(SIGPIPE,&initial,NULL))return 97;
 struct sigaction action={{0}};sigemptyset(&action.sa_mask);{setup}
 if(sigaction(SIGCHLD,&action,NULL)||sigaction(SIGCHLD,NULL,&gate_test_expected_reaper))return 95;
 if(atexit(gate_test_reaper_unchanged))return 96;
 return generated_main(argc,argv);
}}
"#));
                for guarded in [false, true] {
                    let source = if guarded {
                        source.clone()
                    } else {
                        // Reconstruct only the previous missing-preflight behavior;
                        // the fork stub still guarantees no real child is created.
                        replace_once(&source,
                            " struct sigaction reaper={0};\n if(sigaction(SIGCHLD,NULL,&reaper)||reaper.sa_handler!=SIG_DFL||(reaper.sa_flags&SA_NOCLDWAIT))die(\"unsupported process child reaper\");\n",
                            "")
                    };
                    let source_hash = format!("{:x}", sha2::Sha256::digest(source.as_bytes()));
                    let path = fixture.0.join(format!("reaper-{label}-{guarded}.c"));
                    fs::write(&path, source).unwrap();
                for sanitized in [false, true] {
                    let marker = fixture.0.join("fork-attempted");
                    if marker.exists() {
                        fs::remove_file(&marker).unwrap();
                    }
                    let binary = fixture.0.join(format!("reaper-{label}-{guarded}-{sanitized}"));
                    build(&path, &binary, sanitized);
                    let output = Command::new(&binary)
                        .current_dir(&fixture.0)
                        .env_clear()
                        .args(["--execute", "child"])
                        .arg(&child)
                        .args(["--process-directory", "work"])
                        .arg(fixture.0.join("work"))
                        .output()
                        .unwrap();
                    let fork_attempted = marker.exists();
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    eprintln!("process-reaper case={label} guarded={guarded} sanitized={sanitized} source_sha256={source_hash} status={:?} fork_attempted={fork_attempted} stderr={stderr:?}", output.status.code());
                    let expected_error = if guarded { "native-error: unsupported process child reaper\n" } else { "native-error: process fork failed\n" };
                    if output.status.code() != Some(1)
                        || !output.stdout.is_empty()
                        || stderr != expected_error
                        || fork_attempted == guarded
                    {
                        failures.push(format!("{label} guarded={guarded} sanitized={sanitized}: {output:?}; fork_attempted={fork_attempted}"));
                    }
                    assert!(!fixture.0.join("work/executed").exists());
                }
                }
            }
            assert!(failures.is_empty(), "unsupported reapers were not refused before fork: {failures:#?}");
        })
        .unwrap()
        .join()
        .unwrap();
}
