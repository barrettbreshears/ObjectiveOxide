use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "oxide-source-lifecycle-{:032x}",
            rand::random::<u128>()
        ));
        let mut directory = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directory.mode(0o700);
        }
        directory.create(&path).unwrap();
        fs::write(path.join("app.oox"), "fn main() { println(\"ran\"); }\n").unwrap();
        fs::write(path.join("fixture.ooxh"), "name \"startup-flags\"\nset jobs.recover_on_startup \"true\"\nset jobs.retention_ms \"86400000\"\nset jobs.progress_retention_ms \"86400000\"\n").unwrap();
        Self(path)
    }

    fn seed(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fs::create_dir_all(self.0.join("build/runtime/jobs")).unwrap();
        fs::create_dir_all(self.0.join("build/runtime/progress")).unwrap();
        let now = i64::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis(),
        )
        .unwrap();
        for (id, status, updated) in [(10, "complete", 1), (11, "running", now)] {
            let body = serde_json::json!({"id":id,"generation":format!("fixture-{id}"),"name":"private-job-marker",
                "status":status,"progress":50,"stage":"fixture","result":"private-result-marker",
                "onComplete":"","createdAt":1,"updatedAt":updated});
            fs::write(
                self.0.join(format!("build/runtime/jobs/{id}.json")),
                body.to_string(),
            )
            .unwrap();
        }
        for id in [10, 11, 99] {
            fs::write(
                self.0.join(format!("build/runtime/progress/{id}.json")),
                "{\"progress\":50,\"stage\":\"private-progress-marker\"}",
            )
            .unwrap();
        }
        self.snapshot()
    }

    fn package(&self, recover: bool) {
        fs::write(self.0.join("oox.pkg"), format!("name \"source-lifecycle\"\nversion \"1\"\nmain \"app.oox\"\napplication \"app.oox\"\nset jobs.recover_on_startup \"{recover}\"\nset jobs.retention_ms \"86400000\"\nset jobs.progress_retention_ms \"86400000\"\nset network.allowed_hosts \"\"\n")).unwrap();
    }

    fn snapshot(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        for directory in ["build/runtime/jobs", "build/runtime/progress"] {
            if !self.0.join(directory).exists() {
                continue;
            }
            for entry in fs::read_dir(self.0.join(directory)).unwrap() {
                let entry = entry.unwrap();
                assert!(entry.file_type().unwrap().is_file());
                files.insert(
                    entry.path().strip_prefix(&self.0).unwrap().to_path_buf(),
                    fs::read(entry.path()).unwrap(),
                );
            }
        }
        files
    }

    fn run(&self, args: &[&str]) -> Output {
        self.invoke(
            Path::new(env!("CARGO_BIN_EXE_objective-oxide")),
            &self.0,
            args,
        )
    }

    fn invoke(&self, executable: &Path, cwd: &Path, args: &[&str]) -> Output {
        let stdout = self.0.join("stdout");
        let stderr = self.0.join("stderr");
        let mut child = Command::new(executable)
            .current_dir(cwd)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .args(args)
            .stdin(Stdio::null())
            .stdout(fs::File::create(&stdout).unwrap())
            .stderr(fs::File::create(&stderr).unwrap())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                return Output {
                    status,
                    stdout: fs::read(&stdout).unwrap(),
                    stderr: fs::read(&stderr).unwrap(),
                };
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!(
                    "source lifecycle CLI exceeded deadline: {}",
                    fs::read_to_string(stderr).unwrap()
                );
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn success(&self, args: &[&str]) -> Output {
        let output = self.run(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        assert_eq!(output.stdout, b"ran\n");
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private-"));
        output
    }
}

#[test]
#[cfg(unix)]
fn repository_wrapper_run_preserves_private_package_registry() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let fixture = Fixture::new();
    let before = fixture.seed();
    fixture.package(true);
    fs::create_dir(fixture.0.join("bin")).unwrap();
    fs::create_dir_all(fixture.0.join("bootstrap/engine/target/release")).unwrap();
    let wrapper = fixture.0.join("bin/oox");
    fs::write(&wrapper, include_str!("../../../bin/oox")).unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
    symlink(
        env!("CARGO_BIN_EXE_objective-oxide"),
        fixture
            .0
            .join("bootstrap/engine/target/release/objective-oxide"),
    )
    .unwrap();
    let caller = fixture.0.join("caller");
    fs::create_dir(&caller).unwrap();
    let source = fixture.0.join("app.oox");
    let output = fixture.invoke(&wrapper, &caller, &["run", source.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"ran\n");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(fixture.snapshot(), before);
    assert!(!caller.join("build").exists());
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn unrelated_source_run_preserves_registry_with_or_without_startup_flags() {
    let fixture = Fixture::new();
    let before = fixture.seed();
    fixture.package(true);
    for args in [
        vec!["run", "app.oox"],
        vec!["run", "app.oox", "--harness", "fixture.ooxh"],
    ] {
        let output = fixture.success(&args);
        let expected = if args.len() == 4 {
            b"active harness: startup-flags\n".as_slice()
        } else {
            b"".as_slice()
        };
        assert_eq!(output.stderr, expected);
        assert_eq!(fixture.snapshot(), before);
    }
}

#[test]
fn unrelated_source_run_does_not_create_registry_or_mask_runtime_errors() {
    let fixture = Fixture::new();
    fixture.success(&["run", "app.oox"]);
    assert!(!fixture.0.join("build").exists());
    let before = fixture.seed();
    fs::write(
        fixture.0.join("app.oox"),
        "fn main() { Runtime.fail(\"expected failure\"); }\n",
    )
    .unwrap();
    let output = fixture.run(&["run", "app.oox", "--harness", "fixture.ooxh"]);
    assert_eq!(output.status.code(), Some(1));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("runtime error: expected failure"), "{error}");
    assert!(!error.contains("job cleanup") && !error.contains("recovered interrupted"));
    assert_eq!(fixture.snapshot(), before);
}

#[test]
fn unrelated_source_run_ignores_malformed_registry_payloads() {
    let fixture = Fixture::new();
    fixture.seed();
    fs::write(
        fixture.0.join("build/runtime/jobs/10.json"),
        "private-corrupt-job-marker",
    )
    .unwrap();
    let before = fixture.snapshot();
    fixture.success(&["run", "app.oox", "--harness", "fixture.ooxh"]);
    assert_eq!(fixture.snapshot(), before);
}

#[test]
fn explicit_source_job_operations_remain_available_without_implicit_cleanup() {
    let fixture = Fixture::new();
    let before = fixture.seed();
    fs::write(
        fixture.0.join("app.oox"),
        "fn main() { Job.start(\"explicit\"); println(\"ran\"); }\n",
    )
    .unwrap();
    fixture.success(&["run", "app.oox"]);
    let after = fixture.snapshot();
    for (path, bytes) in before {
        assert_eq!(after.get(&path), Some(&bytes));
    }
    let job: serde_json::Value =
        serde_json::from_slice(&fs::read(fixture.0.join("build/runtime/jobs/12.json")).unwrap())
            .unwrap();
    assert_eq!(job["name"], "explicit");
    assert_eq!(job["status"], "pending");
}

#[test]
fn explicit_source_serve_retains_cleanup_and_configured_recovery() {
    for script in [false, true] {
        for recover in [false, true] {
            let fixture = Fixture::new();
            let before = fixture.seed();
            fixture.package(recover);
            let args = if script {
                vec!["serve", "app.oox", "--skip-model-hydration"]
            } else {
                vec!["serve", "--skip-model-hydration"]
            };
            let output = fixture.success(&args);
            let error = String::from_utf8(output.stderr).unwrap();
            assert!(error.contains("cleaned job registry entries:"), "{error}");
            assert_eq!(error.contains("recovered interrupted jobs: 1"), recover);
            assert!(!fixture.0.join("build/runtime/jobs/10.json").exists());
            assert!(!fixture.0.join("build/runtime/progress/10.json").exists());
            assert!(!fixture.0.join("build/runtime/progress/99.json").exists());
            let running = PathBuf::from("build/runtime/jobs/11.json");
            if recover {
                let body: serde_json::Value =
                    serde_json::from_slice(&fs::read(fixture.0.join(&running)).unwrap()).unwrap();
                assert_eq!(body["status"], "failed");
                assert_eq!(body["stage"], "interrupted");
                assert!(!fixture.0.join("build/runtime/progress/11.json").exists());
            } else {
                assert_eq!(
                    fs::read(fixture.0.join(&running)).unwrap(),
                    before[&running]
                );
                assert!(fixture.0.join("build/runtime/progress/11.json").exists());
            }
        }
    }
}

#[test]
#[cfg(unix)]
fn unrelated_source_run_does_not_follow_registry_links_or_open_fifos() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    let external = fixture.0.join("unrelated-store");
    fs::create_dir_all(fixture.0.join("build/runtime")).unwrap();
    fs::create_dir(&external).unwrap();
    fs::write(external.join("10.json"), "private-external-marker").unwrap();
    symlink(&external, fixture.0.join("build/runtime/jobs")).unwrap();
    fixture.success(&["run", "app.oox", "--harness", "fixture.ooxh"]);
    assert_eq!(
        fs::read(external.join("10.json")).unwrap(),
        b"private-external-marker"
    );
    assert_eq!(fs::read_dir(&external).unwrap().count(), 1);
    fs::remove_file(fixture.0.join("build/runtime/jobs")).unwrap();
    fs::create_dir(fixture.0.join("build/runtime/jobs")).unwrap();
    let fifo = fixture.0.join("build/runtime/jobs/10.json");
    assert!(Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    fixture.success(&["run", "app.oox", "--harness", "fixture.ooxh"]);
    use std::os::unix::fs::FileTypeExt;
    assert!(fs::symlink_metadata(&fifo).unwrap().file_type().is_fifo());
    assert_eq!(
        fs::read_dir(fixture.0.join("build/runtime/jobs"))
            .unwrap()
            .count(),
        1
    );
}
