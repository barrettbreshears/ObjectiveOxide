use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "oxide-harness-controller-cli-{:032x}",
            rand::random::<u128>()
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("compiler")).unwrap();
        fs::copy(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../compiler/ooxc.oox"),
            root.join("compiler/ooxc.oox"),
        )
        .unwrap();
        fs::write(root.join("good.oox"), "fn main() { println(\"a\\nb\"); }\n").unwrap();
        fs::write(
            root.join("error.oox"),
            "fn main() { Runtime.fail(\"expected failure\"); }\n",
        )
        .unwrap();
        Self(root)
    }

    fn run(&self, harness: &str) -> Output {
        fs::write(self.0.join("fixture.ooxh"), harness).unwrap();
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&self.0)
            .env_clear()
            .args(["harness", "fixture.ooxh"])
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn real_harness_controller_executes_all_nine_check_kinds() {
    let fixture = Fixture::new();
    let harness = r#"name "controller"
check parse good.oox
check typecheck good.oox
check run good.oox
expect-output "a"
expect-output-prefix "b"
check vm good.oox
expect-output "a"
expect-output "b"
check bootstrap-vm good.oox
expect-output "a\nb"
check bootstrap-vm-error error.oox
expect-error-prefix "expected"
check conformance good.oox
check conformance-error error.oox
expect-error "expected failure"
check conformance-limit error.oox
expect-source-error-prefix "expected"
expect-bytecode-error-prefix "expected"
"#;
    let output = fixture.run(harness);
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout)
        .contains("harness suite complete: 9 passed, 0 failed"));
    assert!(output.stderr.is_empty());
}

#[test]
fn malformed_bootstrap_artifacts_cannot_satisfy_expected_runtime_errors() {
    let fixture = Fixture::new();
    for artifact in ["not bytecode", "entry main\nfn main\nend\n", "oox-bytecode 1\nmodule fake\nentry main\nfn main\n", "oox-bytecode 1\nmodule fake\nentry absent\nfn main\nend\n", "oox-bytecode 1\nmodule fake\nentry main\nfn absent\nend\n"] {
        fs::write(fixture.0.join("compiler/ooxc.oox"), format!("fn main() -> String {{ return {}; }}\n", serde_json::to_string(artifact).unwrap())).unwrap();
        let output = fixture.run("check bootstrap-vm-error error.oox\nexpect-error-prefix \"\"\ncheck parse good.oox\n");
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("bootstrap compiler returned"));
        assert!(String::from_utf8_lossy(&output.stdout).contains("harness suite complete: 1 passed, 1 failed"));
    }
}

#[test]
fn real_harness_controller_fails_before_engines_and_recovers_without_diagnostic_echo() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("compiler/ooxc.oox"), "fn main() -> String { println(\"COMPILE_CANARY\"); return \"compiler-error\\ncanary\"; }\n").unwrap();
    let output = fixture.run("check bootstrap-vm-error error.oox\ncheck parse good.oox\n");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("requires an `expect-error-prefix` directive"),
        "{stderr}"
    );
    assert!(!stdout.contains("COMPILE_CANARY"));
    assert!(!stderr.contains("COMPILE_CANARY"));
    assert!(stdout.contains("harness suite complete: 1 passed, 1 failed"));
    let output = fixture.run(
        "check run good.oox\nexpect-output \"PRIVATE_EXPECTED_CANARY\"\ncheck parse good.oox\n",
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("harness output mismatch"));
    assert!(!stderr.contains("PRIVATE_EXPECTED_CANARY"));
    assert!(String::from_utf8_lossy(&output.stdout)
        .contains("harness suite complete: 1 passed, 1 failed"));
    let output = fixture
        .run("check conformance-error missing.oox\nexpect-error \"PRIVATE_EXPECTED_CANARY\"\n");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stdout.contains("COMPILE_CANARY"));
    assert!(!stderr.contains("PRIVATE_EXPECTED_CANARY"));
    assert!(stderr.contains("missing.oox"));
    assert!(!fixture.0.join("build").exists());
}
