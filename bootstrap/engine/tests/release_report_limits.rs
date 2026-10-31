use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "oxide-release-report-limits-{}-{:032x}",
            std::process::id(),
            rand::random::<u128>()
        ));
        fs::create_dir_all(root.join("compiler")).unwrap();
        fs::write(root.join("compiler/ooxc.oox"), "fn main() {}\n").unwrap();
        fs::write(root.join("app.oox"), "fn main() {}\n").unwrap();
        fs::write(
            root.join("oox.pkg"),
            "name \"fixture\"\nversion \"0.1.0\"\nmain \"app.oox\"\napplication \"app.oox\"\n",
        )
        .unwrap();
        fs::create_dir_all(root.join("runtime")).unwrap();
        fs::write(
            root.join("runtime/host-abi-v1.manifest"),
            include_bytes!("../../../runtime/host-abi-v1.manifest"),
        )
        .unwrap();
        Self(root)
    }

    fn report(&self, directory: &str, extension: &str) -> PathBuf {
        let parent = self.0.join("build").join(directory);
        fs::create_dir_all(&parent).unwrap();
        parent.join(format!("fixture-0.1.0.{extension}"))
    }

    fn audit(&self) -> Output {
        self.run(&["release-audit", "--json"])
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_with_timeout(args, Duration::from_secs(5))
    }

    fn run_with_timeout(&self, args: &[&str], timeout: Duration) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&self.0)
            .env_clear()
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + timeout;
        loop {
            if child.try_wait().unwrap().is_some() {
                return child.wait_with_output().unwrap();
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let output = child.wait_with_output().unwrap();
                panic!("audit did not refuse report input within deadline: {output:?}");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn detail(output: Output, id: &str) -> String {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["passed"], false);
    let check = report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|check| check["id"] == id)
        .unwrap();
    assert_eq!(check["passed"], false);
    check["detail"].as_str().unwrap().to_owned()
}

