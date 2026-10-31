use super::*;

#[derive(Debug, PartialEq, Eq)]
pub enum PackageAnalysisAction {
    Load {
        index: usize,
        allowance: u64,
        remaining_bytes: u64,
    },
    Done,
    Failed(&'static str),
}

pub struct PackageAnalysisController {
    runtime: Runtime<'static>,
    receiver: Value,
    declarations: usize,
    remaining: u64,
    symbols: u64,
    files: u64,
    index: u64,
    elapsed: Duration,
    budget: Duration,
    work: usize,
    work_budget: usize,
    poisoned: bool,
}

impl PackageAnalysisController {
    pub fn new(roles: &[&str], core: bool) -> Result<Self, String> {
        let values = harness_value_buffer(roles.iter().copied(), MAX_TOKEN_BUFFER_BYTES)
            .map_err(|_| "invalid package analysis role transport".to_string())?;
        let runtime = Runtime::new(package_policy_program_for_host()?);
        let mut session = Self {
            budget: runtime.max_execution_duration,
            work_budget: runtime.max_execution_steps,
            runtime,
            receiver: Value::Unit,
            declarations: roles.len(),
            remaining: 33554432,
            symbols: 0,
            files: 0,
            index: 0,
            elapsed: Duration::ZERO,
            work: 0,
            poisoned: false,
        };
        session.receiver =
            session.invoke("nativePackageAnalysisNew", vec![values, Value::Bool(core)])?;
        if !matches!(session.receiver, Value::Object(_)) {
            return Err("invalid package analysis instance".into());
        }
        Ok(session)
    }

    fn invoke(&mut self, function: &str, args: Vec<Value>) -> Result<Value, String> {
        if self.poisoned {
            return Err("package analysis policy is unavailable".into());
        }
        let Some(time) = self
            .budget
            .checked_sub(self.elapsed)
            .filter(|time| !time.is_zero())
        else {
            self.poisoned = true;
            return Err("package analysis policy execution deadline exceeded".into());
        };
        let Some(work) = self
            .work_budget
            .checked_sub(self.work)
            .filter(|work| *work > 0)
        else {
            self.poisoned = true;
            return Err("package analysis policy instruction budget exceeded".into());
        };
        // Evaluator resets must not replenish a collection's cumulative budgets.
        self.runtime.max_execution_duration = time;
        self.runtime.max_execution_steps = work;
        self.runtime.execution_started_at = Instant::now();
        let result = self.runtime.call_function(function, args);
        self.elapsed += self.runtime.execution_started_at.elapsed();
        self.work = self.work.saturating_add(self.runtime.execution_steps);
        result.map_err(|_| {
            self.poisoned = true;
            "package analysis policy execution failed".to_string()
        })
    }

    fn decode(&mut self, value: Value) -> Result<PackageAnalysisAction, String> {
        let decoded = (|| {
            let Value::String(encoded) = value else {
                return None;
            };
            if encoded.len() > 1024 {
                return None;
            }
            let report: JsonValue = serde_json::from_str(&encoded).ok()?;
            let index = report.get("index")?.as_u64()?;
            let remaining = report.get("remainingBytes")?.as_u64()?;
            let allowance = report.get("allowance")?.as_u64()?;
            let symbols = report.get("symbols")?.as_u64()?;
            let files = report.get("files")?.as_u64()?;
            let reason = report.get("reason")?.as_str()?;
            if report.get("kind")?.as_str()? != "native-package-analysis-transition"
                || report.as_object()?.len() != 9
                || report.get("formatVersion")?.as_u64()? != 1
                || index < self.index
                || index > self.declarations as u64
                || remaining > self.remaining
                || symbols < self.symbols
                || symbols > 4096
                || files > 1024
                || files < self.files
                || files > index
                || allowance > remaining.min(8388608)
                || (report.get("action")?.as_str()? == "failed" && allowance != 0)
            {
                return None;
            }
            let action = match (report.get("action")?.as_str()?, reason) {
                ("load", "")
                    if index < self.declarations as u64
                        && files < 1024
                        && allowance == remaining.min(8388608) =>
                {
                    PackageAnalysisAction::Load {
                        index: usize::try_from(index).ok()?,
                        allowance,
                        remaining_bytes: remaining,
                    }
                }
                ("done", "") if index == self.declarations as u64 && allowance == 0 => {
                    PackageAnalysisAction::Done
                }
                ("failed", "files") => PackageAnalysisAction::Failed("files"),
                ("failed", "bytes") => PackageAnalysisAction::Failed("bytes"),
                ("failed", "symbols") => PackageAnalysisAction::Failed("symbols"),
                ("failed", "policy") => PackageAnalysisAction::Failed("policy"),
                _ => return None,
            };
            self.remaining = remaining;
            self.symbols = symbols;
            self.files = files;
            self.index = index;
            Some(action)
        })();
        decoded.ok_or_else(|| {
            self.poisoned = true;
            "invalid package analysis transition".to_string()
        })
    }

