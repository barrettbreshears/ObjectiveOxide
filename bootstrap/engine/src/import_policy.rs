use super::*;

pub struct ImportGraphController {
    runtime: Runtime<'static>,
    receiver: Value,
    elapsed: Duration,
    budget: Duration,
    work: usize,
    work_budget: usize,
    remaining: usize,
    poisoned: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_forest_uses_declared_sparse_ids_shared_limits_and_root_order() {
        let roots = vec!["late\n雪".into(), "first".into(), "late\n雪".into()];
        let mut graph =
            ImportGraphController::new_forest(&roots, 3, 128, 1024, 8388608, 33554432).unwrap();
        assert_eq!(graph.current().unwrap()["requested"], roots[0]);
        assert_eq!(
            graph.advance("entry", "2", 0, &[]).unwrap()["action"],
            "load"
        );
        graph.advance("load", "2", 1, &["first".into()]).unwrap();
        graph.advance("resolve", "0", 0, &[]).unwrap();
        graph.advance("load", "0", 8388608, &[]).unwrap();
        assert_eq!(graph.advance("emit", "0", 0, &[]).unwrap()["identity"], "2");
        assert_eq!(
            graph.advance("emit", "2", 0, &[]).unwrap()["requested"],
            "first"
        );
        assert_eq!(
            graph.advance("entry", "0", 0, &[]).unwrap()["requested"],
            roots[2]
        );
        let done = graph.advance("entry", "2", 0, &[]).unwrap();
        assert_eq!(done["action"], "done");
        assert_eq!(done["remainingBytes"], 25165823);
        let mut graph =
            ImportGraphController::new_forest(&[], 3, 128, 1024, 8388608, 33554432).unwrap();
        assert_eq!(graph.current().unwrap()["action"], "done");
        for stage in ["entry", "resolve"] {
            let mut graph = ImportGraphController::new_forest(
                &["PRIVATE_ROOT".into()],
                1,
                128,
                1024,
                8388608,
                33554432,
            )
            .unwrap();
            if stage == "resolve" {
                graph.advance("entry", "0", 0, &[]).unwrap();
                graph
                    .advance("load", "0", 0, &["PRIVATE_EDGE".into()])
                    .unwrap();
            }
            let report = graph.advance(stage, "-1", 0, &[]).unwrap();
            assert_eq!(report["action"], "failed");
            assert_eq!(
                report["reason"],
                format!("{stage}-boundary").replace("resolve-boundary", "import-boundary")
            );
            assert!(!report["error"].as_str().unwrap().contains("PRIVATE_"));
        }
        let mut graph =
            ImportGraphController::new_forest(&["a".into(), "b".into()], 2, 128, 1, 8, 16).unwrap();
        graph.advance("entry", "0", 0, &[]).unwrap();
        graph.advance("load", "0", 0, &[]).unwrap();
        graph.advance("emit", "0", 0, &[]).unwrap();
        assert_eq!(
            graph.advance("entry", "1", 0, &[]).unwrap()["reason"],
            "count"
        );
    }

