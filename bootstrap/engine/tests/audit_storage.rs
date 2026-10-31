#![cfg(unix)]

use std::fs;
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "oxide-audit-cli-{}-{}",
            std::process::id(),
            rand::random::<u128>()
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("compiler")).unwrap();
        fs::write(
            root.join("compiler/ooxc.oox"),
            include_str!("../../../compiler/ooxc.oox"),
        )
        .unwrap();
        fs::create_dir_all(root.join("build/runtime/audit")).unwrap();
        fs::set_permissions(
            root.join("build/runtime/audit"),
            fs::Permissions::from_mode(0o750),
        )
        .unwrap();
        fs::write(root.join("main.oox"), "fn main() { Audit.record(\"actor\", \"action\", \"target\"); println(\"audited\"); }\n").unwrap();
        Self(root)
    }

    fn run(&self, command: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&self.0)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .args([command, "main.oox"])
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
fn audit_cli_source_and_vm_refuse_unsafe_storage_without_success_output() {
    for command in ["run", "vm", "vm-bootstrap"] {
        let fixture = Fixture::new();
        let root = fixture.0.join("build/runtime/audit");
        let leaf = root.join("events.ndjson");
        let canary = fixture.0.join("outside.ndjson");
        fs::write(&canary, b"outside\n").unwrap();
        fs::hard_link(&canary, &leaf).unwrap();
        for (case, diagnostic) in [
            ("hard-link", "exactly one hard link"),
            ("root-mode", "shared write"),
            ("leaf-mode", "shared write"),
        ] {
            if case == "root-mode" {
                fs::remove_file(&leaf).unwrap();
                fs::set_permissions(&root, fs::Permissions::from_mode(0o770)).unwrap();
            }
            if case == "leaf-mode" {
                fs::set_permissions(&root, fs::Permissions::from_mode(0o750)).unwrap();
                fs::write(&leaf, b"original\n").unwrap();
                fs::set_permissions(&leaf, fs::Permissions::from_mode(0o660)).unwrap();
            }
            let output = fixture.run(command);
            assert_eq!(
                output.status.code(),
                Some(1),
                "{command} {case}: {output:?}"
            );
            assert!(output.stdout.is_empty(), "{command} {case}: {output:?}");
            assert!(
                String::from_utf8_lossy(&output.stderr).contains(diagnostic),
                "{command} {case}: {output:?}"
            );
            assert_eq!(fs::read(&canary).unwrap(), b"outside\n");
            if case == "root-mode" {
                assert!(!leaf.exists());
            }
            if case == "leaf-mode" {
                assert_eq!(fs::read(&leaf).unwrap(), b"original\n");
            }
        }
        fs::remove_file(&leaf).unwrap();
        let output = fixture.run(command);
        assert!(output.status.success(), "{command}: {output:?}");
        assert_eq!(output.stdout, b"audited\n");
        assert!(output.stderr.is_empty(), "{command}: {output:?}");
        assert_eq!(fs::metadata(&leaf).unwrap().permissions().mode() & 0o077, 0);
        let text = fs::read_to_string(&leaf).unwrap();
        assert_eq!(text.lines().count(), 1);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(text.trim_end()).unwrap()["actor"],
            "actor"
        );
        assert_eq!(fs::read(&canary).unwrap(), b"outside\n");
    }
}

