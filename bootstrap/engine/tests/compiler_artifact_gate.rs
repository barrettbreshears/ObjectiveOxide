use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);

impl Fixture {
    fn new(artifact: Option<&str>) -> Self {
        static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);
        let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "oxide-artifact-entry-{}-{stamp}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("build/bytecode")).unwrap();
        fs::create_dir_all(root.join("compiler")).unwrap();
        fs::write(root.join("compiler/ooxc.oox"), "fn main() {}\n").unwrap();
        fs::write(root.join("app.oox"), "fn main() {}\n").unwrap();
        if let Some(artifact) = artifact {
            fs::write(root.join("build/bytecode/ooxc.oox.ooxbc"), artifact).unwrap();
        }
        Self(root)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&self.0)
            .env_clear()
            .args(args)
            .output()
            .unwrap()
    }

    fn write_compiler(&self, marker: &str) -> String {
        let seed = format!(
            "oox-bytecode 1\nmodule compiler/ooxc.oox\nentry main\nfn main\npush_string \"{marker}\"\ncall println 1\npop\nend\n"
        );
        let literal = serde_json::to_string(&seed).unwrap();
        fs::write(
            self.0.join("compiler/ooxc.oox"),
            format!("fn main() -> String {{ return {literal}; }}"),
        )
        .unwrap();
        seed
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stale_emitter() -> String {
    let output = "oox-bytecode 1\nmodule app.oox\nentry main\nfn main\nend\n";
    format!(
        "oox-bytecode 1\nmodule compiler/ooxc.oox\nentry main\nfn main\npush_string {}\nreturn_value\nend\n",
        serde_json::to_string(output).unwrap()
    )
}

#[test]
fn package_test_refreshes_its_own_compiler_and_runs_the_self_bootstrap() {
    let fixture = Fixture::new(None);
    fs::remove_dir_all(fixture.0.join("build")).unwrap();
    let published = fixture.0.join("build/bytecode/ooxc.oox.ooxbc");
    fs::write(
        fixture.0.join("oox.pkg"),
        "name \"fixture\"\nmain \"app.oox\"\napplication \"app.oox\"\nharness \"checks.ooxh\"\n",
    )
    .unwrap();
    fs::write(
        fixture.0.join("checks.ooxh"),
        r#"set compiler.child.artifact "build/bytecode/ooxc.oox.ooxbc"
set compiler.lexer.artifact "build/bytecode/ooxc.oox.ooxbc"
check run app.oox
expect-output "true"
expect-output "true"
"#,
    )
    .unwrap();
    fs::write(
        fixture.0.join("app.oox"),
        r#"fn main() {
    let expected = File.read("expected.ooxbc");
    println(String.equals(File.read(Config.get("compiler.child.artifact")), expected));
    println(String.equals(File.read(Config.get("compiler.lexer.artifact")), expected));
}"#,
    )
    .unwrap();

    let check = |marker| {
        let seed = fixture.write_compiler(marker);
        fs::write(fixture.0.join("expected.ooxbc"), seed).unwrap();
        let output = fixture.run(&["test"]);
        assert!(output.status.success(), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.ends_with(&format!("test complete: 1 passed, 0 failed\n{marker}\n")));
    };

    check("first");
    assert!(!published.exists());
    fs::create_dir_all(published.parent().unwrap()).unwrap();
    fs::write(&published, "previous build").unwrap();
    check("second");

    fs::write(
        fixture.0.join("compiler/ooxc.oox"),
        r#"fn main() -> String { return "compiler-error\ninvalid fixture"; }"#,
    )
    .unwrap();
    let output = fixture.run(&["test"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid fixture"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("test complete"));
    assert_eq!(fs::read_to_string(&published).unwrap(), "previous build");
}

#[test]
fn standalone_harness_seeds_only_a_missing_default_compiler() {
    let fixture = Fixture::new(None);
    let seed = fixture.write_compiler("standalone");
    fs::write(fixture.0.join("custom.ooxbc"), "custom").unwrap();
    fs::write(
        fixture.0.join("app.oox"),
        r#"fn main() {
    let artifact = File.read(Config.get("compiler.child.artifact"));
    println(String.equals(artifact, File.read("expected.ooxbc")));
    println(File.read(Config.get("compiler.lexer.artifact")));
}"#,
    )
    .unwrap();
    fs::write(
        fixture.0.join("checks.ooxh"),
        r#"set compiler.child.artifact "build/bytecode/ooxc.oox.ooxbc"
set compiler.lexer.artifact "custom.ooxbc"
check run app.oox
expect-output "true"
expect-output "custom"
"#,
    )
    .unwrap();
    let check = |expected: &str| {
        fs::write(fixture.0.join("expected.ooxbc"), expected).unwrap();
        let output = fixture.run(&["harness", "checks.ooxh"]);
        assert!(output.status.success(), "{output:?}");
    };
    check(&seed);
    let published = fixture.0.join("build/bytecode/ooxc.oox.ooxbc");
    assert!(!published.exists());
    fs::write(published, "published").unwrap();
    fs::remove_file(fixture.0.join("compiler/ooxc.oox")).unwrap();
    check("published");
}

#[test]
fn release_refuses_package_artifacts_when_compiler_self_check_fails_without_rewriting() {
    let artifact = stale_emitter();
    let fixture = Fixture::new(Some(&artifact));
    fs::write(
        fixture.0.join("oox.pkg"),
        "name \"fixture\"\nversion \"0.1.0\"\nmain \"app.oox\"\napplication \"app.oox\"\n",
    )
    .unwrap();
    let output = fixture.run(&["release-audit", "--json"]);
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["passed"], false);
    let checks = report["checks"].as_array().unwrap();
    for id in ["compiler_self_reproduction", "compiler_package_artifacts"] {
        assert_eq!(
            checks.iter().find(|check| check["id"] == id).unwrap()["passed"],
            false
        );
    }
    let detail = checks
        .iter()
        .find(|check| check["id"] == "compiler_package_artifacts")
        .unwrap()["detail"]
        .as_str()
        .unwrap();
    assert!(detail.contains("requires a self-reproducing compiler"));
    assert_eq!(
        fs::read_to_string(fixture.0.join("build/bytecode/ooxc.oox.ooxbc")).unwrap(),
        artifact
    );
    assert!(!fixture.0.join("build/bytecode/app.oox.ooxbc").exists());
    assert!(!fixture.0.join("build/release").exists());
}