#[test]
fn security_payment_audit_refuses_private_policy_missing_values_and_public_shadows() {
    let fixture = Fixture::new();
    let path = fixture.0.join("oox.pkg");
    let original = fs::read_to_string(&path).unwrap();
    let common = format!("{original}harness \"profile.ooxh\"\nserve_harness \"profile.ooxh\"\nsecret payment.provider_secret \"CREDENTIAL_REF\"\n");
    let private = format!("{common}secret payment.provider_api_url \"ENDPOINT_REF\"\nsecret payment.checkout_origin \"ORIGIN_REF\"\nsecret payment.provider_name \"NAME_REF\"\n");
    fs::write(&path, &private).unwrap();
    let profile = fixture.0.join("profile.ooxh");
    let public = "name \"audit\"\nset payment.provider_api_url \"https://payments.example.test/v1/checkout\"\nset payment.checkout_origin \"https://checkout.example.test\"\nset payment.provider_name \"provider-test\"\ncheck parse must-not-execute.oox\n";
    for harness in ["name \"audit\"\ncheck parse must-not-execute.oox\n", public] {
        fs::write(&profile, harness).unwrap();
        let output = fixture.run(&["security-audit"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.contains("security fail: payment.provider:"),
            "{stdout}"
        );
        assert!(!stdout.contains("provider checkout is disabled"));
        let report =
            fs::read_to_string(fixture.0.join("build/security/fixture-0.1.0.security")).unwrap();
        assert!(report.contains("payment.provider,fail,"));
        assert_eq!(fs::read_to_string(&profile).unwrap(), harness);
        assert_eq!(fs::read_to_string(&path).unwrap(), private);
    }
    fs::write(&path, &common).unwrap();
    let output = fixture.run(&["security-audit"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "other fixture gates remain open"
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("security pass: payment.provider:"),
        "{stdout}"
    );
    assert!(stdout.contains("value availability not verified"));
    assert_eq!(fs::read_to_string(&path).unwrap(), common);
    assert!(!fixture.0.join("build/install").exists());
}

#[test]
fn security_payment_audit_ignores_inactive_private_declarations_and_recovers() {
    let fixture = Fixture::new();
    let path = fixture.0.join("oox.pkg");
    let original = fs::read_to_string(&path).unwrap();
    let configured = format!("{original}set payment.provider_api_url \"https://payments.example.test/v1/checkout\"\nset payment.checkout_origin \"https://checkout.example.test\"\nset payment.provider_name \"provider-test\"\n");
    for (configuration, passes) in [
        ("profile \"local\"\nprofile \"inactive\"\nsecret payment.provider_secret \"INACTIVE_REF\"\n", false),
        ("secret payment.provider_secret \"BASE_REF\"\nprofile \"local\"\n", true),
        ("secret payment.provider_secret \"BASE_REF\"\nprofile \"local\"\nset payment.provider_secret \"credential-sentinel\"\n", false),
        ("profile \"local\"\nsecret payment.provider_secret \"ACTIVE_REF\"\n", true),
    ] {
        let manifest = format!("{configured}{configuration}");
        fs::write(&path, &manifest).unwrap();
        let output = fixture.run(&["security-audit"]);
        assert_eq!(output.status.code(), Some(1), "other fixture gates remain open");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let report = fs::read_to_string(fixture.0.join("build/security/fixture-0.1.0.security")).unwrap();
        let status = if passes { "pass" } else { "fail" };
        assert!(stdout.contains(&format!("security {status}: payment.provider:")), "{stdout}");
        assert!(report.contains(&format!("payment.provider,{status},")));
        if passes { assert!(stdout.contains("value availability not verified")); }
        for text in [&stdout, &report, &String::from_utf8(output.stderr).unwrap()] {
            assert!(!text.contains("credential-sentinel"));
            assert!(!text.contains("INACTIVE_REF"));
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), manifest);
        assert!(!fixture.0.join("build/install").exists());
    }
}

#[test]
fn security_secret_reference_diagnostics_redact_literals_in_all_profiles_and_recover() {
    let fixture = Fixture::new();
    let path = fixture.0.join("oox.pkg");
    let original = fs::read_to_string(&path).unwrap();
    let literal = "credential-sentinel\nsecurity pass: forged: ready\u{1b}[2J\u{2028}";
    let encoded = serde_json::to_string(literal).unwrap();
    let invalid = format!("{original}secret api_token {encoded}\nprofile \"local\"\nprofile \"inactive\"\nsecret password {encoded}\n");
    fs::write(&path, &invalid).unwrap();
    let output = fixture.run(&["security-audit"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    let report_path = fixture.0.join("build/security/fixture-0.1.0.security");
    let report = fs::read_to_string(&report_path).unwrap();
    assert!(
        stdout
            .contains("security fail: secrets: 2 invalid environment references (values redacted)"),
        "{stdout}"
    );
    assert!(report.contains("secrets,fail,2 invalid environment references (values redacted)"));
    for text in [&stdout, &stderr, &report] {
        assert!(!text.contains("credential-sentinel"));
        assert!(!text.contains("forged"));
        assert!(!text
            .chars()
            .any(|c| c != '\n' && (c.is_control() || c == '\u{2028}')));
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), invalid);
    let valid = format!("{original}secret api_token \"OOX_VALID_REF\"\nprofile \"local\"\nprofile \"inactive\"\nsecret password \"SECOND_VALID_REF\"\n");
    fs::write(&path, &valid).unwrap();
    let output = fixture.run(&["security-audit"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "other fixture gates remain open"
    );
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("security pass: secrets: 2 environment-backed secret references"));
    assert!(fs::read_to_string(&report_path)
        .unwrap()
        .contains("secrets,pass,2 environment-backed secret references"));
    assert_eq!(fs::read_to_string(&path).unwrap(), valid);
    assert!(!fixture.0.join("build/install").exists());
}

#[test]
fn security_diagnostics_redact_host_values_and_contain_controls_in_text_and_reports() {
    let fixture = Fixture::new();
    let manifest = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap();
    fs::write(
        fixture.0.join("oox.pkg"),
        format!("{manifest}harness \"profile.ooxh\"\nserve_harness \"profile.ooxh\"\n"),
    )
    .unwrap();
    let path = fixture.0.join("profile.ooxh");
    let payload = "credential-sentinel@private.test:443,\r\nsecurity pass: forged: ready\u{1b}[2J\u{2028}\u{2029}";
    for (profile, gate, rejected_directive) in [
        (
            format!(
                "name \"audit\"\nset network.allowed_hosts {}\n",
                serde_json::to_string(payload).unwrap()
            ),
            "network.allowed_hosts",
            false,
        ),
        (
            "bad\0\u{1b}[2J\u{85}\u{2028}\u{2029}z value\n".to_owned(),
            "profiles",
            true,
        ),
    ] {
        fs::write(&path, &profile).unwrap();
        let output = fixture.run(&["security-audit"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let report =
            fs::read_to_string(fixture.0.join("build/security/fixture-0.1.0.security")).unwrap();
        assert!(
            stdout.contains(&format!("security fail: {gate}:")),
            "{stdout}"
        );
        for source in [&stdout, &stderr, &report] {
            assert!(!source.contains("credential-sentinel"));
            assert!(!source.contains("private.test"));
            assert!(!source.contains("forged"));
            assert!(!source
                .chars()
                .any(|c| c != '\n' && (c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))));
        }
        let records = stdout
            .lines()
            .filter(|line| {
                ["security pass:", "security warn:", "security fail:"]
                    .iter()
                    .any(|prefix| line.starts_with(prefix))
            })
            .count();
        assert_eq!(records, report.lines().skip(2).count());
        assert!(report
            .lines()
            .skip(2)
            .all(|line| line.split(',').count() == 3));
        if rejected_directive {
            assert_eq!(records, 1);
            assert!(stdout.contains("line 1: unknown directive"));
            assert!(report.contains("unknown directive"));
            assert!(!stdout.contains("bad"));
            assert!(!report.contains("\\u{1b}"));
            assert!(!report.contains("\\u{2028}"));
        } else {
            assert!(stdout.contains("2 invalid outbound host entries (values redacted)"));
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), profile);
        assert!(!fixture.0.join("build/install").exists());
    }
    fs::write(
        &path,
        "name \"recovered\"\nset network.allowed_hosts \"\"\n",
    )
    .unwrap();
    let output = fixture.run(&["security-audit"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "other fixture security gates remain open"
    );
    assert!(String::from_utf8(output.stdout).unwrap().contains(
        "security pass: network.allowed_hosts: outbound application requests are disabled"
    ));
}

#[test]
fn security_audit_checks_effective_served_harness_options_and_recovers() {
    let fixture = Fixture::new();
    fs::create_dir_all(fixture.0.join("stdlib")).unwrap();
    fs::create_dir_all(fixture.0.join("examples")).unwrap();
    fs::create_dir_all(fixture.0.join("scripts")).unwrap();
    fs::write(
        fixture.0.join("scripts/oox_onnx_image.py"),
        "raise RuntimeError('must not execute during audit')\n",
    )
    .unwrap();
    fs::write(fixture.0.join("stdlib/security.oox"), "").unwrap();
    fs::write(fixture.0.join("examples/media.oox"), "").unwrap();
    let mut manifest = "name \"fixture\"\nversion \"0.1.0\"\nmain \"app.oox\"\napplication \"app.oox\"\nlibrary \"stdlib/security.oox\"\nlibrary \"examples/media.oox\"\nharness \"profile.ooxh\"\nserve_harness \"profile.ooxh\"\n".to_owned();
    for (key, value) in [
        ("server.max_request_bytes", "1024"),
        ("server.read_timeout_ms", "1000"),
        ("server.write_timeout_ms", "1000"),
        ("server.rate_limit_requests", "1"),
        ("server.rate_limit_window_ms", "1000"),
        ("server.rate_limit_buckets", "1"),
        ("server.peer_health_ttl_ms", "1000"),
        ("runtime.max_output_bytes", "1024"),
        ("runtime.max_execution_ms", "1000"),
        ("media.max_bytes", "512"),
        ("network.allowed_hosts", ""),
        ("model.retry_attempts", "1"),
        ("jobs.max_active", "1"),
        ("jobs.stream_timeout_ms", "1000"),
        ("jobs.stream_heartbeat_ms", "1000"),
        ("jobs.image_timeout_ms", "1000"),
        ("jobs.retention_ms", "1000"),
        ("jobs.progress_retention_ms", "1000"),
    ] {
        manifest.push_str(&format!("set {key} \"{value}\"\n"));
    }
    manifest.push_str("model \"image\" \"diffusion://onnx/declared\"\nprofile \"production\"\n");
    fs::write(fixture.0.join("oox.pkg"), &manifest).unwrap();
    let profile = fixture.0.join("profile.ooxh");
    let valid = "name \"served\"\ncheck parse never-executed.oox\n";
    fs::write(&profile, valid).unwrap();
    let release_security_passes = || {
        let output = fixture.audit();
        assert_eq!(
            output.status.code(),
            Some(1),
            "fixture is not a complete release"
        );
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["passed"], false);
        report["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["id"] == "security_report")
            .unwrap()["passed"]
            == true
    };
    let output = fixture.run(&["security-audit"]);
    assert!(output.status.success(), "{output:?}");
    assert!(release_security_passes());
    for (body, gate) in [
        (
            "name \"served\"\nset runtime.max_instruction_steps \"50000001\"\n",
            "runtime.max_instruction_steps",
        ),
        (
            "name \"served\"\nset runtime.max_call_depth \"17\"\n",
            "runtime.max_call_depth",
        ),
        (
            "name \"served\"\nset runtime.max_call_depth \"redaction-sentinel\"\n",
            "runtime.max_call_depth",
        ),
        (
            "name \"served\"\nset server.max_request_bytes \"0\"\n",
            "server.max_request_bytes",
        ),
        (
            "name \"served\"\nset network.allowed_hosts \"*\"\n",
            "network.allowed_hosts",
        ),
        (
            "name \"served\"\nset api_token \"redaction-sentinel\"\n",
            "plain_settings",
        ),
        (
            "name \"served\"\nset model.image \"https://redaction-sentinel@example.test/model\"\n",
            "models",
        ),
        (
            "name \"served\"\nset model.image \"ollama://served\"\n",
            "model.digests",
        ),
        (
            "name \"served\"\nset model.image \"embedding://ollama/served\"\n",
            "model.digests",
        ),
        (
            "name \"served\"\nset model.image.digest \"redaction-sentinel\"\n",
            "model.digests",
        ),
        ("name \"redaction-sentinel\"\nname \"second\"\n", "profiles"),
        ("set  \"redaction-sentinel\"\n", "profiles"),
    ] {
        fs::write(&profile, body).unwrap();
        let output = fixture.run(&["security-audit"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.contains(&format!("security fail: {gate}:")),
            "{stdout}"
        );
        assert!(!stdout.contains("redaction-sentinel"));
        let report =
            fs::read_to_string(fixture.0.join("build/security/fixture-0.1.0.security")).unwrap();
        assert!(!report.contains("redaction-sentinel"));
        assert!(
            !release_security_passes(),
            "fresh failure evidence must not pass release admission"
        );
        assert_eq!(fs::read_to_string(&profile).unwrap(), body);
    }
    let bounded = format!("{valid}set runtime.max_instruction_steps \"50000000\"\nset runtime.max_call_depth \"16\"\n");
    fs::write(&profile, &bounded).unwrap();
    assert!(fixture.run(&["security-audit"]).status.success());
    assert!(release_security_passes());
    assert_eq!(fs::read_to_string(&profile).unwrap(), bounded);
    for dependency in ["ollama://served", "embedding://ollama/served"] {
        let pinned = format!("name \"served\"\nset model.image \"{dependency}\"\nset model.image.digest \"{}\"\ncheck parse never-executed.oox\n", "a".repeat(64));
        fs::write(&profile, &pinned).unwrap();
        let output = fixture.run(&["security-audit"]);
        assert!(output.status.success(), "{output:?}");
        assert!(release_security_passes());
        assert_eq!(fs::read_to_string(&profile).unwrap(), pinned);
    }
    fs::write(&profile, valid).unwrap();
    let output = fixture.run(&["security-audit"]);
    assert!(output.status.success(), "{output:?}");
    assert!(release_security_passes());
    assert_eq!(fs::read_to_string(&profile).unwrap(), valid);
    assert_eq!(
        fs::read_to_string(fixture.0.join("oox.pkg")).unwrap(),
        manifest
    );
    assert!(!fixture.0.join("build/install").exists());
}

#[test]
fn harness_context_cli_refuses_ambiguous_declarations_before_execution_and_recovers() {
    let fixture = Fixture::new();
    let path = fixture.0.join("profile.ooxh");
    for (declarations, expected) in [
        (
            "name \"sentinel-first\"\nname \"sentinel-first\"",
            "duplicate harness name",
        ),
        (
            "name \"sentinel-first\"\nname \"sentinel-second\"",
            "duplicate harness name",
        ),
        (
            "name \"\"\nname \"sentinel-second\"",
            "duplicate harness name",
        ),
        (
            "set hidden.key \"sentinel-first\"\nset hidden.key \"sentinel-first\"",
            "duplicate harness setting",
        ),
        (
            "set hidden.key \"sentinel-first\"\nset hidden.key \"sentinel-second\"",
            "duplicate harness setting",
        ),
        (
            "set hidden.key \"sentinel-first\"\nset hidden.key\t \"sentinel-second\"",
            "duplicate harness setting",
        ),
        ("set  \"sentinel-first\"", "empty harness setting key"),
        ("set \t \"sentinel-first\"", "empty harness setting key"),
    ] {
        let profile = format!("check parse never-read.oox\n{declarations}\n");
        fs::write(&path, &profile).unwrap();
        for args in [
            vec!["harness", "profile.ooxh"],
            vec!["run", "app.oox", "--harness", "profile.ooxh"],
        ] {
            let output = fixture.run(&args);
            assert_eq!(
                output.status.code(),
                Some(if args[0] == "run" { 2 } else { 1 }),
                "{output:?}"
            );
            let error = String::from_utf8(output.stderr).unwrap();
            assert!(error.contains(expected), "{error}");
            for value in ["sentinel", "hidden.key", "never-read.oox"] {
                assert!(!error.contains(value), "{error}");
            }
            assert!(!String::from_utf8(output.stdout).unwrap().contains("PASS"));
            assert_eq!(fs::read_to_string(&path).unwrap(), profile);
            assert!(!fixture.0.join("build").exists());
        }
    }
    let valid = "name \"recovered\"\nset harness.unique \"value\"\ncheck parse app.oox\ncheck parse app.oox\n";
    fs::write(&path, valid).unwrap();
    for args in [
        vec!["harness", "profile.ooxh"],
        vec!["run", "app.oox", "--harness", "profile.ooxh"],
    ] {
        let output = fixture.run(&args);
        assert!(output.status.success(), "{output:?}");
    }
    assert_eq!(fs::read_to_string(path).unwrap(), valid);
    assert_eq!(
        fs::read_to_string(fixture.0.join("app.oox")).unwrap(),
        "fn main() {}\n"
    );
}

#[test]
fn shared_import_cli_bounds_source_bytes_and_utf8_without_rewriting_inputs() {
    for imported in [false, true] {
        let fixture = Fixture::new();
        if imported {
            fs::write(
                fixture.0.join("app.oox"),
                "import \"library.oox\"; fn main() {}\n",
            )
            .unwrap();
        }
        let path = fixture
            .0
            .join(if imported { "library.oox" } else { "app.oox" });
        for bytes in [vec![b' '; 4 * 1024 * 1024 + 1], vec![0xff]] {
            fs::write(&path, &bytes).unwrap();
            for command in ["parse", "run"] {
                let output = fixture.run(&[command, "app.oox"]);
                assert_eq!(
                    output.status.code(),
                    Some(1),
                    "{imported}/{command}: {output:?}"
                );
                assert!(String::from_utf8(output.stderr)
                    .unwrap()
                    .contains(if bytes[0] == 0xff {
                        "invalid UTF-8 import source"
                    } else {
                        "import source byte limit exceeded (max 4194304)"
                    }));
                assert_eq!(fs::read(&path).unwrap(), bytes);
                assert!(!fixture.0.join("build").exists());
            }
        }
        let mut exact = "fn main() {}\n".to_string();
        exact.push_str(&" ".repeat(4 * 1024 * 1024 - exact.len()));
        fs::write(&path, &exact).unwrap();
        let output = fixture.run(&["parse", "app.oox"]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(fs::read_to_string(path).unwrap(), exact);
        assert!(!fixture.0.join("build").exists());
    }
}

#[cfg(unix)]
#[test]
fn shared_import_cli_refuses_nonregular_entry_and_imports_and_recovers() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::symlink;
    for imported in [false, true] {
        for kind in ["fifo", "directory", "missing", "dangling"] {
            let fixture = Fixture::new();
            let path = fixture
                .0
                .join(if imported { "library.oox" } else { "app.oox" });
            if imported {
                fs::write(
                    fixture.0.join("app.oox"),
                    "import \"library.oox\"; fn main() {}\n",
                )
                .unwrap();
            } else {
                fs::remove_file(&path).unwrap();
            }
            match kind {
                "fifo" => {
                    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
                }
                "directory" => fs::create_dir(&path).unwrap(),
                "dangling" => symlink("absent", &path).unwrap(),
                "missing" => {}
                _ => unreachable!(),
            }
            for command in ["parse", "run"] {
                let output = fixture.run(&[command, "app.oox"]);
                assert_eq!(
                    output.status.code(),
                    Some(1),
                    "{imported}/{kind}/{command}: {output:?}"
                );
                let error = String::from_utf8(output.stderr).unwrap();
                assert!(
                    error.contains(if matches!(kind, "fifo" | "directory") {
                        "import source must be a regular file"
                    } else if imported {
                        "missing import"
                    } else {
                        "No such file"
                    }),
                    "{error}"
                );
                assert!(!fixture.0.join("build").exists());
            }
            match kind {
                "directory" => fs::remove_dir(&path).unwrap(),
                "missing" => {}
                _ => fs::remove_file(&path).unwrap(),
            }
            let target = fixture.0.join("regular.oox");
            let body = "fn main() {}\n";
            fs::write(&target, body).unwrap();
            symlink("regular.oox", &path).unwrap();
            let output = fixture.run(&["parse", "app.oox"]);
            assert!(output.status.success(), "{output:?}");
            assert_eq!(fs::read_to_string(target).unwrap(), body);
            assert!(!fixture.0.join("build").exists());
        }
    }
}

#[test]
fn harness_typecheck_cli_bounds_entries_before_source_reads_and_recovers() {
    let fixture = Fixture::new();
    let profile = fixture.0.join("profile.ooxh");
    let exact = format!("check typecheck {}\n", "empty.oox ".repeat(1024));
    fs::write(
        &profile,
        format!(
            "check parse never-read.oox\ncheck typecheck {}\n",
            "missing.oox ".repeat(1025)
        ),
    )
    .unwrap();
    let before = fs::read(&profile).unwrap();
    let output = fixture.run(&["harness", "profile.ooxh"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("1024 source entry limit"));
    assert_eq!(fs::read(&profile).unwrap(), before);
    assert!(!fixture.0.join("build").exists());
    fs::write(fixture.0.join("empty.oox"), "").unwrap();
    fs::write(&profile, &exact).unwrap();
    let output = fixture.run(&["harness", "profile.ooxh"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(fs::read_to_string(profile).unwrap(), exact);
    assert!(!fixture.0.join("build").exists());
}

#[test]
fn harness_typecheck_cli_bounds_aggregate_source_bytes_and_recovers() {
    let fixture = Fixture::new();
    let profile = fixture.0.join("profile.ooxh");
    let text = " ".repeat(8 * 1024 * 1024);
    for index in 0..4 {
        fs::write(fixture.0.join(format!("part-{index}.oox")), &text).unwrap();
    }
    let tail = fixture.0.join("tail.oox");
    fs::write(&tail, " ").unwrap();
    let definition = "check typecheck part-0.oox part-1.oox part-2.oox part-3.oox tail.oox\n";
    fs::write(&profile, definition).unwrap();
    let output = fixture.run_with_timeout(&["harness", "profile.ooxh"], Duration::from_secs(15));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("33554432 aggregate bytes"));
    assert_eq!(fs::read_to_string(&tail).unwrap(), " ");
    assert_eq!(fs::read_to_string(&profile).unwrap(), definition);
    assert!(!fixture.0.join("build").exists());
    fs::write(&tail, "").unwrap();
    let output = fixture.run_with_timeout(&["harness", "profile.ooxh"], Duration::from_secs(15));
    assert!(output.status.success(), "{output:?}");
    for index in 0..4 {
        assert_eq!(
            fs::metadata(fixture.0.join(format!("part-{index}.oox")))
                .unwrap()
                .len(),
            text.len() as u64
        );
    }
    assert_eq!(fs::read_to_string(profile).unwrap(), definition);
    assert!(!fixture.0.join("build").exists());
}

#[test]
fn harness_cli_bounds_definitions_and_context_before_execution_and_recovers() {
    let fixture = Fixture::new();
    let path = fixture.0.join("profile.ooxh");
    let commands = [
        vec!["harness", "profile.ooxh"],
        vec!["run", "app.oox", "--harness", "profile.ooxh"],
    ];
    for bytes in [vec![b'#'; 8 * 1024 * 1024 + 1], vec![0xff]] {
        fs::write(&path, &bytes).unwrap();
        for args in &commands {
            let output = fixture.run(args);
            assert_eq!(
                output.status.code(),
                Some(if args[0] == "run" { 2 } else { 1 }),
                "{output:?}"
            );
            let error = String::from_utf8(output.stderr).unwrap();
            assert!(
                error.contains(if bytes[0] == 0xff {
                    "UTF-8"
                } else {
                    "exceeds 8388608 byte limit"
                }),
                "{error}"
            );
            assert_eq!(fs::read(&path).unwrap(), bytes);
            assert!(!fixture.0.join("build").exists());
        }
    }
    let mut exact = "name \"recovered\"\n#".to_owned();
    exact.push_str(&"x".repeat(8 * 1024 * 1024 - exact.len()));
    fs::write(&path, &exact).unwrap();
    for args in &commands {
        assert!(fixture.run(args).status.success());
    }
    assert_eq!(fs::read_to_string(path).unwrap(), exact);
}

#[test]
fn harness_cli_bounds_direct_parse_vm_and_typecheck_sources_and_recovers() {
    let fixture = Fixture::new();
    let profile = fixture.0.join("profile.ooxh");
    let source = fixture.0.join("check.oox");
    for mode in ["parse", "vm", "typecheck"] {
        let definition = format!("check {mode} check.oox\n");
        fs::write(&profile, &definition).unwrap();
        for bytes in [vec![b' '; 8 * 1024 * 1024 + 1], vec![0xff]] {
            fs::write(&source, &bytes).unwrap();
            let output = fixture.run(&["harness", "profile.ooxh"]);
            assert_eq!(output.status.code(), Some(1), "{mode}: {output:?}");
            let error = String::from_utf8(output.stderr).unwrap();
            assert!(
                error.contains(if bytes[0] == 0xff {
                    "UTF-8"
                } else {
                    "exceeds 8388608 byte limit"
                }),
                "{mode}: {error}"
            );
            assert_eq!(fs::read(&source).unwrap(), bytes);
        }
        fs::write(&source, "fn main() {}\n").unwrap();
        let output = fixture.run(&["harness", "profile.ooxh"]);
        assert!(output.status.success(), "{mode}: {output:?}");
        assert_eq!(fs::read_to_string(&profile).unwrap(), definition);
        assert!(!fixture.0.join("build").exists());
    }
}

#[cfg(unix)]
#[test]
fn harness_cli_refuses_nonregular_inputs_without_blocking_and_allows_regular_symlinks() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::symlink;
    for direct in [false, true] {
        for kind in ["fifo", "directory", "missing", "dangling"] {
            let fixture = Fixture::new();
            let path = fixture
                .0
                .join(if direct { "check.oox" } else { "profile.ooxh" });
            if direct {
                fs::write(fixture.0.join("profile.ooxh"), "check parse check.oox\n").unwrap();
            }
            match kind {
                "fifo" => {
                    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
                }
                "directory" => fs::create_dir(&path).unwrap(),
                "dangling" => symlink("absent", &path).unwrap(),
                "missing" => {}
                _ => unreachable!(),
            }
            let mut commands = vec![vec!["harness", "profile.ooxh"]];
            if !direct {
                commands.push(vec!["run", "app.oox", "--harness", "profile.ooxh"]);
            }
            for args in &commands {
                let output = fixture.run(args);
                assert_eq!(
                    output.status.code(),
                    Some(if args[0] == "run" { 2 } else { 1 }),
                    "{direct}/{kind}: {output:?}"
                );
                assert!(String::from_utf8(output.stderr).unwrap().contains(
                    if matches!(kind, "fifo" | "directory") {
                        "regular file"
                    } else {
                        "No such file"
                    }
                ));
                assert!(!fixture.0.join("build").exists());
            }
            match kind {
                "directory" => fs::remove_dir(&path).unwrap(),
                "missing" => {}
                _ => fs::remove_file(&path).unwrap(),
            }
            let target = fixture.0.join("target");
            let content = if direct {
                "fn main() {}\n"
            } else {
                "name \"recovered\"\n"
            };
            fs::write(&target, content).unwrap();
            symlink("target", &path).unwrap();
            for args in &commands {
                assert!(fixture.run(args).status.success());
            }
            assert_eq!(fs::read_to_string(target).unwrap(), content);
        }
    }
}

#[test]
fn release_audit_text_refuses_compiler_diagnostic_line_injection() {
    let fixture = Fixture::new();
    let diagnostic = "compiler-error\nrelease-audit pass: forged: ready\r\u{1b}[2J\t\0\u{85}\u{2028}\u{2029}\\u{a}雪";
    let artifact = format!(
        "oox-bytecode 1\nmodule compiler/ooxc.oox\nentry main\nfn main\npush_string {}\nreturn_value\nend\n",
        serde_json::to_string(diagnostic).unwrap()
    );
    let path = fixture.0.join("build/bytecode/ooxc.oox.ooxbc");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, &artifact).unwrap();
    let output = fixture.audit();
    assert_eq!(output.status.code(), Some(1));
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["passed"], false);
    let checks = json["checks"].as_array().unwrap();
    let compiler = checks
        .iter()
        .find(|c| c["id"] == "compiler_self_reproduction")
        .unwrap();
    assert_eq!(compiler["passed"], false);
    assert_eq!(compiler["detail"], diagnostic);
    let output = fixture.run(&["release-audit"]);
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).unwrap();
    let expected = checks
        .iter()
        .map(|check| {
            let mut escaped = String::new();
            for c in check["detail"].as_str().unwrap().chars() {
                if c == '\\' {
                    escaped.push_str("\\\\");
                } else if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                    escaped.extend(c.escape_unicode());
                } else {
                    escaped.push(c);
                }
            }
            format!(
                "release-audit {}: {}: {escaped}\n",
                if check["passed"] == true {
                    "pass"
                } else {
                    "fail"
                },
                check["id"].as_str().unwrap()
            )
        })
        .collect::<String>();
    assert_eq!(text, expected);
    assert_eq!(text.lines().count(), checks.len());
    assert!(!text
        .lines()
        .any(|line| line.starts_with("release-audit pass: forged:")));
    assert!(!text
        .chars()
        .any(|c| c != '\n' && (c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))));
    assert!(text.contains("compiler-error\\u{a}release-audit pass: forged:"));
    assert!(text.contains("\\u{1b}[2J"));
    assert!(text.contains("\\\\u{a}雪"));
    assert_eq!(fs::read_to_string(path).unwrap(), artifact);
    assert!(!fixture.0.join("build/release").exists());
    assert!(!fixture.0.join("build/install").exists());
}

