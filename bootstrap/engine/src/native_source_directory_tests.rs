use super::*;

#[test]
fn native_directory_commit_is_typed_and_refuses_host_fallback() {
    let program = Parser::new("fn main() { println(Directory.publishNew(\"stage\", \"destination\")); }").unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    assert!(Runtime::new(&program).run_main().unwrap_err().to_string().contains("Directory.publishNew requires native new-directory grants"));
    assert!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap_err().contains("Directory.publishNew requires native new-directory grants"));
    for source in ["fn main() { Directory.publishNew(); }", "fn main() { Directory.publishNew(\"stage\", 1); }"] {
        assert!(typecheck_program(&Parser::new(source).unwrap().parse_program().unwrap()).is_err());
    }
}

#[test]
#[cfg(unix)]
fn native_directory_commit_preserves_owned_trees_and_rejects_replacement() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        use std::os::unix::fs::MetadataExt;
        let fixture = Fixture::new();let directory = &fixture.0;
        let source = r#"fn main() {
            if Number.isPositive(Directory.createNew("stage")) {} else { Runtime.fail("stage creation failed"); }
            if Number.isPositive(Directory.createChild("stage", "nested")) {} else { Runtime.fail("child creation failed"); }
            let before = Directory.identity("stage");
            let result = Directory.publishNew("stage", "destination");println(result);
            if Number.isPositive(Number.add(result, 1)) {
                println(String.equals(before, Directory.identity("destination")));
                println(Directory.createChild("destination", "nested/after"));
                println(Directory.createChild("stage", "forbidden"));
                println(Directory.createNew("stage"));
                println(Directory.publishNew("stage", "destination"));
            }
        }"#;
        let c = lower(source, directory);
        let variants = [
            ("normal", c.clone(), b"1\ntrue\n1\n-1\n-1\n-1\n".as_slice(), false, true),
            ("rename-failure", c.replace("directory_commit_rename(a->parent,a->name,b->parent,b->name)", "(errno=EIO,-1)"), b"-1\n", true, false),
            ("precommit-sync", c.replace("if(fsync(a->fd)||directory_commit_rename", "if((errno=EIO,-1)||directory_commit_rename"), b"-1\n", true, false),
            ("postcommit-sync", c.replace("int source_sync=fsync(a->parent),target_sync=fsync(b->parent);", "int source_sync=(errno=EIO,-1),target_sync=fsync(b->parent);"), b"0\ntrue\n1\n-1\n-1\n-1\n", false, true),
            ("race", c.replace("return renameatx_np(source,name,target,destination,RENAME_EXCL);", "if(mkdirat(target,destination,0700))return -1;return renameatx_np(source,name,target,destination,RENAME_EXCL);").replace("return (int)syscall(SYS_renameat2,source,name,target,destination,1u);", "if(mkdirat(target,destination,0700))return -1;return (int)syscall(SYS_renameat2,source,name,target,destination,1u);"), b"-1\n", true, true),
            ("source-permissions", c.replace("struct stat held,named,occupied;", "if(fchmod(a->fd,0755))die(\"test chmod\");struct stat held,named,occupied;"), b"-1\n", true, false),
            ("source-swap", c.replace("struct stat held,named,occupied;", "if(renameat(a->parent,a->name,a->parent,\"saved\")||mkdirat(a->parent,a->name,0700))die(\"test swap\");struct stat held,named,occupied;"), b"-1\n", true, false),
        ];
        for sanitized in [false, true] {
            for (label, generated, expected, stage_present, destination_present) in &variants {
                assert!(label == &"normal" || generated != &c);
                let root = directory.join(format!("{label}-{sanitized}"));fs::create_dir(&root).unwrap();
                let stage = root.join("stage");let destination = root.join("destination");
                let path = root.join("program.c");fs::write(&path, generated).unwrap();let binary=root.join("program");build(&path,&binary,sanitized);
                let args=vec!["--directory-new".into(),"stage".into(),stage.to_string_lossy().into_owned(),"--directory-new".into(),"destination".into(),destination.to_string_lossy().into_owned()];
                run(&binary,&root,&args,Ok(expected));
                assert_eq!(stage.exists(),*stage_present,"{label}");assert_eq!(destination.exists(),*destination_present,"{label}");
                if *label=="normal" {assert!(destination.join("nested/after").is_dir());assert_eq!(fs::metadata(&destination).unwrap().mode()&0o7777,0o700);}
                if *label=="race" {assert!(stage.join("nested").is_dir());assert_eq!(fs::read_dir(&destination).unwrap().count(),0);}
                if *label=="source-swap" {assert!(root.join("saved/nested").is_dir());assert_eq!(fs::read_dir(&stage).unwrap().count(),0);}
                if *label=="normal" {
                    let held=fs::metadata(&destination).unwrap();fs::write(destination.join("sentinel"),"preserved").unwrap();
                    run(&binary,&root,&args,Err("new directory destination exists"));assert_eq!(fs::metadata(&destination).unwrap().ino(),held.ino());assert_eq!(fs::read(destination.join("sentinel")).unwrap(),b"preserved");assert!(!stage.exists());
                }
            }
        }
    }).unwrap().join().unwrap();
}

#[test]
fn native_exclusive_publication_is_typed_and_refuses_host_fallback() {
    let source = "fn main() { println(File.publishNewBytes(\"private-output\", Bytes.empty())); }";
    let program = Parser::new(source).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    assert!(Runtime::new(&program).run_main().unwrap_err().to_string().contains("File.publishNewBytes requires native output grants"));
    assert!(execute_bytecode_for_host(&compiler_bytecode_summary(&program)).unwrap_err().contains("File.publishNewBytes requires native output grants"));
    for source in ["fn main() { File.publishNewBytes(); }", "fn main() { File.publishNewBytes(1, Bytes.empty()); }", "fn main() { File.publishNewBytes(\"a\", \"text\"); }"] {
        let program = Parser::new(source).unwrap().parse_program().unwrap();
        assert!(typecheck_program(&program).is_err(), "{source}");
    }
}

