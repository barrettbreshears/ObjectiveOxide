use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::{
    compiler_bytecode_for_host, compiler_typecheck_sources_for_host,
    execute_bytecode_for_host_with_settings, Parser, Runtime, RuntimeOptions, Value,
};

const HARNESS_INPUT_MAX_BYTES: u64 = 8 * 1024 * 1024;
const HARNESS_TYPECHECK_MAX_FILES: usize = 1024;
const HARNESS_TYPECHECK_MAX_BYTES: u64 = 32 * 1024 * 1024;

fn read_harness_text(path: &Path) -> Result<String, HarnessError> {
    read_harness_text_with_allowance(path, HARNESS_INPUT_MAX_BYTES)
}

fn read_harness_text_with_allowance(path: &Path, allowance: u64) -> Result<String, HarnessError> {
    let limit = HARNESS_INPUT_MAX_BYTES.min(allowance);
    let read = || -> io::Result<String> {
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NONBLOCK);
        }
        let file = options.open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "harness input must be a regular file",
            ));
        }
        if metadata.len() > limit {
            return Err(harness_input_size_error(limit));
        }
        read_harness_text_with_limit(file, limit)
    };
    read().map_err(|error| HarnessError::new(format!("{}: {error}", path.display())))
}

fn harness_input_size_error(limit: u64) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("harness input exceeds {limit} byte limit"),
    )
}

fn read_harness_text_with_limit(reader: impl Read, limit: u64) -> io::Result<String> {
    let probe_limit = limit.checked_add(1).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "invalid harness input limit")
    })?;
    let mut bytes = Vec::new();
    reader.take(probe_limit).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(harness_input_size_error(limit));
    }
    String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "harness input must be UTF-8"))
}