#[cfg(unix)]
#[test]
fn report_producers_refuse_unsafe_leaves_and_recover_without_temporary_files() {
    use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
    for (command, directory) in [("security-audit", "security"), ("staging-audit", "staging")] {
        for kind in ["symlink", "hardlink", "fifo", "directory"] {
            let fixture = Fixture::new();
            let path = fixture.report(directory, directory);
            let sentinel = fixture.0.join("sentinel");
            fs::write(&sentinel, b"preserved evidence").unwrap();
            match kind {
                "symlink" => symlink(&sentinel, &path).unwrap(),
                "hardlink" => fs::hard_link(&sentinel, &path).unwrap(),
                "directory" => fs::create_dir(&path).unwrap(),
                "fifo" => {
                    use std::os::unix::ffi::OsStrExt;
                    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
                }
                _ => unreachable!(),
            }
            let before = fs::symlink_metadata(&path).unwrap();
            let args = if command == "staging-audit" {
                vec![command, "evidence"]
            } else {
                vec![command]
            };
            let output = fixture.run(&args);
            assert_eq!(
                output.status.code(),
                Some(1),
                "{command}/{kind}: {output:?}"
            );
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("failed to write"),
                "{output:?}"
            );
            assert_eq!(fs::read(&sentinel).unwrap(), b"preserved evidence");
            assert_eq!(fs::symlink_metadata(&path).unwrap().ino(), before.ino());
            let no_temporaries = || {
                assert!(fs::read_dir(path.parent().unwrap())
                    .unwrap()
                    .all(|entry| !entry
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".oox-report-")))
            };
            no_temporaries();
            if kind == "directory" {
                fs::remove_dir(&path).unwrap();
            } else {
                fs::remove_file(&path).unwrap();
            }
            let output = fixture.run(&args);
            assert!(
                !String::from_utf8_lossy(&output.stderr).contains("failed to write"),
                "{output:?}"
            );
            let metadata = fs::symlink_metadata(&path).unwrap();
            assert!(metadata.is_file());
            assert_eq!(metadata.nlink(), 1);
            assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
            assert!(fs::read_to_string(&path)
                .unwrap()
                .contains("package_sha256="));
            if command == "staging-audit" {
                assert_eq!(output.status.code(), Some(1));
                assert!(fs::read_to_string(&path).unwrap().contains("status=failed"));
            }
            no_temporaries();
        }
    }
}

#[test]
fn release_audit_refuses_oversized_csv_reports_without_modifying_them() {
    for (directory, extension, id) in [
        ("bench", "bench.csv", "bench_report"),
        ("load", "load.csv", "load_report"),
        ("security", "security", "security_report"),
    ] {
        let fixture = Fixture::new();
        let path = fixture.report(directory, extension);
        let oversized = 8 * 1024 * 1024 + 1;
        fs::File::create(&path).unwrap().set_len(oversized).unwrap();
        assert!(detail(fixture.audit(), id).contains("8388608 byte limit"));
        assert_eq!(fs::metadata(&path).unwrap().len(), oversized);
        fs::write(&path, "small invalid report\n").unwrap();
        assert!(!detail(fixture.audit(), id).contains("byte limit"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "small invalid report\n");
    }
}

#[test]
fn load_report_refuses_impossible_success_rows_without_rewriting_and_recovers() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("oox.pkg"), "name \"fixture\"\nversion \"0.1.0\"\nmain \"app.oox\"\napplication \"app.oox\"\nset \"load.requests\" \"1\"\n").unwrap();
    assert_eq!(
        fixture.run(&["staging-audit", "evidence"]).status.code(),
        Some(1)
    );
    let summary = fs::read_to_string(fixture.report("staging", "staging")).unwrap();
    let digest = summary
        .lines()
        .find_map(|line| line.strip_prefix("package_sha256="))
        .unwrap();
    let path = fixture.report("load", "load.csv");
    for (bytes, micros, accepted) in [
        ("8388608", "4999999", true),
        ("8388609", "1", false),
        ("18446744073709551615", "1", false),
        ("0", "5000000", false),
        ("0", "5000001", false),
        ("0", "340282366920938463463374607431768211455", false),
        ("08388608", "0004999999", true),
    ] {
        let report = format!("package_sha256={digest}\ncaptured_unix_ms=1\npath,request,status,bytes,elapsed_us\n/health,1,200,{bytes},{micros}\nTOTAL,1,0,0,{micros}\n");
        fs::write(&path, &report).unwrap();
        let output = fixture.audit();
        assert_eq!(output.status.code(), Some(1));
        let audit: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(audit["passed"], false);
        let check = audit["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["id"] == "load_report")
            .unwrap();
        assert_eq!(check["passed"], accepted, "{bytes}/{micros}: {check}");
        assert_eq!(fs::read_to_string(&path).unwrap(), report);
    }
}

#[cfg(unix)]
#[test]
fn host_analysis_commands_refuse_unsafe_imports_preserve_outputs_and_recover() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;
    let fixture = Fixture::new();
    fs::write(fixture.0.join("oox.pkg"), "name \"fixture\"\nversion \"0.1.0\"\nmain \"app.oox\"\napplication \"app.oox\"\nlibrary \"lib.oox\"\n").unwrap();
    fs::write(
        fixture.0.join("app.oox"),
        "import \"lib.oox\";\nfn main() { helper(); }\n",
    )
    .unwrap();
    let path = fixture.0.join("lib.oox");
    let output_path = fixture.report("symbols", "symbols.json");
    fs::write(&output_path, "preserved symbol evidence\n").unwrap();
    for kind in ["oversized", "utf8", "directory", "fifo"] {
        match kind {
            "oversized" => fs::File::create(&path)
                .unwrap()
                .set_len(8 * 1024 * 1024 + 1)
                .unwrap(),
            "utf8" => fs::write(&path, [0xff]).unwrap(),
            "directory" => fs::create_dir(&path).unwrap(),
            "fifo" => {
                let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
            }
            _ => unreachable!(),
        }
        let before = fs::symlink_metadata(&path).unwrap();
        for command in ["typecheck", "symbols"] {
            let output = fixture.run(&[command]);
            assert_eq!(
                output.status.code(),
                Some(1),
                "{kind}/{command}: {output:?}"
            );
            let error = String::from_utf8_lossy(&output.stderr);
            if kind == "oversized" {
                assert!(error.contains("8388608 byte limit"), "{error}");
            }
            if kind == "fifo" || kind == "directory" {
                assert!(error.contains("regular file"), "{error}");
            }
            assert_eq!(
                fs::read_to_string(&output_path).unwrap(),
                "preserved symbol evidence\n"
            );
            let after = fs::symlink_metadata(&path).unwrap();
            assert_eq!(after.ino(), before.ino());
            assert_eq!(after.len(), before.len());
        }
        if kind == "directory" {
            fs::remove_dir(&path).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
    }
    let mut exact = "fn helper() {}\n".to_owned();
    exact.push_str(&" ".repeat(8 * 1024 * 1024 - exact.len()));
    fs::write(&path, &exact).unwrap();
    for command in ["typecheck", "symbols"] {
        let output = fixture.run_with_timeout(&[command], Duration::from_secs(30));
        assert!(output.status.success(), "{command}: {output:?}");
    }
    assert_eq!(fs::metadata(path).unwrap().len(), 8 * 1024 * 1024);
    assert!(
        serde_json::from_str::<serde_json::Value>(&fs::read_to_string(output_path).unwrap())
            .is_ok()
    );
}

#[cfg(unix)]
#[test]
fn formatter_bounds_inputs_in_check_and_write_modes_and_recovers() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{symlink, MetadataExt};
    let fixture = Fixture::new();
    let path = fixture.0.join("app.oox");
    fs::remove_file(&path).unwrap();
    for kind in ["oversized", "utf8", "directory", "fifo"] {
        match kind {
            "oversized" => fs::File::create(&path)
                .unwrap()
                .set_len(8 * 1024 * 1024 + 1)
                .unwrap(),
            "utf8" => fs::write(&path, [0xff]).unwrap(),
            "directory" => fs::create_dir(&path).unwrap(),
            "fifo" => {
                let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
            }
            _ => unreachable!(),
        }
        let before = fs::symlink_metadata(&path).unwrap();
        let manifest = fs::read(fixture.0.join("oox.pkg")).unwrap();
        for args in [vec!["fmt", "--check"], vec!["fmt"]] {
            let output = fixture.run(&args);
            assert_eq!(output.status.code(), Some(1), "{kind}: {output:?}");
            let error = String::from_utf8_lossy(&output.stderr);
            if kind == "oversized" {
                assert!(error.contains("8388608 byte limit"), "{error}");
            }
            if kind == "fifo" || kind == "directory" {
                assert!(error.contains("regular file"), "{error}");
            }
            let after = fs::symlink_metadata(&path).unwrap();
            assert_eq!(before.ino(), after.ino());
            assert_eq!(before.len(), after.len());
            if kind == "utf8" {
                assert_eq!(fs::read(&path).unwrap(), [0xff]);
            }
            assert_eq!(fs::read(fixture.0.join("oox.pkg")).unwrap(), manifest);
        }
        if kind == "directory" {
            fs::remove_dir(&path).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
    }
    let mut exact = "fn main() {}\n".to_owned();
    exact.push_str(&" ".repeat(8 * 1024 * 1024 - exact.len()));
    let target = fixture.0.join("regular-source");
    fs::write(&target, &exact).unwrap();
    symlink(&target, &path).unwrap();
    let output = fixture.run_with_timeout(&["fmt", "--check"], Duration::from_secs(30));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("fmt check failed: app.oox"),
        "{output:?}"
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), exact);
    let output = fixture.run_with_timeout(&["fmt"], Duration::from_secs(30));
    assert!(output.status.success(), "{output:?}");
    assert!(fs::symlink_metadata(&path)
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(fs::read_to_string(&target).unwrap(), "fn main() {\n\n}\n");
    let output = fixture.run(&["fmt", "--check"]);
    assert!(output.status.success(), "{output:?}");
}

#[cfg(unix)]
#[test]
fn doctor_runtime_boundary_matches_release_validation_and_recovers() {
    use sha2::{Digest, Sha256};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    fs::write(fixture.0.join("oox.pkg"), "name \"fixture\"\nversion \"0.1.0\"\nmain \"app.oox\"\napplication \"app.oox\"\nharness \"app.ooxh\"\n").unwrap();
    fs::write(fixture.0.join("app.ooxh"), "").unwrap();
    let abi = fs::read_to_string(fixture.0.join("runtime/host-abi-v1.manifest")).unwrap();
    for line in abi
        .lines()
        .filter(|line| line.starts_with("contract_harness."))
    {
        let (_, relative) = line.split_once('=').unwrap();
        let harness = fixture.0.join(relative);
        fs::create_dir_all(harness.parent().unwrap()).unwrap();
        fs::write(harness, "check parse must-not-be-opened.oox\n").unwrap();
    }
    let missing = fixture.run(&["doctor"]);
    assert!(missing.status.success(), "{missing:?}");
    assert!(String::from_utf8_lossy(&missing.stdout).contains("doctor warn: runtime boundary"));
    fixture.run(&["staging-audit", "evidence"]);
    let summary = fs::read_to_string(fixture.report("staging", "staging")).unwrap();
    let digest = summary
        .lines()
        .find_map(|line| line.strip_prefix("package_sha256="))
        .unwrap();
    let artifact = fixture.0.join("build/bytecode/ooxc.oox.ooxbc");
    fs::create_dir_all(artifact.parent().unwrap()).unwrap();
    fs::write(&artifact, "fixture artifact\n").unwrap();
    let artifact_digest = format!("{:x}", Sha256::digest(fs::read(&artifact).unwrap()));
    let abi_digest = format!(
        "{:x}",
        Sha256::digest(fs::read(fixture.0.join("runtime/host-abi-v1.manifest")).unwrap())
    );
    let valid = format!("format_version=1\ncommand_version={}\npackage_version=0.1.0\npackage_sha256={digest}\ncompiler_artifact_producer=oox-bootstrap\ncompiler_artifact=build/bytecode/ooxc.oox.ooxbc\ncompiler_artifact_sha256={artifact_digest}\nhost_abi_manifest=runtime/host-abi-v1.manifest\nhost_abi_manifest_sha256={abi_digest}\n", env!("CARGO_PKG_VERSION"));
    let valid = format!("{valid}package_name=fixture\nactive_profile=default\nsources=1\nharnesses=1\nassets=0\nmodels=0\n");
    let path = fixture.report("runtime-boundary", "boundary");
    let boundary_passes = |expected: bool| {
        let output = fixture.run(&["doctor"]);
        assert_eq!(output.status.success(), expected, "{output:?}");
        let audit = fixture.audit();
        let report: serde_json::Value = serde_json::from_slice(&audit.stdout).unwrap();
        let check = report["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == "runtime_boundary")
            .unwrap();
        assert_eq!(check["passed"], expected, "{report}");
    };
    fs::write(&path, &valid).unwrap();
    boundary_passes(true);
    for (key, value) in [
        ("package_name", "fixture"),
        ("active_profile", "default"),
        ("sources", "1"),
        ("harnesses", "1"),
        ("assets", "0"),
        ("models", "0"),
    ] {
        let field = format!("{key}={value}\n");
        for replacement in [
            String::new(),
            format!("{key}=forged\n"),
            format!("{key}=0{value}\n"),
        ] {
            let forged = valid.replace(&field, &replacement);
            fs::write(&path, &forged).unwrap();
            boundary_passes(false);
            let output = fixture.run(&["doctor"]);
            let error = String::from_utf8_lossy(&output.stderr);
            assert!(error.contains("mismatched or invalid fields:"), "{error}");
            assert!(error.contains(key), "{error}");
            assert!(!error.contains("forged"), "{error}");
            assert_eq!(fs::read_to_string(&path).unwrap(), forged);
        }
    }
    for forged in [
        "note=package_version=0.1.0\n".to_owned(),
        format!("{valid}package_version=0.1.0\n"),
        valid.replace("command_version=", "wrong_command_version="),
        valid.replace(digest, &"0".repeat(64)),
        valid.replace(&artifact_digest, &"0".repeat(64)),
        valid.replace(&abi_digest, &"0".repeat(64)),
    ] {
        fs::write(&path, &forged).unwrap();
        boundary_passes(false);
        assert_eq!(fs::read_to_string(&path).unwrap(), forged);
    }
    fs::write(&path, &valid).unwrap();
    fs::write(&artifact, "changed artifact\n").unwrap();
    boundary_passes(false);
    fs::write(&artifact, "fixture artifact\n").unwrap();
    boundary_passes(true);
    fs::remove_file(&path).unwrap();
    for kind in ["oversized", "utf8", "directory", "fifo", "dangling"] {
        match kind {
            "oversized" => fs::File::create(&path)
                .unwrap()
                .set_len(1024 * 1024 + 1)
                .unwrap(),
            "utf8" => fs::write(&path, [0xff]).unwrap(),
            "directory" => fs::create_dir(&path).unwrap(),
            "fifo" => {
                let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
            }
            "dangling" => symlink(fixture.0.join("absent"), &path).unwrap(),
            _ => unreachable!(),
        }
        boundary_passes(false);
        if kind == "directory" {
            fs::remove_dir(&path).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
    }
    let target = fixture.0.join("valid-boundary");
    fs::write(&target, &valid).unwrap();
    symlink(&target, &path).unwrap();
    boundary_passes(true);
    assert_eq!(fs::read_to_string(&target).unwrap(), valid);
}

#[test]
fn installed_record_metadata_refuses_missing_forged_fields_and_recovers() {
    let fixture = Fixture::new();
    let root = "build/install/fixture-0.1.0";
    let mut fields = vec![
        ("name", "fixture".to_owned()),
        ("version", "0.1.0".to_owned()),
        ("command_version", env!("CARGO_PKG_VERSION").to_owned()),
        ("status", "installed".to_owned()),
        ("sources", "1".to_owned()),
        ("harnesses", "0".to_owned()),
        ("assets", "0".to_owned()),
        ("models", "0".to_owned()),
        (
            "runtime_boundary",
            "build/runtime-boundary/fixture-0.1.0.boundary".to_owned(),
        ),
        (
            "release_manifest",
            "build/release/fixture-0.1.0.release".to_owned(),
        ),
        (
            "security_report",
            "build/security/fixture-0.1.0.security".to_owned(),
        ),
        (
            "bench_report",
            "build/bench/fixture-0.1.0.bench.csv".to_owned(),
        ),
        (
            "load_report",
            "build/load/fixture-0.1.0.load.csv".to_owned(),
        ),
    ];
    let metadata = fields.clone();
    fields.extend([
        ("install_root", root.to_owned()),
        ("launcher", format!("{root}/bin/oox")),
        ("command", format!("{root}/lib/oox-command")),
        ("bundle_root", format!("{root}/package")),
        ("bundle_manifest", format!("{root}/package/oox.pkg")),
        (
            "compiler_artifact",
            format!("{root}/package/build/bytecode/ooxc.oox.ooxbc"),
        ),
        (
            "host_abi_manifest",
            format!("{root}/package/runtime/host-abi-v1.manifest"),
        ),
    ]);
    let serialize = |fields: &[(&str, String)]| {
        fields
            .iter()
            .map(|(key, value)| format!("{key}={value}\n"))
            .collect::<String>()
    };
    let valid = serialize(&fields);
    let path = fixture.0.join(root).join("manifest.txt");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, &valid).unwrap();
    assert!(detail(fixture.audit(), "install_manifest").contains("metadata_valid=true"));
    for (key, value) in metadata {
        for replacement in [None, Some("forged".to_owned()), Some(format!("0{value}"))] {
            let mut changed = fields.clone();
            changed.retain(|(candidate, _)| *candidate != key);
            if let Some(value) = replacement {
                changed.push((key, value));
            }
            let body = serialize(&changed);
            fs::write(&path, &body).unwrap();
            let failure = detail(fixture.audit(), "install_manifest");
            assert!(failure.contains("metadata_valid=false"), "{failure}");
            assert!(
                failure.ends_with(&format!("metadata_fields={key}")),
                "{failure}"
            );
            assert!(!failure.contains("forged"), "{failure}");
            assert_eq!(fs::read_to_string(&path).unwrap(), body);
        }
    }
    fs::write(&path, &valid).unwrap();
    assert!(detail(fixture.audit(), "install_manifest").contains("metadata_valid=true"));
    assert!(!fixture.0.join(root).join("lib/oox-command").exists());
}

#[test]
fn release_audit_validates_every_writer_count_and_recovers_without_rewriting() {
    let fixture = Fixture::new();
    let counts = [
        ("release_sources", "sources", "1"),
        ("release_models", "models", "0"),
        ("release_assets", "assets", "0"),
        ("release_harnesses", "harnesses", "0"),
        (
            "release_linked_typecheck_sets",
            "linked_typecheck_sets",
            "0",
        ),
        ("release_profiles", "profiles", "0"),
        ("release_ir_artifacts", "ir_artifacts", "1"),
        ("release_bytecode_artifacts", "bytecode_artifacts", "1"),
    ];
    let valid = counts
        .iter()
        .map(|(_, key, value)| format!("{key}={value}\n"))
        .collect::<String>();
    let path = fixture.report("release", "release");
    let assert_counts_pass = || {
        let output = fixture.audit();
        assert_eq!(output.status.code(), Some(1));
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["totalChecks"], 29);
        assert_eq!(report["passed"], false);
        let checks = report["checks"].as_array().unwrap();
        for (id, _, _) in counts {
            assert_eq!(
                checks.iter().find(|check| check["id"] == id).unwrap()["passed"],
                true,
                "{report}"
            );
        }
        let text = fixture.run(&["release-audit"]);
        let expected = checks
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
        assert_eq!(String::from_utf8(text.stdout).unwrap(), expected);
    };
    fs::write(&path, &valid).unwrap();
    assert_counts_pass();
    for (id, key, value) in counts {
        for replacement in [
            String::new(),
            format!("{key}=2\n"),
            format!("{key}=0{value}\n"),
            format!("{key}=+{value}\n"),
            format!("{key}=forged\n"),
        ] {
            let body = valid.replace(&format!("{key}={value}\n"), &replacement);
            fs::write(&path, &body).unwrap();
            let failure = detail(fixture.audit(), id);
            assert!(failure.starts_with(&format!("{key}=")), "{failure}");
            assert!(!failure.contains("forged"), "{failure}");
            assert_eq!(fs::read_to_string(&path).unwrap(), body);
        }
    }
    fs::write(&path, &valid).unwrap();
    assert_counts_pass();
    assert_eq!(fs::read_to_string(path).unwrap(), valid);
}