#[test]
#[cfg(unix)]
fn native_exclusive_publication_preserves_targets_and_classifies_commit_faults() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let fixture = Fixture::new(); let directory = &fixture.0;
        let source = r#"fn unused() { File.publishExecutableBytes("other", Bytes.empty()); }
            fn main() { println(File.publishNewBytes("output", File.readBytes("input"))); }"#;
        let c = lower(source, directory);
        let input = directory.join("input.bin"); let output = directory.join("output.bin");
        let grants = vec!["--asset".into(), "input".into(), input.to_string_lossy().into_owned(), "--output".into(), "output".into(), output.to_string_lossy().into_owned()];
        let variants = [
            ("normal", c.clone(), b"1\n".as_slice(), true),
            ("link-failure", c.replace("linkat(output->fd,pub_name,output->fd,output->name,0)", "(errno=EIO,-1)"), b"-1\n", false),
            ("file-sync-failure", c.replace("if(fsync(pub_fd))", "if((errno=EIO,-1))"), b"-1\n", false),
            ("directory-sync-failure", c.replace("fsync(output->fd)?0:1", "(errno=EIO,-1)?0:1"), b"0\n", true),
            ("unlink-after-commit", c.replace("if(unlinkat(output->fd,pub_name,0))return val(1,0);", "if((errno=EIO,-1))return val(1,0);"), b"0\n", true),
            ("racing-creator", c.replace("if(exclusive){if(linkat(", "if(exclusive){int racer=openat(output->fd,output->name,O_WRONLY|O_CREAT|O_EXCL|O_NOFOLLOW,0600);if(racer<0||write(racer,\"raced\",5)!=5||close(racer))die(\"race fixture\");if(linkat("), b"-1\n", true),
        ];
        for sanitized in [false, true] {
            for (label, generated, expected, committed) in &variants {
                assert!(label == &"normal" || generated != &c, "fault was not injected: {label}");
                let path = directory.join(format!("{label}.c"));fs::write(&path, generated).unwrap();
                let binary = directory.join(format!("{label}-{sanitized}"));build(&path, &binary, sanitized);
                if output.exists() { fs::remove_file(&output).unwrap(); }
                fs::write(&input, "new").unwrap();run(&binary, directory, &grants, Ok(expected));
                assert_eq!(output.exists(), *committed, "{label}");
                if *committed {
                    assert_eq!(fs::read(&output).unwrap(), if *label == "racing-creator" {b"raced".as_slice()} else {b"new"});
                    assert_eq!(fs::metadata(&output).unwrap().mode() & 0o7777, 0o600);
                    assert_eq!(fs::metadata(&output).unwrap().nlink(), 1);
                }
                assert!(!fs::read_dir(directory).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with(".oox-publish-")));
                if *label != "normal" { continue; }
                let before = fs::metadata(&output).unwrap();
                fs::set_permissions(&output, fs::Permissions::from_mode(0o644)).unwrap();
                run(&binary, directory, &grants, Ok(b"-1\n"));
                assert_eq!(fs::read(&output).unwrap(), b"new");
                let after = fs::metadata(&output).unwrap();assert_eq!(after.ino(), before.ino());assert_eq!(after.mode() & 0o7777, 0o644);
                for bytes in [Vec::new(), (0..=255).collect::<Vec<u8>>(), vec![255; 8388608]] {
                    fs::remove_file(&output).unwrap();fs::write(&input, &bytes).unwrap();
                    run(&binary, directory, &grants, Ok(b"1\n"));assert_eq!(fs::read(&output).unwrap(), bytes);
                }
                let shared = directory.join("shared.bin");fs::write(&shared, "shared").unwrap();
                fs::remove_file(&output).unwrap();fs::hard_link(&shared, &output).unwrap();
                run(&binary, directory, &grants, Ok(b"-1\n"));assert_eq!(fs::read(&shared).unwrap(), b"shared");assert_eq!(fs::metadata(&shared).unwrap().nlink(), 2);
                fs::remove_file(&output).unwrap();fs::remove_file(&shared).unwrap();
                for (existing, alias) in [("Alias.bin", "alias.bin"), ("é.bin", "e\u{301}.bin")] {
                    let existing = directory.join(existing);let alias = directory.join(alias);fs::write(&existing, "original").unwrap();
                    if alias.exists() {
                        let mut aliased = grants.clone();*aliased.last_mut().unwrap() = alias.to_string_lossy().into_owned();
                        run(&binary, directory, &aliased, Ok(b"-1\n"));assert_eq!(fs::read(&existing).unwrap(), b"original");
                        eprintln!("exclusive publication alias preserved sanitized={sanitized} name={}", existing.file_name().unwrap().to_string_lossy());
                    }
                    fs::remove_file(existing).unwrap();
                }
                fs::write(&input, "new").unwrap();
                let mut wrong = grants.clone();wrong[4] = "other".into();
                run(&binary, directory, &wrong, Ok(b"-1\n"));assert!(!output.exists());
                let mut executable = grants.clone();executable[3] = "--output-executable".into();
                run(&binary, directory, &executable, Ok(b"-1\n"));assert!(!output.exists());
                let mut read_only = grants[..3].to_vec();read_only.extend(["--asset".into(), "output".into(), input.to_string_lossy().into_owned()]);
                run(&binary, directory, &read_only, Ok(b"-1\n"));assert!(!output.exists());
            }
            let repeated = lower("fn main() { let bytes = File.readBytes(\"input\"); println(File.publishNewBytes(\"output\", bytes)); println(File.publishNewBytes(\"output\", bytes)); }", directory);
            let repeated = repeated.replace("if(unlinkat(output->fd,pub_name,0))return val(1,0);", "if((errno=EIO,-1))return val(1,0);");
            let path = directory.join("repeated.c");fs::write(&path, repeated).unwrap();
            let binary = directory.join(format!("repeated-{sanitized}"));build(&path, &binary, sanitized);
            fs::remove_file(&output).unwrap();fs::write(&input, "new").unwrap();
            run(&binary, directory, &grants, Ok(b"0\n-1\n"));
            assert_eq!(fs::read(&output).unwrap(), b"new");assert_eq!(fs::metadata(&output).unwrap().nlink(), 1);
            assert!(!fs::read_dir(directory).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with(".oox-publish-")));
        }
    }).unwrap().join().unwrap();
}

const ARTIFACT_SOURCE: &str = r#"
fn unused() { File.publishBytes("output", Bytes.empty()); }
fn main() {
    let value = File.readArtifact("input");
    println(Bytes.length(Bytes.fromUtf8(value)));
    println(String.equals(value, File.readArtifact("input")));
}
"#;

#[test]
fn native_artifact_is_typed_and_refuses_host_filesystem_fallback() {
    let source = "fn main() { println(File.readArtifact(\"private-secret\")); }";
    let parsed = Parser::new(source).unwrap().parse_program().unwrap();
    typecheck_program(&parsed).unwrap();
    assert!(Runtime::new(&parsed).run_main().unwrap_err().to_string().contains("requires native artifact grants"));
    assert!(execute_bytecode_for_host(&compiler_bytecode_summary(&parsed)).unwrap_err().contains("requires native artifact grants"));
    for source in ["fn main() { File.readArtifact(); }", "fn main() { File.readArtifact(1); }", "fn main() { File.readArtifact(\"a\", \"b\"); }"] {
        let parsed = Parser::new(source).unwrap().parse_program().unwrap();
        assert!(typecheck_program(&parsed).is_err(), "{source}");
    }
}

#[test]
fn native_artifact_snapshots_have_explicit_bounded_read_only_authority() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let fixture = Fixture::new();
        let directory = &fixture.0;
        let c = lower(ARTIFACT_SOURCE, directory);
        let program = directory.join("artifact.c");
        fs::write(&program, &c).unwrap();
        let input = directory.join("private-secret");
        let empty = directory.join("empty");
        fs::write(&empty, "").unwrap();
        let link = directory.join("link");
        #[cfg(unix)] std::os::unix::fs::symlink(&input, &link).unwrap();
        let fifo = directory.join("fifo");
        assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
        let grant = |key: &str, path: &Path| vec!["--artifact".into(), key.into(), path.to_string_lossy().into_owned()];
        for sanitized in [false, true] {
            let binary = directory.join(if sanitized {"artifact-san"} else {"artifact"});
            build(&program, &binary, sanitized);
            fs::write(&input, "é雪\r\n\0").unwrap();
            run(&binary, directory, &grant("input", &input), Ok(b"8\ntrue\n"));
            run(&binary, directory, &grant("input", &empty), Ok(b"0\ntrue\n"));
            run(&binary, directory, &[], Err("filesystem capability requires grants"));
            run(&binary, directory, &["--source".into(), "input".into(), input.to_string_lossy().into_owned()], Err("artifact file not granted"));
            run(&binary, directory, &["--output".into(), "input".into(), input.to_string_lossy().into_owned()], Err("artifact file not granted"));
            assert_eq!(fs::read(&input).unwrap(), "é雪\r\n\0".as_bytes());
            run(&binary, directory, &grant("other", &input), Err("artifact file not granted"));
            run(&binary, directory, &grant("input", &link), Err("artifact grant open failed"));
            run(&binary, directory, &grant("input", &fifo), Err("artifact grant requires regular file"));
            run(&binary, directory, &grant("input", directory), Err("artifact grant requires regular file"));
            run(&binary, directory, &grant("input", &directory.join("missing")), Err("artifact grant open failed"));
            run(&binary, directory, &grant("../input", &empty), Err("unsafe source path"));
            run(&binary, directory, &grant(&"k".repeat(4097), &empty), Err("source path character limit exceeded"));
            let mut duplicate = grant("input", &input); duplicate.extend(grant("input", &empty));
            run(&binary, directory, &duplicate, Err("duplicate artifact grant"));
            let mut maximum = Vec::new();
            for key in ["input", "two", "three", "four"] { maximum.extend(grant(key, &input)); }
            fs::write(&input, vec![b'x'; 8388608]).unwrap();
            run(&binary, directory, &maximum, Ok(b"8388608\ntrue\n"));
            maximum.extend(grant("five", &empty));
            run(&binary, directory, &maximum, Err("artifact grant limit exceeded"));
            fs::OpenOptions::new().write(true).open(&input).unwrap().set_len(8388609).unwrap();
            run(&binary, directory, &grant("input", &input), Err("artifact grant byte limit exceeded"));
            fs::write(&input, [0xff]).unwrap();
            run(&binary, directory, &grant("input", &input), Err("invalid UTF-8 grant"));
        }
        // Artifact authority does not implicitly authorize the ordinary source API.
        let source_only = directory.join("source-only.c");
        fs::write(&source_only, c.replace("file_read_artifact(args[0])", "file_read(args[0])")).unwrap();
        let binary = directory.join("source-only"); build(&source_only, &binary, false);
        fs::write(&input, "snapshot").unwrap();
        run(&binary, directory, &grant("input", &input), Err("source file not granted"));
        println!("native artifact authority cases=35 variants=2 maximumSnapshotBytes=33554432");
    }).unwrap().join().unwrap();
}

