use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::Parser;
use crate::ast::{Item, Program};

#[derive(Clone, Copy)]
struct ImportLimits {
    depth: usize,
    sources: usize,
    source_bytes: usize,
    total_bytes: usize,
}

impl Default for ImportLimits {
    fn default() -> Self {
        Self {
            depth: 128,
            sources: 4096,
            source_bytes: 4 * 1024 * 1024,
            total_bytes: 64 * 1024 * 1024,
        }
    }
}

pub fn collect_import_sources(path: &Path) -> Result<Vec<(String, String)>, String> {
    collect_with_limits(path, ImportLimits::default())
}

fn collect_with_limits(path: &Path, limits: ImportLimits) -> Result<Vec<(String, String)>, String> {
    let entry = fs::canonicalize(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut sources = Vec::new();
    collect_source(
        &entry,
        &mut HashSet::new(),
        &mut HashSet::new(),
        &mut sources,
        limits,
        &mut 0,
    )?;
    Ok(sources)
}

pub fn load_import_program(path: &Path) -> Result<Program, String> {
    let sources = collect_import_sources(path)?;
    let entry = fs::canonicalize(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut items = Vec::new();
    for (source_path, source) in sources {
        let mut program = parse_source(Path::new(&source_path), &source)?;
        if Path::new(&source_path) != entry {
            program.items.retain(
                |item| !matches!(item, Item::Function(function) if function.name == "main"),
            );
        }
        items.extend(program.items);
    }
    Ok(Program { items })
}

fn parse_source(path: &Path, source: &str) -> Result<Program, String> {
    let mut parser = Parser::new(source).map_err(|error| {
        format!(
            "{}:{}:{}: {}",
            path.display(),
            error.line,
            error.column,
            error.message
        )
    })?;
    parser.parse_program().map_err(|error| {
        format!(
            "{}:{}:{}: {}",
            path.display(),
            error.line,
            error.column,
            error.message
        )
    })
}

fn collect_source(
    path: &Path,
    active: &mut HashSet<PathBuf>,
    visited: &mut HashSet<PathBuf>,
    sources: &mut Vec<(String, String)>,
    limits: ImportLimits,
    total_bytes: &mut usize,
) -> Result<(), String> {
    let path = path.to_path_buf();
    if visited.contains(&path) {
        return Ok(());
    }
    if active.contains(&path) {
        return Err(format!("{}: import cycle", path.display()));
    }
    if active.len() >= limits.depth {
        return Err(format!(
            "{}: import depth limit exceeded (max {})",
            path.display(),
            limits.depth
        ));
    }
    if visited.len() + active.len() >= limits.sources {
        return Err(format!(
            "{}: import source count limit exceeded (max {})",
            path.display(),
            limits.sources
        ));
    }
    active.insert(path.clone());
    let metadata = fs::metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!(
            "{}: import source must be a regular file",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    fs::File::open(&path)
        .and_then(|file| {
            file.take(limits.source_bytes as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if bytes.len() > limits.source_bytes {
        return Err(format!(
            "{}: import source byte limit exceeded (max {})",
            path.display(),
            limits.source_bytes
        ));
    }
    if bytes.len() > limits.total_bytes.saturating_sub(*total_bytes) {
        return Err(format!(
            "{}: import total byte limit exceeded (max {})",
            path.display(),
            limits.total_bytes
        ));
    }
    *total_bytes += bytes.len();
    let source = String::from_utf8(bytes)
        .map_err(|_| format!("{}: invalid UTF-8 import source", path.display()))?;
    let program = parse_source(&path, &source)?;
    for item in &program.items {
        let Item::Import(import) = item else {
            continue;
        };
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        let imported = fs::canonicalize(parent.join(&import.path))
            .map_err(|_| format!("{}: missing import `{}`", path.display(), import.path))?;
        collect_source(&imported, active, visited, sources, limits, total_bytes)?;
    }
    active.remove(&path);
    visited.insert(path.clone());
    sources.push((path.to_string_lossy().to_string(), source));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Runtime, run_harness};

    struct Workspace(PathBuf);

    impl Workspace {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "oox-imports-{}-{}",
                std::process::id(),
                rand::random::<u64>()
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn write(&self, name: &str, source: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, source).unwrap();
            path
        }
    }

    impl Drop for Workspace {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn depth_and_source_count_limits_accept_exact_boundaries() {
        let workspace = Workspace::new();
        let entry = workspace.write(
            "main.oox",
            "import \"one.oox\"; import \"two.oox\"; fn main() {}",
        );
        workspace.write("one.oox", "");
        workspace.write("two.oox", "");
        let limits = ImportLimits {
            depth: 2,
            sources: 3,
            ..ImportLimits::default()
        };
        assert_eq!(collect_with_limits(&entry, limits).unwrap().len(), 3);
        assert!(
            collect_with_limits(&entry, ImportLimits { depth: 1, ..limits })
                .unwrap_err()
                .contains("import depth limit exceeded (max 1)")
        );
        assert!(
            collect_with_limits(
                &entry,
                ImportLimits {
                    sources: 2,
                    ..limits
                }
            )
            .unwrap_err()
            .contains("import source count limit exceeded (max 2)")
        );
    }

    #[test]
    fn total_byte_budget_counts_deduplicated_sources_once() {
        let workspace = Workspace::new();
        let library = "fn answer() -> Number { return 42; }";
        let root = "import \"library.oox\"; import \"./library.oox\"; fn main() {}";
        workspace.write("library.oox", library);
        let entry = workspace.write("main.oox", root);
        let limits = ImportLimits {
            total_bytes: root.len() + library.len(),
            ..ImportLimits::default()
        };
        assert_eq!(collect_with_limits(&entry, limits).unwrap().len(), 2);
        assert!(
            collect_with_limits(
                &entry,
                ImportLimits {
                    total_bytes: limits.total_bytes - 1,
                    ..limits
                }
            )
            .unwrap_err()
            .contains("import total byte limit exceeded")
        );
    }

    #[test]
    fn individual_byte_budget_precedes_utf8_decoding() {
        let workspace = Workspace::new();
        let prefix = "fn main() {} //";
        let source = format!("{prefix}\u{e9}tail");
        let entry = workspace.write("main.oox", &source);
        assert!(
            collect_with_limits(
                &entry,
                ImportLimits {
                    source_bytes: prefix.len(),
                    ..ImportLimits::default()
                }
            )
            .unwrap_err()
            .contains("import source byte limit exceeded")
        );
        assert!(
            collect_with_limits(
                &entry,
                ImportLimits {
                    source_bytes: source.len(),
                    ..ImportLimits::default()
                }
            )
            .is_ok()
        );
        assert!(
            collect_with_limits(
                &entry,
                ImportLimits {
                    source_bytes: source.len() - 1,
                    ..ImportLimits::default()
                }
            )
            .unwrap_err()
            .contains("import source byte limit exceeded")
        );
    }

    #[test]
    fn default_depth_ceiling_rejects_a_long_acyclic_chain() {
        let workspace = Workspace::new();
        for index in 0..=ImportLimits::default().depth {
            let source = if index == ImportLimits::default().depth {
                "".to_owned()
            } else {
                format!("import \"d{}.oox\";", index + 1)
            };
            workspace.write(&format!("d{index}.oox"), &source);
        }
        let error = collect_import_sources(&workspace.0.join("d0.oox")).unwrap_err();
        assert!(error.contains("d128.oox: import depth limit exceeded (max 128)"));
    }

    #[test]
    fn nonregular_and_invalid_utf8_sources_are_rejected() {
        let workspace = Workspace::new();
        assert!(
            collect_import_sources(&workspace.0)
                .unwrap_err()
                .contains("import source must be a regular file")
        );
        let entry = workspace.write("invalid.oox", "");
        fs::write(&entry, [0xff]).unwrap();
        assert!(
            collect_import_sources(&entry)
                .unwrap_err()
                .contains("invalid.oox: invalid UTF-8 import source")
        );
    }

    #[cfg(unix)]
    #[test]
    fn canonical_aliases_do_not_consume_extra_source_slots() {
        let workspace = Workspace::new();
        let library = workspace.write("library.oox", "");
        std::os::unix::fs::symlink(&library, workspace.0.join("alias.oox")).unwrap();
        let entry = workspace.write(
            "main.oox",
            "import \"library.oox\"; import \"alias.oox\"; fn main() {}",
        );
        assert_eq!(
            collect_with_limits(
                &entry,
                ImportLimits {
                    sources: 2,
                    ..ImportLimits::default()
                }
            )
            .unwrap()
            .len(),
            2
        );
    }

    #[test]
    fn nested_diamond_imports_are_deduplicated_and_library_main_is_removed() {
        let workspace = Workspace::new();
        workspace.write(
            "shared.oox",
            "fn shared() -> Number { return 42; } fn main() { println(999); }",
        );
        workspace.write(
            "nested/left.oox",
            "import \"../shared.oox\"; fn left() -> Number { return shared(); }",
        );
        workspace.write(
            "right.oox",
            "import \"shared.oox\"; fn right() -> Number { return shared(); }",
        );
        let entry = workspace.write("main.oox", "import \"nested/left.oox\"; import \"right.oox\"; fn main() { println(left()); println(right()); }");
        let sources = collect_import_sources(&entry).unwrap();
        assert_eq!(sources.len(), 4);
        assert!(sources[0].0.ends_with("shared.oox"));
        assert!(sources[3].0.ends_with("main.oox"));
        let program = load_import_program(&entry).unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.take_output(), vec!["42", "42"]);
    }

    #[test]
    fn imported_class_runs_in_source_and_legacy_vm_harness_checks() {
        let workspace = Workspace::new();
        workspace.write(
            "library.oox",
            "class Imported { var value: Number = 42; } fn main() { println(999); }",
        );
        workspace.write(
            "main.oox",
            "import \"library.oox\"; fn main() { let value = Imported; println(value.value); }",
        );
        let harness = workspace.write(
            "checks.ooxh",
            "check run main.oox\nexpect-output \"42\"\ncheck vm main.oox\nexpect-output \"42\"",
        );
        let report = run_harness(harness).unwrap();
        assert_eq!(report.passed, 2);
        assert_eq!(report.failed, 0);
    }

    #[test]
    fn missing_import_reports_importer_and_requested_path() {
        let workspace = Workspace::new();
        let entry = workspace.write("main.oox", "import \"absent.oox\"; fn main() {}");
        let error = load_import_program(&entry).unwrap_err();
        assert!(error.contains("main.oox: missing import `absent.oox`"));
    }

    #[test]
    fn cycles_fail_before_source_execution() {
        let workspace = Workspace::new();
        let entry = workspace.write("main.oox", "import \"other.oox\"; fn main() {}");
        workspace.write("other.oox", "import \"main.oox\";");
        assert!(
            load_import_program(&entry)
                .unwrap_err()
                .contains("main.oox: import cycle")
        );
        let harness = workspace.write("cycle.ooxh", "check run main.oox");
        let report = run_harness(harness).unwrap();
        assert_eq!(report.passed, 0);
        assert_eq!(report.failed, 1);
    }

    #[test]
    fn imported_parse_errors_preserve_source_location() {
        let workspace = Workspace::new();
        let entry = workspace.write("main.oox", "import \"broken.oox\"; fn main() {}");
        workspace.write("broken.oox", "fn broken( {");
        assert!(
            load_import_program(&entry)
                .unwrap_err()
                .contains("broken.oox:1:")
        );
    }
}
