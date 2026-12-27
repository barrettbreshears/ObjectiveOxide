use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

struct Server {
    child: Child,
    root: PathBuf,
    port: u16,
    digest: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Server {
    fn start() -> Self {
        Self::start_with_job_override(None)
    }

    fn start_with_job_override(route: Option<&str>) -> Self {
        Self::start_with_setup(route, |_, _| {})
    }

    fn start_with_setup(route: Option<&str>, mut before_spawn: impl FnMut(&Path, TcpListener)) -> Self {
        let mut collisions = Vec::new();
        for _ in 0..5 {
            match Self::start_attempt(route, &mut before_spawn) {
                Ok(server) => return server,
                Err(diagnostic) => collisions.push(diagnostic),
            }
        }
        panic!("compiled server exhausted bind-collision retries: {collisions:?}");
    }

    fn start_attempt(
        route: Option<&str>,
        before_spawn: &mut impl FnMut(&Path, TcpListener),
    ) -> Result<Self, String> {
        let repository = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let reservation = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = reservation.local_addr().unwrap().port();
        let bind_error = TcpListener::bind(("127.0.0.1", port)).unwrap_err();
        assert_eq!(bind_error.kind(), std::io::ErrorKind::AddrInUse);
        let collision_line = format!(
            "examples/local-llm.oox: compiled server error: failed to bind 127.0.0.1:{port}: {bind_error}"
        );
        let identity = rand::random::<u128>();
        let root = std::env::temp_dir().join(format!(
            "oxide-compiled-app-load-{}-{identity:032x}",
            std::process::id()
        ));
        let mut directory = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directory.mode(0o700);
        }
        directory.create(&root).unwrap();
        for path in [
            "examples/local-llm.oox",
            "examples/operational-routes.oox",
            "compiler/ooxc.oox",
            "runtime/host-abi-v1.manifest",
            "build/bytecode/ooxc.oox.ooxbc",
        ] {
            let output = root.join(path);
            fs::create_dir_all(output.parent().unwrap()).unwrap();
            fs::copy(repository.join(path), &output).unwrap();
        }
        if let Some(route) = route {
            let path = root.join("examples/local-llm.oox");
            let source = fs::read_to_string(&path).unwrap();
            let anchor = "let app = Api.new();";
            assert_eq!(source.matches(anchor).count(), 1);
            let source = source.replacen(
                anchor,
                &format!("{anchor}\n    [app get: {route:?} use: fixtureJobs];"),
                1,
            );
            fs::write(path, format!("{source}\nfn fixtureJobs() -> Response {{ Runtime.fail(\"bytecode API has no GET route\"); return Response.json(\"[]\"); }}\n")).unwrap();
        }
        fs::write(
            root.join("oox.pkg"),
            format!(
                r#"name "compiled-app-load"
version "0.1.0"
main "examples/local-llm.oox"
application "examples/local-llm.oox"
library "examples/operational-routes.oox"
set server.port "{port}"
set model.fetch_on_startup "embed"
set jobs.recover_on_startup "false"
set network.allowed_hosts ""
set load.target "http://127.0.0.1:{port}"
set load.paths "/health,/jobs/summary"
set load.requests "3"
"#
            ),
        )
        .unwrap();
        let admitted = Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&root)
            .env_clear()
            .arg("source-digest")
            .output()
            .unwrap();
        assert!(
            admitted.status.success(),
            "manifest preflight: {}",
            String::from_utf8_lossy(&admitted.stderr)
        );
        let digest = String::from_utf8(admitted.stdout)
            .unwrap()
            .trim()
            .to_owned();
        assert_eq!(digest.len(), 64);
        // Transfer the reservation directly. Collision tests retain it so
        // no other fixture can claim the port between close and rebind.
        before_spawn(&root, reservation);
        let child = Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&root)
            .env_clear()
            .args([
                "serve",
                "examples/local-llm.oox",
                "--compiled",
                "--skip-model-hydration",
            ])
            .stdout(fs::File::create(root.join("server.stdout")).unwrap())
            .stderr(fs::File::create(root.join("server.stderr")).unwrap())
            .stdin(Stdio::null())
            .spawn()
            .unwrap();
        let mut server = Self {
            child,
            root,
            port,
            digest,
        };
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(status) = server.child.try_wait().unwrap() {
                let diagnostic = server.diagnostics();
                // Only this child's exact OS bind collision permits retry. Compiler,
                // configuration, route and other runtime failures remain fatal.
                if !status.success() && diagnostic.lines().any(|line| line == collision_line) {
                    // Drop reaps the failed child and removes this private fixture.
                    return Err(diagnostic);
                }
                panic!("server exited: {diagnostic}");
            }
            let announced = fs::read_to_string(server.root.join("server.stdout"))
                .unwrap_or_default()
                .lines()
                .any(|line| {
                    line == format!(
                        "Objective Oxide compiled API listening on http://127.0.0.1:{port}"
                    )
                });
            if !announced {
                assert!(
                    Instant::now() < deadline,
                    "server startup deadline: {}",
                    server.diagnostics()
                );
                thread::sleep(Duration::from_millis(20));
                continue;
            }
            match server.request("/health") {
                Ok((status, body)) => {
                    assert_eq!(status, 200, "{}", server.diagnostics());
                    assert_eq!(
                        body,
                        serde_json::json!({"status":"ok","service":"objective-oxide"})
                    );
                    break;
                }
                Err(_) if Instant::now() < deadline => thread::sleep(Duration::from_millis(20)),
                Err(error) => panic!(
                    "compiled application startup failed: {error}: {}",
                    server.diagnostics()
                ),
            }
        }
        assert!(
            server
                .diagnostics()
                .contains("startup model hydration: skipped")
        );
        Ok(server)
    }

    fn diagnostics(&self) -> String {
        fs::read_to_string(self.root.join("server.stderr")).unwrap_or_default()
    }

    fn request(&self, path: &str) -> std::io::Result<(u16, serde_json::Value)> {
        let address = format!("127.0.0.1:{}", self.port).parse().unwrap();
        let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(200))?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )?;
        let mut bytes = Vec::new();
        stream.take(16385).read_to_end(&mut bytes)?;
        assert!(bytes.len() <= 16384, "oversized operational response");
        let response = String::from_utf8(bytes).unwrap();
        assert!(
            !response.contains("PRIVATE_JOB_CANARY"),
            "job state leaked in response"
        );
        let (headers, body) = response.split_once("\r\n\r\n").unwrap();
        let status = headers
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        let length: usize = headers
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.eq_ignore_ascii_case("Content-Length"))
            .unwrap()
            .1
            .trim()
            .parse()
            .unwrap();
        assert_eq!(length, body.len());
        Ok((status, serde_json::from_str(body).unwrap()))
    }

    fn load(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&self.root)
            .env_clear()
            .arg("load-test")
            .output()
            .unwrap()
    }

    fn assert_report(&self, failures: usize) {
        let report = fs::read_to_string(
            self.root
                .join("build/load/compiled-app-load-0.1.0.load.csv"),
        )
        .unwrap();
        let lines = report.lines().collect::<Vec<_>>();
        assert_eq!(lines[0], format!("package_sha256={}", self.digest));
        assert!(lines[1].starts_with("captured_unix_ms="));
        assert_eq!(lines[2], "path,request,status,bytes,elapsed_us");
        assert_eq!(lines.len(), 10);
        for (index, row) in lines[3..9].iter().enumerate() {
            let columns = row.split(',').collect::<Vec<_>>();
            assert_eq!(columns.len(), 5);
            assert_eq!(
                columns[0],
                if index < 3 {
                    "/health"
                } else {
                    "/jobs/summary"
                }
            );
            assert_eq!(columns[1], (index % 3 + 1).to_string());
            assert_eq!(
                columns[2],
                if failures > 0 && index >= 3 {
                    "500"
                } else {
                    "200"
                }
            );
        }
        assert!(lines[9].starts_with(&format!("TOTAL,6,{failures},0,")));
    }
}