#[test]
fn native_artifact_retains_snapshot_after_publication_and_refuses_observed_mutation() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let fixture = Fixture::new(); let directory = &fixture.0;
        let source = r#"fn main() {
            println(File.publishBytes("output", Bytes.fromUtf8("new")));
            println(File.readArtifact("input"));
        }"#;
        let program = directory.join("program.c"); fs::write(&program, lower(source, directory)).unwrap();
        let input = directory.join("private-secret");
        let mutation = directory.join("mutation.c");
        fs::write(&mutation, r#"
            #define _POSIX_C_SOURCE 200809L
            #define _DEFAULT_SOURCE 1
            #ifdef __APPLE__
            #define _DARWIN_C_SOURCE 1
            #endif
            #include <unistd.h>
            #include <sys/stat.h>
            static ssize_t artifact_test_read(int,void *,size_t);
            #define read artifact_test_read
            #define main generated_main
            #include "program.c"
            #undef main
            #undef read
            #include <assert.h>
            static int mutated;
            static ssize_t artifact_test_read(int fd,void *bytes,size_t count){
                ssize_t got=read(fd,bytes,count);
                if(got>0&&!mutated){struct stat st;assert(!fstat(fd,&st));assert(!fchmod(fd,(st.st_mode&0777)^0100));mutated=1;}
                return got;
            }
            int main(int argc,char **argv){return generated_main(argc,argv);}
        "#).unwrap();
        for sanitized in [false,true] {
            fs::write(&input, "snapshot").unwrap();
            let binary = directory.join(if sanitized {"snapshot-san"} else {"snapshot"}); build(&program,&binary,sanitized);
            let args = vec!["--artifact".into(),"input".into(),input.to_string_lossy().into_owned(),"--output".into(),"output".into(),input.to_string_lossy().into_owned()];
            run(&binary,directory,&args,Ok(b"1\nsnapshot\n"));
            assert_eq!(fs::read(&input).unwrap(), b"new");
            fs::write(&input,"private-secret").unwrap();
            let binary=directory.join(if sanitized {"mutation-san"} else {"mutation"}); build(&mutation,&binary,sanitized);
            run(&binary,directory,&args,Err("artifact grant changed while reading"));
            assert_eq!(fs::read(&input).unwrap(),b"private-secret");
        }
    }).unwrap().join().unwrap();
}

const SOURCE: &str = r#"
fn metadata() -> String { return Directory.snapshotIdentity("project"); }
fn main() {
    let count = Number.parse(Config.get("count"));
    let index = 0;
    while Number.isPositive(Number.subtract(count, index)) {
        let snapshot = Directory.captureSource("project", Config.get("path"));
        if String.equals(Config.get("mode"), "show") {
            println([snapshot string: "text"]);
            println([snapshot number: "bytes"]);
            println([snapshot string: "identity"]);
        }
        if String.equals(Config.get("mode"), "measure") {
            println([snapshot number: "bytes"]);
            println(Bytes.length(Bytes.fromUtf8([snapshot string: "text"])));
        }
        index = Number.add(index, 1);
    }
    println("done");
}
"#;

const TRANSFER_PARENT: &str = r#"
fn main() {
    let arguments = Json.array();
    let result = Json.object();
    if String.equals(Config.get("mode"), "plain") {
        result = Process.runText("child", arguments, "work", 1000, 4096);
    } else {
        if String.equals(Config.get("mode"), "overflow") {
            let index = 0;
            while Number.isPositive(Number.subtract(62, index)) {
                [arguments appendString: "x"];
                index = Number.add(index, 1);
            }
        }
        result = Process.runTextWithSourceDirectory("child", arguments, "work", 1000, 4096, "project", "forwarded");
    }
    println([result encode]);
}
"#;

#[test]
fn native_source_transfer_is_typed_and_has_no_host_spawn_fallback() {
    let parsed = Parser::new(TRANSFER_PARENT).unwrap().parse_program().unwrap();
    typecheck_program(&parsed).unwrap();
    let source = TRANSFER_PARENT.replace("Config.get(\"mode\")", "\"forward\"");
    let parsed = Parser::new(&source).unwrap().parse_program().unwrap();
    assert!(Runtime::new(&parsed).run_main().unwrap_err().to_string().contains("requires native process and source-directory grants"));
    assert!(execute_bytecode_for_host(&compiler_bytecode_summary(&parsed)).unwrap_err().contains("requires native process and source-directory grants"));
    for expression in [
        "Process.runTextWithSourceDirectory()",
        "Process.runTextWithSourceDirectory(\"child\", Json.array(), \"work\", 1000, 4096, \"root\")",
        "Process.runTextWithSourceDirectory(\"child\", Json.array(), \"work\", 1000, 4096, 1, \"root\")",
        "Process.runTextWithSourceDirectory(\"child\", Json.array(), \"work\", 1000, 4096, \"root\", false)",
    ] {
        let parsed = Parser::new(&format!("fn main() {{ {expression}; }}")).unwrap().parse_program().unwrap();
        assert!(typecheck_program(&parsed).is_err(), "{expression}");
    }
}