#[test]
fn package_typecheck_refuses_excessive_import_depth_and_recovers() {
    let fixture = Fixture::new();
    let mut manifest = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap();
    fs::write(
        fixture.0.join("app.oox"),
        "import \"lib-0.oox\";\nfn main() {}\n",
    )
    .unwrap();
    for index in 0..128 {
        manifest.push_str(&format!("library \"lib-{index}.oox\"\n"));
        let source = if index < 127 {
            format!("import \"lib-{}.oox\";\n", index + 1)
        } else {
            String::new()
        };
        fs::write(fixture.0.join(format!("lib-{index}.oox")), source).unwrap();
    }
    fs::write(fixture.0.join("oox.pkg"), &manifest).unwrap();
    let output = fixture.run_with_timeout(&["typecheck"], Duration::from_secs(30));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("128 active source depth limit"),
        "{output:?}"
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("typecheck complete:"));
    assert_eq!(
        fs::read_to_string(fixture.0.join("oox.pkg")).unwrap(),
        manifest
    );
    assert_eq!(
        fs::read_to_string(fixture.0.join("lib-126.oox")).unwrap(),
        "import \"lib-127.oox\";\n"
    );
    fs::write(fixture.0.join("lib-126.oox"), "").unwrap();
    let output = fixture.run_with_timeout(&["typecheck"], Duration::from_secs(30));
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("typecheck complete:"));
}

#[test]
fn typecheck_set_bounds_aggregate_source_bytes_and_recovers() {
    let fixture = Fixture::new();
    let names = ["one.oox", "two.oox", "three.oox", "four.oox"];
    let exact = " ".repeat(8 * 1024 * 1024);
    for name in names {
        fs::write(fixture.0.join(name), &exact).unwrap();
    }
    fs::write(fixture.0.join("overflow.oox"), " ").unwrap();
    let output = fixture.run_with_timeout(
        &[
            "typecheck-set",
            "one.oox",
            "two.oox",
            "three.oox",
            "four.oox",
            "overflow.oox",
        ],
        Duration::from_secs(30),
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("33554432 aggregate bytes"),
        "{output:?}"
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("typecheck set:"));
    assert_eq!(
        fs::read_to_string(fixture.0.join("overflow.oox")).unwrap(),
        " "
    );
    for name in names {
        assert_eq!(
            fs::metadata(fixture.0.join(name)).unwrap().len(),
            8 * 1024 * 1024
        );
    }
    let output = fixture.run_with_timeout(
        &[
            "typecheck-set",
            "one.oox",
            "two.oox",
            "three.oox",
            "four.oox",
            "one.oox",
        ],
        Duration::from_secs(30),
    );
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("typecheck set:"));
    fs::write(fixture.0.join("overflow.oox"), "").unwrap();
    let output = fixture.run_with_timeout(
        &[
            "typecheck-set",
            "one.oox",
            "two.oox",
            "three.oox",
            "four.oox",
            "overflow.oox",
        ],
        Duration::from_secs(30),
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn package_analysis_budget_refusal_preserves_symbols_and_recovers() {
    let fixture = Fixture::new();
    let mut manifest = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap();
    let exact = " ".repeat(8 * 1024 * 1024);
    for name in ["one.oox", "two.oox", "three.oox", "four.oox"] {
        fs::write(fixture.0.join(name), &exact).unwrap();
        manifest.push_str(&format!("library \"{name}\"\n"));
    }
    fs::write(fixture.0.join("overflow.oox"), " ").unwrap();
    manifest.push_str("library \"overflow.oox\"\n");
    fs::write(fixture.0.join("oox.pkg"), &manifest).unwrap();
    let report = fixture.report("symbols", "symbols.json");
    fs::write(&report, "preserved symbols\n").unwrap();
    for command in ["symbols", "typecheck"] {
        let output = fixture.run_with_timeout(&[command], Duration::from_secs(30));
        assert_eq!(output.status.code(), Some(1), "{command}: {output:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("33554432 aggregate bytes"), "{error}");
        assert!(
            error.contains(if command == "symbols" {
                "package symbols"
            } else {
                "package core"
            }),
            "{error}"
        );
        assert_eq!(fs::read_to_string(&report).unwrap(), "preserved symbols\n");
        assert_eq!(
            fs::read_to_string(fixture.0.join("oox.pkg")).unwrap(),
            manifest
        );
    }
    let app_bytes = fs::metadata(fixture.0.join("app.oox")).unwrap().len() as usize;
    fs::write(
        fixture.0.join("four.oox"),
        &exact[..exact.len() - app_bytes - 1],
    )
    .unwrap();
    for command in ["symbols", "typecheck"] {
        let output = fixture.run_with_timeout(&[command], Duration::from_secs(30));
        assert!(output.status.success(), "{command}: {output:?}");
    }
    assert!(serde_json::from_slice::<serde_json::Value>(&fs::read(report).unwrap()).is_ok());
}

#[test]
fn package_symbol_count_refusal_preserves_index_and_recovers() {
    let fixture = Fixture::new();
    let source = (0..4097)
        .map(|index| format!("fn f_{index}() {{}}\n"))
        .collect::<String>();
    fs::write(fixture.0.join("app.oox"), &source).unwrap();
    let report = fixture.report("symbols", "symbols.json");
    fs::write(&report, "preserved symbol index\n").unwrap();
    let output = fixture.run_with_timeout(&["symbols"], Duration::from_secs(30));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("4096 symbol limit"),
        "{output:?}"
    );
    assert_eq!(
        fs::read_to_string(&report).unwrap(),
        "preserved symbol index\n"
    );
    assert_eq!(
        fs::read_to_string(fixture.0.join("app.oox")).unwrap(),
        source
    );
    let exact = source.strip_suffix("fn f_4096() {}\n").unwrap();
    fs::write(fixture.0.join("app.oox"), exact).unwrap();
    let output = fixture.run_with_timeout(&["symbols"], Duration::from_secs(30));
    assert!(output.status.success(), "{output:?}");
    let parsed: serde_json::Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
    assert_eq!(parsed["symbolCount"], 4096);
    assert_eq!(parsed["symbols"].as_array().unwrap().len(), 4096);
}

#[cfg(unix)]
#[test]
fn editor_metadata_publication_refuses_unsafe_leaves_and_replaces_completely() {
    use std::io::Read;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
    for command in ["symbols", "lsp-info"] {
        for kind in ["symlink", "hardlink", "directory", "fifo"] {
            let fixture = Fixture::new();
            let path = if command == "symbols" {
                fixture.report("symbols", "symbols.json")
            } else {
                fs::create_dir_all(fixture.0.join("build/lsp")).unwrap();
                fixture.0.join("build/lsp/objective-oxide-lsp.json")
            };
            let sentinel = fixture.0.join("sentinel");
            fs::write(&sentinel, "preserved editor metadata\n").unwrap();
            match kind {
                "symlink" => symlink(&sentinel, &path).unwrap(),
                "hardlink" => fs::hard_link(&sentinel, &path).unwrap(),
                "directory" => fs::create_dir(&path).unwrap(),
                "fifo" => {
                    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
                }
                _ => unreachable!(),
            }
            let before = fs::symlink_metadata(&path).unwrap();
            let output = fixture.run(&[command]);
            assert_eq!(
                output.status.code(),
                Some(1),
                "{command}/{kind}: {output:?}"
            );
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("failed to write"),
                "{output:?}"
            );
            assert_eq!(fs::symlink_metadata(&path).unwrap().ino(), before.ino());
            assert_eq!(
                fs::read_to_string(&sentinel).unwrap(),
                "preserved editor metadata\n"
            );
            let no_temporaries = || {
                assert!(fs::read_dir(path.parent().unwrap())
                    .unwrap()
                    .all(|entry| !entry
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".oox-report-")))
            };
            no_temporaries();
            if kind == "directory" {
                fs::remove_dir(&path).unwrap();
            } else {
                fs::remove_file(&path).unwrap();
            }
            let output = fixture.run(&[command]);
            assert!(output.status.success(), "{output:?}");
            let metadata = fs::metadata(&path).unwrap();
            assert_eq!(metadata.nlink(), 1);
            assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
            let old_bytes = fs::read(&path).unwrap();
            assert!(serde_json::from_slice::<serde_json::Value>(&old_bytes).is_ok());
            let mut old_reader = fs::File::open(&path).unwrap();
            fs::write(fixture.0.join("app.oox"), "fn changed() {}\n").unwrap();
            let output = fixture.run(&[command]);
            assert!(output.status.success(), "{output:?}");
            let new_bytes = fs::read(&path).unwrap();
            assert_ne!(new_bytes, old_bytes);
            assert!(serde_json::from_slice::<serde_json::Value>(&new_bytes).is_ok());
            let mut retained = Vec::new();
            old_reader.read_to_end(&mut retained).unwrap();
            assert_eq!(retained, old_bytes);
            assert_ne!(fs::metadata(&path).unwrap().ino(), metadata.ino());
            no_temporaries();
        }
    }
}

#[test]
fn oversized_symbol_index_refuses_before_publication_and_recovers() {
    let fixture = Fixture::new();
    let name = "f".repeat(4 * 1024 * 1024 + 1);
    let source = format!("fn {name}() {{}}\n");
    fs::write(fixture.0.join("app.oox"), &source).unwrap();
    let report = fixture.report("symbols", "symbols.json");
    fs::write(&report, "previous complete index\n").unwrap();
    let output = fixture.run_with_timeout(&["symbols"], Duration::from_secs(30));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(
        error.contains("symbol index exceeds 8388608 byte limit"),
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(&report).unwrap(),
        "previous complete index\n"
    );
    assert_eq!(
        fs::metadata(fixture.0.join("app.oox")).unwrap().len(),
        source.len() as u64
    );
    assert!(fs::read_dir(report.parent().unwrap())
        .unwrap()
        .all(|entry| !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".oox-report-")));
    fs::write(fixture.0.join("app.oox"), "fn main() {}\n").unwrap();
    let output = fixture.run(&["symbols"]);
    assert!(output.status.success(), "{output:?}");
    let parsed: serde_json::Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
    assert_eq!(parsed["symbolCount"], 1);
}