#[test]
#[ignore = "requires current self-reproducing compiler artifact; verifies explicit routes cannot trigger job fallback"]
fn compiled_job_fallback_never_replaces_registered_handler_failures() {
    for route in ["/jobs", "/:path"] {
        let server = Server::start_with_job_override(Some(route));
        let directory = server.root.join("build/runtime/jobs");
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join("1.json"),
            "PRIVATE_JOB_CANARY malformed state",
        )
        .unwrap();
        let (status, body) = server.request("/jobs?limit=1").unwrap();
        assert_eq!(status, 500, "{route}: {body}");
        assert_eq!(body, serde_json::json!({"error":"internal server error"}));
        assert_eq!(server.request("/health").unwrap().0, 200);
        assert!(!server.diagnostics().contains("PRIVATE_JOB_CANARY"));
    }
}

#[test]
#[ignore = "requires current self-reproducing compiler artifact; executes actual compiled application job selection"]
fn actual_compiled_application_job_lists_preserve_order_limits_and_recovery() {
    let server = Server::start();
    let directory = server.root.join("build/runtime/jobs");
    fs::create_dir_all(&directory).unwrap();
    for (id, updated, status) in [
        (1, 0, "complete"),
        (2, i64::MAX, "running"),
        (3, i64::MAX, "complete"),
        (u64::MAX, i64::MIN, "complete"),
    ] {
        fs::write(
            directory.join(format!("{id}.json")),
            serde_json::to_vec(&serde_json::json!({
                "id": id, "name": "selection-fixture", "status": status,
                "createdAt": 0, "updatedAt": updated,
            }))
            .unwrap(),
        )
        .unwrap();
    }
    for (path, expected) in [
        ("/jobs", vec![3, 2, 1, u64::MAX]),
        ("/jobs?limit=1", vec![3]),
        ("/jobs?limit=0", vec![3, 2, 1, u64::MAX]),
        ("/jobs?status=complete&limit=2", vec![3, 1]),
        ("/jobs?status=running", vec![2]),
        ("/jobs?limit=18446744073709551615", vec![3, 2, 1, u64::MAX]),
    ] {
        let (status, body) = server.request(path).unwrap();
        assert_eq!(status, 200, "{path}: {body}");
        let ids = body
            .as_array()
            .unwrap()
            .iter()
            .map(|job| job["id"].as_u64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(ids, expected, "{path}");
    }
    assert_eq!(server.request("/jobs?status=stale").unwrap().0, 400);
    let path = directory.join("1.json");
    let original = fs::read(&path).unwrap();
    fs::write(&path, "PRIVATE_JOB_CANARY malformed state").unwrap();
    let (status, body) = server.request("/jobs").unwrap();
    assert_eq!(status, 503);
    assert_eq!(
        body,
        serde_json::json!({"error":"job registry unavailable"})
    );
    assert_eq!(server.request("/health").unwrap().0, 200);
    fs::write(&path, original).unwrap();
    assert_eq!(server.request("/jobs?limit=1").unwrap().1[0]["id"], 3);
    assert!(!server.diagnostics().contains("PRIVATE_JOB_CANARY"));
}

#[test]
#[ignore = "requires current self-reproducing compiler artifact; executes provider-free actual application load"]
fn actual_compiled_application_load_reports_storage_failure_and_recovers() {
    let server = Server::start();
    let empty =
        serde_json::json!({"total":0,"pending":0,"running":0,"complete":0,"failed":0,"canceled":0});
    assert_eq!(
        server.request("/jobs/summary").unwrap(),
        (200, empty.clone())
    );
    let success = server.load();
    assert!(
        success.status.success(),
        "{}",
        String::from_utf8_lossy(&success.stderr)
    );
    assert!(success.stderr.is_empty());
    assert!(
        String::from_utf8(success.stdout)
            .unwrap()
            .contains("6 requests, 0 failures")
    );
    server.assert_report(0);

    let jobs = server.root.join("build/runtime/jobs");
    fs::create_dir_all(&jobs).unwrap();
    let poison = jobs.join("1.json");
    fs::write(&poison, b"PRIVATE_JOB_CANARY").unwrap();
    assert_eq!(server.request("/jobs/summary").unwrap().0, 500);
    assert_eq!(server.request("/health").unwrap().0, 200);
    let failed = server.load();
    assert_eq!(failed.status.code(), Some(1));
    assert!(!String::from_utf8_lossy(&failed.stderr).contains("PRIVATE_JOB_CANARY"));
    let failed_output = String::from_utf8(failed.stdout).unwrap();
    assert!(!failed_output.contains("PRIVATE_JOB_CANARY"));
    assert!(failed_output.contains("6 requests, 3 failures"));
    server.assert_report(3);
    fs::remove_file(poison).unwrap();
    assert_eq!(server.request("/jobs/summary").unwrap(), (200, empty));
    assert_eq!(server.request("/health").unwrap().0, 200);
    let recovered = server.load();
    assert!(
        recovered.status.success(),
        "{}",
        String::from_utf8_lossy(&recovered.stderr)
    );
    server.assert_report(0);
    assert!(!server.diagnostics().contains("PRIVATE_JOB_CANARY"));
}

#[test]
#[ignore = "requires current self-reproducing compiler artifact; forces a real compiled-server bind collision"]
fn compiled_fixture_recovers_from_a_stolen_port_without_probing_the_other_listener() {
    let mut occupied = None;
    let mut roots = Vec::new();
    let server = Server::start_with_setup(None, |root, listener| {
        roots.push(root.to_owned());
        if occupied.is_none() {
            listener.set_nonblocking(true).unwrap();
            occupied = Some(listener);
        }
    });
    assert_eq!(
        roots.len(),
        2,
        "exactly one forced collision should be retried"
    );
    assert!(!roots[0].exists(), "failed fixture must be removed");
    assert_eq!(
        occupied.as_ref().unwrap().accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock,
        "fixture must not connect to an unrelated listener"
    );
    assert_eq!(server.request("/health").unwrap().0, 200);
    drop(server);
    assert!(roots.iter().all(|root| !root.exists()));
}

#[test]
#[ignore = "requires current self-reproducing compiler artifact; forces repeated compiled-server bind collisions"]
fn compiled_fixture_bind_collision_retries_are_bounded_and_cleaned_up() {
    let mut occupied = Vec::new();
    let mut roots = Vec::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Server::start_with_setup(None, |root, listener| {
            roots.push(root.to_owned());
            occupied.push(listener);
        })
    }));
    let panic = result.err().expect("persistent collision must fail");
    let message = panic.downcast_ref::<String>().unwrap();
    assert!(
        message.contains("exhausted bind-collision retries"),
        "{message}"
    );
    assert_eq!(roots.len(), 5);
    assert!(roots.iter().all(|root| !root.exists()));
}

#[test]
#[ignore = "requires compiler fixture files; deliberately rejects a corrupt compiler artifact"]
fn compiled_fixture_does_not_retry_compiler_artifact_failures() {
    let mut roots = Vec::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Server::start_with_setup(None, |root, _| {
            roots.push(root.to_owned());
            fs::write(
                root.join("build/bytecode/ooxc.oox.ooxbc"),
                "invalid compiler artifact",
            )
            .unwrap();
        })
    }));
    let panic = result.err().expect("invalid compiler artifact must fail");
    let message = panic.downcast_ref::<String>().unwrap();
    assert!(message.contains("server exited:"), "{message}");
    assert!(message.contains("compiler artifact error:"), "{message}");
    assert_eq!(roots.len(), 1, "compiler failures must never be retried");
    assert!(roots.iter().all(|root| !root.exists()));
}
