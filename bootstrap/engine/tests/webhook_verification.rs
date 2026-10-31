use base64::Engine;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const KEY: &str = "PRIVATE_WEBHOOK_0123456789abcdef_fixture";

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let fixture = Self(std::env::temp_dir().join(format!(
            "oxide-webhook-verification-{}-{:032x}",
            std::process::id(),
            rand::random::<u128>()
        )));
        fs::create_dir(&fixture.0).unwrap();
        fs::create_dir(fixture.0.join("compiler")).unwrap();
        fs::write(
            fixture.0.join("compiler/ooxc.oox"),
            include_str!("../../../compiler/ooxc.oox"),
        )
        .unwrap();
        fs::write(fixture.0.join("oox.pkg"), "name \"webhook-verification\"\nversion \"0.0.0\"\nmain \"main.oox\"\nsecret payment.webhook_secret \"OOX_PAYMENT_WEBHOOK_SECRET\"\n").unwrap();
        fixture
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn webhook_cli_explicit_scripts_do_not_admit_ambient_or_package_credentials() {
    let fixture = Fixture::new();
    let mut mac = Hmac::<Sha256>::new_from_slice(KEY.as_bytes()).unwrap();
    mac.update(b"payload");
    let signature =
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
    let run = |mode: &str, key: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_objective-oxide"));
        command
            .current_dir(&fixture.0)
            .env_clear()
            .env("PATH", "/usr/bin:/bin");
        if let Some(key) = key {
            command.env("OOX_PAYMENT_WEBHOOK_SECRET", key);
        }
        command.args([mode, "main.oox"]).output().unwrap()
    };
    for mode in ["run", "vm", "vm-bootstrap"] {
        for call in [
            format!("Payment.verifyWebhook(\"payload\", \"{signature}\")"),
            format!("Payment.verifyWebhookAt(\"payload\", \"{signature}\", 1)"),
        ] {
            fs::write(
                fixture.0.join("main.oox"),
                format!("fn main() {{ println({call}); println(\"verified\"); }}\n"),
            )
            .unwrap();
            for key in [None, Some(""), Some("short"), Some(KEY)] {
                let output = run(mode, key);
                assert_eq!(output.status.code(), Some(1), "{mode}: {output:?}");
                assert!(output.stdout.is_empty(), "{mode}: {output:?}");
                let diagnostic = String::from_utf8(output.stderr).unwrap();
                assert!(diagnostic.contains("payment.webhook_secret requires a trusted secret binding of at least 32 bytes"), "{diagnostic}");
                assert!(!diagnostic.contains(KEY));
                assert!(!diagnostic.contains(&signature));
            }
        }
        fs::write(
            fixture.0.join("main.oox"),
            "fn main() { println(\"recovered\"); }\n",
        )
        .unwrap();
        let output = run(mode, Some(KEY));
        assert!(output.status.success(), "{mode}: {output:?}");
        assert_eq!(output.stdout, b"recovered\n");
    }
}

#[test]
#[ignore = "requires explicitly regenerated local compiler artifact"]
fn webhook_cli_persisted_compiler_emits_verification_without_implicit_credentials() {
    let fixture = Fixture::new();
    let artifacts = fixture.0.join("build/bytecode");
    fs::create_dir_all(&artifacts).unwrap();
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../build/bytecode/ooxc.oox.ooxbc"),
        artifacts.join("ooxc.oox.ooxbc"),
    )
    .unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&fixture.0)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("OOX_PAYMENT_WEBHOOK_SECRET", KEY)
            .args(["vm-artifact", "main.oox"])
            .output()
            .unwrap()
    };
    for call in [
        "Payment.verifyWebhook(\"payload\", \"invalid\")",
        "Payment.verifyWebhookAt(\"payload\", \"invalid\", 1)",
    ] {
        fs::write(
            fixture.0.join("main.oox"),
            format!("fn main() {{ println({call}); println(\"verified\"); }}\n"),
        )
        .unwrap();
        let output = run();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        let diagnostic = String::from_utf8(output.stderr).unwrap();
        assert!(
            diagnostic.contains(
                "payment.webhook_secret requires a trusted secret binding of at least 32 bytes"
            ),
            "{diagnostic}"
        );
        assert!(!diagnostic.contains(KEY));
    }
    fs::write(
        fixture.0.join("main.oox"),
        "fn main() { println(\"recovered\"); }\n",
    )
    .unwrap();
    let output = run();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"recovered\n");
}