#[test]
fn bytecode_refuses_stale_emitter_before_publishing_output() {
    let fixture = Fixture::new(Some(&stale_emitter()));
    let output = fixture.run(&["bytecode", "app.oox"]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.contains("compiler artifact preflight failed"),
        "{error}"
    );
    assert!(
        error.contains("does not reproduce itself from current source"),
        "{error}"
    );
}

#[test]
fn compiled_serve_refuses_stale_emitter_before_listening() {
    let fixture = Fixture::new(Some(&stale_emitter()));
    let output = fixture.run(&["serve", "app.oox", "--compiled", "--skip-model-hydration"]);
    assert!(!output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(!stdout.contains("listening on"));
    assert!(
        error.contains("compiler artifact preflight failed"),
        "{error}"
    );
    assert!(
        error.contains("does not reproduce itself from current source"),
        "{error}"
    );
}

#[test]
fn vm_refuses_library_without_main_even_when_manifest_marks_it_library() {
    let fixture = Fixture::new(None);
    fs::write(fixture.0.join("app.oox"), "class Library {}\n").unwrap();
    fs::write(fixture.0.join("oox.pkg"), "library \"app.oox\"\n").unwrap();
    let output = fixture.run(&["vm", "app.oox"]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("bytecode has no main entry"));
}

#[test]
fn bytecode_refuses_missing_compiler_artifact() {
    let fixture = Fixture::new(None);
    let output = fixture.run(&["bytecode", "app.oox"]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("missing built compiler artifact"));
}

#[test]
fn release_audit_refuses_missing_or_stale_compiler_self_reproduction() {
    for artifact in [None, Some(stale_emitter())] {
        let fixture = Fixture::new(artifact.as_deref());
        fs::write(
            fixture.0.join("oox.pkg"),
            "name \"fixture\"\nversion \"0.1.0\"\nmain \"app.oox\"\napplication \"app.oox\"\n",
        )
        .unwrap();
        let output = fixture.run(&["release-audit"]);
        assert!(!output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.contains("release-audit fail: compiler_self_reproduction:"),
            "{stdout}"
        );
        assert!(!stdout.contains("release audit complete: ok"));
        let expected = if artifact.is_some() {
            "does not reproduce itself from current source"
        } else {
            "missing built compiler artifact"
        };
        assert!(stdout.contains(expected), "{stdout}");

        let release_dir = fixture.0.join("build/release");
        fs::create_dir_all(&release_dir).unwrap();
        fs::write(
            release_dir.join("fixture-0.1.0.release"),
            "name=fixture\nversion=0.1.0\nstatus=ready\n",
        )
        .unwrap();
        let output = fixture.run(&["release-audit", "--json"]);
        assert_eq!(output.status.code(), Some(1));
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["formatVersion"], 1);
        assert_eq!(report["kind"], "release-audit");
        assert_eq!(report["passed"], false);
        let checks = report["checks"].as_array().unwrap();
        let failed = checks
            .iter()
            .filter(|check| check["passed"] == false)
            .count();
        assert_eq!(report["totalChecks"], checks.len());
        assert_eq!(report["failedChecks"], failed);
        assert_eq!(report["passedChecks"], checks.len() - failed);
        let compiler = checks
            .iter()
            .find(|check| check["id"] == "compiler_self_reproduction")
            .unwrap();
        assert_eq!(compiler["passed"], false);
        assert!(compiler["detail"].as_str().unwrap().contains(expected));
        assert!(checks
            .iter()
            .any(|check| check["id"] == "release_status" && check["passed"] == true));
        assert!(report.get("productionReady").is_none());
        let text = fixture.run(&["release-audit"]);
        assert_eq!(text.status.code(), Some(1));
        let expected_text = checks
            .iter()
            .map(|check| {
                format!(
                    "release-audit {}: {}: {}\n",
                    if check["passed"] == true {
                        "pass"
                    } else {
                        "fail"
                    },
                    check["id"].as_str().unwrap(),
                    check["detail"].as_str().unwrap()
                )
            })
            .collect::<String>();
        assert_eq!(String::from_utf8(text.stdout).unwrap(), expected_text);
        assert_eq!(
            fs::read_to_string(release_dir.join("fixture-0.1.0.release")).unwrap(),
            "name=fixture\nversion=0.1.0\nstatus=ready\n"
        );
        if let Some(expected) = &artifact {
            assert_eq!(
                fs::read_to_string(fixture.0.join("build/bytecode/ooxc.oox.ooxbc")).unwrap(),
                *expected
            );
        }
        assert!(!fixture.0.join("build/install").exists());
    }
}

