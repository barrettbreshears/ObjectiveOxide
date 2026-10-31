use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path =
            std::env::temp_dir().join(format!("oxide-import-cli-{:032x}", rand::random::<u128>()));
        fs::create_dir(&path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        Self(path)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&self.0)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .args(args)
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
fn real_import_controller_runs_diamond_graphs_without_library_main() {
    let fixture = Fixture::new();
    fixture.write(
        "shared.oox",
        "fn shared() -> Number { return 42; } fn main() { println(\"LIBRARY_CANARY\"); }",
    );
    fixture.write(
        "nested/left.oox",
        "import \"../shared.oox\"; fn left() -> Number { return shared(); }",
    );
    fixture.write(
        "right.oox",
        "import \"shared.oox\"; fn right() -> Number { return shared(); }",
    );
    fixture.write("main.oox", "import \"nested/left.oox\"; import \"right.oox\"; fn main() { println(left()); println(right()); }");
    for command in ["run", "vm"] {
        let output = fixture.run(&[command, "main.oox"]);
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(text.contains("42\n42\n"), "{text}");
        assert!(!text.contains("LIBRARY_CANARY"));
        assert!(output.stderr.is_empty(), "{output:?}");
    }
    fixture.write("checks.ooxh", "check run main.oox\nexpect-output \"42\"\nexpect-output \"42\"\ncheck vm main.oox\nexpect-output \"42\"\nexpect-output \"42\"\n");
    let output = fixture.run(&["harness", "checks.ooxh"]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .contains("harness suite complete: 2 passed, 0 failed")
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn real_import_controller_refuses_before_execution_and_recovers_between_checks() {
    let fixture = Fixture::new();
    fixture.write(
        "cycle.oox",
        "import \"other.oox\"; fn main() { println(\"EXECUTION_CANARY\"); }",
    );
    fixture.write("other.oox", "import \"cycle.oox\";");
    let output = fixture.run(&["run", "cycle.oox"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("import cycle"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("EXECUTION_CANARY"));
    fixture.write("broken.oox", "fn broken( {");
    fixture.write("main.oox", "import \"broken.oox\"; import \"missing.oox\"; fn main() { println(\"EXECUTION_CANARY\"); }");
    let output = fixture.run(&["run", "main.oox"]);
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostic.contains("broken.oox:1:"), "{diagnostic}");
    assert!(!diagnostic.contains("missing.oox"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("EXECUTION_CANARY"));
    fixture.write("good.oox", "fn main() { println(42); }");
    fixture.write(
        "checks.ooxh",
        "check run cycle.oox\ncheck run good.oox\nexpect-output \"42\"\n",
    );
    let output = fixture.run(&["harness", "checks.ooxh"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .contains("harness suite complete: 1 passed, 1 failed")
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("EXECUTION_CANARY"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("import cycle"));
}

#[test]
fn real_package_import_forest_deduplicates_linked_roots_and_diamond_dependencies() {
    let fixture = Fixture::new();
    fixture.write("shared.oox", "fn shared() -> Number { return 42; }");
    fixture.write(
        "first.oox",
        "import \"shared.oox\"; fn first() -> Number { return shared(); }",
    );
    fixture.write(
        "second.oox",
        "import \"./shared.oox\"; fn second() -> Number { return shared(); }",
    );
    let output = fixture.run(&[
        "typecheck-set",
        "first.oox",
        "shared.oox",
        "second.oox",
        "first.oox",
    ]);
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("functions=3"));
    assert!(output.stderr.is_empty());
    fixture.write("main.oox", "import \"first.oox\"; import \"second.oox\"; fn main() { println(first()); println(second()); }");
    fixture.write("oox.pkg", "name \"forest\"\nversion \"0.1.0\"\nmain \"main.oox\"\napplication \"main.oox\"\nlibrary \"shared.oox\"\nlibrary \"first.oox\"\nlibrary \"second.oox\"\n");
    let output = fixture.run(&["typecheck"]);
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .contains("typecheck complete: 4 source files, 0 linked sets")
    );
    assert!(output.stderr.is_empty());
}

#[cfg(unix)]
#[test]
fn real_package_import_forest_refuses_undeclared_canonical_targets_before_reading() {
    let fixture = Fixture::new();
    let external = Fixture::new();
    fs::write(external.0.join("outside.oox"), [255]).unwrap();
    std::os::unix::fs::symlink(external.0.join("outside.oox"), fixture.0.join("link.oox")).unwrap();
    fixture.write(
        "main.oox",
        "import \"link.oox\"; fn main() { println(value()); }",
    );
    let manifest =
        "name \"boundary\"\nversion \"0.1.0\"\nmain \"main.oox\"\napplication \"main.oox\"\n";
    fixture.write("oox.pkg", manifest);
    let output = fixture.run(&["typecheck"]);
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(
        diagnostic.contains("import `link.oox` is not declared in this package boundary"),
        "{diagnostic}"
    );
    assert!(!diagnostic.contains("UTF-8"));
    let output = fixture.run(&["typecheck-set", "main.oox"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("not declared in this package boundary")
    );
    fs::write(
        external.0.join("outside.oox"),
        "fn value() -> Number { return 42; }",
    )
    .unwrap();
    fixture.write("oox.pkg", &format!("{manifest}library \"link.oox\"\n"));
    let output = fixture.run(&["typecheck"]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
}