    #[test]
    fn import_policy_stage_order_limits_and_recovery() {
        let mut graph = ImportGraphController::new(128, 4096, 4, 6).unwrap();
        assert_eq!(graph.current().unwrap()["action"], "load");
        assert_eq!(
            graph
                .advance("load", "0", 4, &["a\n雪\0".into(), "alias".into()])
                .unwrap()["requested"],
            "a\n雪\0"
        );
        assert_eq!(
            graph.advance("resolve", "1", 0, &[]).unwrap()["action"],
            "load"
        );
        assert_eq!(
            graph.advance("load", "1", 2, &[]).unwrap()["remainingBytes"],
            0
        );
        assert_eq!(
            graph.advance("emit", "1", 0, &[]).unwrap()["requested"],
            "alias"
        );
        assert_eq!(
            graph.advance("resolve", "1", 0, &[]).unwrap()["action"],
            "emit"
        );
        assert_eq!(
            graph.advance("emit", "0", 0, &[]).unwrap()["action"],
            "done"
        );
        assert_eq!(
            graph.advance("emit", "0", 0, &[]).unwrap()["action"],
            "failed"
        );
        assert_eq!(
            graph.advance("load", "0", 0, &[]).unwrap()["action"],
            "failed"
        );
        for (depth, count, bytes, total, event, error) in [
            (0, 2, 4, 6, None, "depth limit"),
            (2, 0, 4, 6, None, "source count limit"),
            (2, 2, 4, 6, Some(("load", "0", 5)), "source byte limit"),
            (2, 2, 4, 3, Some(("load", "0", 4)), "total byte limit"),
            (
                2,
                2,
                4,
                6,
                Some(("emit", "0", 0)),
                "unexpected import graph observation",
            ),
            (
                2,
                2,
                4,
                6,
                Some(("load", "1", 0)),
                "unexpected import source identity",
            ),
        ] {
            let mut graph = ImportGraphController::new(depth, count, bytes, total).unwrap();
            let result = if let Some((stage, identity, size)) = event {
                graph.advance(stage, identity, size, &[]).unwrap()
            } else {
                graph.current().unwrap()
            };
            assert_eq!(result["action"], "failed");
            assert!(result["error"].as_str().unwrap().contains(error));
        }
        let mut graph = ImportGraphController::new(128, 4096, 4, 6).unwrap();
        graph.advance("load", "0", 0, &["self".into()]).unwrap();
        assert_eq!(
            graph.advance("resolve", "0", 0, &[]).unwrap()["error"],
            "import cycle"
        );
        assert_eq!(
            ImportGraphController::new(1, 1, 0, 0)
                .unwrap()
                .advance("load", "0", 0, &[])
                .unwrap()["action"],
            "emit"
        );
    }

    #[test]
    fn import_policy_cumulative_budgets_and_transport_poisoning() {
        let mut graph = ImportGraphController::new(128, 4096, 4194304, 67108864).unwrap();
        assert_eq!(graph.budget, Duration::from_secs(30));
        assert_eq!(graph.work_budget, 50000000);
        let work = graph.work;
        graph.runtime.execution_started_at = Instant::now() - Duration::from_secs(600);
        graph.current().unwrap();
        assert!(graph.work > work);
        graph.work_budget = graph.work + 1;
        assert!(graph.current().is_err());
        assert!(graph.poisoned);
        assert!(graph.current().is_err());
        let mut graph = ImportGraphController::new(1, 1, 0, 0).unwrap();
        graph.elapsed = graph.budget;
        assert!(graph.current().is_err());
        for (stage, identity, imports) in [
            ("load", "00", vec![]),
            ("x12345678901234567", "0", vec![]),
            ("load", "0", vec!["x".repeat(8388609)]),
        ] {
            let mut graph = ImportGraphController::new(1, 1, 0, 0).unwrap();
            assert!(graph.advance(stage, identity, 0, &imports).is_err());
            assert!(graph.current().is_err());
        }
        for patch in [
            serde_json::json!({"action":"shell"}),
            serde_json::json!({"formatVersion":2}),
            serde_json::json!({"remainingBytes":7}),
            serde_json::json!({"identity":"00"}),
            serde_json::json!({"error":"PRIVATE_CANARY"}),
        ] {
            let mut graph = ImportGraphController::new(1, 1, 4, 6).unwrap();
            let mut report = graph.current().unwrap();
            report
                .as_object_mut()
                .unwrap()
                .extend(patch.as_object().unwrap().clone());
            assert!(
                graph
                    .decode(Value::String(report.to_string()))
                    .unwrap_err()
                    .contains("invalid import graph transition")
            );
            assert!(graph.current().is_err());
        }
    }