#[test]
fn all_symbol_index_writers_refuse_duplicate_core_records_and_recover() {
    let fixture = Fixture::new();
    let manifest = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap()
        + "library \"first.oox\"\nlibrary \"second.oox\"\n";
    fs::write(fixture.0.join("oox.pkg"), manifest).unwrap();
    fs::write(fixture.0.join("first.oox"), "class Worker {}\n").unwrap();
    fs::write(fixture.0.join("second.oox"), "protocol Other {}\n").unwrap();
    let output = fixture.run(&["symbols"]);
    assert!(output.status.success(), "{output:?}");
    let report = fixture.report("symbols", "symbols.json");
    let original = fs::read(&report).unwrap();
    let audit: serde_json::Value = serde_json::from_slice(&fixture.audit().stdout).unwrap();
    assert_eq!(
        audit["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["id"] == "symbol_index")
            .unwrap()["passed"],
        true
    );
    fs::write(fixture.0.join("second.oox"), "protocol Worker {}\n").unwrap();
    for args in [vec!["symbols"], vec!["test"], vec!["compile", "app.oox"]] {
        let output = fixture.run(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("duplicate package symbol `Worker`"),
            "{output:?}"
        );
        assert_eq!(fs::read(&report).unwrap(), original);
        assert!(!String::from_utf8_lossy(&output.stdout).contains("HARNESS"));
    }
    let mut forged: serde_json::Value = serde_json::from_slice(&original).unwrap();
    for symbol in forged["symbols"].as_array_mut().unwrap() {
        if symbol["name"] == "Other" {
            symbol["name"] = "Worker".into();
            symbol["detail"] = "protocol Worker".into();
        }
    }
    let forged = serde_json::to_vec(&forged).unwrap();
    fs::write(&report, &forged).unwrap();
    detail(fixture.audit(), "symbol_index");
    assert_eq!(fs::read(&report).unwrap(), forged);
    fs::write(fixture.0.join("second.oox"), "protocol Other {}\n").unwrap();
    let output = fixture.run(&["symbols"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(fs::read(report).unwrap(), original);
}

#[cfg(unix)]
#[test]
fn lsp_metadata_requires_package_fingerprint_before_output_and_recovers() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::symlink;
    for relative in [
        "app.oox",
        "media/asset.bin",
        "app.ooxh",
        "runtime/host-abi-v1.manifest",
    ] {
        for kind in ["missing", "directory", "fifo", "dangling"] {
            for existing in [false, true] {
                let fixture = Fixture::new();
                let manifest = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap()
                    + "asset \"media/asset.bin\"\nharness \"app.ooxh\"\n";
                fs::write(fixture.0.join("oox.pkg"), manifest).unwrap();
                fs::create_dir_all(fixture.0.join("media")).unwrap();
                fs::write(fixture.0.join("media/asset.bin"), [0xff, 0]).unwrap();
                fs::write(fixture.0.join("app.ooxh"), "fixture\n").unwrap();
                let output_path = fixture.0.join("build/lsp/objective-oxide-lsp.json");
                let old = if existing {
                    let output = fixture.run(&["lsp-info"]);
                    assert!(output.status.success(), "{output:?}");
                    Some(fs::read(&output_path).unwrap())
                } else {
                    None
                };
                let path = fixture.0.join(relative);
                let original = fs::read(&path).unwrap();
                fs::remove_file(&path).unwrap();
                match kind {
                    "missing" => {}
                    "directory" => fs::create_dir(&path).unwrap(),
                    "fifo" => {
                        let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
                    }
                    "dangling" => symlink(fixture.0.join("absent"), &path).unwrap(),
                    _ => unreachable!(),
                }
                let output = fixture.run(&["lsp-info"]);
                assert_eq!(
                    output.status.code(),
                    Some(1),
                    "{relative}/{kind}/{existing}: {output:?}"
                );
                assert!(
                    String::from_utf8_lossy(&output.stderr)
                        .contains("failed to fingerprint package for LSP metadata"),
                    "{output:?}"
                );
                assert!(!String::from_utf8_lossy(&output.stdout).contains("lsp info generated:"));
                if let Some(old) = &old {
                    assert_eq!(&fs::read(&output_path).unwrap(), old);
                } else {
                    assert!(!fixture.0.join("build/lsp").exists());
                }
                if kind == "directory" {
                    fs::remove_dir(&path).unwrap();
                } else if kind != "missing" {
                    fs::remove_file(&path).unwrap();
                }
                fs::write(&path, original).unwrap();
                let output = fixture.run(&["lsp-info"]);
                assert!(output.status.success(), "{output:?}");
                let bytes = fs::read(&output_path).unwrap();
                let parsed: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
                let digest = parsed["packageSha256"].as_str().unwrap();
                assert_eq!(digest.len(), 64);
                assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()));
                if let Some(old) = old {
                    assert_eq!(bytes, old);
                }
                assert!(fs::read_dir(output_path.parent().unwrap())
                    .unwrap()
                    .all(|entry| !entry
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".oox-report-")));
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn release_reference_gates_refuse_nonregular_inputs_and_recover() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{symlink, MetadataExt};
    let fixture = Fixture::new();
    let references = [
        (
            "bench_report_ref",
            "bench_report",
            "build/bench/fixture-0.1.0.bench.csv",
        ),
        (
            "load_report_ref",
            "load_report",
            "build/load/fixture-0.1.0.load.csv",
        ),
        (
            "security_report_ref",
            "security_report",
            "build/security/fixture-0.1.0.security",
        ),
        (
            "install_manifest_ref",
            "install_manifest",
            "build/install/fixture-0.1.0/manifest.txt",
        ),
        (
            "runtime_boundary_ref",
            "runtime_boundary",
            "build/runtime-boundary/fixture-0.1.0.boundary",
        ),
        (
            "lsp_info_ref",
            "lsp_info",
            "build/lsp/objective-oxide-lsp.json",
        ),
        (
            "symbol_index_ref",
            "symbol_index",
            "build/symbols/fixture-0.1.0.symbols.json",
        ),
    ];
    let body = references
        .iter()
        .map(|(_, key, path)| format!("{key}={path}\n"))
        .collect::<String>();
    let manifest = fixture.report("release", "release");
    fs::write(&manifest, &body).unwrap();
    for (_, _, relative) in references {
        let path = fixture.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    let reference_passes = |id: &str| {
        let output = fixture.audit();
        assert_eq!(output.status.code(), Some(1));
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["passed"], false);
        assert_eq!(
            report["checks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|check| check["id"] == id)
                .unwrap()["passed"],
            true,
            "{report}"
        );
    };
    for (index, (id, _, relative)) in references.iter().enumerate() {
        reference_passes(id);
        let path = fixture.0.join(relative);
        fs::remove_file(&path).unwrap();
        for kind in ["directory", "fifo", "dangling"] {
            match kind {
                "directory" => fs::create_dir(&path).unwrap(),
                "fifo" => {
                    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
                }
                "dangling" => symlink(fixture.0.join("absent"), &path).unwrap(),
                _ => unreachable!(),
            }
            let before = fs::symlink_metadata(&path).unwrap();
            assert!(detail(fixture.audit(), id).ends_with("regular_file=false"));
            assert_eq!(fs::symlink_metadata(&path).unwrap().ino(), before.ino());
            assert_eq!(fs::read_to_string(&manifest).unwrap(), body);
            if kind == "directory" {
                fs::remove_dir(&path).unwrap();
            } else {
                fs::remove_file(&path).unwrap();
            }
        }
        let target = fixture.0.join(format!("reference-target-{index}"));
        fs::write(&target, "").unwrap();
        symlink(&target, &path).unwrap();
        reference_passes(id);
    }
}

const STAGING_INPUTS: [(&str, &str); 5] = [
    ("payment_sandbox", "payment-sandbox.evidence"),
    ("postgres_commerce", "postgres-commerce.evidence"),
    ("recovery", "recovery.evidence"),
    ("load", "load.evidence"),
    ("operations", "operations.evidence"),
];

const RELEASE_METADATA: [(&str, &str, u64); 5] = [
    (
        "release_manifest",
        "build/release/fixture-0.1.0.release",
        1024 * 1024,
    ),
    (
        "runtime_boundary",
        "build/runtime-boundary/fixture-0.1.0.boundary",
        1024 * 1024,
    ),
    (
        "install_manifest",
        "build/install/fixture-0.1.0/manifest.txt",
        1024 * 1024,
    ),
    (
        "lsp_info",
        "build/lsp/objective-oxide-lsp.json",
        8 * 1024 * 1024,
    ),
    (
        "symbol_index",
        "build/symbols/fixture-0.1.0.symbols.json",
        8 * 1024 * 1024,
    ),
];

#[test]
fn release_metadata_limits_utf8_exact_boundaries_and_recovery() {
    for (gate, relative, limit) in RELEASE_METADATA {
        let fixture = Fixture::new();
        let path = fixture.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::File::create(&path).unwrap().set_len(limit + 1).unwrap();
        assert!(detail(fixture.audit(), gate).contains(&format!("{limit} byte limit")));
        assert_eq!(fs::metadata(&path).unwrap().len(), limit + 1);
        fs::write(&path, [0xff]).unwrap();
        assert!(detail(fixture.audit(), gate).contains("utf-8"));
        assert_eq!(fs::read(&path).unwrap(), [0xff]);

        let mut exact = if gate == "lsp_info" || gate == "symbol_index" {
            "{}".to_owned()
        } else {
            "status=ready\n#".to_owned()
        };
        exact.extend(std::iter::repeat_n(' ', limit as usize - exact.len()));
        fs::write(&path, &exact).unwrap();
        let output = fixture.audit();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let check = report["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["id"] == gate)
            .unwrap();
        assert_eq!(check["passed"], gate == "release_manifest", "{check}");
        assert!(!check["detail"].as_str().unwrap().contains("byte limit"));
        assert_eq!(fs::read_to_string(&path).unwrap(), exact);

        fs::write(&path, "invalid metadata\n").unwrap();
        assert!(!detail(fixture.audit(), gate).contains("byte limit"));
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(detail(fixture.audit(), gate).contains("regular file"));
    }
}

#[cfg(unix)]
#[test]
fn release_metadata_refuses_fifos_without_waiting_for_writers() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;

    for (gate, relative, _) in RELEASE_METADATA {
        let fixture = Fixture::new();
        let path = fixture.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let name = CString::new(path.as_os_str().as_bytes()).unwrap();
        assert_eq!(
            unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
            0,
            "{}",
            std::io::Error::last_os_error()
        );
        assert!(detail(fixture.audit(), gate).contains("regular file"));
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
    }
}

#[cfg(unix)]
#[test]
fn install_layout_is_rejected_before_opening_any_artifact_fifo() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;

    let fixture = Fixture::new();
    let layout = [
        ("install_root", "build/install/fixture-0.1.0"),
        ("launcher", "build/install/fixture-0.1.0/bin/oox"),
        ("command", "build/install/fixture-0.1.0/lib/oox-command"),
        ("bundle_root", "build/install/fixture-0.1.0/package"),
        (
            "bundle_manifest",
            "build/install/fixture-0.1.0/package/oox.pkg",
        ),
        (
            "compiler_artifact",
            "build/install/fixture-0.1.0/package/build/bytecode/ooxc.oox.ooxbc",
        ),
        (
            "host_abi_manifest",
            "build/install/fixture-0.1.0/package/runtime/host-abi-v1.manifest",
        ),
    ];
    let traps = [layout[1].1, layout[2].1, layout[6].1, "detached-artifact"];
    for relative in traps {
        let path = fixture.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let name = CString::new(path.as_os_str().as_bytes()).unwrap();
        assert_eq!(
            unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
            0,
            "{}",
            std::io::Error::last_os_error()
        );
    }
    let manifest = fixture.0.join("build/install/fixture-0.1.0/manifest.txt");
    for (changed_key, _) in layout {
        for replacement in [
            None,
            Some("detached-artifact"),
            Some("../detached-artifact"),
        ] {
            let mut body = "status=installed\n".to_owned();
            for (key, expected) in layout {
                let value = if key == changed_key {
                    replacement
                } else {
                    Some(expected)
                };
                if let Some(value) = value {
                    body.push_str(&format!("{key}={value}\n"));
                }
            }
            fs::write(&manifest, &body).unwrap();
            assert_eq!(
                detail(fixture.audit(), "install_manifest"),
                "install_layout=false: manifest paths must match the expected package layout"
            );
            assert_eq!(fs::read_to_string(&manifest).unwrap(), body);
            for relative in traps {
                assert!(fs::symlink_metadata(fixture.0.join(relative))
                    .unwrap()
                    .file_type()
                    .is_fifo());
            }
        }
    }
    let body = layout
        .iter()
        .map(|(key, value)| format!("{key}={value}\n"))
        .collect::<String>();
    fs::write(&manifest, &body).unwrap();
    let refused = detail(fixture.audit(), "install_manifest");
    assert!(refused.starts_with("install_layout=true,"));
    assert!(refused.contains("launcher_contents=false"));
    assert!(refused.contains("active_host=false"));
    assert_eq!(fs::read_to_string(&manifest).unwrap(), body);
    for relative in traps {
        assert!(fs::symlink_metadata(fixture.0.join(relative))
            .unwrap()
            .file_type()
            .is_fifo());
    }
    // After restoring ordinary artifacts and paths, verification must continue
    // past layout admission without mistaking layout alone for acceptance.
    for relative in traps {
        let path = fixture.0.join(relative);
        fs::remove_file(&path).unwrap();
        fs::write(&path, "").unwrap();
    }
    let body = layout
        .iter()
        .map(|(key, value)| format!("{key}={value}\n"))
        .collect::<String>();
    fs::write(&manifest, body).unwrap();
    assert!(detail(fixture.audit(), "install_manifest").starts_with("install_layout=true,"));
}

#[test]
fn host_abi_cli_bounds_manifest_and_recovers_to_the_same_contract_report() {
    let fixture = Fixture::new();
    let path = fixture.0.join("runtime/host-abi-v1.manifest");
    let source = fs::read_to_string(&path).unwrap();
    for (key, value) in source.lines().filter_map(|line| line.split_once('=')) {
        if key.starts_with("contract_harness.") {
            let harness = fixture.0.join(value);
            fs::create_dir_all(harness.parent().unwrap()).unwrap();
            fs::write(harness, "check parse must-not-be-opened.oox\n").unwrap();
        }
    }
    let original = fixture.run(&["host-abi"]);
    assert!(original.status.success(), "{original:?}");
    fs::File::create(&path)
        .unwrap()
        .set_len(1024 * 1024 + 1)
        .unwrap();
    let oversized = fixture.run(&["host-abi"]);
    assert_eq!(oversized.status.code(), Some(1));
    assert!(oversized.stdout.is_empty());
    assert!(String::from_utf8(oversized.stderr)
        .unwrap()
        .contains("1048576 byte limit"));
    assert_eq!(fs::metadata(&path).unwrap().len(), 1024 * 1024 + 1);
    fs::write(&path, [0xff]).unwrap();
    let invalid = fixture.run(&["host-abi"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    assert_eq!(fs::read(&path).unwrap(), [0xff]);
    let mut exact = format!("{source}\n#");
    exact.extend(std::iter::repeat_n(' ', 1024 * 1024 - exact.len()));
    fs::write(&path, &exact).unwrap();
    let accepted = fixture.run(&["host-abi"]);
    assert!(accepted.status.success(), "{accepted:?}");
    assert_eq!(accepted.stdout, original.stdout);
    assert_eq!(fs::read_to_string(&path).unwrap(), exact);
    fs::write(&path, source).unwrap();
    let recovered = fixture.run(&["host-abi"]);
    assert!(recovered.status.success());
    assert_eq!(recovered.stdout, original.stdout);
}

#[cfg(unix)]
#[test]
fn host_abi_cli_refuses_fifo_without_waiting_for_a_writer() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;

    let fixture = Fixture::new();
    let path = fixture.0.join("runtime/host-abi-v1.manifest");
    fs::remove_file(&path).unwrap();
    let name = CString::new(path.as_os_str().as_bytes()).unwrap();
    assert_eq!(
        unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
        0,
        "{}",
        std::io::Error::last_os_error()
    );
    let output = fixture.run(&["host-abi"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("regular file"));
    assert!(fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
}

#[test]
fn host_abi_contract_admission_bounds_parses_and_recovers_without_execution() {
    let fixture = Fixture::new();
    let manifest = fixture.0.join("runtime/host-abi-v1.manifest");
    let source = fs::read_to_string(&manifest).unwrap();
    let valid = "name \"contract\"\ncheck parse must-not-be-opened.oox\n";
    let mut contracts = Vec::new();
    for (key, value) in source.lines().filter_map(|line| line.split_once('=')) {
        if key.starts_with("contract_harness.") {
            let path = fixture.0.join(value);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, valid).unwrap();
            contracts.push(path);
        }
    }
    let original = fixture.run(&["host-abi"]);
    assert!(original.status.success(), "{original:?}");
    let path = &contracts[0];
    let refused = || {
        let output = fixture.run(&["host-abi"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8(output.stderr)
            .unwrap()
            .contains("invalid host ABI manifest"));
        assert!(!fixture.0.join("build").exists());
    };
    for body in [
        "",
        "# no checks\n",
        "name \"context-only\"\n",
        "fixture\n",
        "check parse missing.oox\nname \"first\"\nname \"second\"\n",
        "check unknown missing.oox\n",
    ] {
        fs::write(path, body).unwrap();
        refused();
        assert_eq!(fs::read_to_string(path).unwrap(), body);
    }
    fs::write(path, [0xff]).unwrap();
    refused();
    assert_eq!(fs::read(path).unwrap(), [0xff]);
    fs::File::create(path)
        .unwrap()
        .set_len(8 * 1024 * 1024 + 1)
        .unwrap();
    refused();
    assert_eq!(fs::metadata(path).unwrap().len(), 8 * 1024 * 1024 + 1);
    let mut exact = format!("{valid}#");
    exact.extend(std::iter::repeat_n(' ', 8 * 1024 * 1024 - exact.len()));
    fs::write(path, &exact).unwrap();
    assert_eq!(fixture.run(&["host-abi"]).stdout, original.stdout);
    assert_eq!(fs::read_to_string(path).unwrap(), exact);
    fs::remove_file(path).unwrap();
    refused();
    fs::create_dir(path).unwrap();
    refused();
    fs::remove_dir(path).unwrap();
    #[cfg(unix)]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::{symlink, FileTypeExt};
        let name = CString::new(path.as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        refused();
        assert!(fs::symlink_metadata(path).unwrap().file_type().is_fifo());
        fs::remove_file(path).unwrap();
        symlink("missing-contract.ooxh", path).unwrap();
        refused();
        fs::remove_file(path).unwrap();
        let target = path.with_extension("target");
        fs::write(&target, valid).unwrap();
        symlink(&target, path).unwrap();
        let output = fixture.run(&["host-abi"]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, original.stdout);
        assert!(fs::symlink_metadata(path).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_to_string(&target).unwrap(), valid);
        fs::remove_file(path).unwrap();
    }
    fs::write(path, valid).unwrap();
    let output = fixture.run(&["host-abi"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, original.stdout);
    assert_eq!(fs::read_to_string(&manifest).unwrap(), source);
    assert!(!fixture.0.join("build").exists());
}

#[cfg(unix)]
#[test]
fn package_fingerprint_refuses_asset_and_root_abi_fifos_before_staging_output() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;

    for relative in ["media/payload.bin", "runtime/host-abi-v1.manifest"] {
        let fixture = Fixture::new();
        let manifest = fixture.0.join("oox.pkg");
        let mut body = fs::read_to_string(&manifest).unwrap();
        body.push_str("asset \"media/payload.bin\"\n");
        fs::write(&manifest, body).unwrap();
        fs::create_dir_all(fixture.0.join("media")).unwrap();
        fs::write(fixture.0.join("media/payload.bin"), [0, 255, 1]).unwrap();
        let path = fixture.0.join(relative);
        let original = fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let name = CString::new(path.as_os_str().as_bytes()).unwrap();
        assert_eq!(
            unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
            0,
            "{}",
            std::io::Error::last_os_error()
        );
        let output = fixture.run(&["staging-audit", "evidence"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains(relative) && error.contains("regular file"),
            "{error}"
        );
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
        assert!(!fixture.0.join("build/staging").exists());
        fs::remove_file(&path).unwrap();
        fs::write(&path, &original).unwrap();
        let recovered = fixture.run(&["staging-audit", "evidence"]);
        assert_eq!(recovered.status.code(), Some(1));
        assert!(String::from_utf8(recovered.stdout)
            .unwrap()
            .contains("staging-audit fail:"));
        let report =
            fs::read_to_string(fixture.0.join("build/staging/fixture-0.1.0.staging")).unwrap();
        assert!(report.ends_with("status=failed\n"));
        assert_eq!(fs::read(path).unwrap(), original);
    }
}

#[cfg(unix)]
#[test]
fn installed_bytecode_comparison_refuses_fifo_on_either_side_and_recovers() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;

    let fixture = Fixture::new();
    let root = "build/install/fixture-0.1.0";
    let bundle = fixture.0.join(root).join("package");
    for relative in [
        "app.oox",
        "compiler/ooxc.oox",
        "oox.pkg",
        "runtime/host-abi-v1.manifest",
    ] {
        let path = bundle.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(fixture.0.join(relative), path).unwrap();
    }
    for base in [&fixture.0, &bundle] {
        fs::create_dir_all(base.join("build/bytecode")).unwrap();
        for name in ["app.oox.ooxbc", "ooxc.oox.ooxbc"] {
            fs::write(
                base.join("build/bytecode").join(name),
                b"fixture bytecode\0\xff",
            )
            .unwrap();
        }
    }
    let layout = [
        ("install_root", root.to_owned()),
        ("launcher", format!("{root}/bin/oox")),
        ("command", format!("{root}/lib/oox-command")),
        ("bundle_root", format!("{root}/package")),
        ("bundle_manifest", format!("{root}/package/oox.pkg")),
        (
            "compiler_artifact",
            format!("{root}/package/build/bytecode/ooxc.oox.ooxbc"),
        ),
        (
            "host_abi_manifest",
            format!("{root}/package/runtime/host-abi-v1.manifest"),
        ),
    ];
    let body = layout
        .iter()
        .map(|(key, value)| format!("{key}={value}\n"))
        .collect::<String>();
    fs::write(fixture.0.join(root).join("manifest.txt"), body).unwrap();
    assert!(detail(fixture.audit(), "install_manifest").contains("package_contents=true"));
    for base in [&fixture.0, &bundle] {
        let path = base.join("build/bytecode/app.oox.ooxbc");
        let original = fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let name = CString::new(path.as_os_str().as_bytes()).unwrap();
        assert_eq!(
            unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
            0,
            "{}",
            std::io::Error::last_os_error()
        );
        assert!(detail(fixture.audit(), "install_manifest").contains("package_contents=false"));
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
        fs::remove_file(&path).unwrap();
        fs::write(&path, &original).unwrap();
        assert!(detail(fixture.audit(), "install_manifest").contains("package_contents=true"));
        assert_eq!(fs::read(path).unwrap(), original);
    }
}

fn assert_compiler_input_refusal(fixture: &Fixture, reason: &str) {
    for args in [
        vec!["bytecode", "app.oox"],
        vec!["compile", "app.oox"],
        vec!["verify-compiler-artifact"],
    ] {
        let output = fixture.run(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(reason), "{args:?}: {error}");
    }
    assert!(detail(fixture.audit(), "compiler_self_reproduction").contains(reason));
}

#[test]
fn compiler_input_limit_utf8_exact_boundary_and_recovery() {
    let fixture = Fixture::new();
    let path = fixture.0.join("build/bytecode/ooxc.oox.ooxbc");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::File::create(&path)
        .unwrap()
        .set_len(8 * 1024 * 1024 + 1)
        .unwrap();
    assert_compiler_input_refusal(&fixture, "8388608 byte limit");
    assert_eq!(fs::metadata(&path).unwrap().len(), 8 * 1024 * 1024 + 1);
    fs::write(&path, [0xff]).unwrap();
    assert_compiler_input_refusal(&fixture, "utf-8");
    assert_eq!(fs::read(&path).unwrap(), [0xff]);
    let mut exact = "invalid bytecode\n".to_owned();
    exact.extend(std::iter::repeat_n(' ', 8 * 1024 * 1024 - exact.len()));
    fs::write(&path, &exact).unwrap();
    for args in [
        vec!["bytecode", "app.oox"],
        vec!["compile", "app.oox"],
        vec!["verify-compiler-artifact"],
    ] {
        let output = fixture.run(&args);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!error.contains("byte limit"), "{error}");
        assert!(
            !error.contains("invalid artifact input"),
            "read must admit exact bytes: {error}"
        );
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), exact);
    fs::write(&path, "invalid bytecode\n").unwrap();
    assert!(!detail(fixture.audit(), "compiler_self_reproduction").contains("byte limit"));
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_compiler_input_refusal(&fixture, "regular file");
}

#[cfg(unix)]
#[test]
fn compiler_input_fifo_is_refused_without_waiting_for_a_writer() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;
    let fixture = Fixture::new();
    let path = fixture.0.join("build/bytecode/ooxc.oox.ooxbc");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let name = CString::new(path.as_os_str().as_bytes()).unwrap();
    assert_eq!(
        unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
        0,
        "{}",
        std::io::Error::last_os_error()
    );
    assert_compiler_input_refusal(&fixture, "regular file");
    assert!(fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
}

fn assert_package_manifest_refusal(fixture: &Fixture, reason: &str) {
    for args in [
        vec!["typecheck"],
        vec!["security-audit"],
        vec!["release-audit", "--json"],
        vec!["staging-audit", "evidence"],
    ] {
        let output = fixture.run(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(reason), "{args:?}: {error}");
    }
}

#[test]
fn package_manifest_cli_bounds_utf8_exact_limit_and_recovery() {
    let fixture = Fixture::new();
    let path = fixture.0.join("oox.pkg");
    let original = fs::read_to_string(&path).unwrap();
    fs::File::create(&path)
        .unwrap()
        .set_len(1024 * 1024 + 1)
        .unwrap();
    assert_package_manifest_refusal(&fixture, "1048576 byte limit");
    assert_eq!(fs::metadata(&path).unwrap().len(), 1024 * 1024 + 1);
    fs::write(&path, [0xff]).unwrap();
    assert_package_manifest_refusal(&fixture, "utf-8");
    assert_eq!(fs::read(&path).unwrap(), [0xff]);
    let mut exact = format!("{original}#");
    exact.extend(std::iter::repeat_n(' ', 1024 * 1024 - exact.len()));
    fs::write(&path, &exact).unwrap();
    let accepted = fixture.audit();
    assert_eq!(accepted.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&accepted.stdout).unwrap();
    assert_eq!(report["totalChecks"], 29);
    assert_eq!(report["passed"], false);
    assert_eq!(fs::read_to_string(&path).unwrap(), exact);
    fs::write(&path, original).unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&fixture.audit().stdout).unwrap()
            ["totalChecks"],
        29
    );
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert_package_manifest_refusal(&fixture, "regular file");
}

#[cfg(unix)]
#[test]
fn package_manifest_cli_refuses_fifo_without_waiting_for_a_writer() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;
    let fixture = Fixture::new();
    let path = fixture.0.join("oox.pkg");
    fs::remove_file(&path).unwrap();
    let name = CString::new(path.as_os_str().as_bytes()).unwrap();
    assert_eq!(
        unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
        0,
        "{}",
        std::io::Error::last_os_error()
    );
    assert_package_manifest_refusal(&fixture, "regular file");
    assert!(fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
    assert!(!fixture.0.join("build/staging").exists());
}

#[test]
fn load_command_streamed_binary_counts_produce_auditable_evidence() {
    use std::io::{Read, Write};
    fn verify(listener: std::net::TcpListener) {
        let fixture = Fixture::new();
        listener.set_nonblocking(true).unwrap();
        let target = format!("http://{}", listener.local_addr().unwrap());
        let base = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap();
        fs::write(fixture.0.join("oox.pkg"), format!("{base}set \"load.target\" \"{target}\"\nset \"load.paths\" \"/health\"\nset \"load.requests\" \"2\"\nset \"load.timeout_ms\" \"2000\"\n")).unwrap();
        let server = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut observed = Vec::new();
            while observed.len() < 2 && Instant::now() < deadline {
                let mut stream = match listener.accept() {
                    Ok((stream, _)) => stream,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    Err(error) => panic!("{error}"),
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(1)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(1)))
                    .unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"\r\n\r\n") {
                    let mut byte = [0];
                    stream.read_exact(&mut byte).unwrap();
                    request.push(byte[0]);
                    assert!(request.len() < 8192);
                }
                let response: &[u8] = if observed.is_empty() {
                    b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\n\xff\0ab"
                } else {
                    b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n2\r\n\xff\0\r\n0\r\n\r\n"
                };
                stream.write_all(response).unwrap();
                observed.push(request);
            }
            observed
        });
        let output = fixture.run(&["load-test"]);
        let requests = server.join().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(requests.len(), 2);
        assert!(requests
            .iter()
            .all(|request| request.starts_with(b"GET /health HTTP/1.1\r\n")));
        let path = fixture.report("load", "load.csv");
        let report = fs::read_to_string(&path).unwrap();
        assert!(report
            .lines()
            .nth(3)
            .unwrap()
            .starts_with("/health,1,200,4,"));
        assert!(report
            .lines()
            .nth(4)
            .unwrap()
            .starts_with("/health,2,200,2,"));
        let output = fixture.audit();
        assert_eq!(output.status.code(), Some(1));
        let audit: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(audit["passed"], false);
        assert_eq!(
            audit["checks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|check| check["id"] == "load_report")
                .unwrap()["passed"],
            true
        );
        assert_eq!(fs::read_to_string(path).unwrap(), report);
    }
    verify(std::net::TcpListener::bind("127.0.0.1:0").unwrap());
    match std::net::TcpListener::bind("[::1]:0") {
        Ok(listener) => verify(listener),
        Err(error) => eprintln!("IPv6 loopback unavailable: {error}"),
    }
}