#[test]
#[cfg(unix)]
fn native_source_transfer_forwards_only_the_selected_bound_descriptor() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let fixture = Fixture::new(); let directory = &fixture.0;
        let root = directory.join("project"); let work = directory.join("work");
        fs::create_dir(&root).unwrap(); fs::create_dir(&work).unwrap();
        fs::write(root.join("source.oox"), "selected-é雪\0").unwrap();
        fs::write(work.join("source.oox"), "wrong working directory").unwrap();
        let metadata = fs::metadata(root.join("source.oox")).unwrap();
        use std::os::unix::fs::MetadataExt;
        let expected = format!("selected-é雪\0\n{}:{}\n", metadata.dev(), metadata.ino());
        let child_source = r#"fn main() { let snapshot = Directory.captureSource("forwarded", "source.oox"); println([snapshot string: "text"]); println([snapshot string: "identity"]); }"#;
        let child_c = directory.join("child-generated.c"); fs::write(&child_c, lower(child_source, directory)).unwrap();
        let child_probe = directory.join("child.c");
        fs::write(&child_probe, r#"
            #define _POSIX_C_SOURCE 200809L
            #define _DEFAULT_SOURCE 1
            #ifdef __APPLE__
            #define _DARWIN_C_SOURCE 1
            #endif
            #include <dirent.h>
            #define main generated_main
            #include "child-generated.c"
            #undef main
            const char *__asan_default_options(void){return "symbolize=0";}
            #include <assert.h>
            int main(int argc,char **argv){
                DIR *list=opendir("/dev/fd");
                #ifndef __APPLE__
                if(list)closedir(list);list=opendir("/proc/self/fd");
                #endif
                assert(list);int listing=dirfd(list),inherited=0;
                struct dirent *entry;
                while((entry=readdir(list))){char *end;long fd=strtol(entry->d_name,&end,10);if(end==entry->d_name||*end||fd<3||fd==listing)continue;struct stat st;assert(!fstat((int)fd,&st));assert(S_ISDIR(st.st_mode));assert(!(fcntl((int)fd,F_GETFD)&FD_CLOEXEC));inherited++;}
                assert(!closedir(list));assert(inherited==(argc>1?1:0));
                int result=generated_main(argc,argv);
                assert(source_directory_count==1);
                assert(fcntl((int)source_directories[0].value.number,F_GETFD)&FD_CLOEXEC);
                return result;
            }
        "#).unwrap();
        let initial_signals = |c: String| c.replace("int main(int argc,char **argv){", "int main(int argc,char **argv){struct sigaction initial={0};initial.sa_handler=SIG_DFL;sigemptyset(&initial.sa_mask);if(sigaction(SIGINT,&initial,NULL)||sigaction(SIGTERM,&initial,NULL))return 99;");
        let parent_c = directory.join("parent.c"); fs::write(&parent_c, initial_signals(lower(TRANSFER_PARENT,directory))).unwrap();
        let renamed_c=directory.join("renamed.c");
        fs::write(&renamed_c,r#"
            #define main generated_main
            #include "parent.c"
            #undef main
            #include <assert.h>
            int main(int argc,char **argv){
                struct sigaction initial={0};initial.sa_handler=SIG_DFL;sigemptyset(&initial.sa_mask);
                assert(!sigaction(SIGINT,&initial,NULL));assert(!sigaction(SIGTERM,&initial,NULL));
                assert(!clock_gettime(CLOCK_MONOTONIC,&started));process_required=1;host_init(argc,argv,1,1);
                V old=config_get(argument("test.root")),moved=config_get(argument("test.moved"));
                assert(!rename((char *)old.bytes,(char *)moved.bytes));assert(!mkdir((char *)old.bytes,0700));
                int root=open((char *)old.bytes,O_RDONLY|O_DIRECTORY|O_CLOEXEC);assert(root>=0);
                int decoy=openat(root,"source.oox",O_CREAT|O_WRONLY|O_EXCL|O_CLOEXEC,0600);assert(decoy>=0);
                assert(write(decoy,"replacement",11)==11);assert(!close(decoy));assert(!close(root));
                int project=grant_index(source_directories,source_directory_count,argument("project"));assert(project>=0);
                int original=(int)source_directories[project].value.number;
                if(original!=0){assert(dup2(original,0)==0);assert(!close(original));source_directories[project].value=val(1,0);}
                assert(!fcntl(0,F_SETFD,FD_CLOEXEC));
                V result=process_run_text_source_directory(argument("child"),new_json(9),argument("work"),val(1,1000),val(1,4096),argument("project"),argument("forwarded"));
                assert(source_directory_descriptor(argument("project"))==0);
                assert(fcntl(0,F_GETFD)&FD_CLOEXEC);
                assert(json_get(result,argument("exitCode"),1).number==0);
                assert(json_get(result,argument("stderr"),3).length==0);
                V out=json_get(result,argument("stdout"),3);assert(out.length>9&&!memcmp(out.bytes,"selected-",9));
                return 0;
            }
        "#).unwrap();
        for sanitized in [false,true] {
            let child=directory.join(if sanitized {"child-san"}else{"child"}); build(&child_probe,&child,sanitized);
            let parent=directory.join(if sanitized {"parent-san"}else{"parent"}); build(&parent_c,&parent,sanitized);
            let args=vec!["--source-directory".into(),"project".into(),root.to_string_lossy().into_owned(),"--source-directory".into(),"unrelated".into(),directory.to_string_lossy().into_owned(),"--execute".into(),"child".into(),child.to_string_lossy().into_owned(),"--process-directory".into(),"work".into(),work.to_string_lossy().into_owned()];
            for (mode,closed_stdin) in [("forward",false),("plain",false),("forward",true)] {
                let mut command=Command::new(&parent);
                command.current_dir(directory).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1").args(&args).args(["--config","mode",mode]);
                if closed_stdin {
                    use std::os::unix::process::CommandExt;
                    unsafe {command.pre_exec(|| {libc::close(0);Ok(())});}
                }
                let output=command.output().unwrap();
                assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr)); assert!(output.stderr.is_empty());
                let result: JsonValue=serde_json::from_slice(&output.stdout).unwrap();
                if mode=="forward" { assert_eq!(result["exitCode"],0);assert_eq!(result["stderr"],"");assert_eq!(result["stdout"],expected); }
                else { assert_eq!(result["exitCode"],1);assert_eq!(result["stdout"],"");assert_eq!(result["stderr"],"native-error: filesystem capability requires grants\n"); }
            }
            let mut overflow=args.clone();overflow.extend(["--config".into(),"mode".into(),"overflow".into()]);
            run(&parent,directory,&overflow,Err("invalid process argument or argument budget"));
            let renamed=directory.join(if sanitized {"renamed-san"}else{"renamed"});build(&renamed_c,&renamed,sanitized);
            let moved=directory.join("moved-project");
            let mut renamed_args=args.clone();renamed_args.extend(["--config".into(),"test.root".into(),root.to_string_lossy().into_owned(),"--config".into(),"test.moved".into(),moved.to_string_lossy().into_owned()]);
            run(&renamed,directory,&renamed_args,Ok(b""));
            fs::remove_dir_all(&root).unwrap();fs::rename(&moved,&root).unwrap();
            let source=TRANSFER_PARENT.replace("\"project\", \"forwarded\"", "\"absent\", \"forwarded\"");
            let missing_c=directory.join("missing.c");fs::write(&missing_c,initial_signals(lower(&source,directory))).unwrap();
            let missing_binary=directory.join(if sanitized {"missing-san"}else{"missing"});build(&missing_c,&missing_binary,sanitized);
            let mut missing_args=args.clone();missing_args.extend(["--config".into(),"mode".into(),"forward".into()]);
            run(&missing_binary,directory,&missing_args,Err("source directory key not granted"));
        }
    }).unwrap().join().unwrap();
}