    #[test]
    fn import_policy_language_vm_and_sanitized_native() {
        thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
            let directory = env::temp_dir().join(format!("oxide-import-policy-{:032x}", rand::random::<u128>()));
            fs::create_dir(&directory).unwrap();
            let mut source = String::new();
            for dependency in [include_str!("../../../runtime/json-string-codec.oox"), include_str!("../../../runtime/import-graph.oox")] {
                source.push_str(&dependency.split("\nfn main()").next().unwrap().lines().filter(|line| !line.starts_with("import ")).collect::<Vec<_>>().join("\n"));
                source.push('\n');
            }
            source.push_str(r#"fn main() {
                let graph = NativeImportGraph;
                [graph configure: "0" depth: Number.parse(Config.get("depth")) sources: Number.parse(Config.get("sources")) sourceBytes: 4194304 totalBytes: 67108864];
                if String.equals(Config.get("mode"), "forest-generated") {
                    let roots = TokenBuffer.new(); let index = 0;
                    let target = Number.parse(Config.get("target"));
                    while Number.isPositive(Number.subtract(target, index)) {
                        let key = index;
                        if Number.isPositive(Number.subtract(index, 1023)) {
                            if String.equals(Config.get("repeat"), "true") { key = Number.subtract(index, 1024); }
                        }
                        [roots append: Number.toString(key)]; index = Number.add(index, 1);
                    }
                    [graph configureForest: roots declarations: 1025 depth: 128 sources: 1024 sourceBytes: 8388608 totalBytes: 33554432];
                    let emitted = 0;
                    while [graph not: String.equals(graph.action, "done")] {
                        if String.equals(graph.action, "failed") { println([graph result]); println(emitted); return; }
                        if String.equals(graph.action, "entry") { [graph advance: "entry" identity: graph.requested bytes: 0 imports: TokenBuffer.new()]; } else {
                        if String.equals(graph.action, "load") { [graph advance: "load" identity: graph.path bytes: 0 imports: TokenBuffer.new()]; } else {
                            [graph advance: "emit" identity: graph.path bytes: 0 imports: TokenBuffer.new()]; emitted = Number.add(emitted, 1);
                        } }
                    }
                    println([graph result]); println(emitted); return;
                }
                if String.equals(Config.get("mode"), "forest") {
                    let roots = TokenBuffer.new(); let rootCodec = JsonStringCodec characters: 8388608;
                    let rows = TokenCursor.new(File.read(Config.get("roots")));
                    while [graph not: [rows isEmpty]] { [roots append: [rootCodec decode: [rows next]]]; }
                    [graph configureForest: roots declarations: Number.parse(Config.get("declarations")) depth: Number.parse(Config.get("depth")) sources: Number.parse(Config.get("sources")) sourceBytes: 8388608 totalBytes: 33554432];
                }
                let chain = String.equals(Config.get("mode"), "chain");
                let generated = String.equals(Config.get("mode"), "capacity");
                if chain { generated = true; }
                if generated {
                    let imports = TokenBuffer.new(); let i = 1;
                    let target = Number.parse(Config.get("target"));
                    let bytes = Number.parse(Config.get("bytes"));
                    while Number.isPositive(Number.subtract(target, i)) {
                        [imports append: Number.toString(i)];
                        if chain { i = target; } else { i = Number.add(i, 1); }
                    }
                    [graph advance: "load" identity: "0" bytes: bytes imports: imports];
                    let emitted = 0;
                    while [graph not: String.equals(graph.action, "done")] {
                        if String.equals(graph.action, "failed") { println([graph result]); println(emitted); return; }
                        if String.equals(graph.action, "resolve") { [graph advance: "resolve" identity: graph.requested bytes: 0 imports: TokenBuffer.new()]; } else {
                        if String.equals(graph.action, "load") {
                            let children = TokenBuffer.new();
                            if chain {
                                let next = Number.add(Number.parse(graph.path), 1);
                                if Number.isPositive(Number.subtract(target, next)) { [children append: Number.toString(next)]; }
                            }
                            [graph advance: "load" identity: graph.path bytes: bytes imports: children];
                        } else {
                            [graph advance: "emit" identity: graph.path bytes: 0 imports: TokenBuffer.new()]; emitted = Number.add(emitted, 1);
                        } }
                    }
                    println([graph result]); println(emitted); return;
                }
                println([graph result]);
                let codec = JsonStringCodec characters: 8388608;
                let events = TokenCursor.new(File.read(Config.get("events")));
                while [graph not: [events isEmpty]] {
                    let stage = [events next]; let identity = [events next]; let bytes = Number.parse([events next]); let count = Number.parse([events next]);
                    let imports = TokenBuffer.new();
                    while Number.isPositive(count) { [imports append: [codec decode: [events next]]]; count = Number.subtract(count, 1); }
                    [graph advance: stage identity: identity bytes: bytes imports: imports]; println([graph result]);
                }
                [graph configure: "0" depth: 1 sources: 1 sourceBytes: 0 totalBytes: 0];
                println([graph result]);
            }"#);
            let fixture = directory.join("fixture.oox"); fs::write(&fixture, &source).unwrap();
            let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox")).unwrap().parse_program().unwrap();
            let mut runtime = Runtime::with_options(&compiler, RuntimeOptions { settings: HashMap::from([("compiler.input".into(), fixture.to_string_lossy().into_owned()), ("compiler.mode".into(), "bytecode-value".into())]), ..RuntimeOptions::default() }.for_compiler_invocation());
            let Value::String(artifact) = runtime.run_main().unwrap() else { panic!("expected artifact") };
            assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let backend = crate::imports::load_import_program(&root.join("runtime/native-c.oox")).unwrap();
            let mut vm = BytecodeVm::parse(&compiler_bytecode_summary(&backend), HashMap::new()).unwrap();
            let receiver = vm.construct_bytecode_object("NativeC", vec![]).unwrap();
            let BytecodeValue::String(c) = vm.send_bytecode_message(receiver, "lower:", vec![BytecodeValue::String(artifact.clone())]).unwrap() else { panic!("expected C") };
            assert!(!c.starts_with("compiler-error"), "{c}");
            let c_path = directory.join("fixture.c"); let binary = directory.join("fixture"); fs::write(&c_path, c).unwrap();
            let built = Command::new("cc").args(["-std=c11", "-O1", "-fsanitize=address,undefined", "-fno-sanitize-recover=all"]).arg(&c_path).arg("-o").arg(&binary).output().unwrap();
            assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
            type Event<'a> = (&'a str, &'a str, usize, Vec<String>);
            let cases: Vec<(usize, usize, Vec<Event<'_>>)> = vec![
                (128,4096,vec![("load","0",1,vec!["雪\n\0".into(),"alias".into()]),("resolve","1",0,vec![]),("load","1",1,vec![]),("emit","1",0,vec![]),("resolve","1",0,vec![]),("emit","0",0,vec![])]),
                (128,4096,vec![("load","0",0,vec!["self".into()]),("resolve","0",0,vec![]),("load","0",0,vec![])]),
                (1,4096,vec![("load","0",0,vec!["child".into()]),("resolve","1",0,vec![])]),
                (128,1,vec![("load","0",0,vec!["child".into()]),("resolve","1",0,vec![])]),
                (128,4096,vec![("emit","0",0,vec![])]),
                (128,4096,vec![("load","1",0,vec![])]),
                (128,4096,vec![("load","0",4194305,vec![])]),
                (0,4096,vec![]), (128,0,vec![]),
            ];
            for (depth, count, events) in cases {
                let mut graph = ImportGraphController::new(depth, count, 4194304, 67108864).unwrap();
                let mut reports = vec![graph.current().unwrap()]; let mut rows = Vec::new();
                for (stage, identity, bytes, imports) in events {
                    reports.push(graph.advance(stage, identity, bytes, &imports).unwrap());
                    rows.extend([stage.to_owned(), identity.to_owned(), bytes.to_string(), imports.len().to_string()]);
                    rows.extend(imports.iter().map(|value| serde_json::to_string(value).unwrap()));
                }
                reports.push(ImportGraphController::new(1,1,0,0).unwrap().current().unwrap());
                let events_path = directory.join("events"); fs::write(&events_path, rows.join("\n")).unwrap();
                let settings = HashMap::from([("mode".into(),"events".into()),("depth".into(),depth.to_string()),("sources".into(),count.to_string()),("events".into(),events_path.to_string_lossy().into_owned())]);
                let mut vm = BytecodeVm::parse(&artifact, settings).unwrap(); vm.call("main", vec![]).unwrap();
                assert_eq!(vm.output.iter().map(|text| serde_json::from_str::<JsonValue>(text).unwrap()).collect::<Vec<_>>(), reports);
                let output = Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").args(["--source","events"]).arg(&events_path).args(["--config","events","events","--config","mode","events","--config","depth",&depth.to_string(),"--config","sources",&count.to_string()]).output().unwrap();
                assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr)); assert!(output.stderr.is_empty());
                assert_eq!(String::from_utf8(output.stdout).unwrap().lines().map(|text| serde_json::from_str::<JsonValue>(text).unwrap()).collect::<Vec<_>>(), reports);
            }
            for (mode, target, bytes, action, emitted) in [("capacity",4096usize,0,"done","4096"),("capacity",4097,0,"failed","4095"),("chain",128,0,"done","128"),("chain",129,0,"failed","0"),("chain",16,4194304,"done","16"),("chain",17,4194304,"failed","0")] {
                let settings = HashMap::from([("mode".into(),mode.into()),("depth".into(),"128".into()),("sources".into(),"4096".into()),("target".into(),target.to_string()),("bytes".into(),bytes.to_string())]);
                let mut vm = BytecodeVm::parse(&artifact, settings).unwrap(); vm.call("main", vec![]).unwrap();
                let report: JsonValue = serde_json::from_str(&vm.output[0]).unwrap();
                assert_eq!(report["action"], action);
                assert_eq!(vm.output[1], emitted);
                let output = Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").args(["--source","events"]).arg(directory.join("events")).args(["--config","mode",mode,"--config","depth","128","--config","sources","4096","--config","target",&target.to_string(),"--config","bytes",&bytes.to_string()]).output().unwrap();
                assert!(output.status.success(), "target={target}: {}", String::from_utf8_lossy(&output.stderr)); assert!(output.stderr.is_empty());
                assert_eq!(String::from_utf8(output.stdout).unwrap().lines().collect::<Vec<_>>(), vm.output.iter().map(String::as_str).collect::<Vec<_>>());
            }
            let forest_cases:Vec<(usize,usize,usize,Vec<String>,Vec<Event<'_>>)> = vec![
                (3,128,1024,vec!["root\n雪".into(),"first".into(),"root\n雪".into()],vec![("entry","2",0,vec![]),("load","2",1,vec!["edge0".into()]),("resolve","0",0,vec![]),("load","0",8388608,vec![]),("emit","0",0,vec![]),("emit","2",0,vec![]),("entry","0",0,vec![]),("entry","2",0,vec![])]),
                (1,128,1024,vec!["outside".into()],vec![("entry","-1",0,vec![])]),
                (1,128,1024,vec!["root".into()],vec![("entry","0",0,vec![]),("load","0",0,vec!["outside".into()]),("resolve","-1",0,vec![])]),
                (3,128,1024,vec!["root2".into()],vec![("entry","2",0,vec![]),("load","2",0,vec!["child".into()]),("resolve","0",0,vec![]),("load","0",0,vec!["root".into()]),("resolve","2",0,vec![])]),
                (2,128,1,vec!["root0".into(),"root1".into()],vec![("entry","0",0,vec![]),("load","0",0,vec![]),("emit","0",0,vec![]),("entry","1",0,vec![])]),
                (3,1,1024,vec!["root2".into()],vec![("entry","2",0,vec![]),("load","2",0,vec!["child".into()]),("resolve","0",0,vec![])]),
                (1,128,1024,vec!["root".into()],vec![("emit","0",0,vec![])]),
                (3,128,1024,vec![],vec![]),
                (5,128,1024,(0..5).map(|i|i.to_string()).collect(), vec![("entry","0",0,vec![]),("load","0",8388608,vec![]),("emit","0",0,vec![]),("entry","1",0,vec![]),("load","1",8388608,vec![]),("emit","1",0,vec![]),("entry","2",0,vec![]),("load","2",8388608,vec![]),("emit","2",0,vec![]),("entry","3",0,vec![]),("load","3",8388608,vec![]),("emit","3",0,vec![]),("entry","4",0,vec![]),("load","4",1,vec![])]),
            ];
            for(declarations,depth,count,roots,events)in forest_cases{
                let mut graph=ImportGraphController::new_forest(&roots,declarations,depth,count,8388608,33554432).unwrap();
                let mut reports=vec![graph.current().unwrap()];let mut rows=Vec::new();
                for(stage,id,bytes,imports)in events{reports.push(graph.advance(stage,id,bytes,&imports).unwrap());rows.extend([stage.to_string(),id.to_string(),bytes.to_string(),imports.len().to_string()]);rows.extend(imports.iter().map(|s|serde_json::to_string(s).unwrap()));}
                reports.push(ImportGraphController::new(1,1,0,0).unwrap().current().unwrap());
                let events_path=directory.join("events");fs::write(&events_path,rows.join("\n")).unwrap();
                let roots_path=directory.join("roots");fs::write(&roots_path,roots.iter().map(|s|serde_json::to_string(s).unwrap()).collect::<Vec<_>>().join("\n")).unwrap();
                let settings=HashMap::from([("mode".into(),"forest".into()),("depth".into(),depth.to_string()),("sources".into(),count.to_string()),("declarations".into(),declarations.to_string()),("events".into(),events_path.to_string_lossy().into_owned()),("roots".into(),roots_path.to_string_lossy().into_owned())]);
                let mut vm=BytecodeVm::parse(&artifact,settings).unwrap();vm.call("main",vec![]).unwrap();assert_eq!(vm.output.iter().map(|s|serde_json::from_str::<JsonValue>(s).unwrap()).collect::<Vec<_>>(),reports);
                let output=Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").args(["--source","events"]).arg(&events_path).args(["--source","roots"]).arg(&roots_path).args(["--config","events","events","--config","roots","roots","--config","mode","forest","--config","depth",&depth.to_string(),"--config","sources",&count.to_string(),"--config","declarations",&declarations.to_string()]).output().unwrap();
                assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap().lines().map(|s|serde_json::from_str::<JsonValue>(s).unwrap()).collect::<Vec<_>>(),reports);
            }
            for(target,repeat,action)in[(1024usize,false,"done"),(1025,false,"failed"),(2048,true,"done")]{
                let settings=HashMap::from([("mode".into(),"forest-generated".into()),("target".into(),target.to_string()),("repeat".into(),repeat.to_string()),("depth".into(),"128".into()),("sources".into(),"1024".into())]);
                let mut vm=BytecodeVm::parse(&artifact,settings).unwrap();vm.call("main",vec![]).unwrap();assert_eq!(serde_json::from_str::<JsonValue>(&vm.output[0]).unwrap()["action"],action);assert_eq!(vm.output[1],"1024");
                let output=Command::new(&binary).env_clear().env("ASAN_OPTIONS","symbolize=0").args(["--source","events"]).arg(directory.join("events")).args(["--config","mode","forest-generated","--config","depth","128","--config","sources","1024","--config","target",&target.to_string(),"--config","repeat",if repeat{"true"}else{"false"}]).output().unwrap();
                assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));assert!(output.stderr.is_empty());assert_eq!(String::from_utf8(output.stdout).unwrap().lines().collect::<Vec<_>>(),vm.output.iter().map(String::as_str).collect::<Vec<_>>());
            }
            fs::remove_dir_all(directory).unwrap();
        }).unwrap().join().unwrap();
    }
}