#[test]
fn load_phase_deadline_stops_after_one_stalled_body_and_publishes_incomplete_evidence() {
    use std::io::{Read, Write};
    let fixture = Fixture::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let target = format!("http://{}", listener.local_addr().unwrap());
    let base = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap();
    fs::write(fixture.0.join("oox.pkg"), format!("{base}set \"load.target\" \"{target}\"\nset \"load.requests\" \"3\"\nset \"load.timeout_ms\" \"150\"\n")).unwrap();
    let server = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut observed = 0;
        while Instant::now() < deadline {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    observed += 1;
                    stream.set_nonblocking(false).unwrap();
                    stream
                        .set_read_timeout(Some(Duration::from_secs(1)))
                        .unwrap();
                    stream
                        .set_write_timeout(Some(Duration::from_secs(1)))
                        .unwrap();
                    let mut request = Vec::new();
                    while !request.ends_with(b"\r\n\r\n") {
                        let mut byte = [0];
                        stream.read_exact(&mut byte).unwrap();
                        request.push(byte[0]);
                        assert!(request.len() < 8192);
                    }
                    stream
                        .write_all(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\na",
                        )
                        .unwrap();
                    std::thread::sleep(Duration::from_secs(2));
                    let _ = stream.write_all(b"b");
                    while listener.accept().is_ok() {
                        observed += 1;
                    }
                    break;
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5))
                }
                Err(error) => panic!("{error}"),
            }
        }
        observed
    });
    let started = Instant::now();
    let output = fixture.run(&["load-test"]);
    let elapsed = started.elapsed();
    let observed = server.join().unwrap();
    assert_eq!(observed, 1);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        elapsed < Duration::from_secs(1),
        "load did not use remaining phase allowance: {elapsed:?}"
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("load-test incomplete: 1 of 3 requests, 1 failures"),
        "{stdout}"
    );
    assert!(!stdout.contains("load-test complete:"));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("request-phase deadline exceeded"));
    let path = fixture.report("load", "load.csv");
    let report = fs::read_to_string(&path).unwrap();
    assert_eq!(report.lines().count(), 5);
    assert!(report.lines().nth(3).unwrap().starts_with("/health,1,0,0,"));
    assert!(report.lines().nth(4).unwrap().starts_with("TOTAL,1,1,0,"));
    assert!(detail(fixture.audit(), "load_report").contains("false"));
    assert_eq!(fs::read_to_string(path).unwrap(), report);
}

