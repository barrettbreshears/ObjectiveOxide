use base64::Engine;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const KEY: &str = "PRIVATE_SESSION_0123456789abcdef_fixture";

fn signed(payload: serde_json::Value) -> String {
    let codec = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let encoded = codec.encode(serde_json::to_vec(&payload).unwrap());
    let mut mac = Hmac::<Sha256>::new_from_slice(KEY.as_bytes()).unwrap();
    mac.update(encoded.as_bytes());
    format!("{encoded}.{}", codec.encode(mac.finalize().into_bytes()))
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "oxide-session-verification-{}-{:032x}",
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
        fs::write(root.join("oox.pkg"), "name \"session-verification\"\nversion \"0.0.0\"\nmain \"main.oox\"\nsecret session.secret \"OOX_SESSION_TEST_KEY\"\n").unwrap();
        Self(root)
    }

    fn source(&self, source: &str) {
        fs::write(self.0.join("main.oox"), source).unwrap();
    }

    fn run(&self, mode: &str, key: Option<&str>) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_objective-oxide"));
        command
            .current_dir(&self.0)
            .env_clear()
            .env("PATH", "/usr/bin:/bin");
        if let Some(key) = key {
            command.env("OOX_SESSION_TEST_KEY", key);
            command.env("OOX_SESSION_SECRET", key);
        }
        command.args([mode, "main.oox"]).output().unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn session_cli_explicit_scripts_do_not_admit_ambient_or_package_credentials() {
    let fixture = Fixture::new();
    let session =
        signed(serde_json::json!({"subject":"buyer-42","role":"admin","expiresAt":u64::MAX}));
    let source = format!(
        "fn main() {{ println(Session.subject({})); println(\"verified\"); }}\n",
        serde_json::to_string(&session).unwrap()
    );
    for mode in ["run", "vm", "vm-bootstrap"] {
        fixture.source(&source);
        for key in [None, Some(""), Some("short"), Some(KEY)] {
            let output = fixture.run(mode, key);
            assert_eq!(output.status.code(), Some(1), "{mode}: {output:?}");
            assert!(output.stdout.is_empty(), "{mode}: {output:?}");
            let diagnostic = String::from_utf8(output.stderr).unwrap();
            assert!(
                diagnostic.contains("trusted secret binding of at least 32 bytes"),
                "{diagnostic}"
            );
            assert!(!diagnostic.contains(KEY));
            assert!(!diagnostic.contains(&session));
        }
        fixture.source("fn main() { println(\"recovered\"); }\n");
        let output = fixture.run(mode, Some(KEY));
        assert!(output.status.success(), "{mode}: {output:?}");
        assert_eq!(output.stdout, b"recovered\n");
    }
}

#[test]
fn session_cli_issuance_does_not_admit_ambient_or_package_credentials() {
    let fixture = Fixture::new();
    for mode in ["run", "vm", "vm-bootstrap"] {
        for call in [
            "Session.issue(\"buyer-42\")",
            "Session.issueRole(\"buyer-42\", \"admin\")",
            "Session.csrf(\"invalid-session\")",
        ] {
            fixture.source(&format!(
                "fn main() {{ println({call}); println(\"issued\"); }}\n"
            ));
            for key in [None, Some(""), Some("short"), Some(KEY)] {
                let output = fixture.run(mode, key);
                assert_eq!(output.status.code(), Some(1), "{mode}: {output:?}");
                assert!(output.stdout.is_empty(), "{mode}: {output:?}");
                let diagnostic = String::from_utf8(output.stderr).unwrap();
                assert!(
                    diagnostic.contains("trusted secret binding of at least 32 bytes"),
                    "{diagnostic}"
                );
                assert!(!diagnostic.contains(KEY));
            }
        }
        fixture.source("fn main() { println(\"recovered\"); }\n");
        let output = fixture.run(mode, Some(KEY));
        assert!(output.status.success(), "{mode}: {output:?}");
        assert_eq!(output.stdout, b"recovered\n");
    }
}

#[test]
#[ignore = "requires explicitly regenerated local compiler artifact"]
fn session_cli_persisted_compiler_emits_verification_without_implicit_credentials() {
    let fixture = Fixture::new();
    let artifacts = fixture.0.join("build/bytecode");
    fs::create_dir_all(&artifacts).unwrap();
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../build/bytecode/ooxc.oox.ooxbc"),
        artifacts.join("ooxc.oox.ooxbc"),
    )
    .unwrap();
    let session =
        signed(serde_json::json!({"subject":"buyer-42","role":"admin","expiresAt":u64::MAX}));
    fixture.source(&format!(
        "fn main() {{ println(Session.subject({})); println(\"verified\"); }}\n",
        serde_json::to_string(&session).unwrap()
    ));
    let output = fixture.run("vm-artifact", Some(KEY));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let diagnostic = String::from_utf8(output.stderr).unwrap();
    assert!(
        diagnostic.contains("trusted secret binding of at least 32 bytes"),
        "{diagnostic}"
    );
    assert!(!diagnostic.contains(KEY));
    assert!(!diagnostic.contains(&session));
    fixture.source("fn main() { println(\"recovered\"); }\n");
    let output = fixture.run("vm-artifact", Some(KEY));
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"recovered\n");
}

#[test]
#[ignore = "requires explicitly regenerated local compiler artifact"]
fn session_cli_persisted_compiler_emits_issuance_without_implicit_credentials() {
    let fixture = Fixture::new();
    let artifacts = fixture.0.join("build/bytecode");
    fs::create_dir_all(&artifacts).unwrap();
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../build/bytecode/ooxc.oox.ooxbc"),
        artifacts.join("ooxc.oox.ooxbc"),
    )
    .unwrap();
    for call in [
        "Session.issue(\"buyer-42\")",
        "Session.issueRole(\"buyer-42\", \"admin\")",
        "Session.csrf(\"invalid-session\")",
    ] {
        fixture.source(&format!(
            "fn main() {{ println({call}); println(\"issued\"); }}\n"
        ));
        let output = fixture.run("vm-artifact", Some(KEY));
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        let diagnostic = String::from_utf8(output.stderr).unwrap();
        assert!(
            diagnostic.contains("trusted secret binding of at least 32 bytes"),
            "{diagnostic}"
        );
        assert!(!diagnostic.contains(KEY));
    }
    fixture.source("fn main() { println(\"recovered\"); }\n");
    let output = fixture.run("vm-artifact", Some(KEY));
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"recovered\n");
}