#[test]
fn audit_cli_source_and_vm_share_field_bounds_json_encoding_and_unit_result() {
    for command in ["run", "vm", "vm-bootstrap"] {
        let fixture = Fixture::new();
        let source = fixture.0.join("main.oox");
        let leaf = fixture.0.join("build/runtime/audit/events.ndjson");
        for invalid in [
            "\"\"".to_owned(),
            "String.fromCodepoint(10)".into(),
            "String.fromCodepoint(13)".into(),
            serde_json::to_string(&"x".repeat(257)).unwrap(),
            serde_json::to_string(&"\u{e9}".repeat(129)).unwrap(),
        ] {
            for position in 0..3 {
                let mut fields = [
                    "\"actor\"".to_owned(),
                    "\"action\"".into(),
                    "\"target\"".into(),
                ];
                fields[position] = invalid.clone();
                fs::write(
                    &source,
                    format!(
                        "fn main() {{ Audit.record({}); println(\"incorrect success\"); }}",
                        fields.join(", ")
                    ),
                )
                .unwrap();
                let output = fixture.run(command);
                assert_eq!(output.status.code(), Some(1), "{command}: {output:?}");
                assert!(output.stdout.is_empty());
                assert!(
                    String::from_utf8_lossy(&output.stderr).contains("must be a single line"),
                    "{command}: {output:?}"
                );
                assert!(!leaf.exists());
            }
        }
        let actor = "\u{e9}".repeat(128);
        let action = "a".repeat(256);
        let target_prefix = "quote\" slash\\ tab\t";
        fs::write(&source, format!("fn main() {{ let actor = {}; let action = {}; let target = String.concat({}, String.fromCodepoint(0)); let result = Audit.record(actor, action, target); println(result); println(actor); println(action); println(target); }}", serde_json::to_string(&actor).unwrap(), serde_json::to_string(&action).unwrap(), serde_json::to_string(target_prefix).unwrap())).unwrap();
        for _ in 0..2 {
            let output = fixture.run(command);
            assert!(output.status.success(), "{command}: {output:?}");
            assert_eq!(
                output.stdout,
                format!("()\n{actor}\n{action}\n{target_prefix}\0\n").as_bytes()
            );
            assert!(output.stderr.is_empty(), "{command}: {output:?}");
        }
        let bytes = fs::read(&leaf).unwrap();
        assert_eq!(bytes.iter().filter(|byte| **byte == b'\n').count(), 2);
        assert!(bytes.ends_with(b"\n"));
        for line in std::str::from_utf8(&bytes).unwrap().lines() {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(record["actor"], actor);
            assert_eq!(record["action"], action);
            assert_eq!(record["target"], format!("{target_prefix}\0"));
            assert!(record["at"].as_u64().is_some());
            assert_eq!(record.as_object().unwrap().len(), 4);
        }
    }
}

#[test]
fn audit_cli_source_and_vm_refuse_contended_lock_and_recover_after_release() {
    for command in ["run", "vm", "vm-bootstrap"] {
        let fixture = Fixture::new();
        let leaf = fixture.0.join("build/runtime/audit/events.ndjson");
        fs::write(&leaf, b"{}\n").unwrap();
        fs::set_permissions(&leaf, fs::Permissions::from_mode(0o600)).unwrap();
        let held = fs::OpenOptions::new().append(true).open(&leaf).unwrap();
        assert_eq!(
            unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
            0
        );
        let mut child = Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&fixture.0)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .args([command, "main.oox"])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut timed_out = false;
        while child.try_wait().unwrap().is_none() {
            if std::time::Instant::now() >= deadline {
                timed_out = true;
                child.kill().unwrap();
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let output = child.wait_with_output().unwrap();
        assert!(!timed_out, "{command} blocked on audit lock: {output:?}");
        assert_eq!(output.status.code(), Some(1), "{command}: {output:?}");
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("failed to append audit event"),
            "{command}: {output:?}"
        );
        assert_eq!(fs::read(&leaf).unwrap(), b"{}\n");
        drop(held);
        let output = fixture.run(command);
        assert!(output.status.success(), "{command}: {output:?}");
        assert_eq!(output.stdout, b"audited\n");
        assert!(output.stderr.is_empty());
        let text = fs::read_to_string(&leaf).unwrap();
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "{}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(lines[1]).unwrap()["actor"],
            "actor"
        );
    }
}

#[test]
#[ignore = "requires explicitly regenerated local compiler artifact"]
fn audit_cli_persisted_compiler_artifact_emits_and_executes_audit() {
    let fixture = Fixture::new();
    let artifacts = fixture.0.join("build/bytecode");
    fs::create_dir(&artifacts).unwrap();
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../build/bytecode/ooxc.oox.ooxbc"),
        artifacts.join("ooxc.oox.ooxbc"),
    )
    .unwrap();
    let output = fixture.run("vm-artifact");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"audited\n");
    assert!(output.stderr.is_empty(), "{output:?}");
    let text = fs::read_to_string(fixture.0.join("build/runtime/audit/events.ndjson")).unwrap();
    assert_eq!(text.lines().count(), 1);
    let event: serde_json::Value = serde_json::from_str(text.trim_end()).unwrap();
    assert_eq!(event["actor"], "actor");
    assert_eq!(event["action"], "action");
    assert_eq!(event["target"], "target");
}
