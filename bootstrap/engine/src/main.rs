use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::path::{Component, Path, PathBuf};
use std::process::{self, Command};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use objective_oxide::ast::*;
use objective_oxide::lexer::{TokenKind, lex};
use objective_oxide::{
    Parser, Runtime, RuntimeOptions, Value, execute_bytecode_for_host_with_settings,
    execute_bytecode_for_host_with_settings_and_call_depth,
    execute_bytecode_main_string_for_host_with_settings_and_call_depth, load_harness_context,
    run_harness,
};
use sha2::{Digest, Sha256};

const COMMAND_VERSION: &str = env!("CARGO_PKG_VERSION");
const RUNTIME_BOUNDARY_VERSION: &str = "1";
const HOST_ABI_MANIFEST_VERSION: &str = "1";
const HOST_ABI_MANIFEST_RELATIVE_PATH: &str = "runtime/host-abi-v1.manifest";
const COMPILER_ARTIFACT_MAX_CALL_DEPTH: usize = 8192;
const COMPILER_ARTIFACT_STACK_BYTES: usize = 64 * 1024 * 1024;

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

        let mut passed = 0;
        let mut failed = 0;

        for path in &args[1..] {
            println!("HARNESS {path}");
            match run_harness(path) {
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

        println!("harness suite complete: {passed} passed, {failed} failed");
        if failed > 0 {
            process::exit(1);
        }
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
        let symbol_summary = validate_package_symbols(&package).unwrap_or_else(|message| {
            eprintln!("{message}");
            process::exit(1);
        });
        write_symbol_index(&package);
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
        run_harnesses_or_exit(&package.harnesses);
        run_bootstrap_bytecode_source("compiler/ooxc.oox", RuntimeOptions::default());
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
        run_harnesses_or_exit(&package.harnesses);
        run_bootstrap_bytecode_source("compiler/ooxc.oox", RuntimeOptions::default());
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

    if command == "release-audit" {
        let package = load_package_or_exit();
        release_audit_package(&package);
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
            .map(package_runtime_options)
            .transpose()
            .unwrap_or_else(|message| {
                eprintln!("{message}");
                process::exit(1);
            })
            .unwrap_or_default();
        if let Some(harness) = package
            .as_ref()
            .and_then(|package| package.serve_harness.as_deref())
        {
            let harness_options = load_harness_context(harness)
                .map_err(|error| format!("{harness}: {error}"))
                .unwrap_or_else(|message| {
                    eprintln!("{message}");
                    process::exit(1);
                })
                .into_runtime_options();
            options.harness_name = harness_options.harness_name;
            options.settings.extend(harness_options.settings);
        }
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
                run_source(script, "run", options);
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
                run_package_source(package_main, "run", options, &package.sources);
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
        let bytecode = compile_with_built_compiler_artifact(&args[1]).unwrap_or_else(|error| {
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
    let program_bytecode = compile_with_built_compiler_artifact(path).unwrap_or_else(|error| {
        eprintln!("{path}: compiler artifact error: {error}");
        process::exit(1);
    });
    if program_bytecode.starts_with("compiler-error\n") {
        eprintln!("{path}: {program_bytecode}");
        process::exit(1);
    }
    objective_oxide::serve_bytecode_for_host(&program_bytecode, options.settings).unwrap_or_else(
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
        "run" => {
            let mut runtime = Runtime::with_options(&program, options);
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

    match execute_bytecode_for_host_with_settings(&bytecode, options.settings) {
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

fn run_bootstrap_bytecode_source(path: &str, mut options: RuntimeOptions) {
    let bytecode = bootstrap_bytecode_or_exit(path);
    options
        .settings
        .insert("compiler.input".to_string(), path.to_string());
    options
        .settings
        .insert("compiler.mode".to_string(), "bytecode-value".to_string());
    match execute_bytecode_for_host_with_settings_and_call_depth(&bytecode, options.settings, 256) {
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
    match execute_bytecode_for_host_with_settings_and_call_depth(
        &program_bytecode,
        options.settings,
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

fn compile_with_built_compiler_artifact(path: &str) -> Result<String, String> {
    let artifact = compiler_bytecode_artifact_path();
    let compiler_bytecode = fs::read_to_string(&artifact).map_err(|error| {
        format!(
            "{}: missing built compiler artifact; run `objective-oxide build` first ({error})",
            artifact.display()
        )
    })?;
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

fn run_compiler_artifact_with_settings(
    path: &str,
    mut settings: HashMap<String, String>,
) -> Result<Vec<String>, String> {
    let artifact = compiler_bytecode_artifact_path();
    let compiler_bytecode = fs::read_to_string(&artifact).map_err(|error| {
        format!(
            "{}: missing built compiler artifact; run `objective-oxide build` first ({error})",
            artifact.display()
        )
    })?;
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
    let artifact = compiler_bytecode_artifact_path();
    let compiler_bytecode = fs::read_to_string(&artifact).map_err(|error| {
        format!(
            "{}: missing built compiler artifact; run objective-oxide build first ({error})",
            artifact.display()
        )
    })?;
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
    let artifact = compiler_bytecode_artifact_path();
    let persisted = fs::read_to_string(&artifact).unwrap_or_else(|error| {
        eprintln!(
            "{}: missing built compiler artifact; run `objective-oxide build` first ({error})",
            artifact.display()
        );
        process::exit(1);
    });
    let rebuilt =
        compile_with_built_compiler_artifact("compiler/ooxc.oox").unwrap_or_else(|error| {
            eprintln!("compiler artifact self-check failed: {error}");
            process::exit(1);
        });
    if rebuilt.starts_with("compiler-error\n") {
        eprintln!("compiler artifact self-check failed: {rebuilt}");
        process::exit(1);
    }
    if !rebuilt.lines().any(|line| line == "entry main") {
        eprintln!("compiler artifact self-check failed: rebuilt bytecode has no main entry");
        process::exit(1);
    }
    if rebuilt != persisted {
        eprintln!(
            "compiler artifact self-check failed: {} does not reproduce itself",
            artifact.display()
        );
        process::exit(1);
    }

    let package_sources =
        package_plan_with_built_compiler_artifact("oox.pkg").unwrap_or_else(|error| {
            eprintln!("compiler artifact package check failed: {error}");
            process::exit(1);
        });
    for source in package_sources {
        let expected_path = Path::new("build/bytecode").join(bytecode_output_name(&source));
        let expected = fs::read_to_string(&expected_path).unwrap_or_else(|error| {
            eprintln!(
                "compiler artifact package check failed: {} is missing ({error})",
                expected_path.display()
            );
            process::exit(1);
        });
        let rebuilt = compile_with_built_compiler_artifact(&source).unwrap_or_else(|error| {
            eprintln!("compiler artifact package check failed for {source}: {error}");
            process::exit(1);
        });
        if rebuilt.starts_with("compiler-error\n") {
            eprintln!("compiler artifact package check failed for {source}: {rebuilt}");
            process::exit(1);
        }
        if rebuilt != expected {
            eprintln!(
                "compiler artifact package check failed: {source} does not reproduce {}",
                expected_path.display()
            );
            process::exit(1);
        }
    }
    println!(
        "compiler artifact verify complete: {} and package bytecode artifacts reproduced exactly",
        artifact.display(),
    );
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
    duplicate_sources: Vec<String>,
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

fn load_package(path: &str) -> Result<PackageManifest, String> {
    let source = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let mut package = PackageManifest::default();
    let mut current_profile: Option<ProfileManifest> = None;

    for (index, raw_line) in source.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts = parse_manifest_line(line)
            .ok_or_else(|| format!("{path}:{}: expected manifest directive", index + 1))?;
        let key = parts.first().map(String::as_str).unwrap_or_default();
        match key {
            "profile" if parts.len() == 2 => {
                if let Some(profile) = current_profile.take() {
                    package.profiles.push(profile);
                }
                if package.active_profile.is_none() {
                    package.active_profile = Some(parts[1].clone());
                }
                current_profile = Some(ProfileManifest {
                    name: parts[1].clone(),
                    settings: Vec::new(),
                    secrets: Vec::new(),
                });
            }
            "name" if parts.len() == 2 => package.name = Some(parts[1].clone()),
            "version" if parts.len() == 2 => package.version = Some(parts[1].clone()),
            "main" if parts.len() == 2 => package.main = Some(parts[1].clone()),
            "active_profile" if parts.len() == 2 => package.active_profile = Some(parts[1].clone()),
            "harness" if parts.len() == 2 => package.harnesses.push(parts[1].clone()),
            "asset" if parts.len() == 2 => package.assets.push(parts[1].clone()),
            "serve_harness" if parts.len() == 2 => package.serve_harness = Some(parts[1].clone()),
            "source" if parts.len() == 2 => package.add_source(parts[1].clone(), None),
            "library" if parts.len() == 2 => {
                package.add_source(parts[1].clone(), Some(SourceRole::Library))
            }
            "compiler" if parts.len() == 2 => {
                package.add_source(parts[1].clone(), Some(SourceRole::Compiler))
            }
            "application" if parts.len() == 2 => {
                package.add_source(parts[1].clone(), Some(SourceRole::Application))
            }
            "example" if parts.len() == 2 => {
                package.add_source(parts[1].clone(), Some(SourceRole::Example))
            }
            "typecheck_set" if parts.len() >= 2 => package.typecheck_sets.push(parts[1..].to_vec()),
            "set" if parts.len() == 3 => {
                if let Some(profile) = &mut current_profile {
                    profile.settings.push((parts[1].clone(), parts[2].clone()));
                } else {
                    package.settings.push((parts[1].clone(), parts[2].clone()));
                }
            }
            "secret" if parts.len() == 3 => {
                if let Some(profile) = &mut current_profile {
                    profile.secrets.push((parts[1].clone(), parts[2].clone()));
                } else {
                    package.secrets.push((parts[1].clone(), parts[2].clone()));
                }
            }
            "model" if parts.len() == 3 => {
                package.models.push((parts[1].clone(), parts[2].clone()))
            }
            _ => return Err(format!("{path}:{}: invalid `{key}` directive", index + 1)),
        }
    }

    if let Some(profile) = current_profile {
        package.profiles.push(profile);
    }

    if let Some(source) = package.duplicate_sources.first() {
        return Err(format!("{path}: duplicate source declaration `{source}`"));
    }
    if let Some(source) = package
        .sources
        .iter()
        .find(|source| !source.ends_with(".oox"))
    {
        return Err(format!(
            "{path}: source `{source}` must use the .oox extension"
        ));
    }
    if let Some(main) = package.main.as_deref() {
        if !main.ends_with(".oox") {
            return Err(format!("{path}: main `{main}` must use the .oox extension"));
        }
        if !package.sources.iter().any(|source| source == main) {
            return Err(format!(
                "{path}: main `{main}` is not declared as a package source"
            ));
        }
    }
    if let Some(harness) = first_duplicate(&package.harnesses) {
        return Err(format!("{path}: duplicate harness declaration `{harness}`"));
    }
    if let Some(asset) = first_duplicate(&package.assets) {
        return Err(format!("{path}: duplicate asset declaration `{asset}`"));
    }
    if let Some(asset) = package.assets.iter().find(|asset| !valid_asset_path(asset)) {
        return Err(format!(
            "{path}: asset `{asset}` must be a relative file under media/ without parent segments"
        ));
    }
    if let Some(harness) = package
        .harnesses
        .iter()
        .find(|harness| !harness.ends_with(".ooxh"))
    {
        return Err(format!(
            "{path}: harness `{harness}` must use the .ooxh extension"
        ));
    }
    if let Some(harness) = package
        .serve_harness
        .as_deref()
        .filter(|harness| !harness.ends_with(".ooxh"))
    {
        return Err(format!(
            "{path}: serve_harness `{harness}` must use the .ooxh extension"
        ));
    }
    if let Some(profile) = first_duplicate(
        &package
            .profiles
            .iter()
            .map(|profile| profile.name.clone())
            .collect::<Vec<_>>(),
    ) {
        return Err(format!("{path}: duplicate profile declaration `{profile}`"));
    }
    if let Some(model) = first_duplicate(
        &package
            .models
            .iter()
            .map(|(name, _)| name.clone())
            .collect::<Vec<_>>(),
    ) {
        return Err(format!("{path}: duplicate model declaration `{model}`"));
    }
    validate_configuration_scope(path, "package", &package.settings, &package.secrets)?;
    for profile in &package.profiles {
        validate_configuration_scope(
            path,
            &format!("profile `{}`", profile.name),
            &profile.settings,
            &profile.secrets,
        )?;
    }

    Ok(package)
}

fn first_duplicate(values: &[String]) -> Option<&str> {
    let mut seen = HashSet::new();
    values
        .iter()
        .find(|value| !seen.insert(value.as_str()))
        .map(String::as_str)
}

fn valid_asset_path(path: &str) -> bool {
    let path = Path::new(path);
    path.starts_with("media")
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

fn validate_configuration_scope(
    path: &str,
    scope: &str,
    settings: &[(String, String)],
    secrets: &[(String, String)],
) -> Result<(), String> {
    let setting_keys = settings
        .iter()
        .map(|(key, _)| key.clone())
        .collect::<Vec<_>>();
    if let Some(key) = first_duplicate(&setting_keys) {
        return Err(format!("{path}: duplicate setting `{key}` in {scope}"));
    }
    let secret_keys = secrets
        .iter()
        .map(|(key, _)| key.clone())
        .collect::<Vec<_>>();
    if let Some(key) = first_duplicate(&secret_keys) {
        return Err(format!("{path}: duplicate secret `{key}` in {scope}"));
    }
    let secret_keys = secret_keys.into_iter().collect::<HashSet<_>>();
    if let Some((key, _)) = settings.iter().find(|(key, _)| secret_keys.contains(key)) {
        return Err(format!(
            "{path}: setting and secret `{key}` conflict in {scope}"
        ));
    }
    Ok(())
}

impl PackageManifest {
    fn add_source(&mut self, path: String, role: Option<SourceRole>) {
        if self.sources.contains(&path) {
            self.duplicate_sources.push(path.clone());
        } else {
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

fn package_runtime_options(package: &PackageManifest) -> Result<RuntimeOptions, String> {
    let mut options = RuntimeOptions::default();
    for (key, value) in &package.settings {
        options.settings.insert(key.clone(), value.clone());
    }
    resolve_secrets(&mut options, &package.secrets)?;

    if let Some(profile_name) = &package.active_profile {
        let Some(profile) = package
            .profiles
            .iter()
            .find(|profile| &profile.name == profile_name)
        else {
            return Err(format!("oox.pkg: unknown active profile `{profile_name}`"));
        };
        for (key, value) in &profile.settings {
            options.settings.insert(key.clone(), value.clone());
        }
        resolve_secrets(&mut options, &profile.secrets)?;
    }

    Ok(options)
}

fn resolve_secrets(
    options: &mut RuntimeOptions,
    secrets: &[(String, String)],
) -> Result<(), String> {
    for (key, env_name) in secrets {
        if let Ok(value) = env::var(env_name) {
            options.settings.insert(key.clone(), value);
        }
    }
    Ok(())
}

fn parse_manifest_line(line: &str) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    let mut chars = line.chars().peekable();

    while chars.peek().is_some() {
        while matches!(chars.peek(), Some(ch) if ch.is_whitespace()) {
            chars.next();
        }

        let Some(ch) = chars.peek() else {
            break;
        };

        if *ch == '"' {
            chars.next();
            let mut value = String::new();
            for ch in chars.by_ref() {
                if ch == '"' {
                    break;
                }
                value.push(ch);
            }
            parts.push(value);
        } else {
            let mut value = String::new();
            while matches!(chars.peek(), Some(ch) if !ch.is_whitespace()) {
                value.push(chars.next().unwrap());
            }
            parts.push(value);
        }
    }

    (!parts.is_empty()).then_some(parts)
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
    let compiler_source = "compiler/ooxc.oox";
    if !package
        .sources
        .iter()
        .any(|source| source == compiler_source)
    {
        eprintln!("oox.pkg: missing required compiler source {compiler_source}");
        process::exit(1);
    }
    let compiler_seed = bytecode_summary_or_exit(compiler_source);
    let compiler_seed_output = bytecode_dir.join(bytecode_output_name(compiler_source));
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
        if !bytecode.lines().any(|line| line == "entry main") {
            eprintln!("{source}: compiler artifact bytecode has no main entry");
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

fn write_symbol_index(package: &PackageManifest) {
    let path = symbol_index_path(package);
    if let Some(parent) = path.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            eprintln!("failed to create {}: {error}", parent.display());
            process::exit(1);
        }
    }

    let body = symbol_index_body(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    if let Err(error) = fs::write(&path, body) {
        eprintln!("failed to write {}: {error}", path.display());
        process::exit(1);
    }
}

fn symbol_index_path(package: &PackageManifest) -> PathBuf {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    Path::new("build/symbols").join(format!("{name}-{version}.symbols.json"))
}

fn symbol_index_body(package: &PackageManifest) -> Result<String, String> {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let symbols = collect_package_symbols(package)?;
    let body = symbols
        .iter()
        .map(lsp_symbol_json)
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        "{{\n  \"package\": {},\n  \"version\": {},\n  \"sourceCount\": {},\n  \"symbolCount\": {},\n  \"symbols\": [{}]\n}}\n",
        format_string_literal(name),
        format_string_literal(version),
        package.sources.len(),
        symbols.len(),
        body
    ))
}

fn bench_package(package: &PackageManifest) {
    if package.sources.is_empty() {
        eprintln!("oox.pkg: no source files");
        process::exit(1);
    }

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
        let text = fs::read_to_string(source).unwrap_or_else(|error| {
            eprintln!("{source}: {error}");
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
        let bytecode = compile_with_built_compiler_artifact(source).unwrap_or_else(|message| {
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
            "{source},{},{lex_us},{parse_us},{typecheck_us},{bytecode_us}\n",
            text.len()
        ));
    }

    report.push_str(&format!(
        "TOTAL,{total_bytes},{total_lex},{total_parse},{total_typecheck},{total_bytecode}\n"
    ));

    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let output = out_dir.join(format!("{name}-{version}.bench.csv"));
    if let Err(error) = fs::write(&output, report) {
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
    let target = options
        .settings
        .get("load.target")
        .cloned()
        .unwrap_or_else(|| "http://127.0.0.1:3000".to_string());
    let paths = options
        .settings
        .get("load.paths")
        .map(|value| parse_load_paths(value))
        .filter(|paths| !paths.is_empty())
        .unwrap_or_else(|| vec!["/health".to_string()]);
    let requests = options
        .settings
        .get("load.requests")
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(10);
    let endpoint = parse_load_target(&target).unwrap_or_else(|message| {
        eprintln!("{message}");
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
    for path in &paths {
        for request in 1..=requests {
            let started = Instant::now();
            match load_test_get(&endpoint.host, endpoint.port, path) {
                Ok(result) => {
                    let elapsed_us = started.elapsed().as_micros();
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
                    let elapsed_us = started.elapsed().as_micros();
                    total_elapsed += elapsed_us;
                    failures += 1;
                    report.push_str(&format!("{},{},0,0,{}\n", path, request, elapsed_us));
                    eprintln!("load-test fail: {path}: {message}");
                }
            }
        }
    }

    let total_requests = paths.len() * requests;
    report.push_str(&format!(
        "TOTAL,{total_requests},{failures},0,{total_elapsed}\n"
    ));

    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let output = out_dir.join(format!("{name}-{version}.load.csv"));
    if let Err(error) = fs::write(&output, report) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }

    println!(
        "load-test complete: {total_requests} requests, {failures} failures, report {}",
        output.display()
    );
    if failures > 0 {
        process::exit(1);
    }
}

struct LoadTarget {
    host: String,
    port: u16,
}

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
        let status = match check.status {
            SecurityStatus::Pass => "pass",
            SecurityStatus::Warn => "warn",
            SecurityStatus::Fail => "fail",
        };
        println!("security {status}: {}: {}", check.id, check.detail);
    }

    if failures > 0 {
        eprintln!("security audit complete: {failures} failures, {warnings} warnings");
        process::exit(1);
    }

    println!("security audit complete: ok, {warnings} warnings");
}

fn security_checks(package: &PackageManifest) -> Vec<SecurityCheck> {
    let mut checks = Vec::new();
    let options = match package_runtime_options(package) {
        Ok(options) => options,
        Err(message) => {
            checks.push(security_check(
                "profiles",
                SecurityStatus::Fail,
                format!("profile settings did not resolve: {message}"),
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
    checks.push(security_sensitive_plain_settings(package));
    checks.push(security_payment_provider_configuration(package, &options));
    checks.push(security_model_deps(package));
    checks.push(security_model_digests(package, &options));

    checks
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
        .map(str::to_string)
        .collect::<Vec<_>>();
    if invalid.is_empty() {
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
            format!("invalid outbound host entries: {}", invalid.join(",")),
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
            "served app uses an explicit harness".to_string(),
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
        .map(|(_, env_name)| env_name.as_str())
        .collect::<Vec<_>>();
    if invalid.is_empty() {
        security_check(
            "secrets",
            SecurityStatus::Pass,
            format!("{} environment-backed secret references", refs.len()),
        )
    } else {
        security_check(
            "secrets",
            SecurityStatus::Fail,
            format!("invalid environment names: {}", invalid.join(",")),
        )
    }
}

fn security_sensitive_plain_settings(package: &PackageManifest) -> SecurityCheck {
    let settings = package
        .settings
        .iter()
        .chain(
            package
                .profiles
                .iter()
                .flat_map(|profile| profile.settings.iter()),
        )
        .collect::<Vec<_>>();
    let sensitive = settings
        .iter()
        .filter(|(key, _)| is_sensitive_key(key))
        .map(|(key, _)| key.as_str())
        .collect::<Vec<_>>();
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
                sensitive.join(",")
            ),
        )
    }
}

fn security_payment_provider_configuration(
    package: &PackageManifest,
    options: &RuntimeOptions,
) -> SecurityCheck {
    let endpoint = options.settings.get("payment.provider_api_url");
    let checkout_origin = options.settings.get("payment.checkout_origin");
    let provider_name = options.settings.get("payment.provider_name");
    if endpoint.is_none() && checkout_origin.is_none() {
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
    let secret_declared = package
        .secrets
        .iter()
        .chain(
            package
                .profiles
                .iter()
                .flat_map(|profile| profile.secrets.iter()),
        )
        .any(|(key, _)| key == "payment.provider_secret");
    if endpoint_valid && origin_valid && provider_name_valid && secret_declared {
        security_check(
            "payment.provider",
            SecurityStatus::Pass,
            "provider checkout has HTTPS endpoints and an environment-backed credential"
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
    let value = value.strip_suffix('/').unwrap_or(value);
    value.strip_prefix("https://").is_some_and(|authority| {
        !authority.is_empty()
            && !authority.contains(['/', '?', '#', '@', '\\', '\r', '\n'])
            && !authority.bytes().any(|byte| byte.is_ascii_whitespace())
    })
}

fn is_valid_https_api_url(value: &str) -> bool {
    if value.contains(['\r', '\n']) || value.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return false;
    }
    let Some(rest) = value.strip_prefix("https://") else {
        return false;
    };
    let Some((authority, path)) = rest.split_once('/') else {
        return false;
    };
    !authority.is_empty()
        && !authority.contains(['@', '?', '#'])
        && !path.is_empty()
        && !path.contains(['?', '#'])
}

fn security_model_deps(package: &PackageManifest) -> SecurityCheck {
    if package.models.is_empty() {
        return security_check(
            "models",
            SecurityStatus::Warn,
            "no model dependencies declared".to_string(),
        );
    }
    let unsupported = package
        .models
        .iter()
        .filter(|(_, dependency)| !model_dependency_supported(dependency))
        .map(|(name, dependency)| format!("{name}={dependency}"))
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
            format!("unsupported model dependencies: {}", unsupported.join(",")),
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
    let dependencies = package
        .models
        .iter()
        .map(|(name, dependency)| (name.as_str(), dependency.as_str()))
        .collect::<HashMap<_, _>>();
    let mut invalid = options
        .settings
        .iter()
        .filter_map(|(key, digest)| {
            let name = key
                .strip_prefix("model.")
                .and_then(|name| name.strip_suffix(".digest"))?;
            let dependency = dependencies.get(name);
            let valid_digest = model_digest_is_valid(digest);
            let supported_dependency = dependency.is_some_and(|dependency| {
                dependency.starts_with("ollama://") || dependency.starts_with("embedding://ollama/")
            });
            (!valid_digest || !supported_dependency).then(|| key.clone())
        })
        .collect::<Vec<_>>();
    if package.active_profile.as_deref() == Some("production") {
        for (name, dependency) in &package.models {
            if dependency.starts_with("ollama://") || dependency.starts_with("embedding://ollama/")
            {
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
    let mut body =
        format!("package_sha256={package_digest}\ncaptured_unix_ms={captured_unix_ms}\n");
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
            check.detail.replace(',', ";")
        ));
    }
    if let Err(error) = fs::write(&output, body) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }
}

#[derive(Debug)]
struct ReleaseAuditCheck {
    id: &'static str,
    ok: bool,
    detail: String,
}

fn release_audit_package(package: &PackageManifest) {
    let checks = release_audit_checks(package);
    let failures = checks.iter().filter(|check| !check.ok).count();
    for check in &checks {
        let status = if check.ok { "pass" } else { "fail" };
        println!("release-audit {status}: {}: {}", check.id, check.detail);
    }

    if failures > 0 {
        eprintln!("release audit complete: {failures} failures");
        process::exit(1);
    }

    println!("release audit complete: ok");
}

fn release_audit_checks(package: &PackageManifest) -> Vec<ReleaseAuditCheck> {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let release_manifest = release_manifest_path(name, version);
    let release_fields = read_key_value_file(&release_manifest).unwrap_or_default();
    let mut checks = Vec::new();

    checks.push(release_file_check("release_manifest", &release_manifest));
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

fn release_file_check(id: &'static str, path: &Path) -> ReleaseAuditCheck {
    release_check(
        id,
        path.exists(),
        if path.exists() {
            format!("{} exists", path.display())
        } else {
            format!("{} is missing", path.display())
        },
    )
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
        .and_then(|value| value.parse::<usize>().ok());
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
    release_check(
        id,
        actual == Some(expected.as_str()) && Path::new(&expected).exists(),
        format!("{key}={}", actual.unwrap_or("<missing>")),
    )
}

fn release_bench_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let Ok(source) = fs::read_to_string(path) else {
        return release_check(
            "bench_report",
            false,
            format!("{} is missing", path.display()),
        );
    };
    let rows = source.lines().collect::<Vec<_>>();
    let source_rows = rows
        .iter()
        .filter(|row| {
            !row.starts_with("package_sha256=")
                && !row.starts_with("captured_unix_ms=")
                && !row.starts_with("source,")
                && !row.starts_with("TOTAL,")
        })
        .count();
    let has_total = rows.iter().any(|row| row.starts_with("TOTAL,"));
    let digest_matches = report_matches_package_digest(&source, package);
    release_check(
        "bench_report",
        source_rows == package.sources.len() && has_total && digest_matches,
        format!("{source_rows} source rows, total row {has_total}, source digest {digest_matches}"),
    )
}

fn release_load_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let Ok(source) = fs::read_to_string(path) else {
        return release_check(
            "load_report",
            false,
            format!("{} is missing", path.display()),
        );
    };
    let total = source.lines().find(|row| row.starts_with("TOTAL,"));
    let failures = total
        .and_then(|row| row.split(',').nth(2))
        .and_then(|value| value.parse::<usize>().ok());
    let digest_matches = report_matches_package_digest(&source, package);
    let captured = parse_key_value_text(&source)
        .get("captured_unix_ms")
        .and_then(|value| value.parse::<u128>().ok())
        .is_some_and(|value| value > 0);
    release_check(
        "load_report",
        failures == Some(0) && digest_matches && captured,
        format!(
            "failures={}, source digest {digest_matches}, capture timestamp {captured}",
            failures.map_or("<missing>".to_string(), |value| value.to_string()),
        ),
    )
}

fn release_security_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let Ok(source) = fs::read_to_string(path) else {
        return release_check(
            "security_report",
            false,
            format!("{} is missing", path.display()),
        );
    };
    let failing = source
        .lines()
        .filter(|row| row.split(',').nth(1) == Some("fail"))
        .count();
    let digest_matches = report_matches_package_digest(&source, package);
    release_check(
        "security_report",
        failing == 0 && digest_matches,
        format!("{failing} failing checks, source digest {digest_matches}"),
    )
}

fn report_matches_package_digest(source: &str, package: &PackageManifest) -> bool {
    let Ok(expected) = package_source_digest(package) else {
        return false;
    };
    report_matches_digest(source, &expected)
}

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

fn json_artifact_matches_package_digest(body: &str, package: &PackageManifest) -> bool {
    let Ok(expected) = package_source_digest(package) else {
        return false;
    };
    body.contains(&format!(
        "\"packageSha256\": {}",
        format_string_literal(&expected)
    ))
}

fn release_runtime_boundary_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let fields = read_key_value_file(path).unwrap_or_default();
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let compiler_artifact = compiler_bytecode_artifact_path();
    let compiler_artifact_path = compiler_artifact.to_string_lossy();
    let compiler_artifact_digest = artifact_file_digest(&compiler_artifact);
    let host_abi_manifest = host_abi_manifest_path();
    let host_abi_manifest_path = host_abi_manifest.to_string_lossy();
    let host_abi_manifest_digest = artifact_file_digest(&host_abi_manifest);
    let ok = fields.get("format_version").map(String::as_str) == Some(RUNTIME_BOUNDARY_VERSION)
        && fields.get("command_version").map(String::as_str) == Some(COMMAND_VERSION)
        && fields.get("package_version").map(String::as_str) == Some(version)
        && fields.get("compiler_artifact_producer").map(String::as_str) == Some("oox-bootstrap")
        && fields.get("compiler_artifact").map(String::as_str)
            == Some(compiler_artifact_path.as_ref())
        && compiler_artifact_digest != "unavailable"
        && fields.get("compiler_artifact_sha256").map(String::as_str)
            == Some(compiler_artifact_digest.as_str())
        && host_abi_manifest_is_valid(&host_abi_manifest)
        && fields.get("host_abi_manifest").map(String::as_str)
            == Some(host_abi_manifest_path.as_ref())
        && host_abi_manifest_digest != "unavailable"
        && fields.get("host_abi_manifest_sha256").map(String::as_str)
            == Some(host_abi_manifest_digest.as_str())
        && fields_match_package_digest(&fields, package);
    release_check(
        "runtime_boundary",
        ok,
        format!("{} fields checked", path.display()),
    )
}

fn installed_command_matches_host(command: &Path, host: &Path) -> bool {
    let host_digest = artifact_file_digest(host);
    host_digest != "unavailable" && artifact_file_digest(command) == host_digest
}

fn release_install_manifest_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let fields = read_key_value_file(path).unwrap_or_default();
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let launcher_exists = fields
        .get("launcher")
        .is_some_and(|value| Path::new(value).exists());
    let command_exists = fields
        .get("command")
        .is_some_and(|value| Path::new(value).exists());
    let launcher_digest_matches = fields.get("launcher").is_some_and(|launcher| {
        fields.get("launcher_sha256") == Some(&artifact_file_digest(Path::new(launcher)))
    });
    let command_digest_matches = fields.get("command").is_some_and(|command| {
        fields.get("command_sha256") == Some(&artifact_file_digest(Path::new(command)))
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
            fields.get("compiler_artifact_sha256")
                == Some(&artifact_file_digest(Path::new(artifact)))
        });
    let bundled_host_abi_valid = fields.get("host_abi_manifest").is_some_and(|manifest| {
        let path = Path::new(manifest);
        host_abi_manifest_is_valid(path)
            && fields.get("host_abi_manifest_sha256") == Some(&artifact_file_digest(path))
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
    let ok = fields.get("status").map(String::as_str) == Some("installed")
        && fields.get("command_version").map(String::as_str) == Some(COMMAND_VERSION)
        && fields.get("version").map(String::as_str) == Some(version)
        && fields_match_package_digest(&fields, package)
        && launcher_exists
        && command_exists
        && launcher_digest_matches
        && command_digest_matches
        && command_matches_active_host
        && bundle_manifest_exists
        && compiler_artifact_exists
        && compiler_artifact_digest_matches
        && bundled_host_abi_valid
        && fields
            .get("assets")
            .is_some_and(|value| value == &package.assets.len().to_string())
        && bundled_assets_present
        && bundled_runtime_support_matches;
    release_check(
        "install_manifest",
        ok,
        format!(
            "launcher_exists={launcher_exists}, command_exists={command_exists}, launcher_digest={launcher_digest_matches}, command_digest={command_digest_matches}, active_host={command_matches_active_host}, bundle_manifest={bundle_manifest_exists}, compiler_artifact={compiler_artifact_exists}, compiler_artifact_digest={compiler_artifact_digest_matches}, host_abi_manifest={bundled_host_abi_valid}, bundled_assets={bundled_assets_present}, runtime_support={bundled_runtime_support_matches}"
        ),
    )
}

fn release_lsp_info_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let Ok(body) = fs::read_to_string(path) else {
        return release_check("lsp_info", false, format!("{} is missing", path.display()));
    };
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let ok = body.contains("\"languageId\": \"objective-oxide\"")
        && body.contains(&format!("\"name\": {}", format_string_literal(name)))
        && body.contains("\"diagnostics\": true")
        && body.contains("\"projectTemplates\": true")
        && json_artifact_matches_package_digest(&body, package);
    release_check(
        "lsp_info",
        ok,
        if ok {
            format!("{} matches package editor metadata", path.display())
        } else {
            format!("{} is missing required editor metadata", path.display())
        },
    )
}

fn release_symbol_index_check(package: &PackageManifest, path: &Path) -> ReleaseAuditCheck {
    let Ok(body) = fs::read_to_string(path) else {
        return release_check(
            "symbol_index",
            false,
            format!("{} is missing", path.display()),
        );
    };
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let ok = body.contains(&format!("\"package\": {}", format_string_literal(name)))
        && body.contains(&format!("\"sourceCount\": {}", package.sources.len()))
        && body.contains("\"symbols\": [")
        && package
            .sources
            .iter()
            .all(|source| body.contains(&format!("\"path\":{}", format_string_literal(source))));
    release_check(
        "symbol_index",
        ok,
        if ok {
            format!("{} matches package sources", path.display())
        } else {
            format!("{} is missing package symbols", path.display())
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
        "format_version=1\ncommand_version={COMMAND_VERSION}\npackage_name={name}\npackage_version={version}\npackage_sha256={package_digest}\nevidence_directory={}\n",
        evidence_dir.display(),
    );
    for check in &checks {
        let status = if check.ok { "passed" } else { "failed" };
        body.push_str(&format!(
            "{}.status={status}\n{}.detail={}\n",
            check.id,
            check.id,
            check.detail.replace('\n', " ")
        ));
    }
    body.push_str(&format!(
        "status={}\n",
        if failures == 0 { "passed" } else { "failed" }
    ));

    if let Err(error) = fs::write(&output, body) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }

    for check in &checks {
        let status = if check.ok { "pass" } else { "fail" };
        println!("staging-audit {status}: {}: {}", check.id, check.detail);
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
    STAGING_EVIDENCE_REQUIREMENTS
        .iter()
        .map(|(id, file_name)| {
            let path = evidence_dir.join(file_name);
            let Ok(source) = fs::read(&path) else {
                return release_check(*id, false, format!("{} is missing", path.display()));
            };
            if source.is_empty() {
                return release_check(*id, false, format!("{} is empty", path.display()));
            }
            let text = match String::from_utf8(source.clone()) {
                Ok(text) => text,
                Err(_) => {
                    return release_check(
                        *id,
                        false,
                        format!("{} must be UTF-8 key-value evidence", path.display()),
                    );
                }
            };
            let fields = parse_key_value_text(&text);
            let missing_gate_fields = staging_evidence_missing_gate_fields(id, &fields);
            let valid = fields.get("gate").map(String::as_str) == Some(*id)
                && fields.get("status").map(String::as_str) == Some("passed")
                && fields
                    .get("target")
                    .is_some_and(|value| value.trim().starts_with("https://"))
                && fields
                    .get("captured_at")
                    .is_some_and(|value| valid_evidence_timestamp(value))
                && fields
                    .get("evidence")
                    .is_some_and(|value| !value.trim().is_empty())
                && fields.get("package_sha256").map(String::as_str) == Some(package_digest)
                && missing_gate_fields.is_empty();
            let digest = hex_digest(&source);
            let missing_detail = if missing_gate_fields.is_empty() {
                String::new()
            } else {
                format!(" missing={}", missing_gate_fields.join(","))
            };
            release_check(
                *id,
                valid,
                format!(
                    "{} status={} sha256={digest}{missing_detail}",
                    path.display(),
                    fields
                        .get("status")
                        .map(String::as_str)
                        .unwrap_or("<missing>")
                ),
            )
        })
        .collect()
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

fn valid_evidence_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[19] == b'Z'
        && [0usize, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
            .iter()
            .all(|index| bytes[*index].is_ascii_digit())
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
    package_runtime_support_paths(package).iter().all(|path| {
        match (fs::read(source.join(path)), fs::read(bundle.join(path))) {
            (Ok(expected), Ok(installed)) => expected == installed,
            _ => false,
        }
    })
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
        let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        hasher.update(source.as_bytes());
        hasher.update([0]);
        hasher.update(bytes);
        hasher.update([0]);
    }
    let manifest_path = root.join("oox.pkg");
    let manifest = fs::read(&manifest_path)
        .map_err(|error| format!("{}: {error}", manifest_path.display()))?;
    hasher.update(b"oox.pkg\0");
    hasher.update(manifest);
    let host_abi_path = root.join(HOST_ABI_MANIFEST_RELATIVE_PATH);
    let host_abi = fs::read(&host_abi_path)
        .map_err(|error| format!("{}: {error}", host_abi_path.display()))?;
    hasher.update(HOST_ABI_MANIFEST_RELATIVE_PATH.as_bytes());
    hasher.update([0]);
    hasher.update(host_abi);
    Ok(hex_digest(&hasher.finalize()))
}

fn hex_digest(value: &[u8]) -> String {
    let digest = Sha256::digest(value);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn read_key_value_file(path: &Path) -> Result<HashMap<String, String>, String> {
    let source =
        fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(parse_key_value_text(&source))
}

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

fn parse_load_paths(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(|path| {
            if path.starts_with('/') {
                path.to_string()
            } else {
                format!("/{path}")
            }
        })
        .collect()
}

fn parse_load_target(target: &str) -> Result<LoadTarget, String> {
    let address = target
        .strip_prefix("http://")
        .unwrap_or(target)
        .trim_end_matches('/');
    let (host, port) = address
        .rsplit_once(':')
        .ok_or_else(|| format!("load.target `{target}` must include host and port"))?;
    let port = port
        .parse::<u16>()
        .map_err(|_| format!("load.target `{target}` has invalid port"))?;
    if host.is_empty() {
        return Err(format!("load.target `{target}` has empty host"));
    }
    Ok(LoadTarget {
        host: host.to_string(),
        port,
    })
}

fn load_test_get(host: &str, port: u16, path: &str) -> Result<LoadResult, String> {
    let mut stream = TcpStream::connect((host, port))
        .map_err(|error| format!("failed to connect to {host}:{port}: {error}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| format!("failed to set read timeout: {error}"))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| format!("failed to set write timeout: {error}"))?;
    let request =
        format!("GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\n\r\n");
    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("failed to write request: {error}"))?;
    let mut response = Vec::new();
    stream
        .read_to_end(&mut response)
        .map_err(|error| format!("failed to read response: {error}"))?;
    let text = String::from_utf8_lossy(&response);
    let status = text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| "response missing status".to_string())?;
    let bytes = text
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.as_bytes().len())
        .unwrap_or(0);
    Ok(LoadResult { status, bytes })
}

fn bytecode_summary_or_exit(path: &str) -> String {
    if path == "compiler/ooxc.oox" {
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
    if source == "compiler/ooxc.oox" {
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
    Path::new("build/bytecode").join(bytecode_output_name("compiler/ooxc.oox"))
}

fn run_harnesses_or_exit(harnesses: &[String]) {
    if harnesses.is_empty() {
        eprintln!("oox.pkg: no harnesses");
        process::exit(1);
    }

    let mut passed = 0;
    let mut failed = 0;
    for path in harnesses {
        println!("HARNESS {path}");
        match run_harness(path) {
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
    println!("test complete: {passed} passed, {failed} failed");
    if failed > 0 {
        process::exit(1);
    }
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
    for path in allowed_paths {
        let canonical = fs::canonicalize(path).map_err(|error| format!("{path}: {error}"))?;
        allowed.insert(canonical, path.clone());
    }

    let mut active = HashSet::new();
    let mut visited = HashSet::new();
    let mut sources = Vec::new();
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
        )?;
    }
    Ok(sources)
}

fn collect_import_source(
    path: &Path,
    allowed: &HashMap<PathBuf, String>,
    active: &mut HashSet<PathBuf>,
    visited: &mut HashSet<PathBuf>,
    sources: &mut Vec<(String, String)>,
) -> Result<(), String> {
    let path = path.to_path_buf();
    if visited.contains(&path) {
        return Ok(());
    }
    if !active.insert(path.clone()) {
        return Err(format!("{}: import cycle", path.display()));
    }

    let source =
        fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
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
        collect_import_source(&imported, allowed, active, visited, sources)?;
    }

    active.remove(&path);
    visited.insert(path.clone());
    sources.push((path.to_string_lossy().to_string(), source));
    Ok(())
}

fn typecheck_package_core_sources(package: &PackageManifest) {
    let mut owned_sources = Vec::new();
    for path in package
        .sources
        .iter()
        .filter(|path| is_core_package_source(package, path))
    {
        let source = fs::read_to_string(path).unwrap_or_else(|error| {
            eprintln!("{path}: {error}");
            process::exit(1);
        });
        owned_sources.push((path.as_str(), source));
    }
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

fn validate_package_symbols(package: &PackageManifest) -> Result<String, String> {
    let symbols = collect_package_symbols(package)?;
    let mut seen = HashMap::new();
    let mut checked = 0;
    for symbol in symbols {
        if !is_core_package_symbol(package, &symbol) {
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
    let mut symbols = Vec::new();
    for path in &package.sources {
        let source = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        let program = parse_lsp_program(&source).map_err(|message| format!("{path}: {message}"))?;
        symbols.extend(document_symbols(path, &source, &program));
    }
    Ok(symbols)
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
    if !path.exists() {
        println!("doctor warn: runtime boundary not installed yet");
        return 0;
    }

    match fs::read_to_string(&path) {
        Ok(source) if source.contains(&format!("package_version={version}\n")) => {
            println!("doctor ok: runtime boundary {}", path.display());
            0
        }
        Ok(_) => {
            eprintln!("doctor fail: runtime boundary version mismatch");
            1
        }
        Err(error) => {
            eprintln!("doctor fail: runtime boundary {}: {error}", path.display());
            1
        }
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
    let out_dir = Path::new("build/lsp");
    if let Err(error) = fs::create_dir_all(out_dir) {
        eprintln!("failed to create {}: {error}", out_dir.display());
        process::exit(1);
    }

    let output = lsp_info_path();
    let body = lsp_info_body(package);
    if let Err(error) = fs::write(&output, body) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }
    println!("lsp info generated: {}", output.display());
}

fn lsp_info_path() -> PathBuf {
    Path::new("build/lsp").join("objective-oxide-lsp.json")
}

fn lsp_info_body(package: &PackageManifest) -> String {
    let name = package.name.as_deref().unwrap_or("objective-oxide");
    let version = package.version.as_deref().unwrap_or("0.0.0");
    let package_digest = artifact_package_digest(package);
    format!(
        "{{\n  \"languageId\": \"objective-oxide\",\n  \"name\": {},\n  \"version\": {},\n  \"packageSha256\": {},\n  \"extensions\": [\".oox\", \".ooxh\"],\n  \"commands\": [\"build\", \"typecheck\", \"fmt\", \"test\", \"docs\", \"new\", \"lsp\"],\n  \"protocol\": {{\n    \"transport\": \"stdio\",\n    \"framing\": \"newline-json\",\n    \"sync\": \"full-and-range\"\n  }},\n  \"capabilities\": {{\n    \"diagnostics\": true,\n    \"workspaceDiagnostics\": true,\n    \"formatting\": true,\n    \"documentSymbols\": true,\n    \"workspaceSymbols\": true,\n    \"definition\": true,\n    \"hover\": true,\n    \"completion\": true,\n    \"completionRanking\": true,\n    \"semanticTokens\": true,\n    \"incrementalSync\": true,\n    \"projectTemplates\": true\n  }},\n  \"semanticTokenTypes\": [\"keyword\", \"identifier\", \"type\", \"function\", \"method\", \"string\", \"number\", \"operator\", \"punctuation\", \"boolean\"],\n  \"sourceCount\": {},\n  \"harnessCount\": {}\n}}\n",
        format_string_literal(name),
        format_string_literal(version),
        format_string_literal(&package_digest),
        package.sources.len(),
        package.harnesses.len()
    )
}

fn run_lsp_stdio() {
    let mut input = String::new();
    if let Err(error) = io::stdin().read_to_string(&mut input) {
        eprintln!("failed to read lsp input: {error}");
        process::exit(1);
    }

    let mut workspace = LspWorkspace::default();
    for raw_line in input.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        println!(
            "{}",
            handle_lsp_request_with_workspace(&mut workspace, line)
        );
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

fn handle_lsp_request_with_workspace(workspace: &mut LspWorkspace, line: &str) -> String {
    let id = json_string_field(line, "id").unwrap_or_default();
    let Some(method) = json_string_field(line, "method") else {
        return lsp_error_response(&id, "missing method");
    };
    let path = json_string_field(line, "path").unwrap_or_else(|| "inline.oox".to_string());

    match method.as_str() {
        "didOpen" => {
            let Some(source) = json_string_field(line, "source") else {
                return lsp_error_response(&id, "missing source");
            };
            if let Err(error) = lsp_store_document(workspace, path, source) {
                return lsp_error_response(&id, &error);
            }
            format!("{{\"id\":{},\"ok\":true}}", json_value(&id))
        }
        "didChange" => {
            if let Some(source) = json_string_field(line, "source") {
                if let Err(error) = lsp_store_document(workspace, path, source) {
                    return lsp_error_response(&id, &error);
                }
                return format!("{{\"id\":{},\"ok\":true}}", json_value(&id));
            }
            let Some(text) = json_string_field(line, "text") else {
                return lsp_error_response(&id, "missing source or text");
            };
            let Some(source) = workspace.documents.get(&path).cloned() else {
                return lsp_error_response(
                    &id,
                    "cannot apply an incremental change to a closed document",
                );
            };
            let (Some(start_line), Some(start_column), Some(end_line), Some(end_column)) = (
                json_usize_field(line, "startLine"),
                json_usize_field(line, "startColumn"),
                json_usize_field(line, "endLine"),
                json_usize_field(line, "endColumn"),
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
            let source = match lsp_request_source(workspace, line, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            let line_number = json_usize_field(line, "line").unwrap_or(1);
            let column = json_usize_field(line, "column").unwrap_or(1);
            lsp_hover_response(&id, &path, &source, line_number, column)
        }
        "completion" => {
            let source = match lsp_request_source(workspace, line, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            let line_number = json_usize_field(line, "line").unwrap_or(1);
            let column = json_usize_field(line, "column").unwrap_or(1);
            lsp_completion_response(&id, &source, line_number, column)
        }
        "workspaceSymbols" => {
            let query = json_string_field(line, "query").unwrap_or_default();
            lsp_workspace_symbols_response(&id, workspace, &query)
        }
        "workspaceDiagnostics" => lsp_workspace_diagnostics_response(&id, workspace),
        "definition" => {
            let source = match lsp_request_source(workspace, line, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            let line_number = json_usize_field(line, "line").unwrap_or(1);
            let column = json_usize_field(line, "column").unwrap_or(1);
            lsp_definition_response(&id, workspace, &source, line_number, column)
        }
        "semanticTokens" => {
            let source = match lsp_request_source(workspace, line, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            lsp_semantic_tokens_response(&id, &source)
        }
        "diagnostics" | "formatting" | "documentSymbols" => {
            let source = match lsp_request_source(workspace, line, &path) {
                Ok(source) => source,
                Err(error) => return lsp_error_response(&id, &error),
            };
            match method.as_str() {
                "diagnostics" => lsp_diagnostics_response(&id, &path, &source),
                "formatting" => lsp_formatting_response(&id, &path, &source),
                "documentSymbols" => lsp_symbols_response(&id, &path, &source),
                _ => unreachable!(),
            }
        }
        _ => lsp_error_response(&id, &format!("unknown method `{method}`")),
    }
}

fn lsp_request_source(workspace: &LspWorkspace, line: &str, path: &str) -> Result<String, String> {
    if let Some(source) = json_string_field(line, "source") {
        return Ok(source);
    }
    if let Some(source) = workspace.documents.get(path) {
        return Ok(source.clone());
    }
    fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
}

fn lsp_store_document(
    workspace: &mut LspWorkspace,
    path: String,
    source: String,
) -> Result<(), String> {
    if source.len() > MAX_LSP_DOCUMENT_BYTES {
        return Err(format!(
            "document exceeds the {} byte editor limit",
            MAX_LSP_DOCUMENT_BYTES
        ));
    }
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

fn lsp_workspace_sources(workspace: &LspWorkspace) -> Vec<(String, String)> {
    let mut sources = Vec::new();
    if let Ok(package) = load_package("oox.pkg") {
        for path in package.sources {
            if let Some(source) = workspace.documents.get(&path) {
                sources.push((path, source.clone()));
            } else if let Ok(source) = fs::read_to_string(&path) {
                sources.push((path, source));
            }
        }
    }
    for (path, source) in &workspace.documents {
        if !sources.iter().any(|(existing, _)| existing == path) {
            sources.push((path.clone(), source.clone()));
        }
    }
    sources.sort_by(|left, right| left.0.cmp(&right.0));
    sources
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
    let mut diagnostics = Vec::new();
    for (path, source) in lsp_workspace_sources(workspace) {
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
            format_string_literal(&formatted)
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
    let query = query.to_ascii_lowercase();
    let mut symbols = Vec::new();
    for (path, source) in lsp_workspace_sources(workspace) {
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
    for (path, source) in lsp_workspace_sources(workspace) {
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
                format_string_literal(token.kind),
                format_string_literal(&token.text)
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
                format_string_literal(&item.label),
                format_string_literal(&item.kind),
                format_string_literal(&item.detail),
                item.rank
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"id\":{},\"ok\":true,\"prefix\":{},\"items\":[{}]}}",
        json_value(id),
        format_string_literal(&prefix),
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
    format!(
        "{{\"name\":{},\"kind\":{},\"detail\":{},\"typeDetail\":{},\"path\":{},\"line\":{},\"column\":{}}}",
        format_string_literal(&symbol.name),
        format_string_literal(symbol.kind),
        format_string_literal(&symbol.detail),
        format_string_literal(&symbol.type_detail),
        format_string_literal(&symbol.path),
        symbol.line,
        symbol.column
    )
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
        format_string_literal(&path),
        line,
        column,
        format_string_literal(&text)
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
        format_string_literal(message)
    )
}

fn json_value(value: &str) -> String {
    if value.is_empty() {
        "null".to_string()
    } else {
        format_string_literal(value)
    }
}

fn json_string_field(source: &str, key: &str) -> Option<String> {
    let quoted_key = format!("\"{key}\"");
    let start = source.find(&quoted_key)? + quoted_key.len();
    let rest = source[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    parse_json_string(rest).map(|(value, _)| value)
}

fn json_usize_field(source: &str, key: &str) -> Option<usize> {
    let quoted_key = format!("\"{key}\"");
    let start = source.find(&quoted_key)? + quoted_key.len();
    let rest = source[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let digits = rest
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>();
    digits.parse::<usize>().ok()
}

fn parse_json_string(source: &str) -> Option<(String, usize)> {
    let mut chars = source.char_indices();
    let (_, first) = chars.next()?;
    if first != '"' {
        return None;
    }
    let mut value = String::new();
    let mut escaped = false;
    for (index, ch) in chars {
        if escaped {
            match ch {
                '"' => value.push('"'),
                '\\' => value.push('\\'),
                'n' => value.push('\n'),
                'r' => value.push('\r'),
                't' => value.push('\t'),
                other => value.push(other),
            }
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '"' => return Some((value, index + 1)),
            other => value.push(other),
        }
    }
    None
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
        let source = fs::read_to_string(&path).unwrap_or_else(|error| {
            eprintln!("{path}: {error}");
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
    let bench_report = format!("build/bench/{name}-{version}.bench.csv");
    let load_report = format!("build/load/{name}-{version}.load.csv");
    let security_report = format!("build/security/{name}-{version}.security");
    let install_manifest = install_manifest_path(package).to_string_lossy().to_string();
    let runtime_boundary = runtime_boundary_path(name, version)
        .to_string_lossy()
        .to_string();
    let lsp_info = lsp_info_path().to_string_lossy().to_string();
    let symbol_index = symbol_index_path(package).to_string_lossy().to_string();
    let package_digest = package_source_digest(package).unwrap_or_else(|message| {
        eprintln!("{message}");
        process::exit(1);
    });
    let body = format!(
        "name={name}\nversion={version}\npackage_sha256={package_digest}\nsources={}\nharnesses={}\nassets={}\nlinked_typecheck_sets={}\nmodels={}\nprofiles={}\nir_artifacts={}\nbytecode_artifacts={}\nbench_report={bench_report}\nload_report={load_report}\nsecurity_report={security_report}\ninstall_manifest={install_manifest}\nruntime_boundary={runtime_boundary}\nlsp_info={lsp_info}\nsymbol_index={symbol_index}\nstatus=ready\n",
        package.sources.len(),
        package.harnesses.len(),
        package.assets.len(),
        package.typecheck_sets.len(),
        package.models.len(),
        package.profiles.len(),
        package.sources.len(),
        package.sources.len()
    );

    if let Err(error) = fs::write(&output, body) {
        eprintln!("failed to write {}: {error}", output.display());
        process::exit(1);
    }
    println!("release ready: {}", output.display());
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
    if let Err(error) = fs::write(&install_manifest, install_manifest_body) {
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
    paths.sort();
    paths.dedup();

    for path in paths {
        let source = Path::new(&path);
        let destination = bundle_root.join(source);
        let Some(parent) = destination.parent() else {
            eprintln!("invalid install bundle path {path}");
            process::exit(1);
        };
        if let Err(error) = fs::create_dir_all(parent) {
            eprintln!("failed to create {}: {error}", parent.display());
            process::exit(1);
        }
        if let Err(error) = fs::copy(source, &destination) {
            eprintln!("failed to bundle {}: {error}", source.display());
            process::exit(1);
        }
    }

    for source in &package.sources {
        let artifact = Path::new("build/bytecode").join(bytecode_output_name(source));
        let destination = bundle_root.join(&artifact);
        if let Some(parent) = destination.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                eprintln!("failed to create {}: {error}", parent.display());
                process::exit(1);
            }
        }
        if let Err(error) = fs::copy(&artifact, &destination) {
            eprintln!(
                "failed to bundle bytecode artifact {}: {error}",
                artifact.display()
            );
            process::exit(1);
        }
    }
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
    if let Some(parent) = path.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            eprintln!("failed to create {}: {error}", parent.display());
            process::exit(1);
        }
    }

    let body = runtime_boundary_body(package);
    if let Err(error) = fs::write(&path, body) {
        eprintln!("failed to write {}: {error}", path.display());
        process::exit(1);
    }
}

fn runtime_boundary_path(name: &str, version: &str) -> PathBuf {
    Path::new("build/runtime-boundary").join(format!("{name}-{version}.boundary"))
}

fn host_abi_manifest_path() -> PathBuf {
    PathBuf::from(HOST_ABI_MANIFEST_RELATIVE_PATH)
}

fn host_abi_manifest_is_valid(path: &Path) -> bool {
    let Ok(fields) = read_key_value_file(path) else {
        return false;
    };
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
            fields
                .get(&capability)
                .is_some_and(|value| !value.is_empty())
                && fields
                    .get(&removal_phase)
                    .is_some_and(|value| !value.is_empty())
                && fields
                    .get(&arguments)
                    .is_some_and(|value| !value.is_empty())
                && fields.get(&results).is_some_and(|value| !value.is_empty())
                && fields.get(&failures).is_some_and(|value| !value.is_empty())
                && fields.get(&limits).is_some_and(|value| !value.is_empty())
                && fields
                    .get(&platforms)
                    .is_some_and(|value| !value.is_empty())
                && fields.get(&owner).is_some_and(|value| !value.is_empty())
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
        .is_some_and(|package_root| package_root.join(harness_path).is_file())
}

fn host_abi_report(path: &Path) -> Result<String, String> {
    if !host_abi_manifest_is_valid(path) {
        return Err(format!("{}: invalid host ABI manifest", path.display()));
    }
    let fields = read_key_value_file(path)?;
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
    fs::read(path)
        .map(|bytes| hex_digest(&bytes))
        .unwrap_or_else(|_| "unavailable".to_string())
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
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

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
        assert!(options.settings.contains_key("secret.home"));

        let _ = fs::remove_file(path);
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

        let package = load_package(path.to_str().unwrap()).unwrap();

        assert_eq!(
            package_runtime_options(&package).unwrap_err(),
            "oox.pkg: unknown active profile `production`"
        );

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
                "{}: duplicate source declaration `examples/main.oox`",
                duplicate.display()
            )
        );

        let extension = temp_manifest_path("source-extension");
        fs::write(&extension, "source \"examples/main.txt\"\n").unwrap();
        assert_eq!(
            load_package(extension.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: source `examples/main.txt` must use the .oox extension",
                extension.display()
            )
        );

        let _ = fs::remove_file(duplicate);
        let _ = fs::remove_file(extension);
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
                "{}: asset `media/../secret.txt` must be a relative file under media/ without parent segments",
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
                "{}: duplicate model declaration `fast`",
                duplicate_model.display()
            )
        );

        let invalid_harness = temp_manifest_path("harness-extension");
        fs::write(&invalid_harness, "harness \"harnesses/core.txt\"\n").unwrap();
        assert_eq!(
            load_package(invalid_harness.to_str().unwrap()).unwrap_err(),
            format!(
                "{}: harness `harnesses/core.txt` must use the .ooxh extension",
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
                "{}: main `src/main.oox` is not declared as a package source",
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
                "{}: source `src/main.txt` must use the .oox extension",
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
                "{}: duplicate setting `server.max_request_bytes` in package",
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
                "{}: setting and secret `model.endpoint` conflict in profile `local`",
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
    fn parses_load_paths_with_missing_slashes() {
        assert_eq!(
            parse_load_paths("health, /jobs/summary,peers"),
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
        fs::write(root.join("harnesses/contract.ooxh"), "name \"contract\"\n").unwrap();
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
    fn key_value_parser_ignores_non_field_lines() {
        let fields = parse_key_value_text("name=demo\nignored\nversion=1.0.0\n");

        assert_eq!(fields.get("name"), Some(&"demo".to_string()));
        assert_eq!(fields.get("version"), Some(&"1.0.0".to_string()));
        assert!(!fields.contains_key("ignored"));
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

    fn staging_evidence_record(gate: &str, digest: &str) -> String {
        let mut record = format!(
            "gate={gate}\nstatus=passed\ntarget=https://staging.example.test\ncaptured_at=2026-08-28T00:00:00Z\nevidence=runbook-link-or-command-output\npackage_sha256={digest}\n"
        );
        let (_, fields) = STAGING_EVIDENCE_GATE_FIELDS
            .iter()
            .find(|(candidate, _)| *candidate == gate)
            .unwrap();
        for field in *fields {
            record.push_str(&format!("{field}=verified\n"));
        }
        record
    }

    #[test]
    fn release_symbol_index_check_requires_matching_package_sources() {
        let path = temp_manifest_path("symbols");
        fs::write(
            &path,
            "{\n  \"package\": \"demo\",\n  \"version\": \"1.2.3\",\n  \"sourceCount\": 1,\n  \"symbolCount\": 1,\n  \"symbols\": [{\"name\":\"main\",\"kind\":\"function\",\"detail\":\"fn main\",\"typeDetail\":\"Unit\",\"path\":\"src/main.oox\",\"line\":1,\"column\":4}]\n}\n",
        )
        .unwrap();
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("1.2.3".to_string()),
            sources: vec!["src/main.oox".to_string()],
            ..PackageManifest::default()
        };

        let check = release_symbol_index_check(&package, &path);

        assert!(check.ok);

        let stale_package = PackageManifest {
            sources: vec!["src/other.oox".to_string()],
            ..package
        };
        let stale_check = release_symbol_index_check(&stale_package, &path);

        assert!(!stale_check.ok);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn security_checks_pass_for_hardened_package() {
        let package = PackageManifest {
            name: Some("demo".to_string()),
            version: Some("1.0.0".to_string()),
            main: Some("examples/local-llm.oox".to_string()),
            serve_harness: Some("harnesses/local-vision.ooxh".to_string()),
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
    fn payment_provider_configuration_requires_complete_https_settings() {
        let package = PackageManifest {
            secrets: vec![(
                "payment.provider_secret".to_string(),
                "OOX_PAYMENT_PROVIDER_SECRET".to_string(),
            )],
            ..PackageManifest::default()
        };
        let mut options = RuntimeOptions::default();

        assert_eq!(
            security_payment_provider_configuration(&package, &options).status,
            SecurityStatus::Pass
        );

        options.settings.insert(
            "payment.provider_api_url".to_string(),
            "http://payments.example.test/v1/checkout".to_string(),
        );
        assert_eq!(
            security_payment_provider_configuration(&package, &options).status,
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
        assert_eq!(
            security_payment_provider_configuration(&package, &options).status,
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
