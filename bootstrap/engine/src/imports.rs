use std::collections::HashMap;
#[cfg(test)]
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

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

fn open_import_source(path: &Path) -> Result<fs::File, String> {
    // Without nonblocking opens, retain the early nonregular-path refusal too.
    #[cfg(not(unix))]
    if !fs::metadata(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .is_file()
    {
        return Err(format!(
            "{}: import source must be a regular file",
            path.display()
        ));
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = options
        .open(path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if !file
        .metadata()
        .map_err(|error| format!("{}: {error}", path.display()))?
        .is_file()
    {
        return Err(format!(
            "{}: import source must be a regular file",
            path.display()
        ));
    }
    Ok(file)
}

fn read_import_source(
    reader: impl Read,
    path: &Path,
    limits: ImportLimits,
    remaining: usize,
) -> Result<String, String> {
    let allowance = limits.source_bytes.min(remaining);
    let probe = (allowance as u64)
        .checked_add(1)
        .ok_or_else(|| format!("{}: invalid import byte limit", path.display()))?;
    let mut bytes = Vec::new();
    reader
        .take(probe)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if bytes.len() > limits.source_bytes {
        return Err(format!(
            "{}: import source byte limit exceeded (max {})",
            path.display(),
            limits.source_bytes
        ));
    }
    if bytes.len() > remaining {
        return Err(format!(
            "{}: import total byte limit exceeded (max {})",
            path.display(),
            limits.total_bytes
        ));
    }
    String::from_utf8(bytes).map_err(|_| format!("{}: invalid UTF-8 import source", path.display()))
}

pub fn collect_import_sources(path: &Path) -> Result<Vec<(String, String)>, String> {
    collect_with_limits(path, ImportLimits::default())
}

fn collect_with_limits(path: &Path, limits: ImportLimits) -> Result<Vec<(String, String)>, String> {
    let entry = fs::canonicalize(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut controller = crate::runtime::ImportGraphController::new(
        limits.depth,
        limits.sources,
        limits.source_bytes,
        limits.total_bytes,
    )?;
    // Opaque canonical identities preserve non-UTF-8 paths without giving the policy file access.
    let mut identities = HashMap::from([(entry.clone(), 0usize)]);
    let mut paths = vec![entry];
    let mut loaded = HashMap::new();
    let mut sources = Vec::new();
    let mut observation = controller.current()?;
    loop {
        let action = observation["action"]
            .as_str()
            .ok_or("invalid import graph action")?;
        if action == "done" {
            return Ok(sources);
        }
        let identity = observation["identity"]
            .as_str()
            .ok_or("invalid import source identity")?;
        let index = identity
            .parse::<usize>()
            .map_err(|_| "invalid import source identity")?;
        let path = paths.get(index).ok_or("unknown import source identity")?;
        match action {
            "load" => {
                let remaining = observation["remainingBytes"]
                    .as_u64()
                    .and_then(|value| usize::try_from(value).ok())
                    .ok_or("invalid import byte allowance")?;
                let source =
                    read_import_source(open_import_source(path)?, path, limits, remaining)?;
                let program = parse_source(path, &source)?;
                let imports = program
                    .items
                    .into_iter()
                    .filter_map(|item| match item {
                        Item::Import(import) => Some(import.path),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                observation = controller.advance("load", identity, source.len(), &imports)?;
                if loaded.insert(index, source).is_some() {
                    return Err("replayed import source load".into());
                }
            }
            "resolve" => {
                let requested = observation["requested"]
                    .as_str()
                    .ok_or("invalid import edge")?;
                let parent = path.parent().unwrap_or_else(|| Path::new("."));
                let imported = fs::canonicalize(parent.join(requested))
                    .map_err(|_| format!("{}: missing import `{requested}`", path.display()))?;
                let next = if let Some(index) = identities.get(&imported) {
                    *index
                } else {
                    let index = paths.len();
                    identities.insert(imported.clone(), index);
                    paths.push(imported);
                    index
                };
                observation = controller.advance("resolve", &next.to_string(), 0, &[])?;
            }
            "emit" => {
                let source = loaded
                    .remove(&index)
                    .ok_or("unloaded import source emission")?;
                sources.push((path.to_string_lossy().into_owned(), source));
                observation = controller.advance("emit", identity, 0, &[])?;
            }
            "failed" => {
                return Err(format!(
                    "{}: {}",
                    path.display(),
                    observation["error"]
                        .as_str()
                        .ok_or("invalid import graph diagnostic")?
                ));
            }
            _ => return Err("invalid import graph action".into()),
        }
    }
}

pub fn load_import_program(path: &Path) -> Result<Program, String> {
    let sources = collect_import_sources(path)?;
    let entry = sources
        .len()
        .checked_sub(1)
        .ok_or("empty import source graph")?;
    let mut items = Vec::new();
    for (index, (source_path, source)) in sources.into_iter().enumerate() {
        let mut program = parse_source(Path::new(&source_path), &source)?;
        // The policy emits the entry last; display paths are not canonical identities.
        if index != entry {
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

#[cfg(test)]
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
    let file = open_import_source(&path)?;
    let source = read_import_source(
        file,
        &path,
        limits,
        limits.total_bytes.saturating_sub(*total_bytes),
    )?;
    *total_bytes += source.len();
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
    fn language_import_graph_matches_independent_rust_dfs_matrix() {
        let workspace = Workspace::new();
        let edges = [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)];
        for mask in 0..64 {
            for node in 0..3 {
                let mut source = String::new();
                for (bit, (from, to)) in edges.iter().enumerate() {
                    if *from == node && mask & (1 << bit) != 0 {
                        source.push_str(&format!("import \"n{to}.oox\";\n"));
                    }
                }
                workspace.write(&format!("n{node}.oox"), &source);
            }
            let entry = fs::canonicalize(workspace.0.join("n0.oox")).unwrap();
            for (depth, count) in [(3, 3), (2, 2)] {
                let limits = ImportLimits {
                    depth,
                    sources: count,
                    ..ImportLimits::default()
                };
                let mut expected = Vec::new();
                let result = collect_source(
                    &entry,
                    &mut HashSet::new(),
                    &mut HashSet::new(),
                    &mut expected,
                    limits,
                    &mut 0,
                )
                .map(|()| expected);
                assert_eq!(
                    collect_with_limits(&entry, limits),
                    result,
                    "mask={mask} depth={depth} count={count}"
                );
            }
        }
    }

    #[test]
    fn language_import_graph_full_source_capacity_and_error_ordering() {
        let workspace = Workspace::new();
        let mut root = String::new();
        for index in 1..4096 {
            workspace.write(&format!("n{index}.oox"), "");
            root.push_str(&format!("import \"n{index}.oox\";\n"));
        }
        let entry = workspace.write("main.oox", &root);
        let sources = collect_import_sources(&entry).unwrap();
        assert_eq!(sources.len(), 4096);
        assert!(sources[0].0.ends_with("/n1.oox"));
        assert!(sources[4094].0.ends_with("/n4095.oox"));
        assert!(sources[4095].0.ends_with("/main.oox"));
        root.push_str("import \"extra.oox\";");
        workspace.write("extra.oox", "");
        workspace.write("main.oox", &root);
        assert!(
            collect_import_sources(&entry)
                .unwrap_err()
                .contains("import source count limit exceeded (max 4096)")
        );
        workspace.write("main.oox", "import \"broken.oox\"; import \"missing.oox\";");
        workspace.write("broken.oox", "fn invalid( {");
        assert!(
            collect_import_sources(&entry)
                .unwrap_err()
                .contains("broken.oox:1:")
        );
    }

    #[cfg(unix)]
    #[test]
    fn language_import_graph_preserves_raw_edges() {
        let workspace = Workspace::new();
        let directory = workspace.0.join("d雪");
        fs::create_dir(&directory).unwrap();
        fs::write(directory.join("line\n雪.oox"), "").unwrap();
        let entry = directory.join("main.oox");
        fs::write(
            &entry,
            "import \"line\\n雪.oox\"; import \"./line\\n雪.oox\";",
        )
        .unwrap();
        let sources = collect_import_sources(&entry).unwrap();
        assert_eq!(sources.len(), 2);
        assert!(sources[0].0.ends_with("/line\n雪.oox"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn language_import_graph_preserves_non_utf8_canonical_identities() {
        use std::os::unix::ffi::OsStringExt;
        let workspace = Workspace::new();
        let directory = workspace
            .0
            .join(std::ffi::OsString::from_vec(vec![b'd', 0xff]));
        fs::create_dir(&directory).unwrap();
        fs::write(directory.join("child.oox"), "").unwrap();
        let entry = directory.join("main.oox");
        fs::write(&entry, "import \"child.oox\";").unwrap();
        assert_eq!(collect_import_sources(&entry).unwrap().len(), 2);
        assert!(
            load_import_program(&entry)
                .unwrap()
                .items
                .iter()
                .all(|item| !matches!(item, Item::Function(function) if function.name == "main"))
        );
        let library = directory.join(std::ffi::OsString::from_vec(vec![b'f', 0xfe]));
        let entry = directory.join(std::ffi::OsString::from_vec(vec![b'f', 0xff]));
        fs::write(&library, "fn main() { println(99); }").unwrap();
        std::os::unix::fs::symlink(&library, directory.join("alias.oox")).unwrap();
        fs::write(&entry, "import \"alias.oox\"; fn main() { println(42); }").unwrap();
        let sources = collect_import_sources(&entry).unwrap();
        assert_eq!(sources[0].0, sources[1].0);
        let program = load_import_program(&entry).unwrap();
        let mut runtime = Runtime::new(&program);
        runtime.run_main().unwrap();
        assert_eq!(runtime.take_output(), ["42"]);
    }

    #[test]
    fn source_reads_obey_remaining_budget_and_one_byte_overflow_probe() {
        let limits = ImportLimits {
            source_bytes: 4,
            total_bytes: 6,
            ..ImportLimits::default()
        };
        let mut reader = std::io::Cursor::new(b"abcdefgh".to_vec());
        assert!(
            read_import_source(&mut reader, Path::new("input.oox"), limits, 1)
                .unwrap_err()
                .contains("import total byte limit exceeded (max 6)")
        );
        assert_eq!(reader.position(), 2);
        reader.set_position(0);
        assert!(
            read_import_source(&mut reader, Path::new("input.oox"), limits, 6)
                .unwrap_err()
                .contains("import source byte limit exceeded (max 4)")
        );
        assert_eq!(reader.position(), 5);
        assert_eq!(
            read_import_source(
                std::io::Cursor::new("\u{96ea}a"),
                Path::new("input.oox"),
                limits,
                4
            )
            .unwrap(),
            "\u{96ea}a"
        );
        assert_eq!(
            read_import_source(std::io::empty(), Path::new("empty.oox"), limits, 0).unwrap(),
            ""
        );
        let mut reader = std::io::repeat(b'x');
        assert!(
            read_import_source(&mut reader, Path::new("input.oox"), limits, 0)
                .unwrap_err()
                .contains("import total byte limit exceeded")
        );
        assert!(
            read_import_source(
                std::io::Cursor::new([0xff]),
                Path::new("invalid.oox"),
                limits,
                1
            )
            .unwrap_err()
            .contains("invalid UTF-8 import source")
        );
    }

    #[cfg(unix)]
    #[test]
    fn source_admission_is_nonblocking_and_reads_the_validated_descriptor() {
        use std::os::fd::AsRawFd;
        use std::os::unix::ffi::OsStrExt;
        let workspace = Workspace::new();
        let body = "fn main() {}";
        let entry = workspace.write("main.oox", body);
        let file = open_import_source(&entry).unwrap();
        let flags = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETFL) };
        assert!(flags >= 0 && flags & libc::O_NONBLOCK != 0);
        fs::rename(&entry, workspace.0.join("saved.oox")).unwrap();
        let name = std::ffi::CString::new(entry.as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        let limits = ImportLimits::default();
        assert_eq!(
            read_import_source(file, &entry, limits, limits.total_bytes).unwrap(),
            body
        );
        assert!(
            open_import_source(&entry)
                .unwrap_err()
                .contains("import source must be a regular file")
        );
        assert!(
            collect_import_sources(&entry)
                .unwrap_err()
                .contains("import source must be a regular file")
        );
        fs::remove_file(&entry).unwrap();
        std::os::unix::fs::symlink("saved.oox", &entry).unwrap();
        assert_eq!(collect_import_sources(&entry).unwrap().len(), 1);
        assert_eq!(
            fs::read_to_string(workspace.0.join("saved.oox")).unwrap(),
            body
        );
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