impl ImportGraphController {
    pub fn new(
        depth: usize,
        sources: usize,
        source_bytes: usize,
        total_bytes: usize,
    ) -> Result<Self, String> {
        let limits = [depth, sources, source_bytes, total_bytes]
            .into_iter()
            .map(|value| {
                i64::try_from(value)
                    .map(Value::Number)
                    .map_err(|_| "invalid import graph limits".to_string())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut args = vec![Value::String("0".into())];
        args.extend(limits);
        Self::create("nativeImportGraphNew", args, total_bytes)
    }

    pub fn new_forest(
        roots: &[String],
        declarations: usize,
        depth: usize,
        sources: usize,
        source_bytes: usize,
        total_bytes: usize,
    ) -> Result<Self, String> {
        let roots = harness_value_buffer(roots.iter().map(String::as_str), MAX_TOKEN_BUFFER_BYTES)
            .map_err(|_| "invalid import graph root transport".to_string())?;
        let mut args = vec![roots];
        for limit in [declarations, depth, sources, source_bytes, total_bytes] {
            args.push(Value::Number(
                i64::try_from(limit).map_err(|_| "invalid import graph limits")?,
            ));
        }
        Self::create("nativeImportForestNew", args, total_bytes)
    }

    fn create(factory: &str, args: Vec<Value>, total_bytes: usize) -> Result<Self, String> {
        let runtime = Runtime::new(package_policy_program_for_host()?);
        let mut session = Self {
            budget: runtime.max_execution_duration,
            work_budget: runtime.max_execution_steps,
            runtime,
            receiver: Value::Unit,
            elapsed: Duration::ZERO,
            work: 0,
            remaining: total_bytes,
            poisoned: false,
        };
        session.receiver = session.invoke(factory, args)?;
        if !matches!(session.receiver, Value::Object(_)) {
            return Err("invalid import graph instance".into());
        }
        Ok(session)
    }

    fn invoke(&mut self, function: &str, args: Vec<Value>) -> Result<Value, String> {
        if self.poisoned {
            return Err("import graph policy is unavailable".into());
        }
        let Some(remaining) = self
            .budget
            .checked_sub(self.elapsed)
            .filter(|value| !value.is_zero())
        else {
            self.poisoned = true;
            return Err("import graph policy execution deadline exceeded".into());
        };
        let Some(work_remaining) = self
            .work_budget
            .checked_sub(self.work)
            .filter(|value| *value > 0)
        else {
            self.poisoned = true;
            return Err("import graph policy instruction budget exceeded".into());
        };
        // Top-level evaluator resets must not replenish graph-wide policy budgets.
        self.runtime.max_execution_duration = remaining;
        self.runtime.max_execution_steps = work_remaining;
        self.runtime.execution_started_at = Instant::now();
        let result = self.runtime.call_function(function, args);
        self.elapsed += self.runtime.execution_started_at.elapsed();
        self.work = self.work.saturating_add(self.runtime.execution_steps);
        result.map_err(|_| {
            self.poisoned = true;
            "import graph policy execution failed".to_string()
        })
    }

    fn decode(&mut self, value: Value) -> Result<JsonValue, String> {
        let result = (|| {
            let Value::String(encoded) = value else {
                return None;
            };
            if encoded.len() > MAX_TOKEN_BUFFER_BYTES {
                return None;
            }
            let report: JsonValue = serde_json::from_str(&encoded).ok()?;
            let action = report.get("action")?.as_str()?;
            let identity = report.get("identity")?.as_str()?;
            let requested = report.get("requested")?.as_str()?;
            let error = report.get("error")?.as_str()?;
            let reason = report.get("reason")?.as_str()?;
            let remaining = usize::try_from(report.get("remainingBytes")?.as_u64()?).ok()?;
            if report.get("kind")?.as_str()? != "native-import-graph-transition"
                || report.get("formatVersion")?.as_u64()? != 1
                || !matches!(
                    action,
                    "entry" | "load" | "resolve" | "emit" | "done" | "failed"
                )
                || (action == "failed") == error.is_empty()
                || (action == "failed") == reason.is_empty()
                || !matches!(
                    reason,
                    "" | "policy" | "entry-boundary" | "import-boundary" | "count"
                )
                || remaining > self.remaining
                || (!matches!(action, "entry" | "resolve") && !requested.is_empty())
                || (matches!(action, "entry" | "done") && !identity.is_empty())
                || ((!matches!(action, "done" | "failed" | "entry") || !identity.is_empty())
                    && identity.parse::<usize>().ok()?.to_string() != identity)
            {
                return None;
            }
            self.remaining = remaining;
            Some(report)
        })();
        result.ok_or_else(|| {
            self.poisoned = true;
            "invalid import graph transition".to_string()
        })
    }

    pub fn current(&mut self) -> Result<JsonValue, String> {
        let value = self.invoke("nativeImportGraphView", vec![self.receiver.clone()])?;
        self.decode(value)
    }

    pub fn advance(
        &mut self,
        stage: &str,
        identity: &str,
        bytes: usize,
        imports: &[String],
    ) -> Result<JsonValue, String> {
        let args = (|| {
            let denied = matches!(stage, "entry" | "resolve") && identity == "-1";
            if stage.len() > 16
                || (!denied && identity.parse::<usize>().ok()?.to_string() != identity)
            {
                return None;
            }
            let bytes = i64::try_from(bytes).ok()?;
            let imports =
                harness_value_buffer(imports.iter().map(String::as_str), MAX_TOKEN_BUFFER_BYTES)
                    .ok()?;
            Some(vec![
                self.receiver.clone(),
                Value::String(stage.into()),
                Value::String(identity.into()),
                Value::Number(bytes),
                imports,
            ])
        })();
        let Some(args) = args else {
            self.poisoned = true;
            return Err("invalid import graph observation transport".into());
        };
        let value = self.invoke("nativeImportGraphAdvance", args)?;
        self.decode(value)
    }
}
