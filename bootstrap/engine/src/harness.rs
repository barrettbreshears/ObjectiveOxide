use std::fs;
use std::path::{Path, PathBuf};

use crate::{
    Parser, Runtime, RuntimeOptions, Value, compiler_bytecode_for_host,
    compiler_typecheck_sources_for_host, execute_bytecode_for_host_with_settings,
};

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
    let path = path.as_ref();
    let source = fs::read_to_string(path)
        .map_err(|error| HarnessError::new(format!("{}: {error}", path.display())))?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let definition = parse_harness(&source, base_dir)?;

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
    let source = fs::read_to_string(path)
        .map_err(|error| HarnessError::new(format!("{}: {error}", path.display())))?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    Ok(parse_harness(&source, base_dir)?.context)
}

fn parse_harness(source: &str, base_dir: &Path) -> Result<HarnessDefinition, HarnessError> {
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
                context.settings.insert(
                    key.trim().to_string(),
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

fn parse_check(rest: &str, base_dir: &Path, line_number: usize) -> Result<Check, HarnessError> {
    let Some((kind, path_text)) = rest.split_once(' ') else {
        return Err(HarnessError::new(format!(
            "line {line_number}: expected `check <kind> <path>`"
        )));
    };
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

fn run_check(check: &Check, context: &HarnessContext) -> Result<(), HarnessError> {
    match check {
        Check::Parse { path } => {
            parse_program(path)?;
            Ok(())
        }
        Check::Run {
            path,
            expect_output,
        } => {
            let program = crate::imports::load_import_program(path).map_err(HarnessError::new)?;
            let mut runtime =
                Runtime::with_options(&program, context.clone().into_runtime_options());
            runtime
                .run_main()
                .map_err(|error| HarnessError::new(format!("runtime error: {error}")))?;
            let output = flatten_output(runtime.take_output());
            if !output_matches(expect_output, &output) {
                return Err(HarnessError::new(format!(
                    "expected output {}, got {:?}",
                    render_expectations(expect_output),
                    output
                )));
            }
            Ok(())
        }
        Check::Vm {
            path,
            expect_output,
        } => {
            let source = fs::read_to_string(path)
                .map_err(|error| HarnessError::new(format!("{}: {error}", path.display())))?;
            let bytecode = compiler_bytecode_for_host(&source)
                .map_err(|error| HarnessError::new(format!("bytecode error: {error}")))?;
            if !bytecode.lines().any(|line| line == "entry main") {
                return Err(HarnessError::new("bytecode has no main entry"));
            }
            let program = crate::imports::load_import_program(path).map_err(HarnessError::new)?;
            let mut runtime =
                Runtime::with_options(&program, context.clone().into_runtime_options());
            runtime
                .run_main()
                .map_err(|error| HarnessError::new(format!("vm error: {error}")))?;
            let output = flatten_output(runtime.take_output());
            if !output_matches(expect_output, &output) {
                return Err(HarnessError::new(format!(
                    "expected output {}, got {:?}",
                    render_expectations(expect_output),
                    output
                )));
            }
            Ok(())
        }
        Check::BootstrapVm {
            path,
            expect_output,
        } => {
            let program = parse_program(Path::new("compiler/ooxc.oox"))?;
            let mut options = context
                .clone()
                .into_runtime_options()
                .for_compiler_invocation();
            options.settings.insert(
                "compiler.input".to_string(),
                path.to_string_lossy().to_string(),
            );
            options
                .settings
                .insert("compiler.mode".to_string(), "bytecode-value".to_string());
            let mut compiler = Runtime::with_options(&program, options);
            let bytecode = match compiler
                .run_main()
                .map_err(|error| HarnessError::new(format!("bootstrap compiler error: {error}")))?
            {
                Value::String(bytecode) => bytecode,
                _ => {
                    return Err(HarnessError::new(
                        "bootstrap compiler returned a non-string result",
                    ));
                }
            };
            if bytecode.starts_with("compiler-error\n") {
                return Err(HarnessError::new(bytecode));
            }
            let output =
                execute_bytecode_for_host_with_settings(&bytecode, context.settings.clone())
                    .map_err(|error| HarnessError::new(format!("bootstrap vm error: {error}")))?;
            if !output_matches(expect_output, &output) {
                return Err(HarnessError::new(format!(
                    "expected output {}, got {:?}",
                    render_expectations(expect_output),
                    output
                )));
            }
            Ok(())
        }
        Check::BootstrapVmError {
            path,
            expect_error_prefix,
        } => {
            let compiler_program = parse_program(Path::new("compiler/ooxc.oox"))?;
            let mut options = context
                .clone()
                .into_runtime_options()
                .for_compiler_invocation();
            options.settings.insert(
                "compiler.input".to_string(),
                path.to_string_lossy().to_string(),
            );
            options
                .settings
                .insert("compiler.mode".to_string(), "bytecode-value".to_string());
            let mut compiler = Runtime::with_options(&compiler_program, options);
            let bytecode = match compiler
                .run_main()
                .map_err(|error| HarnessError::new(format!("bootstrap compiler error: {error}")))?
            {
                Value::String(bytecode) => bytecode,
                _ => {
                    return Err(HarnessError::new(
                        "bootstrap compiler returned a non-string result",
                    ));
                }
            };
            if bytecode.starts_with("compiler-error\n") {
                return Err(HarnessError::new(bytecode));
            }
            let error =
                execute_bytecode_for_host_with_settings(&bytecode, context.settings.clone())
                    .err()
                    .ok_or_else(|| HarnessError::new("bootstrap vm unexpectedly succeeded"))?;
            let prefix = expect_error_prefix.as_ref().ok_or_else(|| {
                HarnessError::new("bootstrap-vm-error requires an `expect-error-prefix` directive")
            })?;
            if !error.starts_with(prefix) {
                return Err(HarnessError::new(format!(
                    "expected error prefix {prefix:?}, got {error:?}"
                )));
            }
            Ok(())
        }
        Check::Conformance { path } => {
            let program = crate::imports::load_import_program(path).map_err(HarnessError::new)?;
            let mut runtime =
                Runtime::with_options(&program, context.clone().into_runtime_options());
            runtime
                .run_main()
                .map_err(|error| HarnessError::new(format!("source runtime error: {error}")))?;
            let source_output = runtime.take_output();

            let compiler_program = parse_program(Path::new("compiler/ooxc.oox"))?;
            let mut options = context
                .clone()
                .into_runtime_options()
                .for_compiler_invocation();
            options.settings.insert(
                "compiler.input".to_string(),
                path.to_string_lossy().to_string(),
            );
            options
                .settings
                .insert("compiler.mode".to_string(), "bytecode-value".to_string());
            let mut compiler = Runtime::with_options(&compiler_program, options);
            let bytecode = match compiler
                .run_main()
                .map_err(|error| HarnessError::new(format!("bootstrap compiler error: {error}")))?
            {
                Value::String(bytecode) => bytecode,
                _ => {
                    return Err(HarnessError::new(
                        "bootstrap compiler returned a non-string result",
                    ));
                }
            };
            if bytecode.starts_with("compiler-error\n") {
                return Err(HarnessError::new(bytecode));
            }
            let bytecode_output =
                execute_bytecode_for_host_with_settings(&bytecode, context.settings.clone())
                    .map_err(|error| HarnessError::new(format!("bootstrap vm error: {error}")))?;
            if source_output != bytecode_output {
                return Err(HarnessError::new(format!(
                    "source output {:?} differs from bytecode output {:?}",
                    source_output, bytecode_output
                )));
            }
            Ok(())
        }
        Check::ConformanceError { path, expect_error } => {
            let program = crate::imports::load_import_program(path).map_err(HarnessError::new)?;
            let mut runtime =
                Runtime::with_options(&program, context.clone().into_runtime_options());
            let source_error = runtime
                .run_main()
                .err()
                .ok_or_else(|| HarnessError::new("source runtime unexpectedly succeeded"))?
                .message;

            let compiler_program = parse_program(Path::new("compiler/ooxc.oox"))?;
            let mut options = context
                .clone()
                .into_runtime_options()
                .for_compiler_invocation();
            options.settings.insert(
                "compiler.input".to_string(),
                path.to_string_lossy().to_string(),
            );
            options
                .settings
                .insert("compiler.mode".to_string(), "bytecode-value".to_string());
            let mut compiler = Runtime::with_options(&compiler_program, options);
            let bytecode = match compiler
                .run_main()
                .map_err(|error| HarnessError::new(format!("bootstrap compiler error: {error}")))?
            {
                Value::String(bytecode) => bytecode,
                _ => {
                    return Err(HarnessError::new(
                        "bootstrap compiler returned a non-string result",
                    ));
                }
            };
            if bytecode.starts_with("compiler-error\n") {
                return Err(HarnessError::new(bytecode));
            }
            let bytecode_error =
                execute_bytecode_for_host_with_settings(&bytecode, context.settings.clone())
                    .err()
                    .ok_or_else(|| HarnessError::new("bootstrap vm unexpectedly succeeded"))?;
            if source_error != bytecode_error {
                return Err(HarnessError::new(format!(
                    "source error {source_error:?} differs from bytecode error {bytecode_error:?}"
                )));
            }
            let expected = expect_error.as_ref().ok_or_else(|| {
                HarnessError::new("conformance-error requires an `expect-error` directive")
            })?;
            if &source_error != expected {
                return Err(HarnessError::new(format!(
                    "expected error {expected:?}, got {source_error:?}"
                )));
            }
            Ok(())
        }
        Check::ConformanceLimit {
            path,
            source_error_prefix,
            bytecode_error_prefix,
        } => {
            let program = crate::imports::load_import_program(path).map_err(HarnessError::new)?;
            let mut runtime =
                Runtime::with_options(&program, context.clone().into_runtime_options());
            let source_error = runtime
                .run_main()
                .err()
                .ok_or_else(|| HarnessError::new("source runtime unexpectedly succeeded"))?
                .message;

            let compiler_program = parse_program(Path::new("compiler/ooxc.oox"))?;
            let mut options = context
                .clone()
                .into_runtime_options()
                .for_compiler_invocation();
            options.settings.insert(
                "compiler.input".to_string(),
                path.to_string_lossy().to_string(),
            );
            options
                .settings
                .insert("compiler.mode".to_string(), "bytecode-value".to_string());
            let mut compiler = Runtime::with_options(&compiler_program, options);
            let bytecode = match compiler
                .run_main()
                .map_err(|error| HarnessError::new(format!("bootstrap compiler error: {error}")))?
            {
                Value::String(bytecode) => bytecode,
                _ => {
                    return Err(HarnessError::new(
                        "bootstrap compiler returned a non-string result",
                    ));
                }
            };
            if bytecode.starts_with("compiler-error\n") {
                return Err(HarnessError::new(bytecode));
            }
            let bytecode_error =
                execute_bytecode_for_host_with_settings(&bytecode, context.settings.clone())
                    .err()
                    .ok_or_else(|| HarnessError::new("bootstrap vm unexpectedly succeeded"))?;
            let source_prefix = source_error_prefix.as_ref().ok_or_else(|| {
                HarnessError::new("conformance-limit requires `expect-source-error-prefix`")
            })?;
            let bytecode_prefix = bytecode_error_prefix.as_ref().ok_or_else(|| {
                HarnessError::new("conformance-limit requires `expect-bytecode-error-prefix`")
            })?;
            if !source_error.starts_with(source_prefix) {
                return Err(HarnessError::new(format!(
                    "expected source error prefix {source_prefix:?}, got {source_error:?}"
                )));
            }
            if !bytecode_error.starts_with(bytecode_prefix) {
                return Err(HarnessError::new(format!(
                    "expected bytecode error prefix {bytecode_prefix:?}, got {bytecode_error:?}"
                )));
            }
            Ok(())
        }
        Check::Typecheck { paths } => {
            let mut owned_sources = Vec::new();
            for path in paths {
                let source = fs::read_to_string(path)
                    .map_err(|error| HarnessError::new(format!("{}: {error}", path.display())))?;
                owned_sources.push((path.display().to_string(), source));
            }
            let borrowed_sources = owned_sources
                .iter()
                .map(|(path, source)| (path.as_str(), source.as_str()))
                .collect::<Vec<_>>();
            compiler_typecheck_sources_for_host(&borrowed_sources)
                .map_err(|error| HarnessError::new(format!("typecheck error: {error}")))?;
            Ok(())
        }
    }
}

fn flatten_output(output: Vec<String>) -> Vec<String> {
    output
        .into_iter()
        .flat_map(|line| {
            line.lines()
                .map(str::to_string)
                .collect::<Vec<_>>()
                .into_iter()
        })
        .collect()
}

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

fn render_expectations(expectations: &[OutputExpectation]) -> String {
    format!("{expectations:?}")
}

fn parse_program(path: &Path) -> Result<crate::ast::Program, HarnessError> {
    let source = fs::read_to_string(path)
        .map_err(|error| HarnessError::new(format!("{}: {error}", path.display())))?;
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

fn unquote(value: &str) -> Option<String> {
    serde_json::from_str(value.trim()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_expectations_decode_json_escapes_without_reinterpreting_backslashes() {
        assert_eq!(unquote(r#""\n""#), Some("\n".into()));
        assert_eq!(unquote(r#""\\n""#), Some("\\n".into()));
        assert_eq!(unquote(r#""\"\\u0000\"""#), Some("\"\\u0000\"".into()));
        assert_eq!(unquote(r#""\u0000\ud83d\ude00""#), Some("\0\u{1f600}".into()));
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