#[test]
fn load_phase_timeout_configuration_refuses_before_output_or_network() {
    let fixture = Fixture::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let target = format!("http://{}", listener.local_addr().unwrap());
    let base = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap();
    for value in [
        "0",
        "+1",
        "300001",
        "18446744073709551616",
        "private-canary",
    ] {
        fs::write(
            fixture.0.join("oox.pkg"),
            format!(
                "{base}set \"load.target\" \"{target}\"\nset \"load.timeout_ms\" \"{value}\"\n"
            ),
        )
        .unwrap();
        let output = fixture.run(&["load-test"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("load.timeout_ms must be unsigned decimal"));
        assert!(!error.contains("private-canary"));
        assert!(!fixture.0.join("build/load").exists());
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    let path = fixture.report("load", "load.csv");
    fs::write(&path, "unchanged invalid-timeout evidence\n").unwrap();
    assert!(
        detail(fixture.audit(), "load_report").contains("load.timeout_ms must be unsigned decimal")
    );
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "unchanged invalid-timeout evidence\n"
    );
    fs::write(fixture.0.join("oox.pkg"), base).unwrap();
    assert!(!detail(fixture.audit(), "load_report")
        .contains("load.timeout_ms must be unsigned decimal"));
    fs::write(fixture.0.join("oox.pkg"), format!("name \"fixture\"\nversion \"0.1.0\"\nmain \"app.oox\"\napplication \"app.oox\"\nset \"load.requests\" \"1\"\nset \"load.timeout_ms\" \"1\"\n")).unwrap();
    assert_eq!(
        fixture.run(&["staging-audit", "evidence"]).status.code(),
        Some(1)
    );
    let summary =
        fs::read_to_string(fixture.0.join("build/staging/fixture-0.1.0.staging")).unwrap();
    assert!(summary.ends_with("status=failed\n"));
    let digest = summary
        .lines()
        .find_map(|line| line.strip_prefix("package_sha256="))
        .unwrap();
    let report = format!("package_sha256={digest}\ncaptured_unix_ms=1\npath,request,status,bytes,elapsed_us\n/health,1,200,0,1000\nTOTAL,1,0,0,1000\n");
    let path = fixture.report("load", "load.csv");
    fs::write(&path, &report).unwrap();
    assert!(detail(fixture.audit(), "load_report").contains("false"));
    assert_eq!(fs::read_to_string(&path).unwrap(), report);
    let corrected = report.replace(",1000\n", ",999\n");
    fs::write(&path, &corrected).unwrap();
    let output = fixture.audit();
    assert_eq!(output.status.code(), Some(1));
    let audit: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(audit["passed"], false);
    assert_eq!(
        audit["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["id"] == "load_report")
            .unwrap()["passed"],
        true
    );
    assert_eq!(fs::read_to_string(path).unwrap(), corrected);
}

#[test]
fn load_target_preflight_redacts_and_refuses_before_output_or_network() {
    let fixture = Fixture::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let base = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap();
    for target in [
        format!("http://{address}/private-canary"),
        format!("http://{address}/?private-canary"),
        format!("http://{address}/#private-canary"),
        format!("https://{address}/private-canary"),
        "http://127.0.0.1:private-canary".into(),
        "http://127.0.0.1:0".into(),
        format!("http://user:private-canary@{address}"),
    ] {
        fs::write(
            fixture.0.join("oox.pkg"),
            format!("{base}set \"load.target\" \"{target}\"\n"),
        )
        .unwrap();
        let output = fixture.run(&["load-test"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("load.target must be an HTTP origin"),
            "{error}"
        );
        assert!(!error.contains("private-canary") && !error.contains(&address.to_string()));
        assert!(!fixture.0.join("build/load").exists());
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    let path = fixture.report("load", "load.csv");
    fs::write(&path, "unchanged invalid-target evidence\n").unwrap();
    let audit = fixture.audit();
    assert!(!String::from_utf8_lossy(&audit.stdout).contains("private-canary"));
    assert!(!String::from_utf8_lossy(&audit.stderr).contains("private-canary"));
    let error = detail(audit, "load_report");
    assert!(error.contains("load.target must be an HTTP origin"));
    assert!(!error.contains("private-canary"));
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "unchanged invalid-target evidence\n"
    );
    fs::write(fixture.0.join("oox.pkg"), base).unwrap();
    assert!(!detail(fixture.audit(), "load_report").contains("load.target must be an HTTP origin"));
}

#[test]
fn load_schedule_preflight_refuses_work_before_output_or_network_and_recovers() {
    let fixture = Fixture::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let target = format!("http://{}", listener.local_addr().unwrap());
    let base = fs::read_to_string(fixture.0.join("oox.pkg")).unwrap();
    let manifest = |requests: &str, paths: &str| {
        format!("{base}set \"load.target\" \"{target}\"\nset \"load.requests\" \"{requests}\"\nset \"load.paths\" \"{paths}\"\n")
    };
    for (requests, paths, diagnostic) in [
        ("0", "/health".to_owned(), "load.requests"),
        ("+1", "/health".into(), "load.requests"),
        ("10001", "/health".into(), "load.requests"),
        ("5001", "/one,/two".into(), "total requests"),
        ("1", vec!["/health"; 129].join(","), "128 paths"),
        // Exercise the byte limit independently of the manifest's character-token limit.
        ("1", format!("/{}x", "雪".repeat(1365)), "4096 bytes"),
        (
            "10000",
            format!("/{}", "x".repeat(4095)),
            "estimated report bytes",
        ),
        ("1", "/bad path".into(), "invalid load request path"),
    ] {
        fs::write(fixture.0.join("oox.pkg"), manifest(requests, &paths)).unwrap();
        let output = fixture.run(&["load-test"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("load-test preflight failed") && error.contains(diagnostic),
            "{error}"
        );
        assert!(!fixture.0.join("build/load").exists());
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    let output_path = fixture.report("load", "load.csv");
    fs::write(&output_path, "invalid schedule evidence\n").unwrap();
    assert!(detail(fixture.audit(), "load_report").contains("invalid load request path"));
    assert_eq!(
        fs::read_to_string(&output_path).unwrap(),
        "invalid schedule evidence\n"
    );
    fs::write(fixture.0.join("oox.pkg"), manifest("1", "/health")).unwrap();
    assert_eq!(
        fixture.run(&["staging-audit", "evidence"]).status.code(),
        Some(1)
    );
    let summary =
        fs::read_to_string(fixture.0.join("build/staging/fixture-0.1.0.staging")).unwrap();
    assert!(summary.ends_with("status=failed\n"));
    let digest = summary
        .lines()
        .find_map(|line| line.strip_prefix("package_sha256="))
        .unwrap();
    let report = format!("package_sha256={digest}\ncaptured_unix_ms=1\npath,request,status,bytes,elapsed_us\n/health,1,200,2,1\nTOTAL,1,0,0,1\n");
    fs::write(&output_path, &report).unwrap();
    let output = fixture.audit();
    assert_eq!(output.status.code(), Some(1));
    let audit: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(audit["passed"], false);
    assert_eq!(
        audit["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["id"] == "load_report")
            .unwrap()["passed"],
        true
    );
    assert_eq!(fs::read_to_string(output_path).unwrap(), report);
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
#[ignore = "requires a current persisted compiler artifact"]
fn benchmark_command_emits_auditable_comma_path_csv() {
    let fixture = Fixture::new();
    let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::create_dir_all(fixture.0.join("build/bytecode")).unwrap();
    for path in ["compiler/ooxc.oox", "build/bytecode/ooxc.oox.ooxbc"] {
        fs::copy(repository.join(path), fixture.0.join(path)).unwrap();
    }
    let path = "src,name.oox";
    fs::rename(fixture.0.join("app.oox"), fixture.0.join(path)).unwrap();
    let manifest = fs::read_to_string(fixture.0.join("oox.pkg"))
        .unwrap()
        .replace("app.oox", path);
    fs::write(fixture.0.join("oox.pkg"), manifest).unwrap();
    let output = fixture.run_with_timeout(&["bench"], Duration::from_secs(30));
    assert!(output.status.success(), "{output:?}");
    let report = fs::read_to_string(fixture.report("bench", "bench.csv")).unwrap();
    assert!(report
        .lines()
        .nth(3)
        .unwrap()
        .starts_with("\"src,name.oox\","));
    let audit = fixture.run_with_timeout(&["release-audit", "--json"], Duration::from_secs(30));
    assert_eq!(audit.status.code(), Some(1));
    let audit: serde_json::Value = serde_json::from_slice(&audit.stdout).unwrap();
    assert_eq!(audit["passed"], false);
    assert_eq!(
        audit["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["id"] == "bench_report")
            .unwrap()["passed"],
        true
    );
    assert_eq!(
        fs::read_to_string(fixture.report("bench", "bench.csv")).unwrap(),
        report
    );
    let source_path = fixture.0.join(path);
    let original = fs::read(&source_path).unwrap();
    fs::File::create(&source_path)
        .unwrap()
        .set_len(8 * 1024 * 1024 + 1)
        .unwrap();
    let refused = fixture.run_with_timeout(&["bench"], Duration::from_secs(30));
    assert_eq!(refused.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("8388608 byte limit"),
        "{refused:?}"
    );
    assert_eq!(
        fs::read_to_string(fixture.report("bench", "bench.csv")).unwrap(),
        report
    );
    fs::write(&source_path, original).unwrap();
    let recovered = fixture.run_with_timeout(&["bench"], Duration::from_secs(30));
    assert!(recovered.status.success(), "{recovered:?}");
}

#[cfg(unix)]
#[test]
#[ignore = "requires a current persisted compiler artifact"]
fn package_verifier_bounds_expected_bytecode_preserves_inputs_and_recovers() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{symlink, MetadataExt};
    let fixture = Fixture::new();
    let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::create_dir_all(fixture.0.join("build/bytecode")).unwrap();
    for path in ["compiler/ooxc.oox", "build/bytecode/ooxc.oox.ooxbc"] {
        fs::copy(repository.join(path), fixture.0.join(path)).unwrap();
    }
    let compiled = fixture.run_with_timeout(&["bytecode", "app.oox"], Duration::from_secs(30));
    assert!(compiled.status.success(), "{compiled:?}");
    let expected = compiled.stdout;
    let path = fixture.0.join("build/bytecode/app.oox.ooxbc");
    let source = fs::read(fixture.0.join("app.oox")).unwrap();
    let compiler = fs::read(fixture.0.join("build/bytecode/ooxc.oox.ooxbc")).unwrap();
    for kind in ["oversized", "utf8", "directory", "fifo"] {
        match kind {
            "oversized" => fs::File::create(&path)
                .unwrap()
                .set_len(8 * 1024 * 1024 + 1)
                .unwrap(),
            "utf8" => fs::write(&path, [0xff]).unwrap(),
            "directory" => fs::create_dir(&path).unwrap(),
            "fifo" => {
                let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
            }
            _ => unreachable!(),
        }
        let before = fs::symlink_metadata(&path).unwrap();
        let output =
            fixture.run_with_timeout(&["verify-compiler-artifact"], Duration::from_secs(30));
        assert_eq!(output.status.code(), Some(1), "{kind}: {output:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("compiler artifact package check failed:"),
            "{error}"
        );
        assert!(error.contains("app.oox.ooxbc"), "{error}");
        if kind == "oversized" {
            assert!(error.contains("8388608 byte limit"), "{error}");
        }
        if kind == "fifo" || kind == "directory" {
            assert!(error.contains("regular file"), "{error}");
        }
        let after = fs::symlink_metadata(&path).unwrap();
        assert_eq!(before.ino(), after.ino());
        assert_eq!(before.len(), after.len());
        assert_eq!(fs::read(fixture.0.join("app.oox")).unwrap(), source);
        assert_eq!(
            fs::read(fixture.0.join("build/bytecode/ooxc.oox.ooxbc")).unwrap(),
            compiler
        );
        if kind == "directory" {
            fs::remove_dir(&path).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
    }
    let target = fixture.0.join("expected-bytecode");
    fs::write(&target, &expected).unwrap();
    symlink(&target, &path).unwrap();
    let output = fixture.run_with_timeout(&["verify-compiler-artifact"], Duration::from_secs(30));
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("reproduced exactly"));
    assert_eq!(fs::read(&target).unwrap(), expected);
    let package_gate = || {
        let output =
            fixture.run_with_timeout(&["release-audit", "--json"], Duration::from_secs(30));
        assert_eq!(
            output.status.code(),
            Some(1),
            "other fixture release gates remain open"
        );
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["passed"], false);
        let checks = report["checks"].as_array().unwrap();
        assert_eq!(
            checks
                .iter()
                .find(|check| check["id"] == "compiler_self_reproduction")
                .unwrap()["passed"],
            true
        );
        checks
            .iter()
            .find(|check| check["id"] == "compiler_package_artifacts")
            .unwrap()
            .clone()
    };
    assert_eq!(package_gate()["passed"], true);
    fs::write(&target, "stale-package-bytecode\n").unwrap();
    let refused = package_gate();
    assert_eq!(refused["passed"], false);
    assert!(refused["detail"]
        .as_str()
        .unwrap()
        .contains("does not reproduce"));
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "stale-package-bytecode\n"
    );
    fs::write(&target, &expected).unwrap();
    assert_eq!(package_gate()["passed"], true);
    assert_eq!(fs::read(&target).unwrap(), expected);
    assert!(fs::symlink_metadata(&path)
        .unwrap()
        .file_type()
        .is_symlink());
}

#[test]
fn benchmark_comma_paths_require_canonical_csv_fields_and_recover() {
    let fixture = Fixture::new();
    let path = "src,name.oox";
    fs::rename(fixture.0.join("app.oox"), fixture.0.join(path)).unwrap();
    let manifest = fs::read_to_string(fixture.0.join("oox.pkg"))
        .unwrap()
        .replace("app.oox", path);
    fs::write(fixture.0.join("oox.pkg"), manifest).unwrap();
    assert_eq!(fixture.run(&["typecheck"]).status.code(), Some(0));
    assert_eq!(
        fixture.run(&["staging-audit", "evidence"]).status.code(),
        Some(1)
    );
    let summary =
        fs::read_to_string(fixture.0.join("build/staging/fixture-0.1.0.staging")).unwrap();
    assert!(summary.ends_with("status=failed\n"));
    let digest = summary
        .lines()
        .find_map(|line| line.strip_prefix("package_sha256="))
        .unwrap();
    let bytes = fs::metadata(fixture.0.join(path)).unwrap().len();
    let report = format!("package_sha256={digest}\ncaptured_unix_ms=1\nsource,bytes,lex_us,parse_us,typecheck_us,bytecode_us\n\"{path}\",{bytes},1,2,3,4\nTOTAL,{bytes},1,2,3,4\n");
    let output_path = fixture.report("bench", "bench.csv");
    let passed = || {
        let output = fixture.audit();
        assert_eq!(output.status.code(), Some(1));
        let audit: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(audit["passed"], false);
        audit["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["id"] == "bench_report")
            .unwrap()["passed"]
            .as_bool()
            .unwrap()
    };
    fs::write(&output_path, &report).unwrap();
    assert!(passed());
    for field in [
        path.to_owned(),
        format!("\"{path}\"x"),
        "\"src,other.oox\"".into(),
        format!("\"{path}\",{}", ",".repeat(1024 * 1024)),
    ] {
        let invalid = report.replacen(&format!("\"{path}\""), &field, 1);
        fs::write(&output_path, &invalid).unwrap();
        assert!(!passed());
        assert_eq!(fs::read_to_string(&output_path).unwrap(), invalid);
        fs::write(&output_path, &report).unwrap();
        assert!(passed());
    }
    assert_eq!(fs::read_to_string(&output_path).unwrap(), report);
}

#[test]
fn release_csv_numeric_signs_fail_bound_reports_and_recover_without_rewriting_evidence() {
    let fixture = Fixture::new();
    let stage = fixture.run(&["staging-audit", "evidence"]);
    assert_eq!(stage.status.code(), Some(1));
    let summary =
        fs::read_to_string(fixture.0.join("build/staging/fixture-0.1.0.staging")).unwrap();
    assert!(summary.ends_with("status=failed\n"));
    let digest = summary
        .lines()
        .find_map(|line| line.strip_prefix("package_sha256="))
        .unwrap();
    let bytes = fs::metadata(fixture.0.join("app.oox")).unwrap().len();
    let benchmark = format!("package_sha256={digest}\ncaptured_unix_ms=1\nsource,bytes,lex_us,parse_us,typecheck_us,bytecode_us\napp.oox,{bytes},1,1,1,1\nTOTAL,{bytes},1,1,1,1\n");
    let mut load = format!(
        "package_sha256={digest}\ncaptured_unix_ms=1\npath,request,status,bytes,elapsed_us\n"
    );
    for request in 1..=10 {
        load.push_str(&format!("/health,{request},200,2,1\n"));
    }
    load.push_str("TOTAL,10,0,0,10\n");
    let bench_path = fixture.report("bench", "bench.csv");
    let load_path = fixture.report("load", "load.csv");
    fs::write(&bench_path, &benchmark).unwrap();
    fs::write(&load_path, &load).unwrap();
    let passed = |gate: &str| {
        let output = fixture.audit();
        assert_eq!(output.status.code(), Some(1));
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["passed"], false);
        report["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|check| check["id"] == gate)
            .unwrap()["passed"]
            .as_bool()
            .unwrap()
    };
    assert!(passed("bench_report"));
    assert!(passed("load_report"));
    for (gate, path, original, invalid) in [
        (
            "bench_report",
            &bench_path,
            &benchmark,
            benchmark.replace(&format!("app.oox,{bytes},"), &format!("app.oox,+{bytes},")),
        ),
        (
            "load_report",
            &load_path,
            &load,
            load.replace("/health,1,200,2,1", "/health,1,200,2,+1"),
        ),
        (
            "bench_report",
            &bench_path,
            &benchmark,
            benchmark.replace(
                &format!("app.oox,{bytes},1,1,1,1"),
                &format!("app.oox,{}", ",".repeat(2 * 1024 * 1024)),
            ),
        ),
        (
            "bench_report",
            &bench_path,
            &benchmark,
            benchmark.replace(
                &format!("TOTAL,{bytes},1,1,1,1"),
                &format!("TOTAL,{}", ",".repeat(2 * 1024 * 1024)),
            ),
        ),
        (
            "load_report",
            &load_path,
            &load,
            load.replace(
                "/health,1,200,2,1",
                &format!("/health,{}", ",".repeat(2 * 1024 * 1024)),
            ),
        ),
        (
            "load_report",
            &load_path,
            &load,
            load.replace(
                "TOTAL,10,0,0,10",
                &format!("TOTAL,{}", ",".repeat(2 * 1024 * 1024)),
            ),
        ),
    ] {
        fs::write(path, &invalid).unwrap();
        assert!(!passed(gate));
        assert_eq!(fs::read_to_string(path).unwrap(), invalid);
        fs::write(path, original).unwrap();
        assert!(passed(gate));
    }
    #[cfg(unix)]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::FileTypeExt;
        let path = fixture.0.join("app.oox");
        let original = fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let name = CString::new(path.as_os_str().as_bytes()).unwrap();
        assert_eq!(
            unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
            0,
            "{}",
            std::io::Error::last_os_error()
        );
        let error = detail(fixture.audit(), "bench_report");
        assert!(
            error.contains("app.oox") && error.contains("regular file"),
            "{error}"
        );
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
        assert_eq!(fs::read_to_string(&bench_path).unwrap(), benchmark);
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(detail(fixture.audit(), "bench_report").contains("regular file"));
        fs::remove_dir(&path).unwrap();
        fs::write(&path, &original).unwrap();
        assert!(passed("bench_report"));
        assert_eq!(fs::read(path).unwrap(), original);
    }
}

#[test]
fn package_admission_cli_refuses_ambiguous_grammar_without_echo_or_outputs_and_recovers() {
    let fixture = Fixture::new();
    let path = fixture.0.join("oox.pkg");
    let original = fs::read_to_string(&path).unwrap();
    for (body, diagnostic) in [
        ("PRIVATE_MANIFEST_CANARY value\n", "unknown manifest directive"),
        ("name \"PRIVATE_MANIFEST_CANARY", "unterminated manifest quote"),
        ("name \"PRIVATE_MANIFEST_CANARY\"suffix\n", "quoted token requires whitespace"),
        ("name valid\nname PRIVATE_MANIFEST_CANARY\n", "duplicate declaration: metadata"),
        ("active_profile PRIVATE_MANIFEST_CANARY\n", "unknown active profile"),
        ("profile local\nset key public\nsecret key PRIVATE_MANIFEST_CANARY\n", "duplicate declaration: configuration/local"),
        ("set key \"PRIVATE_MANIFEST_CANARY\0\"\n", "package manifest contains NUL"),
    ] {
        fs::write(&path, body).unwrap();
        for args in [vec!["typecheck"], vec!["security-audit"], vec!["release-audit", "--json"], vec!["staging-audit", "evidence"]] {
            let output = fixture.run(&args);
            assert_eq!(output.status.code(), Some(1));
            assert!(output.stdout.is_empty());
            let error = String::from_utf8(output.stderr).unwrap();
            assert!(error.contains(diagnostic), "{args:?}: {error}");
            assert!(!error.contains("PRIVATE_MANIFEST_CANARY"));
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), body);
        assert!(!fixture.0.join("build").exists());
    }
    fs::write(&path, original).unwrap();
    let report: serde_json::Value = serde_json::from_slice(&fixture.audit().stdout).unwrap();
    assert_eq!(report["totalChecks"], 29);
    assert_eq!(report["passed"], false);
}

#[test]
fn package_label_cli_refuses_unsafe_or_duplicate_identity_before_creating_reports() {
    let fixture = Fixture::new();
    let path = fixture.0.join("oox.pkg");
    let original = fs::read_to_string(&path).unwrap();
    for key in ["name", "version"] {
        for value in [
            "../escape",
            "a/b",
            "a\\b",
            "",
            "..",
            "C:escape",
            "trailing.",
        ] {
            let body = format!(
                "{key} {}\napplication \"app.oox\"\n",
                serde_json::to_string(value).unwrap()
            );
            fs::write(&path, &body).unwrap();
            assert_package_manifest_refusal(&fixture, "unsafe package output label");
            assert_eq!(fs::read_to_string(&path).unwrap(), body);
            assert!(!fixture.0.join("build").exists());
        }
        let body = format!("{key} \"first\"\n{key} \"second\"\napplication \"app.oox\"\n");
        fs::write(&path, &body).unwrap();
        assert_package_manifest_refusal(&fixture, "duplicate declaration: metadata");
        assert_eq!(fs::read_to_string(&path).unwrap(), body);
        assert!(!fixture.0.join("build").exists());
    }
    fs::write(&path, original).unwrap();
    let recovered = fixture.audit();
    assert_eq!(recovered.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&recovered.stdout).unwrap();
    assert_eq!(report["totalChecks"], 29);
    assert_eq!(report["passed"], false);
}

#[test]
fn package_paths_cli_refuses_traversal_and_aliases_before_report_creation() {
    let fixture = Fixture::new();
    let path = fixture.0.join("oox.pkg");
    let original = fs::read_to_string(&path).unwrap();
    for role in ["application", "harness", "serve_harness", "typecheck_set"] {
        let extension = if ["harness", "serve_harness"].contains(&role) {
            "ooxh"
        } else {
            "oox"
        };
        for prefix in [
            "../escape",
            "/tmp/escape",
            "src/../escape",
            "src//file",
            "src/./file",
            "src\\file",
        ] {
            let value = format!("{prefix}.{extension}");
            let body = format!("{role} {}\n", serde_json::to_string(&value).unwrap());
            fs::write(&path, &body).unwrap();
            assert_package_manifest_refusal(&fixture, "unsafe source path");
            assert_eq!(fs::read_to_string(&path).unwrap(), body);
            assert!(!fixture.0.join("build").exists());
        }
    }
    fs::write(&path, original).unwrap();
    let recovered = fixture.audit();
    assert_eq!(recovered.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&recovered.stdout).unwrap();
    assert_eq!(report["totalChecks"], 29);
    assert_eq!(report["passed"], false);
}

fn assert_staging_refusal(fixture: &Fixture, gate: &str, reason: &str) {
    let output = fixture.run(&["staging-audit", "evidence"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains(&format!("staging-audit fail: {gate}:")),
        "{stdout}"
    );
    assert!(stdout.contains(reason), "{stdout}");
    let report = fs::read_to_string(fixture.0.join("build/staging/fixture-0.1.0.staging")).unwrap();
    assert!(report.contains(&format!("{gate}.status=failed\n")));
    assert!(report.ends_with("status=failed\n"));
}

#[test]
fn staging_audit_refuses_oversized_inputs_and_records_only_failed_fixture_reports() {
    for (gate, name) in STAGING_INPUTS {
        let fixture = Fixture::new();
        let directory = fixture.0.join("evidence");
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join(name);
        let oversized = 1024 * 1024 + 1;
        fs::File::create(&path).unwrap().set_len(oversized).unwrap();
        assert_staging_refusal(&fixture, gate, "1048576 byte limit");
        assert_eq!(fs::metadata(&path).unwrap().len(), oversized);
        fs::write(&path, "").unwrap();
        assert_staging_refusal(&fixture, gate, "is empty");
    }
}

#[test]
fn staging_cli_refuses_unsafe_payment_origins_and_recovers_without_certification() {
    let fixture = Fixture::new();
    let directory = fixture.0.join("evidence");
    fs::create_dir_all(&directory).unwrap();
    for (gate, name) in STAGING_INPUTS {
        fs::write(directory.join(name), format!("gate={gate}\nstatus=passed\ntarget=https://staging.example.test\ncaptured_at=2000-02-29T00:00:00Z\nevidence=fixture-only\n")).unwrap();
    }
    let path = directory.join("payment-sandbox.evidence");
    let original = fs::read_to_string(&path).unwrap();
    for origin in [
        "verified",
        "http://checkout.example.test",
        "https://user:credential-sentinel@checkout.example.test",
        "https://checkout.example.test/?token=credential-sentinel",
    ] {
        let record = format!("{original}checkout_redirect_origin={origin}\n");
        fs::write(&path, &record).unwrap();
        let output = fixture.run(&["staging-audit", "evidence"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let report = fs::read_to_string(fixture.report("staging", "staging")).unwrap();
        assert_eq!(stdout.matches("invalid_payment_origin").count(), 1);
        assert_eq!(report.matches("invalid_payment_origin").count(), 1);
        assert!(report.ends_with("status=failed\n"));
        for text in [&stdout, &stderr, &report] {
            assert!(!text.contains("credential-sentinel"));
            assert!(!text.contains("checkout.example.test"));
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), record);
    }
    let recovered = format!("{original}checkout_redirect_origin=https://checkout.example.test/\n");
    fs::write(&path, &recovered).unwrap();
    let output = fixture.run(&["staging-audit", "evidence"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "other required fixture evidence is absent"
    );
    assert!(!String::from_utf8(output.stdout)
        .unwrap()
        .contains("invalid_payment_origin"));
    let report = fs::read_to_string(fixture.report("staging", "staging")).unwrap();
    assert!(!report.contains("invalid_payment_origin"));
    assert!(report.ends_with("status=failed\n"));
    assert_eq!(fs::read_to_string(&path).unwrap(), recovered);
    assert!(!fixture.0.join("build/install").exists());
}

#[test]
fn staging_cli_refuses_invalid_recovery_timeline_without_certifying_fixture_evidence() {
    let fixture = Fixture::new();
    let directory = fixture.0.join("evidence");
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("recovery.evidence");
    let base = "gate=recovery\nstatus=passed\ntarget=https://staging.example.test\ncaptured_at=2000-02-29T00:00:00Z\nevidence=fixture-only\n";
    for restart in [
        "credential-sentinel",
        "1900-02-29T00:00:00Z",
        "2000-02-29T00:00:01Z",
        "9999-12-31T23:59:59Z",
    ] {
        let record = format!("{base}restarted_at={restart}\n");
        fs::write(&path, &record).unwrap();
        let output = fixture.run(&["staging-audit", "evidence"]);
        assert_eq!(output.status.code(), Some(1));
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout.matches("invalid_recovery_timeline").count(), 1);
        let report = fs::read_to_string(fixture.report("staging", "staging")).unwrap();
        assert!(report.contains("recovery.status=failed\n"));
        assert!(report.ends_with("status=failed\n"));
        for text in [&stdout, &report, &String::from_utf8(output.stderr).unwrap()] {
            assert!(!text.contains("credential-sentinel"));
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), record);
    }
    let recovered = format!("{base}restarted_at=2000-02-29T00:00:00Z\n");
    fs::write(&path, &recovered).unwrap();
    let output = fixture.run(&["staging-audit", "evidence"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "other requirements remain open"
    );
    assert!(!String::from_utf8(output.stdout)
        .unwrap()
        .contains("invalid_recovery_timeline"));
    let report = fs::read_to_string(fixture.report("staging", "staging")).unwrap();
    assert!(report.contains("recovery.status=failed\n"));
    assert!(report.ends_with("status=failed\n"));
    assert_eq!(fs::read_to_string(&path).unwrap(), recovered);
}

#[test]
fn staging_cli_refuses_mixed_origins_and_recovers_without_certifying_fixture_evidence() {
    let fixture = Fixture::new();
    let directory = fixture.0.join("evidence");
    fs::create_dir_all(&directory).unwrap();
    for (gate, name) in STAGING_INPUTS {
        let record = format!("gate={gate}\nstatus=passed\ntarget=https://staging.example.test\ncaptured_at=2000-02-29T00:00:00Z\nevidence=fixture-only\n");
        fs::write(directory.join(name), record).unwrap();
    }
    let path = directory.join("load.evidence");
    let original = fs::read_to_string(&path).unwrap();
    for target in [
        "https://other.example.test/health?credential-sentinel",
        "https://staging.example.test:8443",
    ] {
        let mixed = original.replace("https://staging.example.test", target);
        fs::write(&path, &mixed).unwrap();
        let output = fixture.run(&["staging-audit", "evidence"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout.matches("inconsistent_staging_origins").count(), 5);
        assert!(!stdout.contains("staging-audit pass:"));
        let summary = fs::read_to_string(fixture.report("staging", "staging")).unwrap();
        assert_eq!(summary.matches("inconsistent_staging_origins").count(), 5);
        assert!(summary.ends_with("status=failed\n"));
        let stderr = String::from_utf8(output.stderr).unwrap();
        for text in [&stdout, &summary, &stderr] {
            assert!(!text.contains("credential-sentinel"));
            assert!(!text.contains("other.example.test"));
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), mixed);
    }
    let equivalent = original.replace(
        "https://staging.example.test",
        "https://STAGING.EXAMPLE.TEST:443/health?probe=1",
    );
    fs::write(&path, &equivalent).unwrap();
    let output = fixture.run(&["staging-audit", "evidence"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "fixture lacks other required evidence"
    );
    assert!(!String::from_utf8(output.stdout)
        .unwrap()
        .contains("inconsistent_staging_origins"));
    let summary = fs::read_to_string(fixture.report("staging", "staging")).unwrap();
    assert!(!summary.contains("inconsistent_staging_origins"));
    assert!(summary.ends_with("status=failed\n"));
    assert_eq!(fs::read_to_string(&path).unwrap(), equivalent);
    assert!(!fixture.0.join("build/install").exists());
}

#[test]
fn staging_cli_reports_future_capture_refusal_without_certifying_fixture_evidence() {
    let fixture = Fixture::new();
    let directory = fixture.0.join("evidence");
    fs::create_dir_all(&directory).unwrap();
    for (gate, name) in STAGING_INPUTS {
        let record = format!("gate={gate}\nstatus=passed\ntarget=https://staging.example.test\ncaptured_at=9999-12-31T23:59:59Z\nevidence=fixture-only\n");
        fs::write(directory.join(name), record).unwrap();
    }
    let output = fixture.run(&["staging-audit", "evidence"]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.matches("invalid_capture_time").count(), 5);
    assert!(!stdout.contains("staging-audit pass:"));
    for (gate, name) in STAGING_INPUTS {
        assert!(stdout.contains(&format!("staging-audit fail: {gate}:")));
        let path = directory.join(name);
        let record = fs::read_to_string(&path).unwrap();
        assert!(record.contains("captured_at=9999-12-31T23:59:59Z"));
        fs::write(
            path,
            record.replace("9999-12-31T23:59:59Z", "2000-02-29T00:00:00Z"),
        )
        .unwrap();
    }
    let recovered = fixture.run(&["staging-audit", "evidence"]);
    assert_eq!(
        recovered.status.code(),
        Some(1),
        "other evidence requirements remain unsatisfied"
    );
    assert!(!String::from_utf8(recovered.stdout)
        .unwrap()
        .contains("invalid_capture_time"));
    let summary =
        fs::read_to_string(fixture.0.join("build/staging/fixture-0.1.0.staging")).unwrap();
    assert!(summary.ends_with("status=failed\n"));
}

#[cfg(unix)]
#[test]
fn staging_audit_paths_cannot_inject_summary_records_or_terminal_controls() {
    use std::collections::HashMap;

    for directory in [
        "evidence\nstatus=passed\npayment_sandbox.status=passed",
        "evidence\rstatus=passed\t\u{1b}[2J\u{85}\u{2028}\u{2029}",
        "literal\\u{a}status=passed",
        "ordinary café = evidence",
    ] {
        let fixture = Fixture::new();
        let evidence = fixture.0.join(directory);
        fs::create_dir_all(&evidence).unwrap();
        for (_, name) in STAGING_INPUTS {
            fs::write(evidence.join(name), "").unwrap();
        }
        let output = fixture.run(&["staging-audit", directory]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout.lines().count(), 5, "{stdout:?}");
        assert!(!stdout.chars().any(|ch| ch.is_control() && ch != '\n'));
        let report = fs::read_to_string(fixture.report("staging", "staging")).unwrap();
        assert!(!report.chars().any(|ch| ch.is_control() && ch != '\n'));
        let mut fields = HashMap::new();
        for line in report.lines() {
            let (key, value) = line.split_once('=').unwrap();
            assert!(
                fields.insert(key, value).is_none(),
                "duplicate {key}: {report:?}"
            );
        }
        assert_eq!(fields.len(), 17, "{report:?}");
        assert_eq!(fields["status"], "failed");
        for (gate, name) in STAGING_INPUTS {
            assert_eq!(fields[format!("{gate}.status").as_str()], "failed");
            assert_eq!(fs::read(evidence.join(name)).unwrap(), b"");
        }
        if directory == "ordinary café = evidence" {
            assert_eq!(fields["evidence_directory"], directory);
        }
        if directory.starts_with("literal") {
            assert_eq!(fields["evidence_directory"], "literal\\\\u{a}status=passed");
        }
    }
}

#[cfg(unix)]
#[test]
fn staging_audit_refuses_fifo_inputs_without_waiting_for_a_writer() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;

    for (gate, name) in STAGING_INPUTS {
        let fixture = Fixture::new();
        let directory = fixture.0.join("evidence");
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join(name);
        let name = CString::new(path.as_os_str().as_bytes()).unwrap();
        assert_eq!(
            unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
            0,
            "{}",
            std::io::Error::last_os_error()
        );
        assert_staging_refusal(&fixture, gate, "regular file");
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
    }
}

#[cfg(unix)]
#[test]
fn release_audit_refuses_unopened_fifo_reports_without_waiting_for_a_writer() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileTypeExt;

    for (directory, extension, id) in [
        ("bench", "bench.csv", "bench_report"),
        ("load", "load.csv", "load_report"),
        ("security", "security", "security_report"),
    ] {
        let fixture = Fixture::new();
        let path = fixture.report(directory, extension);
        let name = CString::new(path.as_os_str().as_bytes()).unwrap();
        assert_eq!(
            unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
            0,
            "{}",
            std::io::Error::last_os_error()
        );
        assert!(detail(fixture.audit(), id).contains("regular file"));
        assert!(fs::symlink_metadata(&path).unwrap().file_type().is_fifo());
    }
}