    pub fn current(&mut self) -> Result<PackageAnalysisAction, String> {
        let value = self.invoke("nativePackageAnalysisView", vec![self.receiver.clone()])?;
        self.decode(value)
    }

    pub fn advance(
        &mut self,
        index: usize,
        bytes: usize,
        symbols: usize,
    ) -> Result<PackageAnalysisAction, String> {
        let mut args = vec![self.receiver.clone()];
        for number in [index, bytes, symbols] {
            let Ok(number) = i64::try_from(number) else {
                self.poisoned = true;
                return Err("invalid package analysis observation transport".into());
            };
            args.push(Value::Number(number));
        }
        let value = self.invoke("nativePackageAnalysisAdvance", args)?;
        self.decode(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_analysis_roles_limits_order_and_recovery() {
        use PackageAnalysisAction::*;
        let roles = ["example", "library", "application", "compiler", "library"];
        let mut policy = PackageAnalysisController::new(&roles, true).unwrap();
        assert_eq!(
            policy.current().unwrap(),
            Load {
                index: 1,
                allowance: 8388608,
                remaining_bytes: 33554432
            }
        );
        assert_eq!(
            policy.advance(1, 8388608, 0).unwrap(),
            Load {
                index: 3,
                allowance: 8388608,
                remaining_bytes: 25165824
            }
        );
        assert_eq!(
            policy.advance(3, 8388608, 0).unwrap(),
            Load {
                index: 4,
                allowance: 8388608,
                remaining_bytes: 16777216
            }
        );
        assert_eq!(policy.advance(4, 8388608, 0).unwrap(), Done);
        assert_eq!(policy.advance(4, 0, 0).unwrap(), Failed("policy"));
        assert_eq!(policy.advance(0, 0, 0).unwrap(), Failed("policy"));
        let mut policy = PackageAnalysisController::new(&roles, false).unwrap();
        assert!(matches!(policy.current().unwrap(), Load { index: 0, .. }));
        for index in 0..4 {
            policy.advance(index, 8388608, 1024).unwrap();
        }
        assert_eq!(
            policy.current().unwrap(),
            Load {
                index: 4,
                allowance: 0,
                remaining_bytes: 0
            }
        );
        assert_eq!(policy.advance(4, 0, 1).unwrap(), Failed("symbols"));
        let mut policy = PackageAnalysisController::new(&["library"; 1025], false).unwrap();
        for index in 0..1024 {
            policy.advance(index, 0, 0).unwrap();
        }
        assert_eq!(policy.current().unwrap(), Failed("files"));
        let mut policy = PackageAnalysisController::new(&["library"], false).unwrap();
        assert_eq!(policy.advance(1, 0, 0).unwrap(), Failed("policy"));
        let mut policy = PackageAnalysisController::new(&[], false).unwrap();
        assert_eq!(policy.current().unwrap(), Done);
    }

    #[test]
    fn package_analysis_cumulative_budgets_and_transport_poisoning() {
        let mut policy = PackageAnalysisController::new(&["library"], false).unwrap();
        policy.current().unwrap();
        let work = policy.work;
        policy.current().unwrap();
        assert!(policy.work > work);
        policy.work_budget = policy.work;
        assert!(policy.current().unwrap_err().contains("instruction budget"));
        assert!(policy.current().unwrap_err().contains("unavailable"));
        for (field, value) in [
            ("formatVersion", serde_json::json!(2)),
            ("index", serde_json::json!(2)),
            ("remainingBytes", serde_json::json!(33554433)),
            ("allowance", serde_json::json!(0)),
            ("symbols", serde_json::json!(4097)),
            ("files", serde_json::json!(1)),
            ("reason", serde_json::json!("PRIVATE_SENTINEL")),
            ("extra", serde_json::json!(true)),
        ] {
            let mut policy = PackageAnalysisController::new(&["library"], false).unwrap();
            let mut report = serde_json::json!({"kind":"native-package-analysis-transition", "formatVersion":1,
                "action":"load", "reason":"", "index":0, "remainingBytes":33554432,
                "allowance":8388608, "symbols":0, "files":0});
            report[field] = value;
            let error = policy
                .decode(Value::String(report.to_string()))
                .unwrap_err();
            assert!(!error.contains("PRIVATE_SENTINEL"));
            assert!(policy.current().unwrap_err().contains("unavailable"));
        }
        let mut policy = PackageAnalysisController::new(&[], false).unwrap();
        policy.elapsed = policy.budget;
        assert!(policy.current().unwrap_err().contains("deadline"));
        let mut policy = PackageAnalysisController::new(&[], false).unwrap();
        assert!(policy.decode(Value::String("{}".into())).is_err());
        assert!(policy.current().unwrap_err().contains("unavailable"));
        assert!(
            PackageAnalysisController::new(&[&"x".repeat(MAX_TOKEN_BUFFER_BYTES + 1)], false)
                .is_err()
        );
    }

    #[test]
    fn package_analysis_language_compiler_vm_and_sanitized_native_boundaries() {
        thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
            let directory = env::temp_dir().join(format!("oxide-package-analysis-{:032x}", rand::random::<u128>()));
            fs::create_dir(&directory).unwrap();
            let source = format!("{}\n{}", include_str!("../../../runtime/package-analysis.oox"), r#"
                fn main() {
                    let roles = TokenBuffer.new();
                    let target = Number.parse(Config.get("target"));
                    let mixed = String.equals(Config.get("mode"), "mixed");
                    let index = 0;
                    while Number.isPositive(Number.subtract(target, index)) {
                        if mixed { [roles append: "example"]; } else { [roles append: "library"]; }
                        index = Number.add(index, 1);
                    }
                    if mixed { [roles append: "library"]; [roles append: "application"]; [roles append: "compiler"]; }
                    let policy = NativePackageAnalysis;
                    [policy configure: roles core: mixed];
                    while String.equals(policy.action, "load") {
                        let observed = policy.index;
                        if String.equals(Config.get("mode"), "wrong") { observed = Number.add(observed, 1); }
                        [policy advance: observed bytes: Number.parse(Config.get("bytes")) symbols: Number.parse(Config.get("symbols"))];
                    }
                    println([policy result]);
                    [policy configure: TokenBuffer.new() core: false];
                    println([policy result]);
                }
            "#);
            let fixture = directory.join("fixture.oox");
            fs::write(&fixture, &source).unwrap();
            let parsed = Parser::new(&source).unwrap().parse_program().unwrap();
            typecheck_program(&parsed).unwrap();
            let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
            let mut runtime = Runtime::with_options(&compiler, RuntimeOptions {
                settings: HashMap::from([("compiler.input".into(), fixture.to_string_lossy().into_owned()), ("compiler.mode".into(), "bytecode-value".into())]),
                ..RuntimeOptions::default()
            }.for_compiler_invocation());
            let Value::String(artifact) = runtime.run_main().unwrap() else { panic!("expected artifact") };
            assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
            let receiver = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
            let BytecodeValue::String(c) = vm.send_bytecode_message(receiver, "lower:", vec![BytecodeValue::String(artifact.clone())]).unwrap() else { panic!("expected C") };
            assert!(!c.starts_with("compiler-error"), "{c}");
            let c_path = directory.join("fixture.c");
            let binary = directory.join("fixture");
            fs::write(&c_path, c).unwrap();
            let built = Command::new("cc").args(["-std=c11", "-O1", "-fsanitize=address,undefined", "-fno-sanitize-recover=all"])
                .arg(&c_path).arg("-o").arg(&binary).output().unwrap();
            assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
            for (mode, target, bytes, symbols, action, reason) in [
                ("plain",0,0,0,"done",""), ("plain",1,8388608,4096,"done",""),
                ("plain",2,0,2048,"done",""), ("plain",2,0,2049,"failed","symbols"),
                ("plain",4,8388608,0,"done",""), ("plain",5,8388608,0,"failed","bytes"),
                ("plain",1024,0,0,"done",""), ("plain",1025,0,0,"failed","files"),
                ("mixed",1025,0,0,"done",""), ("wrong",1,0,0,"failed","policy"),
                ("plain",1,-1,0,"failed","policy"), ("plain",1,0,-1,"failed","policy"),
            ] {
                let settings = HashMap::from([("mode".into(),mode.into()),("target".into(),target.to_string()),("bytes".into(),bytes.to_string()),("symbols".into(),symbols.to_string())]);
                let mut runtime = Runtime::with_options(&parsed, RuntimeOptions { settings: settings.clone(), ..RuntimeOptions::default() });
                runtime.run_main().unwrap();
                let expected = runtime.take_output();
                let report: JsonValue = serde_json::from_str(&expected[0]).unwrap();
                assert_eq!(report["action"], action, "{mode}/{target}");
                assert_eq!(report["reason"], reason);
                let mut vm = BytecodeVm::parse(&artifact, settings).unwrap();
                vm.call("main", vec![]).unwrap();
                assert_eq!(vm.output, expected);
                let native = Command::new(&binary).current_dir(&directory).env_clear().env("ASAN_OPTIONS", "symbolize=0")
                    .args(["--config","mode",mode,"--config","target",&target.to_string(),"--config","bytes",&bytes.to_string(),"--config","symbols",&symbols.to_string()]).output().unwrap();
                assert!(native.status.success(), "{}", String::from_utf8_lossy(&native.stderr));
                assert!(native.stderr.is_empty());
                assert_eq!(String::from_utf8(native.stdout).unwrap().lines().collect::<Vec<_>>(), expected.iter().map(String::as_str).collect::<Vec<_>>());
            }
            fs::remove_dir_all(directory).unwrap();
        }).unwrap().join().unwrap();
    }
}