#[test]
#[cfg(unix)]
fn native_source_transfer_refuses_descriptor_aliases_created_by_grant_parsing() {
    use std::os::unix::process::CommandExt;
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let fixture=Fixture::new();let directory=&fixture.0;
        fs::write(directory.join("source.oox"),"private-secret").unwrap();
        let source=directory.join("probe.c");fs::write(&source,lower("fn unused() { File.publishBytes(\"write-only\", Bytes.empty()); } fn main() { let source = Directory.captureSource(\"forwarded\", \"source.oox\"); println([source string: \"text\"]); }",directory)).unwrap();
        for sanitized in [false,true] {
            let binary=directory.join(if sanitized {"alias-san"}else{"alias"});build(&source,&binary,sanitized);
            for descriptor in ["3","2","-1","3x","2147483648"] {
                let mut command=Command::new(&binary);command.current_dir(directory).env_clear().env("ASAN_OPTIONS","symbolize=0").env("UBSAN_OPTIONS","halt_on_error=1");
                command.args(["--output","write-only",directory.join("output").to_str().unwrap(),"--source-directory-fd","forwarded",descriptor]);
                unsafe {command.pre_exec(|| {libc::close(3);Ok(())});}
                let output=command.output().unwrap();assert_eq!(output.status.code(),Some(1));assert!(output.stdout.is_empty());
                let error=String::from_utf8(output.stderr).unwrap();
                assert!(error.contains(if descriptor=="3" {"inherited source directory requires startup directory descriptor"}else{"invalid inherited source directory descriptor"}),"{error}");
                assert!(!error.contains(directory.to_str().unwrap()));
                assert!(!error.contains("private-secret"));
            }
        }
    }).unwrap().join().unwrap();
}

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = env::temp_dir().join(format!(
            "oxide-source-directory-{:032x}",
            rand::random::<u128>()
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn lower(source: &str, directory: &Path) -> String {
    let parsed = Parser::new(source).unwrap().parse_program().unwrap();
    typecheck_program(&parsed).unwrap();
    let input = directory.join("fixture.oox");
    fs::write(&input, source).unwrap();
    let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox"))
        .unwrap()
        .parse_program()
        .unwrap();
    let mut runtime = Runtime::with_options(
        &compiler,
        RuntimeOptions {
            settings: HashMap::from([
                (
                    "compiler.input".into(),
                    input.to_string_lossy().into_owned(),
                ),
                ("compiler.mode".into(), "bytecode-value".into()),
            ]),
            ..RuntimeOptions::default()
        }
        .for_compiler_invocation(),
    );
    let Value::String(artifact) = runtime.run_main().unwrap() else {
        panic!("expected bytecode")
    };
    assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
    assert!(artifact.contains("capability filesystem\n"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
    let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
    let receiver = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
    let BytecodeValue::String(rejected) = vm
        .send_bytecode_message(
            receiver.clone(),
            "lower:",
            vec![BytecodeValue::String(
                artifact.replace("capability filesystem\n", ""),
            )],
        )
        .unwrap()
    else {
        panic!("expected diagnostic")
    };
    assert!(
        rejected.contains("requires capability filesystem"),
        "{rejected}"
    );
    let BytecodeValue::String(c) = vm
        .send_bytecode_message(receiver, "lower:", vec![BytecodeValue::String(artifact)])
        .unwrap()
    else {
        panic!("expected C")
    };
    assert!(c.starts_with("#define _POSIX_C_SOURCE"), "{c}");
    c
}

fn build(source: &Path, binary: &Path, sanitized: bool) {
    let mut command = Command::new("cc");
    command.args(["-std=c11", if sanitized { "-O1" } else { "-O2" }]);
    if sanitized {
        command.args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all"]);
    }
    let result = command.arg(source).arg("-o").arg(binary).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn run(binary: &Path, directory: &Path, args: &[String], expected: Result<&[u8], &str>) {
    let result = Command::new(binary)
        .current_dir(directory)
        .env_clear()
        .env("ASAN_OPTIONS", "symbolize=0")
        .env("UBSAN_OPTIONS", "halt_on_error=1")
        .args(args)
        .output()
        .unwrap();
    match expected {
        Ok(stdout) => {
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert!(result.stderr.is_empty());
            assert_eq!(result.stdout, stdout);
        }
        Err(message) => {
            assert_eq!(result.status.code(), Some(1), "{result:?}");
            assert!(result.stdout.is_empty(), "{result:?}");
            let error = String::from_utf8(result.stderr).unwrap();
            assert!(error.contains(message), "{error}");
            assert!(!error.contains("private-secret"));
            assert!(
                !error.contains("AddressSanitizer") && !error.contains("runtime error:"),
                "{error}"
            );
        }
    }
}

#[test]
fn native_source_directory_is_typed_and_refuses_rust_provider_fallback() {
    let fixture = Fixture::new();
    let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox"))
        .unwrap()
        .parse_program()
        .unwrap();
    let parsed = Parser::new("fn main() { let source = Directory.captureSource(\"project\", \"file.oox\"); println([source number: \"bytes\"]); }").unwrap().parse_program().unwrap();
    typecheck_program(&parsed).unwrap();
    let mut runtime = Runtime::new(&parsed);
    assert!(runtime
        .run_main()
        .unwrap_err()
        .to_string()
        .contains("requires native source-directory grants"));
    assert!(
        execute_bytecode_for_host(&compiler_bytecode_summary(&parsed))
            .unwrap_err()
            .to_string()
            .contains("requires native source-directory grants")
    );
    for expression in [
        "Directory.captureSource()",
        "Directory.captureSource(\"x\")",
        "Directory.captureSource(1, \"x\")",
        "Directory.captureSource(\"x\", Bytes.empty())",
        "Directory.captureSource(\"x\", \"y\", \"z\")",
        "String.concat(Directory.captureSource(\"x\", \"y\"), \"\")",
    ] {
        let source = format!("fn main() {{ {expression}; }}");
        let program = Parser::new(&source).unwrap().parse_program().unwrap();
        assert!(typecheck_program(&program).is_err(), "{expression}");
        let input = fixture.0.join("invalid.oox");
        fs::write(&input, source).unwrap();
        let mut compiler_runtime = Runtime::with_options(
            &compiler,
            RuntimeOptions {
                settings: HashMap::from([
                    (
                        "compiler.input".into(),
                        input.to_string_lossy().into_owned(),
                    ),
                    ("compiler.mode".into(), "bytecode-value".into()),
                ]),
                ..RuntimeOptions::default()
            }
            .for_compiler_invocation(),
        );
        let Value::String(diagnostic) = compiler_runtime.run_main().unwrap() else {
            panic!("expected diagnostic")
        };
        assert!(
            diagnostic.starts_with("compiler-error\n"),
            "{expression}: {diagnostic}"
        );
    }
}

#[test]
#[cfg(unix)]
fn native_source_directory_authority_confinement_and_resource_boundaries() {
    thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            use std::os::unix::fs::{symlink, MetadataExt};
            let fixture = Fixture::new();
            let directory = &fixture.0;
            let root = directory.join("root");
            fs::create_dir(&root).unwrap();
            fs::create_dir(root.join("nested")).unwrap();
            let text = "hé雪\0\r\n";
            fs::write(root.join("nested/source.oox"), text).unwrap();
            fs::write(root.join("empty"), "").unwrap();
            fs::write(root.join("invalid"), [0xff]).unwrap();
            let outside = directory.join("outside");
            fs::create_dir(&outside).unwrap();
            fs::write(outside.join("secret"), "private-secret").unwrap();
            symlink(&outside, root.join("link")).unwrap();
            symlink(outside.join("secret"), root.join("file-link")).unwrap();
            symlink(&root, directory.join("root-link")).unwrap();
            fs::hard_link(root.join("nested/source.oox"), root.join("hardlink")).unwrap();
            assert!(Command::new("mkfifo")
                .arg(root.join("fifo"))
                .status()
                .unwrap()
                .success());
            let c_path = directory.join("program.c");
            fs::write(&c_path, lower(SOURCE, directory)).unwrap();
            let control_c = directory.join("control.c");
            fs::write(
                &control_c,
                lower(
                    "fn main() { println(File.exists(\"snapshot\")); }",
                    directory,
                ),
            )
            .unwrap();
            let large = root.join("large");
            fs::write(&large, vec![b'x'; 8388608]).unwrap();
            let half = directory.join("half");
            fs::write(&half, vec![b'x'; 4194304]).unwrap();
            fs::write(root.join("half"), vec![b'x'; 4194304]).unwrap();
            fs::write(root.join("half-plus"), vec![b'x'; 4194305]).unwrap();
            for sanitized in [false, true] {
                let binary = directory.join(if sanitized { "sanitized" } else { "optimized" });
                let control = directory.join(if sanitized {
                    "control-sanitized"
                } else {
                    "control-optimized"
                });
                build(&c_path, &binary, sanitized);
                build(&control_c, &control, sanitized);
                let args = |path: &str, mode: &str, count: usize| {
                    vec![
                        "--config".into(),
                        "path".into(),
                        path.into(),
                        "--config".into(),
                        "mode".into(),
                        mode.into(),
                        "--config".into(),
                        "count".into(),
                        count.to_string(),
                    ]
                };
                let granted = |mut args: Vec<String>| {
                    args.extend([
                        "--source-directory".into(),
                        "project".into(),
                        root.to_string_lossy().into_owned(),
                    ]);
                    args
                };
                let metadata = fs::metadata(root.join("nested/source.oox")).unwrap();
                let expected = format!(
                    "{text}\n{}\n{}:{}\ndone\n",
                    text.len(),
                    metadata.dev(),
                    metadata.ino()
                );
                for path in ["nested/source.oox", "hardlink"] {
                    run(
                        &binary,
                        directory,
                        &granted(args(path, "show", 1)),
                        Ok(expected.as_bytes()),
                    );
                }
                run(
                    &binary,
                    directory,
                    &granted(args("large", "measure", 1)),
                    Ok(b"8388608\n8388608\ndone\n"),
                );
                run(
                    &binary,
                    directory,
                    &granted(args("empty", "quiet", 4096)),
                    Ok(b"done\n"),
                );
                run(
                    &binary,
                    directory,
                    &granted(args("empty", "quiet", 4097)),
                    Err("capture limit exceeded"),
                );
                for path in [
                    "../outside/secret",
                    "/absolute",
                    "nested/../empty",
                    "nested//source.oox",
                    "nested/./source.oox",
                    "",
                    "a\\b",
                    "a:b",
                    "a\nname",
                    "nested/",
                ] {
                    run(
                        &binary,
                        directory,
                        &granted(args(path, "quiet", 1)),
                        Err("unsafe source path"),
                    );
                }
                for (path, message) in [
                    ("link/secret", "entry open failed"),
                    ("file-link", "entry open failed"),
                    ("fifo", "requires regular file"),
                    ("nested", "requires regular file"),
                    ("missing", "entry open failed"),
                    ("invalid", "invalid UTF-8 grant"),
                ] {
                    run(
                        &binary,
                        directory,
                        &granted(args(path, "quiet", 1)),
                        Err(message),
                    );
                }
                run(
                    &binary,
                    directory,
                    &args("empty", "quiet", 1),
                    Err("filesystem capability requires grants"),
                );
                for flag in ["--directory-read", "--source"] {
                    let mut values = args("empty", "quiet", 1);
                    values.extend([
                        flag.into(),
                        "project".into(),
                        if flag == "--source" {
                            half.to_string_lossy().into_owned()
                        } else {
                            root.to_string_lossy().into_owned()
                        },
                    ]);
                    run(
                        &binary,
                        directory,
                        &values,
                        Err("source directory not granted"),
                    );
                }
                let mut duplicate = granted(args("empty", "quiet", 1));
                duplicate.extend([
                    "--source-directory".into(),
                    "project".into(),
                    root.to_string_lossy().into_owned(),
                ]);
                run(
                    &binary,
                    directory,
                    &duplicate,
                    Err("duplicate source directory grant"),
                );
                for (locator, message) in [
                    (
                        directory.join("root-link").to_string_lossy().into_owned(),
                        "source directory open failed",
                    ),
                    (
                        format!("{}/", root.display()),
                        "invalid source directory locator",
                    ),
                    (
                        half.to_string_lossy().into_owned(),
                        "source directory open failed",
                    ),
                ] {
                    let mut values = args("empty", "quiet", 1);
                    values.extend(["--source-directory".into(), "project".into(), locator]);
                    run(&binary, directory, &values, Err(message));
                }
                let mut max = granted(args("empty", "quiet", 1));
                for index in 1..32 {
                    max.extend([
                        "--source-directory".into(),
                        format!("r{index}"),
                        root.to_string_lossy().into_owned(),
                    ]);
                }
                run(&binary, directory, &max, Ok(b"done\n"));
                max.extend([
                    "--source-directory".into(),
                    "overflow".into(),
                    root.to_string_lossy().into_owned(),
                ]);
                run(
                    &binary,
                    directory,
                    &max,
                    Err("source directory grant limit exceeded"),
                );
                for (path, result) in [
                    ("half", Ok(b"4194304\n4194304\ndone\n".as_slice())),
                    ("half-plus", Err("source grant byte limit exceeded")),
                ] {
                    let mut values = granted(args(path, "measure", 1));
                    values.extend([
                        "--source".into(),
                        "snapshot".into(),
                        half.to_string_lossy().into_owned(),
                    ]);
                    run(&binary, directory, &values, result);
                }
                fs::OpenOptions::new()
                    .write(true)
                    .open(&large)
                    .unwrap()
                    .set_len(8388609)
                    .unwrap();
                run(
                    &binary,
                    directory,
                    &granted(args("large", "quiet", 1)),
                    Err("source grant byte limit exceeded"),
                );
                fs::OpenOptions::new()
                    .write(true)
                    .open(&large)
                    .unwrap()
                    .set_len(8388608)
                    .unwrap();
                run(
                    &control,
                    directory,
                    &[
                        "--source-directory".into(),
                        "project".into(),
                        root.to_string_lossy().into_owned(),
                    ],
                    Err("source directory capture not declared"),
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
#[cfg(unix)]
fn native_source_directory_pins_root_and_retains_immutable_descriptor_captures() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let fixture=Fixture::new();let directory=&fixture.0;
        let c_path=directory.join("program.c");fs::write(&c_path,lower(SOURCE,directory)).unwrap();
        let probe=directory.join("probe.c");
        fs::write(&probe,r#"
            #define _POSIX_C_SOURCE 200809L
            #define _DEFAULT_SOURCE 1
            #ifdef __APPLE__
            #define _DARWIN_C_SOURCE 1
            #endif
            #include <stdlib.h>
            static int capture_test_atexit(void (*callback)(void));
            #define atexit capture_test_atexit
            #define main generated_main
            #include "program.c"
            #undef main
            #undef atexit
            #include <assert.h>
            static int root_cleanup_registered;
            static int capture_test_atexit(void (*callback)(void)){
                if(callback==source_directory_cleanup)root_cleanup_registered=1;
                else assert(root_cleanup_registered);
                return atexit(callback);
            }
            int main(int argc,char **argv){
                assert(argc==6);assert(!clock_gettime(CLOCK_MONOTONIC,&started));host_init(4,argv,0,1);
                assert(!rename(argv[3],argv[5]));assert(!rename(argv[4],argv[3]));
                V captures[2]={val(0,0),val(0,0)};Frame q={0};enter(&q,captures);q.arity=2;
                captures[0]=source_directory_capture(argument("project"),argument("source.oox"));
                int fd=openat((int)source_directories[0].value.number,"source.oox",O_WRONLY|O_TRUNC|O_CLOEXEC|O_NOFOLLOW);
                assert(fd>=0);assert(write(fd,"changed",7)==7);assert(!close(fd));
                captures[1]=source_directory_capture(argument("project"),argument("source.oox"));
                assert(same_span(json_get(captures[0],argument("text"),3),argument("trusted")));
                assert(same_span(json_get(captures[1],argument("text"),3),argument("changed")));
                assert(same_span(json_get(captures[0],argument("identity"),3),json_get(captures[1],argument("identity"),3)));
                active=q.parent;puts("pinned immutable captures");return 0;
            }
        "#).unwrap();
        for sanitized in [false,true] {
            let root=directory.join(if sanitized{"root-sanitized"}else{"root"});
            let replacement=directory.join(if sanitized{"replacement-sanitized"}else{"replacement"});
            let pinned=directory.join(if sanitized{"pinned-sanitized"}else{"pinned"});
            fs::create_dir(&root).unwrap();fs::create_dir(&replacement).unwrap();
            fs::write(root.join("source.oox"),"trusted").unwrap();fs::write(replacement.join("source.oox"),"private-secret").unwrap();
            let binary=directory.join(if sanitized{"probe-sanitized"}else{"probe"});build(&probe,&binary,sanitized);
            run(&binary,directory,&["--source-directory".into(),"project".into(),root.to_string_lossy().into_owned(),replacement.to_string_lossy().into_owned(),pinned.to_string_lossy().into_owned()],Ok(b"pinned immutable captures\n"));
        }
    }).unwrap().join().unwrap();
}

#[test]
#[cfg(unix)]
fn native_source_directory_refuses_observed_mutation_without_partial_publication() {
    thread::Builder::new().stack_size(64*1024*1024).spawn(|| {
        let fixture=Fixture::new();let directory=&fixture.0;
        fs::write(directory.join("program.c"),lower(SOURCE,directory)).unwrap();
        let probe=directory.join("mutation.c");
        fs::write(&probe,r#"
            #define _POSIX_C_SOURCE 200809L
            #define _DEFAULT_SOURCE 1
            #ifdef __APPLE__
            #define _DARWIN_C_SOURCE 1
            #endif
            #include <unistd.h>
            #include <sys/stat.h>
            static ssize_t capture_test_read(int fd,void *bytes,size_t count);
            #define read capture_test_read
            #define main generated_main
            #include "program.c"
            #undef main
            #undef read
            #include <assert.h>
            static int mutated;
            static ssize_t capture_test_read(int fd,void *bytes,size_t count){
                ssize_t received=read(fd,bytes,count);
                if(received>0&&!mutated){struct stat st;assert(!fstat(fd,&st));assert(!fchmod(fd,(st.st_mode&0777)^0100));mutated=1;}
                return received;
            }
            int main(int argc,char **argv){
                assert(argc==4);assert(!clock_gettime(CLOCK_MONOTONIC,&started));host_init(argc,argv,0,1);
                (void)source_directory_capture(argument("project"),argument("source.oox"));
                return 9;
            }
        "#).unwrap();
        for sanitized in [false,true]{
            let root=directory.join(if sanitized{"root-sanitized"}else{"root"});fs::create_dir(&root).unwrap();
            fs::write(root.join("source.oox"),"private-secret").unwrap();
            let binary=directory.join(if sanitized{"mutation-sanitized"}else{"mutation"});build(&probe,&binary,sanitized);
            run(&binary,directory,&["--source-directory".into(),"project".into(),root.to_string_lossy().into_owned()],Err("source directory entry changed while reading"));
        }
    }).unwrap().join().unwrap();
}

#[test]
#[cfg(unix)]
fn native_source_directory_capture_survives_actual_collection_pressure() {
    thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            use std::os::unix::fs::MetadataExt;
            let fixture = Fixture::new();
            let directory = &fixture.0;
            let root = directory.join("root");
            fs::create_dir(&root).unwrap();
            let text = "retained hé雪\0\r\n";
            let path = root.join("source.oox");
            fs::write(&path, text).unwrap();
            let metadata = fs::metadata(&path).unwrap();
            let source = r#"
fn main() {
    let captured = Directory.captureSource("project", "source.oox");
    let retainedText = [captured string: "text"];
    let retainedIdentity = [captured string: "identity"];
    let iteration = 0;
    while Number.isPositive(Number.subtract(5000, iteration)) {
        let temporary = Json.object();
        [temporary setString: "iteration" value: Number.toString(iteration)];
        iteration = Number.add(iteration, 1);
    }
    println(retainedText);
    println([captured string: "text"]);
    println([captured number: "bytes"]);
    println(Bytes.length(Bytes.fromUtf8(retainedText)));
    println(retainedIdentity);
    println([captured string: "identity"]);
}
"#;
            let generated = lower(source, directory);
            let anchor = "static void collect(void){";
            assert_eq!(generated.matches(anchor).count(), 1);
            // Count existing collections only. Ordinary Json allocations above must
            // trigger them; neither a forced collection nor a smaller pool is used.
            let instrumented = generated.replacen(
                anchor,
                "static unsigned capture_collections;static void collect(void){++capture_collections;",
                1,
            );
            fs::write(directory.join("program.c"), instrumented).unwrap();
            let probe = directory.join("capture-gc.c");
            fs::write(
                &probe,
                r#"
#define main generated_main
#include "program.c"
#undef main
/* Match the other sanitizer fixtures without adding environment variables. */
const char *__asan_default_options(void){return "symbolize=0";}
int main(int argc,char **argv){
    int result=generated_main(argc,argv);
    fprintf(stderr,"capture-lifetime collections=%u\n",capture_collections);
    return result;
}
"#,
            )
            .unwrap();
            let identity = format!("{}:{}", metadata.dev(), metadata.ino());
            let expected = format!(
                "{text}\n{text}\n{}\n{}\n{identity}\n{identity}\n",
                text.len(),
                text.len()
            );
            for sanitized in [false, true] {
                let binary = directory.join(if sanitized { "gc-sanitized" } else { "gc-normal" });
                build(&probe, &binary, sanitized);
                let output = Command::new(&binary)
                    .current_dir(directory)
                    .env_clear()
                    .args(["--source-directory", "project"])
                    .arg(&root)
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "sanitized={sanitized}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                assert_eq!(output.stdout, expected.as_bytes(), "sanitized={sanitized}");
                let diagnostic = String::from_utf8(output.stderr).unwrap();
                let count = diagnostic
                    .strip_prefix("capture-lifetime collections=")
                    .and_then(|value| value.strip_suffix('\n'))
                    .and_then(|value| value.parse::<u32>().ok())
                    .unwrap_or_else(|| panic!("unexpected diagnostics: {diagnostic}"));
                assert!(count > 0, "fixture did not exercise collection");
                eprintln!("capture-lifetime sanitized={sanitized} collections={count}");
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

const BOUNDED_SOURCE: &str = r#"
fn main() {
    if String.equals(Config.get("mode"), "report") {
        let result = Directory.tryCaptureSourceBounded(Config.get("root"), Config.get("path"), Number.parse(Config.get("allowance")));
        println([result encode]);
        return;
    }
    if String.equals(Config.get("mode"), "failed-bytes") {
        let bad = Directory.tryCaptureSourceBounded("project", "invalid", 1);
    }
    if String.equals(Config.get("mode"), "failed-reads") {
        let i = 0;
        while Number.isPositive(Number.subtract(4096, i)) {
            let absent = Directory.tryCaptureSourceBounded("project", "absent", 1);
            i = Number.add(i, 1);
        }
    }
    if String.equals(Config.get("mode"), "remaining") {
        let first = Directory.captureSourceBounded("project", "almost", 8388608);
    }
    let source = Directory.captureSourceBounded(Config.get("root"), Config.get("path"), Number.parse(Config.get("allowance")));
    if String.equals(Config.get("mode"), "show") {
        println([source string: "text"]);
    }
    println([source number: "bytes"]);
    println(Bytes.length(Bytes.fromUtf8([source string: "text"])));
}
"#;

#[test]
fn native_source_directory_bounded_is_typed_and_refuses_rust_fallback() {
    for operation in ["captureSourceBounded", "tryCaptureSourceBounded"] {
        check_bounded_source_operation(operation);
    }
}

fn check_bounded_source_operation(operation: &str) {
    let fixture = Fixture::new();
    let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox"))
        .unwrap()
        .parse_program()
        .unwrap();
    let valid = format!(
        r#"fn main() {{ let source = Directory.{operation}("project", "file.oox", 1); println([source number: "bytes"]); }}"#
    );
    let parsed = Parser::new(&valid).unwrap().parse_program().unwrap();
    typecheck_program(&parsed).unwrap();
    assert!(Runtime::new(&parsed)
        .run_main()
        .unwrap_err()
        .to_string()
        .contains("requires native source-directory grants"));
    assert!(
        execute_bytecode_for_host(&compiler_bytecode_summary(&parsed))
            .unwrap_err()
            .to_string()
            .contains("requires native source-directory grants")
    );
    for expression in [
        "Directory.captureSourceBounded()",
        "Directory.captureSourceBounded(\"x\")",
        "Directory.captureSourceBounded(\"x\", \"y\")",
        "Directory.captureSourceBounded(\"x\", \"y\", 1, 2)",
        "Directory.captureSourceBounded(1, \"y\", 1)",
        "Directory.captureSourceBounded(\"x\", Bytes.empty(), 1)",
        "Directory.captureSourceBounded(\"x\", \"y\", \"1\")",
        "Directory.captureSourceBounded(\"x\", \"y\", true)",
        "String.concat(Directory.captureSourceBounded(\"x\", \"y\", 1), \"\")",
    ] {
        let expression = expression.replace("captureSourceBounded", operation);
        let source = format!("fn main() {{ {expression}; }}");
        let program = Parser::new(&source).unwrap().parse_program().unwrap();
        assert!(typecheck_program(&program).is_err(), "{expression}");
        let input = fixture.0.join("bounded-invalid.oox");
        fs::write(&input, source).unwrap();
        let mut runtime = Runtime::with_options(
            &compiler,
            RuntimeOptions {
                settings: HashMap::from([
                    (
                        "compiler.input".into(),
                        input.to_string_lossy().into_owned(),
                    ),
                    ("compiler.mode".into(), "bytecode-value".into()),
                ]),
                ..RuntimeOptions::default()
            }
            .for_compiler_invocation(),
        );
        let Value::String(diagnostic) = runtime.run_main().unwrap() else {
            panic!("expected compiler diagnostic")
        };
        assert!(
            diagnostic.starts_with("compiler-error\n"),
            "{expression}: {diagnostic}"
        );
    }
}

#[test]
#[cfg(unix)]
fn native_source_directory_bounded_enforces_byte_allowances_and_remaining_budget() {
    thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            use std::os::unix::fs::symlink;
            let fixture = Fixture::new();
            let directory = &fixture.0;
            let root = directory.join("root");
            fs::create_dir(&root).unwrap();
            for (name, bytes) in [
                ("empty", b"".as_slice()),
                ("one", b"a".as_slice()),
                ("two", b"ab".as_slice()),
                ("utf8", "é雪\0\r\n".as_bytes()),
                ("invalid", &[0xff]),
            ] {
                fs::write(root.join(name), bytes).unwrap();
            }
            fs::write(root.join("almost"), vec![b'x'; 8388607]).unwrap();
            fs::write(root.join("maximum"), vec![b'x'; 8388608]).unwrap();
            fs::write(directory.join("outside"), b"private-secret").unwrap();
            symlink(directory.join("outside"), root.join("link")).unwrap();
            let c = directory.join("bounded.c");
            fs::write(&c, lower(BOUNDED_SOURCE, directory)).unwrap();
            for sanitized in [false, true] {
                let binary = directory.join(if sanitized {
                    "bounded-sanitized"
                } else {
                    "bounded"
                });
                build(&c, &binary, sanitized);
                let args = |key: &str, path: &str, allowance: i64, mode: &str| {
                    vec![
                        "--source-directory".into(),
                        "project".into(),
                        root.to_string_lossy().into_owned(),
                        "--config".into(),
                        "root".into(),
                        key.into(),
                        "--config".into(),
                        "path".into(),
                        path.into(),
                        "--config".into(),
                        "allowance".into(),
                        allowance.to_string(),
                        "--config".into(),
                        "mode".into(),
                        mode.into(),
                    ]
                };
                for (path, allowance, expected) in [
                    ("empty", 0, b"0\n0\n".as_slice()),
                    ("one", 1, b"1\n1\n".as_slice()),
                    ("two", 2, b"2\n2\n".as_slice()),
                    ("maximum", 8388608, b"8388608\n8388608\n".as_slice()),
                ] {
                    run(
                        &binary,
                        directory,
                        &args("project", path, allowance, "measure"),
                        Ok(expected),
                    );
                }
                let text = "é雪\0\r\n";
                let expected = format!("{text}\n{}\n{}\n", text.len(), text.len());
                run(
                    &binary,
                    directory,
                    &args("project", "utf8", text.len() as i64, "show"),
                    Ok(expected.as_bytes()),
                );
                for (path, allowance) in [("one", 0), ("two", 1), ("utf8", text.len() as i64 - 1)] {
                    run(
                        &binary,
                        directory,
                        &args("project", path, allowance, "measure"),
                        Err("source grant byte limit exceeded"),
                    );
                }
                for allowance in [-1, 8388609] {
                    run(
                        &binary,
                        directory,
                        &args("missing", "../outside", allowance, "measure"),
                        Err("invalid source directory capture byte allowance"),
                    );
                }
                run(
                    &binary,
                    directory,
                    &args("project", "one", 8388608, "remaining"),
                    Ok(b"1\n1\n"),
                );
                run(
                    &binary,
                    directory,
                    &args("project", "two", 8388608, "remaining"),
                    Err("source grant byte limit exceeded"),
                );
                run(
                    &binary,
                    directory,
                    &args("missing", "one", 1, "measure"),
                    Err("source directory not granted"),
                );
                run(
                    &binary,
                    directory,
                    &args("project", "../outside", 100, "measure"),
                    Err("unsafe source path"),
                );
                run(
                    &binary,
                    directory,
                    &args("project", "link", 100, "measure"),
                    Err("source directory entry open failed"),
                );
                run(
                    &binary,
                    directory,
                    &args("project", "invalid", 1, "measure"),
                    Err("invalid UTF-8"),
                );
                for (path, expected) in [
                    ("absent", "{\"missing\":true}\n"),
                    ("absent/child", "{\"missing\":true}\n"),
                    ("invalid", "{\"invalidUtf8\":0,\"length\":1}\n"),
                ] {
                    run(
                        &binary,
                        directory,
                        &args("project", path, 1, "report"),
                        Ok(expected.as_bytes()),
                    );
                }
                for (key, path, allowance, mode, error) in [
                    (
                        "project",
                        "invalid",
                        0,
                        "report",
                        "source grant byte limit exceeded",
                    ),
                    (
                        "project",
                        "link",
                        100,
                        "report",
                        "source directory entry open failed",
                    ),
                    ("project", "../outside", 100, "report", "unsafe source path"),
                    (
                        "missing",
                        "absent",
                        1,
                        "report",
                        "source directory not granted",
                    ),
                    (
                        "project",
                        "maximum",
                        8388608,
                        "failed-bytes",
                        "source grant byte limit exceeded",
                    ),
                    (
                        "project",
                        "empty",
                        0,
                        "failed-reads",
                        "source directory capture limit exceeded",
                    ),
                ] {
                    run(
                        &binary,
                        directory,
                        &args(key, path, allowance, mode),
                        Err(error),
                    );
                }
                eprintln!("bounded source allowances sanitized={sanitized} passed");
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
#[cfg(unix)]
fn native_source_directory_bounded_observes_pre_read_refusal_and_growth_probe() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let fixture = Fixture::new();
        let directory = &fixture.0;
        fs::write(directory.join("bounded-program.c"), lower(BOUNDED_SOURCE, directory)).unwrap();
        let probe = directory.join("bounded-probe.c");
        fs::write(&probe, r#"
#define _POSIX_C_SOURCE 200809L
#define _DEFAULT_SOURCE 1
#ifdef __APPLE__
#define _DARWIN_C_SOURCE 1
#endif
#include <stdlib.h>
#include <unistd.h>
#include <fcntl.h>
#include <stdarg.h>
#include <assert.h>
static void *bounded_test_malloc(size_t);
static ssize_t bounded_test_read(int,void *,size_t);
static int bounded_test_openat(int,const char *,int,...);
#define malloc bounded_test_malloc
#define read bounded_test_read
#define openat bounded_test_openat
#define main generated_main
#include "bounded-program.c"
#undef main
#undef malloc
#undef read
#undef openat
static int armed,mode,grown;
static size_t payload_allocations,payload_allocation_bytes,payload_reads,requested_max,received_total,traversals;
static void *bounded_test_malloc(size_t n){
 if(armed){++payload_allocations;payload_allocation_bytes+=n;}
 return malloc(n);
}
static int bounded_test_openat(int fd,const char *path,int flags,...){
 if(armed)++traversals;
 if(flags&O_CREAT){va_list ap;va_start(ap,flags);int permissions=va_arg(ap,int);va_end(ap);return openat(fd,path,flags,permissions);}
 return openat(fd,path,flags);
}
static ssize_t bounded_test_read(int fd,void *bytes,size_t count){
 if(armed){
  ++payload_reads;if(count>requested_max)requested_max=count;
  if(mode==1&&!grown){
   int writer=openat((int)source_directories[0].value.number,"source.oox",O_WRONLY|O_APPEND|O_CLOEXEC|O_NOFOLLOW);
   assert(writer>=0);assert(write(writer,"private-secret-growth",21)==21);assert(!close(writer));grown=1;
  }
 }
 ssize_t got=read(fd,bytes,count);
 if(armed&&got>0)received_total+=(size_t)got;
 return got;
}
static void bounded_test_report(void){
 if(mode==0){assert(payload_allocations==0);assert(payload_reads==0);assert(traversals==1);}
 if(mode==1){assert(grown);assert(payload_allocations==1);assert(payload_allocation_bytes==2);assert(payload_reads==1);assert(requested_max<=2);assert(received_total==2);assert(traversals==1);}
 if(mode>=2&&mode<=4){assert(payload_allocations==0);assert(payload_reads==0);assert(traversals==0);}
 if(mode==5){assert(source_directory_reads==2);assert(source_bytes==2);assert(payload_allocations==2);assert(payload_allocation_bytes==4);assert(requested_max<=2);assert(received_total==2);}
 else{assert(source_directory_reads==0);assert(source_bytes==0);}
}
int main(int argc,char **argv){
 assert(argc==5);mode=atoi(argv[4]);assert(!clock_gettime(CLOCK_MONOTONIC,&started));
 host_init(4,argv,0,1);assert(!atexit(bounded_test_report));armed=1;
 V maximum=val(1,1);V key=argument("project");V path=argument("source.oox");
 if(mode==2||mode==3){maximum=val(1,mode==2?-1:8388609);key=argument("missing");path=argument("../outside");}
 if(mode==4){maximum=val(2,1);key=argument("missing");}
 if(mode==5){
  V captures[2]={val(0,0),val(0,0)};Frame q={0};enter(&q,captures);q.arity=2;
  captures[0]=source_directory_capture_bounded(key,path,maximum);
  int writer=openat((int)source_directories[0].value.number,"source.oox",O_WRONLY|O_TRUNC|O_CLOEXEC|O_NOFOLLOW);
  assert(writer>=0);assert(write(writer,"b",1)==1);assert(!close(writer));
  captures[1]=source_directory_capture_bounded(key,path,maximum);
  assert(same_span(json_get(captures[0],argument("text"),3),argument("a")));
  assert(same_span(json_get(captures[1],argument("text"),3),argument("b")));
  assert(same_span(json_get(captures[0],argument("identity"),3),json_get(captures[1],argument("identity"),3)));
  active=q.parent;puts("bounded immutable captures");return 0;
 }
 (void)source_directory_capture_bounded(key,path,maximum);
 return 99;
}
"#).unwrap();
        let root = directory.join("root");
        fs::create_dir(&root).unwrap();
        for sanitized in [false, true] {
            let binary = directory.join(if sanitized { "bounded-probe-sanitized" } else { "bounded-probe" });
            build(&probe, &binary, sanitized);
            for (mode, expected) in [
                (0, Err("source grant byte limit exceeded")),
                (1, Err("source directory entry changed while reading")),
                (2, Err("invalid source directory capture byte allowance")),
                (3, Err("invalid source directory capture byte allowance")),
                (4, Err("expected Number")),
                (5, Ok(b"bounded immutable captures\n".as_slice())),
            ] {
                fs::write(root.join("source.oox"), if mode == 0 { b"ab".as_slice() } else { b"a".as_slice() }).unwrap();
                run(&binary, directory, &[
                    "--source-directory".into(), "project".into(), root.to_string_lossy().into_owned(), mode.to_string(),
                ], expected);
                eprintln!("bounded source IO case={mode} sanitized={sanitized} passed");
            }
        }
    }).unwrap().join().unwrap();
}
