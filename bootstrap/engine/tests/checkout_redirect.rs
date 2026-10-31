use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn check_explicit_scripts(modes: &[&str], persisted: bool) {
    let fixture = Fixture(std::env::temp_dir().join(format!(
        "oxide-checkout-redirect-{}-{:032x}",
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
    fs::write(fixture.0.join("oox.pkg"), "name \"checkout-redirect\"\nversion \"0.0.0\"\nmain \"main.oox\"\nsecret payment.checkout_origin \"OOX_PAYMENT_CHECKOUT_ORIGIN\"\n").unwrap();
    if persisted {
        let artifacts = fixture.0.join("build/bytecode");
        fs::create_dir_all(&artifacts).unwrap();
        fs::copy(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../build/bytecode/ooxc.oox.ooxbc"),
            artifacts.join("ooxc.oox.ooxbc"),
        )
        .unwrap();
    }
    for mode in modes {
        let run = || {
            Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
                .current_dir(&fixture.0)
                .env_clear()
                .env("PATH", "/usr/bin:/bin")
                .env(
                    "OOX_PAYMENT_CHECKOUT_ORIGIN",
                    "https://checkout.example.test",
                )
                .args([*mode, "main.oox"])
                .output()
                .unwrap()
        };
        if persisted {
            fs::write(
                fixture.0.join("main.oox"),
                "fn main() { Payment.createCheckout(\"PRIVATE_ORDER_NOT_FOR_DIAGNOSTICS\", 1, \"/success\", \"/cancel\"); println(\"created\"); }\n",
            )
            .unwrap();
            let output = run();
            assert_eq!(output.status.code(), Some(1), "{mode}: {output:?}");
            assert!(output.stdout.is_empty(), "{mode}: {output:?}");
            let diagnostic = String::from_utf8(output.stderr).unwrap();
            assert!(
                diagnostic.contains(
                    "payment.provider_api_url must be configured"
                ),
                "{diagnostic}"
            );
            assert!(!diagnostic.contains("PRIVATE_ORDER_NOT_FOR_DIAGNOSTICS"));
        }
        fs::write(fixture.0.join("main.oox"), "fn main() { let response = Payment.checkoutRedirect(\"https://checkout.example.test/session\"); println(\"redirected\"); }\n").unwrap();
        let output = run();
        assert_eq!(output.status.code(), Some(1), "{mode}: {output:?}");
        assert!(output.stdout.is_empty(), "{mode}: {output:?}");
        let diagnostic = String::from_utf8(output.stderr).unwrap();
        assert!(
            diagnostic.contains("payment.checkout_origin must be configured"),
            "{diagnostic}"
        );
        fs::write(
            fixture.0.join("main.oox"),
            "fn main() { println(\"recovered\"); }\n",
        )
        .unwrap();
        let output = run();
        assert!(output.status.success(), "{mode}: {output:?}");
        assert_eq!(output.stdout, b"recovered\n");
    }
}

#[test]
fn checkout_redirect_cli_does_not_admit_unselected_policy_and_recovers() {
    check_explicit_scripts(&["run", "vm", "vm-bootstrap"], false);
}

#[test]
#[ignore = "requires explicitly regenerated local compiler artifact"]
fn checkout_redirect_cli_persisted_compiler_reaches_policy_check_and_recovers() {
    check_explicit_scripts(&["vm-artifact"], true);
}
