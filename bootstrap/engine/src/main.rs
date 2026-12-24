use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{self, Command};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use objective_oxide::ast::*;
use objective_oxide::harness::run_harness_with_setup;
use objective_oxide::lexer::{TokenKind, lex};
use objective_oxide::{
    Parser, Runtime, RuntimeOptions, Value,
    execute_bytecode_for_host_with_options, execute_bytecode_for_host_with_options_and_call_depth,
    execute_bytecode_for_host_with_settings_and_call_depth,
    execute_bytecode_main_string_for_host_with_settings_and_call_depth, load_harness_context,
    validate_bytecode_structure_for_host,
};
use sha2::{Digest, Sha256};

use objective_oxide::http_deadline;

mod report_output;
mod lsp_stdio;
mod lsp_request;
#[cfg(test)]
mod lsp_source_tests;

const COMMAND_VERSION: &str = env!("CARGO_PKG_VERSION");
const RUNTIME_BOUNDARY_VERSION: &str = "1";
const HOST_ABI_MANIFEST_VERSION: &str = "1";
const HOST_ABI_MANIFEST_RELATIVE_PATH: &str = "runtime/host-abi-v1.manifest";
const COMPILER_SOURCE: &str = "compiler/ooxc.oox";
const COMPILER_ARTIFACT_MAX_CALL_DEPTH: usize = 8192;
const COMPILER_ARTIFACT_STACK_BYTES: usize = 64 * 1024 * 1024;
const COMPILER_ARTIFACT_MAX_BYTES: u64 = 8 * 1024 * 1024;
const PACKAGE_BYTECODE_MAX_BYTES: u64 = 8 * 1024 * 1024;
const RELEASE_CSV_REPORT_MAX_BYTES: u64 = 8 * 1024 * 1024;
const STAGING_EVIDENCE_MAX_BYTES: u64 = 1024 * 1024;
const RELEASE_RECORD_MAX_BYTES: u64 = 1024 * 1024;
const RELEASE_EDITOR_METADATA_MAX_BYTES: u64 = 8 * 1024 * 1024;
const HOST_ABI_MAX_BYTES: u64 = 1024 * 1024;
const PACKAGE_MANIFEST_MAX_BYTES: u64 = 1024 * 1024;
const HOST_ANALYSIS_SOURCE_MAX_BYTES: u64 = 8 * 1024 * 1024;
const HOST_IMPORT_MAX_DEPTH: usize = 128;
const HOST_ANALYSIS_MAX_FILES: usize = 1024;
const HOST_ANALYSIS_MAX_SOURCE_BYTES: u64 = 32 * 1024 * 1024;
const PACKAGE_SYMBOL_MAX_COUNT: usize = 4096;
const FORMAT_SOURCE_MAX_BYTES: u64 = 8 * 1024 * 1024;
const LOAD_MAX_PATHS: usize = 128;
const LOAD_MAX_PATH_BYTES: usize = 4096;
const LOAD_MAX_TOTAL_REQUESTS: usize = 10_000;
const LOAD_REPORT_FIXED_BYTES: usize = 512;
const LOAD_REPORT_ROW_OVERHEAD_BYTES: usize = 128;
const LOAD_DEFAULT_TIMEOUT_MS: u64 = 60_000;
const LOAD_MAX_TIMEOUT_MS: u64 = 300_000;
const LOAD_MAX_RESPONSE_BYTES: u64 = 8 * 1024 * 1024;
const LOAD_REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let Some(command) = args.first() else {
        print_usage();
        process::exit(2);
    };

    if command == "harness" {
        if args.len() < 2 {
            print_usage();
            process::exit(2);
        }

        run_harnesses_or_exit(&args[1..], HarnessSuite::Standalone);
        return;
    }

    if command == "host-abi" {
        if args.len() != 1 {
            eprintln!("host-abi: does not accept arguments");
            process::exit(2);
        }
        print_host_abi_or_exit();
        return;
    }

    if command == "new" {
        let Some(path) = args.get(1) else {
            print_usage();
            process::exit(2);
        };
        if args.len() != 2 {
            print_usage();
            process::exit(2);
        }
        new_project(path);
        return;
    }

    if command == "build" {
        let package = load_package_or_exit();
        build_package(&package);
        return;
    }

    if command == "symbols" {
        let package = load_package_or_exit();
        let symbol_summary = write_symbol_index(&package);
        println!("{symbol_summary}");
        println!("symbols ready: {}", symbol_index_path(&package).display());
        return;
    }

    if command == "source-digest" {
        let package = load_package_or_exit();
        println!(
            "{}",
            package_source_digest(&package).unwrap_or_else(|message| {
                eprintln!("{message}");
                process::exit(1);
            })
        );
        return;
    }

    if command == "test" {
        let package = load_package_or_exit();
        write_symbol_index(&package);
        run_harnesses_or_exit(&package.harnesses, HarnessSuite::PackageTest);
        return;
    }

    if command == "typecheck" {
        let package = load_package_or_exit();
        typecheck_package(&package);
        return;
    }

    if command == "typecheck-set" {
        if args.len() < 2 {
            print_usage();
            process::exit(2);
        }
        typecheck_source_set(&args[1..]);
        return;
    }

    if command == "doctor" {
        let package = load_package_or_exit();
        doctor_package(&package);
        return;
    }

    if command == "docs" {
        let package = load_package_or_exit();
        generate_docs_index(&package);
        return;
    }

    if command == "lsp-info" {
        let package = load_package_or_exit();
        write_lsp_info(&package);
        return;
    }

    if command == "lsp" {
        if args.len() != 2 || args.get(1).map(String::as_str) != Some("--stdio") {
            print_usage();
            process::exit(2);
        }
        run_lsp_stdio();
        return;
    }

    if command == "fmt" {
        let package = load_package_or_exit();
        let check = args.get(1).is_some_and(|arg| arg == "--check");
        if args.len() > 2 || args.get(1).is_some_and(|arg| arg != "--check") {
            print_usage();
            process::exit(2);
        }
        fmt_package(&package, check);
        return;
    }

    if command == "release" {
        let package = load_package_or_exit();
        fmt_package(&package, true);
        doctor_package(&package);
        security_audit_package(&package);
        build_package(&package);
        run_harnesses_or_exit(&package.harnesses, HarnessSuite::Release);
        run_built_compiler_bytecode_source("examples/hello.oox", RuntimeOptions::default());
        run_built_compiler_bytecode_source(
            "fixtures/compiler-bootstrap-clock-id.oox",
            RuntimeOptions::default(),
        );
        verify_compiler_artifact_or_exit();
        bench_package(&package);
        write_lsp_info(&package);
        write_runtime_boundary(&package);
        install_package(&package);
        verify_install_or_exit(&package);
        write_release_manifest(&package);
        return;
    }

    if command == "install" {
        let package = load_package_or_exit();
        install_package(&package);
        return;
    }

    if command == "verify-install" {
        let package = load_package_or_exit();
        verify_install_or_exit(&package);
        return;
    }

    if command == "security-audit" {
        let package = load_package_or_exit();
        security_audit_package(&package);
        return;
    }

    if command == "release-refresh" {
        if args.len() != 1 { print_usage(); process::exit(2); }
        let package = load_package_or_exit();
        refresh_release_evidence(&package);
        return;
    }

    if command == "release-audit" {
        let json = args.get(1).is_some_and(|arg| arg == "--json");
        if args.len() > 2 || (args.len() == 2 && !json) {
            print_usage();
            process::exit(2);
        }
        let package = load_package_or_exit();
        release_audit_package(&package, json);
        return;
    }

    if command == "bench" {
        let package = load_package_or_exit();
        bench_package(&package);
        return;
    }

    if command == "load-test" {
        let package = load_package_or_exit();
        load_test_package(&package);
        return;
    }

    if command == "staging-audit" {
        if args.len() != 2 {
            print_usage();
            process::exit(2);
        }
        let package = load_package_or_exit();
        staging_audit_package(&package, Path::new(&args[1]));
        return;
    }

    if command == "serve" {
        let serve_args = parse_serve_args(&args[1..]).unwrap_or_else(|message| {
            eprintln!("{message}");
            print_usage();
            process::exit(2);
        });
        let package = load_package("oox.pkg");
        if serve_args.script.is_none() && package.is_err() {
            eprintln!("oox.pkg: package serving requires a manifest");
            process::exit(1);
        }
        let package = package.ok();
        let mut options = package
            .as_ref()
            .map(package_serving_runtime_options)
            .transpose()
            .unwrap_or_else(|message| {
                eprintln!("{message}");
                process::exit(1);
            })
            .unwrap_or_default();
        if let Some(name) = &options.harness_name {
            eprintln!("active harness: {name}");
        }
        if serve_args.skip_model_hydration {
            options.settings.remove("model.fetch_on_startup");
            eprintln!("startup model hydration: skipped");
        }
        if let Some(script) = serve_args.script.as_deref() {
            eprintln!("script server entry: {script}");
            if serve_args.compiled {
                serve_compiled_source(script, options);
            } else {
                run_source(script, "serve", options);
            }
        } else {
            let package = package.as_ref().unwrap();
            let Some(package_main) = package.main.as_deref() else {
                eprintln!("oox.pkg: missing main");
                process::exit(1);
            };
            if serve_args.compiled {
                serve_compiled_source(package_main, options);
            } else {
                run_package_source(package_main, "serve", options, &package.sources);
            }
        }
        return;
    }

    if command == "compile" {
        if args.len() != 2 {
            print_usage();
            process::exit(2);
        }

        let mut settings = HashMap::new();
        settings.insert("compiler.input".to_string(), args[1].clone());
        settings.insert("compiler.mode".to_string(), "compile".to_string());
        if let Ok(package) = load_package("oox.pkg") {
            write_symbol_index(&package);
            settings.insert(
                "compiler.symbols".to_string(),
                symbol_index_path(&package).to_string_lossy().to_string(),
            );
        }
        let output =
            run_compiler_artifact_with_settings(&args[1], settings).unwrap_or_else(|error| {
                eprintln!("{}: compiler artifact error: {error}", args[1]);
                process::exit(1);
            });
        for line in output {
            println!("{line}");
        }
        return;
    }

    if command == "bytecode" {
        if args.len() != 2 {
            print_usage();
            process::exit(2);
        }
        let bytecode = compile_with_verified_compiler_artifact(&args[1]).unwrap_or_else(|error| {
            eprintln!("{}: compiler artifact error: {error}", args[1]);
            process::exit(1);
        });
        if bytecode.starts_with("compiler-error\n") {
            eprintln!("{}: {bytecode}", args[1]);
            process::exit(1);
        }
        print!("{bytecode}");
        return;
    }

    if command == "vm" {
        if args.len() != 2 {
            print_usage();
            process::exit(2);
        }
        run_bytecode_source(&args[1], RuntimeOptions::default());
        return;
    }

    if command == "vm-bootstrap" {
        let (path, options) = parse_run_args(&args[1..]).unwrap_or_else(|message| {
            eprintln!("{message}");
            print_usage();
            process::exit(2);
        });
        run_bootstrap_bytecode_source(path, options);
        return;
    }

    if command == "vm-artifact" {
        let (path, options) = parse_run_args(&args[1..]).unwrap_or_else(|message| {
            eprintln!("{message}");
            print_usage();
            process::exit(2);
        });
        run_built_compiler_bytecode_source(path, options);
        return;
    }

    if command == "verify-compiler-artifact" {
        if args.len() != 1 {
            print_usage();
            process::exit(2);
        }
        verify_compiler_artifact_or_exit();
        return;
    }

    let (path, options) = match command.as_str() {
        "parse" => {
            if args.len() != 2 {
                print_usage();
                process::exit(2);
            }
            (args[1].as_str(), RuntimeOptions::default())
        }
        "run" => match parse_run_args(&args[1..]) {
            Ok(parsed) => parsed,
            Err(message) => {
                eprintln!("{message}");
                print_usage();
                process::exit(2);
            }
        },
        _ => {
            print_usage();
            process::exit(2);
        }
    };

    if let Some(name) = &options.harness_name {
        eprintln!("active harness: {name}");
    }

    run_source(path, command.as_str(), options);
}

fn run_source(path: &str, command: &str, options: RuntimeOptions) {
    run_source_in_boundary(path, command, options, None);
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ServeArgs {
    script: Option<String>,
    skip_model_hydration: bool,
    compiled: bool,
}

fn parse_serve_args(args: &[String]) -> Result<ServeArgs, String> {
    let mut parsed = ServeArgs::default();
    for arg in args {
        if arg == "--skip-model-hydration" {
            if parsed.skip_model_hydration {
                return Err("serve: duplicate --skip-model-hydration".to_string());
            }
            parsed.skip_model_hydration = true;
        } else if arg == "--compiled" {
            if parsed.compiled {
                return Err("serve: duplicate --compiled".to_string());
            }
            parsed.compiled = true;
        } else if arg.starts_with('-') {
            return Err(format!("serve: unknown option `{arg}`"));
        } else if parsed.script.replace(arg.clone()).is_some() {
            return Err("serve: expected at most one .oox script path".to_string());
        }
    }
    if let Some(script) = &parsed.script {
        if Path::new(script)
            .extension()
            .and_then(|value| value.to_str())
            != Some("oox")
        {
            return Err(format!(
                "serve: script `{script}` must use the .oox extension"
            ));
        }
    }
    Ok(parsed)
}

fn serve_compiled_source(path: &str, options: RuntimeOptions) {
    let program_bytecode = compile_with_verified_compiler_artifact(path).unwrap_or_else(|error| {
        eprintln!("{path}: compiler artifact error: {error}");
        process::exit(1);
    });
    if program_bytecode.starts_with("compiler-error\n") {
        eprintln!("{path}: {program_bytecode}");
        process::exit(1);
    }
    objective_oxide::serve_bytecode_for_host_with_options(&program_bytecode, options).unwrap_or_else(
        |error| {
            eprintln!("{path}: compiled server error: {error}");
            process::exit(1);
        },
    );
}

fn run_package_source(
    path: &str,
    command: &str,
    options: RuntimeOptions,
    allowed_paths: &[String],
) {
    run_source_in_boundary(path, command, options, Some(allowed_paths));
}

fn run_source_in_boundary(
    path: &str,
    command: &str,
    options: RuntimeOptions,
    allowed_paths: Option<&[String]>,
) {
    let program = import_graph_program_in_boundary(path, allowed_paths).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });

    match command {
        "parse" => println!("{program:#?}"),
        "run" | "serve" => {
            let mut runtime = Runtime::with_options(&program, options);
            // Job maintenance belongs to service startup, not ad hoc source execution.
            if command == "serve" {
                if runtime
                    .options()
                    .settings
                    .get("jobs.recover_on_startup")
                    .is_some_and(|value| value == "true")
                {
                    match runtime.recover_interrupted_jobs() {
                        Ok(count) if count > 0 => eprintln!("recovered interrupted jobs: {count}"),
                        Ok(_) => {}
                        Err(error) => {
                            eprintln!("{path}: job recovery error: {error}");
                            process::exit(1);
                        }
                    }
                }
                match runtime.cleanup_job_registry() {
                    Ok(count) if count > 0 => eprintln!("cleaned job registry entries: {count}"),
                    Ok(_) => {}
                    Err(error) => {
                        eprintln!("{path}: job cleanup error: {error}");
                        process::exit(1);
                    }
                }
            }
            match runtime.hydrate_startup_models() {
                Ok(names) => {
                    for name in names {
                        eprintln!("startup model ready: {name}");
                    }
                }
                Err(error) => {
                    eprintln!("{path}: startup model error: {error}");
                    process::exit(1);
                }
            }
            if let Err(error) = runtime.run_main() {
                eprintln!("{path}: runtime error: {error}");
                process::exit(1);
            }
        }
        _ => {
            print_usage();
            process::exit(2);
        }
    }
}

fn run_bytecode_source(path: &str, options: RuntimeOptions) {
    let sources = collect_runtime_import_graph(path).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    let entry = fs::canonicalize(path)
        .unwrap_or_else(|error| {
            eprintln!("{path}: {error}");
            process::exit(1);
        })
        .to_string_lossy()
        .to_string();
    let borrowed_sources = sources
        .iter()
        .map(|(source_path, source)| (source_path.as_str(), source.as_str()))
        .collect::<Vec<_>>();
    let bytecode =
        objective_oxide::compiler_bytecode_import_graph_for_host(&borrowed_sources, &entry)
            .unwrap_or_else(|message| {
                eprintln!("{path}: {message}");
                process::exit(1);
            });
    if !bytecode.lines().any(|line| line == "entry main") {
        eprintln!("{path}: bytecode has no main entry");
        process::exit(1);
    }

    match execute_bytecode_for_host_with_options(&bytecode, options) {
        Ok(output) => {
            for line in output {
                println!("{line}");
            }
        }
        Err(error) => {
            eprintln!("{path}: vm error: {error}");
            process::exit(1);
        }
    }
}

fn run_bootstrap_bytecode_source(path: &str, options: RuntimeOptions) {
    let bytecode = bootstrap_bytecode_or_exit(path);
    run_bootstrap_bytecode(path, &bytecode, options);
}

fn run_bootstrap_bytecode(path: &str, bytecode: &str, mut options: RuntimeOptions) {
    options
        .settings
        .insert("compiler.input".to_string(), path.to_string());
    options
        .settings
        .insert("compiler.mode".to_string(), "bytecode-value".to_string());
    match execute_bytecode_for_host_with_options_and_call_depth(bytecode, options, 256) {
        Ok(output) => {
            for line in output {
                println!("{line}");
            }
        }
        Err(error) => {
            eprintln!("{path}: bootstrap vm error: {error}");
            process::exit(1);
        }
    }
}

fn run_built_compiler_bytecode_source(path: &str, mut options: RuntimeOptions) {
    options
        .settings
        .insert("compiler.input".to_string(), path.to_string());
    options
        .settings
        .insert("compiler.mode".to_string(), "bytecode-value".to_string());
    let program_bytecode = compile_with_built_compiler_artifact(path).unwrap_or_else(|error| {
        eprintln!("{path}: compiler artifact error: {error}");
        process::exit(1);
    });
    if program_bytecode.starts_with("compiler-error\n") {
        eprintln!("{path}: {program_bytecode}");
        process::exit(1);
    }
    if !program_bytecode.lines().any(|line| line == "entry main") {
        eprintln!("{path}: compiler artifact bytecode has no main entry");
        process::exit(1);
    }
    match execute_bytecode_for_host_with_options_and_call_depth(
        &program_bytecode,
        options,
        256,
    ) {
        Ok(output) => {
            for line in output {
                println!("{line}");
            }
        }
        Err(error) => {
            eprintln!("{path}: artifact vm error: {error}");
            process::exit(1);
        }
    }
}

fn read_built_compiler_artifact() -> Result<String, String> {
    let artifact = compiler_bytecode_artifact_path();
    read_bounded_evidence_file(&artifact, COMPILER_ARTIFACT_MAX_BYTES).map_err(|error| {
        format!(
            "{}: missing built compiler artifact or invalid artifact input; run `objective-oxide build` first ({error})",
            artifact.display()
        )
    })
}

fn compile_with_built_compiler_artifact(path: &str) -> Result<String, String> {
    let compiler_bytecode = read_built_compiler_artifact()?;
    compile_with_compiler_snapshot(path, compiler_bytecode)
}

fn compile_with_compiler_snapshot(path: &str, compiler_bytecode: String) -> Result<String, String> {
    let mut settings = HashMap::new();
    settings.insert("compiler.input".to_string(), path.to_string());
    settings.insert("compiler.mode".to_string(), "bytecode-value".to_string());
    let worker = std::thread::Builder::new()
        .name("objective-oxide-artifact-compiler".to_string())
        .stack_size(COMPILER_ARTIFACT_STACK_BYTES)
        .spawn(move || {
            execute_bytecode_main_string_for_host_with_settings_and_call_depth(
                &compiler_bytecode,
                settings,
                COMPILER_ARTIFACT_MAX_CALL_DEPTH,
            )
        })
        .map_err(|error| format!("failed to start compiler artifact worker: {error}"))?;
    worker
        .join()
        .map_err(|_| "compiler artifact worker panicked".to_string())?
}

fn verified_compiler_snapshot() -> Result<String, String> {
    let persisted = read_built_compiler_artifact()?;
    let rebuilt = compile_with_compiler_snapshot("compiler/ooxc.oox", persisted.clone())?;
    compiler_self_artifact_matches(&persisted, &rebuilt)?;
    Ok(persisted)
}

fn compile_with_verified_compiler_artifact(path: &str) -> Result<String, String> {
    let snapshot = verified_compiler_snapshot().map_err(|error| format!("compiler artifact preflight failed: {error}"))?;
    compile_with_compiler_snapshot(path, snapshot)
}

fn compiler_self_artifact_matches(persisted: &str, rebuilt: &str) -> Result<(), String> {
    if rebuilt.starts_with("compiler-error\n") {
        return Err(rebuilt.into());
    }
    if !rebuilt.lines().any(|line| line == "entry main") {
        return Err("rebuilt bytecode has no main entry".into());
    }
    if rebuilt != persisted {
        return Err("built compiler artifact does not reproduce itself from current source".into());
    }
    Ok(())
}

fn run_compiler_artifact_with_settings(
    path: &str,
    mut settings: HashMap<String, String>,
) -> Result<Vec<String>, String> {
    let compiler_bytecode = read_built_compiler_artifact()?;
    settings.insert("compiler.input".to_string(), path.to_string());
    let worker = std::thread::Builder::new()
        .name("objective-oxide-artifact-compiler-report".to_string())
        .stack_size(COMPILER_ARTIFACT_STACK_BYTES)
        .spawn(move || {
            execute_bytecode_for_host_with_settings_and_call_depth(
                &compiler_bytecode,
                settings,
                COMPILER_ARTIFACT_MAX_CALL_DEPTH,
            )
        })
        .map_err(|error| format!("failed to start compiler artifact worker: {error}"))?;
    worker
        .join()
        .map_err(|_| "compiler artifact worker panicked".to_string())?
}

fn package_plan_with_built_compiler_artifact(path: &str) -> Result<Vec<String>, String> {
    let compiler_bytecode = read_built_compiler_artifact()?;
    package_plan_with_compiler_snapshot(path, compiler_bytecode)
}

fn package_plan_with_compiler_snapshot(
    path: &str,
    compiler_bytecode: String,
) -> Result<Vec<String>, String> {
    let mut settings = HashMap::new();
    settings.insert("compiler.mode".to_string(), "package-plan".to_string());
    settings.insert("compiler.package".to_string(), path.to_string());
    let worker = std::thread::Builder::new()
        .name("objective-oxide-artifact-package-plan".to_string())
        .stack_size(COMPILER_ARTIFACT_STACK_BYTES)
        .spawn(move || {
            execute_bytecode_main_string_for_host_with_settings_and_call_depth(
                &compiler_bytecode,
                settings,
                COMPILER_ARTIFACT_MAX_CALL_DEPTH,
            )
        })
        .map_err(|error| format!("failed to start package-plan worker: {error}"))?;
    let plan = worker
        .join()
        .map_err(|_| "package-plan worker panicked".to_string())??;
    let sources = plan
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    if sources.is_empty() {
        return Err(format!(
            "{path}: compiler artifact produced an empty package source plan"
        ));
    }
    Ok(sources)
}

fn verify_compiler_artifact_or_exit() {
    let compiler_snapshot = verified_compiler_snapshot().unwrap_or_else(|error| {
        eprintln!("compiler artifact self-check failed: {error}");
        process::exit(1);
    });
    let package = load_package_or_exit();
    if let Err(error) = verify_compiler_package_artifacts(&package, &compiler_snapshot) {
        eprintln!("{error}");
        process::exit(1);
    }
    println!(
        "compiler artifact verify complete: {} and package bytecode artifacts reproduced exactly",
        compiler_bytecode_artifact_path().display(),
    );
}

fn verify_compiler_package_artifacts(package: &PackageManifest, compiler_snapshot: &str) -> Result<usize, String> {
    let package_sources = package_plan_with_compiler_snapshot("oox.pkg", compiler_snapshot.to_owned())
        .map_err(|error| format!("compiler artifact package check failed: {error}"))?;
    verify_compiler_package_plan(&package_sources, &package.sources)
        .map_err(|error| format!("compiler artifact package check failed: {error}"))?;
    let count = package_sources.len();
    for source in package_sources {
        let expected_path = Path::new("build/bytecode").join(bytecode_output_name(&source));
        let expected = read_package_bytecode_artifact(&expected_path)
            .map_err(|error| format!("compiler artifact package check failed: {error}"))?;
        let rebuilt = compile_with_compiler_snapshot(&source, compiler_snapshot.to_owned())
            .map_err(|error| format!("compiler artifact package check failed for {source}: {error}"))?;
        if rebuilt.starts_with("compiler-error\n") {
            return Err(format!("compiler artifact package check failed for {source}: {rebuilt}"));
        }
        validate_package_bytecode_entry(package, &source, &rebuilt)
            .map_err(|error| format!("compiler artifact package check failed for {source}: {error}"))?;
        if rebuilt != expected {
            return Err(format!(
                "compiler artifact package check failed: {source} does not reproduce {}",
                expected_path.display()
            ));
        }
    }
    Ok(count)
}

fn read_package_bytecode_artifact(path: &Path) -> Result<String, String> {
    read_bounded_evidence_file(path, PACKAGE_BYTECODE_MAX_BYTES)
}

fn verify_compiler_package_plan(actual: &[String], expected: &[String]) -> Result<(), String> {
    if expected.is_empty() || actual != expected {
        return Err(
            "compiler artifact package plan disagrees with native manifest validation".into(),
        );
    }
    Ok(())
}

fn compiler_package_release_check(result: Result<usize, String>) -> ReleaseAuditCheck {
    match result {
        Ok(count) if count > 0 => release_check("compiler_package_artifacts", true,
            format!("{count} package bytecode artifacts reproduced exactly")),
        Ok(_) => release_check("compiler_package_artifacts", false,
            "package artifact verification cannot be empty".into()),
        Err(error) => release_check("compiler_package_artifacts", false, error),
    }
}

fn bootstrap_bytecode_or_exit(path: &str) -> String {
    let mut options = RuntimeOptions::default();
    options
        .settings
        .insert("compiler.input".to_string(), path.to_string());
    options
        .settings
        .insert("compiler.mode".to_string(), "bytecode-value".to_string());
    let program =
        import_graph_program_in_boundary("compiler/ooxc.oox", None).unwrap_or_else(|message| {
            eprintln!("compiler/ooxc.oox: {message}");
            process::exit(1);
        });
    let compiled = std::thread::Builder::new()
        .name("objective-oxide-bootstrap-compiler".to_string())
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let mut runtime = Runtime::with_options(&program, options);
            match runtime.run_main() {
                Ok(Value::String(bytecode)) => Ok(bytecode),
                Ok(_) => Err("bytecode compiler returned a non-string result".to_string()),
                Err(error) => Err(error.to_string()),
            }
        })
        .unwrap_or_else(|error| {
            eprintln!("{path}: failed to start bootstrap compiler worker: {error}");
            process::exit(1);
        })
        .join()
        .unwrap_or_else(|_| {
            eprintln!("{path}: bootstrap compiler worker panicked");
            process::exit(1);
        });
    let bytecode = match compiled {
        Ok(bytecode) => bytecode,
        Err(error) => {
            eprintln!("{path}: bootstrap compiler error: {error}");
            process::exit(1);
        }
    };
    if bytecode.starts_with("compiler-error\n") {
        eprintln!("{path}: {bytecode}");
        process::exit(1);
    }
    if !bytecode.lines().any(|line| line == "entry main") {
        eprintln!("{path}: bootstrap compiler bytecode has no main entry");
        process::exit(1);
    }
    bytecode
}

fn import_graph_program_in_boundary(
    path: &str,
    allowed_paths: Option<&[String]>,
) -> Result<Program, String> {
    if allowed_paths.is_none() {
        return objective_oxide::imports::load_import_program(Path::new(path));
    }
    let sources = collect_runtime_import_graph_in_boundary(path, allowed_paths)?;
    let entry = fs::canonicalize(path)
        .map_err(|error| format!("{path}: {error}"))?
        .to_string_lossy()
        .to_string();
    let mut items = Vec::new();
    for (source_path, source) in sources {
        let mut parser = Parser::new(&source).map_err(|error| {
            format!(
                "{source_path}:{}:{}: {}",
                error.line, error.column, error.message
            )
        })?;
        let mut program = parser.parse_program().map_err(|error| {
            format!(
                "{source_path}:{}:{}: {}",
                error.line, error.column, error.message
            )
        })?;
        if source_path != entry {
            program.items.retain(
                |item| !matches!(item, Item::Function(function) if function.name == "main"),
            );
        }
        items.append(&mut program.items);
    }
    Ok(Program { items })
}

fn collect_runtime_import_graph(path: &str) -> Result<Vec<(String, String)>, String> {
    collect_runtime_import_graph_in_boundary(path, None)
}

fn collect_runtime_import_graph_in_boundary(
    path: &str,
    allowed_paths: Option<&[String]>,
) -> Result<Vec<(String, String)>, String> {
    if let Some(allowed_paths) = allowed_paths {
        return collect_import_graphs(&[path.to_string()], allowed_paths);
    }

    objective_oxide::imports::collect_import_sources(Path::new(path))
}

fn parse_run_args(args: &[String]) -> Result<(&str, RuntimeOptions), String> {
    let Some(path) = args.first() else {
        return Err("missing source path".to_string());
    };

    let mut options = RuntimeOptions::default();
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--harness" => {
                let Some(harness_path) = args.get(index + 1) else {
                    return Err("missing value after --harness".to_string());
                };
                options = load_harness_context(harness_path)
                    .map_err(|error| format!("{harness_path}: {error}"))?
                    .into_runtime_options();
                index += 2;
            }
            flag => return Err(format!("unknown run option `{flag}`")),
        }
    }

    Ok((path.as_str(), options))
}

#[derive(Debug, Default)]
struct PackageManifest {
    name: Option<String>,
    version: Option<String>,
    main: Option<String>,
    serve_harness: Option<String>,
    active_profile: Option<String>,
    settings: Vec<(String, String)>,
    secrets: Vec<(String, String)>,
    profiles: Vec<ProfileManifest>,
    harnesses: Vec<String>,
    assets: Vec<String>,
    sources: Vec<String>,
    source_roles: HashMap<String, SourceRole>,
    typecheck_sets: Vec<Vec<String>>,
    models: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceRole {
    Library,
    Compiler,
    Application,
    Example,
}

impl SourceRole {
    fn label(self) -> &'static str {
        match self {
            Self::Library => "library",
            Self::Compiler => "compiler",
            Self::Application => "application",
            Self::Example => "example",
        }
    }
}

#[derive(Debug, Default)]
struct ProfileManifest {
    name: String,
    settings: Vec<(String, String)>,
    secrets: Vec<(String, String)>,
}

fn load_package_or_exit() -> PackageManifest {
    match load_package("oox.pkg") {
        Ok(package) => package,
        Err(message) => {
            eprintln!("{message}");
            process::exit(1);
        }
    }
}

fn new_project(path: &str) {
    let root = Path::new(path);
    if root.exists() {
        let is_empty = fs::read_dir(root)
            .map(|mut entries| entries.next().is_none())
            .unwrap_or(false);
        if !is_empty {
            eprintln!("{path}: target directory exists and is not empty");
            process::exit(1);
        }
    }

    let Some(name) = project_name_from_path(root) else {
        eprintln!("{path}: could not derive project name");
        process::exit(1);
    };

    let source_dir = root.join("src");
    let harness_dir = root.join("harnesses");
    let bin_dir = root.join("bin");
    for dir in [&source_dir, &harness_dir, &bin_dir] {
        if let Err(error) = fs::create_dir_all(dir) {
            eprintln!("failed to create {}: {error}", dir.display());
            process::exit(1);
        }
    }

    write_new_project_file(&root.join("oox.pkg"), &new_project_manifest(&name));
    write_new_project_file(&source_dir.join("main.oox"), &new_project_main(&name));
    write_new_project_file(&harness_dir.join("core.ooxh"), new_project_harness());
    write_new_project_file(&root.join("README.md"), &new_project_readme(&name));
    let launcher = bin_dir.join("oox");
    write_new_project_file(&launcher, &new_project_launcher_body());
    make_executable(&launcher);

    println!("project created: {}", root.display());
}

fn project_name_from_path(path: &Path) -> Option<String> {
    let raw = path.file_name()?.to_string_lossy();
    let mut name = String::new();
    let mut previous_dash = false;
    for ch in raw.chars() {
        let normalized = if ch.is_ascii_alphanumeric() {
            ch.to_ascii_lowercase()
        } else {
            '-'
        };
        if normalized == '-' {
            if !name.is_empty() && !previous_dash {
                name.push(normalized);
            }
            previous_dash = true;
        } else {
            name.push(normalized);
            previous_dash = false;
        }
    }
    while name.ends_with('-') {
        name.pop();
    }
    (!name.is_empty()).then_some(name)
}

fn write_new_project_file(path: &Path, body: &str) {
    if let Err(error) = fs::write(path, body) {
        eprintln!("failed to write {}: {error}", path.display());
        process::exit(1);
    }
}

fn new_project_manifest(name: &str) -> String {
    format!(
        "name {name}\nversion \"0.1.0\"\n\nmain \"src/main.oox\"\nharness \"harnesses/core.ooxh\"\nactive_profile \"local\"\n\nprofile \"local\"\nset server.max_request_bytes \"1048576\"\nset server.read_timeout_ms \"15000\"\nset server.write_timeout_ms \"60000\"\nset server.rate_limit_requests \"120\"\nset server.rate_limit_window_ms \"60000\"\nset server.rate_limit_buckets \"10000\"\nset server.peer_health_ttl_ms \"30000\"\nset runtime.max_output_bytes \"8388608\"\nset runtime.max_execution_ms \"30000\"\nset media.max_bytes \"1048576\"\nset jobs.max_active \"2\"\nset jobs.recover_on_startup \"true\"\nset jobs.stream_timeout_ms \"30000\"\nset jobs.stream_heartbeat_ms \"5000\"\nset jobs.image_timeout_ms \"300000\"\nset jobs.retention_ms \"86400000\"\nset jobs.progress_retention_ms \"3600000\"\nset network.allowed_hosts \"\"\n\nsource \"src/main.oox\"\n",
        name = format_string_literal(name)
    )
}

fn new_project_main(name: &str) -> String {
    format!(
        "fn health(request: Request) -> Response {{\n    return Response.json({});\n}}\n\nfn main() {{\n    let app = Api.new();\n    [app get: \"/healthz\" use: health];\n    [app listen: 3000];\n}}\n",
        format_string_literal(&format!("{{\"ok\":true,\"app\":\"{name}\"}}"))
    )
}

fn new_project_harness() -> &'static str {
    "check parse ../src/main.oox\ncheck typecheck ../src/main.oox\n"
}

fn new_project_readme(name: &str) -> String {
    format!(
        "# {name}\n\nCreated with Objective Oxide.\n\n## Commands\n\n```sh\n./bin/oox typecheck\n./bin/oox test\n./bin/oox serve\n```\n"
    )
}

fn new_project_launcher_body() -> String {
    let command = env::current_exe()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|_| "oox".to_string());
    format!(
        "#!/usr/bin/env sh\nset -eu\nexec {} \"$@\"\n",
        shell_quote(&command)
    )
}

fn package_admission_field<T: serde::de::DeserializeOwned>(graph: &serde_json::Value, key: &str) -> Result<T, String> {
    let value = graph.get(key).ok_or_else(|| format!("missing package admission field: {key}"))?;
    serde_json::from_value(value.clone()).map_err(|_| format!("invalid package admission field: {key}"))
}

fn load_package(path: &str) -> Result<PackageManifest, String> {
    let source = read_bounded_evidence_file(Path::new(path), PACKAGE_MANIFEST_MAX_BYTES)?;
    let report = objective_oxide::package_manifest_for_host(&source)
        .map_err(|error| format!("{path}: {error}"))?;
    if report.get("kind").and_then(serde_json::Value::as_str) != Some("native-package-admission")
        || report.get("formatVersion").and_then(serde_json::Value::as_u64) != Some(1)
    {
        return Err(format!("{path}: invalid package admission policy identity"));
    }
    let error = report.get("error").and_then(serde_json::Value::as_str)
        .ok_or_else(|| format!("{path}: invalid package admission diagnostic"))?;
    match report.get("valid").and_then(serde_json::Value::as_bool) {
        Some(false) => return Err(format!("{path}: package admission: {error}")),
        Some(true) if error.is_empty() => {},
        _ => return Err(format!("{path}: invalid package admission status")),
    }
    let graph = report.get("graph").filter(|value| value.is_object())
        .ok_or_else(|| format!("{path}: invalid package admission graph"))?;
    let decode = || -> Result<PackageManifest, String> {
        let optional = |key| -> Result<Option<String>, String> {
            let value: String = package_admission_field(graph, key)?;
            Ok((!value.is_empty()).then_some(value))
        };
        let roles: HashMap<String, String> = package_admission_field(graph, "sourceRoles")?;
        let source_roles = roles.into_iter().map(|(path, role)| {
            let role = match role.as_str() {
                "library" => SourceRole::Library,
                "compiler" => SourceRole::Compiler,
                "application" => SourceRole::Application,
                "example" => SourceRole::Example,
                _ => return Err("invalid package admission source role".to_string()),
            };
            Ok((path, role))
        }).collect::<Result<_, String>>()?;
        let pairs = |value: &serde_json::Value, key| -> Result<Vec<(String, String)>, String> {
            let map: BTreeMap<String, String> = package_admission_field(value, key)?;
            Ok(map.into_iter().collect())
        };
        let rows: Vec<serde_json::Value> = package_admission_field(graph, "profiles")?;
        let profiles = rows.iter().map(|row| Ok(ProfileManifest {
            name: package_admission_field(row, "name")?,
            settings: pairs(row, "settings")?, secrets: pairs(row, "secrets")?,
        })).collect::<Result<_, String>>()?;
        Ok(PackageManifest {
            name: optional("name")?, version: optional("version")?, main: optional("main")?,
            serve_harness: optional("serve_harness")?, active_profile: optional("active_profile")?,
            settings: pairs(graph, "settings")?, secrets: pairs(graph, "secrets")?, profiles,
            harnesses: package_admission_field(graph, "harnesses")?,
            assets: package_admission_field(graph, "assets")?,
            sources: package_admission_field(graph, "sources")?, source_roles,
            typecheck_sets: package_admission_field(graph, "typecheckSets")?,
            models: pairs(graph, "models")?,
        })
    };
    decode().map_err(|error| format!("{path}: {error}"))
}

fn valid_package_output_label(value: &str) -> bool {
    !value.is_empty() && value != "." && value != ".."
        && value.trim() == value && !value.ends_with('.')
        && !value.chars().any(|ch| ch.is_control()
            || matches!(ch, '/' | '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*' | '\u{2028}' | '\u{2029}'))
}

fn valid_package_relative_path(value: &str) -> bool {
    !value.is_empty() && value.split('/').all(valid_package_output_label)
}

impl PackageManifest {
    #[cfg(test)]
    fn add_source(&mut self, path: String, role: Option<SourceRole>) {
        if !self.sources.contains(&path) {
            self.sources.push(path.clone());
        }
        if let Some(role) = role {
            self.source_roles.insert(path, role);
        }
    }

    fn source_role(&self, path: &str) -> SourceRole {
        self.source_roles
            .get(path)
            .copied()
            .unwrap_or_else(|| inferred_source_role(path))
    }
}

fn inferred_source_role(path: &str) -> SourceRole {
    if path.starts_with("stdlib/") {
        SourceRole::Library
    } else if path.starts_with("compiler/") {
        SourceRole::Compiler
    } else if path.starts_with("examples/") {
        SourceRole::Example
    } else {
        SourceRole::Application
    }
}

fn validate_package_bytecode_entry(
    package: &PackageManifest,
    source: &str,
    bytecode: &str,
) -> Result<(), String> {
    let has_entry = bytecode.lines().any(|line| line == "entry main");
    let requires_main = package.source_role(source) != SourceRole::Library
        || package.main.as_deref() == Some(source);
    if requires_main && !has_entry {
        return Err("compiler artifact bytecode has no main entry".into());
    }
    validate_bytecode_structure_for_host(bytecode, requires_main || has_entry)
        .map_err(|error| format!("compiler artifact bytecode structure is invalid: {error}"))
}

fn package_runtime_options(package: &PackageManifest) -> Result<RuntimeOptions, String> {
    package_runtime_options_with_secret_lookup(package, |name| env::var(name))
}

fn package_serving_runtime_options(package: &PackageManifest) -> Result<RuntimeOptions, String> {
    let mut options = package_runtime_options(package)?;
    if let Some(harness) = package.serve_harness.as_deref() {
        let harness_options = load_harness_context(harness)
            .map_err(|error| format!("{harness}: {error}"))?
            .into_runtime_options();
        options.harness_name = harness_options.harness_name;
        options.settings.extend(harness_options.settings);
    }
    Ok(options)
}

fn decode_package_configuration_selection(
    report: &serde_json::Value,
    bindings: &[(&str, &str, bool)],
) -> Result<(HashMap<String, String>, BTreeMap<String, String>), String> {
    if report.get("kind").and_then(serde_json::Value::as_str) != Some("native-package-configuration-selection")
        || report.get("formatVersion").and_then(serde_json::Value::as_u64) != Some(1)
    {
        return Err("invalid package configuration policy identity".into());
    }
    let error = report.get("error").and_then(serde_json::Value::as_str)
        .ok_or("invalid package configuration diagnostic")?;
    match report.get("valid").and_then(serde_json::Value::as_bool) {
        Some(false) => return Err(error.to_owned()),
        Some(true) if error.is_empty() => {},
        _ => return Err("invalid package configuration status".into()),
    }
    let indices: BTreeMap<String, usize> = package_admission_field(report, "bindings")?;
    if indices.len() > bindings.len() || indices.len() > 4096 {
        return Err("invalid package configuration selection size".into());
    }
    let mut seen_indices = HashSet::new();
    let mut seen_names = HashSet::new();
    for (reported_key, index) in &indices {
        let Some((key, _, _)) = bindings.get(*index) else {
            return Err("invalid package configuration selection index".into());
        };
        if reported_key.as_str() != *key || !seen_indices.insert(*index) || !seen_names.insert(*key) {
            return Err("duplicate package configuration selection".into());
        }
    }
    let mut settings = HashMap::new();
    let mut secrets = BTreeMap::new();
    for index in indices.into_values() {
        let (key, value, secret) = bindings[index];
        if secret { secrets.insert(key.to_owned(), value.to_owned()); }
        else { settings.insert(key.to_owned(), value.to_owned()); }
    }
    Ok((settings, secrets))
}

fn package_configuration_metadata(package: &PackageManifest) -> (String, Vec<(&str, &str, bool)>) {
    let mut records = String::new();
    let mut bindings = Vec::new();
    for (scope, settings, secrets, name) in std::iter::once((0, &package.settings, &package.secrets, None))
        .chain(package.profiles.iter().enumerate().map(|(index, profile)|
            (index + 1, &profile.settings, &profile.secrets, Some(profile.name.as_str()))))
    {
        if let Some(name) = name {
            records.push_str(&serde_json::json!({"kind":"profile", "scope":scope, "key":name}).to_string());
            records.push('\n');
        }
        for (secret, pairs) in [(false, settings), (true, secrets)] {
            for (key, value) in pairs {
                let index = bindings.len();
                bindings.push((key.as_str(), value.as_str(), secret));
                records.push_str(&serde_json::json!({"kind":if secret {"secret"} else {"setting"},
                    "scope":scope, "key":key, "index":index}).to_string());
                records.push('\n');
            }
        }
    }
    (records, bindings)
}

fn package_runtime_options_with_secret_lookup(
    package: &PackageManifest,
    mut lookup: impl FnMut(&str) -> Result<String, env::VarError>,
) -> Result<RuntimeOptions, String> {
    let (records, bindings) = package_configuration_metadata(package);
    let report = objective_oxide::package_configuration_for_host(&records, package.active_profile.as_deref())
        .map_err(|error| format!("oox.pkg: {error}"))?;
    // Validate the complete index plan before resolving any selected credential reference.
    let (settings, secrets) = decode_package_configuration_selection(&report, &bindings)
        .map_err(|error| format!("oox.pkg: {error}"))?;
    let mut options = RuntimeOptions { settings, ..RuntimeOptions::default() };
    resolve_secrets(&mut options, &secrets, &mut lookup)?;
    Ok(options)
}

fn resolve_secrets(
    options: &mut RuntimeOptions,
    secrets: &BTreeMap<String, String>,
    lookup: &mut impl FnMut(&str) -> Result<String, env::VarError>,
) -> Result<(), String> {
    for (key, env_name) in secrets {
        match lookup(env_name) {
            Ok(value) => { options.secrets.insert(key.clone(), value); }
            Err(env::VarError::NotPresent) => { options.secrets.bind_missing(key.clone()); }
            Err(env::VarError::NotUnicode(_)) => {
                return Err(format!("secret `{key}` requires a UTF-8 environment value"));
            }
        }
    }
    Ok(())
}

fn build_package(package: &PackageManifest) {
    if package.sources.is_empty() {
        eprintln!("oox.pkg: no source files");
        process::exit(1);
    }

    let ir_dir = Path::new("build/oox-ir");
    if let Err(error) = fs::create_dir_all(ir_dir) {
        eprintln!("failed to create {}: {error}", ir_dir.display());
        process::exit(1);
    }

    let bytecode_dir = Path::new("build/bytecode");
    if let Err(error) = fs::create_dir_all(bytecode_dir) {
        eprintln!("failed to create {}: {error}", bytecode_dir.display());
        process::exit(1);
    }

    // The native compiler creates only the initial compiler artifact. Every
    // package bytecode artifact, including the compiler's replacement, is
    // emitted by that persisted Objective Oxide compiler artifact.
    if !package
        .sources
        .iter()
        .any(|source| source == COMPILER_SOURCE)
    {
        eprintln!("oox.pkg: missing required compiler source {COMPILER_SOURCE}");
        process::exit(1);
    }
    let compiler_seed = bytecode_summary_or_exit(COMPILER_SOURCE);
    let compiler_seed_output = compiler_bytecode_artifact_path();
    if let Err(error) = fs::write(&compiler_seed_output, compiler_seed) {
        eprintln!(
            "failed to write {}: {error}",
            compiler_seed_output.display()
        );
        process::exit(1);
    }

    let artifact_sources =
        package_plan_with_built_compiler_artifact("oox.pkg").unwrap_or_else(|error| {
            eprintln!("oox.pkg: compiler artifact package-plan error: {error}");
            process::exit(1);
        });
    if artifact_sources != package.sources {
        eprintln!(
            "oox.pkg: compiler artifact package plan disagrees with native manifest validation"
        );
        eprintln!("artifact sources: {}", artifact_sources.join(", "));
        eprintln!("native sources: {}", package.sources.join(", "));
        process::exit(1);
    }

    typecheck_package(package);

    for source in &artifact_sources {
        let bytecode = compile_with_built_compiler_artifact(source).unwrap_or_else(|error| {
            eprintln!("{source}: compiler artifact error: {error}");
            process::exit(1);
        });
        if bytecode.starts_with("compiler-error\n") {
            eprintln!("{source}: {bytecode}");
            process::exit(1);
        }
        if let Err(error) = validate_package_bytecode_entry(package, source, &bytecode) {
            eprintln!("{source}: {error}");
            process::exit(1);
        }
        let ir_output = ir_dir.join(ir_output_name(source));
        let ir = format!("oox-artifact-summary 1\nsource={source}\n{bytecode}");
        if let Err(error) = fs::write(&ir_output, ir) {
            eprintln!("failed to write {}: {error}", ir_output.display());
            process::exit(1);
        }
        let bytecode_output = bytecode_dir.join(bytecode_output_name(source));
        if let Err(error) = fs::write(&bytecode_output, bytecode) {
            eprintln!("failed to write {}: {error}", bytecode_output.display());
            process::exit(1);
        }

        println!(
            "built {} -> {}, {}",
            source,
            ir_output.display(),
            bytecode_output.display()
        );
    }

    write_symbol_index(package);

    println!(
        "build complete: {} source files, {} models",
        package.sources.len(),
        package.models.len()
    );
}

fn write_symbol_index(package: &PackageManifest) -> String {
    let path = symbol_index_path(package);
    if let Some(parent) = path.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            eprintln!("failed to create {}: {error}", parent.display());
            process::exit(1);
        }
    }

    let (body, summary) = validated_symbol_index_snapshot(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    if let Err(error) = report_output::write_atomic(&path, body.as_bytes()) {
        eprintln!("failed to write {}: {error}", path.display());
        process::exit(1);
    }
    summary
}

fn symbol_index_path(package: &PackageManifest) -> PathBuf {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    Path::new("build/symbols").join(format!("{name}-{version}.symbols.json"))
}

fn symbol_index_body(package: &PackageManifest) -> Result<String, String> {
    validated_symbol_index_snapshot(package).map(|(body, _)| body)
}

fn validated_symbol_index_snapshot(package: &PackageManifest) -> Result<(String, String), String> {
    let symbols = collect_package_symbols(package)?;
    let summary = validate_collected_package_symbols(package, &symbols)?;
    let body = symbol_index_body_with_limit(package, &symbols, RELEASE_EDITOR_METADATA_MAX_BYTES as usize)?;
    Ok((body, summary))
}

struct SymbolIndexBuffer {
    bytes: Vec<u8>,
    limit: usize,
}

impl Write for SymbolIndexBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !self.bytes.len().checked_add(bytes.len()).is_some_and(|length| length <= self.limit) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("symbol index exceeds {} byte limit", self.limit)));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

fn symbol_index_body_with_limit(package: &PackageManifest, symbols: &[DocumentSymbol], limit: usize) -> Result<String, String> {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let mut output = SymbolIndexBuffer { bytes: Vec::new(), limit };
    write!(output,
        "{{\n  \"package\": {},\n  \"version\": {},\n  \"sourceCount\": {},\n  \"symbolCount\": {},\n  \"symbols\": [",
        serde_json::to_string(name).unwrap(),
        serde_json::to_string(version).unwrap(),
        package.sources.len(),
        symbols.len(),
    ).map_err(|error| error.to_string())?;
    for (index, symbol) in symbols.iter().enumerate() {
        if index > 0 { output.write_all(b",").map_err(|error| error.to_string())?; }
        serde_json::to_writer(&mut output, symbol).map_err(|error| error.to_string())?;
    }
    output.write_all(b"]\n}\n").map_err(|error| error.to_string())?;
    String::from_utf8(output.bytes).map_err(|error| error.to_string())
}

fn bench_package(package: &PackageManifest) {
    if package.sources.is_empty() {
        eprintln!("oox.pkg: no source files");
        process::exit(1);
    }
    let compiler_snapshot = verified_compiler_snapshot().unwrap_or_else(|error| {
        eprintln!("benchmark compiler preflight failed: {error}");
        process::exit(1);
    });

    let out_dir = Path::new("build/bench");
    if let Err(error) = fs::create_dir_all(out_dir) {
        eprintln!("failed to create {}: {error}", out_dir.display());
        process::exit(1);
    }

    let package_digest = package_source_digest(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    let captured_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let mut report = format!(
        "package_sha256={package_digest}\ncaptured_unix_ms={captured_unix_ms}\nsource,bytes,lex_us,parse_us,typecheck_us,bytecode_us\n"
    );
    let mut total_bytes = 0usize;
    let mut total_lex = 0u128;
    let mut total_parse = 0u128;
    let mut total_typecheck = 0u128;
    let mut total_bytecode = 0u128;

    for source in &package.sources {
        let text = read_bounded_evidence_file(Path::new(source), HOST_ANALYSIS_SOURCE_MAX_BYTES).unwrap_or_else(|error| {
            eprintln!("{error}");
            process::exit(1);
        });
        total_bytes += text.len();

        let started = Instant::now();
        objective_oxide::compiler_lex_for_host(&text).unwrap_or_else(|message| {
            eprintln!("{source}: {message}");
            process::exit(1);
        });
        let lex_us = started.elapsed().as_micros();

        let started = Instant::now();
        let mut parser = Parser::new(&text).unwrap_or_else(|error| {
            eprintln!(
                "{source}:{}:{}: {}",
                error.line, error.column, error.message
            );
            process::exit(1);
        });
        parser.parse_program().unwrap_or_else(|error| {
            eprintln!(
                "{source}:{}:{}: {}",
                error.line, error.column, error.message
            );
            process::exit(1);
        });
        let parse_us = started.elapsed().as_micros();

        let started = Instant::now();
        typecheck_import_entry(source, &package.sources).unwrap_or_else(|message| {
            eprintln!("{source}: {message}");
            process::exit(1);
        });
        let typecheck_us = started.elapsed().as_micros();

        let started = Instant::now();
        let bytecode = compile_with_compiler_snapshot(source, compiler_snapshot.clone())
            .unwrap_or_else(|message| {
                eprintln!("{source}: {message}");
                process::exit(1);
            });
        if bytecode.starts_with("compiler-error\n") {
            eprintln!("{source}: {bytecode}");
            process::exit(1);
        }
        let bytecode_us = started.elapsed().as_micros();

        total_lex += lex_us;
        total_parse += parse_us;
        total_typecheck += typecheck_us;
        total_bytecode += bytecode_us;

        report.push_str(&format!(
            "{},{},{lex_us},{parse_us},{typecheck_us},{bytecode_us}\n",
            benchmark_source_csv_field(source),
            text.len()
        ));
    }

    report.push_str(&format!(
        "TOTAL,{total_bytes},{total_lex},{total_parse},{total_typecheck},{total_bytecode}\n"
    ));

    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let output = out_dir.join(format!("{name}-{version}.bench.csv"));
    if let Err(error) = report_output::write_atomic(&output, report.as_bytes()) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }

    println!(
        "bench complete: {} source files, {} bytes, report {}",
        package.sources.len(),
        total_bytes,
        output.display()
    );
}

fn load_test_package(package: &PackageManifest) {
    let options = package_runtime_options(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    let (paths, requests) = load_test_schedule(&options).unwrap_or_else(|message| {
        eprintln!("load-test preflight failed: {message}");
        process::exit(1);
    });
    let endpoint = load_test_target(&options).unwrap_or_else(|message| {
        eprintln!("load-test preflight failed: {message}");
        process::exit(1);
    });
    let timeout = load_test_timeout(&options).unwrap_or_else(|message| {
        eprintln!("load-test preflight failed: {message}");
        process::exit(1);
    });

    let out_dir = Path::new("build/load");
    if let Err(error) = fs::create_dir_all(out_dir) {
        eprintln!("failed to create {}: {error}", out_dir.display());
        process::exit(1);
    }

    let package_digest = package_source_digest(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    let captured_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let mut report = format!(
        "package_sha256={package_digest}\ncaptured_unix_ms={captured_unix_ms}\npath,request,status,bytes,elapsed_us\n"
    );
    let mut failures = 0usize;
    let mut total_elapsed = 0u128;
    let mut attempted = 0usize;
    let mut aborted = false;
    let phase = Instant::now();
    'schedule: for path in &paths {
        for request in 1..=requests {
            let Some(budget) = load_request_budget(timeout, phase.elapsed()) else {
                aborted = true;
                eprintln!("load-test request-phase deadline exceeded");
                break 'schedule;
            };
            let started = Instant::now();
            attempted += 1;
            let result = load_test_get(&endpoint.host, endpoint.port, path, budget);
            let finished = Instant::now();
            let elapsed = finished.duration_since(started);
            let elapsed_us = elapsed.as_micros();
            let result = if load_request_budget(timeout, finished.duration_since(phase)).is_none() {
                aborted = true;
                Err("load-test request-phase deadline exceeded".into())
            } else {
                result.and_then(|result| load_result_with_limits(
                    result.status, result.bytes, LOAD_MAX_RESPONSE_BYTES, elapsed, budget,
                ))
            };
            match result {
                Ok(result) => {
                    total_elapsed += elapsed_us;
                    if !(200..300).contains(&result.status) {
                        failures += 1;
                    }
                    report.push_str(&format!(
                        "{},{},{},{},{}\n",
                        path, request, result.status, result.bytes, elapsed_us
                    ));
                }
                Err(message) => {
                    total_elapsed += elapsed_us;
                    failures += 1;
                    report.push_str(&format!("{},{},0,0,{}\n", path, request, elapsed_us));
                    eprintln!("load-test fail: {path}: {message}");
                }
            }
            if aborted { break 'schedule; }
        }
    }

    let total_requests = paths.len() * requests;
    report.push_str(&format!(
        "TOTAL,{attempted},{failures},0,{total_elapsed}\n"
    ));

    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let output = out_dir.join(format!("{name}-{version}.load.csv"));
    if let Err(error) = report_output::write_atomic(&output, report.as_bytes()) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }

    if aborted {
        println!("load-test incomplete: {attempted} of {total_requests} requests, {failures} failures, report {}", output.display());
    } else {
        println!("load-test complete: {total_requests} requests, {failures} failures, report {}", output.display());
    }
    if aborted || failures > 0 {
        process::exit(1);
    }
}

#[derive(Debug, PartialEq, Eq)]
struct LoadTarget {
    host: String,
    port: u16,
}

#[derive(Debug)]
struct LoadResult {
    status: u16,
    bytes: usize,
}

#[derive(Debug, PartialEq, Eq)]
enum SecurityStatus {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug)]
struct SecurityCheck {
    id: &'static str,
    status: SecurityStatus,
    detail: String,
}

fn security_check_text_line(check: &SecurityCheck) -> String {
    let status = match check.status {
        SecurityStatus::Pass => "pass",
        SecurityStatus::Warn => "warn",
        SecurityStatus::Fail => "fail",
    };
    format!("security {status}: {}: {}", check.id, staging_summary_value(&check.detail))
}

fn security_audit_package(package: &PackageManifest) {
    let checks = security_checks(package);
    let failures = checks
        .iter()
        .filter(|check| check.status == SecurityStatus::Fail)
        .count();
    let warnings = checks
        .iter()
        .filter(|check| check.status == SecurityStatus::Warn)
        .count();
    write_security_report(package, &checks);

    for check in &checks {
        println!("{}", security_check_text_line(check));
    }

    if failures > 0 {
        eprintln!("security audit complete: {failures} failures, {warnings} warnings");
        process::exit(1);
    }

    println!("security audit complete: ok, {warnings} warnings");
}

fn security_checks(package: &PackageManifest) -> Vec<SecurityCheck> {
    let mut checks = Vec::new();
    let options = match package_serving_runtime_options(package) {
        Ok(options) => options,
        Err(message) => {
            checks.push(security_check(
                "profiles",
                SecurityStatus::Fail,
                format!("served settings did not resolve: {message}"),
            ));
            return checks;
        }
    };

    checks.push(security_positive_limit(
        &options,
        "server.max_request_bytes",
        64 * 1024 * 1024,
    ));
    checks.push(security_positive_limit(
        &options,
        "server.read_timeout_ms",
        5 * 60 * 1000,
    ));
    checks.push(security_positive_limit(
        &options,
        "server.write_timeout_ms",
        15 * 60 * 1000,
    ));
    checks.push(security_positive_limit(
        &options,
        "server.rate_limit_requests",
        100_000,
    ));
    checks.push(security_positive_limit(
        &options,
        "server.rate_limit_window_ms",
        60 * 60 * 1000,
    ));
    checks.push(security_positive_limit(
        &options,
        "server.rate_limit_buckets",
        100_000,
    ));
    checks.push(security_positive_limit(
        &options,
        "server.peer_health_ttl_ms",
        5 * 60 * 1000,
    ));
    checks.push(security_positive_limit(
        &options,
        "runtime.max_output_bytes",
        64 * 1024 * 1024,
    ));
    checks.push(security_positive_limit(
        &options,
        "runtime.max_execution_ms",
        300_000,
    ));
    // Ordinary serving overrides must fit the conservative VM limits, not the
    // separately provisioned compiler worker's stack and instruction budget.
    checks.push(security_runtime_budget_override(&options, "runtime.max_instruction_steps", 50_000_000));
    checks.push(security_runtime_budget_override(&options, "runtime.max_call_depth", 16));
    checks.push(security_positive_limit(
        &options,
        "media.max_bytes",
        64 * 1024 * 1024,
    ));
    checks.push(security_media_within_request_limit(&options));
    checks.push(security_outbound_allowlist(&options));
    checks.push(security_positive_limit(&options, "model.retry_attempts", 3));
    checks.push(security_positive_limit(&options, "jobs.max_active", 64));
    checks.push(security_positive_limit(
        &options,
        "jobs.stream_timeout_ms",
        10 * 60 * 1000,
    ));
    checks.push(security_positive_limit(
        &options,
        "jobs.stream_heartbeat_ms",
        60 * 1000,
    ));
    checks.push(security_positive_limit(
        &options,
        "jobs.image_timeout_ms",
        30 * 60 * 1000,
    ));
    checks.push(security_positive_limit(
        &options,
        "jobs.retention_ms",
        30 * 24 * 60 * 60 * 1000,
    ));
    checks.push(security_positive_limit(
        &options,
        "jobs.progress_retention_ms",
        24 * 60 * 60 * 1000,
    ));
    checks.push(security_required_source(package, "stdlib/security.oox"));
    checks.push(security_required_source(package, "examples/media.oox"));
    checks.push(security_serve_harness(package));
    checks.push(security_secret_refs(package));
    checks.push(security_sensitive_plain_settings(package, &options));
    checks.push(security_payment_provider_configuration(&options));
    checks.push(security_model_deps(package, &options));
    checks.push(security_model_digests(package, &options));

    checks
}

fn security_runtime_budget_override(options: &RuntimeOptions, key: &'static str, maximum: usize) -> SecurityCheck {
    if !options.settings.contains_key(key) {
        return security_check(key, SecurityStatus::Pass,
            "no explicit override; existing per-runtime defaults retained".into());
    }
    security_positive_limit(options, key, maximum)
}

fn security_positive_limit(
    options: &RuntimeOptions,
    key: &'static str,
    max_value: usize,
) -> SecurityCheck {
    let Some(value) = options.settings.get(key) else {
        return security_check(
            key,
            SecurityStatus::Fail,
            "missing required limit".to_string(),
        );
    };
    match value.parse::<usize>() {
        Ok(parsed) if parsed > 0 && parsed <= max_value => security_check(
            key,
            SecurityStatus::Pass,
            format!("{parsed} is within the allowed range"),
        ),
        Ok(parsed) if parsed > max_value => security_check(
            key,
            SecurityStatus::Fail,
            format!("{parsed} exceeds maximum {max_value}"),
        ),
        Ok(_) => security_check(
            key,
            SecurityStatus::Fail,
            "must be greater than zero".to_string(),
        ),
        Err(_) => security_check(key, SecurityStatus::Fail, "must be numeric".to_string()),
    }
}

fn security_media_within_request_limit(options: &RuntimeOptions) -> SecurityCheck {
    let media = options
        .settings
        .get("media.max_bytes")
        .and_then(|value| value.parse::<usize>().ok());
    let request = options
        .settings
        .get("server.max_request_bytes")
        .and_then(|value| value.parse::<usize>().ok());
    match (media, request) {
        (Some(media), Some(request)) if media <= request => security_check(
            "media.limit",
            SecurityStatus::Pass,
            "media upload limit fits within request limit".to_string(),
        ),
        (Some(_), Some(_)) => security_check(
            "media.limit",
            SecurityStatus::Fail,
            "media upload limit exceeds request limit".to_string(),
        ),
        _ => security_check(
            "media.limit",
            SecurityStatus::Fail,
            "media and request limits must both be configured".to_string(),
        ),
    }
}

fn security_outbound_allowlist(options: &RuntimeOptions) -> SecurityCheck {
    let Some(value) = options.settings.get("network.allowed_hosts") else {
        return security_check(
            "network.allowed_hosts",
            SecurityStatus::Fail,
            "missing explicit outbound host policy".to_string(),
        );
    };
    let invalid = value
        .split(',')
        .filter(|entry| !entry.is_empty())
        .filter(|entry| !is_valid_outbound_host_entry(entry))
        .count();
    if invalid == 0 {
        let count = value.split(',').filter(|entry| !entry.is_empty()).count();
        security_check(
            "network.allowed_hosts",
            SecurityStatus::Pass,
            if count == 0 {
                "outbound application requests are disabled".to_string()
            } else {
                format!("{count} explicit outbound host entries")
            },
        )
    } else {
        security_check(
            "network.allowed_hosts",
            SecurityStatus::Fail,
            format!("{invalid} invalid outbound host entries (values redacted)"),
        )
    }
}

fn is_valid_outbound_host_entry(entry: &str) -> bool {
    if entry.is_empty() || entry.len() > 253 || entry.trim() != entry {
        return false;
    }
    let Some((host, port)) = entry.rsplit_once(':') else {
        return false;
    };
    !host.is_empty()
        && !host.contains(['/', '@', '?', '#', '[', ']', '\\'])
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
        && matches!(port.parse::<u16>(), Ok(value) if value > 0)
}

fn security_required_source(package: &PackageManifest, path: &'static str) -> SecurityCheck {
    if package.sources.iter().any(|source| source == path) {
        security_check(
            path,
            SecurityStatus::Pass,
            "required library is included".to_string(),
        )
    } else {
        security_check(
            path,
            SecurityStatus::Fail,
            "required library is missing".to_string(),
        )
    }
}

fn security_serve_harness(package: &PackageManifest) -> SecurityCheck {
    if package.serve_harness.is_some() {
        security_check(
            "serve_harness",
            SecurityStatus::Pass,
            "served app uses an explicit validated harness".to_string(),
        )
    } else {
        security_check(
            "serve_harness",
            SecurityStatus::Warn,
            "served app has no explicit harness".to_string(),
        )
    }
}

fn security_secret_refs(package: &PackageManifest) -> SecurityCheck {
    let refs = package
        .secrets
        .iter()
        .chain(
            package
                .profiles
                .iter()
                .flat_map(|profile| profile.secrets.iter()),
        )
        .collect::<Vec<_>>();
    if refs.is_empty() {
        return security_check(
            "secrets",
            SecurityStatus::Warn,
            "no environment-backed secret references declared".to_string(),
        );
    }
    let invalid = refs
        .iter()
        .filter(|(_, env_name)| !is_env_ref_name(env_name))
        .count();
    if invalid == 0 {
        security_check(
            "secrets",
            SecurityStatus::Pass,
            format!("{} environment-backed secret references", refs.len()),
        )
    } else {
        security_check(
            "secrets",
            SecurityStatus::Fail,
            format!("{invalid} invalid environment references (values redacted)"),
        )
    }
}

fn security_sensitive_plain_settings(package: &PackageManifest, options: &RuntimeOptions) -> SecurityCheck {
    let mut sensitive = package
        .settings
        .iter()
        .chain(
            package
                .profiles
                .iter()
                .flat_map(|profile| profile.settings.iter()),
        )
        .map(|(key, _)| key.as_str())
        .chain(options.settings.keys().map(String::as_str))
        .filter(|key| is_sensitive_key(key))
        .collect::<Vec<_>>();
    sensitive.sort_unstable();
    sensitive.dedup();
    if sensitive.is_empty() {
        security_check(
            "plain_settings",
            SecurityStatus::Pass,
            "no sensitive keys are stored as plain settings".to_string(),
        )
    } else {
        security_check(
            "plain_settings",
            SecurityStatus::Fail,
            format!(
                "sensitive keys must use secret refs: {}",
                sensitive.iter().map(|key| staging_summary_value(key)).collect::<Vec<_>>().join(",")
            ),
        )
    }
}

fn security_trusted_setting<'a>(options: &'a RuntimeOptions, key: &str) -> Option<&'a String> {
    if options.secrets.contains_key(key) {
        options.secrets.get(key)
    } else {
        options.settings.get(key)
    }
}

fn security_payment_provider_configuration(options: &RuntimeOptions) -> SecurityCheck {
    let endpoint = security_trusted_setting(options, "payment.provider_api_url");
    let checkout_origin = security_trusted_setting(options, "payment.checkout_origin");
    let provider_name = security_trusted_setting(options, "payment.provider_name");
    let configured = ["payment.provider_api_url", "payment.checkout_origin"].iter()
        .any(|key| options.settings.contains_key(*key) || options.secrets.contains_key(key));
    if !configured {
        return security_check(
            "payment.provider",
            SecurityStatus::Pass,
            "provider checkout is disabled for this profile".to_string(),
        );
    }

    let endpoint_valid = endpoint.is_some_and(|value| is_valid_https_api_url(value));
    let origin_valid = checkout_origin.is_some_and(|value| is_valid_https_origin(value));
    let provider_name_valid =
        provider_name.is_some_and(|value| is_valid_payment_provider_name(value));
    let secret_declared = options.secrets.contains_key("payment.provider_secret");
    if endpoint_valid && origin_valid && provider_name_valid && secret_declared {
        security_check(
            "payment.provider",
            SecurityStatus::Pass,
            "provider checkout has HTTPS endpoints and an active private credential binding (value availability not verified)"
                .to_string(),
        )
    } else {
        let mut missing = Vec::new();
        if !endpoint_valid {
            missing.push("payment.provider_api_url");
        }
        if !origin_valid {
            missing.push("payment.checkout_origin");
        }
        if !provider_name_valid {
            missing.push("payment.provider_name");
        }
        if !secret_declared {
            missing.push("secret payment.provider_secret");
        }
        security_check(
            "payment.provider",
            SecurityStatus::Fail,
            format!(
                "incomplete or unsafe provider checkout configuration: {}",
                missing.join(", ")
            ),
        )
    }
}

fn is_valid_payment_provider_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}

fn is_valid_https_origin(value: &str) -> bool {
    objective_oxide::https_configuration::is_origin(value)
}

fn is_valid_https_api_url(value: &str) -> bool {
    objective_oxide::https_configuration::is_api_endpoint(value)
}

fn effective_declared_model_dependencies<'a>(
    package: &'a PackageManifest,
    options: &'a RuntimeOptions,
) -> BTreeMap<&'a str, Option<&'a str>> {
    package
        .models
        .iter()
        .map(|(name, _)| {
            (
                name.as_str(),
                options.settings.get(&format!("model.{name}")).map(String::as_str),
            )
        })
        .collect()
}

fn security_model_deps(package: &PackageManifest, options: &RuntimeOptions) -> SecurityCheck {
    if package.models.is_empty() {
        return security_check(
            "models",
            SecurityStatus::Warn,
            "no model dependencies declared".to_string(),
        );
    }
    let dependencies = effective_declared_model_dependencies(package, options);
    let unsupported = dependencies
        .iter()
        .filter(|(_, dependency)| !dependency.is_some_and(model_dependency_supported))
        .map(|(name, _)| *name)
        .collect::<Vec<_>>();
    if unsupported.is_empty() {
        security_check(
            "models",
            SecurityStatus::Pass,
            format!(
                "{} model dependencies use supported schemes",
                package.models.len()
            ),
        )
    } else {
        security_check(
            "models",
            SecurityStatus::Fail,
            format!(
                "missing or unsupported served model aliases: {} (values redacted)",
                unsupported.join(",")
            ),
        )
    }
}

fn is_env_ref_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_')
}

fn is_sensitive_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    key.contains("secret")
        || key.contains("token")
        || key.contains("password")
        || key.contains("api_key")
        || key.ends_with(".key")
}

fn model_dependency_supported(dependency: &str) -> bool {
    dependency.starts_with("ollama://")
        || dependency.starts_with("diffusion://onnx/")
        || dependency.starts_with("embedding://ollama/")
}

fn security_model_digests(package: &PackageManifest, options: &RuntimeOptions) -> SecurityCheck {
    let dependencies = effective_declared_model_dependencies(package, options);
    let mut invalid = options
        .settings
        .iter()
        .filter_map(|(key, digest)| {
            let name = key
                .strip_prefix("model.")
                .and_then(|name| name.strip_suffix(".digest"))?;
            let dependency = dependencies.get(name).copied().flatten();
            let valid_digest = model_digest_is_valid(digest);
            let supported_dependency = dependency.is_some_and(|dependency| {
                dependency.starts_with("ollama://") || dependency.starts_with("embedding://ollama/")
            });
            (!valid_digest || !supported_dependency).then(|| key.clone())
        })
        .collect::<Vec<_>>();
    if package.active_profile.as_deref() == Some("production") {
        for (name, dependency) in &dependencies {
            if dependency.is_some_and(|dependency| {
                dependency.starts_with("ollama://") || dependency.starts_with("embedding://ollama/")
            }) {
                let key = format!("model.{name}.digest");
                if !options
                    .settings
                    .get(&key)
                    .is_some_and(|digest| model_digest_is_valid(digest))
                {
                    invalid.push(key);
                }
            }
        }
    }
    invalid.sort();
    invalid.dedup();
    if invalid.is_empty() {
        security_check(
            "model.digests",
            SecurityStatus::Pass,
            "declared model digests are valid".to_string(),
        )
    } else {
        security_check(
            "model.digests",
            SecurityStatus::Fail,
            format!("invalid model digest settings: {}", invalid.join(",")),
        )
    }
}

fn model_digest_is_valid(value: &str) -> bool {
    let digest = value.trim().strip_prefix("sha256:").unwrap_or(value.trim());
    digest.len() == 64
        && digest
            .chars()
            .all(|character| character.is_ascii_hexdigit())
}

fn security_check(id: &'static str, status: SecurityStatus, detail: String) -> SecurityCheck {
    SecurityCheck { id, status, detail }
}

fn write_security_report(package: &PackageManifest, checks: &[SecurityCheck]) {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let out_dir = Path::new("build/security");
    if let Err(error) = fs::create_dir_all(out_dir) {
        eprintln!("failed to create {}: {error}", out_dir.display());
        process::exit(1);
    }
    let output = out_dir.join(format!("{name}-{version}.security"));
    let package_digest = package_source_digest(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    let captured_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let body = format!("package_sha256={package_digest}\ncaptured_unix_ms={captured_unix_ms}\n{}", security_report_rows(checks));
    if let Err(error) = report_output::write_atomic(&output, body.as_bytes()) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }
}

fn security_report_rows(checks: &[SecurityCheck]) -> String {
    let mut body = String::new();
    for check in checks {
        let status = match check.status {
            SecurityStatus::Pass => "pass",
            SecurityStatus::Warn => "warn",
            SecurityStatus::Fail => "fail",
        };
        body.push_str(&format!(
            "{},{},{}\n",
            check.id,
            status,
            staging_summary_value(&check.detail).replace(',', ";")
        ));
    }
    body
}

#[derive(Debug)]
struct ReleaseAuditCheck {
    id: &'static str,
    ok: bool,
    detail: String,
}

#[derive(Debug)]
struct ReleaseAuditReport<'a> {
    format_version: u8,
    kind: &'static str,
    passed: bool,
    total_checks: usize,
    passed_checks: usize,
    failed_checks: usize,
    checks: &'a [ReleaseAuditCheck],
}

impl ReleaseAuditReport<'_> {
    fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "formatVersion": self.format_version,
            "kind": self.kind,
            "passed": self.passed,
            "totalChecks": self.total_checks,
            "passedChecks": self.passed_checks,
            "failedChecks": self.failed_checks,
            "checks": self.checks.iter().map(|check| serde_json::json!({
                "id": check.id,
                "passed": check.ok,
                "detail": check.detail,
            })).collect::<Vec<_>>(),
        })
    }
}

fn release_audit_report(checks: &[ReleaseAuditCheck]) -> ReleaseAuditReport<'_> {
    let failed_checks = checks.iter().filter(|check| !check.ok).count();
    ReleaseAuditReport {
        format_version: 1,
        kind: "release-audit",
        passed: !checks.is_empty() && failed_checks == 0,
        total_checks: checks.len(),
        passed_checks: checks.len() - failed_checks,
        failed_checks,
        checks,
    }
}

fn release_audit_text_line(check: &ReleaseAuditCheck) -> String {
    let status = if check.ok { "pass" } else { "fail" };
    format!("release-audit {status}: {}: {}", check.id, staging_summary_value(&check.detail))
}

fn release_audit_package(package: &PackageManifest, json: bool) {
    let checks = release_audit_checks(package);
    let report = release_audit_report(&checks);
    if json {
        println!("{}", report.json());
    } else {
        for check in &checks {
            println!("{}", release_audit_text_line(check));
        }
    }

    if !report.passed {
        eprintln!("release audit complete: {} failures", report.failed_checks);
        process::exit(1);
    }

    if !json {
        println!("release audit complete: ok");
    }
}

fn release_refresh_blockers(checks: &[ReleaseAuditCheck]) -> Vec<&str> {
    checks.iter().filter(|check| !check.ok && !matches!(check.id,
        "release_package_digest" | "release_sources" | "release_assets" |
        "release_harnesses" | "release_ir_artifacts" | "release_bytecode_artifacts" |
        "runtime_boundary" | "install_manifest"
    )).map(|check| check.id).collect()
}

fn refresh_release_evidence(package: &PackageManifest) {
    // Refresh an existing release record only after its current compiler,
    // artifacts and reports pass. Installation remains an independent audit gate.
    let before = package_source_digest(package).unwrap_or_else(|error| { eprintln!("{error}"); process::exit(1); });
    let checks = release_audit_checks(package);
    let blockers = release_refresh_blockers(&checks);
    if !blockers.is_empty() {
        eprintln!("release evidence refresh blocked: {}", blockers.join(", "));
        process::exit(1);
    }
    let after = package_source_digest(package).unwrap_or_else(|error| { eprintln!("{error}"); process::exit(1); });
    if before != after { eprintln!("package changed during release evidence verification"); process::exit(1); }
    write_runtime_boundary(package);
    write_release_manifest(package);
    println!("local release evidence refreshed; installation unchanged; production readiness unverified");
}

fn release_audit_checks(package: &PackageManifest) -> Vec<ReleaseAuditCheck> {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let release_manifest = release_manifest_path(name, version);
    let release_record = read_strict_evidence_file(&release_manifest);
    let mut checks = Vec::new();
    checks.push(release_check(
        "release_manifest",
        release_record.is_ok(),
        match &release_record {
            Ok(_) => format!("{} exists", release_manifest.display()),
            Err(error) => error.clone(),
        },
    ));
    let release_fields = release_record.unwrap_or_default();
    checks.push(release_field_check(
        "release_status",
        &release_fields,
        "status",
        "ready",
    ));
    checks.push(release_field_check(
        "release_name",
        &release_fields,
        "name",
        name,
    ));
    checks.push(release_field_check(
        "release_version",
        &release_fields,
        "version",
        version,
    ));
    checks.push(release_package_digest_check(&release_fields, package));
    match verified_compiler_snapshot() {
        Ok(snapshot) => {
            checks.push(release_check("compiler_self_reproduction", true,
                "built compiler reproduces current compiler source exactly".into()));
            checks.push(compiler_package_release_check(verify_compiler_package_artifacts(package, &snapshot)));
        }
        Err(error) => {
            checks.push(release_check("compiler_self_reproduction", false, error));
            checks.push(release_check("compiler_package_artifacts", false,
                "package verification requires a self-reproducing compiler".into()));
        }
    }
    checks.push(release_count_check(
        "release_sources",
        &release_fields,
        "sources",
        package.sources.len(),
    ));
    checks.push(release_count_check(
        "release_models",
        &release_fields,
        "models",
        package.models.len(),
    ));
    checks.push(release_count_check(
        "release_assets",
        &release_fields,
        "assets",
        package.assets.len(),
    ));
    for (id, key, expected) in [
        ("release_harnesses", "harnesses", package.harnesses.len()),
        ("release_linked_typecheck_sets", "linked_typecheck_sets", package.typecheck_sets.len()),
        ("release_profiles", "profiles", package.profiles.len()),
        ("release_ir_artifacts", "ir_artifacts", package.sources.len()),
        ("release_bytecode_artifacts", "bytecode_artifacts", package.sources.len()),
    ] {
        checks.push(release_count_check(id, &release_fields, key, expected));
    }

    let bench_report = Path::new("build/bench").join(format!("{name}-{version}.bench.csv"));
    let load_report = Path::new("build/load").join(format!("{name}-{version}.load.csv"));
    let security_report = Path::new("build/security").join(format!("{name}-{version}.security"));
    let runtime_boundary = runtime_boundary_path(name, version);
    let install_manifest = install_manifest_path(package);
    let lsp_info = lsp_info_path();
    let symbol_index = symbol_index_path(package);

    checks.push(release_manifest_path_check(
        "bench_report_ref",
        &release_fields,
        "bench_report",
        &bench_report,
    ));
    checks.push(release_manifest_path_check(
        "load_report_ref",
        &release_fields,
        "load_report",
        &load_report,
    ));
    checks.push(release_manifest_path_check(
        "security_report_ref",
        &release_fields,
        "security_report",
        &security_report,
    ));
    checks.push(release_manifest_path_check(
        "install_manifest_ref",
        &release_fields,
        "install_manifest",
        &install_manifest,
    ));
    checks.push(release_manifest_path_check(
        "runtime_boundary_ref",
        &release_fields,
        "runtime_boundary",
        &runtime_boundary,
    ));
    checks.push(release_manifest_path_check(
        "lsp_info_ref",
        &release_fields,
        "lsp_info",
        &lsp_info,
    ));
    checks.push(release_manifest_path_check(
        "symbol_index_ref",
        &release_fields,
        "symbol_index",
        &symbol_index,
    ));

    checks.push(release_bench_check(package, &bench_report));
    checks.push(release_load_check(package, &load_report));
    checks.push(release_security_check(package, &security_report));
    checks.push(release_runtime_boundary_check(package, &runtime_boundary));
    checks.push(release_install_manifest_check(package, &install_manifest));
    checks.push(release_lsp_info_check(package, &lsp_info));
    checks.push(release_symbol_index_check(package, &symbol_index));

    checks
}

fn release_manifest_path(name: &str, version: &str) -> PathBuf {
    Path::new("build/release").join(format!("{name}-{version}.release"))
}

fn release_field_check(
    id: &'static str,
    fields: &HashMap<String, String>,
    key: &str,
    expected: &str,
) -> ReleaseAuditCheck {
    let actual = fields.get(key).map(String::as_str);
    release_check(
        id,
        actual == Some(expected),
        format!("{key}={}", actual.unwrap_or("<missing>")),
    )
}

fn release_count_check(
    id: &'static str,
    fields: &HashMap<String, String>,
    key: &str,
    expected: usize,
) -> ReleaseAuditCheck {
    let actual = fields
        .get(key)
        .and_then(|text| text.parse::<usize>().ok().filter(|value| value.to_string() == *text));
    release_check(
        id,
        actual == Some(expected),
        format!(
            "{key}={}",
            actual.map_or("<missing>".to_string(), |value| value.to_string())
        ),
    )
}

fn release_package_digest_check(
    fields: &HashMap<String, String>,
    package: &PackageManifest,
) -> ReleaseAuditCheck {
    release_check(
        "release_package_digest",
        fields_match_package_digest(fields, package),
        format!(
            "package_sha256={}",
            fields
                .get("package_sha256")
                .map(String::as_str)
                .unwrap_or("<missing>")
        ),
    )
}

fn release_manifest_path_check(
    id: &'static str,
    fields: &HashMap<String, String>,
    key: &str,
    expected: &Path,
) -> ReleaseAuditCheck {
    let expected = expected.to_string_lossy().to_string();
    let actual = fields.get(key).map(String::as_str);
    let regular_file = actual == Some(expected.as_str())
        && open_regular_evidence_file(Path::new(&expected)).is_ok();
    release_check(
        id,
        regular_file,
        format!("{key}={} regular_file={regular_file}", actual.unwrap_or("<missing>")),
    )
}

fn read_bounded_evidence_text(reader: impl Read, max_bytes: u64) -> io::Result<String> {
    let limit = max_bytes.checked_add(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "evidence byte limit overflow"))?;
    let mut bytes = Vec::new();
    reader.take(limit).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("evidence exceeds {max_bytes} byte limit"),
        ));
    }
    String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn read_release_csv_report(path: &Path) -> Result<String, String> {
    read_bounded_evidence_file(path, RELEASE_CSV_REPORT_MAX_BYTES)
}

fn open_regular_evidence_file(path: &Path) -> io::Result<(fs::File, fs::Metadata)> {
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
        return Err(io::Error::new(io::ErrorKind::InvalidData, "evidence must be a regular file"));
    }
    Ok((file, metadata))
}

fn read_bounded_evidence_file(path: &Path, max_bytes: u64) -> Result<String, String> {
    let read = || -> io::Result<String> {
        let (file, metadata) = open_regular_evidence_file(path)?;
        if metadata.len() > max_bytes {
            return Err(io::Error::new(io::ErrorKind::InvalidData,
                format!("evidence exceeds {max_bytes} byte limit")));
        }
        read_bounded_evidence_text(file, max_bytes)
    };
    read().map_err(|error| format!("{}: {error}", path.display()))
}

fn release_bench_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let source = match read_release_csv_report(path) {
        Ok(source) => source,
        Err(error) => return release_check("bench_report", false, error),
    };
    let expected_sources = match benchmark_source_sizes(package) {
        Ok(sources) => sources,
        Err(error) => return release_check("bench_report", false, error),
    };
    let ok = package_source_digest(package)
        .map(|digest| bench_report_matches_sources(&source, &digest, &expected_sources)).unwrap_or(false);
    release_check(
        "bench_report",
        ok,
        format!("{} current sources, complete source-bound benchmark {ok}", package.sources.len()),
    )
}

fn benchmark_source_sizes(package: &PackageManifest) -> Result<Vec<(String, usize)>, String> {
    package.sources.iter().map(|path| {
        let size = open_regular_evidence_file(Path::new(path))
            .and_then(|(_, metadata)| usize::try_from(metadata.len())
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "source byte count exceeds host usize")))
            .map_err(|error| format!("{path}: {error}"))?;
        Ok((path.clone(), size))
    }).collect()
}

fn report_capture_time_valid(line: Option<&str>) -> bool {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|time| time.as_millis());
    report_capture_time_valid_at(line, now)
}

fn report_capture_time_valid_at(line: Option<&str>, latest_unix_ms: Option<u128>) -> bool {
    let Some(value) = line.and_then(|line| line.strip_prefix("captured_unix_ms=")) else {
        return false;
    };
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    let Some(captured) = value.parse::<u128>().ok().filter(|value| *value > 0) else {
        return false;
    };
    latest_unix_ms.is_some_and(|latest| captured <= latest)
}

fn parse_report_unsigned<T: std::str::FromStr>(value: &str) -> Option<T> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn report_csv_row<const N: usize>(line: &str) -> Option<[&str; N]> {
    let mut columns = line.split(',');
    let mut row = [""; N];
    for value in &mut row {
        *value = columns.next()?;
    }
    if columns.next().is_some() { None } else { Some(row) }
}

fn benchmark_source_csv_field(path: &str) -> std::borrow::Cow<'_, str> {
    if path.contains([',', '"', '\r', '\n']) {
        std::borrow::Cow::Owned(format!("\"{}\"", path.replace('"', "\"\"")))
    } else {
        std::borrow::Cow::Borrowed(path)
    }
}

fn bench_report_matches_sources(source: &str, digest: &str, sources: &[(String, usize)]) -> bool {
    if sources.is_empty() {
        return false;
    }
    let mut lines = source.lines();
    let expected_digest = format!("package_sha256={digest}");
    if lines.next() != Some(expected_digest.as_str()) {
        return false;
    }
    let captured = report_capture_time_valid(lines.next());
    if !captured || lines.next() != Some("source,bytes,lex_us,parse_us,typecheck_us,bytecode_us") {
        return false;
    }
    let mut totals = [0u128; 5];
    for (path, bytes) in sources {
        let Some(line) = lines.next() else { return false; };
        // Match the canonical field directly against the declared path; only
        // the five numeric cells need splitting, even when the path has commas.
        let Some(fields) = line.strip_prefix(benchmark_source_csv_field(path).as_ref())
            .and_then(|suffix| suffix.strip_prefix(',')) else { return false; };
        let Some(row) = report_csv_row::<5>(fields) else { return false; };
        if parse_report_unsigned::<usize>(row[0]) != Some(*bytes) {
            return false;
        }
        for (total, value) in totals.iter_mut().zip(&row) {
            let Some(next) = parse_report_unsigned::<u128>(value).and_then(|value| total.checked_add(value)) else {
                return false;
            };
            *total = next;
        }
    }
    let Some(line) = lines.next() else { return false; };
    let Some(row) = report_csv_row::<6>(line) else { return false; };
    row[0] == "TOTAL"
        && row[1..].iter().zip(totals).all(|(value, total)| parse_report_unsigned::<u128>(value) == Some(total))
        && lines.next().is_none()
}

fn release_load_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let source = match read_release_csv_report(path) {
        Ok(source) => source,
        Err(error) => return release_check("load_report", false, error),
    };
    let schedule = package_runtime_options(package).and_then(|options| {
        load_test_target(&options)?;
        let timeout = load_test_timeout(&options)?;
        load_test_schedule(&options).map(|(paths, requests)| (paths, requests, timeout))
    });
    let (paths, requests, timeout) = match schedule {
        Ok(schedule) => schedule,
        Err(error) => return release_check("load_report", false, error),
    };
    let ok = package_source_digest(package).map(|digest| load_report_matches_schedule(&source, &digest, &paths, requests, timeout)).unwrap_or(false);
    release_check(
        "load_report",
        ok,
        format!("complete source-bound request schedule {ok}"),
    )
}

fn load_report_matches_schedule(source: &str, digest: &str, paths: &[String], requests: usize, timeout: Duration) -> bool {
    let Some(total_requests) = paths.len().checked_mul(requests).filter(|count| *count > 0) else {
        return false;
    };
    let mut lines = source.lines();
    let expected_digest = format!("package_sha256={digest}");
    if lines.next() != Some(expected_digest.as_str()) {
        return false;
    }
    let captured = report_capture_time_valid(lines.next());
    if !captured || lines.next() != Some("path,request,status,bytes,elapsed_us") {
        return false;
    }
    let mut total_elapsed = 0u128;
    for path in paths {
        for request in 1..=requests {
            let Some(line) = lines.next() else { return false; };
            let Some(row) = report_csv_row::<5>(line) else { return false; };
            if row[0] != path || parse_report_unsigned::<usize>(row[1]) != Some(request)
                || !parse_report_unsigned::<u16>(row[2]).is_some_and(|status| (200..300).contains(&status))
                || !parse_report_unsigned::<u64>(row[3]).is_some_and(|bytes| bytes <= LOAD_MAX_RESPONSE_BYTES) {
                return false;
            }
            let Some(elapsed) = parse_report_unsigned::<u128>(row[4])
                .filter(|value| *value < LOAD_REQUEST_TIMEOUT.as_micros())
                .and_then(|value| total_elapsed.checked_add(value)) else {
                return false;
            };
            total_elapsed = elapsed;
        }
    }
    let Some(line) = lines.next() else { return false; };
    let Some(row) = report_csv_row::<5>(line) else { return false; };
    row[0] == "TOTAL"
        && total_elapsed < timeout.as_micros()
        && parse_report_unsigned::<usize>(row[1]) == Some(total_requests)
        && row[2] == "0" && row[3] == "0"
        && parse_report_unsigned::<u128>(row[4]) == Some(total_elapsed)
        && lines.next().is_none()
}

fn release_security_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let source = match read_release_csv_report(path) {
        Ok(source) => source,
        Err(error) => return release_check("security_report", false, error),
    };
    let checks = security_checks(package);
    let ok = package_source_digest(package)
        .map(|digest| security_report_matches_checks(&source, &digest, &checks))
        .unwrap_or(false);
    release_check(
        "security_report",
        ok,
        format!("{} current security checks, complete source-bound report {ok}", checks.len()),
    )
}

fn security_report_matches_checks(source: &str, digest: &str, checks: &[SecurityCheck]) -> bool {
    if checks.is_empty() || checks.iter().any(|check| check.status == SecurityStatus::Fail) {
        return false;
    }
    let mut lines = source.lines();
    let expected_digest = format!("package_sha256={digest}");
    if lines.next() != Some(expected_digest.as_str()) {
        return false;
    }
    let captured = report_capture_time_valid(lines.next());
    captured && lines.eq(security_report_rows(checks).lines())
}

#[cfg(test)]
fn report_matches_digest(source: &str, expected: &str) -> bool {
    parse_key_value_text(source)
        .get("package_sha256")
        .is_some_and(|actual| actual == expected)
}

fn fields_match_package_digest(
    fields: &HashMap<String, String>,
    package: &PackageManifest,
) -> bool {
    let Ok(expected) = package_source_digest(package) else {
        return false;
    };
    fields
        .get("package_sha256")
        .is_some_and(|actual| actual == &expected)
}

fn release_runtime_boundary_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let fields = match read_strict_evidence_file(path) {
        Ok(fields) => fields,
        Err(error) => return release_check("runtime_boundary", false, error),
    };
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let compiler_artifact = compiler_bytecode_artifact_path();
    let compiler_artifact_digest = artifact_file_digest(&compiler_artifact);
    let host_abi_manifest = host_abi_manifest_path();
    let host_abi_manifest_digest = artifact_file_digest(&host_abi_manifest);
    let expected = [
        ("format_version", RUNTIME_BOUNDARY_VERSION.to_owned()),
        ("command_version", COMMAND_VERSION.to_owned()),
        ("package_name", package.name.as_deref().unwrap_or("objective-oxide").to_owned()),
        ("package_version", version.to_owned()),
        ("active_profile", package.active_profile.as_deref().unwrap_or("default").to_owned()),
        ("sources", package.sources.len().to_string()),
        ("harnesses", package.harnesses.len().to_string()),
        ("assets", package.assets.len().to_string()),
        ("models", package.models.len().to_string()),
        ("compiler_artifact_producer", "oox-bootstrap".to_owned()),
        ("compiler_artifact", compiler_artifact.to_string_lossy().into_owned()),
        ("compiler_artifact_sha256", compiler_artifact_digest.clone()),
        ("host_abi_manifest", host_abi_manifest.to_string_lossy().into_owned()),
        ("host_abi_manifest_sha256", host_abi_manifest_digest.clone()),
    ];
    let mut failed = expected.iter().filter_map(|(key, value)|
        (fields.get(*key) != Some(value)).then_some(*key)).collect::<Vec<_>>();
    if compiler_artifact_digest == "unavailable" { failed.push("compiler_artifact_available"); }
    if host_abi_manifest_digest == "unavailable" { failed.push("host_abi_manifest_available"); }
    if !host_abi_manifest_is_valid(&host_abi_manifest) { failed.push("host_abi_manifest_valid"); }
    if !fields_match_package_digest(&fields, package) { failed.push("package_sha256"); }
    let ok = failed.is_empty();
    let detail = if ok {
        format!("{} fields checked", path.display())
    } else {
        format!("{} mismatched or invalid fields: {}", path.display(), failed.join(", "))
    };
    release_check(
        "runtime_boundary",
        ok,
        detail,
    )
}

fn installed_command_matches_host(command: &Path, host: &Path) -> bool {
    let host_digest = artifact_file_digest(host);
    host_digest != "unavailable" && artifact_file_digest(command) == host_digest
}

fn installed_launcher_matches_generated(path: &Path) -> bool {
    let expected = install_launcher_body("../lib/oox-command");
    read_bounded_evidence_file(path, expected.len() as u64)
        .is_ok_and(|actual| actual == expected)
}

fn installed_layout_matches_package(package: &PackageManifest, fields: &HashMap<String, String>) -> bool {
    let root = package_install_root(package);
    let bundle = root.join("package");
    [
        ("install_root", root.clone()),
        ("launcher", root.join("bin/oox")),
        ("command", root.join("lib/oox-command")),
        ("bundle_root", bundle.clone()),
        ("bundle_manifest", bundle.join("oox.pkg")),
        ("compiler_artifact", bundle.join(compiler_bytecode_artifact_path())),
        ("host_abi_manifest", bundle.join(host_abi_manifest_path())),
    ].iter().all(|(key, path)| fields.get(*key).is_some_and(|value| value == path.to_string_lossy().as_ref()))
}

fn installed_record_metadata_failures(package: &PackageManifest, fields: &HashMap<String, String>) -> Vec<&'static str> {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let expected = [
        ("name", name.to_owned()),
        ("version", version.to_owned()),
        ("command_version", COMMAND_VERSION.to_owned()),
        ("status", "installed".to_owned()),
        ("sources", package.sources.len().to_string()),
        ("harnesses", package.harnesses.len().to_string()),
        ("assets", package.assets.len().to_string()),
        ("models", package.models.len().to_string()),
        ("runtime_boundary", runtime_boundary_path(name, version).to_string_lossy().into_owned()),
        ("release_manifest", release_manifest_path(name, version).to_string_lossy().into_owned()),
        ("security_report", format!("build/security/{name}-{version}.security")),
        ("bench_report", format!("build/bench/{name}-{version}.bench.csv")),
        ("load_report", format!("build/load/{name}-{version}.load.csv")),
    ];
    expected.iter().filter_map(|(key, value)| (fields.get(*key) != Some(value)).then_some(*key)).collect()
}

fn release_install_manifest_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let fields = match read_strict_evidence_file(path) {
        Ok(fields) => fields,
        Err(error) => return release_check("install_manifest", false, error),
    };
    let install_layout_matches = installed_layout_matches_package(package, &fields);
    // Validate manifest-selected paths before opening any installed artifact.
    if !install_layout_matches {
        return release_check(
            "install_manifest",
            false,
            "install_layout=false: manifest paths must match the expected package layout".into(),
        );
    }
    let metadata_failures = installed_record_metadata_failures(package, &fields);
    let metadata_valid = metadata_failures.is_empty();
    let launcher_exists = fields
        .get("launcher")
        .is_some_and(|value| Path::new(value).exists());
    let command_exists = fields
        .get("command")
        .is_some_and(|value| Path::new(value).exists());
    let launcher_digest_matches = fields.get("launcher").is_some_and(|launcher| {
        recorded_artifact_digest_matches(Path::new(launcher), fields.get("launcher_sha256").map(String::as_str))
    });
    let launcher_contents_match = fields.get("launcher").is_some_and(|launcher| {
        installed_launcher_matches_generated(Path::new(launcher))
    });
    let command_digest_matches = fields.get("command").is_some_and(|command| {
        recorded_artifact_digest_matches(Path::new(command), fields.get("command_sha256").map(String::as_str))
    });
    let command_matches_active_host = fields.get("command").is_some_and(|command| {
        env::current_exe().is_ok_and(|host| installed_command_matches_host(Path::new(command), &host))
    });
    let bundle_manifest_exists = fields
        .get("bundle_manifest")
        .is_some_and(|value| Path::new(value).exists());
    let compiler_artifact_exists = fields
        .get("compiler_artifact")
        .is_some_and(|value| Path::new(value).exists());
    let compiler_artifact_digest_matches =
        fields.get("compiler_artifact").is_some_and(|artifact| {
            recorded_artifact_digest_matches(Path::new(artifact), fields.get("compiler_artifact_sha256").map(String::as_str))
        });
    let bundled_host_abi_valid = fields.get("host_abi_manifest").is_some_and(|manifest| {
        let path = Path::new(manifest);
        host_abi_manifest_is_valid(path)
            && recorded_artifact_digest_matches(path, fields.get("host_abi_manifest_sha256").map(String::as_str))
    });
    let bundled_assets_present = fields.get("bundle_root").is_some_and(|bundle_root| {
        package
            .assets
            .iter()
            .all(|asset| Path::new(bundle_root).join(asset).is_file())
    });
    let bundled_runtime_support_matches = fields.get("bundle_root").is_some_and(|bundle_root| {
        package_runtime_support_matches(package, Path::new("."), Path::new(bundle_root))
    });
    let bundled_package_matches = fields.get("bundle_root").is_some_and(|bundle_root| {
        package_bundle_matches(package, Path::new("."), Path::new(bundle_root))
    });
    let ok = metadata_valid
        && fields_match_package_digest(&fields, package)
        && launcher_exists
        && install_layout_matches
        && command_exists
        && launcher_digest_matches
        && launcher_contents_match
        && command_digest_matches
        && command_matches_active_host
        && bundle_manifest_exists
        && compiler_artifact_exists
        && compiler_artifact_digest_matches
        && bundled_host_abi_valid
        && bundled_assets_present
        && bundled_runtime_support_matches
        && bundled_package_matches;
    release_check(
        "install_manifest",
        ok,
        format!(
            "install_layout={install_layout_matches}, launcher_exists={launcher_exists}, command_exists={command_exists}, launcher_digest={launcher_digest_matches}, launcher_contents={launcher_contents_match}, command_digest={command_digest_matches}, active_host={command_matches_active_host}, bundle_manifest={bundle_manifest_exists}, compiler_artifact={compiler_artifact_exists}, compiler_artifact_digest={compiler_artifact_digest_matches}, host_abi_manifest={bundled_host_abi_valid}, bundled_assets={bundled_assets_present}, runtime_support={bundled_runtime_support_matches}, package_contents={bundled_package_matches}, metadata_valid={metadata_valid}, metadata_fields={}",
            metadata_failures.join(",")
        ),
    )
}

fn release_lsp_info_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let body = match read_bounded_evidence_file(path, RELEASE_EDITOR_METADATA_MAX_BYTES) {
        Ok(body) => body,
        Err(error) => return release_check("lsp_info", false, error),
    };
    let ok = package_source_digest(package)
        .map(|digest| lsp_info_matches_package(&body, package, &digest))
        .unwrap_or(false);
    release_check(
        "lsp_info",
        ok,
        if ok {
            format!("{} matches package editor metadata", path.display())
        } else {
            format!("{} does not match current package editor metadata", path.display())
        },
    )
}

fn release_symbol_index_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let body = match read_bounded_evidence_file(path, RELEASE_EDITOR_METADATA_MAX_BYTES) {
        Ok(body) => body,
        Err(error) => return release_check("symbol_index", false, error),
    };
    let ok = symbol_index_body(package).is_ok_and(|expected| {
        match (
            objective_oxide::evidence_json::parse(&body),
            serde_json::from_str::<serde_json::Value>(&expected),
        ) {
            (Ok(actual), Ok(expected)) => actual == expected,
            _ => false,
        }
    });
    release_check(
        "symbol_index",
        ok,
        if ok {
            format!("{} matches current package symbols", path.display())
        } else {
            format!("{} does not match current package symbols", path.display())
        },
    )
}

const STAGING_EVIDENCE_REQUIREMENTS: [(&str, &str); 5] = [
    ("payment_sandbox", "payment-sandbox.evidence"),
    ("postgres_commerce", "postgres-commerce.evidence"),
    ("recovery", "recovery.evidence"),
    ("load", "load.evidence"),
    ("operations", "operations.evidence"),
];

const STAGING_EVIDENCE_GATE_FIELDS: [(&str, &[&str]); 5] = [
    (
        "payment_sandbox",
        &[
            "provider",
            "checkout_redirect_origin",
            "paid_webhook_event_id",
            "replay_status",
            "refund_event_id",
        ],
    ),
    (
        "postgres_commerce",
        &[
            "database",
            "migration_version",
            "stock_rollback",
            "concurrent_orders",
            "final_inventory",
        ],
    ),
    (
        "recovery",
        &[
            "job_id",
            "restarted_at",
            "cancellation_status",
            "reservation_release",
        ],
    ),
    (
        "load",
        &[
            "duration_seconds",
            "requests_total",
            "failures_total",
            "p95_ms",
            "resource_report",
        ],
    ),
    (
        "operations",
        &[
            "secrets_provider",
            "tls_termination",
            "backup_restore",
            "alert_delivery",
            "rollback",
        ],
    ),
];

// Keep untrusted paths and diagnostics inside one record value or audit line.
fn staging_summary_value(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        if character == '\\' {
            escaped.push_str("\\\\");
        } else if character.is_control() || matches!(character, '\u{2028}' | '\u{2029}') {
            escaped.extend(character.escape_unicode());
        } else {
            escaped.push(character);
        }
    }
    escaped
}

fn staging_audit_package(package: &PackageManifest, evidence_dir: &Path) {
    let package_digest = package_source_digest(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    let checks = staging_evidence_checks(evidence_dir, &package_digest);
    let failures = checks.iter().filter(|check| !check.ok).count();
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let out_dir = Path::new("build/staging");
    if let Err(error) = fs::create_dir_all(out_dir) {
        eprintln!("failed to create {}: {error}", out_dir.display());
        process::exit(1);
    }

    let output = out_dir.join(format!("{name}-{version}.staging"));
    let mut body = format!(
        "format_version=1\ncommand_version={COMMAND_VERSION}\npackage_name={}\npackage_version={}\npackage_sha256={package_digest}\nevidence_directory={}\n",
        staging_summary_value(name),
        staging_summary_value(version),
        staging_summary_value(&evidence_dir.display().to_string()),
    );
    for check in &checks {
        let status = if check.ok { "passed" } else { "failed" };
        body.push_str(&format!(
            "{}.status={status}\n{}.detail={}\n",
            check.id,
            check.id,
            staging_summary_value(&check.detail)
        ));
    }
    body.push_str(&format!(
        "status={}\n",
        if failures == 0 { "passed" } else { "failed" }
    ));

    if let Err(error) = report_output::write_atomic(&output, body.as_bytes()) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }

    for check in &checks {
        let status = if check.ok { "pass" } else { "fail" };
        println!("staging-audit {status}: {}: {}", check.id, staging_summary_value(&check.detail));
    }
    if failures > 0 {
        eprintln!(
            "staging audit incomplete: {failures} required evidence files failed validation, report {}",
            output.display()
        );
        process::exit(1);
    }
    println!(
        "staging audit complete: proof recorded in {}",
        output.display()
    );
}

fn staging_evidence_checks(evidence_dir: &Path, package_digest: &str) -> Vec<ReleaseAuditCheck> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|time| time.as_secs());
    staging_evidence_checks_at(evidence_dir, package_digest, now)
}

fn staging_evidence_checks_at(evidence_dir: &Path, package_digest: &str, latest_unix_seconds: Option<u64>) -> Vec<ReleaseAuditCheck> {
    let mut origins = HashSet::new();
    let mut checks = STAGING_EVIDENCE_REQUIREMENTS
        .iter()
        .map(|(id, file_name)| {
            let path = evidence_dir.join(file_name);
            let text = match read_bounded_evidence_file(&path, STAGING_EVIDENCE_MAX_BYTES) {
                Ok(text) => text,
                Err(error) => return release_check(*id, false, error),
            };
            if text.is_empty() {
                return release_check(*id, false, format!("{} is empty", path.display()));
            }
            let fields = match parse_evidence_record(&text) {
                Ok(fields) => fields,
                Err(error) => return release_check(*id, false, format!("{}: {error}", path.display())),
            };
            let missing_gate_fields = staging_evidence_missing_gate_fields(id, &fields);
            let load_metrics_valid = *id != "load" || staging_load_metrics_valid(&fields);
            let payment_origin_valid = *id != "payment_sandbox" || fields
                .get("checkout_redirect_origin").is_some_and(|value| is_valid_https_origin(value));
            let capture_time_valid = fields.get("captured_at")
                .is_some_and(|value| staging_capture_time_valid_at(value, latest_unix_seconds));
            let recovery_timeline_valid = *id != "recovery" || staging_recovery_timeline_valid(&fields);
            let origin = fields.get("target").and_then(|value| staging_target_origin(value));
            if let Some(origin) = &origin {
                origins.insert(origin.clone());
            }
            let valid = fields.get("gate").map(String::as_str) == Some(*id)
                && fields.get("status").map(String::as_str) == Some("passed")
                && origin.is_some()
                && capture_time_valid
                && fields
                    .get("evidence")
                    .is_some_and(|value| !value.trim().is_empty())
                && fields.get("package_sha256").map(String::as_str) == Some(package_digest)
                && missing_gate_fields.is_empty()
                && load_metrics_valid
                && payment_origin_valid
                && recovery_timeline_valid;
            let digest = hex_digest(text.as_bytes());
            let missing_detail = if missing_gate_fields.is_empty() {
                String::new()
            } else {
                format!(" missing={}", missing_gate_fields.join(","))
            };
            release_check(
                *id,
                valid,
                format!(
                    "{} status={} sha256={digest}{missing_detail}{}{}{}{}",
                    path.display(),
                    fields
                        .get("status")
                        .map(String::as_str)
                        .unwrap_or("<missing>"),
                    if load_metrics_valid { "" } else { " invalid_load_metrics" },
                    if capture_time_valid { "" } else { " invalid_capture_time" },
                    if payment_origin_valid { "" } else { " invalid_payment_origin" },
                    if recovery_timeline_valid { "" } else { " invalid_recovery_timeline" }
                ),
            )
        })
        .collect::<Vec<_>>();
    if origins.len() > 1 {
        for check in &mut checks {
            check.ok = false;
            check.detail.push_str(" inconsistent_staging_origins");
        }
    }
    checks
}

fn staging_recovery_timeline_valid(fields: &HashMap<String, String>) -> bool {
    match (fields.get("restarted_at"), fields.get("captured_at")) {
        (Some(restart), Some(capture)) if valid_evidence_timestamp(restart) && valid_evidence_timestamp(capture) => {
            // Canonical fixed-width UTC timestamps sort in chronological order.
            restart <= capture
        }
        _ => false,
    }
}

fn staging_evidence_missing_gate_fields(
    id: &str,
    fields: &HashMap<String, String>,
) -> Vec<&'static str> {
    STAGING_EVIDENCE_GATE_FIELDS
        .iter()
        .find(|(gate, _)| *gate == id)
        .map(|(_, required)| {
            required
                .iter()
                .copied()
                .filter(|field| {
                    !fields
                        .get(*field)
                        .is_some_and(|value| !value.trim().is_empty())
                })
                .collect()
        })
        .unwrap_or_default()
}

fn staging_load_metrics_valid(fields: &HashMap<String, String>) -> bool {
    let count = |key: &str| {
        fields.get(key).and_then(|value| {
            if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            value.parse::<u64>().ok()
        })
    };
    let measurement = |key: &str| {
        fields.get(key).and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite())
    };
    count("requests_total").is_some_and(|value| value > 0)
        && count("failures_total") == Some(0)
        && measurement("duration_seconds").is_some_and(|value| value > 0.0)
        && measurement("p95_ms").is_some_and(|value| value >= 0.0)
}

fn parse_evidence_record(source: &str) -> Result<HashMap<String, String>, String> {
    parse_unique_key_value_record(source, false)
}

fn parse_unique_key_value_record(source: &str, dotted_keys: bool) -> Result<HashMap<String, String>, String> {
    let mut fields = HashMap::new();
    for (index, line) in source.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let invalid = || format!("invalid key-value evidence at line {}", index + 1);
        let (key, value) = line.split_once('=').ok_or_else(invalid)?;
        if key.is_empty()
            || !key.as_bytes()[0].is_ascii_lowercase()
            || !key.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || (dotted_keys && byte == b'.'))
            || value.chars().any(char::is_control)
        {
            return Err(invalid());
        }
        if fields.insert(key.to_string(), value.to_string()).is_some() {
            return Err(format!("duplicate evidence field at line {}", index + 1));
        }
    }
    Ok(fields)
}

fn valid_evidence_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    let shape = bytes.len() == 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[19] == b'Z'
        && [0usize, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
            .iter()
            .all(|index| bytes[*index].is_ascii_digit());
    if !shape {
        return false;
    }
    let year = value[0..4].parse::<u32>().unwrap();
    let month = value[5..7].parse::<u32>().unwrap();
    let day = value[8..10].parse::<u32>().unwrap();
    let hour = value[11..13].parse::<u32>().unwrap();
    let minute = value[14..16].parse::<u32>().unwrap();
    let second = value[17..19].parse::<u32>().unwrap();
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => return false,
    };
    year > 0 && day > 0 && day <= days && hour < 24 && minute < 60 && second < 60
}

fn staging_capture_time_valid_at(value: &str, latest_unix_seconds: Option<u64>) -> bool {
    if !valid_evidence_timestamp(value) {
        return false;
    }
    let Some(latest) = latest_unix_seconds else { return false; };
    let year = value[0..4].parse::<u64>().unwrap();
    let month = value[5..7].parse::<usize>().unwrap();
    let day = value[8..10].parse::<u64>().unwrap();
    let hour = value[11..13].parse::<u64>().unwrap();
    let minute = value[14..16].parse::<u64>().unwrap();
    let second = value[17..19].parse::<u64>().unwrap();
    // Gregorian days since 0001-01-01 keep pre-Unix dates unsigned as well.
    let previous_year = year - 1;
    let mut days = 365 * previous_year + previous_year / 4 - previous_year / 100 + previous_year / 400;
    let month_days = [31u64, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    days += month_days[..month - 1].iter().sum::<u64>() + day - 1;
    if month > 2 && year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) {
        days += 1;
    }
    let captured = days * 86_400 + hour * 3600 + minute * 60 + second;
    latest.checked_add(62_135_596_800).is_some_and(|latest| captured <= latest)
}

fn staging_target_origin(value: &str) -> Option<(String, u16)> {
    let uri = objective_oxide::https_configuration::parse_target(value)?;
    let authority = uri.authority()?;
    Some((authority.host().to_ascii_lowercase(), authority.port_u16().unwrap_or(443)))
}

fn package_source_digest(package: &PackageManifest) -> Result<String, String> {
    package_source_digest_in_root(package, Path::new("."))
}

fn package_runtime_support_paths(package: &PackageManifest) -> Vec<String> {
    if package.models.iter().any(|(_, dependency)| dependency.starts_with("diffusion://onnx/")) {
        vec!["scripts/oox_onnx_image.py".to_string()]
    } else {
        Vec::new()
    }
}

fn package_runtime_support_matches(package: &PackageManifest, source: &Path, bundle: &Path) -> bool {
    package_runtime_support_paths(package).iter().all(|path|
        regular_files_match(&source.join(path), &bundle.join(path)))
}

fn package_source_digest_in_root(package: &PackageManifest, root: &Path) -> Result<String, String> {
    let mut sources = package.sources.clone();
    sources.extend(package_runtime_support_paths(package));
    for source in package.typecheck_sets.iter().flatten() {
        if !sources.contains(source) {
            sources.push(source.clone());
        }
    }
    for harness in &package.harnesses {
        if !sources.contains(harness) {
            sources.push(harness.clone());
        }
    }
    for asset in &package.assets {
        if !sources.contains(asset) {
            sources.push(asset.clone());
        }
    }
    if let Some(harness) = &package.serve_harness {
        if !sources.contains(harness) {
            sources.push(harness.clone());
        }
    }
    sources.sort();
    let mut hasher = Sha256::new();
    hasher.update(b"objective-oxide-package-source-digest-v1\n");
    for source in sources {
        let path = root.join(&source);
        hasher.update(source.as_bytes());
        hasher.update([0]);
        update_package_digest_file(&mut hasher, &path)?;
        hasher.update([0]);
    }
    let manifest_path = root.join("oox.pkg");
    hasher.update(b"oox.pkg\0");
    update_package_digest_file(&mut hasher, &manifest_path)?;
    let host_abi_path = root.join(HOST_ABI_MANIFEST_RELATIVE_PATH);
    hasher.update(HOST_ABI_MANIFEST_RELATIVE_PATH.as_bytes());
    hasher.update([0]);
    update_package_digest_file(&mut hasher, &host_abi_path)?;
    Ok(hex_digest(&hasher.finalize()))
}

fn update_package_digest_file(hasher: &mut Sha256, path: &Path) -> Result<(), String> {
    open_regular_evidence_file(path)
        .and_then(|(mut file, _)| update_digest_reader(&mut file, hasher))
        .map_err(|error| format!("{}: {error}", path.display()))
}

fn package_bundle_matches(package: &PackageManifest, source: &Path, bundle: &Path) -> bool {
    let Ok(expected) = package_source_digest_in_root(package, source) else {
        return false;
    };
    if package_source_digest_in_root(package, bundle).ok().as_ref() != Some(&expected) {
        return false;
    }
    package.sources.iter().all(|path| {
        let artifact = Path::new("build/bytecode").join(bytecode_output_name(path));
        regular_files_match(&source.join(&artifact), &bundle.join(&artifact))
    })
}

fn regular_files_match(left: &Path, right: &Path) -> bool {
    let compare = || -> io::Result<bool> {
        let (left, _) = open_regular_evidence_file(left)?;
        let (right, _) = open_regular_evidence_file(right)?;
        artifact_readers_match(left, right)
    };
    compare().unwrap_or(false)
}

fn read_comparison_chunk(reader: &mut impl Read, buffer: &mut [u8]) -> io::Result<usize> {
    let mut count = 0;
    while count < buffer.len() {
        match reader.read(&mut buffer[count..]) {
            Ok(0) => break,
            Ok(read) => count += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(count)
}

fn artifact_readers_match(mut left: impl Read, mut right: impl Read) -> io::Result<bool> {
    let mut left_buffer = [0u8; 64 * 1024];
    let mut right_buffer = [0u8; 64 * 1024];
    loop {
        let left_count = read_comparison_chunk(&mut left, &mut left_buffer)?;
        let right_count = read_comparison_chunk(&mut right, &mut right_buffer)?;
        if left_count != right_count || left_buffer[..left_count] != right_buffer[..right_count] {
            return Ok(false);
        }
        if left_count == 0 {
            return Ok(true);
        }
    }
}

fn hex_digest(value: &[u8]) -> String {
    let digest = Sha256::digest(value);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn read_strict_evidence_file(path: &Path) -> Result<HashMap<String, String>, String> {
    let source = read_bounded_evidence_file(path, RELEASE_RECORD_MAX_BYTES)?;
    parse_evidence_record(&source).map_err(|error| format!("{}: {error}", path.display()))
}

fn read_host_abi_file(path: &Path) -> Result<HashMap<String, String>, String> {
    let source = read_bounded_evidence_file(path, HOST_ABI_MAX_BYTES)?;
    parse_unique_key_value_record(&source, true).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
fn parse_key_value_text(source: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    for line in source.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        fields.insert(key.to_string(), value.to_string());
    }
    fields
}

fn release_check(id: &'static str, ok: bool, detail: String) -> ReleaseAuditCheck {
    ReleaseAuditCheck { id, ok, detail }
}

fn parse_load_paths(value: &str) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    for path in value.split(',').map(str::trim).filter(|path| !path.is_empty()) {
        if paths.len() == LOAD_MAX_PATHS {
            return Err(format!("load.paths exceeds {LOAD_MAX_PATHS} paths"));
        }
        let length = path.len().checked_add(usize::from(!path.starts_with('/')));
        if !length.is_some_and(|length| length <= LOAD_MAX_PATH_BYTES) {
            return Err(format!("load request path exceeds {LOAD_MAX_PATH_BYTES} bytes"));
        }
        let path = if path.starts_with('/') { path.to_string() } else { format!("/{path}") };
        if !valid_load_request_path(&path) {
            return Err("invalid load request path".into());
        }
        paths.push(path);
    }
    Ok(paths)
}

fn load_test_schedule(options: &RuntimeOptions) -> Result<(Vec<String>, usize), String> {
    let mut paths = match options.settings.get("load.paths") {
        Some(value) => parse_load_paths(value)?,
        None => Vec::new(),
    };
    if paths.is_empty() { paths.push("/health".into()); }
    let requests = match options.settings.get("load.requests") {
        Some(value) => value.bytes().all(|byte| byte.is_ascii_digit())
            .then(|| value.parse::<usize>().ok()).flatten()
            .filter(|count| (1..=LOAD_MAX_TOTAL_REQUESTS).contains(count))
            .ok_or_else(|| format!("load.requests must be unsigned decimal in 1..={LOAD_MAX_TOTAL_REQUESTS}"))?,
        None => 10,
    };
    if !paths.len().checked_mul(requests).is_some_and(|count| count <= LOAD_MAX_TOTAL_REQUESTS) {
        return Err(format!("load schedule exceeds {LOAD_MAX_TOTAL_REQUESTS} total requests"));
    }
    // Reserve headers/TOTAL plus worst-case numeric cells and delimiters, so
    // a successful producer cannot outgrow the audit reader's report budget.
    let estimated_bytes = paths.iter().try_fold(LOAD_REPORT_FIXED_BYTES, |total, path| {
        path.len().checked_add(LOAD_REPORT_ROW_OVERHEAD_BYTES)
            .and_then(|row| row.checked_mul(requests)).and_then(|rows| total.checked_add(rows))
    });
    if !estimated_bytes.is_some_and(|bytes| bytes as u128 <= RELEASE_CSV_REPORT_MAX_BYTES as u128) {
        return Err(format!("load schedule exceeds {RELEASE_CSV_REPORT_MAX_BYTES} estimated report bytes"));
    }
    Ok((paths, requests))
}

fn valid_load_request_path(path: &str) -> bool {
    path.starts_with('/') && path.len() <= LOAD_MAX_PATH_BYTES
        && !path.bytes().any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control() || byte == b'#')
}

fn load_test_timeout(options: &RuntimeOptions) -> Result<Duration, String> {
    let milliseconds = match options.settings.get("load.timeout_ms") {
        None => LOAD_DEFAULT_TIMEOUT_MS,
        Some(value) => value.bytes().all(|byte| byte.is_ascii_digit())
            .then(|| value.parse::<u64>().ok()).flatten()
            .filter(|value| (1..=LOAD_MAX_TIMEOUT_MS).contains(value))
            .ok_or_else(|| format!("load.timeout_ms must be unsigned decimal in 1..={LOAD_MAX_TIMEOUT_MS}"))?,
    };
    Ok(Duration::from_millis(milliseconds))
}

fn load_request_budget(timeout: Duration, elapsed: Duration) -> Option<Duration> {
    timeout.checked_sub(elapsed).filter(|remaining| !remaining.is_zero())
        .map(|remaining| remaining.min(LOAD_REQUEST_TIMEOUT))
}

fn load_test_target(options: &RuntimeOptions) -> Result<LoadTarget, String> {
    parse_load_target(options.settings.get("load.target").map(String::as_str).unwrap_or("http://127.0.0.1:3000"))
}

fn parse_load_target(target: &str) -> Result<LoadTarget, String> {
    let parse = || -> Option<LoadTarget> {
        if target.contains(['#', '\\']) || target.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
            return None;
        }
        let address = if target.contains("://") { target.to_owned() } else { format!("http://{target}") };
        let uri = address.parse::<ureq::http::Uri>().ok()?;
        if !uri.scheme_str()?.eq_ignore_ascii_case("http") || uri.query().is_some()
            || !matches!(uri.path(), "" | "/") {
            return None;
        }
        let authority = uri.authority()?;
        if authority.as_str().contains('@') { return None; }
        let port = authority.port()?;
        if !port.as_str().bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        let port = port.as_u16();
        if port == 0 { return None; }
        let raw_host = authority.host();
        let host = if let Some(inner) = raw_host.strip_prefix('[').and_then(|value| value.strip_suffix(']')) {
            inner.parse::<std::net::Ipv6Addr>().ok()?;
            inner.to_owned()
        } else {
            if raw_host.contains(':') { return None; }
            raw_host.to_owned()
        };
        load_http_host(&host)?;
        Some(LoadTarget { host, port })
    };
    parse().ok_or_else(|| "load.target must be an HTTP origin with an explicit port in 1..=65535".into())
}

fn load_http_host(host: &str) -> Option<String> {
    if host.parse::<std::net::Ipv6Addr>().is_ok() {
        Some(format!("[{host}]"))
    } else if !host.is_empty() && host.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-._".contains(&byte)) {
        Some(host.to_owned())
    } else {
        None
    }
}

fn load_test_get(host: &str, port: u16, path: &str, timeout: Duration) -> Result<LoadResult, String> {
    load_test_get_with_limits(host, port, path, LOAD_MAX_RESPONSE_BYTES, timeout)
}

fn load_test_get_with_limits(host: &str, port: u16, path: &str, max_bytes: u64, timeout: Duration) -> Result<LoadResult, String> {
    let started = Instant::now();
    let host = load_http_host(host).ok_or("invalid load target host")?;
    if !valid_load_request_path(path) {
        return Err("invalid load request path".into());
    }
    let agent = http_deadline::agent(ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .max_redirects(0)
        .proxy(None)
        .build());
    let mut response = agent.get(format!("http://{host}:{port}{path}"))
        .header("Connection", "close").call()
        .map_err(|error| format!("load request failed: {error}"))?;
    let status = response.status().as_u16();
    let probe_limit = max_bytes.checked_add(1).ok_or("invalid load response limit")?;
    let mut reader = response.body_mut().with_config().limit(probe_limit).reader();
    let bytes = load_body_byte_count(&mut reader, max_bytes)?;
    load_result_with_limits(status, bytes, max_bytes, started.elapsed(), timeout)
}

fn load_body_byte_count(reader: &mut impl Read, max_bytes: u64) -> Result<usize, String> {
    let probe_limit = max_bytes.checked_add(1).ok_or("invalid load response limit")?;
    let mut limited = reader.take(probe_limit);
    let mut buffer = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let count = match limited.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(format!("failed to read load response: {error}")),
        };
        total = total.checked_add(count as u64).ok_or("load response length overflow")?;
        if total > max_bytes {
            return Err(format!("load response exceeds {max_bytes} byte limit"));
        }
    }
    usize::try_from(total).map_err(|_| "load response length exceeds host size".into())
}

fn load_result_with_limits(status: u16, bytes: usize, max_bytes: u64, elapsed: Duration, timeout: Duration) -> Result<LoadResult, String> {
    if elapsed >= timeout {
        return Err("load request exceeded whole-request deadline".into());
    }
    if bytes as u64 > max_bytes {
        return Err(format!("load response exceeds {max_bytes} byte limit"));
    }
    Ok(LoadResult { status, bytes })
}

fn bytecode_summary_or_exit(path: &str) -> String {
    if path == COMPILER_SOURCE {
        return bootstrap_bytecode_or_exit(path);
    }
    let source = fs::read_to_string(path).unwrap_or_else(|error| {
        eprintln!("{path}: {error}");
        process::exit(1);
    });
    objective_oxide::compiler_bytecode_for_host(&source).unwrap_or_else(|message| {
        eprintln!("{path}: {message}");
        process::exit(1);
    })
}

fn ir_output_name(source: &str) -> PathBuf {
    PathBuf::from(format!("{}.ir", artifact_source_name(source)))
}

fn bytecode_output_name(source: &str) -> PathBuf {
    PathBuf::from(format!("{}.ooxbc", artifact_source_name(source)))
}

fn artifact_source_name(source: &str) -> String {
    // Keep the compiler artifact's published path stable while giving every
    // other source a collision-free artifact name.
    if source == COMPILER_SOURCE {
        return "ooxc.oox".to_string();
    }
    let normalized = source.replace(['/', '\\'], "__");
    if normalized.is_empty() {
        "source.oox".to_string()
    } else {
        normalized
    }
}

fn compiler_bytecode_artifact_path() -> PathBuf {
    Path::new("build/bytecode").join(bytecode_output_name(COMPILER_SOURCE))
}

enum HarnessSuite {
    Standalone,
    PackageTest,
    Release,
}

fn run_harnesses_or_exit(harnesses: &[String], suite: HarnessSuite) {
    if harnesses.is_empty() {
        eprintln!("oox.pkg: no harnesses");
        process::exit(1);
    }

    // Keep test seeds out of the package outputs. Install uses the published
    // compiler's presence to decide whether it needs to build the package.
    let published = compiler_bytecode_artifact_path();
    let use_seed = match suite {
        HarnessSuite::PackageTest => true,
        HarnessSuite::Release => false,
        HarnessSuite::Standalone => matches!(
            fs::symlink_metadata(&published),
            Err(error) if error.kind() == io::ErrorKind::NotFound
        ),
    };
    let mut seed = None;
    let mut passed = 0;
    let mut failed = 0;
    for path in harnesses {
        println!("HARNESS {path}");
        let report = run_harness_with_setup(path, |context| {
            if !use_seed {
                return;
            }
            for key in ["compiler.child.artifact", "compiler.lexer.artifact"] {
                if let Some(value) = context.settings.get_mut(key)
                    && Path::new(value) == published
                {
                    let (path, _) = seed.get_or_insert_with(prepare_test_compiler);
                    *value = path.clone();
                }
            }
        });
        match report {
            Ok(report) => {
                passed += report.passed;
                failed += report.failed;
            }
            Err(error) => {
                eprintln!("{path}: {error}");
                process::exit(1);
            }
        }
    }
    let label = match suite {
        HarnessSuite::Standalone => "harness suite",
        HarnessSuite::PackageTest | HarnessSuite::Release => "test",
    };
    println!("{label} complete: {passed} passed, {failed} failed");
    if failed > 0 {
        process::exit(1);
    }

    if !matches!(suite, HarnessSuite::Standalone) {
        let bytecode = seed
            .map(|(_, bytecode)| bytecode)
            .unwrap_or_else(|| bootstrap_bytecode_or_exit(COMPILER_SOURCE));
        run_bootstrap_bytecode(COMPILER_SOURCE, &bytecode, RuntimeOptions::default());
    }
}

fn prepare_test_compiler() -> (String, String) {
    let bytecode = bootstrap_bytecode_or_exit(COMPILER_SOURCE);
    let dir = Path::new("build/test");
    let path = dir.join(bytecode_output_name(COMPILER_SOURCE));
    if let Err(error) = fs::create_dir_all(dir)
        .and_then(|()| report_output::write_atomic(&path, bytecode.as_bytes()))
    {
        eprintln!("failed to write {}: {error}", path.display());
        process::exit(1);
    }
    (path.to_string_lossy().into_owned(), bytecode)
}

fn typecheck_package(package: &PackageManifest) {
    if package.sources.is_empty() {
        eprintln!("oox.pkg: no source files");
        process::exit(1);
    }

    for source in &package.sources {
        let summary = typecheck_import_entry(source, &package.sources).unwrap_or_else(|message| {
            eprintln!("{message}");
            process::exit(1);
        });
        println!("typecheck {source}: {summary}");
    }

    for sources in &package.typecheck_sets {
        typecheck_source_set(sources);
    }

    typecheck_package_core_sources(package);

    let symbol_summary = validate_package_symbols(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    println!("{symbol_summary}");

    println!(
        "typecheck complete: {} source files, {} linked sets",
        package.sources.len(),
        package.typecheck_sets.len()
    );
}

fn typecheck_source_set(paths: &[String]) {
    let owned_sources = collect_import_graphs(paths, paths).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    let borrowed_sources = owned_sources
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect::<Vec<_>>();
    let summary = objective_oxide::compiler_typecheck_sources_for_host(&borrowed_sources)
        .unwrap_or_else(|message| {
            eprintln!("{message}");
            process::exit(1);
        });
    println!("typecheck set: {summary}");
}

fn typecheck_import_entry(entry_path: &str, allowed_paths: &[String]) -> Result<String, String> {
    let entries = vec![entry_path.to_string()];
    let owned_sources = collect_import_graphs(&entries, allowed_paths)?;
    let entry = fs::canonicalize(entry_path)
        .map_err(|error| format!("{entry_path}: {error}"))?
        .to_string_lossy()
        .to_string();
    let borrowed_sources = owned_sources
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect::<Vec<_>>();
    objective_oxide::compiler_typecheck_import_graph_for_host(&borrowed_sources, &entry)
}

fn collect_import_graphs(
    entries: &[String],
    allowed_paths: &[String],
) -> Result<Vec<(String, String)>, String> {
    let mut allowed = HashMap::new();
    let mut paths = Vec::new();
    for path in allowed_paths {
        let canonical = fs::canonicalize(path).map_err(|error| format!("{path}: {error}"))?;
        if !allowed.contains_key(&canonical) {
            allowed.insert(canonical.clone(), paths.len());
            paths.push(canonical);
        }
    }
    let mut controller = objective_oxide::runtime::ImportGraphController::new_forest(
        entries,
        paths.len(),
        HOST_IMPORT_MAX_DEPTH,
        HOST_ANALYSIS_MAX_FILES,
        HOST_ANALYSIS_SOURCE_MAX_BYTES as usize,
        HOST_ANALYSIS_MAX_SOURCE_BYTES as usize,
    )?;
    let mut loaded = HashMap::new();
    let mut sources = Vec::new();
    let mut entry_context = String::new();
    let mut import_context = (String::new(), String::new());
    let mut observation = controller.current()?;
    loop {
        let action = observation["action"]
            .as_str()
            .ok_or("invalid package import action")?;
        if action == "done" {
            return Ok(sources);
        }
        if action == "entry" {
            let entry = observation["requested"]
                .as_str()
                .ok_or("invalid package import entry")?;
            entry_context = entry.to_owned();
            let canonical = fs::canonicalize(entry).map_err(|error| format!("{entry}: {error}"))?;
            let identity = allowed
                .get(&canonical)
                .map_or_else(|| "-1".into(), usize::to_string);
            observation = controller.advance("entry", &identity, 0, &[])?;
            continue;
        }
        let message = observation["error"]
            .as_str()
            .ok_or("invalid package import diagnostic")?;
        if action == "failed" {
            match observation["reason"]
                .as_str()
                .ok_or("invalid package import refusal")?
            {
                "entry-boundary" => return Err(format!("{entry_context}: {message}")),
                "import-boundary" => {
                    return Err(format!(
                        "{}: import `{}` {message}",
                        import_context.0, import_context.1
                    ));
                }
                "count" => return Err(message.to_owned()),
                _ => {}
            }
        }
        let identity = observation["identity"]
            .as_str()
            .ok_or("invalid package import identity")?;
        let index = identity
            .parse::<usize>()
            .map_err(|_| "invalid package import identity")?;
        let path = paths.get(index).ok_or("unknown package import identity")?;
        match action {
            "load" => {
                let remaining = observation["remainingBytes"]
                    .as_u64()
                    .ok_or("invalid package import allowance")?;
                let source = read_bounded_evidence_file(path, HOST_ANALYSIS_SOURCE_MAX_BYTES.min(remaining))
                    .map_err(|error| if remaining < HOST_ANALYSIS_SOURCE_MAX_BYTES {
                        format!("import graph source budget ({HOST_ANALYSIS_MAX_SOURCE_BYTES} aggregate bytes): {error}")
                    } else { error })?;
                let mut parser = Parser::new(&source).map_err(|error| {
                    format!(
                        "{}:{}:{}: {}",
                        path.display(),
                        error.line,
                        error.column,
                        error.message
                    )
                })?;
                let program = parser.parse_program().map_err(|error| {
                    format!(
                        "{}:{}:{}: {}",
                        path.display(),
                        error.line,
                        error.column,
                        error.message
                    )
                })?;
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
                    return Err("replayed package import load".into());
                }
            }
            "resolve" => {
                let requested = observation["requested"]
                    .as_str()
                    .ok_or("invalid package import edge")?;
                let parent = path.parent().unwrap_or_else(|| Path::new("."));
                let canonical = fs::canonicalize(parent.join(requested))
                    .map_err(|_| format!("{}: missing import `{requested}`", path.display()))?;
                import_context = (path.display().to_string(), requested.to_owned());
                let next = allowed
                    .get(&canonical)
                    .map_or_else(|| "-1".into(), usize::to_string);
                observation = controller.advance("resolve", &next, 0, &[])?;
            }
            "emit" => {
                let source = loaded
                    .remove(&index)
                    .ok_or("unloaded package import emission")?;
                sources.push((path.to_string_lossy().into_owned(), source));
                observation = controller.advance("emit", identity, 0, &[])?;
            }
            "failed" => return Err(format!("{}: {message}", path.display())),
            _ => return Err("invalid package import action".into()),
        }
    }
}

#[cfg(test)]
fn collect_import_graphs_legacy(
    entries: &[String],
    allowed_paths: &[String],
) -> Result<Vec<(String, String)>, String> {
    let mut allowed = HashMap::new();
    for path in allowed_paths {
        let canonical = fs::canonicalize(path).map_err(|error| format!("{path}: {error}"))?;
        allowed.insert(canonical, path.clone());
    }

    let mut active = HashSet::new();
    let mut visited = HashSet::new();
    let mut sources = Vec::new();
    let mut budget = HostAnalysisSourceBudget::new("import graph");
    for entry in entries {
        let canonical = fs::canonicalize(entry).map_err(|error| format!("{entry}: {error}"))?;
        if !allowed.contains_key(&canonical) {
            return Err(format!(
                "{entry}: entry is not declared in this package boundary"
            ));
        }
        collect_import_source(
            &canonical,
            &allowed,
            &mut active,
            &mut visited,
            &mut sources,
            &mut budget,
        )?;
    }
    Ok(sources)
}

#[cfg(test)]
struct HostAnalysisSourceBudget {
    files: usize,
    bytes: u64,
    context: &'static str,
}

#[cfg(test)]
impl HostAnalysisSourceBudget {
    fn new(context: &'static str) -> Self { Self { files: 0, bytes: 0, context } }

    fn read_source(&mut self, path: &Path) -> Result<String, String> {
        if self.files >= HOST_ANALYSIS_MAX_FILES {
            return Err(format!("{} exceeds {HOST_ANALYSIS_MAX_FILES} source file limit", self.context));
        }
        let remaining = HOST_ANALYSIS_MAX_SOURCE_BYTES - self.bytes;
        let allowance = HOST_ANALYSIS_SOURCE_MAX_BYTES.min(remaining);
        let source = read_bounded_evidence_file(path, allowance).map_err(|error| {
            if remaining < HOST_ANALYSIS_SOURCE_MAX_BYTES {
                format!("{} source budget ({HOST_ANALYSIS_MAX_SOURCE_BYTES} aggregate bytes): {error}", self.context)
            } else { error }
        })?;
        self.files += 1;
        self.bytes += source.len() as u64;
        Ok(source)
    }
}

#[cfg(test)]
fn collect_import_source(
    path: &Path,
    allowed: &HashMap<PathBuf, String>,
    active: &mut HashSet<PathBuf>,
    visited: &mut HashSet<PathBuf>,
    sources: &mut Vec<(String, String)>,
    budget: &mut HostAnalysisSourceBudget,
) -> Result<(), String> {
    let path = path.to_path_buf();
    if visited.contains(&path) {
        return Ok(());
    }
    if active.contains(&path) {
        return Err(format!("{}: import cycle", path.display()));
    }
    if active.len() >= HOST_IMPORT_MAX_DEPTH {
        return Err(format!("{}: import graph exceeds {HOST_IMPORT_MAX_DEPTH} active source depth limit", path.display()));
    }
    active.insert(path.clone());

    let source = budget.read_source(&path)?;
    let mut parser = Parser::new(&source).map_err(|error| {
        format!(
            "{}:{}:{}: {}",
            path.display(),
            error.line,
            error.column,
            error.message
        )
    })?;
    let program = parser.parse_program().map_err(|error| {
        format!(
            "{}:{}:{}: {}",
            path.display(),
            error.line,
            error.column,
            error.message
        )
    })?;
    for item in &program.items {
        let Item::Import(import) = item else {
            continue;
        };
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        let imported = fs::canonicalize(parent.join(&import.path))
            .map_err(|_| format!("{}: missing import `{}`", path.display(), import.path))?;
        if !allowed.contains_key(&imported) {
            return Err(format!(
                "{}: import `{}` is not declared in this package boundary",
                path.display(),
                import.path
            ));
        }
        collect_import_source(&imported, allowed, active, visited, sources, budget)?;
    }

    active.remove(&path);
    visited.insert(path.clone());
    sources.push((path.to_string_lossy().to_string(), source));
    Ok(())
}

fn typecheck_package_core_sources(package: &PackageManifest) {
    let owned_sources = collect_package_core_sources(package).unwrap_or_else(|error| {
        eprintln!("{error}");
        process::exit(1);
    });
    let borrowed_sources = owned_sources
        .iter()
        .map(|(path, source)| (*path, source.as_str()))
        .collect::<Vec<_>>();
    let summary = objective_oxide::compiler_typecheck_library_sources_for_host(&borrowed_sources)
        .unwrap_or_else(|message| {
            eprintln!("package core: {message}");
            process::exit(1);
        });
    println!("typecheck package core: {summary}");
}

fn collect_package_core_sources(package: &PackageManifest) -> Result<Vec<(&str, String)>, String> {
    let roles = package.sources.iter().map(|path| package.source_role(path).label()).collect::<Vec<_>>();
    let mut policy = objective_oxide::runtime::PackageAnalysisController::new(&roles, true)?;
    let mut action = policy.current()?;
    let mut sources = Vec::new();
    while let Some((index, allowance, remaining)) = package_analysis_request(action, "package core")? {
        let path = &package.sources[index];
        let source = read_package_analysis_source(Path::new(path), allowance, remaining, "package core")?;
        action = policy.advance(index, source.len(), 0)?;
        sources.push((path.as_str(), source));
    }
    Ok(sources)
}

fn package_analysis_request(action: objective_oxide::runtime::PackageAnalysisAction, context: &str) -> Result<Option<(usize, u64, u64)>, String> {
    use objective_oxide::runtime::PackageAnalysisAction;
    match action {
        PackageAnalysisAction::Load { index, allowance, remaining_bytes } => Ok(Some((index, allowance, remaining_bytes))),
        PackageAnalysisAction::Done => Ok(None),
        PackageAnalysisAction::Failed("files") => Err(format!("{context} exceeds {HOST_ANALYSIS_MAX_FILES} source file limit")),
        PackageAnalysisAction::Failed("symbols") => Err(format!("package symbols exceeds {PACKAGE_SYMBOL_MAX_COUNT} symbol limit")),
        PackageAnalysisAction::Failed(_) => Err("package analysis policy refused observation".into()),
    }
}

fn read_package_analysis_source(path: &Path, allowance: u64, remaining: u64, context: &str) -> Result<String, String> {
    read_bounded_evidence_file(path, allowance).map_err(|error| {
        if remaining < HOST_ANALYSIS_SOURCE_MAX_BYTES {
            format!("{context} source budget ({HOST_ANALYSIS_MAX_SOURCE_BYTES} aggregate bytes): {error}")
        } else { error }
    })
}

#[cfg(test)]
fn collect_package_core_sources_legacy(package: &PackageManifest) -> Result<Vec<(&str, String)>, String> {
    let mut owned_sources = Vec::new();
    let mut budget = HostAnalysisSourceBudget::new("package core");
    for path in package
        .sources
        .iter()
        .filter(|path| is_core_package_source(package, path))
    {
        let source = budget.read_source(Path::new(path))?;
        owned_sources.push((path.as_str(), source));
    }
    Ok(owned_sources)
}

fn validate_package_symbols(package: &PackageManifest) -> Result<String, String> {
    let symbols = collect_package_symbols(package)?;
    validate_collected_package_symbols(package, &symbols)
}

fn validate_collected_package_symbols(package: &PackageManifest, symbols: &[DocumentSymbol]) -> Result<String, String> {
    let mut seen = HashMap::new();
    let mut checked = 0;
    for symbol in symbols {
        if !is_core_package_symbol(package, symbol) {
            continue;
        }
        checked += 1;
        if let Some(first_path) = seen.insert(symbol.name.clone(), symbol.path.clone()) {
            return Err(format!(
                "{}:{}: duplicate package symbol `{}` first declared in {}",
                symbol.path, symbol.line, symbol.name, first_path
            ));
        }
    }
    Ok(format!(
        "symbols validated: {checked} core symbols, 0 duplicates"
    ))
}

fn collect_package_symbols(package: &PackageManifest) -> Result<Vec<DocumentSymbol>, String> {
    let roles = package.sources.iter().map(|path| package.source_role(path).label()).collect::<Vec<_>>();
    let mut policy = objective_oxide::runtime::PackageAnalysisController::new(&roles, false)?;
    let mut action = policy.current()?;
    let mut symbols = Vec::new();
    while let Some((index, allowance, remaining)) = package_analysis_request(action, "package symbols")? {
        let path = &package.sources[index];
        let source = read_package_analysis_source(Path::new(path), allowance, remaining, "package symbols")?;
        let program = parse_lsp_program(&source).map_err(|message| format!("{path}: {message}"))?;
        let observed = package_symbol_count_observation(&program);
        action = policy.advance(index, source.len(), observed)?;
        if matches!(action, objective_oxide::runtime::PackageAnalysisAction::Failed(_)) {
            package_analysis_request(action, "package symbols")?;
            unreachable!();
        }
        symbols.extend(document_symbols(path, &source, &program));
    }
    Ok(symbols)
}

fn package_symbol_count_observation(program: &Program) -> usize {
    let mut count = 0usize;
    for item in &program.items {
        match item {
            Item::Import(_) => {},
            Item::Class(class) => {
                count = count.saturating_add(1);
                for member in &class.members {
                    if matches!(member, ClassMember::Message(_)) {
                        count = count.saturating_add(1);
                    }
                    if count > PACKAGE_SYMBOL_MAX_COUNT { return PACKAGE_SYMBOL_MAX_COUNT + 1; }
                }
            },
            Item::Function(_) | Item::Protocol(_) => count = count.saturating_add(1),
        }
        if count > PACKAGE_SYMBOL_MAX_COUNT { return PACKAGE_SYMBOL_MAX_COUNT + 1; }
    }
    count
}

#[cfg(test)]
fn collect_package_symbols_legacy(package: &PackageManifest) -> Result<Vec<DocumentSymbol>, String> {
    let mut symbols = Vec::new();
    let mut budget = HostAnalysisSourceBudget::new("package symbols");
    for path in &package.sources {
        let source = budget.read_source(Path::new(path))?;
        let program = parse_lsp_program(&source).map_err(|message| format!("{path}: {message}"))?;
        package_symbol_count_with_limit(&program, PACKAGE_SYMBOL_MAX_COUNT - symbols.len())?;
        symbols.extend(document_symbols(path, &source, &program));
    }
    Ok(symbols)
}

#[cfg(test)]
fn package_symbol_count_with_limit(program: &Program, remaining: usize) -> Result<usize, String> {
    let mut count = 0usize;
    for item in &program.items {
        let added = match item {
            Item::Import(_) => 0,
            Item::Class(class) => 1 + class.members.iter().filter(|member| matches!(member, ClassMember::Message(_))).count(),
            Item::Function(_) | Item::Protocol(_) => 1,
        };
        count = count.checked_add(added).filter(|count| *count <= remaining)
            .ok_or_else(|| format!("package symbols exceeds {PACKAGE_SYMBOL_MAX_COUNT} symbol limit"))?;
    }
    Ok(count)
}

fn is_core_package_symbol(package: &PackageManifest, symbol: &DocumentSymbol) -> bool {
    matches!(symbol.kind, "function" | "class" | "protocol")
        && symbol.name != "main"
        && is_core_package_source(package, &symbol.path)
}

fn is_core_package_source(package: &PackageManifest, path: &str) -> bool {
    matches!(
        package.source_role(path),
        SourceRole::Library | SourceRole::Compiler
    )
}

fn doctor_package(package: &PackageManifest) {
    let mut failures = 0;
    failures += doctor_required(package.name.as_deref(), "name");
    failures += doctor_required(package.version.as_deref(), "version");
    failures += doctor_required(package.main.as_deref(), "main");
    if let Err(message) = package_runtime_options(package) {
        eprintln!("doctor fail: {message}");
        failures += 1;
    } else {
        println!("doctor ok: profiles");
    }

    if package.harnesses.is_empty() {
        eprintln!("doctor fail: missing harness");
        failures += 1;
    }

    for source in &package.sources {
        failures += doctor_file(source, "source");
    }
    for harness in &package.harnesses {
        failures += doctor_file(harness, "harness");
    }
    for asset in &package.assets {
        failures += doctor_file(asset, "asset");
    }
    for sources in &package.typecheck_sets {
        for source in sources {
            failures += doctor_file(source, "typecheck_set source");
        }
    }
    if let Some(harness) = package.serve_harness.as_deref() {
        failures += doctor_file(harness, "serve_harness");
    }
    if let Some(main) = package.main.as_deref() {
        failures += doctor_file(main, "main");
    }
    for (name, dependency) in &package.models {
        if let Some(path) = dependency.strip_prefix("diffusion://onnx/") {
            failures += doctor_onnx_model(name, path);
        } else {
            println!("doctor ok: model {name} uses {dependency}");
        }
    }

    failures += doctor_runtime_boundary(package);

    if failures > 0 {
        eprintln!("doctor complete: {failures} failures");
        process::exit(1);
    }

    println!(
        "doctor complete: ok, {} sources, {} harnesses, {} assets, {} models",
        package.sources.len(),
        package.harnesses.len(),
        package.assets.len(),
        package.models.len()
    );
}

fn doctor_required(value: Option<&str>, name: &str) -> i32 {
    if value.is_some() {
        println!("doctor ok: {name}");
        0
    } else {
        eprintln!("doctor fail: missing {name}");
        1
    }
}

fn doctor_file(path: &str, kind: &str) -> i32 {
    if Path::new(path).exists() {
        println!("doctor ok: {kind} {path}");
        0
    } else {
        eprintln!("doctor fail: missing {kind} {path}");
        1
    }
}

fn doctor_onnx_model(name: &str, path: &str) -> i32 {
    match objective_oxide::onnx_image_backend_ready_for_host(path) {
        Ok(()) => {
            println!("doctor ok: model {name} ONNX executor ready at {path}");
            0
        }
        Err(message) => {
            eprintln!("doctor fail: model {name} ONNX executor unavailable: {message}");
            1
        }
    }
}

fn doctor_runtime_boundary(package: &PackageManifest) -> i32 {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let path = runtime_boundary_path(name, version);
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            println!("doctor warn: runtime boundary not installed yet");
            return 0;
        }
        Err(error) => {
            eprintln!("doctor fail: runtime boundary {}: {error}", path.display());
            return 1;
        }
        Ok(_) => {}
    }
    let check = release_runtime_boundary_check(package, &path);
    if check.ok {
        println!("doctor ok: runtime boundary {}", path.display());
        0
    } else {
        eprintln!("doctor fail: runtime boundary: {}", check.detail);
        1
    }
}

fn generate_docs_index(package: &PackageManifest) {
    let out_dir = Path::new("build/docs");
    if let Err(error) = fs::create_dir_all(out_dir) {
        eprintln!("failed to create {}: {error}", out_dir.display());
        process::exit(1);
    }

    let mut body = String::new();
    body.push_str("# Objective Oxide Project Index\n\n");
    if let Some(name) = &package.name {
        body.push_str(&format!("name: {name}\n"));
    }
    if let Some(version) = &package.version {
        body.push_str(&format!("version: {version}\n"));
    }
    body.push_str("\n## Sources\n\n");
    for source in &package.sources {
        body.push_str(&format!(
            "- {}: {source}\n",
            package.source_role(source).label()
        ));
    }
    body.push_str("\n## Harnesses\n\n");
    for harness in &package.harnesses {
        body.push_str(&format!("- {harness}\n"));
    }
    body.push_str("\n## Linked Typecheck Sets\n\n");
    for sources in &package.typecheck_sets {
        body.push_str(&format!("- {}\n", sources.join(", ")));
    }
    body.push_str("\n## Models\n\n");
    for (name, dependency) in &package.models {
        body.push_str(&format!("- {name}: {dependency}\n"));
    }
    body.push_str("\n## Profiles\n\n");
    for profile in &package.profiles {
        body.push_str(&format!("- {}\n", profile.name));
        for (key, value) in &profile.settings {
            body.push_str(&format!("  - {key}: {value}\n"));
        }
        for (key, env_name) in &profile.secrets {
            body.push_str(&format!("  - {key}: env:{env_name}\n"));
        }
    }

    let output = out_dir.join("index.md");
    if let Err(error) = fs::write(&output, body) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }
    println!("docs generated: {}", output.display());
}

fn write_lsp_info(package: &PackageManifest) {
    let digest = package_source_digest(package).unwrap_or_else(|error| {
        eprintln!("failed to fingerprint package for LSP metadata: {error}");
        process::exit(1);
    });
    let body = lsp_info_body_for_digest(package, &digest);
    let out_dir = Path::new("build/lsp");
    if let Err(error) = fs::create_dir_all(out_dir) {
        eprintln!("failed to create {}: {error}", out_dir.display());
        process::exit(1);
    }

    let output = lsp_info_path();
    if let Err(error) = report_output::write_atomic(&output, body.as_bytes()) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }
    println!("lsp info generated: {}", output.display());
}

fn lsp_info_path() -> PathBuf {
    Path::new("build/lsp").join("objective-oxide-lsp.json")
}

#[cfg(test)]
fn lsp_info_body(package: &PackageManifest) -> String {
    lsp_info_body_for_digest(package, &artifact_package_digest(package))
}

fn lsp_info_matches_package(body: &str, package: &PackageManifest, digest: &str) -> bool {
    let actual = objective_oxide::evidence_json::parse(body);
    let expected = serde_json::from_str::<serde_json::Value>(&lsp_info_body_for_digest(package, digest));
    matches!((actual, expected), (Ok(actual), Ok(expected)) if actual == expected)
}

fn lsp_info_body_for_digest(package: &PackageManifest, package_digest: &str) -> String {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    format!(
        "{{\n  \"languageId\": \"objective-oxide\",\n  \"name\": {},\n  \"version\": {},\n  \"packageSha256\": {},\n  \"extensions\": [\".oox\", \".ooxh\"],\n  \"commands\": [\"build\", \"typecheck\", \"fmt\", \"test\", \"docs\", \"new\", \"lsp\"],\n  \"protocol\": {{\n    \"transport\": \"stdio\",\n    \"framing\": \"newline-json\",\n    \"sync\": \"full-and-range\"\n  }},\n  \"capabilities\": {{\n    \"diagnostics\": true,\n    \"workspaceDiagnostics\": true,\n    \"formatting\": true,\n    \"documentSymbols\": true,\n    \"workspaceSymbols\": true,\n    \"definition\": true,\n    \"hover\": true,\n    \"completion\": true,\n    \"completionRanking\": true,\n    \"semanticTokens\": true,\n    \"incrementalSync\": true,\n    \"projectTemplates\": true\n  }},\n  \"semanticTokenTypes\": [\"keyword\", \"identifier\", \"type\", \"function\", \"method\", \"string\", \"number\", \"operator\", \"punctuation\", \"boolean\"],\n  \"sourceCount\": {},\n  \"harnessCount\": {}\n}}\n",
        serde_json::to_string(name).expect("package name must serialize"),
        serde_json::to_string(version).expect("package version must serialize"),
        serde_json::to_string(package_digest).expect("package digest must serialize"),
        package.sources.len(),
        package.harnesses.len()
    )
}

fn run_lsp_stdio() {
    let mut workspace = LspWorkspace::default();
    let result = lsp_stdio::serve(io::stdin().lock(), io::stdout().lock(), |line| {
        handle_lsp_request_with_workspace(&mut workspace, line)
    });
    if let Err(error) = result {
        eprintln!("lsp transport failed: {error}");
        process::exit(1);
    }
}

#[cfg(test)]
fn handle_lsp_request(line: &str) -> String {
    let mut workspace = LspWorkspace::default();
    handle_lsp_request_with_workspace(&mut workspace, line)
}

#[derive(Default)]
struct LspWorkspace {
    documents: HashMap<String, String>,
}

const MAX_LSP_DOCUMENT_BYTES: usize = 2 * 1024 * 1024;
const MAX_LSP_WORKSPACE_DOCUMENTS: usize = 256;
const MAX_LSP_WORKSPACE_BYTES: usize = 32 * 1024 * 1024;

fn handle_lsp_request_with_workspace(workspace: &mut LspWorkspace, line: &str) -> String {
    let request = match lsp_request::Request::parse(line) {
        Ok(request) => request,
        Err(error) => return lsp_error_response("", error),
    };
    let id = request.string("id").unwrap_or_default();
    let Some(method) = request.string("method") else {
        return lsp_error_response(&id, "missing method");
    };
    let path = request.string("path").unwrap_or("inline.oox").to_owned();

    match method {
        "didOpen" => {
            let Some(source) = request.string("source") else {
                return lsp_error_response(&id, "missing source");
            };
            if let Err(error) = lsp_store_document(workspace, path, source.to_owned()) {
                return lsp_error_response(&id, &error);
            }
            format!("{{\"id\":{},\"ok\":true}}", json_value(&id))
        }
        "didChange" => {
            if let Some(source) = request.string("source") {
                if let Err(error) = lsp_store_document(workspace, path, source.to_owned()) {
                    return lsp_error_response(&id, &error);
                }
                return format!("{{\"id\":{},\"ok\":true}}", json_value(&id));
            }
            let Some(text) = request.string("text") else {
                return lsp_error_response(&id, "missing source or text");
            };
            let Some(source) = workspace.documents.get(&path).cloned() else {
                return lsp_error_response(
                    &id,
                    "cannot apply an incremental change to a closed document",
                );
            };
            let (Some(start_line), Some(start_column), Some(end_line), Some(end_column)) = (
                request.position("startLine"),
                request.position("startColumn"),
                request.position("endLine"),
                request.position("endColumn"),
            ) else {
                return lsp_error_response(
                    &id,
                    "incremental changes require startLine, startColumn, endLine, and endColumn",
                );
            };
            let source = match lsp_apply_range_change(
                &source,
                start_line,
                start_column,
                end_line,
                end_column,
                &text,
            ) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            if let Err(error) = lsp_store_document(workspace, path, source) {
                return lsp_error_response(&id, &error);
            }
            format!("{{\"id\":{},\"ok\":true}}", json_value(&id))
        }
        "didClose" => {
            workspace.documents.remove(&path);
            format!("{{\"id\":{},\"ok\":true}}", json_value(&id))
        }
        "hover" => {
            let source = match lsp_request_source(workspace, &request, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            let line_number = request.position("line").unwrap_or(1);
            let column = request.position("column").unwrap_or(1);
            lsp_hover_response(&id, &path, &source, line_number, column)
        }
        "completion" => {
            let source = match lsp_request_source(workspace, &request, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            let line_number = request.position("line").unwrap_or(1);
            let column = request.position("column").unwrap_or(1);
            lsp_completion_response(&id, &source, line_number, column)
        }
        "workspaceSymbols" => {
            let query = request.string("query").unwrap_or_default();
            lsp_workspace_symbols_response(&id, workspace, &query)
        }
        "workspaceDiagnostics" => lsp_workspace_diagnostics_response(&id, workspace),
        "definition" => {
            let source = match lsp_request_source(workspace, &request, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            let line_number = request.position("line").unwrap_or(1);
            let column = request.position("column").unwrap_or(1);
            lsp_definition_response(&id, workspace, &source, line_number, column)
        }
        "semanticTokens" => {
            let source = match lsp_request_source(workspace, &request, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            lsp_semantic_tokens_response(&id, &source)
        }
        "diagnostics" | "formatting" | "documentSymbols" => {
            let source = match lsp_request_source(workspace, &request, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            match method {
                "diagnostics" => lsp_diagnostics_response(&id, &path, &source),
                "formatting" => lsp_formatting_response(&id, &path, &source),
                "documentSymbols" => lsp_symbols_response(&id, &path, &source),
                _ => unreachable!(),
            }
        }
        _ => lsp_error_response(&id, &format!("unknown method `{method}`")),
    }
}

fn lsp_request_source(workspace: &LspWorkspace, request: &lsp_request::Request, path: &str) -> Result<String, String> {
    lsp_request::check_path(path).map_err(str::to_owned)?;
    if let Some(source) = request.string("source") {
        lsp_check_document_size(source.len())?;
        return Ok(source.to_owned());
    }
    if let Some(source) = workspace.documents.get(path) {
        return Ok(source.clone());
    }
    read_bounded_evidence_file(Path::new(path), MAX_LSP_DOCUMENT_BYTES as u64)
}

fn lsp_check_document_size(bytes: usize) -> Result<(), String> {
    if bytes > MAX_LSP_DOCUMENT_BYTES {
        return Err(format!("document exceeds the {} byte editor limit", MAX_LSP_DOCUMENT_BYTES));
    }
    Ok(())
}

fn lsp_store_document(
    workspace: &mut LspWorkspace,
    path: String,
    source: String,
) -> Result<(), String> {
    lsp_request::check_path(&path).map_err(str::to_owned)?;
    lsp_check_document_size(source.len())?;
    let count = workspace.documents.len().saturating_add(usize::from(!workspace.documents.contains_key(&path)));
    lsp_check_workspace_size(count, 0)?;
    let bytes = workspace.documents.iter().filter(|(existing, _)| *existing != &path)
        .try_fold(source.len(), |total, (_, source)| total.checked_add(source.len()))
        .ok_or_else(|| "editor workspace size overflow".to_string())?;
    lsp_check_workspace_size(count, bytes)?;
    workspace.documents.insert(path, source);
    Ok(())
}

fn lsp_apply_range_change(
    source: &str,
    start_line: usize,
    start_column: usize,
    end_line: usize,
    end_column: usize,
    text: &str,
) -> Result<String, String> {
    let start = lsp_position_offset(source, start_line, start_column)?;
    let end = lsp_position_offset(source, end_line, end_column)?;
    if start > end {
        return Err("incremental change range ends before it starts".to_string());
    }
    let updated_bytes = source.len().checked_sub(end - start)
        .and_then(|bytes| bytes.checked_add(text.len()))
        .ok_or_else(|| "document size overflow".to_string())?;
    lsp_check_document_size(updated_bytes)?;
    let mut updated = source.to_string();
    updated.replace_range(start..end, text);
    Ok(updated)
}

fn lsp_position_offset(source: &str, line: usize, column: usize) -> Result<usize, String> {
    if line == 0 || column == 0 {
        return Err("editor positions start at line 1, column 1".to_string());
    }
    let mut start = 0usize;
    for _ in 1..line {
        let Some(newline) = source[start..].find('\n') else {
            return Err("editor position line is outside the document".to_string());
        };
        start += newline + 1;
    }
    let end = source[start..]
        .find('\n')
        .map(|offset| start + offset)
        .unwrap_or(source.len());
    let line_text = &source[start..end];
    let character_count = line_text.chars().count();
    let target = column - 1;
    if target > character_count {
        return Err("editor position column is outside the document line".to_string());
    }
    let offset = line_text
        .char_indices()
        .nth(target)
        .map(|(offset, _)| offset)
        .unwrap_or(line_text.len());
    Ok(start + offset)
}

fn lsp_check_workspace_size(count: usize, bytes: usize) -> Result<(), String> {
    if count > MAX_LSP_WORKSPACE_DOCUMENTS {
        return Err("editor workspace exceeds 256 document limit".into());
    }
    if bytes > MAX_LSP_WORKSPACE_BYTES {
        return Err("editor workspace exceeds 33554432 source byte limit".into());
    }
    Ok(())
}

fn lsp_workspace_sources(workspace: &LspWorkspace) -> Result<Vec<(String, String)>, String> {
    let package = match fs::symlink_metadata("oox.pkg") {
        Ok(_) => Some(load_package("oox.pkg")?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(format!("oox.pkg: {error}")),
    };
    lsp_workspace_sources_for_package(workspace, package.as_ref())
}

fn lsp_workspace_sources_for_package(workspace: &LspWorkspace, package: Option<&PackageManifest>) -> Result<Vec<(String, String)>, String> {
    let mut paths = std::collections::BTreeSet::new();
    for path in package.into_iter().flat_map(|package| &package.sources).chain(workspace.documents.keys()) {
        lsp_request::check_path(path).map_err(str::to_owned)?;
        paths.insert(path);
        lsp_check_workspace_size(paths.len(), 0)?;
    }
    let mut sources = Vec::new();
    let mut bytes = 0usize;
    for path in paths {
        let source = if let Some(source) = workspace.documents.get(path) {
            lsp_check_document_size(source.len())?;
            source.clone()
        } else {
            read_bounded_evidence_file(Path::new(path), MAX_LSP_DOCUMENT_BYTES as u64)?
        };
        bytes = bytes.checked_add(source.len()).ok_or_else(|| "editor workspace size overflow".to_string())?;
        lsp_check_workspace_size(sources.len() + 1, bytes)?;
        sources.push((path.clone(), source));
    }
    Ok(sources)
}

fn lsp_diagnostics_response(id: &str, path: &str, source: &str) -> String {
    match objective_oxide::compiler_typecheck_file_for_host(path, source) {
        Ok(_) => format!(
            "{{\"id\":{},\"ok\":true,\"diagnostics\":[]}}",
            json_value(id)
        ),
        Err(message) => {
            let diagnostic = lsp_diagnostic_json(&message);
            format!(
                "{{\"id\":{},\"ok\":true,\"diagnostics\":[{}]}}",
                json_value(id),
                diagnostic
            )
        }
    }
}

fn lsp_workspace_diagnostics_response(id: &str, workspace: &LspWorkspace) -> String {
    let sources = match lsp_workspace_sources(workspace) {
        Ok(sources) => sources,
        Err(error) => return lsp_error_response(id, &error),
    };
    let mut diagnostics = Vec::new();
    for (path, source) in sources {
        if let Err(message) = objective_oxide::compiler_typecheck_file_for_host(&path, &source) {
            diagnostics.push(lsp_diagnostic_json(&message));
        }
    }
    format!(
        "{{\"id\":{},\"ok\":true,\"diagnostics\":[{}]}}",
        json_value(id),
        diagnostics.join(",")
    )
}

fn lsp_formatting_response(id: &str, path: &str, source: &str) -> String {
    match format_oox_source(path, source) {
        Ok(formatted) => format!(
            "{{\"id\":{},\"ok\":true,\"text\":{}}}",
            json_value(id),
            lsp_json_string(&formatted)
        ),
        Err(message) => lsp_error_response(id, &message),
    }
}

fn lsp_symbols_response(id: &str, path: &str, source: &str) -> String {
    let program = match parse_lsp_program(source) {
        Ok(program) => program,
        Err(message) => return lsp_error_response(id, &message),
    };
    let symbols = document_symbols(path, source, &program)
        .into_iter()
        .map(|symbol| lsp_symbol_json(&symbol))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"id\":{},\"ok\":true,\"symbols\":[{}]}}",
        json_value(id),
        symbols
    )
}

fn lsp_workspace_symbols_response(id: &str, workspace: &LspWorkspace, query: &str) -> String {
    let sources = match lsp_workspace_sources(workspace) {
        Ok(sources) => sources,
        Err(error) => return lsp_error_response(id, &error),
    };
    let query = query.to_ascii_lowercase();
    let mut symbols = Vec::new();
    for (path, source) in sources {
        let Ok(program) = parse_lsp_program(&source) else {
            continue;
        };
        symbols.extend(document_symbols(&path, &source, &program));
    }
    let symbols = symbols
        .into_iter()
        .filter(|symbol| query.is_empty() || symbol.name.to_ascii_lowercase().contains(&query))
        .map(|symbol| lsp_symbol_json(&symbol))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"id\":{},\"ok\":true,\"symbols\":[{}]}}",
        json_value(id),
        symbols
    )
}

fn lsp_definition_response(
    id: &str,
    workspace: &LspWorkspace,
    source: &str,
    line: usize,
    column: usize,
) -> String {
    let word = word_at_position(source, line, column).unwrap_or_default();
    if word.is_empty() {
        return format!(
            "{{\"id\":{},\"ok\":true,\"definition\":null}}",
            json_value(id)
        );
    }
    let sources = match lsp_workspace_sources(workspace) {
        Ok(sources) => sources,
        Err(error) => return lsp_error_response(id, &error),
    };
    for (path, source) in sources {
        let Ok(program) = parse_lsp_program(&source) else {
            continue;
        };
        if let Some(symbol) = document_symbols(&path, &source, &program)
            .into_iter()
            .find(|symbol| symbol.name == word)
        {
            return format!(
                "{{\"id\":{},\"ok\":true,\"definition\":{}}}",
                json_value(id),
                lsp_symbol_json(&symbol)
            );
        }
    }
    format!(
        "{{\"id\":{},\"ok\":true,\"definition\":null}}",
        json_value(id)
    )
}

fn lsp_semantic_tokens_response(id: &str, source: &str) -> String {
    let tokens = match lex(source) {
        Ok(tokens) => tokens,
        Err(error) => {
            return lsp_error_response(
                id,
                &format!("{}:{}: {}", error.line, error.column, error.message),
            );
        }
    };
    let tokens = tokens
        .iter()
        .filter_map(semantic_token)
        .map(|token| {
            format!(
                "{{\"line\":{},\"column\":{},\"length\":{},\"kind\":{},\"text\":{}}}",
                token.line,
                token.column,
                token.length,
                lsp_json_string(token.kind),
                lsp_json_string(&token.text)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"id\":{},\"ok\":true,\"tokens\":[{}]}}",
        json_value(id),
        tokens
    )
}

fn lsp_hover_response(id: &str, path: &str, source: &str, line: usize, column: usize) -> String {
    let word = word_at_position(source, line, column).unwrap_or_default();
    let program = match parse_lsp_program(source) {
        Ok(program) => program,
        Err(message) => return lsp_error_response(id, &message),
    };
    let symbols = document_symbols(path, source, &program);
    let hover = symbols
        .iter()
        .find(|symbol| symbol.name == word)
        .map(lsp_symbol_json);
    match hover {
        Some(hover) => format!(
            "{{\"id\":{},\"ok\":true,\"hover\":{}}}",
            json_value(id),
            hover
        ),
        None => format!("{{\"id\":{},\"ok\":true,\"hover\":null}}", json_value(id)),
    }
}

fn lsp_completion_response(id: &str, source: &str, line: usize, column: usize) -> String {
    let prefix = word_prefix_at_position(source, line, column).unwrap_or_default();
    let program = match parse_lsp_program(source) {
        Ok(program) => program,
        Err(message) => return lsp_error_response(id, &message),
    };
    let mut items = vec![
        CompletionItem::new("fn", "keyword", "function declaration", 20),
        CompletionItem::new("class", "keyword", "class declaration", 20),
        CompletionItem::new("protocol", "keyword", "protocol declaration", 20),
        CompletionItem::new("let", "keyword", "local binding", 20),
        CompletionItem::new("return", "keyword", "return statement", 20),
        CompletionItem::new("if", "keyword", "conditional statement", 20),
    ];
    for symbol in document_symbols("inline.oox", source, &program) {
        items.push(CompletionItem::new(
            &symbol.name,
            symbol.kind,
            &symbol.detail,
            80,
        ));
    }
    for item in &mut items {
        item.rank += completion_match_score(&item.label, &prefix);
    }
    items.sort_by(|left, right| {
        right
            .rank
            .cmp(&left.rank)
            .then_with(|| left.label.cmp(&right.label))
    });
    items.dedup_by(|left, right| left.label == right.label && left.kind == right.kind);

    let items = items
        .into_iter()
        .filter(|item| prefix.is_empty() || item.label.starts_with(&prefix))
        .map(|item| {
            format!(
                "{{\"label\":{},\"kind\":{},\"detail\":{},\"rank\":{}}}",
                lsp_json_string(&item.label),
                lsp_json_string(&item.kind),
                lsp_json_string(&item.detail),
                item.rank
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"id\":{},\"ok\":true,\"prefix\":{},\"items\":[{}]}}",
        json_value(id),
        lsp_json_string(&prefix),
        items
    )
}

fn parse_lsp_program(source: &str) -> Result<Program, String> {
    let mut parser = Parser::new(source)
        .map_err(|error| format!("{}:{}: {}", error.line, error.column, error.message))?;
    parser
        .parse_program()
        .map_err(|error| format!("{}:{}: {}", error.line, error.column, error.message))
}

#[derive(Debug, PartialEq)]
struct DocumentSymbol {
    name: String,
    kind: &'static str,
    detail: String,
    type_detail: String,
    path: String,
    line: usize,
    column: usize,
}

impl serde::Serialize for DocumentSymbol {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut record = serializer.serialize_struct("DocumentSymbol", 7)?;
        record.serialize_field("name", &self.name)?;
        record.serialize_field("kind", self.kind)?;
        record.serialize_field("detail", &self.detail)?;
        record.serialize_field("typeDetail", &self.type_detail)?;
        record.serialize_field("path", &self.path)?;
        record.serialize_field("line", &self.line)?;
        record.serialize_field("column", &self.column)?;
        record.end()
    }
}

#[derive(Debug, PartialEq)]
struct SemanticToken {
    line: usize,
    column: usize,
    length: usize,
    kind: &'static str,
    text: String,
}

#[derive(Debug, PartialEq)]
struct CompletionItem {
    label: String,
    kind: String,
    detail: String,
    rank: usize,
}

impl CompletionItem {
    fn new(label: &str, kind: &str, detail: &str, rank: usize) -> Self {
        Self {
            label: label.to_string(),
            kind: kind.to_string(),
            detail: detail.to_string(),
            rank,
        }
    }
}

fn completion_match_score(label: &str, prefix: &str) -> usize {
    if prefix.is_empty() {
        return 0;
    }
    if label == prefix {
        100
    } else if label.starts_with(prefix) {
        50
    } else {
        0
    }
}

fn document_symbols(path: &str, source: &str, program: &Program) -> Vec<DocumentSymbol> {
    let mut symbols = Vec::new();
    for item in &program.items {
        match item {
            Item::Import(_) => {}
            Item::Function(function) => symbols.push(DocumentSymbol {
                name: function.name.clone(),
                kind: "function",
                detail: format_function_signature(function),
                type_detail: function
                    .return_type
                    .as_ref()
                    .map(format_type)
                    .unwrap_or_else(|| "Void".to_string()),
                path: path.to_string(),
                line: symbol_line(source, &function.name).0,
                column: symbol_line(source, &function.name).1,
            }),
            Item::Class(class) => {
                symbols.push(DocumentSymbol {
                    name: class.name.clone(),
                    kind: "class",
                    detail: format_class_signature(class),
                    type_detail: "Class".to_string(),
                    path: path.to_string(),
                    line: symbol_line(source, &class.name).0,
                    column: symbol_line(source, &class.name).1,
                });
                for member in &class.members {
                    if let ClassMember::Message(method) = member {
                        let name = format_method_selector(&method.selector);
                        let lookup = name.split_whitespace().next().unwrap_or(&name);
                        let (line, column) = symbol_line(source, lookup);
                        symbols.push(DocumentSymbol {
                            name,
                            kind: "message",
                            detail: format!("msg {}", format_method_selector(&method.selector)),
                            type_detail: "Message".to_string(),
                            path: path.to_string(),
                            line,
                            column,
                        });
                    }
                }
            }
            Item::Protocol(protocol) => symbols.push(DocumentSymbol {
                name: protocol.name.clone(),
                kind: "protocol",
                detail: format!("protocol {}", protocol.name),
                type_detail: "Protocol".to_string(),
                path: path.to_string(),
                line: symbol_line(source, &protocol.name).0,
                column: symbol_line(source, &protocol.name).1,
            }),
        }
    }
    symbols
}

fn lsp_symbol_json(symbol: &DocumentSymbol) -> String {
    serde_json::to_string(symbol).expect("symbol strings must serialize")
}

fn semantic_token(token: &objective_oxide::lexer::Token) -> Option<SemanticToken> {
    let (kind, text) = match &token.kind {
        TokenKind::Ident(value)
            if value
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_uppercase()) =>
        {
            ("type", value.clone())
        }
        TokenKind::Ident(value) => ("identifier", value.clone()),
        TokenKind::String(value) => ("string", format_string_literal(value)),
        TokenKind::Number(value) => ("number", value.to_string()),
        TokenKind::Import => ("keyword", "import".to_string()),
        TokenKind::Fn => ("keyword", "fn".to_string()),
        TokenKind::Class => ("keyword", "class".to_string()),
        TokenKind::Protocol => ("keyword", "protocol".to_string()),
        TokenKind::Var => ("keyword", "var".to_string()),
        TokenKind::Init => ("keyword", "init".to_string()),
        TokenKind::Msg => ("keyword", "msg".to_string()),
        TokenKind::Let => ("keyword", "let".to_string()),
        TokenKind::Try => ("keyword", "try".to_string()),
        TokenKind::If => ("keyword", "if".to_string()),
        TokenKind::Else => ("keyword", "else".to_string()),
        TokenKind::While => ("keyword", "while".to_string()),
        TokenKind::Return => ("keyword", "return".to_string()),
        TokenKind::True => ("boolean", "true".to_string()),
        TokenKind::False => ("boolean", "false".to_string()),
        TokenKind::Mut => ("keyword", "mut".to_string()),
        TokenKind::Amp => ("operator", "&".to_string()),
        TokenKind::Eq => ("operator", "=".to_string()),
        TokenKind::Arrow => ("operator", "->".to_string()),
        TokenKind::Less => ("operator", "<".to_string()),
        TokenKind::Greater => ("operator", ">".to_string()),
        TokenKind::LParen => ("punctuation", "(".to_string()),
        TokenKind::RParen => ("punctuation", ")".to_string()),
        TokenKind::LBrace => ("punctuation", "{".to_string()),
        TokenKind::RBrace => ("punctuation", "}".to_string()),
        TokenKind::LBracket => ("punctuation", "[".to_string()),
        TokenKind::RBracket => ("punctuation", "]".to_string()),
        TokenKind::Colon => ("punctuation", ":".to_string()),
        TokenKind::Semicolon => ("punctuation", ";".to_string()),
        TokenKind::Comma => ("punctuation", ",".to_string()),
        TokenKind::Dot => ("punctuation", ".".to_string()),
        TokenKind::Eof => return None,
    };
    Some(SemanticToken {
        line: token.line,
        column: token.column,
        length: text.chars().count(),
        kind,
        text,
    })
}

fn symbol_line(source: &str, name: &str) -> (usize, usize) {
    for (line_index, line) in source.lines().enumerate() {
        if let Some(column_index) = line.find(name) {
            return (line_index + 1, column_index + 1);
        }
    }
    (1, 1)
}

fn format_function_signature(function: &Function) -> String {
    let params = function
        .params
        .iter()
        .map(format_param)
        .collect::<Vec<_>>()
        .join(", ");
    let return_type = function
        .return_type
        .as_ref()
        .map(|ty| format!(" -> {}", format_type(ty)))
        .unwrap_or_default();
    format!("fn {}({}){}", function.name, params, return_type)
}

fn format_class_signature(class: &Class) -> String {
    if class.conforms_to.is_empty() {
        format!("class {}", class.name)
    } else {
        format!("class {}: {}", class.name, class.conforms_to.join(", "))
    }
}

fn word_at_position(source: &str, line: usize, column: usize) -> Option<String> {
    let line_text = source.lines().nth(line.saturating_sub(1))?;
    let chars = line_text.chars().collect::<Vec<_>>();
    if chars.is_empty() {
        return None;
    }
    let mut index = column.saturating_sub(1).min(chars.len().saturating_sub(1));
    if !is_word_char(chars[index]) && index > 0 {
        index -= 1;
    }
    if !is_word_char(chars[index]) {
        return None;
    }
    let mut start = index;
    while start > 0 && is_word_char(chars[start - 1]) {
        start -= 1;
    }
    let mut end = index + 1;
    while end < chars.len() && is_word_char(chars[end]) {
        end += 1;
    }
    Some(chars[start..end].iter().collect())
}

fn word_prefix_at_position(source: &str, line: usize, column: usize) -> Option<String> {
    let line_text = source.lines().nth(line.saturating_sub(1))?;
    let chars = line_text.chars().collect::<Vec<_>>();
    let mut index = column.saturating_sub(1).min(chars.len());
    while index > 0 && is_word_char(chars[index - 1]) {
        index -= 1;
    }
    let end = column.saturating_sub(1).min(chars.len());
    Some(chars[index..end].iter().collect())
}

fn is_word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn lsp_diagnostic_json(message: &str) -> String {
    let (path, line, column, text) = parse_diagnostic_message(message);
    format!(
        "{{\"path\":{},\"line\":{},\"column\":{},\"severity\":\"error\",\"message\":{}}}",
        lsp_json_string(&path),
        line,
        column,
        lsp_json_string(&text)
    )
}

fn parse_diagnostic_message(message: &str) -> (String, usize, usize, String) {
    let mut parts = message.splitn(4, ':');
    let path = parts.next().unwrap_or("inline.oox").to_string();
    let line = parts
        .next()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(1);
    let column = parts
        .next()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(1);
    let text = parts.next().unwrap_or(message).trim().to_string();
    (path, line, column, text)
}

fn lsp_error_response(id: &str, message: &str) -> String {
    format!(
        "{{\"id\":{},\"ok\":false,\"error\":{}}}",
        json_value(id),
        lsp_json_string(message)
    )
}

fn json_value(value: &str) -> String {
    if value.is_empty() {
        "null".to_string()
    } else {
        lsp_json_string(value)
    }
}

fn lsp_json_string(value: &str) -> String {
    serde_json::to_string(value).expect("editor strings must serialize")
}

fn fmt_package(package: &PackageManifest, check: bool) {
    let mut failed = false;
    let mut paths = vec!["oox.pkg".to_string()];
    paths.extend(package.sources.iter().cloned());
    paths.extend(package.harnesses.iter().cloned());
    if let Some(harness) = &package.serve_harness {
        paths.push(harness.clone());
    }
    for sources in &package.typecheck_sets {
        paths.extend(sources.iter().cloned());
    }
    paths.sort();
    paths.dedup();

    for path in paths {
        let max_bytes = if path == "oox.pkg" { PACKAGE_MANIFEST_MAX_BYTES } else { FORMAT_SOURCE_MAX_BYTES };
        let source = read_bounded_evidence_file(Path::new(&path), max_bytes).unwrap_or_else(|error| {
            eprintln!("{error}");
            process::exit(1);
        });
        let formatted = if path.ends_with(".oox") {
            format_oox_source(&path, &source)
        } else {
            Ok(format_directive_file(&source))
        }
        .unwrap_or_else(|message| {
            eprintln!("{message}");
            process::exit(1);
        });

        if source != formatted {
            if check {
                eprintln!("fmt check failed: {path}");
                failed = true;
            } else {
                fs::write(&path, formatted).unwrap_or_else(|error| {
                    eprintln!("{path}: {error}");
                    process::exit(1);
                });
                println!("formatted {path}");
            }
        }
    }

    if failed {
        process::exit(1);
    }
    if check {
        println!("fmt check complete");
    } else {
        println!("fmt complete");
    }
}

fn format_oox_source(path: &str, source: &str) -> Result<String, String> {
    let mut parser = Parser::new(source)
        .map_err(|error| format!("{path}:{}:{}: {}", error.line, error.column, error.message))?;
    let program = parser
        .parse_program()
        .map_err(|error| format!("{path}:{}:{}: {}", error.line, error.column, error.message))?;
    Ok(format_program(&program))
}

fn format_program(program: &Program) -> String {
    let body = program
        .items
        .iter()
        .map(format_item)
        .collect::<Vec<_>>()
        .join("\n\n");
    format!("{body}\n")
}

fn format_item(item: &Item) -> String {
    match item {
        Item::Import(import) => format!("import {};", format_string_literal(&import.path)),
        Item::Function(function) => format_function(function),
        Item::Class(class) => format_class(class),
        Item::Protocol(protocol) => format_protocol(protocol),
    }
}

fn format_function(function: &Function) -> String {
    let params = function
        .params
        .iter()
        .map(format_param)
        .collect::<Vec<_>>()
        .join(", ");
    let return_type = function
        .return_type
        .as_ref()
        .map(|ty| format!(" -> {}", format_type(ty)))
        .unwrap_or_default();
    format!(
        "fn {}({params}){return_type} {{\n{}\n}}",
        function.name,
        format_block(&function.body, 1)
    )
}

fn format_class(class: &Class) -> String {
    let conforms = if class.conforms_to.is_empty() {
        String::new()
    } else {
        format!(": {}", class.conforms_to.join(", "))
    };
    let members = class
        .members
        .iter()
        .map(|member| format_class_member(member, 1))
        .collect::<Vec<_>>()
        .join("\n\n");
    format!("class {}{conforms} {{\n{members}\n}}", class.name)
}

fn format_protocol(protocol: &Protocol) -> String {
    let requirements = protocol
        .requirements
        .iter()
        .map(|requirement| match requirement {
            ProtocolRequirement::Message(selector) => {
                format!("    msg {};", format_method_selector(selector))
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("protocol {} {{\n{requirements}\n}}", protocol.name)
}

fn format_class_member(member: &ClassMember, indent: usize) -> String {
    let pad = "    ".repeat(indent);
    match member {
        ClassMember::Field(field) => {
            let default = field
                .default
                .as_ref()
                .map(|expr| format!(" = {}", format_expr(expr)))
                .unwrap_or_default();
            format!(
                "{pad}var {}: {}{default};",
                field.name,
                format_type(&field.ty)
            )
        }
        ClassMember::Init(init) => {
            let params = init
                .params
                .iter()
                .map(format_param)
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "{pad}init {params} {{\n{}\n{pad}}}",
                format_block(&init.body, indent + 1)
            )
        }
        ClassMember::Message(method) => format!(
            "{pad}msg {}{} {{\n{}\n{pad}}}",
            format_method_selector(&method.selector),
            method
                .return_type
                .as_ref()
                .map(|ty| format!(" -> {}", format_type(ty)))
                .unwrap_or_default(),
            format_block(&method.body, indent + 1)
        ),
    }
}

fn format_block(block: &Block, indent: usize) -> String {
    block
        .statements
        .iter()
        .map(|stmt| format_stmt(stmt, indent))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_stmt(stmt: &Stmt, indent: usize) -> String {
    let pad = "    ".repeat(indent);
    match stmt {
        Stmt::Let { name, value } => format!("{pad}let {name} = {};", format_expr(value)),
        Stmt::TryLet { name, value } => format!("{pad}let {name} = try {};", format_expr(value)),
        Stmt::Assign { target, value } => {
            format!("{pad}{} = {};", format_expr(target), format_expr(value))
        }
        Stmt::Return(Some(value)) => format!("{pad}return {};", format_expr(value)),
        Stmt::Return(None) => format!("{pad}return;"),
        Stmt::Expr(expr) => format!("{pad}{};", format_expr(expr)),
        Stmt::If {
            condition,
            then_block,
            else_block,
        } => {
            let then_text = format_block(then_block, indent + 1);
            match else_block {
                Some(else_block) => format!(
                    "{pad}if {} {{\n{then_text}\n{pad}}} else {{\n{}\n{pad}}}",
                    format_expr(condition),
                    format_block(else_block, indent + 1)
                ),
                None => format!(
                    "{pad}if {} {{\n{then_text}\n{pad}}}",
                    format_expr(condition)
                ),
            }
        }
        Stmt::While { condition, body } => format!(
            "{pad}while {} {{\n{}\n{pad}}}",
            format_expr(condition),
            format_block(body, indent + 1)
        ),
    }
}

fn format_expr(expr: &Expr) -> String {
    match expr {
        Expr::Ident(name) => name.clone(),
        Expr::Member { base, field } => format!("{}.{}", format_expr(base), field),
        Expr::String(value) => format_string_literal(value),
        Expr::Bool(value) => value.to_string(),
        Expr::Number(value) => value.to_string(),
        Expr::Call { callee, args } => format!(
            "{}({})",
            format_expr(callee),
            args.iter().map(format_expr).collect::<Vec<_>>().join(", ")
        ),
        Expr::KeywordConstruct { callee, selector } => {
            format!("{callee} {}", format_selector(selector))
        }
        Expr::MessageSend { receiver, selector } => {
            format!("[{} {}]", format_expr(receiver), format_selector(selector))
        }
    }
}

fn format_selector(selector: &Selector) -> String {
    selector
        .pieces
        .iter()
        .map(|piece| match &piece.argument {
            Some(argument) => format!("{}: {}", piece.label, format_expr(argument)),
            None => piece.label.clone(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_method_selector(selector: &MethodSelector) -> String {
    selector
        .pieces
        .iter()
        .map(|piece| match &piece.parameter {
            Some(param) if param.name == "value" && selector.pieces.len() == 1 => {
                format!("{}: {}", piece.label, format_type(&param.ty))
            }
            Some(param) => format!("{} {}: {}", piece.label, param.name, format_type(&param.ty)),
            None => piece.label.clone(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn format_param(param: &Param) -> String {
    let name = match &param.external_label {
        Some(label) => format!("{label} {}", param.name),
        None => param.name.clone(),
    };
    format!("{name}: {}", format_type(&param.ty))
}

fn format_type(ty: &TypeRef) -> String {
    let borrow = if ty.mutable_borrow {
        "&mut "
    } else if ty.immutable_borrow {
        "&"
    } else {
        ""
    };
    let args = if ty.args.is_empty() {
        String::new()
    } else {
        format!(
            "<{}>",
            ty.args
                .iter()
                .map(format_type)
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    format!("{borrow}{}{args}", ty.name)
}

fn format_string_literal(value: &str) -> String {
    let mut escaped = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            other => escaped.push(other),
        }
    }
    escaped.push('"');
    escaped
}

fn format_directive_file(source: &str) -> String {
    let mut lines = Vec::new();
    let mut previous_blank = false;
    for raw_line in source.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            if !previous_blank && !lines.is_empty() {
                lines.push(String::new());
            }
            previous_blank = true;
        } else {
            lines.push(line.to_string());
            previous_blank = false;
        }
    }
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    format!("{}\n", lines.join("\n"))
}

fn write_release_manifest(package: &PackageManifest) {
    let out_dir = Path::new("build/release");
    if let Err(error) = fs::create_dir_all(out_dir) {
        eprintln!("failed to create {}: {error}", out_dir.display());
        process::exit(1);
    }

    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let output = out_dir.join(format!("{name}-{version}.release"));
    let package_digest = package_source_digest(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    let body = release_manifest_body_for_digest(package, &package_digest);
    if let Err(error) = report_output::write_atomic(&output, body.as_bytes()) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }
    println!("release record written: {}", output.display());
}

fn release_manifest_body_for_digest(package: &PackageManifest, package_digest: &str) -> String {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let bench_report = format!("build/bench/{name}-{version}.bench.csv");
    let load_report = format!("build/load/{name}-{version}.load.csv");
    let security_report = format!("build/security/{name}-{version}.security");
    let install_manifest = install_manifest_path(package).to_string_lossy().to_string();
    let runtime_boundary = runtime_boundary_path(name, version)
        .to_string_lossy()
        .to_string();
    let lsp_info = lsp_info_path().to_string_lossy().to_string();
    let symbol_index = symbol_index_path(package).to_string_lossy().to_string();
    format!(
        "name={name}\nversion={version}\npackage_sha256={package_digest}\nsources={}\nharnesses={}\nassets={}\nlinked_typecheck_sets={}\nmodels={}\nprofiles={}\nir_artifacts={}\nbytecode_artifacts={}\nbench_report={bench_report}\nload_report={load_report}\nsecurity_report={security_report}\ninstall_manifest={install_manifest}\nruntime_boundary={runtime_boundary}\nlsp_info={lsp_info}\nsymbol_index={symbol_index}\nstatus=ready\n",
        package.sources.len(),
        package.harnesses.len(),
        package.assets.len(),
        package.typecheck_sets.len(),
        package.models.len(),
        package.profiles.len(),
        package.sources.len(),
        package.sources.len()
    )
}

fn install_package(package: &PackageManifest) {
    if !compiler_bytecode_artifact_path().exists() {
        build_package(package);
    }

    let install_root = package_install_root(package);
    let install_bin = install_root.join("bin");
    let install_lib = install_root.join("lib");
    let bundle_root = install_root.join("package");
    if let Err(error) = fs::create_dir_all(&install_bin) {
        eprintln!("failed to create {}: {error}", install_bin.display());
        process::exit(1);
    }
    if let Err(error) = fs::create_dir_all(&install_lib) {
        eprintln!("failed to create {}: {error}", install_lib.display());
        process::exit(1);
    }

    install_package_bundle(package, &bundle_root);

    write_runtime_boundary(package);

    let current_exe = env::current_exe()
        .map_err(|error| format!("failed to locate active command: {error}"))
        .unwrap_or_else(|message| {
            eprintln!("{message}");
            process::exit(1);
        });
    let installed_command = install_lib.join("oox-command");
    if let Err(error) = fs::copy(&current_exe, &installed_command) {
        eprintln!(
            "failed to install command {}: {error}",
            installed_command.display()
        );
        process::exit(1);
    }
    make_executable(&installed_command);

    let launcher = install_bin.join("oox");
    let body = install_launcher_body("../lib/oox-command");
    if let Err(error) = fs::write(&launcher, body) {
        eprintln!("failed to write {}: {error}", launcher.display());
        process::exit(1);
    }
    make_executable(&launcher);

    let install_manifest = install_manifest_path(package);
    let install_manifest_body = install_manifest_body(package);
    if let Err(error) = report_output::write_atomic(&install_manifest, install_manifest_body.as_bytes()) {
        eprintln!("failed to write {}: {error}", install_manifest.display());
        process::exit(1);
    }

    println!("install ready: {}", install_root.display());
    println!("install command: {}", launcher.display());
    println!("install manifest: {}", install_manifest.display());
}

fn verify_install_or_exit(package: &PackageManifest) {
    let launcher = package_install_root(package).join("bin/oox");
    let launcher = fs::canonicalize(&launcher).unwrap_or_else(|error| {
        eprintln!(
            "{}: installed launcher is unavailable; run `objective-oxide install` first ({error})",
            launcher.display()
        );
        process::exit(1);
    });
    let isolated_directory = env::temp_dir();
    let output = run_installed_launcher_or_exit(
        &launcher,
        &isolated_directory,
        ["vm-artifact", "examples/hello.oox"],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout != "Hello from Objective Oxide\n" {
        eprintln!(
            "{}: installed launcher returned unexpected artifact output: {stdout:?}",
            launcher.display()
        );
        process::exit(1);
    }
    let output = run_installed_launcher_or_exit(
        &launcher,
        &isolated_directory,
        ["verify-compiler-artifact"],
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !stdout.contains("compiler artifact verify complete:")
        || !stdout.contains("reproduced exactly")
    {
        eprintln!(
            "{}: installed launcher did not verify the bundled compiler artifact: {stdout:?}",
            launcher.display()
        );
        process::exit(1);
    }
    let output = run_installed_launcher_or_exit(&launcher, &isolated_directory, ["host-abi"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !stdout.contains("host ABI: runtime/host-abi-v1.manifest")
        || !stdout.contains("runtime: phase 2,")
    {
        eprintln!(
            "{}: installed launcher did not report its bundled host ABI: {stdout:?}",
            launcher.display()
        );
        process::exit(1);
    }
    println!(
        "install verify complete: launcher artifact execution, self-reproduction, and host ABI report passed from {}",
        isolated_directory.display()
    );
}

fn run_installed_launcher_or_exit<const N: usize>(
    launcher: &Path,
    isolated_directory: &Path,
    args: [&str; N],
) -> std::process::Output {
    let output = Command::new(launcher)
        .args(args)
        .current_dir(isolated_directory)
        .output()
        .unwrap_or_else(|error| {
            eprintln!(
                "{}: failed to run installed launcher: {error}",
                launcher.display()
            );
            process::exit(1);
        });
    if !output.status.success() {
        eprintln!("{}: installed launcher check failed", launcher.display());
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
        process::exit(1);
    }
    output
}

fn install_package_bundle(package: &PackageManifest, bundle_root: &Path) {
    if let Err(error) = write_package_bundle(package, Path::new("."), bundle_root) {
        eprintln!("{error}");
        process::exit(1);
    }
}

fn package_bundle_paths(package: &PackageManifest) -> Vec<String> {
    let mut paths = vec!["oox.pkg".to_string()];
    paths.extend(package_runtime_support_paths(package));
    paths.extend(package.sources.iter().cloned());
    paths.extend(package.harnesses.iter().cloned());
    paths.extend(package.assets.iter().cloned());
    paths.extend(package.typecheck_sets.iter().flatten().cloned());
    paths.push(host_abi_manifest_path().to_string_lossy().to_string());
    if let Some(harness) = &package.serve_harness {
        paths.push(harness.clone());
    }
    paths.extend(package.sources.iter().map(|source| {
        Path::new("build/bytecode").join(bytecode_output_name(source)).to_string_lossy().to_string()
    }));
    paths.sort();
    paths.dedup();
    paths
}

fn write_package_bundle(package: &PackageManifest, source_root: &Path, bundle_root: &Path) -> Result<(), String> {
    let paths = package_bundle_paths(package);
    if paths.iter().any(|path| !valid_package_relative_path(path)) {
        return Err("invalid install bundle path: expected canonical package-relative components".into());
    }
    for path in paths {
        let source = source_root.join(&path);
        let destination = bundle_root.join(&path);
        copy_regular_bundle_file(&source, &destination)
            .map_err(|error| format!("failed to bundle {} to {}: {error}", source.display(), destination.display()))?;
    }
    Ok(())
}

fn copy_regular_bundle_file(source: &Path, destination: &Path) -> io::Result<u64> {
    let (mut input, metadata) = open_regular_evidence_file(source)?;
    if fs::canonicalize(source).ok().zip(fs::canonicalize(destination).ok())
        .is_some_and(|(source, destination)| source == destination)
    {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "bundle source and destination must differ"));
    }
    if fs::symlink_metadata(destination).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "bundle destination must not be a symlink"));
    }
    let parent = destination.parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid bundle destination"))?;
    fs::create_dir_all(parent)?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW).mode(0o600);
    }
    let mut output = options.open(destination)?;
    let destination_metadata = output.metadata()?;
    if !destination_metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "bundle destination must be a regular file"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if destination_metadata.nlink() != 1 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "bundle destination must have exactly one link"));
        }
        if metadata.dev() == destination_metadata.dev() && metadata.ino() == destination_metadata.ino() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "bundle source and destination must differ"));
        }
    }
    output.set_len(0)?;
    let copied = io::copy(&mut input, &mut output)?;
    output.set_permissions(metadata.permissions())?;
    Ok(copied)
}

fn package_install_root(package: &PackageManifest) -> PathBuf {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    Path::new("build/install").join(format!("{name}-{version}"))
}

fn install_manifest_path(package: &PackageManifest) -> PathBuf {
    package_install_root(package).join("manifest.txt")
}

fn install_manifest_body(package: &PackageManifest) -> String {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let install_root = package_install_root(package);
    let runtime_boundary = runtime_boundary_path(name, version);
    let release_manifest = Path::new("build/release").join(format!("{name}-{version}.release"));
    let security_report = Path::new("build/security").join(format!("{name}-{version}.security"));
    let bench_report = Path::new("build/bench").join(format!("{name}-{version}.bench.csv"));
    let load_report = Path::new("build/load").join(format!("{name}-{version}.load.csv"));
    let package_digest = artifact_package_digest(package);
    let launcher = install_root.join("bin/oox");
    let command = install_root.join("lib/oox-command");
    let bundle_root = install_root.join("package");
    let bundle_manifest = bundle_root.join("oox.pkg");
    let compiler_artifact = bundle_root.join(compiler_bytecode_artifact_path());
    let host_abi_manifest = bundle_root.join(host_abi_manifest_path());
    let launcher_digest = artifact_file_digest(&launcher);
    let command_digest = artifact_file_digest(&command);
    format!(
        "name={name}\nversion={version}\npackage_sha256={package_digest}\ncommand_version={COMMAND_VERSION}\ninstall_root={}\nlauncher={}\nlauncher_sha256={launcher_digest}\ncommand={}\ncommand_sha256={command_digest}\nbundle_root={}\nbundle_manifest={}\ncompiler_artifact={}\ncompiler_artifact_sha256={}\nhost_abi_manifest={}\nhost_abi_manifest_sha256={}\nruntime_boundary={}\nrelease_manifest={}\nsecurity_report={}\nbench_report={}\nload_report={}\nsources={}\nharnesses={}\nassets={}\nmodels={}\nstatus=installed\n",
        install_root.display(),
        launcher.display(),
        command.display(),
        bundle_root.display(),
        bundle_manifest.display(),
        compiler_artifact.display(),
        artifact_file_digest(&compiler_artifact),
        host_abi_manifest.display(),
        artifact_file_digest(&host_abi_manifest),
        runtime_boundary.display(),
        release_manifest.display(),
        security_report.display(),
        bench_report.display(),
        load_report.display(),
        package.sources.len(),
        package.harnesses.len(),
        package.assets.len(),
        package.models.len()
    )
}

fn write_runtime_boundary(package: &PackageManifest) {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let path = runtime_boundary_path(name, version);
    if let Err(error) = publish_runtime_boundary_at(package, &path) {
        eprintln!("failed to write {}: {error}", path.display());
        process::exit(1);
    }
}

fn publish_runtime_boundary_at(package: &PackageManifest, path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    report_output::write_atomic(path, runtime_boundary_body(package).as_bytes())
}

fn runtime_boundary_path(name: &str, version: &str) -> PathBuf {
    Path::new("build/runtime-boundary").join(format!("{name}-{version}.boundary"))
}

fn host_abi_manifest_path() -> PathBuf {
    PathBuf::from(HOST_ABI_MANIFEST_RELATIVE_PATH)
}

fn host_abi_manifest_is_valid(path: &Path) -> bool {
    let Ok(fields) = read_host_abi_file(path) else {
        return false;
    };
    host_abi_fields_are_valid(path, &fields)
}

fn host_abi_fields_are_valid(path: &Path, fields: &HashMap<String, String>) -> bool {
    let required = [
        "compiler",
        "runtime",
        "server",
        "filesystem",
        "configuration",
        "time_random",
        "database",
        "models",
        "jobs",
        "media",
        "cluster",
        "packaging",
    ];
    fields.get("format_version").map(String::as_str) == Some(HOST_ABI_MANIFEST_VERSION)
        && fields.get("implementation").map(String::as_str) == Some("rust-bootstrap")
        && fields.get("status").map(String::as_str) == Some("migration-in-progress")
        && fields.keys().filter_map(|key| key.strip_prefix("capability."))
            .all(|name| required.contains(&name))
        && required.iter().all(|name| {
            let capability = format!("capability.{name}");
            let removal_phase = format!("removal_phase.{name}");
            let arguments = format!("arguments.{name}");
            let results = format!("results.{name}");
            let failures = format!("failures.{name}");
            let limits = format!("limits.{name}");
            let platforms = format!("platforms.{name}");
            let owner = format!("owner.{name}");
            let contract_harness = format!("contract_harness.{name}");
            [capability, arguments, results, failures, limits, platforms, owner]
                .iter().all(|key| fields.get(key).is_some_and(|value| !value.trim().is_empty()))
                && fields.get(&removal_phase).is_some_and(|value| {
                    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
                        && value.parse::<u32>().is_ok_and(|phase| phase > 0)
                })
                && fields
                    .get(&contract_harness)
                    .is_some_and(|value| host_abi_contract_harness_is_valid(path, value))
        })
}

fn host_abi_contract_harness_is_valid(manifest_path: &Path, harness: &str) -> bool {
    let harness_path = Path::new(harness);
    if harness_path
        .extension()
        .and_then(|extension| extension.to_str())
        != Some("ooxh")
        || harness_path.is_absolute()
        || harness_path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return false;
    }
    manifest_path
        .parent()
        .and_then(Path::parent)
        .is_some_and(|package_root| {
            objective_oxide::validate_contract_harness(package_root.join(harness_path)).is_ok()
        })
}

fn host_abi_report(path: &Path) -> Result<String, String> {
    let fields = read_host_abi_file(path)?;
    if !host_abi_fields_are_valid(path, &fields) {
        return Err(format!("{}: invalid host ABI manifest", path.display()));
    }
    let mut capabilities = fields
        .iter()
        .filter_map(|(key, value)| {
            key.strip_prefix("capability.")
                .map(|name| (name, value.as_str()))
        })
        .collect::<Vec<_>>();
    capabilities.sort_by_key(|(name, _)| *name);
    let mut lines = vec![format!(
        "host ABI: {} format={} implementation={}",
        path.display(),
        fields.get("format_version").unwrap(),
        fields.get("implementation").unwrap()
    )];
    for (name, detail) in capabilities {
        let phase = fields
            .get(&format!("removal_phase.{name}"))
            .expect("validated host ABI manifest must have removal phase");
        let platforms = fields
            .get(&format!("platforms.{name}"))
            .expect("validated host ABI manifest must have platforms");
        let owner = fields
            .get(&format!("owner.{name}"))
            .expect("validated host ABI manifest must have owner");
        lines.push(format!(
            "{name}: phase {phase}, owner {owner}, platforms {platforms}: {detail}"
        ));
        for field in ["arguments", "results", "failures", "limits"] {
            let value = fields
                .get(&format!("{field}.{name}"))
                .expect("validated host ABI manifest must have contract detail");
            lines.push(format!("  {field}: {value}"));
        }
        let contract_harness = fields
            .get(&format!("contract_harness.{name}"))
            .expect("validated host ABI manifest must have contract harness");
        lines.push(format!("  contract_harness: {contract_harness}"));
    }
    Ok(format!("{}\n", lines.join("\n")))
}

fn print_host_abi_or_exit() {
    let path = host_abi_manifest_path();
    match host_abi_report(&path) {
        Ok(report) => print!("{report}"),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

fn runtime_boundary_body(package: &PackageManifest) -> String {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let profile = package.active_profile.as_deref().unwrap_or("default");
    let package_digest = artifact_package_digest(package);
    let compiler_artifact = compiler_bytecode_artifact_path();
    let compiler_artifact_digest = artifact_file_digest(&compiler_artifact);
    let host_abi_manifest = host_abi_manifest_path();
    let host_abi_manifest_digest = artifact_file_digest(&host_abi_manifest);
    format!(
        "format_version={RUNTIME_BOUNDARY_VERSION}\ncommand_version={COMMAND_VERSION}\npackage_name={name}\npackage_version={version}\npackage_sha256={package_digest}\nactive_profile={profile}\ncompiler_artifact={}\ncompiler_artifact_sha256={compiler_artifact_digest}\ncompiler_artifact_producer=oox-bootstrap\nhost_abi_manifest={}\nhost_abi_manifest_sha256={host_abi_manifest_digest}\nsources={}\nharnesses={}\nassets={}\nmodels={}\n",
        compiler_artifact.display(),
        host_abi_manifest.display(),
        package.sources.len(),
        package.harnesses.len(),
        package.assets.len(),
        package.models.len()
    )
}

fn artifact_package_digest(package: &PackageManifest) -> String {
    package_source_digest(package).unwrap_or_else(|_| "unavailable".to_string())
}

fn artifact_file_digest(path: &Path) -> String {
    open_regular_evidence_file(path)
        .and_then(|(mut file, _)| artifact_reader_digest(&mut file))
        .unwrap_or_else(|_| "unavailable".to_string())
}

fn artifact_reader_digest(reader: &mut impl Read) -> io::Result<String> {
    let mut hasher = Sha256::new();
    update_digest_reader(reader, &mut hasher)?;
    Ok(hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

fn update_digest_reader(reader: &mut impl Read, hasher: &mut Sha256) -> io::Result<()> {
    let mut buffer = [0u8; 64 * 1024];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => hasher.update(&buffer[..count]),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn recorded_artifact_digest_matches(path: &Path, recorded: Option<&str>) -> bool {
    let Some(recorded) = recorded else { return false; };
    recorded.len() == 64
        && recorded.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        && path.is_file()
        && artifact_file_digest(path) == recorded
}

fn install_launcher_body(command_path: &str) -> String {
    format!(
        "#!/usr/bin/env sh\nset -eu\nDIR=$(CDPATH= cd -- \"$(dirname -- \"$0\")\" && pwd)\nSCRIPT_SERVER=0\nSCRIPT_PATH=\nif [ \"${{1-}}\" = \"serve\" ]; then\n  for argument in \"$@\"; do\n    case \"$argument\" in\n      *.oox) SCRIPT_SERVER=1; SCRIPT_PATH=$argument ;;\n    esac\n  done\nfi\nif [ -f \"$DIR\"/../package/oox.pkg ]; then\n  if [ \"$SCRIPT_SERVER\" -eq 0 ] || [ ! -f \"$SCRIPT_PATH\" ]; then\n    cd \"$DIR\"/../package\n  fi\nfi\nexec \"$DIR\"/{} \"$@\"\n",
        shell_quote(command_path)
    )
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

fn make_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let Ok(metadata) = fs::metadata(path) else {
            return;
        };
        let mut permissions = metadata.permissions();
        permissions.set_mode(0o755);
        let _ = fs::set_permissions(path, permissions);
    }
}

fn print_usage() {
    eprintln!("usage:");
    eprintln!("  objective-oxide new <project-dir>");
    eprintln!("  objective-oxide build");
    eprintln!("  objective-oxide test");
    eprintln!("  objective-oxide typecheck");
    eprintln!("  objective-oxide typecheck-set <source.oox> [source.oox ...]");
    eprintln!("  objective-oxide doctor");
    eprintln!("  objective-oxide docs");
    eprintln!("  objective-oxide symbols");
    eprintln!("  objective-oxide source-digest");
    eprintln!("  objective-oxide lsp-info");
    eprintln!("  objective-oxide lsp --stdio");
    eprintln!("  objective-oxide fmt [--check]");
    eprintln!("  objective-oxide release");
    eprintln!("  objective-oxide install");
    eprintln!("  objective-oxide security-audit");
    eprintln!("  objective-oxide release-audit [--json]");
    eprintln!("  objective-oxide release-refresh");
    eprintln!("  objective-oxide bench");
    eprintln!("  objective-oxide load-test");
    eprintln!("  objective-oxide staging-audit <evidence-dir>");
    eprintln!("  objective-oxide serve [<app.oox>] [--compiled] [--skip-model-hydration]");
    eprintln!("  objective-oxide host-abi");
    eprintln!("  objective-oxide parse <source.oox>");
    eprintln!("  objective-oxide run <source.oox> [--harness <profile.ooxh>]");
    eprintln!("  objective-oxide compile <source.oox>");
    eprintln!("  objective-oxide bytecode <source.oox>");
    eprintln!("  objective-oxide vm <source.oox>");
    eprintln!("  objective-oxide vm-bootstrap <source.oox> [--harness <profile.ooxh>]");
    eprintln!("  objective-oxide vm-artifact <source.oox> [--harness <profile.ooxh>]");
    eprintln!("  objective-oxide verify-compiler-artifact");
    eprintln!("  objective-oxide verify-install");
    eprintln!("  objective-oxide harness <suite.ooxh> [suite.ooxh ...]");
}

#[cfg(test)]
mod tests {
    #[test]
    fn release_refresh_only_allows_stale_records_and_leaves_installation_auditable() {
        let stale = ["release_package_digest", "release_sources", "release_assets",
            "release_harnesses", "release_ir_artifacts", "release_bytecode_artifacts",
            "runtime_boundary", "install_manifest"];
        let checks = stale.iter().map(|id| release_check(id, false, "stale".into())).collect::<Vec<_>>();
        assert!(release_refresh_blockers(&checks).is_empty());
        for id in ["release_manifest", "release_status", "release_name", "release_version",
            "compiler_self_reproduction", "compiler_package_artifacts", "bench_report",
            "load_report", "security_report", "lsp_info", "symbol_index", "future_gate"] {
            let mut guarded = stale.iter().map(|id| release_check(id, false, "stale".into())).collect::<Vec<_>>();
            guarded.push(release_check(id, false, "failed".into()));
            assert_eq!(release_refresh_blockers(&guarded), vec![id]);
            guarded.last_mut().unwrap().ok = true;
            assert!(release_refresh_blockers(&guarded).is_empty());
        }
        assert!(checks.iter().all(|check| !check.ok));
    }

    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn package_configuration_metadata_excludes_values_and_reference_names() {
        let package = PackageManifest {
            settings: vec![("key".into(), "PRIVATE_PUBLIC_VALUE".into())],
            secrets: vec![("token".into(), "PRIVATE_ENV_REFERENCE".into())],
            profiles: vec![ProfileManifest { name: "local".into(),
                settings: vec![("key".into(), "PRIVATE_PROFILE_VALUE".into())],
                secrets: vec![("token".into(), "PRIVATE_PROFILE_REFERENCE".into())] }],
            ..PackageManifest::default()
        };
        let (records, bindings) = package_configuration_metadata(&package);
        assert!(!records.contains("PRIVATE_"));
        assert_eq!(bindings.len(), 4);
        assert_eq!(bindings[0], ("key", "PRIVATE_PUBLIC_VALUE", false));
        for row in records.lines() {
            let value: serde_json::Value = serde_json::from_str(row).unwrap();
            assert!(value.get("value").is_none());
        }
    }

    #[test]
    fn package_configuration_selection_refuses_forged_indices_keys_and_status() {
        let bindings = [("a", "public", false), ("a", "PRIVATE_REF", true), ("b", "other", false)];
        let valid = serde_json::json!({"kind":"native-package-configuration-selection", "formatVersion":1,
            "valid":true, "error":"", "bindings":{"a":1,"b":2}});
        let (settings, secrets) = decode_package_configuration_selection(&valid, &bindings).unwrap();
        assert_eq!(settings, HashMap::from([("b".into(), "other".into())]));
        assert_eq!(secrets, BTreeMap::from([("a".into(), "PRIVATE_REF".into())]));
        for selected in [serde_json::json!({"a":3}), serde_json::json!({"a":-1}),
            serde_json::json!({"a":"1"}), serde_json::json!({"a":1.5}),
            serde_json::json!({"a":18446744073709551615u64}), serde_json::json!({"forged":1}),
            serde_json::json!({"a":1,"b":1}), serde_json::json!([1,2]), serde_json::Value::Null] {
            let mut report = valid.clone(); report["bindings"] = selected;
            let error = decode_package_configuration_selection(&report, &bindings).unwrap_err();
            assert!(!error.contains("PRIVATE_REF"));
        }
        for (key, value) in [("kind", serde_json::json!("other")), ("formatVersion", serde_json::json!(2)),
            ("valid", serde_json::json!("true")), ("error", serde_json::json!("unexpected"))] {
            let mut report = valid.clone(); report[key] = value;
            assert!(decode_package_configuration_selection(&report, &bindings).is_err());
        }
    }

    #[test]
    fn package_profiles_merge_settings_and_existing_secret_refs() {
        let path = temp_manifest_path("profile");
        let source = r#"
name "demo"
version "0.1.0"
main "examples/hello.oox"
example "examples/hello.oox"
active_profile "local"
set server.max_request_bytes "64"
secret secret.home "HOME"

profile "local"
set media.max_bytes "32"
"#;
        fs::write(&path, source).unwrap();

        let package = load_package(path.to_str().unwrap()).unwrap();
        let options = package_runtime_options(&package).unwrap();

        assert_eq!(
            options.settings.get("server.max_request_bytes"),
            Some(&"64".to_string())
        );
        assert_eq!(
            options.settings.get("media.max_bytes"),
            Some(&"32".to_string())
        );
        assert!(!options.settings.contains_key("secret.home"));
        assert!(options.secrets.get("secret.home").is_some());

        let _ = fs::remove_file(path);
    }

    #[test]
    fn package_profile_missing_secret_does_not_inherit_base_value() {
        let path = temp_manifest_path("missing-secret-overlay");
        let absent = format!("OOX_MISSING_SECRET_{:032X}", rand::random::<u128>());
        assert!(env::var_os(&absent).is_none());
        let source = format!("name \"demo\"\nversion \"0.1.0\"\nmain \"examples/hello.oox\"\nexample \"examples/hello.oox\"\nactive_profile \"production\"\nset session.secret \"0123456789abcdef0123456789abcdef\"\nprofile \"production\"\nsecret session.secret \"{absent}\"\n");
        fs::write(&path, source).unwrap();
        let package = load_package(path.to_str().unwrap()).unwrap();
        let options = package_runtime_options(&package).unwrap();
        fs::remove_file(path).unwrap();
        assert!(!options.settings.contains_key("session.secret"), "an unset selected secret must remove the base value");
        let program = Parser::new("fn main() { println(Session.issue(\"fixture-user\")); }").unwrap().parse_program().unwrap();
        let mut runtime = Runtime::with_options(&program, options);
        let error = runtime.run_main().unwrap_err();
        assert_eq!(error.message, "session.secret requires a trusted secret binding of at least 32 bytes");
        assert!(runtime.take_output().is_empty());
    }

    #[test]
    fn package_secret_overlays_resolve_only_effective_references() {
        let cases = [
            ("set model.vision \"base-public\"", "secret model.vision \"MISSING\"", None, None, vec!["MISSING"]),
            ("secret model.vision \"BASE\"", "secret model.vision \"MISSING\"", None, None, vec!["MISSING"]),
            ("secret model.vision \"BASE\"", "set model.vision \"profile-public\"", None, Some("profile-public"), vec![]),
            ("set model.vision \"base-public\"", "secret model.vision \"NEW\"", Some("new-fixture"), Some("new-fixture"), vec!["NEW"]),
            ("secret model.vision \"BASE\"", "secret model.vision \"NEW\"", Some("new-fixture"), Some("new-fixture"), vec!["NEW"]),
            ("secret model.vision \"BASE\"", "", None, Some("base-fixture"), vec!["BASE"]),
            ("", "secret model.vision \"MISSING\"", None, None, vec!["MISSING"]),
            ("set model.vision \"base-public\"", "", None, Some("base-public"), vec![]),
            ("", "secret model.vision \"NEW\"", Some(""), Some(""), vec!["NEW"]),
            ("", "secret model.vision \"NEW\"", Some(" raw\0value\n雪 "), Some(" raw\0value\n雪 "), vec!["NEW"]),
        ];
        for (index, (base, selected, value, expected, expected_reads)) in cases.into_iter().enumerate() {
            let path = temp_manifest_path("secret-overlay-matrix");
            let source = format!("name \"demo\"\nversion \"0.1.0\"\nmain \"examples/hello.oox\"\nexample \"examples/hello.oox\"\nactive_profile \"selected\"\n{base}\nprofile \"selected\"\n{selected}\nprofile \"unselected\"\nsecret secret.unselected \"UNSELECTED\"\n");
            fs::write(&path, source).unwrap();
            let package = load_package(path.to_str().unwrap()).unwrap();
            fs::remove_file(path).unwrap();
            let mut reads = Vec::new();
            let options = package_runtime_options_with_secret_lookup(&package, |name| {
                reads.push(name.to_owned());
                match name {
                    "BASE" => Ok("base-fixture".into()),
                    "NEW" => value.map(str::to_owned).ok_or(env::VarError::NotPresent),
                    "MISSING" => Err(env::VarError::NotPresent),
                    _ => panic!("unselected reference was resolved"),
                }
            }).unwrap();
            assert_eq!(options.secrets.get("model.vision").or_else(|| options.settings.get("model.vision")).map(String::as_str), expected, "case {index}");
            if !expected_reads.is_empty() { assert!(!options.settings.contains_key("model.vision")); }
            assert_eq!(reads, expected_reads, "case {index}");
        }
    }

    #[test]
    #[cfg(unix)]
    fn package_secret_non_utf8_values_fail_with_redacted_deterministic_errors() {
        use std::os::unix::ffi::OsStringExt;
        let path = temp_manifest_path("secret-invalid-utf8");
        fs::write(&path, "name \"demo\"\nversion \"0.1.0\"\nmain \"examples/hello.oox\"\nexample \"examples/hello.oox\"\nsecret zeta \"Z\"\nsecret alpha \"A\"\n").unwrap();
        let package = load_package(path.to_str().unwrap()).unwrap();
        fs::remove_file(path).unwrap();
        let mut reads = Vec::new();
        let error = package_runtime_options_with_secret_lookup(&package, |name| {
            reads.push(name.to_owned());
            Err(env::VarError::NotUnicode(std::ffi::OsString::from_vec(b"private-fixture\xff".to_vec())))
        }).unwrap_err();
        assert_eq!(reads, ["A"]);
        assert_eq!(error, "secret `alpha` requires a UTF-8 environment value");
        assert!(!error.contains("private-fixture"));
    }

    #[test]
    fn package_secret_lookup_waits_for_profile_validation() {
        let path = temp_manifest_path("secret-invalid-profile");
        fs::write(&path, "name \"demo\"\nversion \"0.1.0\"\nmain \"examples/hello.oox\"\nexample \"examples/hello.oox\"\nactive_profile \"missing\"\nsecret policy \"NOT_TO_BE_READ\"\n").unwrap();
        let rejection = load_package(path.to_str().unwrap()).unwrap_err();
        assert!(rejection.ends_with("unknown active profile"));
        assert!(!rejection.contains("NOT_TO_BE_READ"));
        let package = PackageManifest {
            active_profile: Some("missing".into()), secrets: vec![("policy".into(), "NOT_TO_BE_READ".into())],
            ..PackageManifest::default()
        };
        fs::remove_file(path).unwrap();
        let error = package_runtime_options_with_secret_lookup(&package, |_| panic!("lookup before profile validation")).unwrap_err();
        assert_eq!(error, "oox.pkg: unknown active profile");
    }

    #[test]
    fn package_profiles_report_unknown_active_profile() {
        let path = temp_manifest_path("missing-profile");
        let source = r#"
name "demo"
version "0.1.0"
main "examples/hello.oox"
example "examples/hello.oox"
active_profile "production"

profile "local"
set media.max_bytes "32"
"#;
        fs::write(&path, source).unwrap();

        let rejection = load_package(path.to_str().unwrap()).unwrap_err();
        assert!(rejection.ends_with("unknown active profile"));
        assert!(!rejection.contains("production"));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn formats_oox_source_from_ast() {
        let source = r#"fn main(){println("hi");}"#;
        assert_eq!(
            format_oox_source("inline.oox", source).unwrap(),
            "fn main() {\n    println(\"hi\");\n}\n"
        );
    }

    #[test]
    fn formatter_preserves_value_parameter_names_in_multipart_methods() {
        let source = "class FormatterFixture { msg first value: Number other suffix: Number -> Number { return value; } msg second prefix: Number other value: Number -> Number { return value; } }";
        let formatted = format_oox_source("inline.oox", source).unwrap();
        assert!(formatted.contains("msg first value: Number other suffix: Number"));
        assert!(formatted.contains("msg second prefix: Number other value: Number"));
        Parser::new(&formatted).unwrap().parse_program().unwrap();
        assert_eq!(format_oox_source("inline.oox", &formatted).unwrap(), formatted);
    }

    #[test]
    fn formats_directive_files_conservatively() {
        let source = "  name \"demo\"  \n\n\n  source \"examples/hello.oox\"\n";
        assert_eq!(
            format_directive_file(source),
            "name \"demo\"\n\nsource \"examples/hello.oox\"\n"
        );
    }

    #[test]
    fn project_name_from_path_normalizes_directory_names() {
        assert_eq!(
            project_name_from_path(Path::new("My App 01")),
            Some("my-app-01".to_string())
        );
    }

    #[test]
    fn new_project_manifest_declares_runnable_app_shape() {
        let body = new_project_manifest("demo-app");

        assert!(body.contains("name \"demo-app\"\n"));
        assert!(body.contains("main \"src/main.oox\"\n"));
        assert!(body.contains("harness \"harnesses/core.ooxh\"\n"));
        assert!(body.contains("profile \"local\"\n"));
        assert!(body.contains("source \"src/main.oox\"\n"));
    }

    #[test]
    fn new_project_main_exposes_health_route() {
        let body = new_project_main("demo-app");

        assert!(body.contains("fn health(request: Request) -> Response"));
        assert!(body.contains("[app get: \"/healthz\" use: health];"));
        assert!(body.contains("\\\"app\\\":\\\"demo-app\\\""));
    }

    #[test]
    fn lsp_info_body_records_editor_capabilities() {
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("1.2.3".to_string()),
            sources: vec!["src/main.oox".to_string()],
            harnesses: vec!["harnesses/core.ooxh".to_string()],
            ..PackageManifest::default()
        };

        let body = lsp_info_body(&package);

        assert!(body.contains("\"languageId\": \"objective-oxide\""));
        assert!(body.contains("\"name\": \"demo\""));
        assert!(body.contains("\"diagnostics\": true"));
        assert!(body.contains("\"workspaceDiagnostics\": true"));
        assert!(body.contains("\"projectTemplates\": true"));
        assert!(body.contains("\"workspaceSymbols\": true"));
        assert!(body.contains("\"definition\": true"));
        assert!(body.contains("\"completionRanking\": true"));
        assert!(body.contains("\"semanticTokens\": true"));
        assert!(body.contains("\"semanticTokenTypes\""));
        assert!(body.contains("\"sourceCount\": 1"));
        assert!(body.contains("\"harnessCount\": 1"));
        assert!(body.contains("\"transport\": \"stdio\""));
    }

    #[test]
    fn lsp_info_strings_are_valid_json_for_control_and_unicode_names() {
        let name = "demo\0\"\\\n\t雪";
        let version = "1.2.3\r\u{1f}";
        let package = PackageManifest { name: Some(name.into()), version: Some(version.into()), ..PackageManifest::default() };
        let value: serde_json::Value = serde_json::from_str(&lsp_info_body(&package)).unwrap();
        assert_eq!(value["name"], name);
        assert_eq!(value["version"], version);
    }

    #[test]
    fn release_lsp_metadata_is_structural_current_and_fail_closed() {
        let root = temp_import_dir("lsp-audit");
        fs::create_dir_all(root.join(Path::new(HOST_ABI_MANIFEST_RELATIVE_PATH).parent().unwrap())).unwrap();
        fs::write(root.join("oox.pkg"), "name \"demo\"\n").unwrap();
        fs::write(root.join(HOST_ABI_MANIFEST_RELATIVE_PATH), "fixture ABI\n").unwrap();
        let source = root.join("main.oox");
        let info = root.join("editor.json");
        fs::write(&source, "fn main() {}\n").unwrap();
        let package = PackageManifest {
            name: Some("demo".into()), version: Some("1.2.3".into()),
            sources: vec!["main.oox".into()], ..PackageManifest::default()
        };
        let digest = package_source_digest_in_root(&package, &root).unwrap();
        let body = lsp_info_body_for_digest(&package, &digest);
        let value: serde_json::Value = serde_json::from_str(&body).unwrap();
        fs::write(&info, &body).unwrap();
        assert!(lsp_info_matches_package(&fs::read_to_string(&info).unwrap(), &package, &digest));
        fs::write(&info, serde_json::to_string(&value).unwrap()).unwrap();
        assert!(lsp_info_matches_package(&fs::read_to_string(&info).unwrap(), &package, &digest), "formatting must not affect metadata validity");
        let mutations: [(&str, fn(&mut serde_json::Value)); 12] = [
            ("language", |v| v["languageId"] = "other".into()),
            ("name", |v| v["name"] = "other".into()),
            ("version", |v| v["version"] = "old".into()),
            ("source count", |v| v["sourceCount"] = 99.into()),
            ("harness count", |v| v["harnessCount"] = 99.into()),
            ("diagnostics", |v| v["capabilities"]["diagnostics"] = false.into()),
            ("mistyped capability", |v| v["capabilities"]["projectTemplates"] = "true".into()),
            ("framing", |v| v["protocol"]["framing"] = "content-length".into()),
            ("extensions", |v| v["extensions"] = serde_json::json!([".txt"])),
            ("missing capability", |v| { v["capabilities"].as_object_mut().unwrap().remove("hover"); }),
            ("stale digest", |v| v["packageSha256"] = "0".repeat(64).into()),
            ("nested decoy", |v| { v["capabilities"]["diagnostics"] = false.into(); v["decoy"] = serde_json::json!({"diagnostics": true}); }),
        ];
        for (name, mutate) in mutations {
            let mut changed = value.clone(); mutate(&mut changed);
            fs::write(&info, serde_json::to_string_pretty(&changed).unwrap()).unwrap();
            assert!(!lsp_info_matches_package(&fs::read_to_string(&info).unwrap(), &package, &digest), "accepted forged {name}");
        }
        fs::write(&info, "{ invalid JSON").unwrap();
        assert!(!lsp_info_matches_package(&fs::read_to_string(&info).unwrap(), &package, &digest));
        fs::write(&info, &body).unwrap();
        fs::write(&source, "fn main() { println(1); }\n").unwrap();
        let changed_digest = package_source_digest_in_root(&package, &root).unwrap();
        assert_ne!(digest, changed_digest);
        assert!(!lsp_info_matches_package(&body, &package, &changed_digest), "accepted stale source digest");
        fs::remove_file(&source).unwrap();
        assert!(package_source_digest_in_root(&package, &root).is_err());
        let missing = PackageManifest { name: package.name.clone(), version: package.version.clone(), sources: vec![source.to_string_lossy().into_owned()], ..PackageManifest::default() };
        fs::write(&info, lsp_info_body(&missing)).unwrap();
        assert!(!release_lsp_info_check(&missing, &info).ok, "accepted unavailable source digest");
        fs::remove_file(&info).unwrap();
        assert!(!release_lsp_info_check(&package, &info).ok);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn symbol_index_body_records_package_symbols() {
        let path = temp_manifest_path("symbol-index-source");
        fs::write(
            &path,
            r#"
protocol Worker {
    msg run;
}

class Runner: Worker {
    msg run {
        println("run");
    }
}

fn main() {
    let runner = Runner;
    [runner run];
}
"#,
        )
        .unwrap();
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("1.2.3".to_string()),
            sources: vec![path.to_string_lossy().to_string()],
            ..PackageManifest::default()
        };

        let body = symbol_index_body(&package).unwrap();

        assert!(body.contains("\"package\": \"demo\""));
        assert!(body.contains("\"version\": \"1.2.3\""));
        assert!(body.contains("\"sourceCount\": 1"));
        assert!(body.contains("\"symbolCount\": 4"));
        assert!(body.contains("\"name\":\"Worker\",\"kind\":\"protocol\""));
        assert!(body.contains("\"name\":\"Runner\",\"kind\":\"class\""));
        assert!(body.contains("\"name\":\"run\",\"kind\":\"message\""));
        assert!(body.contains("\"name\":\"main\",\"kind\":\"function\""));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn package_bytecode_reader_accepts_exact_limit_refuses_overflow_and_recovers() {
        let root = temp_import_dir("bounded-package-bytecode");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("app.ooxbc");
        let exact = "x".repeat(PACKAGE_BYTECODE_MAX_BYTES as usize);
        fs::write(&path, &exact).unwrap();
        assert_eq!(read_package_bytecode_artifact(&path).unwrap(), exact);
        fs::File::create(&path).unwrap().set_len(PACKAGE_BYTECODE_MAX_BYTES + 1).unwrap();
        assert!(read_package_bytecode_artifact(&path).unwrap_err().contains("8388608 byte limit"));
        fs::write(&path, [0xff]).unwrap();
        assert!(read_package_bytecode_artifact(&path).is_err());
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(read_package_bytecode_artifact(&path).unwrap_err().contains("regular file"));
        fs::remove_dir(&path).unwrap();
        fs::write(&path, "oox-bytecode 1\n").unwrap();
        assert_eq!(read_package_bytecode_artifact(&path).unwrap(), "oox-bytecode 1\n");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn symbol_index_serialization_bounds_encoded_bytes_and_preserves_shape() {
        let package = PackageManifest { name: Some("demo".into()), version: Some("1.0".into()), sources: vec!["app.oox".into()], ..PackageManifest::default() };
        let mut symbols = vec![DocumentSymbol { name: "f".into(), kind: "function", detail: "\0\n\"\\\u{00e9}".into(), type_detail: "Void".into(), path: "app.oox".into(), line: 1, column: 4 }];
        let expected = format!("{{\n  \"package\": \"demo\",\n  \"version\": \"1.0\",\n  \"sourceCount\": 1,\n  \"symbolCount\": 1,\n  \"symbols\": [{}]\n}}\n", lsp_symbol_json(&symbols[0]));
        assert_eq!(symbol_index_body_with_limit(&package, &symbols, expected.len()).unwrap(), expected);
        assert!(symbol_index_body_with_limit(&package, &symbols, expected.len() - 1).is_err());
        let decoded: serde_json::Value = serde_json::from_str(&expected).unwrap();
        assert_eq!(decoded["symbols"][0]["detail"], symbols[0].detail);
        symbols[0].detail.clear();
        let base = symbol_index_body_with_limit(&package, &symbols, usize::MAX).unwrap().len();
        symbols[0].detail = "x".repeat(RELEASE_EDITOR_METADATA_MAX_BYTES as usize - base);
        assert_eq!(symbol_index_body_with_limit(&package, &symbols, RELEASE_EDITOR_METADATA_MAX_BYTES as usize).unwrap().len(), RELEASE_EDITOR_METADATA_MAX_BYTES as usize);
        symbols[0].detail.push('x');
        assert!(symbol_index_body_with_limit(&package, &symbols, RELEASE_EDITOR_METADATA_MAX_BYTES as usize).unwrap_err().contains("8388608 byte limit"));
        let mut buffer = SymbolIndexBuffer { bytes: Vec::new(), limit: 3 };
        buffer.write_all(b"ab").unwrap();
        assert!(buffer.write_all(b"cd").is_err());
        assert_eq!(buffer.bytes, b"ab");
        buffer.write_all(b"c").unwrap();
        assert_eq!(buffer.bytes, b"abc");
    }

    #[test]
    fn package_symbol_count_matches_emission_and_bounds_before_collection() {
        let source = "import \"unused.oox\";\nfn main() {}\nprotocol P {}\nclass C { msg ping {} msg pong {} }\n";
        let program = parse_lsp_program(source).unwrap();
        let expected = document_symbols("inline.oox", source, &program).len();
        assert_eq!(expected, 5);
        assert_eq!(package_symbol_count_with_limit(&program, expected).unwrap(), expected);
        assert!(package_symbol_count_with_limit(&program, expected - 1).is_err());
        let root = temp_import_dir("bounded-package-symbol-count");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("symbols.oox").to_string_lossy().into_owned();
        let exact = (0..PACKAGE_SYMBOL_MAX_COUNT).map(|index| format!("fn f_{index}() {{}}\n")).collect::<String>();
        fs::write(&path, format!("{exact}fn overflow() {{}}\n")).unwrap();
        let package = PackageManifest { sources: vec![path.clone()], ..PackageManifest::default() };
        assert!(collect_package_symbols(&package).unwrap_err().contains("4096 symbol limit"));
        fs::write(&path, &exact).unwrap();
        assert_eq!(collect_package_symbols(&package).unwrap().len(), PACKAGE_SYMBOL_MAX_COUNT);
        let second = root.join("second.oox").to_string_lossy().into_owned();
        fs::write(&second, "fn extra() {}\n").unwrap();
        let package = PackageManifest { sources: vec![path, second], ..PackageManifest::default() };
        assert!(collect_package_symbols(&package).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_analysis_collectors_share_source_limits_and_recover() {
        let root = temp_import_dir("bounded-package-analysis");
        fs::create_dir_all(&root).unwrap();
        let paths = (0..=HOST_ANALYSIS_MAX_FILES).map(|index| root.join(format!("source-{index}.oox")).to_string_lossy().into_owned()).collect::<Vec<_>>();
        for path in &paths { fs::write(path, "").unwrap(); }
        let mut package = PackageManifest { sources: paths.clone(), source_roles: paths.iter().map(|path| (path.clone(), SourceRole::Library)).collect(), ..PackageManifest::default() };
        assert!(collect_package_core_sources(&package).unwrap_err().contains("package core exceeds 1024 source file limit"));
        assert!(collect_package_symbols(&package).unwrap_err().contains("package symbols exceeds 1024 source file limit"));
        package.sources.pop();
        assert_eq!(collect_package_core_sources(&package).unwrap().len(), HOST_ANALYSIS_MAX_FILES);
        assert!(collect_package_symbols(&package).unwrap().is_empty());
        package.sources = paths[..5].to_vec();
        let exact = " ".repeat(HOST_ANALYSIS_SOURCE_MAX_BYTES as usize);
        for path in &package.sources[..4] { fs::write(path, &exact).unwrap(); }
        fs::write(&package.sources[4], " ").unwrap();
        assert!(collect_package_core_sources(&package).unwrap_err().contains("33554432 aggregate bytes"));
        assert!(collect_package_symbols(&package).unwrap_err().contains("33554432 aggregate bytes"));
        fs::write(&package.sources[4], "").unwrap();
        assert_eq!(collect_package_core_sources(&package).unwrap().len(), 5);
        assert!(collect_package_symbols(&package).unwrap().is_empty());
        fs::write(&package.sources[4], " ").unwrap();
        package.source_roles.insert(package.sources[4].clone(), SourceRole::Application);
        assert_eq!(collect_package_core_sources(&package).unwrap().len(), 4);
        assert!(collect_package_symbols(&package).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_analysis_collectors_match_independent_role_and_error_matrix() {
        let root = temp_import_dir("package-analysis-policy-matrix");
        fs::create_dir_all(&root).unwrap();
        let paths = (0..3).map(|index| root.join(format!("source-{index}.oox")).to_string_lossy().into_owned()).collect::<Vec<_>>();
        let roles = [SourceRole::Library, SourceRole::Compiler, SourceRole::Application, SourceRole::Example];
        for mask in 0..64 {
            let source_roles = paths.iter().enumerate().map(|(index,path)| (path.clone(),roles[(mask >> (index * 2)) & 3])).collect::<HashMap<_,_>>();
            for order in [vec![0,1,2],vec![2,0,1],vec![1,1,0,2]] {
                let package = PackageManifest { sources: order.iter().map(|index|paths[*index].clone()).collect(), source_roles: source_roles.clone(), ..PackageManifest::default() };
                for variant in 0..4 {
                    fs::write(&paths[0], "fn first() {}\n").unwrap();
                    fs::write(&paths[1], "import \"not-traversed.oox\"; class C { msg ping {} }\n").unwrap();
                    fs::write(&paths[2], "protocol P {}\nfn main() {}\n").unwrap();
                    match variant {
                        1 => fs::write(&paths[1], "class {").unwrap(),
                        2 => fs::remove_file(&paths[1]).unwrap(),
                        3 => fs::write(&paths[1], [0xff]).unwrap(),
                        _ => {},
                    }
                    assert_eq!(collect_package_core_sources(&package), collect_package_core_sources_legacy(&package), "core {mask}/{order:?}/{variant}");
                    assert_eq!(collect_package_symbols(&package), collect_package_symbols_legacy(&package), "symbols {mask}/{order:?}/{variant}");
                }
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn import_graph_budget_bounds_files_bytes_and_deduplicates() {
        let root = temp_import_dir("bounded-import-graph");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("source.oox");
        fs::write(&path, " ").unwrap();
        let mut budget = HostAnalysisSourceBudget { files: 0, bytes: HOST_ANALYSIS_MAX_SOURCE_BYTES - 1, context: "import graph" };
        assert_eq!(budget.read_source(&path).unwrap(), " ");
        assert_eq!(budget.bytes, HOST_ANALYSIS_MAX_SOURCE_BYTES);
        let error = budget.read_source(&path).unwrap_err();
        assert!(error.contains("33554432 aggregate bytes"), "{error}");
        assert_eq!(budget.files, 1);
        assert_eq!(budget.bytes, HOST_ANALYSIS_MAX_SOURCE_BYTES);
        fs::write(&path, "").unwrap();
        assert_eq!(budget.read_source(&path).unwrap(), "");
        assert_eq!(budget.files, 2);
        let paths = (0..=HOST_ANALYSIS_MAX_FILES).map(|index| root.join(format!("file-{index}.oox")).to_string_lossy().into_owned()).collect::<Vec<_>>();
        for path in &paths { fs::write(path, "").unwrap(); }
        assert!(collect_import_graphs(&paths, &paths).unwrap_err().contains("1024 source file limit"));
        let entries = &paths[..HOST_ANALYSIS_MAX_FILES];
        assert_eq!(collect_import_graphs(entries, &paths).unwrap().len(), HOST_ANALYSIS_MAX_FILES);
        let repeated = entries.iter().chain(entries).cloned().collect::<Vec<_>>();
        assert_eq!(collect_import_graphs(&repeated, &paths).unwrap().len(), HOST_ANALYSIS_MAX_FILES);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_import_forest_matches_independent_legacy_matrix() {
        let root = temp_import_dir("forest-differential");
        fs::create_dir(&root).unwrap();
        let paths = (0..3)
            .map(|index| {
                root.join(format!("n{index}.oox"))
                    .to_string_lossy()
                    .into_owned()
            })
            .collect::<Vec<_>>();
        let edges = [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)];
        for mask in 0..64 {
            for node in 0..3 {
                let mut source = String::new();
                for (bit, (from, to)) in edges.iter().enumerate() {
                    if *from == node && mask & (1 << bit) != 0 {
                        source.push_str(&format!("import \"n{to}.oox\";\n"));
                    }
                }
                fs::write(&paths[node], source).unwrap();
            }
            for entries in [
                vec![paths[2].clone(), paths[0].clone(), paths[2].clone()],
                vec![paths[0].clone()],
                vec![],
            ] {
                for allowed in [&paths[..], &paths[..2]] {
                    assert_eq!(
                        collect_import_graphs(&entries, allowed),
                        collect_import_graphs_legacy(&entries, allowed),
                        "mask={mask} entries={entries:?} allowed={allowed:?}"
                    );
                }
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_import_forest_preserves_lazy_root_resolution_and_aggregate_bytes() {
        let root = temp_import_dir("forest-root-order");
        fs::create_dir(&root).unwrap();
        let first = root.join("first.oox").to_string_lossy().into_owned();
        let missing = root.join("missing.oox").to_string_lossy().into_owned();
        fs::write(&first, "fn broken( {").unwrap();
        let entries = vec![first.clone(), missing];
        let allowed = vec![first.clone()];
        assert_eq!(
            collect_import_graphs(&entries, &allowed),
            collect_import_graphs_legacy(&entries, &allowed)
        );
        assert!(
            collect_import_graphs(&entries, &allowed)
                .unwrap_err()
                .contains("first.oox:1:")
        );
        let paths = (0..5)
            .map(|i| {
                root.join(format!("bytes-{i}.oox"))
                    .to_string_lossy()
                    .into_owned()
            })
            .collect::<Vec<_>>();
        let exact = " ".repeat(HOST_ANALYSIS_SOURCE_MAX_BYTES as usize);
        for path in &paths[..4] {
            fs::write(path, &exact).unwrap();
        }
        fs::write(&paths[4], "").unwrap();
        assert_eq!(collect_import_graphs(&paths, &paths).unwrap().len(), 5);
        fs::write(&paths[4], " ").unwrap();
        let error = collect_import_graphs(&paths, &paths).unwrap_err();
        assert!(error.contains("33554432 aggregate bytes"), "{error}");
        assert_eq!(Err(error), collect_import_graphs_legacy(&paths, &paths));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn import_graph_depth_is_bounded_without_charging_visited_sources() {
        let root = temp_import_dir("bounded-import-depth");
        fs::create_dir_all(&root).unwrap();
        let paths = (0..=HOST_IMPORT_MAX_DEPTH).map(|index| root.join(format!("source-{index}.oox")).to_string_lossy().into_owned()).collect::<Vec<_>>();
        for (index, path) in paths.iter().enumerate() {
            let source = if index < HOST_IMPORT_MAX_DEPTH { format!("import \"source-{}.oox\";\n", index + 1) } else { String::new() };
            fs::write(path, source).unwrap();
        }
        let entries = vec![paths[0].clone()];
        let error = collect_import_graphs(&entries, &paths).unwrap_err();
        assert!(error.contains("128 active source depth limit"), "{error}");
        fs::write(&paths[HOST_IMPORT_MAX_DEPTH - 1], "").unwrap();
        let sources = collect_import_graphs(&entries, &paths).unwrap();
        assert_eq!(sources.len(), HOST_IMPORT_MAX_DEPTH);
        assert!(sources.first().unwrap().0.ends_with("source-127.oox"));
        assert!(sources.last().unwrap().0.ends_with("source-0.oox"));
        let repeated = vec![paths[0].clone(), paths[0].clone()];
        assert_eq!(collect_import_graphs(&repeated, &paths).unwrap(), sources);
        assert_eq!(collect_import_graphs(&paths, &paths).unwrap().len(), HOST_IMPORT_MAX_DEPTH + 1);
        fs::write(&paths[HOST_IMPORT_MAX_DEPTH - 1], "import \"source-0.oox\";\n").unwrap();
        assert!(collect_import_graphs(&entries, &paths).unwrap_err().contains("import cycle"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn host_analysis_collectors_bound_regular_utf8_sources_and_recover() {
        let root = env::temp_dir().join(format!("oxide-host-analysis-{}-{:032x}", process::id(), rand::random::<u128>()));
        fs::create_dir(&root).unwrap();
        let path = root.join("app.oox");
        let paths = vec![path.to_string_lossy().into_owned()];
        let package = PackageManifest { sources: paths.clone(), ..PackageManifest::default() };
        let mut exact = "fn main() {}\n".to_owned();
        exact.push_str(&" ".repeat(HOST_ANALYSIS_SOURCE_MAX_BYTES as usize - exact.len()));
        fs::write(&path, &exact).unwrap();
        assert_eq!(collect_import_graphs(&paths, &paths).unwrap()[0].1.len(), exact.len());
        assert_eq!(collect_package_symbols(&package).unwrap().len(), 1);
        fs::write(&path, format!("{exact}x")).unwrap();
        assert!(collect_import_graphs(&paths, &paths).unwrap_err().contains("8388608 byte limit"));
        assert!(collect_package_symbols(&package).unwrap_err().contains("8388608 byte limit"));
        fs::write(&path, [0xff]).unwrap();
        assert!(collect_import_graphs(&paths, &paths).is_err());
        assert!(collect_package_symbols(&package).is_err());
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(collect_import_graphs(&paths, &paths).is_err());
        assert!(collect_package_symbols(&package).is_err());
        fs::remove_dir(&path).unwrap();
        fs::write(&path, "fn recovered() {}\n").unwrap();
        assert_eq!(collect_import_graphs(&paths, &paths).unwrap().len(), 1);
        assert_eq!(collect_package_symbols(&package).unwrap()[0].name, "recovered");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_symbol_validation_rejects_duplicate_core_symbols() {
        let first = temp_manifest_path("symbol-first");
        let second = temp_manifest_path("symbol-second");
        fs::write(&first, "class Worker {\n}\n").unwrap();
        fs::write(&second, "protocol Worker {\n}\n").unwrap();
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("1.2.3".to_string()),
            sources: vec![
                first.to_string_lossy().to_string(),
                second.to_string_lossy().to_string(),
            ],
            source_roles: HashMap::from([
                (first.to_string_lossy().to_string(), SourceRole::Library),
                (second.to_string_lossy().to_string(), SourceRole::Library),
            ]),
            ..PackageManifest::default()
        };

        let error = validate_package_symbols(&package).unwrap_err();

        assert!(error.contains("duplicate package symbol `Worker`"));
        assert!(validated_symbol_index_snapshot(&package).is_err());
        assert!(symbol_index_body(&package).is_err());
        fs::write(&second, "protocol Other {}\n").unwrap();
        let captured = collect_package_symbols(&package).unwrap();
        fs::write(&second, "protocol Worker {}\n").unwrap();
        assert!(validate_collected_package_symbols(&package, &captured).is_ok());
        let body = symbol_index_body_with_limit(&package, &captured, RELEASE_EDITOR_METADATA_MAX_BYTES as usize).unwrap();
        assert!(body.contains("protocol Other"));
        assert!(validated_symbol_index_snapshot(&package).is_err());
        fs::write(&second, "protocol Other {}\n").unwrap();
        let (body, summary) = validated_symbol_index_snapshot(&package).unwrap();
        assert!(body.contains("protocol Other"));
        assert!(summary.contains("2 core symbols, 0 duplicates"));

        let _ = fs::remove_file(first);
        let _ = fs::remove_file(second);
    }

    #[test]
    fn package_symbol_validation_allows_separate_example_entrypoints() {
        let first = temp_manifest_path("example-entrypoint-first");
        let second = temp_manifest_path("example-entrypoint-second");
        fs::write(&first, "fn main() {\n    println(\"first\");\n}\n").unwrap();
        fs::write(&second, "fn main() {\n    println(\"second\");\n}\n").unwrap();
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("1.2.3".to_string()),
            sources: vec![
                first.to_string_lossy().to_string(),
                second.to_string_lossy().to_string(),
            ],
            ..PackageManifest::default()
        };

        let summary = validate_package_symbols(&package).unwrap();

        assert_eq!(summary, "symbols validated: 0 core symbols, 0 duplicates");

        let _ = fs::remove_file(first);
        let _ = fs::remove_file(second);
    }

    #[test]
    fn package_labels_preserve_safe_text_and_refuse_path_or_record_injection() {
        for label in ["demo", "demo-app", "demo_app", "café tools", ".hidden", "a..b", "0.1.0-beta.1+build.2", "候補"] {
            assert!(valid_package_output_label(label), "{label:?}");
        }
        for label in ["", ".", "..", "../escape", "a/b", "a\\b", "/tmp/escape", "C:escape", "a:b", " leading", "trailing ", "trailing.", "a\nstatus=ready", "a\r", "a\t", "a\0", "a\u{1b}[2J", "a\u{85}", "a\u{2028}b", "a\u{2029}b", "a*b", "a?b", "a|b", "a<b", "a>b", "a\"b"] {
            assert!(!valid_package_output_label(label), "{label:?}");
        }
        let path = temp_manifest_path("package-labels");
        for key in ["name", "version"] {
            for value in ["../escape", "a/b", "a\\b", "", "..", "trailing."] {
                fs::write(&path, format!("{key} {}\napplication \"app.oox\"\n", format_string_literal(value))).unwrap();
                assert!(load_package(path.to_str().unwrap()).unwrap_err().contains("unsafe package output label"));
            }
            for second in ["same", "different"] {
                fs::write(&path, format!("{key} \"same\"\n{key} \"{second}\"\n")).unwrap();
                assert!(load_package(path.to_str().unwrap()).unwrap_err().contains("duplicate declaration: metadata"));
            }
        }
        fs::write(&path, "name \"café tools\"\nversion \"0.1.0-beta.1+build.2\"\napplication \"app.oox\"\n").unwrap();
        let package = load_package(path.to_str().unwrap()).unwrap();
        assert_eq!(package.name.as_deref(), Some("café tools"));
        assert_eq!(package.version.as_deref(), Some("0.1.0-beta.1+build.2"));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn package_manifest_reader_bounds_input_and_preserves_validation_and_recovery() {
        let path = temp_manifest_path("bounded-package-manifest");
        let source = "name \"fixture\"\napplication \"app.oox\"\nmain \"app.oox\"\n";
        let mut exact = format!("{source}#");
        exact.extend(std::iter::repeat_n(' ', PACKAGE_MANIFEST_MAX_BYTES as usize - exact.len()));
        fs::write(&path, &exact).unwrap();
        let package = load_package(path.to_str().unwrap()).unwrap();
        assert_eq!(package.name.as_deref(), Some("fixture"));
        assert_eq!(package.sources, vec!["app.oox"]);
        assert_eq!(fs::read_to_string(&path).unwrap(), exact);
        fs::File::create(&path).unwrap().set_len(PACKAGE_MANIFEST_MAX_BYTES + 1).unwrap();
        assert!(load_package(path.to_str().unwrap()).unwrap_err().contains("1048576 byte limit"));
        fs::write(&path, [0xff]).unwrap();
        assert!(load_package(path.to_str().unwrap()).unwrap_err().contains("utf-8"));
        fs::write(&path, "main \"missing.oox\"\n").unwrap();
        assert!(load_package(path.to_str().unwrap()).is_err());
        for body in [source.to_owned(), source.replace('\n', "\r\n"), source.trim_end().to_owned()] {
            fs::write(&path, body).unwrap();
            assert_eq!(load_package(path.to_str().unwrap()).unwrap().name.as_deref(), Some("fixture"));
        }
        #[cfg(unix)]
        {
            let link = path.with_extension("link");
            std::os::unix::fs::symlink(&path, &link).unwrap();
            assert!(load_package(link.to_str().unwrap()).is_ok());
            fs::remove_file(link).unwrap();
        }
        fs::remove_file(&path).unwrap();
        assert!(load_package(path.to_str().unwrap()).is_err());
        fs::create_dir(&path).unwrap();
        assert!(load_package(path.to_str().unwrap()).unwrap_err().contains("regular file"));
        fs::remove_dir(path).unwrap();
    }

    #[test]
    fn package_manifest_records_explicit_source_roles() {
        let path = temp_manifest_path("source-roles");
        fs::write(
            &path,
            "library \"lib.oox\"\ncompiler \"compiler.oox\"\napplication \"app.oox\"\nexample \"sample.oox\"\nsource \"legacy.oox\"\n",
        )
        .unwrap();

        let package = load_package(path.to_str().unwrap()).unwrap();

        assert_eq!(package.source_role("lib.oox"), SourceRole::Library);
        assert_eq!(package.source_role("compiler.oox"), SourceRole::Compiler);
        assert_eq!(package.source_role("app.oox"), SourceRole::Application);
        assert_eq!(package.source_role("sample.oox"), SourceRole::Example);
        assert_eq!(package.source_role("legacy.oox"), SourceRole::Application);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn package_bytecode_entry_rejects_malformed_structure_for_every_role() {
        for role in [SourceRole::Library, SourceRole::Compiler, SourceRole::Application, SourceRole::Example] {
            let mut package = PackageManifest::default();
            package.add_source("module.oox".into(), Some(role));
            for bytecode in [
                "entry main\n",
                "entry main\nfn main\n",
                "entry main\nfn helper\nend\n",
                "oox-bytecode 99\nentry main\nfn main\nend\n",
                "oox-bytecode 1\nentry main\nfn main\nend\n",
                "entry main\nfn main\nend\nclass Broken\n",
            ] {
                let error = validate_package_bytecode_entry(&package, "module.oox", bytecode).unwrap_err();
                assert!(error.contains("bytecode structure is invalid"), "{role:?}: {error}");
            }
            assert!(validate_package_bytecode_entry(&package, "module.oox", "entry main\nfn main\nend\n").is_ok());
        }
    }

    #[test]
    fn package_library_exemption_still_requires_parseable_declarations() {
        let package = PackageManifest::default();
        for bytecode in [
            "oox-bytecode 1\nmodule library\nclass Broken\n",
            "oox-bytecode 1\nmodule library\nfn helper\n",
            "oox-bytecode 1\nmodule library\nconstant bool invalid\n",
        ] {
            assert!(validate_package_bytecode_entry(&package, "stdlib/library.oox", bytecode).is_err());
        }
        let library = "oox-bytecode 1\nmodule library\nfn helper\nend\nclass Library\nend_class\n";
        assert!(validate_package_bytecode_entry(&package, "stdlib/library.oox", library).is_ok());
    }

    #[test]
    fn package_bytecode_entry_requirement_respects_library_roles_and_main() {
        let library = "oox-bytecode 1\nmodule lib.oox\nclass Library\nend_class\n";
        let executable = "oox-bytecode 1\nmodule app.oox\nentry main\nfn main\nend\n";
        for role in [SourceRole::Library, SourceRole::Compiler, SourceRole::Application, SourceRole::Example] {
            let mut package = PackageManifest::default();
            package.add_source("module.oox".into(), Some(role));
            assert_eq!(validate_package_bytecode_entry(&package, "module.oox", library).is_ok(), role == SourceRole::Library);
            assert!(validate_package_bytecode_entry(&package, "module.oox", executable).is_ok());
            package.main = Some("module.oox".into());
            assert!(validate_package_bytecode_entry(&package, "module.oox", library).is_err());
            assert!(validate_package_bytecode_entry(&package, "module.oox", executable).is_ok());
        }
        let package = PackageManifest::default();
        assert!(validate_package_bytecode_entry(&package, "stdlib/library.oox", library).is_ok());
        for source in ["legacy.oox", "compiler/tool.oox", "examples/demo.oox"] {
            assert!(validate_package_bytecode_entry(&package, source, library).is_err());
        }
        assert!(validate_package_bytecode_entry(&package, "legacy.oox", "entry mainish\n").is_err());
    }

    #[test]
    fn package_file_paths_require_canonical_relative_components_for_every_role() {
        let path = temp_manifest_path("package-file-components");
        for role in ["source", "library", "compiler", "application", "example", "harness", "serve_harness", "typecheck_set"] {
            let extension = if ["harness", "serve_harness"].contains(&role) { "ooxh" } else { "oox" };
            for prefix in ["../escape", "/tmp/escape", "src/../escape", "src//file", "src/./file", "src\\file", "C:file", "src/file?", "src/trailing./file"] {
                let value = format!("{prefix}.{extension}");
                fs::write(&path, format!("{role} {}\n", format_string_literal(&value))).unwrap();
                assert!(load_package(path.to_str().unwrap()).is_err(), "{role}: {value}");
            }
            for prefix in ["src/file", ".hidden/file", "src/café tools"] {
                let value = format!("{prefix}.{extension}");
                fs::write(&path, format!("{role} {}\n", format_string_literal(&value))).unwrap();
                assert!(load_package(path.to_str().unwrap()).is_ok(), "{role}: {value}");
            }
        }
        fs::write(&path, "application \"../escape.oox\"\nmain \"../escape.oox\"\n").unwrap();
        assert!(load_package(path.to_str().unwrap()).unwrap_err().contains("unsafe source path"));
        for value in ["", ".", "..", "a/", "a//b", "a/./b", "a/../b", "a/ b", "a/b ", "a/b\n", "a/b\u{2028}"] {
            assert!(!valid_package_relative_path(value), "{value:?}");
        }
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn package_bundle_rejects_all_unsafe_paths_before_any_copy() {
        let root = temp_import_dir("bundle-path-preflight");
        let source = root.join("source"); let bundle = root.join("output/bundle");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("oox.pkg"), "fixture manifest\n").unwrap();
        fs::write(root.join("escape.oox"), "outside sentinel\n").unwrap();
        for kind in 0..5 {
            let mut package = PackageManifest::default();
            match kind {
                0 => package.sources.push("../escape.oox".into()),
                1 => package.harnesses.push("../escape.ooxh".into()),
                2 => package.serve_harness = Some("../escape.ooxh".into()),
                3 => package.typecheck_sets.push(vec!["../escape.oox".into()]),
                _ => package.assets.push("../escape.bin".into()),
            }
            let error = write_package_bundle(&package, &source, &bundle).unwrap_err();
            assert!(error.contains("canonical package-relative"), "{error}");
            assert!(!root.join("output").exists(), "copied before rejecting kind={kind}");
            assert_eq!(fs::read_to_string(root.join("escape.oox")).unwrap(), "outside sentinel\n");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_manifest_rejects_duplicate_and_non_oox_sources() {
        let duplicate = temp_manifest_path("duplicate-source");
        fs::write(
            &duplicate,
            "example \"examples/main.oox\"\napplication \"examples/main.oox\"\n",
        )
        .unwrap();
        assert_eq!(
            load_package(duplicate.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: package admission: line 2: duplicate declaration: source",
                duplicate.display()
            )
        );

        let extension = temp_manifest_path("source-extension");
        fs::write(&extension, "source \"examples/main.txt\"\n").unwrap();
        assert_eq!(
            load_package(extension.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: package admission: line 1: invalid path extension: .oox",
                extension.display()
            )
        );

        let _ = fs::remove_file(duplicate);
        let _ = fs::remove_file(extension);
    }

    #[test]
    fn package_manifest_accepts_sql_migration_assets() {
        let manifest = temp_manifest_path("migration-assets");
        fs::write(&manifest, "asset \"migrations/001-commerce.sql\"\nasset \"migrations/002-commerce-postgres-bigint.sql\"\n").unwrap();
        let result = load_package(manifest.to_str().unwrap());
        let _ = fs::remove_file(manifest);
        assert_eq!(result.unwrap().assets, vec!["migrations/001-commerce.sql", "migrations/002-commerce-postgres-bigint.sql"]);
    }

    #[test]
    fn migration_asset_paths_are_canonical_sql_files_only() {
        let manifest = temp_manifest_path("migration-admission");
        let admitted = |path: &str| {
            fs::write(&manifest, format!("asset \"{path}\"\n")).unwrap();
            load_package(manifest.to_str().unwrap()).is_ok()
        };
        for path in ["migrations/001.sql", "migrations/nested/002.sql", "migrations/雪.sql"] {
            assert!(admitted(path), "refused {path:?}");
        }
        for path in ["migrations", "migrations/", "migrations/001.SQL", "migrations/001.txt", "migrations/001.sql/", "migrations//001.sql", "migrations/./001.sql", "migrations/../001.sql", "/migrations/001.sql", "migrations-other/001.sql", "migrations/a\\b.sql", "migrations/a:b.sql", "migrations/a\0.sql", "migrations/a\n.sql", "migrations/a\u{7f}.sql"] {
            assert!(!admitted(path), "accepted {path:?}");
        }
        assert!(!admitted(&format!("migrations/{}.sql", "x".repeat(4096))));
        fs::remove_file(manifest).unwrap();
    }

    #[test]
    fn repository_commerce_migrations_are_declared_assets() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let package = load_package(root.join("oox.pkg").to_str().unwrap()).unwrap();
        for migration in ["migrations/001-commerce.sql", "migrations/002-commerce-postgres-bigint.sql"] {
            assert_eq!(package.assets.iter().filter(|asset| asset.as_str() == migration).count(), 1);
        }
    }

    #[test]
    fn bundle_file_copy_preserves_binary_bytes_permissions_and_truncates_old_tails() {
        let root = temp_import_dir("regular-bundle-copy");
        fs::create_dir_all(&root).unwrap();
        let source = root.join("source"); let destination = root.join("bundle/nested/file");
        let bytes = (0..131_073).map(|offset| (offset % 256) as u8).collect::<Vec<_>>();
        fs::write(&source, &bytes).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&source, fs::Permissions::from_mode(0o751)).unwrap();
        }
        assert_eq!(copy_regular_bundle_file(&source, &destination).unwrap(), bytes.len() as u64);
        assert_eq!(fs::read(&destination).unwrap(), bytes);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&destination).unwrap().permissions().mode() & 0o777, 0o751);
            let link = root.join("source-link");
            std::os::unix::fs::symlink(&source, &link).unwrap();
            assert_eq!(copy_regular_bundle_file(&link, &destination).unwrap(), bytes.len() as u64);
        }
        fs::write(&source, b"short\0\xff").unwrap();
        copy_regular_bundle_file(&source, &destination).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"short\0\xff");
        fs::write(&source, b"").unwrap();
        assert_eq!(copy_regular_bundle_file(&source, &destination).unwrap(), 0);
        assert!(fs::read(&destination).unwrap().is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn bundle_file_copy_refuses_unsafe_leaves_before_truncation_and_recovers() {
        let root = temp_import_dir("unsafe-bundle-copy");
        fs::create_dir_all(&root).unwrap();
        let source = root.join("source"); let target = root.join("target");
        fs::write(&source, "source sentinel").unwrap();
        fs::write(&target, "target sentinel").unwrap();
        assert!(copy_regular_bundle_file(&source, &source).is_err());
        assert_eq!(fs::read_to_string(&source).unwrap(), "source sentinel");
        assert!(copy_regular_bundle_file(&root.join("missing"), &root.join("new/leaf")).is_err());
        assert!(!root.join("new").exists());
        assert!(copy_regular_bundle_file(&root, &root.join("new/leaf")).is_err());
        assert!(!root.join("new").exists());
        assert!(copy_regular_bundle_file(&source, &root).is_err());
        #[cfg(unix)]
        {
            let link = root.join("symlink");
            std::os::unix::fs::symlink(&target, &link).unwrap();
            assert!(copy_regular_bundle_file(&source, &link).is_err());
            assert_eq!(fs::read_to_string(&target).unwrap(), "target sentinel");
            let hard = root.join("hardlink");
            fs::hard_link(&target, &hard).unwrap();
            assert!(copy_regular_bundle_file(&source, &hard).is_err());
            assert_eq!(fs::read_to_string(&target).unwrap(), "target sentinel");
            fs::remove_file(link).unwrap(); fs::remove_file(hard).unwrap();
        }
        copy_regular_bundle_file(&source, &target).unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "source sentinel");
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn bundle_file_copy_refuses_fifos_with_a_subprocess_deadline() {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::FileTypeExt;
        const FIXTURE: &str = "OBJECTIVE_OXIDE_BUNDLE_FIFO_TEST_ROOT";
        if let Some(root) = env::var_os(FIXTURE) {
            let root = PathBuf::from(root);
            assert!(copy_regular_bundle_file(&root.join("source-fifo"), &root.join("uncreated/leaf")).is_err());
            assert!(!root.join("uncreated").exists());
            assert!(copy_regular_bundle_file(&root.join("source"), &root.join("destination-fifo")).is_err());
            for name in ["source-fifo", "destination-fifo"] {
                assert!(fs::symlink_metadata(root.join(name)).unwrap().file_type().is_fifo());
            }
            assert_eq!(fs::read(root.join("source")).unwrap(), b"source sentinel");
            return;
        }
        let root = temp_import_dir("bundle-copy-fifos");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("source"), "source sentinel").unwrap();
        for name in ["source-fifo", "destination-fifo"] {
            let path = CString::new(root.join(name).as_os_str().as_bytes()).unwrap();
            assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
        }
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", "tests::bundle_file_copy_refuses_fifos_with_a_subprocess_deadline", "--test-threads=1"])
            .env(FIXTURE, &root).stdout(process::Stdio::piped()).stderr(process::Stdio::piped()).spawn().unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if child.try_wait().unwrap().is_some() {
                let output = child.wait_with_output().unwrap();
                fs::remove_dir_all(&root).unwrap();
                assert!(output.status.success(), "{output:?}");
                assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "child test did not execute: {output:?}");
                break;
            }
            if Instant::now() >= deadline {
                let _ = child.kill(); let output = child.wait_with_output().unwrap();
                let _ = fs::remove_dir_all(&root);
                panic!("bundle copy blocked on FIFO: {output:?}");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn package_bundle_copies_and_attests_commerce_migration_bytes() {
        let root = temp_manifest_path("migration-bundle");
        let source = root.join("source");
        let bundle = root.join("bundle");
        let package = PackageManifest {
            sources: vec!["main.oox".into()],
            assets: vec!["migrations/001-commerce.sql".into(), "migrations/002-commerce-postgres-bigint.sql".into()],
            ..PackageManifest::default()
        };
        for path in package_bundle_paths(&package) {
            let file = source.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, b"fixture\0\xff").unwrap();
        }
        let migrations = [
            ("migrations/001-commerce.sql", include_str!("../../../migrations/001-commerce.sql")),
            ("migrations/002-commerce-postgres-bigint.sql", include_str!("../../../migrations/002-commerce-postgres-bigint.sql")),
        ];
        for (path, sql) in migrations {
            fs::write(source.join(path), sql).unwrap();
        }
        write_package_bundle(&package, &source, &bundle).unwrap();
        assert!(package_bundle_matches(&package, &source, &bundle));
        for (path, sql) in migrations {
            assert_eq!(fs::read(bundle.join(path)).unwrap(), sql.as_bytes());
            let digest = package_source_digest_in_root(&package, &source).unwrap();
            fs::write(source.join(path), "changed SQL").unwrap();
            assert_ne!(package_source_digest_in_root(&package, &source).unwrap(), digest);
            assert!(!package_bundle_matches(&package, &source, &bundle));
            fs::write(source.join(path), sql).unwrap();
            fs::remove_file(bundle.join(path)).unwrap();
            assert!(!package_bundle_matches(&package, &source, &bundle));
            write_package_bundle(&package, &source, &bundle).unwrap();
            fs::write(bundle.join(path), "tampered SQL").unwrap();
            assert!(!package_bundle_matches(&package, &source, &bundle));
            write_package_bundle(&package, &source, &bundle).unwrap();
            assert!(package_bundle_matches(&package, &source, &bundle));
            fs::remove_file(source.join(path)).unwrap();
            assert!(write_package_bundle(&package, &source, &bundle).unwrap_err().contains(path));
            assert!(!package_bundle_matches(&package, &source, &bundle));
            fs::write(source.join(path), sql).unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_manifest_accepts_safe_assets_and_rejects_unsafe_paths() {
        let valid = temp_manifest_path("asset-valid");
        fs::write(&valid, "asset \"media/site.css\"\n").unwrap();
        let package = load_package(valid.to_str().unwrap()).unwrap();
        assert_eq!(package.assets, vec!["media/site.css"]);

        let invalid = temp_manifest_path("asset-invalid");
        fs::write(&invalid, "asset \"media/../secret.txt\"\n").unwrap();
        assert_eq!(
            load_package(invalid.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: package admission: line 1: unsafe asset path",
                invalid.display()
            )
        );

        let _ = fs::remove_file(valid);
        let _ = fs::remove_file(invalid);
    }

    #[test]
    fn package_manifest_rejects_ambiguous_runtime_configuration() {
        let duplicate_model = temp_manifest_path("duplicate-model");
        fs::write(
            &duplicate_model,
            "model \"fast\" \"ollama://one\"\nmodel \"fast\" \"ollama://two\"\n",
        )
        .unwrap();
        assert_eq!(
            load_package(duplicate_model.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: package admission: line 2: duplicate declaration: model",
                duplicate_model.display()
            )
        );

        let invalid_harness = temp_manifest_path("harness-extension");
        fs::write(&invalid_harness, "harness \"harnesses/core.txt\"\n").unwrap();
        assert_eq!(
            load_package(invalid_harness.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: package admission: line 1: invalid path extension: .ooxh",
                invalid_harness.display()
            )
        );

        let _ = fs::remove_file(duplicate_model);
        let _ = fs::remove_file(invalid_harness);
    }

    #[test]
    fn package_manifest_requires_main_to_be_a_declared_oox_source() {
        let missing_main = temp_manifest_path("missing-main-source");
        fs::write(
            &missing_main,
            "main \"src/main.oox\"\nexample \"examples/demo.oox\"\n",
        )
        .unwrap();
        assert_eq!(
            load_package(missing_main.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: package admission: line 2: main is not a declared source",
                missing_main.display()
            )
        );

        let invalid_extension = temp_manifest_path("main-extension");
        fs::write(
            &invalid_extension,
            "main \"src/main.txt\"\nsource \"src/main.txt\"\n",
        )
        .unwrap();
        assert_eq!(
            load_package(invalid_extension.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: package admission: line 1: invalid path extension: .oox",
                invalid_extension.display()
            )
        );

        let _ = fs::remove_file(missing_main);
        let _ = fs::remove_file(invalid_extension);
    }

    #[test]
    fn package_manifest_rejects_ambiguous_configuration_keys() {
        let duplicate_setting = temp_manifest_path("duplicate-setting");
        fs::write(
            &duplicate_setting,
            "set server.max_request_bytes \"10\"\nset server.max_request_bytes \"20\"\n",
        )
        .unwrap();
        assert_eq!(
            load_package(duplicate_setting.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: package admission: line 2: duplicate declaration: configuration/",
                duplicate_setting.display()
            )
        );

        let secret_conflict = temp_manifest_path("setting-secret-conflict");
        fs::write(
            &secret_conflict,
            "profile \"local\"\nset model.endpoint \"local\"\nsecret model.endpoint \"OOX_MODEL_ENDPOINT\"\n",
        )
        .unwrap();
        assert_eq!(
            load_package(secret_conflict.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: package admission: line 3: duplicate declaration: configuration/local",
                secret_conflict.display()
            )
        );

        let _ = fs::remove_file(duplicate_setting);
        let _ = fs::remove_file(secret_conflict);
    }

    #[test]
    fn new_project_launcher_execs_command() {
        let body = new_project_launcher_body();

        assert!(body.starts_with("#!/usr/bin/env sh\n"));
        assert!(body.contains("exec "));
        assert!(body.contains("\"$@\""));
    }

    #[test]
    fn lsp_diagnostics_response_reports_clean_source() {
        let response = handle_lsp_request(
            r#"{"id":"1","method":"diagnostics","path":"inline.oox","source":"fn main() { println(\"hi\"); }"}"#,
        );

        assert_eq!(response, r#"{"id":"1","ok":true,"diagnostics":[]}"#);
    }

    #[test]
    fn lsp_diagnostics_response_reports_type_error() {
        let response = handle_lsp_request(
            r#"{"id":"2","method":"diagnostics","path":"inline.oox","source":"fn main() { missing(); }"}"#,
        );

        assert!(response.contains(r#""id":"2""#));
        assert!(response.contains(r#""diagnostics":["#));
        assert!(response.contains(r#""line":1"#));
        assert!(response.contains(r#""severity":"error""#));
        assert!(response.contains("unknown function `missing`"));
    }

    #[test]
    fn lsp_formatting_response_returns_formatted_text() {
        let response = handle_lsp_request(
            r#"{"id":"3","method":"formatting","path":"inline.oox","source":"fn main(){println(\"hi\");}"}"#,
        );

        assert!(response.contains(r#""id":"3""#));
        assert!(response.contains(r#""ok":true"#));
        assert!(response.contains("fn main()"));
        assert!(response.contains("println"));
    }

    #[test]
    fn lsp_symbols_response_reports_top_level_items() {
        let response = handle_lsp_request(
            r#"{"id":"4","method":"documentSymbols","path":"inline.oox","source":"protocol Clickable { msg click; }\nclass Button: Clickable { msg click { println(\"clicked\"); } }\nfn main() { }"}"#,
        );

        assert!(response.contains(r#""name":"Clickable","kind":"protocol""#));
        assert!(response.contains(r#""name":"Button","kind":"class""#));
        assert!(response.contains(r#""name":"click","kind":"message""#));
        assert!(response.contains(r#""name":"main","kind":"function""#));
        assert!(response.contains(r#""path":"inline.oox""#));
    }

    #[test]
    fn lsp_session_reuses_open_document_for_later_requests() {
        let mut workspace = LspWorkspace::default();
        let open = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"open","method":"didOpen","path":"memory.oox","source":"fn main() { println(\"hi\"); }"}"#,
        );
        let diagnostics = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"diag","method":"diagnostics","path":"memory.oox"}"#,
        );

        assert_eq!(open, r#"{"id":"open","ok":true}"#);
        assert_eq!(diagnostics, r#"{"id":"diag","ok":true,"diagnostics":[]}"#);
    }

    #[test]
    fn lsp_session_applies_incremental_document_changes() {
        let mut workspace = LspWorkspace::default();
        let _ = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"open","method":"didOpen","path":"memory.oox","source":"fn main() {\n    println(\"one\");\n}"}"#,
        );
        let change = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"change","method":"didChange","path":"memory.oox","startLine":2,"startColumn":14,"endLine":2,"endColumn":17,"text":"two"}"#,
        );

        assert_eq!(change, r#"{"id":"change","ok":true}"#);
        assert_eq!(
            workspace.documents.get("memory.oox").unwrap(),
            "fn main() {\n    println(\"two\");\n}"
        );
    }

    #[test]
    fn lsp_session_rejects_invalid_incremental_ranges() {
        let mut workspace = LspWorkspace::default();
        let _ = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"open","method":"didOpen","path":"memory.oox","source":"fn main() { }"}"#,
        );
        let response = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"change","method":"didChange","path":"memory.oox","startLine":1,"startColumn":99,"endLine":1,"endColumn":99,"text":"x"}"#,
        );

        assert!(response.contains(r#""ok":false"#));
        assert!(response.contains("editor position column is outside"));
    }

    #[test]
    fn lsp_workspace_diagnostics_reports_open_document_errors() {
        let mut workspace = LspWorkspace::default();
        let _ = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"open","method":"didOpen","path":"memory.oox","source":"fn main() { missing(); }"}"#,
        );
        let response = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"workspace","method":"workspaceDiagnostics"}"#,
        );

        assert!(response.contains(r#""id":"workspace""#));
        assert!(response.contains(r#""path":"memory.oox""#));
        assert!(response.contains("unknown function `missing`"));
    }

    #[test]
    fn lsp_workspace_symbols_includes_open_documents() {
        let mut workspace = LspWorkspace::default();
        let _ = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"open","method":"didOpen","path":"memory.oox","source":"class MemoryModel { }\nfn main() { }"}"#,
        );
        let response = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"symbols","method":"workspaceSymbols","query":"Memory"}"#,
        );

        assert!(response.contains(r#""id":"symbols""#));
        assert!(response.contains(r#""name":"MemoryModel","kind":"class""#));
        assert!(response.contains(r#""path":"memory.oox""#));
    }

    #[test]
    fn lsp_definition_response_finds_open_document_symbol() {
        let mut workspace = LspWorkspace::default();
        let _ = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"open","method":"didOpen","path":"memory.oox","source":"fn helper() { }\nfn main() { helper(); }"}"#,
        );
        let response = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"def","method":"definition","path":"memory.oox","line":2,"column":13}"#,
        );

        assert!(response.contains(r#""id":"def""#));
        assert!(response.contains(r#""definition":{"name":"helper","kind":"function""#));
        assert!(response.contains(r#""line":1"#));
        assert!(response.contains(r#""column":4"#));
    }

    #[test]
    fn lsp_hover_response_reports_symbol_detail() {
        let response = handle_lsp_request(
            r#"{"id":"hover","method":"hover","path":"inline.oox","line":1,"column":4,"source":"fn main() -> String { return \"hi\"; }"}"#,
        );

        assert!(response.contains(r#""id":"hover""#));
        assert!(response.contains(r#""name":"main""#));
        assert!(response.contains(r#""kind":"function""#));
        assert!(response.contains(r#""typeDetail":"String""#));
        assert!(response.contains(r#""path":"inline.oox""#));
        assert!(response.contains("fn main() -> String"));
    }

    #[test]
    fn lsp_semantic_tokens_response_classifies_source() {
        let response = handle_lsp_request(
            r#"{"id":"tokens","method":"semanticTokens","path":"inline.oox","source":"fn main() -> String { let ok = true; return \"hi\"; }"}"#,
        );

        assert!(response.contains(r#""id":"tokens""#));
        assert!(response.contains(r#""kind":"keyword","text":"fn""#));
        assert!(response.contains(r#""kind":"identifier","text":"main""#));
        assert!(response.contains(r#""kind":"type","text":"String""#));
        assert!(response.contains(r#""kind":"boolean","text":"true""#));
        assert!(response.contains(r#""kind":"string","text":"\"hi\"""#));
    }

    #[test]
    fn lsp_completion_response_filters_by_prefix() {
        let response = handle_lsp_request(
            r#"{"id":"complete","method":"completion","path":"inline.oox","line":1,"column":3,"source":"class Button { }"}"#,
        );

        assert!(response.contains(r#""prefix":"cl""#));
        assert!(response.contains(r#""label":"class","kind":"keyword""#));
        assert!(response.contains(r#""rank":"#));
        assert!(!response.contains(r#""label":"fn""#));
    }

    #[test]
    fn lsp_completion_ranks_symbols_above_keywords() {
        let response = handle_lsp_request(
            r#"{"id":"complete","method":"completion","path":"inline.oox","line":1,"column":1,"source":"fn helper() { }\nfn main() { }"}"#,
        );
        let helper = response.find(r#""label":"helper""#).unwrap();
        let keyword = response.find(r#""label":"fn""#).unwrap();

        assert!(helper < keyword);
    }

    #[test]
    fn lsp_session_close_removes_memory_document() {
        let mut workspace = LspWorkspace::default();
        let _ = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"open","method":"didOpen","path":"memory.oox","source":"fn main() { }"}"#,
        );
        let close = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"close","method":"didClose","path":"memory.oox"}"#,
        );
        let diagnostics = handle_lsp_request_with_workspace(
            &mut workspace,
            r#"{"id":"diag","method":"diagnostics","path":"memory.oox"}"#,
        );

        assert_eq!(close, r#"{"id":"close","ok":true}"#);
        assert!(diagnostics.contains(r#""ok":false"#));
    }

    #[test]
    fn lsp_hover_response_returns_null_for_unknown_symbol() {
        let response = handle_lsp_request(
            r#"{"id":"5","method":"hover","path":"inline.oox","source":"fn main() { }"}"#,
        );

        assert_eq!(response, r#"{"id":"5","ok":true,"hover":null}"#);
    }

    #[test]
    fn lsp_unknown_method_returns_protocol_error() {
        let response = handle_lsp_request(
            r#"{"id":"6","method":"rename","path":"inline.oox","source":"fn main() { }"}"#,
        );

        assert_eq!(
            response,
            r#"{"id":"6","ok":false,"error":"unknown method `rename`"}"#
        );
    }

    #[test]
    fn load_body_count_streams_fixed_chunks_and_probes_only_one_extra_byte() {
        struct Generated { remaining: u64, consumed: u64, largest: usize, chunk: usize, interrupt: bool }
        impl Read for Generated {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                self.largest = self.largest.max(buffer.len());
                if std::mem::take(&mut self.interrupt) {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                let count = buffer.len().min(self.chunk).min(self.remaining as usize);
                buffer[..count].fill(0xff);
                self.remaining -= count as u64;
                self.consumed += count as u64;
                Ok(count)
            }
        }
        for (length, chunk) in [(0, 1), (1, 1), (131089, 7), (8 * 1024 * 1024, usize::MAX)] {
            let mut reader = Generated { remaining: length, consumed: 0, largest: 0, chunk, interrupt: true };
            assert_eq!(load_body_byte_count(&mut reader, length).unwrap(), length as usize);
            assert_eq!(reader.consumed, length);
            assert!(reader.largest <= 64 * 1024);
        }
        for limit in [0, 1, 65535, 65536, 65537, 8 * 1024 * 1024] {
            let mut reader = Generated { remaining: limit + 100, consumed: 0, largest: 0, chunk: usize::MAX, interrupt: false };
            assert!(load_body_byte_count(&mut reader, limit).unwrap_err().contains("byte limit"));
            assert_eq!(reader.consumed, limit + 1);
            assert_eq!(reader.remaining, 99);
            assert!(reader.largest <= 64 * 1024);
        }
        let mut input = io::Cursor::new(b"unchanged");
        assert!(load_body_byte_count(&mut input, u64::MAX).unwrap_err().contains("invalid load response limit"));
        assert_eq!(input.position(), 0);
    }

    #[test]
    fn load_body_count_requires_valid_eof_after_exact_limit_and_recovers() {
        struct Truncated { remaining: usize }
        impl Read for Truncated {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                if self.remaining == 0 { return Err(io::ErrorKind::UnexpectedEof.into()); }
                let count = self.remaining.min(buffer.len());
                buffer[..count].fill(0);
                self.remaining -= count;
                Ok(count)
            }
        }
        for limit in [0, 3, 65537] {
            let mut broken = Truncated { remaining: limit };
            assert!(load_body_byte_count(&mut broken, limit as u64).unwrap_err().contains("failed to read load response"));
            let mut valid = io::Cursor::new(vec![0xff; limit]);
            assert_eq!(load_body_byte_count(&mut valid, limit as u64).unwrap(), limit);
        }
    }

    #[test]
    fn load_client_uses_http_framing_binary_lengths_and_bounded_bodies() {
        fn probe(response: &[u8], limit: u64) -> Result<LoadResult, String> {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let response = response.to_vec();
            let server = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                let mut request = Vec::new();
                while !request.ends_with(b"\r\n\r\n") {
                    let mut byte = [0u8; 1];
                    stream.read_exact(&mut byte).unwrap();
                    request.push(byte[0]);
                    assert!(request.len() <= 8192);
                }
                assert!(request.starts_with(b"GET /probe?x=1 HTTP/1.1\r\n"));
                let _ = stream.write_all(&response);
            });
            let result = load_test_get_with_limits("127.0.0.1", port, "/probe?x=1", limit, Duration::from_secs(2));
            server.join().unwrap();
            result
        }
        for (response, limit, status, bytes) in [
            (&b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\n\xff\xfe\0"[..], 3, 200, 3),
            (&b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nab\r\n1\r\nc\r\n0\r\n\r\n"[..], 3, 200, 3),
            (&b"HTTP/1.0 200 OK\r\n\r\nabc"[..], 3, 200, 3),
            (&b"HTTP/1.1 204 No Content\r\n\r\n"[..], 0, 204, 0),
            (&b"HTTP/1.1 404 Not Found\r\nContent-Length: 3\r\n\r\nbad"[..], 3, 404, 3),
            (&b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/other\r\nContent-Length: 0\r\n\r\n"[..], 1, 302, 0),
        ] {
            let result = probe(response, limit).unwrap();
            assert_eq!((result.status, result.bytes), (status, bytes));
        }
        for response in [
            &b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nabcd"[..],
            &b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nabcd\r\n0\r\n\r\n"[..],
            &b"HTTP/1.0 200 OK\r\n\r\nabcd"[..],
            &b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\na"[..],
            &b"nonsense 200 OK\r\nContent-Length: 0\r\n\r\n"[..],
            &b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\ninvalid\r\n"[..],
        ] {
            assert!(probe(response, 3).is_err(), "accepted malformed or oversized response {response:?}");
        }
    }

    #[test]
    fn load_result_refuses_success_after_the_deadline_even_with_buffered_bytes() {
        let timeout = Duration::from_millis(100);
        assert!(load_result_with_limits(200, 64, 64, Duration::from_millis(99), timeout).is_ok());
        for elapsed in [timeout, Duration::from_millis(101), Duration::from_secs(1)] {
            assert!(load_result_with_limits(200, 64, 64, elapsed, timeout).unwrap_err().contains("whole-request deadline"));
        }
        assert!(load_result_with_limits(200, 65, 64, Duration::ZERO, timeout).is_err());
        assert!(load_result_with_limits(200, 0, 64, Duration::ZERO, Duration::ZERO).is_err());
    }

    #[test]
    fn load_client_deadline_covers_trickling_response_body() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let mut request = [0u8; 4096];
            stream.read(&mut request).unwrap();
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n").unwrap();
            for _ in 0..100 {
                if stream.write_all(b"x").is_err() { break; }
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        let started = Instant::now();
        let result = load_test_get_with_limits("127.0.0.1", port, "/", 100, Duration::from_millis(100));
        assert!(result.is_err(), "trickling peer evaded whole-request timeout");
        assert!(started.elapsed() < Duration::from_secs(1));
        server.join().unwrap();
    }

    #[test]
    fn load_client_rejects_authority_and_request_line_injection_before_connecting() {
        for host in ["", "user@127.0.0.1", "127.0.0.1/path", "127.0.0.1\r\nInjected: true", "127.0.0.1#fragment"] {
            assert!(load_test_get_with_limits(host, 0, "/", 1, Duration::from_secs(1)).unwrap_err().contains("invalid load target host"));
        }
        for path in ["relative", "/white space", "/\r\nInjected: true", "/nul\0", "/fragment#hidden", "/tab\t"] {
            assert!(load_test_get_with_limits("127.0.0.1", 0, path, 1, Duration::from_secs(1)).unwrap_err().contains("invalid load request path"));
        }
    }

    #[test]
    fn parses_load_paths_with_missing_slashes() {
        assert_eq!(
            parse_load_paths("health, /jobs/summary,peers").unwrap(),
            vec![
                "/health".to_string(),
                "/jobs/summary".to_string(),
                "/peers".to_string()
            ]
        );
    }

    #[test]
    fn parses_load_target_host_and_port() {
        let target = parse_load_target("http://127.0.0.1:3000").unwrap();

        assert_eq!(target.host, "127.0.0.1");
        assert_eq!(target.port, 3000);
    }

    #[test]
    fn load_request_phase_timeout_validates_and_allocates_only_remaining_time() {
        let mut options = RuntimeOptions::default();
        assert_eq!(load_test_timeout(&options).unwrap(), Duration::from_secs(60));
        for (value, milliseconds) in [("1", 1), ("000500", 500), ("300000", 300000)] {
            options.settings.insert("load.timeout_ms".into(), value.into());
            assert_eq!(load_test_timeout(&options).unwrap(), Duration::from_millis(milliseconds));
        }
        for value in ["", "0", "+1", "-1", " 1", "1 ", "1.0", "１", "300001", "18446744073709551616", "private-canary"] {
            options.settings.insert("load.timeout_ms".into(), value.into());
            let error = load_test_timeout(&options).unwrap_err();
            assert_eq!(error, "load.timeout_ms must be unsigned decimal in 1..=300000");
            assert!(!error.contains("private-canary"));
        }
        let limit = Duration::from_secs(60);
        assert_eq!(load_request_budget(limit, Duration::ZERO), Some(Duration::from_secs(5)));
        assert_eq!(load_request_budget(limit, Duration::from_secs(57)), Some(Duration::from_secs(3)));
        assert_eq!(load_request_budget(limit, limit - Duration::from_nanos(1)), Some(Duration::from_nanos(1)));
        assert_eq!(load_request_budget(limit, limit), None);
        assert_eq!(load_request_budget(limit, limit + Duration::from_nanos(1)), None);
        assert_eq!(load_request_budget(Duration::ZERO, Duration::ZERO), None);
        assert_eq!(load_request_budget(limit, Duration::ZERO), Some(Duration::from_secs(5)));
    }

    #[test]
    fn load_target_preflight_validates_origins_and_redacts_rejected_values() {
        for (input, host, port) in [
            ("127.0.0.1:3000", "127.0.0.1", 3000),
            ("http://localhost:1/", "localhost", 1),
            ("http://service_name.test:65535", "service_name.test", 65535),
            ("http://[::1]:3000/", "::1", 3000),
            ("[2001:db8::1]:3000", "2001:db8::1", 3000),
        ] {
            let target = parse_load_target(input).unwrap();
            assert_eq!(target, LoadTarget { host: host.into(), port });
            assert!(load_http_host(&target.host).is_some());
        }
        assert_eq!(load_http_host("::1").as_deref(), Some("[::1]"));
        for input in ["", "localhost", "http://localhost", "http://:3000", "http://localhost:0", "http://localhost:+1", "http://localhost:65536", "http://localhost:bad", "https://localhost:3000", "ftp://localhost:3000", "http://user:private-canary@localhost:3000", "http://localhost:3000/private-canary", "http://localhost:3000/?private-canary", "http://localhost:3000/#private-canary", "http://localhost:3000//", "http://localhost:3000\\private-canary", "http://localhost:3000\r\nprivate-canary", "http://localhost:3000/ private-canary", "http://[not-ipv6]:3000", "http://::1:3000", "http://[::1]:0", "http://[fe80::1%25en0]:3000"] {
            let error = parse_load_target(input).unwrap_err();
            assert_eq!(error, "load.target must be an HTTP origin with an explicit port in 1..=65535", "{input:?}");
            assert!(!error.contains("private-canary"));
            assert!(parse_load_target("http://127.0.0.1:3000").is_ok());
        }
    }

    #[test]
    fn parses_direct_script_server_arguments() {
        let args = vec![
            "examples/server.oox".to_string(),
            "--skip-model-hydration".to_string(),
        ];

        assert_eq!(
            parse_serve_args(&args).unwrap(),
            ServeArgs {
                script: Some("examples/server.oox".to_string()),
                skip_model_hydration: true,
                compiled: false,
            }
        );
        assert!(parse_serve_args(&["examples/server.txt".to_string()]).is_err());
        assert!(
            parse_serve_args(&[
                "examples/server.oox".to_string(),
                "examples/hello.oox".to_string(),
            ])
            .is_err()
        );
        assert_eq!(
            parse_serve_args(&["--compiled".to_string(), "examples/server.oox".to_string(),])
                .unwrap(),
            ServeArgs {
                script: Some("examples/server.oox".to_string()),
                skip_model_hydration: false,
                compiled: true,
            }
        );
        assert!(parse_serve_args(&["--compiled".to_string(), "--compiled".to_string()]).is_err());
    }

    #[test]
    #[cfg(unix)]
    fn release_reference_checks_require_regular_files_after_path_match() {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::symlink;
        let root = temp_import_dir("regular-release-reference");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("reference");
        let fields = HashMap::from([("report".to_owned(), path.to_string_lossy().into_owned())]);
        assert!(!release_manifest_path_check("reference", &fields, "report", &path).ok);
        for kind in ["directory", "fifo", "dangling"] {
            match kind {
                "directory" => fs::create_dir(&path).unwrap(),
                "fifo" => {
                    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
                }
                "dangling" => symlink(root.join("absent"), &path).unwrap(),
                _ => unreachable!(),
            }
            let check = release_manifest_path_check("reference", &fields, "report", &path);
            assert!(!check.ok);
            assert!(check.detail.ends_with("regular_file=false"));
            if kind == "directory" { fs::remove_dir(&path).unwrap(); } else { fs::remove_file(&path).unwrap(); }
        }
        fs::write(&path, "").unwrap();
        assert!(release_manifest_path_check("reference", &fields, "report", &path).ok);
        let wrong = HashMap::from([("report".to_owned(), root.join("other").to_string_lossy().into_owned())]);
        assert!(!release_manifest_path_check("reference", &wrong, "report", &path).ok);
        let target = root.join("target");
        fs::rename(&path, &target).unwrap();
        symlink(&target, &path).unwrap();
        assert!(release_manifest_path_check("reference", &fields, "report", &path).ok);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn release_counts_require_canonical_decimal_and_exact_current_values() {
        for expected in [0, 1, usize::MAX] {
            let fields = HashMap::from([("sources".to_owned(), expected.to_string())]);
            assert!(release_count_check("release_sources", &fields, "sources", expected).ok);
            for value in [format!("0{expected}"), format!("+{expected}"), format!(" {expected}"), format!("{expected} "), "-1".into(), "1e0".into(), "1.0".into(), "184467440737095516160".into(), "".into(), "forged".into()] {
                let fields = HashMap::from([("sources".to_owned(), value)]);
                let check = release_count_check("release_sources", &fields, "sources", expected);
                assert!(!check.ok);
                assert_eq!(check.detail, "sources=<missing>");
            }
        }
        assert!(!release_count_check("release_sources", &HashMap::new(), "sources", 0).ok);
        let fields = HashMap::from([("sources".to_owned(), "2".to_owned())]);
        assert!(!release_count_check("release_sources", &fields, "sources", 1).ok);
    }

    #[test]
    fn installed_record_metadata_requires_writer_identity_counts_and_references() {
        for package in [PackageManifest::default(), PackageManifest {
            name: Some("demo".into()), version: Some("2.1.0".into()),
            sources: vec!["app.oox".into(), "lib.oox".into()],
            harnesses: vec!["app.ooxh".into()], assets: vec!["site.css".into()],
            models: vec![("fast".into(), "ollama://fast".into())],
            ..PackageManifest::default()
        }] {
            let fields = parse_evidence_record(&install_manifest_body(&package)).unwrap();
            assert!(installed_record_metadata_failures(&package, &fields).is_empty());
            for key in ["name", "version", "command_version", "status", "sources", "harnesses", "assets", "models", "runtime_boundary", "release_manifest", "security_report", "bench_report", "load_report"] {
                let mut changed = fields.clone();
                changed.remove(key);
                assert_eq!(installed_record_metadata_failures(&package, &changed), vec![key]);
                for value in ["forged".to_owned(), format!("0{}", fields[key])] {
                    changed.insert(key.to_owned(), value);
                    assert_eq!(installed_record_metadata_failures(&package, &changed), vec![key]);
                }
            }
            let mut extra = fields.clone();
            extra.insert("extension".into(), "compatible".into());
            assert!(installed_record_metadata_failures(&package, &extra).is_empty());
        }
    }

    #[test]
    #[cfg(unix)]
    fn release_and_install_records_publish_complete_bytes_and_refuse_unsafe_leaves() {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
        let package = PackageManifest { name: Some("fixture".into()), version: Some("1.0".into()), ..PackageManifest::default() };
        let changed = PackageManifest { name: package.name.clone(), version: Some("2.0".into()), ..PackageManifest::default() };
        let release = release_manifest_body_for_digest(&package, &"a".repeat(64));
        let installed = install_manifest_body(&package);
        let release_fields = parse_evidence_record(&release).unwrap();
        for key in ["sources", "harnesses", "assets", "linked_typecheck_sets", "models", "profiles", "ir_artifacts", "bytecode_artifacts"] {
            assert!(release_count_check("count", &release_fields, key, 0).ok);
        }
        assert_eq!(release_fields["status"], "ready");
        assert!(installed_record_metadata_failures(&package, &parse_evidence_record(&installed).unwrap()).is_empty());
        for (label, body, replacement) in [
            ("release", release, release_manifest_body_for_digest(&changed, &"b".repeat(64))),
            ("install", installed, install_manifest_body(&changed)),
        ] {
            for kind in ["symlink", "hardlink", "directory", "fifo"] {
                let root = temp_import_dir(&format!("record-publication-{label}-{kind}"));
                fs::create_dir_all(&root).unwrap();
                let path = root.join("record");
                let sentinel = root.join("sentinel");
                fs::write(&sentinel, "previous package record\n").unwrap();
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
                assert!(report_output::write_atomic(&path, body.as_bytes()).is_err());
                assert_eq!(fs::symlink_metadata(&path).unwrap().ino(), before.ino());
                assert_eq!(fs::read_to_string(&sentinel).unwrap(), "previous package record\n");
                if kind == "directory" { fs::remove_dir(&path).unwrap(); } else { fs::remove_file(&path).unwrap(); }
                report_output::write_atomic(&path, body.as_bytes()).unwrap();
                let metadata = fs::metadata(&path).unwrap();
                assert_eq!(metadata.nlink(), 1);
                assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
                assert_eq!(fs::read_to_string(&path).unwrap(), body);
                let mut old_reader = fs::File::open(&path).unwrap();
                report_output::write_atomic(&path, replacement.as_bytes()).unwrap();
                assert_eq!(fs::read_to_string(&path).unwrap(), replacement);
                assert_ne!(fs::metadata(&path).unwrap().ino(), metadata.ino());
                assert_eq!(read_strict_evidence_file(&path).unwrap()["version"], "2.0");
                let mut old_bytes = String::new();
                old_reader.read_to_string(&mut old_bytes).unwrap();
                assert_eq!(old_bytes, body);
                assert!(fs::read_dir(&root).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().starts_with(".oox-report-")));
                fs::remove_dir_all(root).unwrap();
            }
        }
    }

    #[test]
    #[cfg(unix)]
    fn runtime_boundary_publication_refuses_unsafe_leaves_and_replaces_completely() {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
        let mut package = PackageManifest { name: Some("fixture".into()), version: Some("1.0".into()), ..PackageManifest::default() };
        for kind in ["symlink", "hardlink", "directory", "fifo"] {
            let root = temp_import_dir(&format!("boundary-publication-{kind}"));
            fs::create_dir_all(&root).unwrap();
            let path = root.join("record.boundary");
            let sentinel = root.join("sentinel");
            fs::write(&sentinel, "previous boundary\n").unwrap();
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
            assert!(publish_runtime_boundary_at(&package, &path).is_err());
            assert_eq!(fs::symlink_metadata(&path).unwrap().ino(), before.ino());
            assert_eq!(fs::read_to_string(&sentinel).unwrap(), "previous boundary\n");
            if kind == "directory" { fs::remove_dir(&path).unwrap(); } else { fs::remove_file(&path).unwrap(); }
            publish_runtime_boundary_at(&package, &path).unwrap();
            let old_bytes = fs::read(&path).unwrap();
            assert_eq!(parse_evidence_record(std::str::from_utf8(&old_bytes).unwrap()).unwrap()["package_version"], package.version.as_ref().unwrap().as_str());
            let metadata = fs::metadata(&path).unwrap();
            assert_eq!(metadata.nlink(), 1);
            assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
            let mut old_reader = fs::File::open(&path).unwrap();
            package.version = Some(format!("{}-next", package.version.as_deref().unwrap()));
            publish_runtime_boundary_at(&package, &path).unwrap();
            let new_bytes = fs::read(&path).unwrap();
            assert_ne!(new_bytes, old_bytes);
            assert_ne!(fs::metadata(&path).unwrap().ino(), metadata.ino());
            assert_eq!(parse_evidence_record(std::str::from_utf8(&new_bytes).unwrap()).unwrap()["package_version"], package.version.as_ref().unwrap().as_str());
            let mut retained = Vec::new();
            old_reader.read_to_end(&mut retained).unwrap();
            assert_eq!(retained, old_bytes);
            assert!(fs::read_dir(&root).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().starts_with(".oox-report-")));
            let nested = root.join("nested/generated.boundary");
            publish_runtime_boundary_at(&package, &nested).unwrap();
            assert!(read_strict_evidence_file(&nested).is_ok());
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn runtime_boundary_records_package_and_command_versions() {
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("2.1.0".to_string()),
            active_profile: Some("production".to_string()),
            sources: vec!["main.oox".to_string(), "api.oox".to_string()],
            harnesses: vec!["core.ooxh".to_string()],
            assets: vec!["media/site.css".to_string()],
            models: vec![("fast".to_string(), "ollama://fast".to_string())],
            ..PackageManifest::default()
        };

        let body = runtime_boundary_body(&package);

        assert!(body.contains("format_version=1\n"));
        assert!(body.contains(&format!("command_version={COMMAND_VERSION}\n")));
        assert!(body.contains("package_name=demo\n"));
        assert!(body.contains("package_version=2.1.0\n"));
        assert!(body.contains("active_profile=production\n"));
        assert!(body.contains("compiler_artifact=build/bytecode/ooxc.oox.ooxbc\n"));
        assert!(body.contains("compiler_artifact_producer=oox-bootstrap\n"));
        assert!(body.contains("host_abi_manifest=runtime/host-abi-v1.manifest\n"));
        assert!(body.contains("sources=2\n"));
        assert!(body.contains("harnesses=1\n"));
        assert!(body.contains("assets=1\n"));
        assert!(body.contains("models=1\n"));
    }

    #[test]
    fn host_abi_manifest_rejects_shadowed_or_malformed_metadata() {
        let root = temp_import_dir("strict-host-abi");
        let path = root.join("runtime/host-abi-v1.manifest");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let source = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(host_abi_manifest_path())).unwrap();
        let fields = parse_key_value_text(&source);
        for (key, value) in &fields {
            if key.starts_with("contract_harness.") {
                let harness = root.join(value);
                fs::create_dir_all(harness.parent().unwrap()).unwrap();
                fs::write(harness, "check parse must-not-be-opened.oox\n").unwrap();
            }
        }
        for valid in [source.clone(), source.trim_end().into(), format!("# ABI note\n\n{source}").replace('\n', "\r\n")] {
            fs::write(&path, valid).unwrap();
            assert!(host_abi_manifest_is_valid(&path));
            assert!(host_abi_report(&path).is_ok());
        }
        for line in source.lines().filter(|line| line.contains('=')) {
            fs::write(&path, format!("{source}\n{line}\n")).unwrap();
            assert!(!host_abi_manifest_is_valid(&path), "accepted duplicate {line}");
            assert!(host_abi_report(&path).is_err());
        }
        for malformed in ["implementation=native", "ignored garbage", "=value", " owner.runtime=other", "note=bad\0value"] {
            fs::write(&path, format!("{source}\n{malformed}\n")).unwrap();
            assert!(!host_abi_manifest_is_valid(&path), "accepted {malformed:?}");
        }
        fs::write(&path, &source).unwrap();
        let snapshot = read_host_abi_file(&path).unwrap();
        for extra in ["capability.extra=unexpected", "capability.=unexpected", "capability.compiler.extra=unexpected"] {
            fs::write(&path, format!("{source}\n{extra}\n")).unwrap();
            assert!(!host_abi_manifest_is_valid(&path), "accepted {extra}");
            assert!(host_abi_report(&path).is_err());
            assert!(host_abi_fields_are_valid(&path, &snapshot));
        }
        assert!(parse_evidence_record("capability.compiler=value\n").is_err());
        for (key, value) in &fields {
            let invalid_values = if key.starts_with("removal_phase.") {
                vec!["0", "-1", "1.5", "later", "4294967296", " "]
            } else if ["capability.", "arguments.", "results.", "failures.", "limits.", "platforms.", "owner."]
                .iter().any(|prefix| key.starts_with(prefix)) {
                vec!["   ", "\u{00a0}"]
            } else { continue; };
            for invalid in invalid_values {
                fs::write(&path, source.replace(&format!("{key}={value}\n"), &format!("{key}={invalid}\n"))).unwrap();
                assert!(!host_abi_manifest_is_valid(&path), "accepted {key}={invalid:?}");
                assert!(host_abi_report(&path).is_err());
            }
        }
        fs::write(&path, source.replace("removal_phase.compiler=1", "removal_phase.compiler=7")).unwrap();
        assert!(host_abi_manifest_is_valid(&path));
        assert_eq!(parse_unique_key_value_record("capability.compiler=value\n", true).unwrap()["capability.compiler"], "value");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn host_abi_reader_bounds_bytes_utf8_and_recovers_without_waiving_contract_checks() {
        let path = temp_manifest_path("bounded-host-abi");
        let record = "format_version=1\ncapability.compiler=fixture\n";
        for body in [record.to_owned(), record.replace('\n', "\r\n")] {
            fs::write(&path, body).unwrap();
            assert_eq!(read_host_abi_file(&path).unwrap()["capability.compiler"], "fixture");
        }
        fs::File::create(&path).unwrap().set_len(HOST_ABI_MAX_BYTES + 1).unwrap();
        assert!(read_host_abi_file(&path).unwrap_err().contains("1048576 byte limit"));
        fs::write(&path, [0xff]).unwrap();
        assert!(read_host_abi_file(&path).unwrap_err().contains("utf-8"));
        let mut exact = format!("{record}#");
        exact.extend(std::iter::repeat_n(' ', HOST_ABI_MAX_BYTES as usize - exact.len()));
        fs::write(&path, &exact).unwrap();
        assert_eq!(read_host_abi_file(&path).unwrap()["capability.compiler"], "fixture");
        assert!(!host_abi_manifest_is_valid(&path), "bounded syntax cannot replace ABI contract checks");
        assert_eq!(fs::read_to_string(&path).unwrap(), exact);
        fs::write(&path, record).unwrap();
        assert!(read_host_abi_file(&path).is_ok());
        fs::remove_file(&path).unwrap();
        assert!(read_host_abi_file(&path).is_err());
    }

    #[test]
    fn host_abi_manifest_has_all_bootstrap_capabilities_and_removal_phases() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/host-abi-v1.manifest");

        assert!(host_abi_manifest_is_valid(&path));
    }

    #[test]
    fn host_abi_contract_harnesses_stay_within_the_package_root() {
        let root = std::env::temp_dir().join(format!(
            "objective-oxide-host-abi-harness-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let manifest = root.join("runtime/host-abi-v1.manifest");
        fs::create_dir_all(root.join("runtime")).unwrap();
        fs::create_dir_all(root.join("harnesses")).unwrap();
        fs::write(root.join("harnesses/contract.ooxh"), "name \"contract\"\ncheck parse must-not-be-opened.oox\n").unwrap();
        fs::write(&manifest, "format_version=1\n").unwrap();

        assert!(host_abi_contract_harness_is_valid(
            &manifest,
            "harnesses/contract.ooxh"
        ));
        assert!(!host_abi_contract_harness_is_valid(
            &manifest,
            "../harnesses/contract.ooxh"
        ));
        assert!(!host_abi_contract_harness_is_valid(
            &manifest,
            "harnesses/missing.ooxh"
        ));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn host_abi_report_lists_capabilities_in_removal_order_metadata() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../runtime/host-abi-v1.manifest");
        let report = host_abi_report(&path).unwrap();

        assert!(report.starts_with("host ABI: "));
        assert!(
            report.contains("compiler: phase 1, owner compiler-runtime, platforms linux,macos:")
        );
        assert!(
            report.contains("runtime: phase 2, owner compiler-runtime, platforms linux,macos:")
        );
        assert!(report.contains("server: phase 3, owner server-runtime, platforms linux,macos:"));
        assert!(
            report
                .contains("packaging: phase 5, owner release-engineering, platforms linux,macos:")
        );
        assert!(report.contains(
            "  arguments: source paths, package manifest, compiler settings, bytecode artifacts"
        ));
        assert!(report.contains(
            "  results: deterministic bytecode modules, compiler reports, package source plans"
        ));
        assert!(report.contains(
            "  failures: syntax, type, import-boundary, artifact, and execution diagnostics"
        ));
        assert!(
            report.contains("  limits: instruction, call-depth, output, and token-buffer budgets")
        );
        assert!(
            report.contains("  contract_harness: harnesses/compiler-bootstrap-package-plan.ooxh")
        );
    }

    #[test]
    fn install_manifest_records_installed_artifacts() {
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("2.1.0".to_string()),
            sources: vec!["main.oox".to_string(), "api.oox".to_string()],
            harnesses: vec!["core.ooxh".to_string()],
            assets: vec!["media/site.css".to_string()],
            models: vec![("fast".to_string(), "ollama://fast".to_string())],
            ..PackageManifest::default()
        };

        let body = install_manifest_body(&package);

        assert!(body.contains("name=demo\n"));
        assert!(body.contains("version=2.1.0\n"));
        assert!(body.contains(&format!("command_version={COMMAND_VERSION}\n")));
        assert!(body.contains("install_root=build/install/demo-2.1.0\n"));
        assert!(body.contains("launcher=build/install/demo-2.1.0/bin/oox\n"));
        assert!(body.contains("launcher_sha256=unavailable\n"));
        assert!(body.contains("command=build/install/demo-2.1.0/lib/oox-command\n"));
        assert!(body.contains("command_sha256=unavailable\n"));
        assert!(body.contains("bundle_root=build/install/demo-2.1.0/package\n"));
        assert!(body.contains("bundle_manifest=build/install/demo-2.1.0/package/oox.pkg\n"));
        assert!(body.contains(
            "compiler_artifact=build/install/demo-2.1.0/package/build/bytecode/ooxc.oox.ooxbc\n"
        ));
        assert!(body.contains("compiler_artifact_sha256=unavailable\n"));
        assert!(body.contains(
            "host_abi_manifest=build/install/demo-2.1.0/package/runtime/host-abi-v1.manifest\n"
        ));
        assert!(body.contains("host_abi_manifest_sha256=unavailable\n"));
        assert!(body.contains("runtime_boundary=build/runtime-boundary/demo-2.1.0.boundary\n"));
        assert!(body.contains("sources=2\n"));
        assert!(body.contains("harnesses=1\n"));
        assert!(body.contains("assets=1\n"));
        assert!(body.contains("models=1\n"));
        assert!(body.contains("status=installed\n"));
    }

    #[test]
    fn artifact_digests_stream_bytes_with_short_reads_and_fail_closed_on_io_errors() {
        struct Chunked { bytes: std::io::Cursor<Vec<u8>>, interrupted: bool, fail_after: Option<u64> }
        impl Read for Chunked {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                assert!(buffer.len() <= 64 * 1024);
                if !self.interrupted {
                    self.interrupted = true;
                    return Err(io::Error::from(io::ErrorKind::Interrupted));
                }
                if self.fail_after.is_some_and(|position| self.bytes.position() >= position) {
                    return Err(io::Error::from(io::ErrorKind::Other));
                }
                let count = buffer.len().min(17);
                self.bytes.read(&mut buffer[..count])
            }
        }
        for size in [0, 3, 65535, 65536, 65537, 1024 * 1024] {
            let bytes = (0..size).map(|index| (index % 251) as u8).collect::<Vec<_>>();
            let expected = hex_digest(&bytes);
            let mut reader = Chunked { bytes: io::Cursor::new(bytes), interrupted: false, fail_after: None };
            assert_eq!(artifact_reader_digest(&mut reader).unwrap(), expected);
        }
        let mut reader = Chunked { bytes: io::Cursor::new(vec![42; 100]), interrupted: false, fail_after: Some(17) };
        assert!(artifact_reader_digest(&mut reader).is_err());
        assert_eq!(artifact_reader_digest(&mut io::Cursor::new(b"abc")).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let path = temp_manifest_path("streamed-artifact");
        let bytes = vec![17; 128 * 1024 + 1];
        fs::write(&path, &bytes).unwrap();
        assert_eq!(artifact_file_digest(&path), hex_digest(&bytes));
        fs::remove_file(&path).unwrap();
        assert_eq!(artifact_file_digest(&path), "unavailable");
    }

    #[test]
    fn installed_layout_requires_the_generated_launcher_and_bundle_relationships() {
        let package = PackageManifest { name: Some("fixture".into()), version: Some("1.2.3".into()), ..PackageManifest::default() };
        let fields = parse_evidence_record(&install_manifest_body(&package)).unwrap();
        assert!(installed_layout_matches_package(&package, &fields));
        for key in ["install_root", "launcher", "command", "bundle_root", "bundle_manifest", "compiler_artifact", "host_abi_manifest"] {
            let mut changed = fields.clone();
            changed.insert(key.into(), "/tmp/detached-artifact".into());
            assert!(!installed_layout_matches_package(&package, &changed), "accepted detached {key}");
            changed.remove(key);
            assert!(!installed_layout_matches_package(&package, &changed), "accepted missing {key}");
        }
    }

    #[test]
    fn install_verification_refuses_missing_or_detached_layout_before_artifact_checks() {
        let package = PackageManifest {
            name: Some("layout-guard-fixture".into()),
            version: Some("1.2.3".into()),
            ..PackageManifest::default()
        };
        let fields = parse_evidence_record(&install_manifest_body(&package)).unwrap();
        let path = temp_manifest_path("install-layout-guard");
        let write_fields = |fields: &HashMap<String, String>| {
            let body = fields.iter().map(|(key, value)| format!("{key}={value}\n"))
                .collect::<String>();
            fs::write(&path, body).unwrap();
        };
        for key in ["install_root", "launcher", "command", "bundle_root", "bundle_manifest", "compiler_artifact", "host_abi_manifest"] {
            for replacement in [None, Some("/detached/artifact"), Some("build/install/../detached")] {
                let mut changed = fields.clone();
                match replacement {
                    Some(value) => { changed.insert(key.into(), value.into()); }
                    None => { changed.remove(key); }
                }
                write_fields(&changed);
                let check = release_install_manifest_check(&package, &path);
                assert!(!check.ok);
                assert_eq!(check.detail, "install_layout=false: manifest paths must match the expected package layout", "{key}");
            }
        }
        write_fields(&fields);
        let check = release_install_manifest_check(&package, &path);
        assert!(!check.ok, "a correct layout alone cannot certify an install");
        assert!(check.detail.starts_with("install_layout=true,"));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn installed_launcher_requires_current_generated_bytes_not_just_its_recorded_hash() {
        let root = temp_import_dir("installed-launcher");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("oox");
        let expected = install_launcher_body("../lib/oox-command");
        fs::write(&path, &expected).unwrap();
        assert!(installed_launcher_matches_generated(&path));
        for changed in [
            install_launcher_body("../lib/other-command"),
            expected.replace("exec ", "echo "),
            expected.replace("SCRIPT_SERVER=0", "SCRIPT_SERVER=1"),
            "#!/bin/sh\nexit 0\n".into(),
            String::new(),
        ] {
            fs::write(&path, changed).unwrap();
            let rewritten_digest = artifact_file_digest(&path);
            assert!(recorded_artifact_digest_matches(&path, Some(&rewritten_digest)));
            assert!(!installed_launcher_matches_generated(&path));
        }
        fs::remove_file(&path).unwrap();
        assert!(!installed_launcher_matches_generated(&path));
        assert!(!installed_launcher_matches_generated(&root));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn installed_launcher_bounds_bytes_and_recovers_without_changing_digest_semantics() {
        let root = temp_import_dir("bounded-installed-launcher");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("oox");
        let expected = install_launcher_body("../lib/oox-command");
        for bytes in [expected[..expected.len() - 1].as_bytes().to_vec(),
            [expected.as_bytes(), b"x"].concat(), vec![0xff; expected.len()]]
        {
            fs::write(&path, &bytes).unwrap();
            assert!(!installed_launcher_matches_generated(&path));
            assert_eq!(artifact_file_digest(&path), hex_digest(&bytes));
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
        fs::File::create(&path).unwrap().set_len(1024 * 1024 * 1024).unwrap();
        assert!(!installed_launcher_matches_generated(&path));
        assert_eq!(fs::metadata(&path).unwrap().len(), 1024 * 1024 * 1024);
        fs::write(&path, &expected).unwrap();
        assert!(installed_launcher_matches_generated(&path));
        assert_eq!(artifact_file_digest(&path), hex_digest(expected.as_bytes()));
        #[cfg(unix)]
        {
            let link = root.join("launcher-link");
            std::os::unix::fs::symlink(&path, &link).unwrap();
            assert!(installed_launcher_matches_generated(&link));
            assert_eq!(artifact_file_digest(&link), hex_digest(expected.as_bytes()));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn installed_artifact_digest_refuses_unavailable_sentinels_and_nonfiles() {
        let root = temp_import_dir("installed-digest");
        fs::create_dir_all(&root).unwrap();
        let file = root.join("artifact");
        fs::write(&file, "current artifact\n").unwrap();
        let digest = artifact_file_digest(&file);
        assert!(recorded_artifact_digest_matches(&file, Some(&digest)));
        for recorded in [None, Some("unavailable"), Some(""), Some("bad"), Some("0000000000000000000000000000000000000000000000000000000000000000")] {
            assert!(!recorded_artifact_digest_matches(&file, recorded));
        }
        assert!(!recorded_artifact_digest_matches(&file, Some(&digest.to_uppercase())));
        fs::write(&file, "changed artifact\n").unwrap();
        assert!(!recorded_artifact_digest_matches(&file, Some(&digest)));
        for path in [&root, &root.join("missing")] {
            assert_eq!(artifact_file_digest(path), "unavailable");
            assert!(!recorded_artifact_digest_matches(path, Some("unavailable")));
            assert!(!recorded_artifact_digest_matches(path, Some(&digest)));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn artifact_file_digest_changes_with_file_contents() {
        let path = temp_manifest_path("artifact-digest");
        fs::write(&path, "first").unwrap();
        let first = artifact_file_digest(&path);
        fs::write(&path, "second").unwrap();
        let second = artifact_file_digest(&path);

        assert_ne!(first, "unavailable");
        assert_ne!(first, second);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn bytecode_artifact_names_preserve_source_directory_identity() {
        assert_eq!(
            bytecode_output_name("stdlib/database.oox"),
            PathBuf::from("stdlib__database.oox.ooxbc")
        );
        assert_eq!(
            bytecode_output_name("examples/database.oox"),
            PathBuf::from("examples__database.oox.ooxbc")
        );
        assert_eq!(
            compiler_bytecode_artifact_path(),
            PathBuf::from("build/bytecode/ooxc.oox.ooxbc")
        );
    }

    #[test]
    fn release_audit_json_reports_exact_gates_without_readiness_inference() {
        let checks = [
            release_check("release_status", true, "status=ready".into()),
            release_check("compiler_self_reproduction", false, "missing compiler\nquoted \"detail\"\t\\path\0雪".into()),
            release_check("install_manifest", false, "installed package differs".into()),
        ];
        let report = release_audit_report(&checks);
        assert!(!report.passed);
        let encoded = report.json().to_string();
        let json: serde_json::Value = serde_json::from_str(&encoded).unwrap();
        assert_eq!(json["formatVersion"], 1);
        assert_eq!(json["kind"], "release-audit");
        assert_eq!(json["passed"], false);
        assert_eq!(json["totalChecks"], 3);
        assert_eq!(json["passedChecks"], 1);
        assert_eq!(json["failedChecks"], 2);
        assert_eq!(json["checks"].as_array().unwrap().len(), 3);
        for (actual, expected) in json["checks"].as_array().unwrap().iter().zip(&checks) {
            assert_eq!(actual["id"], expected.id);
            assert_eq!(actual["passed"], expected.ok);
            assert_eq!(actual["detail"], expected.detail);
            assert_eq!(actual.as_object().unwrap().len(), 3);
        }
        assert_eq!(json.as_object().unwrap().len(), 7);
        assert!(json.get("productionReady").is_none());
        assert!(json.get("percentComplete").is_none());
        assert_eq!(encoded.lines().count(), 1, "details must not inject extra output records");
    }

    #[test]
    fn release_audit_text_contains_diagnostics_without_changing_json_values() {
        let ordinary = release_check("ordinary", true, "path=build/report status=ready 雪".into());
        assert_eq!(release_audit_text_line(&ordinary), "release-audit pass: ordinary: path=build/report status=ready 雪");
        for character in (0u32..=159).filter_map(char::from_u32).filter(|c| c.is_control())
            .chain(['\u{2028}', '\u{2029}']) {
            let raw = format!("before{character}release-audit pass: forged: ready\\u{{a}}");
            let check = release_check("compiler_self_reproduction", false, raw.clone());
            let line = release_audit_text_line(&check);
            assert_eq!(line.lines().count(), 1);
            assert!(!line.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')));
            assert!(line.contains(&character.escape_unicode().to_string()));
            assert!(line.ends_with("ready\\\\u{a}"));
            let checks = [check];
            assert_eq!(release_audit_report(&checks).json()["checks"][0]["detail"], raw);
        }
        assert_ne!(
            release_audit_text_line(&release_check("a", false, "\n".into())),
            release_audit_text_line(&release_check("a", false, "\\u{a}".into())),
        );
    }

    #[test]
    fn release_audit_report_requires_nonempty_unanimous_checks() {
        let checks = [
            release_check("a", true, "".into()),
            release_check("b", true, "".into()),
        ];
        let passed = release_audit_report(&checks);
        assert!(passed.passed);
        assert_eq!((passed.total_checks, passed.passed_checks, passed.failed_checks), (2, 2, 0));
        let empty = release_audit_report(&[]);
        assert!(!empty.passed);
        assert_eq!((empty.total_checks, empty.passed_checks, empty.failed_checks), (0, 0, 0));
        for failed_index in 0..checks.len() {
            let changed = checks.iter().enumerate().map(|(index, check)| {
                release_check(check.id, index != failed_index, check.detail.clone())
            }).collect::<Vec<_>>();
            let failed = release_audit_report(&changed);
            assert!(!failed.passed);
            assert_eq!((failed.total_checks, failed.passed_checks, failed.failed_checks), (2, 1, 1));
        }
    }

    #[test]
    fn release_evidence_files_reject_duplicate_and_malformed_fields() {
        let root = temp_import_dir("strict-release-records");
        fs::create_dir_all(&root).unwrap();
        let record = "name=demo\nstatus=ready\npackage_sha256=abc\ncommand=bin/host\n";
        for name in ["release.manifest", "install.manifest", "runtime.boundary"] {
            let path = root.join(name);
            for valid in [record.into(), record.trim_end().into(), format!("# audit note\n\n{record}").replace('\n', "\r\n")] {
                fs::write(&path, valid).unwrap();
                let fields = read_strict_evidence_file(&path).unwrap();
                assert_eq!(fields["command"], "bin/host");
                assert!(release_field_check("release_status", &fields, "status", "ready").ok);
            }
            for invalid in [
                format!("status=failed\n{record}"), format!("{record}status=ready\n"),
                format!("{record}package_sha256=forged\n"), format!("{record}command=bin/other\n"),
                format!("{record}name=other\n"), format!("{record}ignored garbage\n"),
                format!("{record}=value\n"), format!("{record} status=ready\n"),
                format!("{record}note=bad\0value\n"),
            ] {
                fs::write(&path, invalid).unwrap();
                assert!(read_strict_evidence_file(&path).is_err());
                let fields = read_strict_evidence_file(&path).unwrap_or_default();
                assert!(!release_field_check("release_status", &fields, "status", "ready").ok);
            }
            fs::write(&path, [0xff, 0xfe]).unwrap();
            assert!(read_strict_evidence_file(&path).is_err());
            fs::remove_file(&path).unwrap();
            assert!(read_strict_evidence_file(&path).is_err());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn key_value_parser_ignores_non_field_lines() {
        let fields = parse_key_value_text("name=demo\nignored\nversion=1.0.0\n");

        assert_eq!(fields.get("name"), Some(&"demo".to_string()));
        assert_eq!(fields.get("version"), Some(&"1.0.0".to_string()));
        assert!(!fields.contains_key("ignored"));
    }

    #[test]
    fn compiler_package_release_gate_requires_nonempty_success_and_preserves_refusals() {
        let accepted = compiler_package_release_check(Ok(2));
        assert!(accepted.ok);
        assert_eq!(accepted.id, "compiler_package_artifacts");
        assert_eq!(accepted.detail, "2 package bytecode artifacts reproduced exactly");
        assert!(!compiler_package_release_check(Ok(0)).ok);
        for error in ["source plan mismatch", "missing artifact", "compiler-error\nunsupported emission", "bytecode has no main entry", "artifact does not reproduce"] {
            let check = compiler_package_release_check(Err(error.into()));
            assert!(!check.ok);
            assert_eq!(check.detail, error);
        }
    }

    #[test]
    fn compiler_package_verifier_refuses_plan_mismatch_before_artifact_reads() {
        let package = PackageManifest { sources: vec!["must-not-be-read.oox".into()], ..PackageManifest::default() };
        let snapshot = "oox-bytecode 1\nmodule compiler/ooxc.oox\nentry main\nfn main\npush_string \"other.oox\"\nreturn_value\nend\n";
        let error = verify_compiler_package_artifacts(&package, snapshot).unwrap_err();
        assert_eq!(error, "compiler artifact package check failed: compiler artifact package plan disagrees with native manifest validation");
    }

    #[test]
    fn compiler_package_verification_requires_exact_manifest_coverage() {
        let expected = vec!["compiler/ooxc.oox".into(), "app.oox".into()];
        assert!(verify_compiler_package_plan(&expected, &expected).is_ok());
        for actual in [
            vec![],
            vec!["compiler/ooxc.oox".into()],
            vec!["app.oox".into()],
            vec!["app.oox".into(), "compiler/ooxc.oox".into()],
            vec!["compiler/ooxc.oox".into(), "app.oox".into(), "extra.oox".into()],
            vec!["compiler/ooxc.oox".into(), "compiler/ooxc.oox".into()],
            vec!["compiler/ooxc.oox".into(), "../app.oox".into()],
        ] {
            assert!(verify_compiler_package_plan(&actual, &expected).is_err());
        }
        assert!(verify_compiler_package_plan(&[], &[]).is_err());
    }

    #[test]
    fn compiler_package_plan_executes_supplied_snapshot_without_reloading() {
        let snapshot = "oox-bytecode 1\nmodule compiler/ooxc.oox\nentry main\nfn main\npush_string \"compiler/ooxc.oox\\napp.oox\\n\"\nreturn_value\nend\n";
        assert_eq!(
            package_plan_with_compiler_snapshot("unused.ooxpkg", snapshot.into()).unwrap(),
            vec!["compiler/ooxc.oox", "app.oox"]
        );
        let empty = snapshot.replace("compiler/ooxc.oox\\napp.oox\\n", "");
        assert!(package_plan_with_compiler_snapshot("unused.ooxpkg", empty)
            .unwrap_err().contains("empty package source plan"));
    }

    #[test]
    fn compiler_snapshot_worker_executes_supplied_bytes_without_reloading_artifact() {
        let snapshot = "oox-bytecode 1\nmodule compiler/ooxc.oox\nentry main\nfn main\npush_string \"snapshot-output\"\nreturn_value\nend\n";
        assert_eq!(compile_with_compiler_snapshot("unused-test.oox", snapshot.into()).unwrap(), "snapshot-output");
    }

    #[test]
    fn compiler_self_artifact_comparison_requires_exact_current_reproduction() {
        let artifact = "oox-bytecode 1\nentry main\nfn main\npush_unit\nreturn\nend_fn\n";
        assert!(compiler_self_artifact_matches(artifact, artifact).is_ok());
        let changed = artifact.replace("push_unit", "push_string changed");
        assert!(compiler_self_artifact_matches(artifact, &changed).unwrap_err().contains("current source"));
        for invalid in ["", "compiler-error\nunsupported emission\nentry main\n", "oox-bytecode 1\nentry helper\n", "oox-bytecode 1\nentry mainHelper\n"] {
            assert!(compiler_self_artifact_matches(invalid, invalid).is_err(), "accepted {invalid:?}");
        }
    }

    #[test]
    fn release_csv_stream_reads_are_byte_bounded_and_utf8_strict() {
        use std::cell::Cell;
        use std::rc::Rc;
        struct Endless(Rc<Cell<usize>>);
        impl Read for Endless {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                buffer.fill(b'x');
                self.0.set(self.0.get() + buffer.len());
                Ok(buffer.len())
            }
        }
        assert_eq!(read_bounded_evidence_text(io::empty(), 0).unwrap(), "");
        let exact = "abc雪de";
        assert_eq!(exact.len(), 8);
        assert_eq!(read_bounded_evidence_text(exact.as_bytes(), 8).unwrap(), exact);
        for (bytes, limit) in [(exact.as_bytes(), 7), (&b"x"[..], 0), (&b"123456789"[..], 8)] {
            assert!(read_bounded_evidence_text(bytes, limit).unwrap_err().to_string().contains("byte limit"));
        }
        assert_eq!(read_bounded_evidence_text(&b"abc\xff"[..], 8).unwrap_err().kind(), io::ErrorKind::InvalidData);
        let count = Rc::new(Cell::new(0));
        assert!(read_bounded_evidence_text(Endless(count.clone()), 8).unwrap_err().to_string().contains("byte limit"));
        assert_eq!(count.get(), 9, "read only the allowance and one overflow probe");
        count.set(0);
        assert_eq!(read_bounded_evidence_text(Endless(count.clone()), u64::MAX).unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert_eq!(count.get(), 0);
        assert_eq!(read_bounded_evidence_text("recovered".as_bytes(), 9).unwrap(), "recovered");
    }

    #[test]
    fn release_csv_files_enforce_exact_limit_type_utf8_and_recovery() {
        let root = temp_import_dir("release-csv-reader");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("report.csv");
        assert!(read_release_csv_report(&path).is_err());
        assert!(read_release_csv_report(&root).is_err());
        fs::write(&path, vec![b'x'; RELEASE_CSV_REPORT_MAX_BYTES as usize]).unwrap();
        assert_eq!(read_release_csv_report(&path).unwrap().len(), RELEASE_CSV_REPORT_MAX_BYTES as usize);
        fs::OpenOptions::new().write(true).open(&path).unwrap().set_len(RELEASE_CSV_REPORT_MAX_BYTES + 1).unwrap();
        assert!(read_release_csv_report(&path).unwrap_err().contains("byte limit"));
        fs::write(&path, [0xff]).unwrap();
        assert!(read_release_csv_report(&path).is_err());
        fs::write(&path, "recovered\n").unwrap();
        assert_eq!(read_release_csv_report(&path).unwrap(), "recovered\n");
        #[cfg(unix)]
        {
            let alias = root.join("alias.csv");
            std::os::unix::fs::symlink(&path, &alias).unwrap();
            assert_eq!(read_release_csv_report(&alias).unwrap(), "recovered\n");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn report_capture_time_requires_positive_ascii_time_not_after_audit_clock() {
        for value in ["1", "0001", "999", "1000"] {
            let line = format!("captured_unix_ms={value}");
            assert!(report_capture_time_valid_at(Some(&line), Some(1000)), "{value}");
            assert!(!report_capture_time_valid_at(Some(&line), None));
            assert!(!report_capture_time_valid_at(Some(&line), Some(0)));
        }
        for value in ["", "0", "0000", "1001", "+1", "-1", " 1", "1 ", "1\t", "1\r", "1\n",
            "1\0", "１", "١", "1.0", "1e0", "NaN", "340282366920938463463374607431768211455",
            "340282366920938463463374607431768211456"] {
            let line = format!("captured_unix_ms={value}");
            assert!(!report_capture_time_valid_at(Some(&line), Some(1000)), "{value:?}");
        }
        for line in [None, Some("captured_unix_ms"), Some(" captured_unix_ms=1"), Some("captured_at=1")] {
            assert!(!report_capture_time_valid_at(line, Some(1000)));
        }
        assert!(report_capture_time_valid_at(Some("captured_unix_ms=1000"), Some(1000)));
        assert!(!report_capture_time_valid_at(Some("captured_unix_ms=1000"), Some(999)), "clock rollback must fail closed");
    }

    #[test]
    fn release_reports_share_future_and_malformed_capture_refusal_and_recover() {
        let digest = "a".repeat(64);
        let sources = vec![("main.oox".into(), 1)];
        let paths = vec!["/health".into()];
        let checks = vec![security_check("limits", SecurityStatus::Pass, "bounded".into())];
        let benchmark_rows = "source,bytes,lex_us,parse_us,typecheck_us,bytecode_us\nmain.oox,1,1,1,1,1\nTOTAL,1,1,1,1,1\n";
        let load_rows = "path,request,status,bytes,elapsed_us\n/health,1,200,2,1\nTOTAL,1,0,0,1\n";
        let security_rows = security_report_rows(&checks);
        let reports = [
            format!("package_sha256={digest}\ncaptured_unix_ms=1\n{benchmark_rows}"),
            format!("package_sha256={digest}\ncaptured_unix_ms=1\n{load_rows}"),
            format!("package_sha256={digest}\ncaptured_unix_ms=1\n{security_rows}"),
        ];
        let verify = |index, report: &str| match index {
            0 => bench_report_matches_sources(report, &digest, &sources),
            1 => load_report_matches_schedule(report, &digest, &paths, 1, Duration::from_secs(60)),
            _ => security_report_matches_checks(report, &digest, &checks),
        };
        for (index, report) in reports.iter().enumerate() {
            assert!(verify(index, report));
            for capture in ["340282366920938463463374607431768211455", "+1", "-1", "0", " 1", "1 ", "1\0", "１"] {
                let changed = report.replacen("captured_unix_ms=1", &format!("captured_unix_ms={capture}"), 1);
                assert!(!verify(index, &changed), "report {index} accepted {capture:?}");
                assert!(verify(index, report), "bad capture poisoned report {index}");
            }
            assert!(verify(index, &report.replace('\n', "\r\n")), "CRLF reports remain supported");
            assert!(verify(index, report.trim_end()), "final newline remains optional");
        }
    }

    #[test]
    fn benchmark_csv_source_fields_round_trip_commas_without_relaxing_numeric_rows() {
        assert!(matches!(benchmark_source_csv_field("src/main.oox"), std::borrow::Cow::Borrowed(_)));
        assert_eq!(benchmark_source_csv_field("src/a,b.oox"), "\"src/a,b.oox\"");
        assert_eq!(benchmark_source_csv_field("a\"b"), "\"a\"\"b\"");
        let digest = "a".repeat(64);
        let sources = vec![("src/a,b.oox".to_string(), 10), ("src/a,b.oox.extra.oox".to_string(), 20)];
        assert!(sources.iter().all(|(path, _)| valid_package_relative_path(path)));
        let header = format!("package_sha256={digest}\ncaptured_unix_ms=1\nsource,bytes,lex_us,parse_us,typecheck_us,bytecode_us\n");
        let rows = sources.iter().map(|(path, bytes)| format!("{},{bytes},1,2,3,4\n", benchmark_source_csv_field(path))).collect::<String>();
        let report = format!("{header}{rows}TOTAL,30,2,4,6,8\n");
        assert!(bench_report_matches_sources(&report, &digest, &sources));
        assert!(bench_report_matches_sources(&report.replace('\n', "\r\n"), &digest, &sources));
        assert!(bench_report_matches_sources(report.trim_end(), &digest, &sources));
        for field in ["src/a,b.oox", "\"src/a,b.oox\"x", "\"src/a,b.oox", "\"src/a,b.oox.extra.oox\"", "\"src/a,,b.oox\""] {
            let changed = report.replacen("\"src/a,b.oox\"", field, 1);
            assert!(!bench_report_matches_sources(&changed, &digest, &sources), "{field:?}");
            assert!(bench_report_matches_sources(&report, &digest, &sources));
        }
        for row in ["\"src/a,b.oox\",10,+1,2,3,4", "\"src/a,b.oox\",10,1,2,3,4,0", "\"src/a,b.oox\",\"10\",1,2,3,4"] {
            assert!(!bench_report_matches_sources(&report.replacen(rows.lines().next().unwrap(), row, 1), &digest, &sources));
        }
        let flood = format!("\"src/a,b.oox\",{}", ",".repeat(1024 * 1024));
        assert!(!bench_report_matches_sources(&report.replacen(rows.lines().next().unwrap(), &flood, 1), &digest, &sources));
    }

    #[test]
    fn release_csv_rows_have_fixed_borrowed_width_and_refuse_comma_floods() {
        assert_eq!(report_csv_row::<3>("a,b,c"), Some(["a", "b", "c"]));
        assert_eq!(report_csv_row::<3>("a,b,"), Some(["a", "b", ""]));
        assert_eq!(report_csv_row::<3>(",,c"), Some(["", "", "c"]));
        assert_eq!(report_csv_row::<2>("café,東京"), Some(["café", "東京"]));
        assert!(report_csv_row::<3>("a,b").is_none());
        assert!(report_csv_row::<3>("a,b,c,").is_none());
        assert!(report_csv_row::<1>("a,b").is_none());
        let flood = ",".repeat(RELEASE_CSV_REPORT_MAX_BYTES as usize);
        assert!(report_csv_row::<5>(&flood).is_none());
        assert!(report_csv_row::<6>(&flood).is_none());
        let source = String::from("alpha,beta");
        let row = report_csv_row::<2>(&source).unwrap();
        assert_eq!(row[0].as_ptr(), source.as_ptr());
        assert_eq!(row[1].as_ptr(), source[6..].as_ptr());
    }

    #[test]
    fn release_numeric_fields_require_unsigned_ascii_decimal_and_fit_their_type() {
        for value in ["0", "00", "1", "001", "340282366920938463463374607431768211455"] {
            assert!(parse_report_unsigned::<u128>(value).is_some(), "{value}");
        }
        for value in ["", "+0", "+1", "-1", " 1", "1 ", "1\t", "1\r", "1\0", "１", "١", "1.0", "1e0", "NaN", "340282366920938463463374607431768211456"] {
            assert!(parse_report_unsigned::<u128>(value).is_none(), "{value:?}");
        }
        assert_eq!(parse_report_unsigned::<u16>("65535"), Some(u16::MAX));
        assert!(parse_report_unsigned::<u16>("65536").is_none());
        assert!(parse_report_unsigned::<usize>("340282366920938463463374607431768211455").is_none());
    }

    #[test]
    fn benchmark_and_load_numeric_cells_refuse_signs_and_malformed_text_and_recover() {
        let digest = "a".repeat(64);
        let reports = [
            format!("package_sha256={digest}\ncaptured_unix_ms=1\nsource,bytes,lex_us,parse_us,typecheck_us,bytecode_us\nmain.oox,10,1,2,3,4\nTOTAL,10,1,2,3,4\n"),
            format!("package_sha256={digest}\ncaptured_unix_ms=1\npath,request,status,bytes,elapsed_us\n/health,1,200,2,1\nTOTAL,1,0,0,1\n"),
        ];
        let verify = |index, body: &str| if index == 0 {
            bench_report_matches_sources(body, &digest, &[("main.oox".into(), 10)])
        } else {
            load_report_matches_schedule(body, &digest, &["/health".into()], 1, Duration::from_secs(60))
        };
        for (index, report) in reports.iter().enumerate() {
            assert!(verify(index, report));
            let original = report.lines().map(|line| line.split(',').map(str::to_owned).collect::<Vec<_>>()).collect::<Vec<_>>();
            for row in [3, 4] {
                for column in 1..original[row].len() {
                    let value = &original[row][column];
                    for invalid in [format!("+{value}"), "-1".into(), "".into(), format!(" {value}"), format!("{value} "), "１".into(), "1e0".into(), "340282366920938463463374607431768211456".into()] {
                        let mut cells = original.clone(); cells[row][column] = invalid.clone();
                        let changed = cells.iter().map(|row| row.join(",")).collect::<Vec<_>>().join("\n");
                        assert!(!verify(index, &changed), "report={index} row={row} col={column} value={invalid:?}");
                    }
                    if !(index == 1 && row == 4 && [2, 3].contains(&column)) {
                        let mut cells = original.clone(); cells[row][column] = format!("00{value}");
                        let padded = cells.iter().map(|row| row.join(",")).collect::<Vec<_>>().join("\n");
                        assert!(verify(index, &padded), "leading zeros report={index} row={row} col={column}");
                    }
                    assert!(verify(index, report));
                }
            }
        }
    }

    #[test]
    fn release_bench_report_requires_exact_sources_bytes_and_totals() {
        let digest = "a".repeat(64);
        let sources = vec![("main.oox".into(), 10), ("lib/helper.oox".into(), 20)];
        let header = format!("package_sha256={digest}\ncaptured_unix_ms=1\nsource,bytes,lex_us,parse_us,typecheck_us,bytecode_us\n");
        let rows = "main.oox,10,1,2,3,4\nlib/helper.oox,20,5,6,7,8\n";
        let report = format!("{header}{rows}TOTAL,30,6,8,10,12\n");
        assert!(bench_report_matches_sources(&report, &digest, &sources));
        assert!(bench_report_matches_sources(report.trim_end(), &digest, &sources));
        assert!(bench_report_matches_sources(&report.replace('\n', "\r\n"), &digest, &sources));
        for forged in [
            String::new(), format!("{header}TOTAL,30,6,8,10,12\n"),
            report.replace("main.oox,10", "wrong.oox,10"),
            report.replace("lib/helper.oox,20", "main.oox,20"),
            report.replace("main.oox,10", "main.oox,9"),
            report.replace("main.oox,10,1,2,3,4\n", ""),
            report.replace("main.oox,10,1,2,3,4", "main.oox,10,1,2,3,4,extra"),
            report.replace("main.oox,10,1,2,3,4", "main.oox,10,1,2,3"),
            report.replace("main.oox,10,1,2,3,4", "main.oox,10,-1,2,3,4"),
            report.replace("main.oox,10,1,2,3,4", "main.oox,10,bad,2,3,4"),
            report.replace("main.oox,10,1,2,3,4", "main.oox,10,340282366920938463463374607431768211455,2,3,4"),
            report.replace("TOTAL,30,6,8,10,12", "TOTAL,29,6,8,10,12"),
            report.replace("TOTAL,30,6,8,10,12", "TOTAL,30,5,8,10,12"),
            report.replace("TOTAL,30,6,8,10,12", "TOTAL,30,6,7,10,12"),
            report.replace("TOTAL,30,6,8,10,12", "TOTAL,30,6,8,9,12"),
            report.replace("TOTAL,30,6,8,10,12", "TOTAL,30,6,8,10,11"),
            report.replace("TOTAL,30,6,8,10,12", "TOTAL,30,6,8,10,12,extra"),
            report.replace("captured_unix_ms=1", "captured_unix_ms=0"),
            report.replace("captured_unix_ms=1", "captured_unix_ms=bad"),
            report.replace("source,bytes,lex_us,parse_us,typecheck_us,bytecode_us\n", ""),
            report.replace(&digest, &"b".repeat(64)),
            format!("{report}TOTAL,30,6,8,10,12\n"),
            format!("{report}extra.oox,0,0,0,0,0\n"),
            format!("{header}lib/helper.oox,20,5,6,7,8\nmain.oox,10,1,2,3,4\nTOTAL,30,6,8,10,12\n"),
        ] {
            assert!(!bench_report_matches_sources(&forged, &digest, &sources), "accepted forged benchmark {forged:?}");
        }
        assert!(!bench_report_matches_sources(&report, &digest, &[]));
        assert!(!bench_report_matches_sources(&report, &digest, &[("main.oox".into(), 11), ("lib/helper.oox".into(), 20)]));
        let zero = format!("{header}empty.oox,0,0,0,0,0\nTOTAL,0,0,0,0,0\n");
        assert!(bench_report_matches_sources(&zero, &digest, &[("empty.oox".into(), 0)]));
    }

    #[test]
    fn benchmark_source_sizes_use_regular_file_metadata_and_preserve_order() {
        let root = temp_import_dir("benchmark-source-sizes");
        fs::create_dir_all(&root).unwrap();
        let first = root.join("first.oox"); let second = root.join("second.oox");
        fs::write(&first, [0, 255, 1]).unwrap();
        fs::File::create(&second).unwrap().set_len(64 * 1024 * 1024 + 1).unwrap();
        let package = PackageManifest {
            sources: vec![second.to_string_lossy().into_owned(), first.to_string_lossy().into_owned(), second.to_string_lossy().into_owned()],
            ..PackageManifest::default()
        };
        let expected = vec![(package.sources[0].clone(), 64 * 1024 * 1024 + 1), (package.sources[1].clone(), 3), (package.sources[2].clone(), 64 * 1024 * 1024 + 1)];
        assert_eq!(benchmark_source_sizes(&package).unwrap(), expected);
        #[cfg(unix)]
        {
            let link = root.join("linked.oox");
            std::os::unix::fs::symlink(&first, &link).unwrap();
            let linked = PackageManifest { sources: vec![link.to_string_lossy().into_owned()], ..PackageManifest::default() };
            assert_eq!(benchmark_source_sizes(&linked).unwrap()[0].1, 3);
        }
        fs::remove_file(&first).unwrap();
        assert!(benchmark_source_sizes(&package).unwrap_err().contains("first.oox"));
        fs::create_dir(&first).unwrap();
        assert!(benchmark_source_sizes(&package).unwrap_err().contains("regular file"));
        fs::remove_dir(&first).unwrap(); fs::write(&first, [0, 255, 1]).unwrap();
        assert_eq!(benchmark_source_sizes(&package).unwrap(), expected);
        assert_eq!(fs::read(&first).unwrap(), [0, 255, 1]);
        assert_eq!(fs::metadata(second).unwrap().len(), 64 * 1024 * 1024 + 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn release_bench_check_fails_closed_for_missing_source_or_report() {
        let root = temp_import_dir("bench-audit-missing");
        fs::create_dir_all(&root).unwrap();
        let report = root.join("bench.csv");
        let package = PackageManifest { sources: vec![root.join("missing.oox").to_string_lossy().into_owned()], ..PackageManifest::default() };
        assert!(!release_bench_check(&package, &report).ok);
        fs::write(&report, "package_sha256=unavailable\ncaptured_unix_ms=1\nTOTAL,0,0,0,0,0\n").unwrap();
        assert!(!release_bench_check(&package, &report).ok);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn release_load_rows_match_producer_response_and_recorded_request_limits() {
        let digest = "a".repeat(64);
        let paths = vec!["/health".to_string()];
        let header = format!("package_sha256={digest}\ncaptured_unix_ms=1\npath,request,status,bytes,elapsed_us\n");
        for (bytes, micros, accepted) in [
            ("0", "0", true), ("8388608", "4999999", true),
            ("08388608", "0004999999", true), ("8388609", "1", false),
            ("18446744073709551615", "1", false),
            ("18446744073709551616", "1", false),
            ("0", "5000000", false), ("0", "5000001", false),
            ("0", "340282366920938463463374607431768211455", false),
        ] {
            let report = format!("{header}/health,1,200,{bytes},{micros}\nTOTAL,1,0,0,{micros}\n");
            assert_eq!(load_report_matches_schedule(&report, &digest, &paths, 1, Duration::from_secs(60)), accepted, "{bytes}/{micros}");
        }
        let multiple = format!("{header}/health,1,200,0,4999999\n/health,2,200,8388608,4999999\nTOTAL,2,0,0,9999998\n");
        assert!(load_report_matches_schedule(&multiple, &digest, &paths, 2, Duration::from_secs(60)));
        assert!(load_result_with_limits(200, LOAD_MAX_RESPONSE_BYTES as usize, LOAD_MAX_RESPONSE_BYTES, LOAD_REQUEST_TIMEOUT - Duration::from_nanos(1), LOAD_REQUEST_TIMEOUT).is_ok());
        assert!(load_result_with_limits(200, 0, LOAD_MAX_RESPONSE_BYTES, LOAD_REQUEST_TIMEOUT, LOAD_REQUEST_TIMEOUT).is_err());
        assert!(load_result_with_limits(200, LOAD_MAX_RESPONSE_BYTES as usize + 1, LOAD_MAX_RESPONSE_BYTES, Duration::ZERO, LOAD_REQUEST_TIMEOUT).is_err());
    }

    #[test]
    fn release_load_report_requires_complete_successful_schedule() {
        let digest = "a".repeat(64);
        let paths = vec!["/health".into(), "/jobs/summary".into()];
        let header = format!("package_sha256={digest}\ncaptured_unix_ms=1\npath,request,status,bytes,elapsed_us\n");
        let rows = "/health,1,200,3,1\n/health,2,204,0,2\n/jobs/summary,1,299,7,3\n/jobs/summary,2,200,5,4\n";
        let report = format!("{header}{rows}TOTAL,4,0,0,10\n");
        assert!(load_report_matches_schedule(&report, &digest, &paths, 2, Duration::from_secs(60)));
        assert!(load_report_matches_schedule(report.trim_end(), &digest, &paths, 2, Duration::from_secs(60)));
        assert!(load_report_matches_schedule(&report.replace('\n', "\r\n"), &digest, &paths, 2, Duration::from_secs(60)));
        assert!(load_report_matches_schedule(&report, &digest, &paths, 2, Duration::from_micros(11)));
        for timeout in [Duration::ZERO, Duration::from_micros(9), Duration::from_micros(10)] {
            assert!(!load_report_matches_schedule(&report, &digest, &paths, 2, timeout));
        }
        for forged in [
            format!("{header}TOTAL,4,0,0,10\n"),
            report.replace("/health,1,200,3,1\n", ""),
            report.replace("/health,2,204,0,2", "/health,1,204,0,2"),
            report.replace("/jobs/summary", "/other"),
            report.replace("/health,1", "/health,2"),
            report.replace(",299,", ",300,"), report.replace(",299,", ",199,"),
            report.replace(",299,", ",0,"), report.replace(",299,", ",bad,"),
            report.replace(",7,3", ",-1,3"), report.replace(",7,3", ",7,bad"),
            report.replace(",7,3", ",7,340282366920938463463374607431768211455"),
            report.replace("TOTAL,4,0,0,10", "TOTAL,3,0,0,10"),
            report.replace("TOTAL,4,0,0,10", "TOTAL,4,1,0,10"),
            report.replace("TOTAL,4,0,0,10", "TOTAL,4,0,1,10"),
            report.replace("TOTAL,4,0,0,10", "TOTAL,4,0,0,9"),
            report.replace("captured_unix_ms=1", "captured_unix_ms=0"),
            report.replace("captured_unix_ms=1", "captured_unix_ms=bad"),
            report.replace("path,request,status,bytes,elapsed_us\n", ""),
            report.replace(&digest, &"b".repeat(64)),
            format!("{report}TOTAL,4,0,0,10\n"), format!("{report}/health,3,200,1,1\n"),
            report.replace("/health,1,200,3,1", "/health,1,200,3,1,extra"),
            format!("package_sha256={digest}\n{report}"),
        ] {
            assert!(!load_report_matches_schedule(&forged, &digest, &paths, 2, Duration::from_secs(60)), "accepted forged report {forged:?}");
        }
        assert!(!load_report_matches_schedule(&report, &digest, &paths, 3, Duration::from_secs(60)));
        assert!(!load_report_matches_schedule(&report, &digest, &paths, 0, Duration::from_secs(60)));
        assert!(!load_report_matches_schedule(&report, &digest, &[], 2, Duration::from_secs(60)));
        assert!(!load_report_matches_schedule(&report, &digest, &paths, usize::MAX, Duration::from_secs(60)));
    }

    #[test]
    fn load_schedule_defaults_match_generation_and_release_verification() {
        let mut options = RuntimeOptions::default();
        assert_eq!(load_test_schedule(&options).unwrap(), (vec!["/health".into()], 10));
        options.settings.insert("load.paths".into(), "health, /jobs/summary,health".into());
        options.settings.insert("load.requests".into(), "3".into());
        assert_eq!(load_test_schedule(&options).unwrap(), (vec!["/health".into(), "/jobs/summary".into(), "/health".into()], 3));
        options.settings.insert("load.paths".into(), " , ".into());
        options.settings.remove("load.requests");
        assert_eq!(load_test_schedule(&options).unwrap(), (vec!["/health".into()], 10));
        for value in ["0", "invalid", "-1", "+1", "", " 1", "1 ", "１", "10001", "184467440737095516160"] {
            options.settings.insert("load.requests".into(), value.into());
            assert!(load_test_schedule(&options).unwrap_err().contains("load.requests"), "{value:?}");
        }
    }

    #[test]
    fn load_schedule_enforces_path_and_total_work_boundaries_and_recovers() {
        let numeric_cells = format!(",{},{},{},{}\n", usize::MAX, u16::MAX, usize::MAX, u128::MAX);
        assert!(numeric_cells.len() <= LOAD_REPORT_ROW_OVERHEAD_BYTES);
        let fixed = format!("package_sha256={}\ncaptured_unix_ms={}\npath,request,status,bytes,elapsed_us\nTOTAL,{},{},0,{}\n", "f".repeat(64), u128::MAX, usize::MAX, usize::MAX, u128::MAX);
        assert!(fixed.len() <= LOAD_REPORT_FIXED_BYTES);
        let mut options = RuntimeOptions::default();
        options.settings.insert("load.requests".into(), "010000".into());
        assert_eq!(load_test_schedule(&options).unwrap().1, LOAD_MAX_TOTAL_REQUESTS);
        options.settings.insert("load.paths".into(), "/one,/two".into());
        assert!(load_test_schedule(&options).unwrap_err().contains("total requests"));
        options.settings.insert("load.requests".into(), "5000".into());
        assert_eq!(load_test_schedule(&options).unwrap().0.len(), 2);
        options.settings.insert("load.requests".into(), "1".into());
        let maximum = vec!["/health"; LOAD_MAX_PATHS].join(",");
        options.settings.insert("load.paths".into(), maximum.clone());
        assert_eq!(load_test_schedule(&options).unwrap().0.len(), LOAD_MAX_PATHS);
        options.settings.insert("load.paths".into(), format!("{maximum},/health"));
        assert!(load_test_schedule(&options).unwrap_err().contains("128 paths"));
        let maximum = format!("/{}", "a".repeat(LOAD_MAX_PATH_BYTES - 1));
        for path in [maximum.clone(), maximum[1..].to_string()] {
            options.settings.insert("load.paths".into(), path);
            assert_eq!(load_test_schedule(&options).unwrap().0[0].len(), LOAD_MAX_PATH_BYTES);
        }
        for path in [format!("{maximum}a"), format!("{}a", &maximum[1..]), "/bad path".into(), "/fragment#x".into(), "/bad\tpath".into(), "/bad\0path".into()] {
            options.settings.insert("load.paths".into(), path.clone());
            assert!(load_test_schedule(&options).is_err(), "{path:?}");
        }
        options.settings.insert("load.paths".into(), "/health".into());
        assert_eq!(load_test_schedule(&options).unwrap(), (vec!["/health".into()], 1));
        assert!(!valid_load_request_path(&format!("{maximum}a")));
        let utf8 = format!("/{}", "界".repeat(1365));
        assert_eq!(utf8.len(), LOAD_MAX_PATH_BYTES);
        assert_eq!(parse_load_paths(&utf8).unwrap()[0], utf8);
        assert!(parse_load_paths(&format!("{utf8}a")).is_err());
        let requests = (RELEASE_CSV_REPORT_MAX_BYTES as usize - LOAD_REPORT_FIXED_BYTES)
            / (maximum.len() + LOAD_REPORT_ROW_OVERHEAD_BYTES);
        options.settings.insert("load.paths".into(), maximum);
        options.settings.insert("load.requests".into(), requests.to_string());
        assert!(load_test_schedule(&options).is_ok());
        options.settings.insert("load.requests".into(), (requests + 1).to_string());
        assert!(load_test_schedule(&options).unwrap_err().contains("estimated report bytes"));
        options.settings.insert("load.requests".into(), "1".into());
        assert!(load_test_schedule(&options).is_ok());
    }

    #[test]
    fn release_load_check_requires_zero_failures() {
        let path = temp_manifest_path("load");
        fs::write(
            &path,
            "path,request,status,bytes,elapsed_us\nTOTAL,3,1,0,99\n",
        )
        .unwrap();

        let check = release_load_check(&PackageManifest::default(), &path);

        assert!(!check.ok);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn release_security_report_requires_every_current_check_and_capture() {
        let digest = "a".repeat(64);
        let checks = vec![
            security_check("limits", SecurityStatus::Pass, "bounded".into()),
            security_check("secrets", SecurityStatus::Warn, "environment-backed".into()),
        ];
        let header = format!("package_sha256={digest}\ncaptured_unix_ms=1\n");
        let rows = security_report_rows(&checks);
        let report = format!("{header}{rows}");
        assert!(security_report_matches_checks(&report, &digest, &checks));
        assert!(security_report_matches_checks(report.trim_end(), &digest, &checks));
        assert!(security_report_matches_checks(&report.replace('\n', "\r\n"), &digest, &checks));
        for forged in [
            String::new(), format!("package_sha256={digest}\n"), header.clone(),
            format!("{header}limits,pass,bounded\n"),
            format!("{header}{rows}limits,pass,bounded\n"),
            format!("{header}{rows}unknown,pass,ok\n"),
            report.replace("secrets,warn", "secrets,pass"),
            report.replace("limits,pass", "limits,fail"),
            report.replace("bounded", "changed detail"),
            report.replace("captured_unix_ms=1", "captured_unix_ms=0"),
            report.replace("captured_unix_ms=1", "captured_unix_ms=bad"),
            report.replace("captured_unix_ms=1", "captured_unix_ms=-1"),
            report.replace("captured_unix_ms=1", "captured_unix_ms=340282366920938463463374607431768211456"),
            report.replace(&digest, &"b".repeat(64)),
            format!("{header}package_sha256={digest}\n{rows}"),
            format!("{header}captured_unix_ms=2\n{rows}"),
            format!("{header}secrets,warn,environment-backed\nlimits,pass,bounded\n"),
        ] {
            assert!(!security_report_matches_checks(&forged, &digest, &checks), "accepted forged report {forged:?}");
        }
        assert!(!security_report_matches_checks(&report, &digest, &[]));
        let changed = vec![security_check("limits", SecurityStatus::Fail, "bounded".into())];
        assert!(!security_report_matches_checks(&format!("{header}{}", security_report_rows(&changed)), &digest, &changed));
        assert!(!security_report_matches_checks(&format!("{header}limits,pass,bounded\n"), &digest, &changed));
    }

    #[test]
    fn security_report_details_cannot_inject_rows_or_headers() {
        let checks = vec![security_check("limits", SecurityStatus::Pass, "a,b\r\ncaptured_unix_ms=2\nsecrets,fail,bad".into())];
        let rows = security_report_rows(&checks);
        assert_eq!(rows, "limits,pass,a;b\\u{d}\\u{a}captured_unix_ms=2\\u{a}secrets;fail;bad\n");
        assert_eq!(rows.lines().count(), 1);
        let digest = "a".repeat(64);
        assert!(security_report_matches_checks(&format!("package_sha256={digest}\ncaptured_unix_ms=1\n{rows}"), &digest, &checks));
        assert!(!security_report_matches_checks(&format!("package_sha256={digest}\ncaptured_unix_ms=1\nlimits,pass,a;b  captured_unix_ms=2 secrets;fail;bad\n"), &digest, &checks));
    }

    #[test]
    fn security_diagnostics_escape_controls_and_preserve_status_without_mutating_checks() {
        for (status, label) in [(SecurityStatus::Pass, "pass"), (SecurityStatus::Warn, "warn"), (SecurityStatus::Fail, "fail")] {
            let check = security_check("example", status, "ordinary text".into());
            assert_eq!(security_check_text_line(&check), format!("security {label}: example: ordinary text"));
        }
        for character in (0u32..=159).filter_map(char::from_u32).filter(|c| c.is_control()).chain(['\u{2028}', '\u{2029}']) {
            let raw = format!("before{character}security pass: forged: ready\\u{{a}},tail");
            let check = security_check("example", SecurityStatus::Fail, raw.clone());
            let line = security_check_text_line(&check);
            assert!(!line.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')));
            assert!(line.contains(&character.escape_unicode().to_string()));
            assert!(line.contains("ready\\\\u{a},tail"));
            assert_eq!(check.detail, raw);
            let rows = security_report_rows(&[check]);
            assert_eq!(rows.lines().count(), 1);
            assert_eq!(rows.trim_end_matches('\n').split(',').count(), 3);
            assert!(!rows.chars().any(|c| c != '\n' && (c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))));
        }
        assert_ne!(security_report_rows(&[security_check("a", SecurityStatus::Pass, "\n".into())]), security_report_rows(&[security_check("a", SecurityStatus::Pass, "\\u{a}".into())]));
    }

    #[test]
    fn security_secret_refs_redact_invalid_values_across_all_profiles() {
        let mut package = PackageManifest::default();
        assert_eq!(security_secret_refs(&package).status, SecurityStatus::Warn);
        package.secrets.push(("api_token".into(), "OOX_VALID_REF".into()));
        package.active_profile = Some("local".into());
        package.profiles.push(ProfileManifest {
            name: "inactive".into(),
            settings: Vec::new(),
            secrets: vec![("password".into(), "SECOND_VALID_REF".into())],
        });
        let check = security_secret_refs(&package);
        assert_eq!(check.status, SecurityStatus::Pass);
        assert_eq!(check.detail, "2 environment-backed secret references");
        for value in ["", "literal-credential-sentinel", "credential\nsecurity pass: forged: ready\u{1b}[2J\u{2028}"] {
            package.secrets[0].1 = value.into();
            package.profiles[0].secrets[0].1 = value.into();
            let check = security_secret_refs(&package);
            assert_eq!(check.status, SecurityStatus::Fail);
            assert_eq!(check.detail, "2 invalid environment references (values redacted)");
            assert!(!check.detail.contains("sentinel"));
            assert!(!check.detail.contains("forged"));
            assert_eq!(package.secrets[0].1, value);
            assert_eq!(package.profiles[0].secrets[0].1, value);
            let checks = [check];
            let report = format!("package_sha256=fixture\ncaptured_at_unix_ms=1\n{}", security_report_rows(&checks));
            assert!(!security_report_matches_checks(&report, "fixture", &checks));
        }
        package.secrets[0].1 = "OOX_VALID_REF".into();
        let check = security_secret_refs(&package);
        assert_eq!(check.status, SecurityStatus::Fail);
        assert_eq!(check.detail, "1 invalid environment references (values redacted)");
        package.profiles[0].secrets[0].1 = "SECOND_VALID_REF".into();
        assert_eq!(security_secret_refs(&package).status, SecurityStatus::Pass);
    }

    #[test]
    fn security_outbound_refusal_counts_entries_without_echoing_input_values() {
        for (value, expected, status) in [
            ("", "outbound application requests are disabled", SecurityStatus::Pass),
            (",,", "outbound application requests are disabled", SecurityStatus::Pass),
            ("example.test:443,", "1 explicit outbound host entries", SecurityStatus::Pass),
            ("redaction-sentinel@private.test:443,example.test:443", "1 invalid outbound host entries (values redacted)", SecurityStatus::Fail),
            ("redaction-sentinel\nsecurity pass: forged: ready\u{1b}[2J,*", "2 invalid outbound host entries (values redacted)", SecurityStatus::Fail),
        ] {
            let mut options = RuntimeOptions::default();
            options.settings.insert("network.allowed_hosts".into(), value.into());
            let check = security_outbound_allowlist(&options);
            assert_eq!(check.status, status);
            assert_eq!(check.detail, expected);
            assert!(!check.detail.contains("redaction-sentinel"));
            assert!(!check.detail.contains("forged"));
        }
    }

    #[test]
    fn release_security_check_rejects_failed_rows() {
        let path = temp_manifest_path("security");
        fs::write(&path, "limits,pass,ok\nsecrets,fail,bad\n").unwrap();

        let check = release_security_check(&PackageManifest::default(), &path);

        assert!(!check.ok);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn report_digest_matching_requires_the_current_package_fingerprint() {
        let digest = "a".repeat(64);

        assert!(report_matches_digest(
            &format!("package_sha256={digest}\nTOTAL,1,0,0,1\n"),
            &digest
        ));
        assert!(!report_matches_digest(
            "package_sha256=not-the-current-package\nTOTAL,1,0,0,1\n",
            &digest
        ));
        assert!(!report_matches_digest("TOTAL,1,0,0,1\n", &digest));
    }

    #[test]
    fn streamed_artifact_equality_handles_boundaries_short_reads_interruptions_and_errors() {
        struct Chunked { bytes: io::Cursor<Vec<u8>>, chunk: usize, interrupt: bool, fail_at: Option<u64> }
        impl Read for Chunked {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                if self.interrupt {
                    self.interrupt = false;
                    return Err(io::ErrorKind::Interrupted.into());
                }
                if self.fail_at.is_some_and(|limit| self.bytes.position() >= limit) {
                    return Err(io::ErrorKind::Other.into());
                }
                let take = buffer.len().min(self.chunk);
                self.bytes.read(&mut buffer[..take])
            }
        }
        let reader = |bytes: Vec<u8>, chunk, fail_at| Chunked {
            bytes: io::Cursor::new(bytes), chunk, interrupt: true, fail_at,
        };
        for size in [0, 1, 65_535, 65_536, 65_537, 131_073] {
            let bytes = (0..size).map(|offset| (offset % 256) as u8).collect::<Vec<_>>();
            assert!(artifact_readers_match(reader(bytes.clone(), 7, None), reader(bytes.clone(), 1031, None)).unwrap());
            let mut extended = bytes.clone(); extended.push(0xff);
            assert!(!artifact_readers_match(reader(bytes.clone(), 31, None), reader(extended.clone(), 5, None)).unwrap());
            assert!(!artifact_readers_match(reader(extended, 13, None), reader(bytes.clone(), 4096, None)).unwrap());
            if size > 0 {
                let mut changed = bytes.clone(); changed[size - 1] ^= 0xff;
                assert!(!artifact_readers_match(reader(bytes.clone(), 17, None), reader(changed, 3, None)).unwrap());
            }
            for fail_left in [true, false] {
                let left = reader(bytes.clone(), 11, if fail_left { Some(0) } else { None });
                let right = reader(bytes.clone(), 11, if fail_left { None } else { Some(0) });
                assert!(artifact_readers_match(left, right).is_err());
            }
        }
        let bytes = vec![42; 131_073];
        assert!(artifact_readers_match(reader(bytes.clone(), 4096, Some(65_536)), reader(bytes, 19, None)).is_err());
    }

    #[test]
    fn regular_file_equality_preserves_binary_symlinks_and_refuses_nonfiles() {
        let root = temp_import_dir("streamed-equality-files");
        fs::create_dir_all(&root).unwrap();
        let left = root.join("left"); let right = root.join("right");
        let bytes = (0..131_073).map(|offset| (offset % 256) as u8).collect::<Vec<_>>();
        fs::write(&left, &bytes).unwrap(); fs::write(&right, &bytes).unwrap();
        assert!(regular_files_match(&left, &right));
        #[cfg(unix)]
        {
            let link = root.join("link");
            std::os::unix::fs::symlink(&right, &link).unwrap();
            assert!(regular_files_match(&left, &link));
        }
        fs::write(&right, b"different").unwrap();
        assert!(!regular_files_match(&left, &right));
        fs::remove_file(&right).unwrap();
        assert!(!regular_files_match(&left, &right));
        fs::create_dir(&right).unwrap();
        assert!(!regular_files_match(&left, &right));
        assert!(!regular_files_match(&right, &left));
        assert_eq!(fs::read(left).unwrap(), bytes);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn installed_package_contents_require_every_source_and_bytecode_artifact() {
        let root = temp_manifest_path("bundle-contents");
        let source = root.join("source");
        let bundle = root.join("bundle");
        let package = PackageManifest {
            sources: vec!["main.oox".into(), "lib/helper.oox".into()],
            harnesses: vec!["harnesses/main.ooxh".into()],
            assets: vec!["media/binary.bin".into()],
            typecheck_sets: vec![vec!["linked.oox".into()]],
            serve_harness: Some("harnesses/server.ooxh".into()),
            models: vec![("image".into(), "diffusion://onnx/models/test".into())],
            ..PackageManifest::default()
        };
        let paths = [
            "oox.pkg", "runtime/host-abi-v1.manifest", "main.oox", "lib/helper.oox",
            "linked.oox", "harnesses/main.ooxh", "harnesses/server.ooxh",
            "media/binary.bin", "scripts/oox_onnx_image.py",
            "build/bytecode/main.oox.ooxbc", "build/bytecode/lib__helper.oox.ooxbc",
        ];
        let original = b"original\0\xff\n";
        for path in paths {
            for base in [&source, &bundle] {
                let file = base.join(path);
                fs::create_dir_all(file.parent().unwrap()).unwrap();
                fs::write(file, original).unwrap();
            }
        }
        assert!(package_bundle_matches(&package, &source, &bundle));
        for path in paths {
            let installed = bundle.join(path);
            fs::write(&installed, b"tampered").unwrap();
            assert!(!package_bundle_matches(&package, &source, &bundle), "accepted changed {path}");
            fs::remove_file(&installed).unwrap();
            assert!(!package_bundle_matches(&package, &source, &bundle), "accepted missing {path}");
            fs::write(&installed, original).unwrap();
            let expected = source.join(path);
            fs::remove_file(&expected).unwrap();
            assert!(!package_bundle_matches(&package, &source, &bundle), "accepted unavailable source {path}");
            fs::write(expected, original).unwrap();
            assert!(package_bundle_matches(&package, &source, &bundle));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn streamed_package_fingerprints_match_v1_raw_byte_framing() {
        let root = temp_import_dir("streamed-package-fingerprint");
        let paths = ["asset.bin", "check.oox", "main.oox", "scripts/oox_onnx_image.py", "serve.ooxh", "test.ooxh"];
        let package = PackageManifest {
            sources: vec!["main.oox".into()],
            typecheck_sets: vec![vec!["check.oox".into(), "main.oox".into()]],
            harnesses: vec!["test.ooxh".into()],
            assets: vec!["asset.bin".into()],
            serve_harness: Some("serve.ooxh".into()),
            models: vec![("image".into(), "diffusion://onnx/models/local".into())],
            ..PackageManifest::default()
        };
        fs::create_dir_all(root.join("runtime")).unwrap();
        for size in [0, 1, 65_535, 65_536, 65_537, 131_073] {
            for (index, path) in paths.iter().chain(["oox.pkg", HOST_ABI_MANIFEST_RELATIVE_PATH].iter()).enumerate() {
                let path = root.join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                let bytes = (0..size + index).map(|offset| (offset % 256) as u8).collect::<Vec<_>>();
                fs::write(path, bytes).unwrap();
            }
            // Independent reference retains the original whole-file algorithm.
            let mut reference = Sha256::new();
            reference.update(b"objective-oxide-package-source-digest-v1\n");
            for path in paths {
                reference.update(path.as_bytes());
                reference.update([0]);
                reference.update(fs::read(root.join(path)).unwrap());
                reference.update([0]);
            }
            reference.update(b"oox.pkg\0");
            reference.update(fs::read(root.join("oox.pkg")).unwrap());
            reference.update(HOST_ABI_MANIFEST_RELATIVE_PATH.as_bytes());
            reference.update([0]);
            reference.update(fs::read(root.join(HOST_ABI_MANIFEST_RELATIVE_PATH)).unwrap());
            assert_eq!(package_source_digest_in_root(&package, &root).unwrap(), hex_digest(&reference.finalize()), "size={size}");
        }
        let asset = root.join("asset.bin");
        #[cfg(unix)]
        {
            let before = package_source_digest_in_root(&package, &root).unwrap();
            fs::rename(&asset, root.join("asset-target")).unwrap();
            std::os::unix::fs::symlink(root.join("asset-target"), &asset).unwrap();
            assert_eq!(package_source_digest_in_root(&package, &root).unwrap(), before);
        }
        fs::remove_file(&asset).unwrap();
        fs::create_dir(&asset).unwrap();
        assert!(package_source_digest_in_root(&package, &root).unwrap_err().contains("regular file"));
        fs::remove_dir(&asset).unwrap();
        assert!(package_source_digest_in_root(&package, &root).unwrap_err().contains("asset.bin"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_digest_changes_when_the_host_abi_manifest_changes() {
        let root = std::env::temp_dir().join(format!(
            "objective-oxide-package-digest-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("runtime")).unwrap();
        fs::write(
            root.join("main.oox"),
            "function main() { println(\"ok\"); }\n",
        )
        .unwrap();
        fs::write(root.join("oox.pkg"), "source \"main.oox\"\n").unwrap();
        let host_abi = root.join(HOST_ABI_MANIFEST_RELATIVE_PATH);
        fs::write(&host_abi, "format_version=1\ncapability.runtime=first\n").unwrap();

        let package = PackageManifest {
            sources: vec!["main.oox".to_string()],
            ..PackageManifest::default()
        };
        let before = package_source_digest_in_root(&package, &root).unwrap();
        fs::write(&host_abi, "format_version=1\ncapability.runtime=second\n").unwrap();
        let after = package_source_digest_in_root(&package, &root).unwrap();

        assert_ne!(before, after);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn onnx_runtime_support_is_conditional_and_deduplicated() {
        let mut package = PackageManifest::default();
        assert!(package_runtime_support_paths(&package).is_empty());
        package.models.push(("text".to_string(), "ollama://model".to_string()));
        assert!(package_runtime_support_paths(&package).is_empty());
        for name in ["first", "second"] {
            package.models.push((name.to_string(), "diffusion://onnx/models/local".to_string()));
        }
        assert_eq!(package_runtime_support_paths(&package), vec!["scripts/oox_onnx_image.py"]);
    }

    #[test]
    fn installed_command_comparison_rejects_stale_and_missing_hosts() {
        let root = temp_import_dir("installed-command-host");
        fs::create_dir_all(&root).unwrap();
        let host = root.join("host");
        let installed = root.join("installed");
        assert!(!installed_command_matches_host(&installed, &host));
        fs::write(&host, "current host").unwrap();
        assert!(!installed_command_matches_host(&installed, &host));
        fs::write(&installed, "current host").unwrap();
        assert!(installed_command_matches_host(&installed, &host));
        fs::write(&installed, "previous host").unwrap();
        assert!(!installed_command_matches_host(&installed, &host));
        fs::copy(&host, &installed).unwrap();
        assert!(installed_command_matches_host(&installed, &host));
        fs::remove_file(&host).unwrap();
        assert!(!installed_command_matches_host(&installed, &host));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn onnx_runtime_support_is_fingerprinted_and_bundle_audited() {
        let root = temp_import_dir("onnx-runtime-support");
        let bundle = root.join("bundle");
        fs::create_dir_all(root.join("runtime")).unwrap();
        fs::create_dir_all(root.join("scripts")).unwrap();
        fs::create_dir_all(bundle.join("scripts")).unwrap();
        fs::write(root.join("oox.pkg"), "model \"image\" \"diffusion://onnx/models/local\"\n").unwrap();
        fs::write(root.join(HOST_ABI_MANIFEST_RELATIVE_PATH), "format_version=1\n").unwrap();
        let package = PackageManifest {
            models: vec![("image".to_string(), "diffusion://onnx/models/local".to_string())],
            ..PackageManifest::default()
        };
        let script = root.join("scripts/oox_onnx_image.py");
        assert!(package_source_digest_in_root(&package, &root).unwrap_err().contains("oox_onnx_image.py"));
        assert!(!package_runtime_support_matches(&package, &root, &bundle));
        fs::write(&script, "print('first')\n").unwrap();
        let first = package_source_digest_in_root(&package, &root).unwrap();
        fs::copy(&script, bundle.join("scripts/oox_onnx_image.py")).unwrap();
        assert!(package_runtime_support_matches(&package, &root, &bundle));
        fs::write(&script, "print('second')\n").unwrap();
        assert_ne!(first, package_source_digest_in_root(&package, &root).unwrap());
        assert!(!package_runtime_support_matches(&package, &root, &bundle));
        fs::copy(&script, bundle.join("scripts/oox_onnx_image.py")).unwrap();
        assert!(package_runtime_support_matches(&package, &root, &bundle));
        fs::remove_file(bundle.join("scripts/oox_onnx_image.py")).unwrap();
        assert!(!package_runtime_support_matches(&package, &root, &bundle));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_target_origin_normalizes_case_and_default_port_without_dns() {
        let expected = Some(("staging.example.test".into(), 443));
        for target in ["https://staging.example.test", "https://STAGING.EXAMPLE.TEST:443/health?probe=1"] {
            assert_eq!(staging_target_origin(target), expected);
        }
        assert_eq!(staging_target_origin("https://staging.example.test:8443/"), Some(("staging.example.test".into(), 8443)));
        assert_eq!(staging_target_origin("https://[::1]:443/health"), staging_target_origin("https://[::1]/"));
        assert_ne!(staging_target_origin("https://localhost"), staging_target_origin("https://127.0.0.1"));
        assert_ne!(staging_target_origin("https://staging.example.test."), expected);
        for invalid in ["http://staging.example.test", "https://user:credential@staging.example.test", "https://staging.example.test:0", "https://staging.example.test/#fragment"] {
            assert!(staging_target_origin(invalid).is_none());
        }
    }

    #[test]
    fn staging_evidence_refuses_mixed_origins_and_recovers_without_rewriting() {
        let root = temp_import_dir("staging-origin-binding");
        fs::create_dir_all(&root).unwrap();
        let digest = "d".repeat(64);
        for (gate, name) in STAGING_EVIDENCE_REQUIREMENTS {
            fs::write(root.join(name), staging_evidence_record(gate, &digest)).unwrap();
        }
        let audit = || staging_evidence_checks_at(&root, &digest, Some(1_800_000_000));
        assert!(audit().iter().all(|check| check.ok));
        for (gate, name) in STAGING_EVIDENCE_REQUIREMENTS {
            let path = root.join(name);
            let original = staging_evidence_record(gate, &digest);
            let equivalent = original.replace("https://staging.example.test", "https://STAGING.EXAMPLE.TEST:443/health?probe=1");
            fs::write(&path, &equivalent).unwrap();
            assert!(audit().iter().all(|check| check.ok));
            assert_eq!(fs::read_to_string(&path).unwrap(), equivalent);
            for target in ["https://other.example.test/health?credential-sentinel", "https://staging.example.test:8443", "https://[::1]"] {
                let mixed = original.replace("https://staging.example.test", target);
                fs::write(&path, &mixed).unwrap();
                let checks = audit();
                assert_eq!(checks.len(), 5);
                assert!(checks.iter().all(|check| !check.ok && check.detail.contains("inconsistent_staging_origins")));
                assert!(checks.iter().all(|check| !check.detail.contains("credential-sentinel") && !check.detail.contains("other.example.test")));
                assert_eq!(fs::read_to_string(&path).unwrap(), mixed);
            }
            fs::write(&path, &original).unwrap();
            assert!(audit().iter().all(|check| check.ok));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_recovery_evidence_requires_restart_before_capture_and_recovers() {
        let root = temp_import_dir("staging-recovery-timeline");
        fs::create_dir_all(&root).unwrap();
        let digest = "d".repeat(64);
        for (gate, name) in STAGING_EVIDENCE_REQUIREMENTS {
            fs::write(root.join(name), staging_evidence_record(gate, &digest)).unwrap();
        }
        let path = root.join("recovery.evidence");
        let original = fs::read_to_string(&path).unwrap();
        let audit = || staging_evidence_checks_at(&root, &digest, Some(1_800_000_000));
        assert!(audit().iter().all(|check| check.ok));
        for restart in ["", "verified", "credential-sentinel", "2026-02-29T00:00:00Z", "2026-08-28T00:00:01Z", "9999-12-31T23:59:59Z", "2026-08-27T00:00:00+00:00"] {
            let record = original.replace("restarted_at=2026-08-28T00:00:00Z", &format!("restarted_at={restart}"));
            fs::write(&path, &record).unwrap();
            let checks = audit();
            assert_eq!(checks.iter().filter(|check| !check.ok).count(), 1);
            let recovery = checks.iter().find(|check| check.id == "recovery").unwrap();
            assert!(recovery.detail.contains("invalid_recovery_timeline"));
            assert!(!recovery.detail.contains("credential-sentinel"));
            assert_eq!(fs::read_to_string(&path).unwrap(), record);
        }
        fs::write(&path, original.replace("restarted_at=2026-08-28T00:00:00Z\n", "")).unwrap();
        assert!(!audit().iter().find(|check| check.id == "recovery").unwrap().ok);
        for restart in ["0001-01-01T00:00:00Z", "2000-02-29T23:59:59Z", "2026-08-27T23:59:59Z", "2026-08-28T00:00:00Z"] {
            let record = original.replace("restarted_at=2026-08-28T00:00:00Z", &format!("restarted_at={restart}"));
            fs::write(&path, &record).unwrap();
            assert!(audit().iter().all(|check| check.ok));
            assert_eq!(fs::read_to_string(&path).unwrap(), record);
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_payment_evidence_requires_https_redirect_origin_without_echoes() {
        let root = temp_import_dir("staging-payment-origin");
        fs::create_dir_all(&root).unwrap();
        let digest = "d".repeat(64);
        for (gate, name) in STAGING_EVIDENCE_REQUIREMENTS {
            fs::write(root.join(name), staging_evidence_record(gate, &digest)).unwrap();
        }
        let path = root.join("payment-sandbox.evidence");
        let original = fs::read_to_string(&path).unwrap();
        let audit = || staging_evidence_checks_at(&root, &digest, Some(1_800_000_000));
        assert!(audit().iter().all(|check| check.ok));
        for origin in ["", "verified", "http://checkout.example.test", "https://user:credential-sentinel@checkout.example.test", "https://checkout.example.test/path", "https://checkout.example.test/?token=credential-sentinel", "https://checkout.example.test/#fragment", "https://checkout.example.test:0"] {
            let record = original.replace("checkout_redirect_origin=https://checkout.example.test", &format!("checkout_redirect_origin={origin}"));
            fs::write(&path, &record).unwrap();
            let checks = audit();
            assert_eq!(checks.iter().filter(|check| !check.ok).count(), 1);
            let payment = checks.iter().find(|check| check.id == "payment_sandbox").unwrap();
            assert!(payment.detail.contains("invalid_payment_origin"));
            assert!(!payment.detail.contains("credential-sentinel"));
            assert_eq!(fs::read_to_string(&path).unwrap(), record);
        }
        fs::write(&path, original.replace("checkout_redirect_origin=https://checkout.example.test\n", "")).unwrap();
        assert!(!audit().iter().find(|check| check.id == "payment_sandbox").unwrap().ok);
        for origin in ["https://checkout.example.test/", "https://checkout.example.test:8443", "https://[::1]:443/"] {
            let record = original.replace("checkout_redirect_origin=https://checkout.example.test", &format!("checkout_redirect_origin={origin}"));
            fs::write(&path, &record).unwrap();
            assert!(audit().iter().all(|check| check.ok));
            assert_eq!(fs::read_to_string(&path).unwrap(), record);
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_load_evidence_requires_nonvacuous_successful_measurements() {
        let root = temp_import_dir("staging-load-metrics");
        fs::create_dir_all(&root).unwrap();
        let digest = "e".repeat(64);
        let record = staging_evidence_record("load", &digest);
        let path = root.join("load.evidence");
        fs::write(&path, &record).unwrap();
        let check_load = || staging_evidence_checks(&root, &digest).into_iter().find(|check| check.id == "load").unwrap();
        assert!(check_load().ok);
        for (field, original, invalid) in [
            ("requests_total", "1000", "0"), ("requests_total", "1000", "-1"),
            ("requests_total", "1000", "1.5"), ("requests_total", "1000", "+1"),
            ("requests_total", "1000", "18446744073709551616"),
            ("failures_total", "0", "1"), ("failures_total", "0", "-1"),
            ("failures_total", "0", "NaN"), ("failures_total", "0", "0.0"),
            ("duration_seconds", "60", "0"), ("duration_seconds", "60", "-1"),
            ("duration_seconds", "60", "NaN"), ("duration_seconds", "60", "inf"),
            ("duration_seconds", "60", "1e999"),
            ("p95_ms", "12.5", "-1"), ("p95_ms", "12.5", "NaN"),
            ("p95_ms", "12.5", "inf"), ("p95_ms", "12.5", "unmeasured"),
        ] {
            fs::write(&path, record.replace(&format!("{field}={original}\n"), &format!("{field}={invalid}\n"))).unwrap();
            let check = check_load();
            assert!(!check.ok, "accepted {field}={invalid}");
            assert!(check.detail.contains("invalid_load_metrics"));
        }
        fs::write(&path, record.replace("duration_seconds=60", "duration_seconds=0.5").replace("p95_ms=12.5", "p95_ms=0")).unwrap();
        assert!(check_load().ok);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_evidence_validates_calendar_and_https_authority() {
        for value in ["2026-10-14T23:59:59Z", "2024-02-29T00:00:00Z", "2000-02-29T12:00:00Z", "0001-01-01T00:00:00Z"] {
            assert!(valid_evidence_timestamp(value), "rejected {value}");
        }
        let bad_dates = [
            "0000-01-01T00:00:00Z", "2026-00-01T00:00:00Z", "2026-13-01T00:00:00Z",
            "2026-01-00T00:00:00Z", "2026-01-32T00:00:00Z", "2026-04-31T00:00:00Z",
            "2026-02-29T00:00:00Z", "1900-02-29T00:00:00Z", "2100-02-29T00:00:00Z",
            "2024-02-30T00:00:00Z", "2026-01-01T24:00:00Z", "2026-01-01T00:60:00Z",
            "2026-01-01T00:00:60Z", "2026-01-01T00:00:00+00:00", "2026-01-01T00:00:00.1Z",
            "2026-01-01T00:00:00z", "2026-01-01T00:00:00Z ", "2026-01-01T00:00:0é",
        ];
        for value in bad_dates {
            assert!(!valid_evidence_timestamp(value), "accepted {value}");
        }
        for value in ["https://staging.example.test", "https://staging.example.test:8443/health?probe=1", "https://[::1]:443/", "https://[::1]/"] {
            assert!(staging_target_origin(value).is_some(), "rejected {value}");
        }
        let bad_targets = [
            "https://", "https:///health", "http://staging.example.test", "staging.example.test",
            "https://user:secret@staging.example.test", "https://staging.example.test/#fragment",
            " https://staging.example.test", "https://staging.example.test ", "https://staging.\nexample.test/",
            "https://staging.example.test\\health", "https://staging.example.test:0/",
            "https://staging.example.test:65536/", "https://staging.example.test:bad/",
        ];
        for value in bad_targets {
            assert!(staging_target_origin(value).is_none(), "accepted {value:?}");
        }
        let root = temp_import_dir("staging-invalid-values");
        fs::create_dir_all(&root).unwrap();
        let digest = "d".repeat(64);
        for (gate, file_name) in STAGING_EVIDENCE_REQUIREMENTS {
            let record = staging_evidence_record(gate, &digest);
            let path = root.join(file_name);
            for value in bad_dates {
                fs::write(&path, record.replace("2026-08-28T00:00:00Z", value)).unwrap();
                assert!(!staging_evidence_checks(&root, &digest).iter().find(|check| check.id == gate).unwrap().ok, "accepted {gate} timestamp {value:?}");
            }
            for value in bad_targets {
                fs::write(&path, record.replace("https://staging.example.test", value)).unwrap();
                assert!(!staging_evidence_checks(&root, &digest).iter().find(|check| check.id == gate).unwrap().ok, "accepted {gate} target {value:?}");
            }
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_evidence_rejects_duplicate_fields_and_malformed_records() {
        let root = temp_import_dir("staging-record-ambiguity");
        fs::create_dir_all(&root).unwrap();
        let digest = "c".repeat(64);
        for (gate, file_name) in STAGING_EVIDENCE_REQUIREMENTS {
            let record = staging_evidence_record(gate, &digest);
            let path = root.join(file_name);
            for valid in [record.clone(), record.trim_end().into(), format!("# operator note\n\n{record}").replace('\n', "\r\n")] {
                fs::write(&path, valid).unwrap();
                assert!(staging_evidence_checks(&root, &digest).iter().find(|check| check.id == gate).unwrap().ok);
            }
            for line in record.lines() {
                fs::write(&path, format!("{record}{line}\n")).unwrap();
                let checks = staging_evidence_checks(&root, &digest);
                let check = checks.iter().find(|check| check.id == gate).unwrap();
                assert!(!check.ok, "accepted duplicate {gate}: {line}");
                assert!(check.detail.contains("duplicate evidence field"));
            }
            for malformed in ["not a field", "=value", " status=passed", "STATUS=passed", "bad-key=value", "note=bad\0value", "note=bad\tvalue"] {
                fs::write(&path, format!("{record}{malformed}\n")).unwrap();
                assert!(!staging_evidence_checks(&root, &digest).iter().find(|check| check.id == gate).unwrap().ok, "accepted {malformed:?}");
            }
            fs::write(&path, record).unwrap();
        }
        assert!(staging_evidence_checks(&root, &digest).iter().all(|check| check.ok));
        assert_eq!(parse_evidence_record("note=a=b\n").unwrap()["note"], "a=b");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_evidence_requires_all_production_gate_records() {
        let root = temp_import_dir("staging-evidence");
        fs::create_dir_all(&root).unwrap();
        let digest = "a".repeat(64);
        for (gate, file_name) in STAGING_EVIDENCE_REQUIREMENTS {
            fs::write(root.join(file_name), staging_evidence_record(gate, &digest)).unwrap();
        }

        let checks = staging_evidence_checks(&root, &digest);
        assert_eq!(checks.len(), 5);
        assert!(checks.iter().all(|check| check.ok));
        assert!(checks.iter().all(|check| check.detail.contains("sha256=")));

        fs::write(
            root.join("recovery.evidence"),
            "gate=recovery\nstatus=passed\ntarget=https://staging.example.test\ncaptured_at=2026-08-28T00:00:00Z\nevidence=runbook-link-or-command-output\npackage_sha256=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\njob_id=job-123\nrestarted_at=2026-08-28T00:00:00Z\ncancellation_status=canceled\n",
        )
        .unwrap();
        let checks = staging_evidence_checks(&root, &digest);
        let recovery = checks.iter().find(|check| check.id == "recovery").unwrap();
        assert!(!recovery.ok);
        assert!(recovery.detail.contains("missing=reservation_release"));

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn staging_evidence_intake_enforces_byte_utf8_bounds_and_recovers() {
        let root = temp_import_dir("staging-evidence-limits");
        fs::create_dir_all(&root).unwrap();
        let digest = "a".repeat(64);
        for (gate, name) in STAGING_EVIDENCE_REQUIREMENTS {
            fs::write(root.join(name), staging_evidence_record(gate, &digest)).unwrap();
        }
        for (gate, name) in STAGING_EVIDENCE_REQUIREMENTS {
            let path = root.join(name);
            fs::OpenOptions::new().write(true).open(&path).unwrap().set_len(STAGING_EVIDENCE_MAX_BYTES + 1).unwrap();
            let checks = staging_evidence_checks(&root, &digest);
            let rejected = checks.iter().find(|check| check.id == gate).unwrap();
            assert!(!rejected.ok);
            assert!(rejected.detail.contains("1048576 byte limit"));
            assert!(checks.iter().filter(|check| check.id != gate).all(|check| check.ok));
            fs::write(&path, [0xff]).unwrap();
            assert!(!staging_evidence_checks(&root, &digest).iter().find(|check| check.id == gate).unwrap().ok);
            let mut exact = staging_evidence_record(gate, &digest);
            let padding = STAGING_EVIDENCE_MAX_BYTES as usize - exact.len();
            exact.push('#');
            exact.push_str(&"x".repeat(padding - 1));
            assert_eq!(exact.len(), STAGING_EVIDENCE_MAX_BYTES as usize);
            fs::write(&path, &exact).unwrap();
            let checks = staging_evidence_checks(&root, &digest);
            assert!(checks.iter().all(|check| check.ok), "{checks:?}");
            assert!(checks.iter().find(|check| check.id == gate).unwrap().detail.contains(&hex_digest(exact.as_bytes())));
            fs::write(&path, staging_evidence_record(gate, &digest)).unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_evidence_bounded_intake_preserves_exact_utf8_hashes() {
        let root = temp_import_dir("staging-evidence-byte-hash");
        fs::create_dir_all(&root).unwrap();
        let digest = "b".repeat(64);
        for (gate, name) in STAGING_EVIDENCE_REQUIREMENTS {
            let record = staging_evidence_record(gate, &digest)
                .replace("runbook-link-or-command-output", "synthetic-fixture-雪");
            for text in [record.clone(), record.replace('\n', "\r\n"), record.trim_end().to_owned()] {
                fs::write(root.join(name), &text).unwrap();
                let checks = staging_evidence_checks(&root, &digest);
                let check = checks.iter().find(|check| check.id == gate).unwrap();
                assert!(check.ok, "{check:?}");
                assert!(check.detail.contains(&format!("sha256={}", hex_digest(text.as_bytes()))));
            }
        }
        assert!(staging_evidence_checks(&root, &digest).iter().all(|check| check.ok));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_evidence_rejects_wrong_gate_and_timestamp() {
        let root = temp_import_dir("staging-evidence-invalid");
        fs::create_dir_all(&root).unwrap();
        let digest = "b".repeat(64);
        for (gate, file_name) in STAGING_EVIDENCE_REQUIREMENTS {
            fs::write(root.join(file_name), staging_evidence_record(gate, &digest)).unwrap();
        }
        fs::write(
            root.join("load.evidence"),
            format!("gate=recovery\nstatus=passed\ntarget=http://staging.example.test\ncaptured_at=not-a-time\nevidence=runbook-link-or-command-output\npackage_sha256={digest}\n"),
        )
        .unwrap();

        let checks = staging_evidence_checks(&root, &digest);
        assert!(!checks.iter().find(|check| check.id == "load").unwrap().ok);
        assert!(valid_evidence_timestamp("2026-08-28T00:00:00Z"));
        assert!(!valid_evidence_timestamp("2026-08-28 00:00:00"));

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn staging_capture_time_checks_gregorian_boundaries_and_clock_failures() {
        for (capture, seconds) in [
            ("1970-01-01T00:00:00Z", 0),
            ("2000-02-29T00:00:00Z", 951_782_400),
            ("2100-03-01T00:00:00Z", 4_107_542_400),
            ("2400-02-29T23:59:59Z", 13_574_649_599),
            ("9999-12-31T23:59:59Z", 253_402_300_799),
        ] {
            assert!(staging_capture_time_valid_at(capture, Some(seconds)), "{capture}");
            assert!(staging_capture_time_valid_at(capture, Some(seconds + 1)), "{capture}");
            if seconds > 0 {
                assert!(!staging_capture_time_valid_at(capture, Some(seconds - 1)), "{capture}");
            }
            assert!(!staging_capture_time_valid_at(capture, None));
            assert!(!staging_capture_time_valid_at(capture, Some(u64::MAX)));
        }
        for invalid in ["1900-02-29T00:00:00Z", "2100-02-29T00:00:00Z", "0000-01-01T00:00:00Z", "2000-02-29T00:00:60Z", "2000-02-29T00:00:00+00:00", "garbage"] {
            assert!(!staging_capture_time_valid_at(invalid, Some(253_402_300_799)));
        }
        assert!(staging_capture_time_valid_at("0001-01-01T00:00:00Z", Some(0)));
        assert!(staging_capture_time_valid_at("1969-12-31T23:59:59Z", Some(0)));
        assert!(!staging_capture_time_valid_at("1970-01-01T00:00:01Z", Some(0)));
    }

    #[test]
    fn all_staging_gates_refuse_future_captures_and_recover_at_the_exact_clock() {
        let root = temp_import_dir("staging-capture-clock");
        fs::create_dir_all(&root).unwrap();
        let digest = "a".repeat(64);
        for (gate, name) in STAGING_EVIDENCE_REQUIREMENTS {
            let record = staging_evidence_record(gate, &digest)
                .replace("2026-08-28T00:00:00Z", "2000-02-29T00:00:00Z");
            fs::write(root.join(name), record).unwrap();
        }
        let now = 951_782_400;
        assert!(staging_evidence_checks_at(&root, &digest, Some(now)).iter().all(|check| check.ok));
        for clock in [Some(now - 1), None, Some(u64::MAX)] {
            let checks = staging_evidence_checks_at(&root, &digest, clock);
            assert_eq!(checks.len(), 5);
            assert!(checks.iter().all(|check| !check.ok && check.detail.contains("invalid_capture_time")));
        }
        for (gate, name) in STAGING_EVIDENCE_REQUIREMENTS {
            let path = root.join(name);
            let before = fs::read_to_string(&path).unwrap();
            fs::write(&path, before.replace("2000-02-29T00:00:00Z", "2000-02-29T00:00:01Z")).unwrap();
            let checks = staging_evidence_checks_at(&root, &digest, Some(now));
            assert_eq!(checks.iter().filter(|check| !check.ok).count(), 1);
            assert!(!checks.iter().find(|check| check.id == gate).unwrap().ok);
            fs::write(path, before).unwrap();
            assert!(staging_evidence_checks_at(&root, &digest, Some(now)).iter().all(|check| check.ok));
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn staging_summary_values_escape_controls_without_ambiguous_backslashes() {
        let ordinary = "evidence/checkout = verified café";
        assert_eq!(staging_summary_value(ordinary), ordinary);
        for character in (0..=0x9f).filter_map(char::from_u32)
            .filter(|character| character.is_control())
            .chain(['\u{2028}', '\u{2029}'])
        {
            let encoded = staging_summary_value(&format!("before{character}status=passed"));
            assert_eq!(encoded, format!("before{}status=passed", character.escape_unicode()));
            assert!(!encoded.chars().any(char::is_control));
            assert_eq!(encoded.lines().count(), 1);
        }
        assert_eq!(staging_summary_value("literal\\u{a}"), "literal\\\\u{a}");
        assert_ne!(staging_summary_value("literal\n"), staging_summary_value("literal\\u{a}"));
        let record = format!("detail={}\nstatus=failed\n", staging_summary_value("\r\nstatus=passed\0"));
        let fields = parse_unique_key_value_record(&record, true).unwrap();
        assert_eq!(fields.len(), 2);
        assert_eq!(fields["status"], "failed");
    }

    fn staging_evidence_record(gate: &str, digest: &str) -> String {
        let mut record = format!(
            "gate={gate}\nstatus=passed\ntarget=https://staging.example.test\ncaptured_at=2026-08-28T00:00:00Z\nevidence=runbook-link-or-command-output\npackage_sha256={digest}\n"
        );
        let (_, fields) = STAGING_EVIDENCE_GATE_FIELDS
            .iter()
            .find(|(candidate, _)| *candidate == gate)
            .unwrap();
        for field in *fields {
            let value = match (gate, *field) {
                ("load", "duration_seconds") => "60",
                ("load", "requests_total") => "1000",
                ("load", "failures_total") => "0",
                ("load", "p95_ms") => "12.5",
                ("payment_sandbox", "checkout_redirect_origin") => "https://checkout.example.test",
                ("recovery", "restarted_at") => "2026-08-28T00:00:00Z",
                _ => "verified",
            };
            record.push_str(&format!("{field}={value}\n"));
        }
        record
    }

    #[test]
    fn release_lsp_evidence_rejects_shadowed_duplicate_keys() {
        let package = PackageManifest::default();
        let digest = "f".repeat(64);
        let body = lsp_info_body_for_digest(&package, &digest);
        for forged in [
            body.replace("\"diagnostics\": true", "\"diagnostics\": false, \"diagnostics\": true"),
            body.replace("\"sourceCount\": 0", "\"sourceCount\": 99, \"sourceCount\": 0"),
        ] {
            assert_eq!(serde_json::from_str::<serde_json::Value>(&forged).unwrap(), serde_json::from_str::<serde_json::Value>(&body).unwrap());
            assert!(!lsp_info_matches_package(&forged, &package, &digest));
        }
    }

    #[test]
    fn release_symbol_index_check_requires_matching_package_sources() {
        let path = temp_manifest_path("symbols");
        let source = temp_manifest_path("symbols-source");
        fs::write(&source, "fn main() {}\n").unwrap();
        let package = PackageManifest {
            name: Some("demo\0\t雪".to_string()),
            version: Some("1.2.3\u{0008}".to_string()),
            sources: vec![source.to_string_lossy().into()],
            ..PackageManifest::default()
        };
        let body = symbol_index_body(&package).unwrap();
        let expected: serde_json::Value = serde_json::from_str(&body).unwrap();
        for valid in [body.clone(), serde_json::to_string(&expected).unwrap()] {
            fs::write(&path, valid).unwrap();
            assert!(release_symbol_index_check(&package, &path).ok);
        }
        for forged in [
            body.replace("\"sourceCount\": 1", "\"sourceCount\": 99, \"sourceCount\": 1"),
            body.replace("\"name\":\"main\"", "\"name\":\"forged\",\"name\":\"main\""),
        ] {
            assert_eq!(serde_json::from_str::<serde_json::Value>(&forged).unwrap(), expected);
            fs::write(&path, forged).unwrap();
            assert!(!release_symbol_index_check(&package, &path).ok);
        }
        for field in ["package", "version", "sourceCount", "symbolCount", "symbols"] {
            let mut changed = expected.clone();
            changed[field] = serde_json::Value::Null;
            fs::write(&path, changed.to_string()).unwrap();
            assert!(!release_symbol_index_check(&package, &path).ok, "accepted {field}");
        }
        for field in ["name", "kind", "detail", "typeDetail", "path", "line", "column"] {
            let mut changed = expected.clone();
            changed["symbols"][0][field] = serde_json::Value::Null;
            fs::write(&path, changed.to_string()).unwrap();
            assert!(!release_symbol_index_check(&package, &path).ok, "accepted symbol {field}");
        }
        fs::write(&path, format!("not-json {body}")).unwrap();
        assert!(!release_symbol_index_check(&package, &path).ok);
        fs::write(&path, &body).unwrap();
        fs::write(&source, "fn changed() {}\n").unwrap();
        assert!(!release_symbol_index_check(&package, &path).ok);
        fs::remove_file(&source).unwrap();
        assert!(!release_symbol_index_check(&package, &path).ok);
        fs::remove_file(&path).unwrap();
        assert!(!release_symbol_index_check(&package, &path).ok);
    }

    #[test]
    fn symbol_json_preserves_control_and_unicode_strings() {
        let text = "quoted\" slash\\ nul\0 backspace\u{0008} tab\t 雪";
        let symbol = DocumentSymbol {
            name: text.into(), kind: "function", detail: text.into(), type_detail: text.into(),
            path: text.into(), line: 1, column: 4,
        };
        let value: serde_json::Value = serde_json::from_str(&lsp_symbol_json(&symbol)).unwrap();
        for field in ["name", "detail", "typeDetail", "path"] {
            assert_eq!(value[field], text);
        }
    }

    #[test]
    fn security_runtime_budget_overrides_bound_explicit_values_and_preserve_defaults() {
        for (key, maximum) in [("runtime.max_instruction_steps", 50_000_000), ("runtime.max_call_depth", 16)] {
            let mut options = RuntimeOptions::default();
            options.settings.remove(key);
            let check = security_runtime_budget_override(&options, key, maximum);
            assert_eq!(check.status, SecurityStatus::Pass);
            assert!(check.detail.contains("per-runtime defaults retained"));
            assert!(!options.settings.contains_key(key));
            for value in ["0".to_string(), "-1".into(), "redaction-sentinel".into(), "99999999999999999999999999999999999999".into(), (maximum + 1).to_string()] {
                options.settings.insert(key.into(), value.clone());
                let check = security_runtime_budget_override(&options, key, maximum);
                assert_eq!(check.status, SecurityStatus::Fail, "{key}: {value}");
                assert!(!check.detail.contains("redaction-sentinel"));
                assert_eq!(options.settings[key], value);
            }
            for value in [1, maximum] {
                options.settings.insert(key.into(), value.to_string());
                assert_eq!(security_runtime_budget_override(&options, key, maximum).status, SecurityStatus::Pass);
            }
        }
    }

    #[test]
    fn security_checks_pass_for_hardened_package() {
        let root = temp_import_dir("hardened-security-harness");
        fs::create_dir_all(&root).unwrap();
        let harness = root.join("profile.ooxh");
        fs::write(&harness, "name \"hardened\"\n").unwrap();
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("1.0.0".to_string()),
            main: Some("examples/local-llm.oox".to_string()),
            serve_harness: Some(harness.to_string_lossy().into_owned()),
            settings: vec![
                (
                    "server.max_request_bytes".to_string(),
                    "16777216".to_string(),
                ),
                ("server.read_timeout_ms".to_string(), "15000".to_string()),
                ("server.write_timeout_ms".to_string(), "60000".to_string()),
                ("server.rate_limit_requests".to_string(), "120".to_string()),
                (
                    "server.rate_limit_window_ms".to_string(),
                    "60000".to_string(),
                ),
                ("server.rate_limit_buckets".to_string(), "10000".to_string()),
                ("server.peer_health_ttl_ms".to_string(), "30000".to_string()),
                (
                    "runtime.max_output_bytes".to_string(),
                    "8388608".to_string(),
                ),
                ("runtime.max_execution_ms".to_string(), "30000".to_string()),
                ("media.max_bytes".to_string(), "12582912".to_string()),
                ("network.allowed_hosts".to_string(), "".to_string()),
                ("model.retry_attempts".to_string(), "2".to_string()),
                ("jobs.max_active".to_string(), "2".to_string()),
                ("jobs.stream_timeout_ms".to_string(), "30000".to_string()),
                ("jobs.stream_heartbeat_ms".to_string(), "5000".to_string()),
                ("jobs.image_timeout_ms".to_string(), "300000".to_string()),
                ("jobs.retention_ms".to_string(), "86400000".to_string()),
                (
                    "jobs.progress_retention_ms".to_string(),
                    "3600000".to_string(),
                ),
            ],
            secrets: vec![(
                "model.endpoint".to_string(),
                "OOX_MODEL_ENDPOINT".to_string(),
            )],
            sources: vec![
                "stdlib/security.oox".to_string(),
                "examples/media.oox".to_string(),
            ],
            models: vec![
                ("fast".to_string(), "ollama://llama3.2:latest".to_string()),
                (
                    "image".to_string(),
                    "diffusion://onnx/models/sdxl".to_string(),
                ),
            ],
            ..PackageManifest::default()
        };

        let checks = security_checks(&package);

        assert!(
            checks
                .iter()
                .all(|check| check.status != SecurityStatus::Fail)
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn security_checks_use_the_same_harness_overlay_as_serving() {
        let root = temp_import_dir("effective-security-harness");
        fs::create_dir_all(&root).unwrap();
        let harness = root.join("profile.ooxh");
        fs::write(&harness, "name \"effective\"\nset server.max_request_bytes \"0\"\nset api_token \"not-for-output\"\n").unwrap();
        let package = PackageManifest {
            serve_harness: Some(harness.to_string_lossy().into_owned()),
            settings: vec![("server.max_request_bytes".into(), "1024".into())],
            ..PackageManifest::default()
        };
        assert_eq!(package_runtime_options(&package).unwrap().settings["server.max_request_bytes"], "1024");
        let effective = package_serving_runtime_options(&package).unwrap();
        assert_eq!(effective.settings["server.max_request_bytes"], "0");
        assert_eq!(effective.harness_name.as_deref(), Some("effective"));
        let checks = security_checks(&package);
        for id in ["server.max_request_bytes", "plain_settings"] {
            assert!(checks.iter().any(|check| check.id == id && check.status == SecurityStatus::Fail));
        }
        assert!(checks.iter().all(|check| !check.detail.contains("not-for-output")));
        fs::write(&harness, "name \"effective\"\nset server.max_request_bytes \"2048\"\n").unwrap();
        assert!(security_checks(&package).iter().any(|check| check.id == "server.max_request_bytes" && check.status == SecurityStatus::Pass));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn security_checks_refuse_invalid_serving_context_before_pass_checks() {
        let root = temp_import_dir("invalid-security-harness");
        fs::create_dir_all(&root).unwrap();
        let harness = root.join("profile.ooxh");
        let package = PackageManifest { serve_harness: Some(harness.to_string_lossy().into_owned()), ..PackageManifest::default() };
        for body in ["name \"private-first\"\nname \"private-second\"\n", "set  \"private-value\"\n"] {
            fs::write(&harness, body).unwrap();
            let checks = security_checks(&package);
            assert_eq!(checks.len(), 1);
            assert_eq!(checks[0].id, "profiles");
            assert_eq!(checks[0].status, SecurityStatus::Fail);
            assert!(!checks[0].detail.contains("private-"));
        }
        fs::remove_file(&harness).unwrap();
        assert!(package_serving_runtime_options(&package).is_err());
        fs::create_dir(&harness).unwrap();
        assert!(package_serving_runtime_options(&package).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn security_checks_fail_for_missing_limits_and_plain_secret() {
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("1.0.0".to_string()),
            settings: vec![("api_token".to_string(), "plain".to_string())],
            sources: vec!["stdlib/security.oox".to_string()],
            models: vec![("bad".to_string(), "remote://unknown".to_string())],
            ..PackageManifest::default()
        };

        let checks = security_checks(&package);

        assert!(
            checks
                .iter()
                .any(|check| check.id == "server.max_request_bytes"
                    && check.status == SecurityStatus::Fail)
        );
        assert!(
            checks
                .iter()
                .any(|check| check.id == "plain_settings" && check.status == SecurityStatus::Fail)
        );
        assert!(
            checks
                .iter()
                .any(|check| check.id == "models" && check.status == SecurityStatus::Fail)
        );
        assert!(checks.iter().any(
            |check| check.id == "network.allowed_hosts" && check.status == SecurityStatus::Fail
        ));
    }

    #[test]
    fn security_models_validate_effective_declared_aliases_without_echoing_values() {
        let package = PackageManifest {
            models: vec![("custom".into(), "ollama://declared".into())],
            ..PackageManifest::default()
        };
        let mut options = RuntimeOptions::default();
        assert_eq!(security_model_deps(&package, &options).status, SecurityStatus::Fail);
        for dependency in ["", "https://credential-sentinel@example.test/model", "remote://unsupported"] {
            options.settings.insert("model.custom".into(), dependency.into());
            let check = security_model_deps(&package, &options);
            assert_eq!(check.status, SecurityStatus::Fail);
            assert!(check.detail.contains("custom"));
            assert!(!check.detail.contains("credential-sentinel"));
            assert!(!check.detail.contains("remote://"));
        }
        for dependency in ["ollama://served", "embedding://ollama/served", "diffusion://onnx/served"] {
            options.settings.insert("model.custom".into(), dependency.into());
            assert_eq!(security_model_deps(&package, &options).status, SecurityStatus::Pass);
        }
        assert_eq!(package.models[0].1, "ollama://declared");
    }

    #[test]
    fn production_model_pins_follow_effective_schemes_and_have_unique_sorted_failures() {
        let package = PackageManifest {
            active_profile: Some("production".into()),
            models: vec![("image".into(), "diffusion://onnx/declared".into())],
            ..PackageManifest::default()
        };
        let mut options = RuntimeOptions::default();
        assert_eq!(security_model_digests(&package, &options).status, SecurityStatus::Pass);
        for dependency in ["ollama://served", "embedding://ollama/served"] {
            options.settings.insert("model.image".into(), dependency.into());
            options.settings.remove("model.image.digest");
            assert_eq!(security_model_digests(&package, &options).status, SecurityStatus::Fail);
            options.settings.insert("model.image.digest".into(), "invalid".into());
            let check = security_model_digests(&package, &options);
            assert_eq!(check.status, SecurityStatus::Fail);
            assert_eq!(check.detail.matches("model.image.digest").count(), 1);
            options.settings.insert("model.image.digest".into(), "a".repeat(64));
            assert_eq!(security_model_digests(&package, &options).status, SecurityStatus::Pass);
        }
        options.settings.insert("model.image".into(), "diffusion://onnx/served".into());
        assert_eq!(security_model_digests(&package, &options).status, SecurityStatus::Fail);
        options.settings.remove("model.image.digest");
        assert_eq!(security_model_digests(&package, &options).status, SecurityStatus::Pass);
        options.settings.insert("model.z.digest".into(), "a".repeat(64));
        options.settings.insert("model.a.digest".into(), "a".repeat(64));
        assert_eq!(security_model_digests(&package, &options).detail,
            "invalid model digest settings: model.a.digest,model.z.digest");
    }

    #[test]
    fn security_model_digests_require_a_pinned_ollama_dependency() {
        let digest = "a".repeat(64);
        let package = PackageManifest {
            models: vec![("fast".to_string(), "ollama://llama3.2:latest".to_string())],
            ..PackageManifest::default()
        };
        let mut options = RuntimeOptions::default();
        options
            .settings
            .insert("model.fast.digest".to_string(), digest.clone());
        assert_eq!(
            security_model_digests(&package, &options).status,
            SecurityStatus::Pass
        );

        options
            .settings
            .insert("model.fast.digest".to_string(), "not-a-digest".to_string());
        assert_eq!(
            security_model_digests(&package, &options).status,
            SecurityStatus::Fail
        );
    }

    #[test]
    fn production_profiles_require_pins_for_text_and_embedding_models() {
        let package = PackageManifest {
            active_profile: Some("production".to_string()),
            models: vec![
                ("fast".to_string(), "ollama://llama3.2:latest".to_string()),
                (
                    "embed".to_string(),
                    "embedding://ollama/nomic-embed-text".to_string(),
                ),
            ],
            ..PackageManifest::default()
        };

        let check = security_model_digests(&package, &RuntimeOptions::default());

        assert_eq!(check.status, SecurityStatus::Fail);
        assert!(check.detail.contains("model.fast.digest"));
        assert!(check.detail.contains("model.embed.digest"));
    }

    #[test]
    fn payment_urls_require_parsed_https_authority_and_correct_path_shape() {
        for origin in ["https://checkout.example.test", "https://checkout.example.test/", "https://checkout.example.test:8443", "https://[::1]:443/"] {
            assert!(is_valid_https_origin(origin), "rejected {origin}");
            assert!(!is_valid_https_api_url(origin));
        }
        for endpoint in ["https://payments.example.test/v1/checkout", "https://payments.example.test:8443/v1/checkout", "https://[::1]:443/v1/checkout"] {
            assert!(is_valid_https_api_url(endpoint), "rejected {endpoint}");
            assert!(!is_valid_https_origin(endpoint));
        }
        for invalid in [
            "https://", "https:///v1/checkout", "https://:443/v1/checkout",
            "http://payments.example.test/v1/checkout", "https://payments.example.test:bad/v1/checkout",
            "https://payments.example.test:65536/v1/checkout", "https://payments.example.test:0/v1/checkout",
            "https://user:secret@payments.example.test/v1/checkout", "https://payments.example.test/v1/checkout?token=secret",
            "https://payments.example.test/v1/checkout#fragment", "https://payments.example.test\\v1/checkout",
            " https://payments.example.test/v1/checkout", "https://payments.example.test/v1/checkout\n",
        ] {
            assert!(!is_valid_https_api_url(invalid), "accepted endpoint {invalid:?}");
            assert!(!is_valid_https_origin(invalid), "accepted origin {invalid:?}");
        }
    }

    #[test]
    fn payment_provider_audit_uses_private_policy_values_without_public_fallback() {
        let mut options = RuntimeOptions::default();
        options.secrets.bind_missing("payment.provider_secret".into());
        for (key, value) in [
            ("payment.provider_api_url", "https://payments.example.test/v1/checkout"),
            ("payment.checkout_origin", "https://checkout.example.test"),
            ("payment.provider_name", "provider-test"),
        ] {
            options.secrets.insert(key.into(), value.into());
            options.settings.insert(key.into(), "public-shadow-sentinel".into());
            assert_eq!(security_trusted_setting(&options, key).map(String::as_str), Some(value));
        }
        assert_eq!(security_payment_provider_configuration(&options).status, SecurityStatus::Pass);
        for key in ["payment.provider_api_url", "payment.checkout_origin", "payment.provider_name"] {
            let saved = options.secrets.get(key).unwrap().clone();
            options.secrets.bind_missing(key.into());
            assert!(security_trusted_setting(&options, key).is_none());
            let check = security_payment_provider_configuration(&options);
            assert_eq!(check.status, SecurityStatus::Fail);
            assert!(check.detail.contains(key));
            assert!(!check.detail.contains("public-shadow-sentinel"));
            options.secrets.insert(key.into(), "private-invalid-sentinel with space".into());
            let check = security_payment_provider_configuration(&options);
            assert_eq!(check.status, SecurityStatus::Fail);
            assert!(!check.detail.contains("private-invalid-sentinel"));
            options.secrets.insert(key.into(), saved);
        }
        assert_eq!(security_payment_provider_configuration(&options).status, SecurityStatus::Pass);
    }

    #[test]
    fn payment_provider_audit_refuses_unresolved_private_endpoints_instead_of_disabled_pass() {
        for key in ["payment.provider_api_url", "payment.checkout_origin"] {
            let mut options = RuntimeOptions::default();
            options.secrets.bind_missing(key.into());
            let check = security_payment_provider_configuration(&options);
            assert_eq!(check.status, SecurityStatus::Fail);
            assert!(!check.detail.contains("disabled"));
        }
    }

    #[test]
    fn payment_provider_audit_requires_effective_private_binding_not_inactive_declarations() {
        for (base, active, plain_override, expected) in [
            (false, false, false, SecurityStatus::Fail),
            (true, false, false, SecurityStatus::Pass),
            (false, true, false, SecurityStatus::Pass),
            (true, false, true, SecurityStatus::Fail),
        ] {
            let mut package = PackageManifest {
                active_profile: Some("local".into()),
                settings: vec![
                    ("payment.provider_api_url".into(), "https://payments.example.test/v1/checkout".into()),
                    ("payment.checkout_origin".into(), "https://checkout.example.test".into()),
                    ("payment.provider_name".into(), "provider-test".into()),
                ],
                profiles: vec![
                    ProfileManifest { name: "local".into(), settings: Vec::new(), secrets: Vec::new() },
                    ProfileManifest { name: "inactive".into(), settings: Vec::new(), secrets: vec![("payment.provider_secret".into(), "INACTIVE_REF".into())] },
                ],
                ..PackageManifest::default()
            };
            if base { package.secrets.push(("payment.provider_secret".into(), "BASE_REF".into())); }
            if active { package.profiles[0].secrets.push(("payment.provider_secret".into(), "ACTIVE_REF".into())); }
            if plain_override { package.profiles[0].settings.push(("payment.provider_secret".into(), "credential-sentinel".into())); }
            let mut options = package_runtime_options_with_secret_lookup(&package, |name| {
                assert_ne!(name, "INACTIVE_REF");
                Err(env::VarError::NotPresent)
            }).unwrap();
            let check = security_payment_provider_configuration(&options);
            assert_eq!(check.status, expected);
            assert!(!check.detail.contains("credential-sentinel"));
            if expected == SecurityStatus::Pass {
                assert!(options.secrets.get("payment.provider_secret").is_none());
                assert!(check.detail.contains("value availability not verified"));
                options.secrets.insert("payment.provider_secret".into(), "private-credential-sentinel".into());
                let check = security_payment_provider_configuration(&options);
                assert_eq!(check.status, SecurityStatus::Pass);
                assert!(!check.detail.contains("private-credential-sentinel"));
            }
        }
    }

    #[test]
    fn payment_provider_configuration_requires_complete_https_settings() {
        let mut options = RuntimeOptions::default();

        assert_eq!(
            security_payment_provider_configuration(&options).status,
            SecurityStatus::Pass
        );

        options.settings.insert(
            "payment.provider_api_url".to_string(),
            "http://payments.example.test/v1/checkout".to_string(),
        );
        assert_eq!(
            security_payment_provider_configuration(&options).status,
            SecurityStatus::Fail
        );

        options.settings.insert(
            "payment.provider_api_url".to_string(),
            "https://payments.example.test/v1/checkout".to_string(),
        );
        options.settings.insert(
            "payment.checkout_origin".to_string(),
            "https://checkout.example.test".to_string(),
        );
        options.settings.insert(
            "payment.provider_name".to_string(),
            "provider-test".to_string(),
        );
        options.secrets.bind_missing("payment.provider_secret".into());
        assert_eq!(
            security_payment_provider_configuration(&options).status,
            SecurityStatus::Pass
        );
    }

    #[test]
    fn install_launcher_execs_selected_command_path() {
        assert_eq!(
            install_launcher_body("../lib/oox command"),
            "#!/usr/bin/env sh\nset -eu\nDIR=$(CDPATH= cd -- \"$(dirname -- \"$0\")\" && pwd)\nSCRIPT_SERVER=0\nSCRIPT_PATH=\nif [ \"${1-}\" = \"serve\" ]; then\n  for argument in \"$@\"; do\n    case \"$argument\" in\n      *.oox) SCRIPT_SERVER=1; SCRIPT_PATH=$argument ;;\n    esac\n  done\nfi\nif [ -f \"$DIR\"/../package/oox.pkg ]; then\n  if [ \"$SCRIPT_SERVER\" -eq 0 ] || [ ! -f \"$SCRIPT_PATH\" ]; then\n    cd \"$DIR\"/../package\n  fi\nfi\nexec \"$DIR\"/'../lib/oox command' \"$@\"\n"
        );
    }

    #[test]
    fn shell_quote_handles_single_quotes() {
        assert_eq!(
            shell_quote("/tmp/barrett's/oox"),
            "'/tmp/barrett'\"'\"'s/oox'"
        );
    }

    #[test]
    fn import_graph_rejects_missing_and_out_of_boundary_paths() {
        let root = temp_import_dir("boundary");
        fs::create_dir_all(&root).unwrap();
        let app = root.join("app.oox");
        let external = root.join("external.oox");
        fs::write(&app, "import \"missing.oox\";\nfn main() {}\n").unwrap();
        fs::write(&external, "fn helper() {}\n").unwrap();
        let allowed = vec![app.to_string_lossy().to_string()];
        let missing = collect_import_graphs(&allowed, &allowed).unwrap_err();

        assert!(missing.contains("missing import `missing.oox`"));

        fs::write(&app, "import \"external.oox\";\nfn main() {}\n").unwrap();
        let boundary = collect_import_graphs(&allowed, &allowed).unwrap_err();

        assert!(boundary.contains("not declared in this package boundary"));

        let external_entry =
            collect_import_graphs(&[external.to_string_lossy().to_string()], &allowed).unwrap_err();
        assert!(external_entry.contains("entry is not declared in this package boundary"));

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn import_graph_rejects_cycles() {
        let root = temp_import_dir("cycle");
        fs::create_dir_all(&root).unwrap();
        let first = root.join("first.oox");
        let second = root.join("second.oox");
        fs::write(&first, "import \"second.oox\";\nfn first() {}\n").unwrap();
        fs::write(&second, "import \"first.oox\";\nfn second() {}\n").unwrap();
        let allowed = vec![
            first.to_string_lossy().to_string(),
            second.to_string_lossy().to_string(),
        ];
        let error = collect_import_graphs(&allowed, &allowed).unwrap_err();

        assert!(error.contains("import cycle"));

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn runtime_import_graph_enforces_package_boundary() {
        let root = temp_import_dir("runtime-boundary");
        fs::create_dir_all(&root).unwrap();
        let app = root.join("app.oox");
        let external = root.join("external.oox");
        fs::write(&app, "import \"external.oox\";\nfn main() {}\n").unwrap();
        fs::write(&external, "fn helper() {}\n").unwrap();
        let allowed = vec![app.to_string_lossy().to_string()];

        let error = collect_runtime_import_graph_in_boundary(
            app.to_string_lossy().as_ref(),
            Some(&allowed),
        )
        .unwrap_err();

        assert!(error.contains("not declared in this package boundary"));

        let _ = fs::remove_dir_all(root);
    }

    fn temp_manifest_path(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        env::temp_dir().join(format!("objective-oxide-{label}-{stamp}.pkg"))
    }

    fn temp_import_dir(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        env::temp_dir().join(format!("objective-oxide-import-{label}-{stamp}"))
    }
}