#[derive(Debug, Clone, PartialEq)]
pub struct HarnessReport {
    pub passed: usize,
    pub failed: usize,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HarnessContext {
    pub name: Option<String>,
    pub settings: std::collections::HashMap<String, String>,
}

impl HarnessContext {
    pub fn into_runtime_options(self) -> RuntimeOptions {
        let mut options = RuntimeOptions::default();
        options.harness_name = self.name;
        options.settings.extend(self.settings);
        options
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HarnessError {
    pub message: String,
}

impl HarnessError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for HarnessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for HarnessError {}

#[derive(Debug, Clone, PartialEq)]
enum Check {
    Parse {
        path: PathBuf,
    },
    Run {
        path: PathBuf,
        expect_output: Vec<OutputExpectation>,
    },
    Vm {
        path: PathBuf,
        expect_output: Vec<OutputExpectation>,
    },
    BootstrapVm {
        path: PathBuf,
        expect_output: Vec<OutputExpectation>,
    },
    BootstrapVmError {
        path: PathBuf,
        expect_error_prefix: Option<String>,
    },
    Conformance {
        path: PathBuf,
    },
    ConformanceError {
        path: PathBuf,
        expect_error: Option<String>,
    },
    ConformanceLimit {
        path: PathBuf,
        source_error_prefix: Option<String>,
        bytecode_error_prefix: Option<String>,
    },
    Typecheck {
        paths: Vec<PathBuf>,
    },
}

#[derive(Debug, Clone, PartialEq)]
enum OutputExpectation {
    Exact(String),
    Prefix(String),
}

#[derive(Debug, Clone, PartialEq)]
struct HarnessDefinition {
    context: HarnessContext,
    checks: Vec<Check>,
}

pub fn run_harness(path: impl AsRef<Path>) -> Result<HarnessReport, HarnessError> {
    run_harness_with_setup(path, |_| {})
}

/// Let the command prepare fixtures once, after admission and before any checks.
pub fn run_harness_with_setup(
    path: impl AsRef<Path>,
    prepare: impl FnOnce(&mut HarnessContext),
) -> Result<HarnessReport, HarnessError> {
    let path = path.as_ref();
    let source = read_harness_text(path)?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let mut definition = parse_harness(&source, base_dir)?;
    prepare(&mut definition.context);

    let mut passed = 0;
    let mut failed = 0;

    for check in definition.checks {
        match run_check(&check, &definition.context) {
            Ok(()) => {
                passed += 1;
                println!("PASS {}", check_name(&check));
            }
            Err(error) => {
                failed += 1;
                eprintln!("FAIL {}: {error}", check_name(&check));
            }
        }
    }

    Ok(HarnessReport { passed, failed })
}

pub fn load_harness_context(path: impl AsRef<Path>) -> Result<HarnessContext, HarnessError> {
    let path = path.as_ref();
    let source = read_harness_text(path)?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    Ok(parse_harness(&source, base_dir)?.context)
}

pub fn validate_contract_harness(path: impl AsRef<Path>) -> Result<(), HarnessError> {
    let path = path.as_ref();
    let source = read_harness_text(path)?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let definition = parse_harness(&source, base_dir)?;
    if definition.checks.is_empty() {
        return Err(HarnessError::new(
            "contract harness must declare at least one check",
        ));
    }
    Ok(())
}

fn parse_harness(source: &str, base_dir: &Path) -> Result<HarnessDefinition, HarnessError> {
    let report = crate::harness_admission_for_host(source).map_err(HarnessError::new)?;
    decode_harness_admission(&report, base_dir)
}

fn decode_harness_admission(report: &serde_json::Value, base_dir: &Path) -> Result<HarnessDefinition, HarnessError> {
    let invalid = || HarnessError::new("invalid harness admission result");
    if report.get("kind").and_then(serde_json::Value::as_str) != Some("native-harness-admission")
        || report.get("formatVersion").and_then(serde_json::Value::as_u64) != Some(1) {
        return Err(invalid());
    }
    let error = report.get("error").and_then(serde_json::Value::as_str).ok_or_else(invalid)?;
    match report.get("valid").and_then(serde_json::Value::as_bool) {
        Some(false) if !error.is_empty() => return Err(HarnessError::new(error)),
        Some(true) if error.is_empty() => {},
        _ => return Err(invalid()),
    }
    let named = report.get("named").and_then(serde_json::Value::as_bool).ok_or_else(invalid)?;
    let name = report.get("name").and_then(serde_json::Value::as_str).ok_or_else(invalid)?;
    if !named && !name.is_empty() { return Err(invalid()); }
    let settings = serde_json::from_value(report.get("settings").ok_or_else(invalid)?.clone()).map_err(|_| invalid())?;
    let encoded = report.get("checks").and_then(serde_json::Value::as_str).ok_or_else(invalid)?;
    struct WireCheck {
        kind: String, paths: Vec<String>, output: String,
        error: Option<String>, error_prefix: Option<String>,
        source_error_prefix: Option<String>, bytecode_error_prefix: Option<String>,
    }
    fn field<T: serde::de::DeserializeOwned>(row: &serde_json::Value, key: &str) -> Result<T, HarnessError> {
        serde_json::from_value(row.get(key).cloned().unwrap_or(serde_json::Value::Null))
            .map_err(|_| HarnessError::new("invalid harness admission result"))
    }
    let mut checks = Vec::new();
    for row in encoded.lines() {
        let value: serde_json::Value = serde_json::from_str(row).map_err(|_| invalid())?;
        if value.as_object().ok_or_else(invalid)?.keys().any(|key| !matches!(key.as_str(),
            "kind" | "paths" | "output" | "error" | "errorPrefix" | "sourceErrorPrefix" | "bytecodeErrorPrefix")) { return Err(invalid()); }
        let row = WireCheck { kind: field(&value, "kind")?, paths: field(&value, "paths")?, output: field(&value, "output")?,
            error: field(&value, "error")?, error_prefix: field(&value, "errorPrefix")?,
            source_error_prefix: field(&value, "sourceErrorPrefix")?, bytecode_error_prefix: field(&value, "bytecodeErrorPrefix")? };
        if row.paths.is_empty() || (row.kind == "typecheck" && row.paths.len() > HARNESS_TYPECHECK_MAX_FILES)
            || (row.kind != "typecheck" && row.paths.len() != 1) { return Err(invalid()); }
        if (row.error.is_some() && row.kind != "conformance-error")
            || (row.error_prefix.is_some() && row.kind != "bootstrap-vm-error")
            || ((row.source_error_prefix.is_some() || row.bytecode_error_prefix.is_some()) && row.kind != "conformance-limit") {
            return Err(invalid());
        }
        let mut expect_output = Vec::new();
        for output in row.output.lines() {
            let output: serde_json::Value = serde_json::from_str(output).map_err(|_| invalid())?;
            if output.as_object().ok_or_else(invalid)?.len() != 2 { return Err(invalid()); }
            let kind: String = field(&output, "kind")?;
            let value: String = field(&output, "value")?;
            expect_output.push(match kind.as_str() {
                "expect-output" => OutputExpectation::Exact(value),
                "expect-output-prefix" => OutputExpectation::Prefix(value),
                _ => return Err(invalid()),
            });
        }
        if !expect_output.is_empty() && !matches!(row.kind.as_str(), "run" | "vm" | "bootstrap-vm") { return Err(invalid()); }
        let paths = row.paths.iter().map(|path| base_dir.join(path)).collect::<Vec<_>>();
        let path = paths[0].clone();
        checks.push(match row.kind.as_str() {
            "parse" => Check::Parse { path },
            "run" => Check::Run { path, expect_output },
            "vm" => Check::Vm { path, expect_output },
            "bootstrap-vm" => Check::BootstrapVm { path, expect_output },
            "bootstrap-vm-error" => Check::BootstrapVmError { path, expect_error_prefix: row.error_prefix },
            "conformance" => Check::Conformance { path },
            "conformance-error" => Check::ConformanceError { path, expect_error: row.error },
            "conformance-limit" => Check::ConformanceLimit { path, source_error_prefix: row.source_error_prefix, bytecode_error_prefix: row.bytecode_error_prefix },
            "typecheck" => Check::Typecheck { paths },
            _ => return Err(invalid()),
        });
    }
    Ok(HarnessDefinition { context: HarnessContext { name: named.then(|| name.to_owned()), settings }, checks })
}

#[cfg(test)]
fn parse_harness_legacy(source: &str, base_dir: &Path) -> Result<HarnessDefinition, HarnessError> {
    let mut context = HarnessContext::default();
    let mut checks = Vec::new();
    let mut current: Option<Check> = None;

    for (line_number, raw_line) in source.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((keyword, rest)) = line.split_once(' ') else {
            return Err(HarnessError::new(format!(
                "line {}: expected harness directive",
                line_number + 1
            )));
        };

        match keyword {
            "name" => {
                if context.name.is_some() {
                    return Err(HarnessError::new(format!(
                        "line {}: duplicate harness name",
                        line_number + 1
                    )));
                }
                context.name = Some(unquote(rest).ok_or_else(|| {
                    HarnessError::new(format!(
                        "line {}: expected quoted harness name",
                        line_number + 1
                    ))
                })?);
            }
            "set" => {
                let Some((key, value)) = rest.split_once(' ') else {
                    return Err(HarnessError::new(format!(
                        "line {}: expected `set <key> <quoted value>`",
                        line_number + 1
                    )));
                };
                let key = key.trim();
                if key.is_empty() {
                    return Err(HarnessError::new(format!(
                        "line {}: empty harness setting key",
                        line_number + 1
                    )));
                }
                if context.settings.contains_key(key) {
                    return Err(HarnessError::new(format!(
                        "line {}: duplicate harness setting",
                        line_number + 1
                    )));
                }
                context.settings.insert(
                    key.to_string(),
                    unquote(value).ok_or_else(|| {
                        HarnessError::new(format!(
                            "line {}: expected quoted setting value",
                            line_number + 1
                        ))
                    })?,
                );
            }
            "check" => {
                if let Some(check) = current.take() {
                    checks.push(check);
                }
                current = Some(parse_check(rest, base_dir, line_number + 1)?);
            }
            "expect-output" | "expect-output-prefix" => {
                let Some(check) = &mut current else {
                    return Err(HarnessError::new(format!(
                        "line {}: `expect-output` must follow an executable check",
                        line_number + 1
                    )));
                };
                let expect_output = match check {
                    Check::Run { expect_output, .. }
                    | Check::Vm { expect_output, .. }
                    | Check::BootstrapVm { expect_output, .. } => expect_output,
                    Check::Parse { .. }
                    | Check::BootstrapVmError { .. }
                    | Check::Conformance { .. }
                    | Check::ConformanceError { .. }
                    | Check::ConformanceLimit { .. }
                    | Check::Typecheck { .. } => {
                        return Err(HarnessError::new(format!(
                            "line {}: `expect-output` cannot follow this check",
                            line_number + 1
                        )));
                    }
                };
                let value = unquote(rest).ok_or_else(|| {
                    HarnessError::new(format!(
                        "line {}: expected quoted output string",
                        line_number + 1
                    ))
                })?;
                expect_output.push(if keyword == "expect-output" {
                    OutputExpectation::Exact(value)
                } else {
                    OutputExpectation::Prefix(value)
                });
            }
            "expect-error-prefix" => {
                let Some(check) = &mut current else {
                    return Err(HarnessError::new(format!(
                        "line {}: `expect-error-prefix` must follow an error check",
                        line_number + 1
                    )));
                };
                let expect_error_prefix = match check {
                    Check::BootstrapVmError {
                        expect_error_prefix,
                        ..
                    } => expect_error_prefix,
                    _ => {
                        return Err(HarnessError::new(format!(
                            "line {}: `expect-error-prefix` must follow a `bootstrap-vm-error` check",
                            line_number + 1
                        )));
                    }
                };
                if expect_error_prefix.is_some() {
                    return Err(HarnessError::new(format!(
                        "line {}: an error check accepts one `expect-error-prefix` directive",
                        line_number + 1
                    )));
                }
                *expect_error_prefix = Some(unquote(rest).ok_or_else(|| {
                    HarnessError::new(format!(
                        "line {}: expected quoted error string",
                        line_number + 1
                    ))
                })?);
            }
            "expect-error" => {
                let Some(Check::ConformanceError { expect_error, .. }) = &mut current else {
                    return Err(HarnessError::new(format!(
                        "line {}: `expect-error` must follow a `conformance-error` check",
                        line_number + 1
                    )));
                };
                if expect_error.is_some() {
                    return Err(HarnessError::new(format!(
                        "line {}: `conformance-error` accepts one `expect-error` directive",
                        line_number + 1
                    )));
                }
                *expect_error = Some(unquote(rest).ok_or_else(|| {
                    HarnessError::new(format!(
                        "line {}: expected quoted error string",
                        line_number + 1
                    ))
                })?);
            }
            "expect-source-error-prefix" | "expect-bytecode-error-prefix" => {
                let Some(Check::ConformanceLimit {
                    source_error_prefix,
                    bytecode_error_prefix,
                    ..
                }) = &mut current
                else {
                    return Err(HarnessError::new(format!(
                        "line {}: resource error prefixes must follow a `conformance-limit` check",
                        line_number + 1
                    )));
                };
                let target = if keyword == "expect-source-error-prefix" {
                    source_error_prefix
                } else {
                    bytecode_error_prefix
                };
                if target.is_some() {
                    return Err(HarnessError::new(format!(
                        "line {}: `{keyword}` accepts one value",
                        line_number + 1
                    )));
                }
                *target = Some(unquote(rest).ok_or_else(|| {
                    HarnessError::new(format!(
                        "line {}: expected quoted error prefix",
                        line_number + 1
                    ))
                })?);
            }
            _ => {
                return Err(HarnessError::new(format!(
                    "line {}: unknown directive `{keyword}`",
                    line_number + 1
                )));
            }
        }
    }

    if let Some(check) = current {
        checks.push(check);
    }

    Ok(HarnessDefinition { context, checks })
}

#[cfg(test)]
fn parse_check(rest: &str, base_dir: &Path, line_number: usize) -> Result<Check, HarnessError> {
    let Some((kind, path_text)) = rest.split_once(' ') else {
        return Err(HarnessError::new(format!(
            "line {line_number}: expected `check <kind> <path>`"
        )));
    };
    if kind == "typecheck"
        && path_text
            .split_whitespace()
            .take(HARNESS_TYPECHECK_MAX_FILES + 1)
            .count()
            > HARNESS_TYPECHECK_MAX_FILES
    {
        return Err(HarnessError::new(format!("line {line_number}: harness typecheck exceeds {HARNESS_TYPECHECK_MAX_FILES} source entry limit")));
    }
    let paths = path_text
        .split_whitespace()
        .map(|path| base_dir.join(path.trim()))
        .collect::<Vec<_>>();
    let Some(path) = paths.first().cloned() else {
        return Err(HarnessError::new(format!(
            "line {line_number}: expected at least one path"
        )));
    };

    match kind {
        "parse" => Ok(Check::Parse { path }),
        "run" => Ok(Check::Run {
            path,
            expect_output: Vec::new(),
        }),
        "vm" => Ok(Check::Vm {
            path,
            expect_output: Vec::new(),
        }),
        "bootstrap-vm" => Ok(Check::BootstrapVm {
            path,
            expect_output: Vec::new(),
        }),
        "bootstrap-vm-error" => Ok(Check::BootstrapVmError {
            path,
            expect_error_prefix: None,
        }),
        "conformance" => Ok(Check::Conformance { path }),
        "conformance-error" => Ok(Check::ConformanceError {
            path,
            expect_error: None,
        }),
        "conformance-limit" => Ok(Check::ConformanceLimit {
            path,
            source_error_prefix: None,
            bytecode_error_prefix: None,
        }),
        "typecheck" => Ok(Check::Typecheck { paths }),
        _ => Err(HarnessError::new(format!(
            "line {line_number}: unknown check kind `{kind}`"
        ))),
    }
}

struct HarnessObservation {
    available: bool,
    succeeded: bool,
    output: Vec<String>,
    error: String,
    diagnostic: String,
}

impl HarnessObservation {
    fn success(output: Vec<String>) -> Self {
        Self { available: true, succeeded: true, output, error: String::new(), diagnostic: String::new() }
    }
    fn failure(error: HarnessError) -> Self {
        Self { available: false, succeeded: false, output: Vec::new(), diagnostic: error.message.clone(), error: error.message }
    }
    fn result(result: Result<Vec<String>, HarnessError>) -> Self {
        match result { Ok(output) => Self::success(output), Err(error) => Self::failure(error) }
    }
}

fn run_check(check: &Check, context: &HarnessContext) -> Result<(), HarnessError> {
    let (kind, path, paths, expected, error, source, bytecode):
        (&str, Option<&PathBuf>, &[PathBuf], &[OutputExpectation], Option<&str>, Option<&str>, Option<&str>) = match check {
        Check::Parse { path } => ("parse", Some(path), &[], &[], None, None, None),
        Check::Run { path, expect_output } => ("run", Some(path), &[], expect_output, None, None, None),
        Check::Vm { path, expect_output } => ("vm", Some(path), &[], expect_output, None, None, None),
        Check::BootstrapVm { path, expect_output } => ("bootstrap-vm", Some(path), &[], expect_output, None, None, None),
        Check::BootstrapVmError { path, expect_error_prefix } => ("bootstrap-vm-error", Some(path), &[], &[], expect_error_prefix.as_deref(), None, None),
        Check::Conformance { path } => ("conformance", Some(path), &[], &[], None, None, None),
        Check::ConformanceError { path, expect_error } => ("conformance-error", Some(path), &[], &[], expect_error.as_deref(), None, None),
        Check::ConformanceLimit { path, source_error_prefix, bytecode_error_prefix } =>
            ("conformance-limit", Some(path), &[], &[], None, source_error_prefix.as_deref(), bytecode_error_prefix.as_deref()),
        Check::Typecheck { paths } => ("typecheck", None, paths, &[], None, None, None),
    };
    let mut expectations = Vec::new();
    for expected in expected {
        let (mode, value) = match expected { OutputExpectation::Exact(value) => ("exact", value), OutputExpectation::Prefix(value) => ("prefix", value) };
        expectations.push((mode.to_owned(), value.clone()));
    }
    let mut controller = crate::HarnessController::new(kind, &expectations, error, source, bytecode).map_err(HarnessError::new)?;
    let mut report = controller.current().map_err(HarnessError::new)?;
    let mut artifact = None;
    for _ in 0..8 {
        let action = report["action"].as_str().ok_or_else(|| HarnessError::new("invalid harness action"))?;
        match action {
            "passed" => return Ok(()),
            "failed" => return Err(HarnessError::new(report["error"].as_str().unwrap_or("invalid harness diagnostic"))),
            _ => {},
        }
        let entry = || path.ok_or_else(|| HarnessError::new("harness action requires a source path"));
        let observation = match action {
            "parse" => HarnessObservation::result(parse_program(entry()?).map(|_| Vec::new())),
            "typecheck" => {
                let result = (|| {
                    let sources = collect_harness_typecheck_sources(paths, HARNESS_TYPECHECK_MAX_FILES, HARNESS_TYPECHECK_MAX_BYTES)?;
                    let borrowed = sources.iter().map(|(path, source)| (path.as_str(), source.as_str())).collect::<Vec<_>>();
                    compiler_typecheck_sources_for_host(&borrowed).map_err(|error| HarnessError::new(format!("typecheck error: {error}")))?;
                    Ok(Vec::new())
                })();
                HarnessObservation::result(result)
            },
            "compile-legacy" => {
                let result = (|| {
                    let source = read_harness_text(entry()?)?;
                    let bytecode = compiler_bytecode_for_host(&source).map_err(|error| HarnessError::new(format!("bytecode error: {error}")))?;
                    if !bytecode.lines().any(|line| line == "entry main") { return Err(HarnessError::new("bytecode has no main entry")); }
                    Ok(Vec::new())
                })();
                HarnessObservation::result(result)
            },
            "compile-bootstrap" => {
                let result = (|| {
                    let compiler = parse_program(Path::new("compiler/ooxc.oox"))?;
                    let mut options = context.clone().into_runtime_options().for_compiler_invocation();
                    options.settings.insert("compiler.input".into(), entry()?.to_string_lossy().into_owned());
                    options.settings.insert("compiler.mode".into(), "bytecode-value".into());
                    let mut runtime = Runtime::with_options(&compiler, options);
                    let result = runtime.run_main().map_err(|error| HarnessError::new(format!("bootstrap compiler error: {error}")))?;
                    let Value::String(bytecode) = result else { return Err(HarnessError::new("bootstrap compiler returned a non-string result")); };
                    if bytecode.starts_with("compiler-error\n") { return Err(HarnessError::new(bytecode)); }
                    if !bytecode.starts_with("oox-bytecode 1\n") {
                        return Err(HarnessError::new("bootstrap compiler returned unsupported bytecode"));
                    }
                    if !bytecode.lines().any(|line| line == "entry main") || !bytecode.lines().any(|line| line == "fn main") {
                        return Err(HarnessError::new("bootstrap compiler returned invalid bytecode structure"));
                    }
                    crate::validate_bytecode_structure_for_host(&bytecode, true)
                        .map_err(|_| HarnessError::new("bootstrap compiler returned invalid bytecode structure"))?;
                    Ok(bytecode)
                })();
                match result {
                    Ok(bytecode) => { artifact = Some(bytecode); HarnessObservation::success(Vec::new()) },
                    Err(error) => HarnessObservation::failure(error),
                }
            },
            "run-source" => {
                match crate::imports::load_import_program(entry()?) {
                    Err(error) => HarnessObservation::failure(HarnessError::new(error)),
                    Ok(program) => {
                        let mut runtime = Runtime::with_options(&program, context.clone().into_runtime_options());
                        let result = runtime.run_main();
                        let output = runtime.take_output();
                        match result {
                            Ok(_) => HarnessObservation::success(output),
                            Err(error) => HarnessObservation { available: true, succeeded: false, output, diagnostic: error.to_string(), error: error.message },
                        }
                    },
                }
            },
            "run-bytecode" => {
                let bytecode = artifact.as_deref().ok_or_else(|| HarnessError::new("harness bytecode artifact is unavailable"))?;
                match execute_bytecode_for_host_with_settings(bytecode, context.settings.clone()) {
                    Ok(output) => HarnessObservation::success(output),
                    Err(error) => HarnessObservation { available: true, succeeded: false, output: Vec::new(), diagnostic: format!("bootstrap vm error: {error}"), error },
                }
            },
            _ => return Err(HarnessError::new("invalid harness execution action")),
        };
        report = controller.advance(action, observation.available, observation.succeeded, &observation.output, &observation.error, &observation.diagnostic)
            .map_err(HarnessError::new)?;
    }
    Err(HarnessError::new("harness transition limit exceeded"))
}
fn collect_harness_typecheck_sources(
    paths: &[PathBuf],
    max_files: usize,
    max_bytes: u64,
) -> Result<Vec<(String, String)>, HarnessError> {
    if paths.len() > max_files {
        return Err(HarnessError::new(format!(
            "harness typecheck exceeds {max_files} source entry limit"
        )));
    }
    let mut sources = Vec::with_capacity(paths.len());
    let mut total = 0u64;
    for path in paths {
        let remaining = max_bytes - total;
        let source = read_harness_text_with_allowance(path, remaining).map_err(|error| {
            if remaining < HARNESS_INPUT_MAX_BYTES {
                HarnessError::new(format!(
                    "harness typecheck source budget ({max_bytes} aggregate bytes): {error}"
                ))
            } else {
                error
            }
        })?;
        total += source.len() as u64;
        sources.push((path.display().to_string(), source));
    }
    Ok(sources)
}

#[cfg(test)]
fn output_matches(expectations: &[OutputExpectation], output: &[String]) -> bool {
    expectations.len() == output.len()
        && expectations
            .iter()
            .zip(output)
            .all(|(expectation, actual)| match expectation {
                OutputExpectation::Exact(expected) => actual == expected,
                OutputExpectation::Prefix(prefix) => actual.starts_with(prefix),
            })
}

fn parse_program(path: &Path) -> Result<crate::ast::Program, HarnessError> {
    let source = read_harness_text(path)?;
    let mut parser = Parser::new(&source).map_err(|error| {
        HarnessError::new(format!(
            "{}:{}:{}: {}",
            path.display(),
            error.line,
            error.column,
            error.message
        ))
    })?;
    parser.parse_program().map_err(|error| {
        HarnessError::new(format!(
            "{}:{}:{}: {}",
            path.display(),
            error.line,
            error.column,
            error.message
        ))
    })
}

fn check_name(check: &Check) -> String {
    match check {
        Check::Parse { path } => format!("parse {}", path.display()),
        Check::Run { path, .. } => format!("run {}", path.display()),
        Check::Vm { path, .. } => format!("vm {}", path.display()),
        Check::BootstrapVm { path, .. } => format!("bootstrap-vm {}", path.display()),
        Check::BootstrapVmError { path, .. } => format!("bootstrap-vm-error {}", path.display()),
        Check::Conformance { path } => format!("conformance {}", path.display()),
        Check::ConformanceError { path, .. } => {
            format!("conformance-error {}", path.display())
        }
        Check::ConformanceLimit { path, .. } => {
            format!("conformance-limit {}", path.display())
        }
        Check::Typecheck { paths } => format!(
            "typecheck {}",
            paths
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(" ")
        ),
    }
}

#[cfg(test)]
fn unquote(value: &str) -> Option<String> {
    serde_json::from_str(value.trim()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_admission_matches_legacy_repository_and_check_shapes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let manifest = crate::package_manifest_for_host(&fs::read_to_string(root.join("oox.pkg")).unwrap()).unwrap();
        for path in manifest["graph"]["harnesses"].as_array().unwrap() {
            let path = root.join(path.as_str().unwrap());
            let source = fs::read_to_string(&path).unwrap();
            let base = path.parent().unwrap();
            assert_eq!(parse_harness(&source, base).unwrap(), parse_harness_legacy(&source, base).unwrap(), "{}", path.display());
        }
        for source in [
            "name \"\"\nset alpha\\t \"first\\nvalue\"\ncheck parse first.oox ignored.oox\n",
            "check run a.oox\nexpect-output \"\"\nexpect-output-prefix \"雪\\n\\u0000\\\"\"\ncheck vm b.oox\nexpect-output \"ok\"\ncheck bootstrap-vm c.oox\nexpect-output-prefix \"yes\"\n",
            "check bootstrap-vm-error a.oox\nexpect-error-prefix \"\"\ncheck conformance a.oox\ncheck conformance-error a.oox\nexpect-error \"exact\"\ncheck conformance-limit a.oox\nexpect-source-error-prefix \"source\"\nexpect-bytecode-error-prefix \"bytecode\"\ncheck typecheck a.oox b.oox\n",
            "\u{2003}name \"unicode\"\u{2003}\r\n\u{2003}# comment\ncheck typecheck a.oox\t b.oox\u{2003}c.oox\n",
        ] {
            assert_eq!(parse_harness(source, Path::new("absent")).unwrap(), parse_harness_legacy(source, Path::new("absent")).unwrap());
        }
    }

    #[test]
    fn language_harness_decoder_refuses_forged_plans_without_opening_paths() {
        let valid = crate::harness_admission_for_host("check run missing.oox\nexpect-output \"ok\"\n").unwrap();
        assert!(decode_harness_admission(&valid, Path::new("absent")).is_ok());
        for (key, value) in [("kind", serde_json::json!("other")), ("formatVersion", serde_json::json!(2)),
            ("valid", serde_json::json!("true")), ("error", serde_json::json!("unexpected")),
            ("named", serde_json::json!(false)), ("settings", serde_json::json!({"private":2})),
            ("checks", serde_json::json!("{\"kind\":\"run\",\"paths\":[],\"output\":\"\"}")),
            ("checks", serde_json::json!("{\"kind\":\"parse\",\"paths\":[\"missing\"],\"output\":\"\",\"error\":\"PRIVATE_CANARY\"}")),
            ("checks", serde_json::json!("{\"kind\":\"unknown\",\"paths\":[\"missing\"],\"output\":\"\"}"))] {
            let mut forged = valid.clone(); forged[key] = value;
            if key == "named" { forged["name"] = serde_json::json!("unexpected"); }
            let error = decode_harness_admission(&forged, Path::new("absent")).unwrap_err();
            assert!(!error.message.contains("PRIVATE_CANARY"));
        }
    }

    #[test]
    fn contract_admission_requires_checks_but_does_not_execute_them() {
        let root = std::env::temp_dir().join(format!(
            "oox-contract-admission-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let path = root.join("contract.ooxh");
        for source in ["", "# comment\n", "name \"context\"\nset local \"value\"\n"] {
            fs::write(&path, source).unwrap();
            assert!(load_harness_context(&path).is_ok());
            assert_eq!(
                validate_contract_harness(&path).unwrap_err().message,
                "contract harness must declare at least one check"
            );
        }
        for source in [
            "check unknown missing.oox\n",
            "check parse missing.oox\nname \"first\"\nname \"second\"\n",
        ] {
            fs::write(&path, source).unwrap();
            assert!(validate_contract_harness(&path).is_err());
        }
        let valid = "name \"contract\"\ncheck parse must-not-be-opened.oox\n";
        fs::write(&path, valid).unwrap();
        assert!(validate_contract_harness(&path).is_ok());
        assert!(!root.join("must-not-be-opened.oox").exists());
        assert_eq!(fs::read_to_string(&path).unwrap(), valid);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn harness_context_refuses_duplicate_identity_and_settings_without_value_echo() {
        for (source, expected) in [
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
        ] {
            let error = parse_harness(source, Path::new(".")).unwrap_err();
            assert_eq!(error.message, format!("line 2: {expected}"));
            assert!(!error.message.contains("sentinel"));
            assert!(!error.message.contains("hidden.key"));
        }
    }

    #[test]
    fn harness_context_refuses_empty_keys_and_retains_unique_case_sensitive_values() {
        for source in ["set  \"sentinel\"", "set \t \"sentinel\""] {
            assert_eq!(
                parse_harness(source, Path::new(".")).unwrap_err().message,
                "line 1: empty harness setting key"
            );
        }
        let source = "name \"\"\nset alpha\t \"first\\nvalue\"\nset Alpha \"second\"\ncheck parse app.oox\ncheck parse app.oox\n";
        let definition = parse_harness(source, Path::new(".")).unwrap();
        assert_eq!(definition.context.name.as_deref(), Some(""));
        assert_eq!(definition.context.settings.len(), 2);
        assert_eq!(definition.context.settings["alpha"], "first\nvalue");
        assert_eq!(definition.context.settings["Alpha"], "second");
        assert_eq!(
            definition.checks.len(),
            2,
            "repeated checks remain supported"
        );
        let options = definition.context.into_runtime_options();
        assert_eq!(options.settings["alpha"], "first\nvalue");
    }

    #[test]
    fn harness_typecheck_path_count_is_checked_before_path_collection() {
        let exact = format!(
            "check typecheck {}",
            "empty.oox ".repeat(HARNESS_TYPECHECK_MAX_FILES)
        );
        let definition = parse_harness(&exact, Path::new("absent")).unwrap();
        let Check::Typecheck { paths } = &definition.checks[0] else {
            panic!("expected typecheck");
        };
        assert_eq!(paths.len(), HARNESS_TYPECHECK_MAX_FILES);
        let error = parse_harness(&format!("{exact}extra.oox"), Path::new("absent")).unwrap_err();
        assert!(error.message.contains("1024 source entry limit"));
    }

    #[test]
    fn harness_typecheck_collection_bounds_entries_utf8_bytes_and_duplicate_occurrences() {
        let root = std::env::temp_dir().join(format!(
            "oxide-harness-typecheck-{:032x}",
            rand::random::<u128>()
        ));
        fs::create_dir_all(&root).unwrap();
        let paths = [
            root.join("unicode.oox"),
            root.join("ascii.oox"),
            root.join("empty.oox"),
        ];
        fs::write(&paths[0], "\u{96ea}").unwrap();
        fs::write(&paths[1], "a").unwrap();
        fs::write(&paths[2], "").unwrap();
        let exact = collect_harness_typecheck_sources(&paths, 3, 4).unwrap();
        assert_eq!(exact.iter().map(|(_, text)| text.len()).sum::<usize>(), 4);
        assert_eq!(exact[0].0, paths[0].display().to_string());
        assert_eq!(exact[1].1, "a");
        fs::write(&paths[2], "x").unwrap();
        let error = collect_harness_typecheck_sources(&paths, 3, 4).unwrap_err();
        assert!(error.message.contains("4 aggregate bytes"));
        fs::write(&paths[2], "").unwrap();
        assert!(collect_harness_typecheck_sources(&paths, 3, 4).is_ok());
        let duplicate = [paths[0].clone(), paths[0].clone()];
        assert!(collect_harness_typecheck_sources(&duplicate, 2, 5).is_err());
        assert_eq!(
            collect_harness_typecheck_sources(&duplicate, 2, 6)
                .unwrap()
                .len(),
            2
        );
        let empty = [paths[2].clone(), paths[2].clone()];
        assert_eq!(
            collect_harness_typecheck_sources(&empty, 2, 0)
                .unwrap()
                .len(),
            2
        );
        let missing = [root.join("missing"), root.join("also-missing")];
        assert!(collect_harness_typecheck_sources(&missing, 1, 4)
            .unwrap_err()
            .message
            .contains("1 source entry limit"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn bounded_harness_reader_checks_actual_bytes_utf8_and_overflow_probe() {
        let mut bytes = io::Cursor::new(b"abcdextra".to_vec());
        assert!(read_harness_text_with_limit(&mut bytes, 4)
            .unwrap_err()
            .to_string()
            .contains("exceeds 4 byte limit"));
        assert_eq!(
            bytes.position(),
            5,
            "read at most the allowance plus one probe byte"
        );
        assert_eq!(
            read_harness_text_with_limit(io::Cursor::new("雪a"), 4).unwrap(),
            "雪a"
        );
        assert!(read_harness_text_with_limit(io::Cursor::new([0xff]), 1)
            .unwrap_err()
            .to_string()
            .contains("UTF-8"));
        assert_eq!(read_harness_text_with_limit(io::empty(), 0).unwrap(), "");
        assert!(read_harness_text_with_limit(io::repeat(b'x'), 0).is_err());
        assert_eq!(
            read_harness_text_with_limit(io::empty(), u64::MAX)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn harness_definition_and_context_share_exact_file_limit_and_recovery() {
        let root = std::env::temp_dir().join(format!(
            "oxide-harness-input-{:032x}",
            rand::random::<u128>()
        ));
        fs::create_dir_all(&root).unwrap();
        let path = root.join("profile.ooxh");
        let mut exact = "name \"bounded\"\n#".to_string();
        exact.push_str(&"x".repeat(HARNESS_INPUT_MAX_BYTES as usize - exact.len()));
        fs::write(&path, &exact).unwrap();
        assert_eq!(
            load_harness_context(&path).unwrap().name.as_deref(),
            Some("bounded")
        );
        assert_eq!(
            run_harness(&path).unwrap(),
            HarnessReport {
                passed: 0,
                failed: 0
            }
        );
        fs::write(&path, format!("{exact}x")).unwrap();
        assert!(load_harness_context(&path)
            .unwrap_err()
            .message
            .contains("exceeds 8388608 byte limit"));
        assert!(run_harness(&path)
            .unwrap_err()
            .message
            .contains("exceeds 8388608 byte limit"));
        fs::write(&path, [0xff]).unwrap();
        assert!(load_harness_context(&path)
            .unwrap_err()
            .message
            .contains("UTF-8"));
        assert!(run_harness(&path).unwrap_err().message.contains("UTF-8"));
        fs::write(&path, "name \"recovered\"\n").unwrap();
        assert_eq!(
            load_harness_context(&path).unwrap().name.as_deref(),
            Some("recovered")
        );
        assert_eq!(run_harness(&path).unwrap().failed, 0);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn quoted_expectations_decode_json_escapes_without_reinterpreting_backslashes() {
        assert_eq!(unquote(r#""\n""#), Some("\n".into()));
        assert_eq!(unquote(r#""\\n""#), Some("\\n".into()));
        assert_eq!(unquote(r#""\"\\u0000\"""#), Some("\"\\u0000\"".into()));
        assert_eq!(
            unquote(r#""\u0000\ud83d\ude00""#),
            Some("\0\u{1f600}".into())
        );
        assert!(unquote(r#""\q""#).is_none());
        assert!(unquote(r#""unterminated"#).is_none());
        assert!(unquote(r#""one" "two""#).is_none());
    }

    #[test]
    fn parses_harness_checks() {
        let source = r#"
            check parse ../examples/hello.oox
            check run ../examples/hello.oox
            expect-output "Hello from Objective Oxide"
        "#;

        let definition = parse_harness(source, Path::new("harnesses")).unwrap();
        assert_eq!(definition.checks.len(), 2);
    }

    #[test]
    fn parses_and_matches_prefix_output_expectations() {
        let source = r#"
            check run ../examples/hello.oox
            expect-output-prefix "symbols count="
        "#;
        let definition = parse_harness(source, Path::new("harnesses")).unwrap();
        let Check::Run { expect_output, .. } = &definition.checks[0] else {
            panic!("expected run check");
        };
        assert!(output_matches(
            expect_output,
            &["symbols count=132".to_string()]
        ));
        assert!(!output_matches(
            expect_output,
            &["different output".to_string()]
        ));
        assert!(!output_matches(
            expect_output,
            &["symbols count=132".to_string(), "extra".to_string()]
        ));
    }

    #[test]
    fn parses_harness_context() {
        let source = r#"
            name "local-vision"
            set vision_model "ollama://llava:13b"
            check parse ../examples/local-llm.oox
        "#;

        let definition = parse_harness(source, Path::new("harnesses")).unwrap();
        assert_eq!(definition.context.name, Some("local-vision".to_string()));
        assert_eq!(
            definition.context.settings.get("vision_model"),
            Some(&"ollama://llava:13b".to_string())
        );
    }

    #[test]
    fn parses_conformance_checks() {
        let definition = parse_harness(
            "check conformance ../fixtures/runtime-conformance-core.oox",
            Path::new("harnesses"),
        )
        .unwrap();
        assert!(matches!(definition.checks[0], Check::Conformance { .. }));
    }

    #[test]
    fn parses_conformance_error_checks() {
        let definition = parse_harness(
            "check conformance-error ../fixtures/runtime-conformance-missing-tool.oox\nexpect-error \"unknown tool `missing`\"",
            Path::new("harnesses"),
        )
        .unwrap();
        assert!(matches!(
            definition.checks[0],
            Check::ConformanceError {
                expect_error: Some(_),
                ..
            }
        ));
    }

    #[test]
    fn parses_conformance_limit_checks() {
        let definition = parse_harness(
            "check conformance-limit ../fixtures/runtime-bytecode-call-depth.oox\nexpect-source-error-prefix \"runtime call depth exceeded\"\nexpect-bytecode-error-prefix \"bytecode call depth exceeded\"",
            Path::new("harnesses"),
        )
        .unwrap();
        assert!(matches!(
            definition.checks[0],
            Check::ConformanceLimit {
                source_error_prefix: Some(_),
                bytecode_error_prefix: Some(_),
                ..
            }
        ));
    }

    #[test]
    fn parses_bootstrap_vm_error_checks() {
        let definition = parse_harness(
            "check bootstrap-vm-error ../fixtures/runtime-bytecode-instruction-budget.oox\nexpect-error-prefix \"bytecode instruction budget exceeded (max 3)\"",
            Path::new("harnesses"),
        )
        .unwrap();
        assert!(matches!(
            definition.checks[0],
            Check::BootstrapVmError {
                expect_error_prefix: Some(_),
                ..
            }
        ));
    }
}