#[test]
fn release_audit_rejects_unknown_or_repeated_options_before_loading_package() {
    let fixture = Fixture::new(None);
    for args in [
        vec!["release-audit", "--unknown"],
        vec!["release-audit", "--json", "--json"],
        vec!["release-audit", "--json", "extra"],
        vec!["release-audit", "--json=true"],
    ] {
        let output = fixture.run(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("release-audit [--json]"), "{error}");
        assert!(!error.contains("oox.pkg:"), "{error}");
    }
}

#[test]
fn package_verifier_refuses_missing_or_stale_compiler_before_claiming_success() {
    for artifact in [None, Some(stale_emitter())] {
        let fixture = Fixture::new(artifact.as_deref());
        let output = fixture.run(&["verify-compiler-artifact"]);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("compiler artifact self-check failed"),
            "{error}"
        );
        let expected = if artifact.is_some() {
            "does not reproduce itself from current source"
        } else {
            "missing built compiler artifact"
        };
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn benchmark_preflight_preserves_existing_evidence_and_creates_no_report() {
    for artifact in [None, Some(stale_emitter())] {
        for existing_report in [false, true] {
            let fixture = Fixture::new(artifact.as_deref());
            assert_eq!(
                fixture.0.join("build/bytecode/ooxc.oox.ooxbc").exists(),
                artifact.is_some()
            );
            fs::write(
                fixture.0.join("oox.pkg"),
                "name \"fixture\"\nversion \"0.1.0\"\nmain \"app.oox\"\napplication \"app.oox\"\n",
            )
            .unwrap();
            let report = fixture.0.join("build/bench/fixture-0.1.0.bench.csv");
            let sentinel = b"previous benchmark evidence\n";
            if existing_report {
                fs::create_dir_all(report.parent().unwrap()).unwrap();
                fs::write(&report, sentinel).unwrap();
            }
            let output = fixture.run(&["bench"]);
            assert!(!output.status.success());
            let error = String::from_utf8(output.stderr).unwrap();
            assert!(
                error.contains("benchmark compiler preflight failed"),
                "{error}"
            );
            if artifact.is_some() {
                assert!(
                    error.contains("does not reproduce itself from current source"),
                    "{error}"
                );
            } else {
                assert!(error.contains("missing built compiler artifact"), "{error}");
            }
            if existing_report {
                assert_eq!(fs::read(&report).unwrap(), sentinel);
            } else {
                assert!(!report.parent().unwrap().exists());
            }
        }
    }
}
