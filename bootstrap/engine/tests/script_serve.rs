use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Server {
    child: Child,
    root: PathBuf,
    port: u16,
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
        Self::start_with_peer_state(None)
    }

    fn start_with_peer_state(peer_state: Option<&[u8]>) -> Self {
        Self::start_with_media_limit(peer_state, 12 * 1024 * 1024)
    }

    fn start_with_media_limit(peer_state: Option<&[u8]>, media_limit: usize) -> Self {
        Self::start_with_setup(peer_state, media_limit, |_, _| {})
    }

    fn start_with_setup(
        peer_state: Option<&[u8]>,
        media_limit: usize,
        mut before_spawn: impl FnMut(&Path, TcpListener),
    ) -> Self {
        let mut collisions = Vec::new();
        for _ in 0..5 {
            match Self::start_attempt(peer_state, media_limit, &mut before_spawn) {
                Ok(server) => return server,
                Err(diagnostic) => collisions.push(diagnostic),
            }
        }
        panic!("script server exhausted bind-collision retries: {collisions:?}");
    }

    fn start_attempt(
        peer_state: Option<&[u8]>,
        media_limit: usize,
        before_spawn: &mut impl FnMut(&Path, TcpListener),
    ) -> Result<Self, String> {
        static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);
        let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        // Capture the platform's exact bind error while this fixture owns the port.
        // Only this error from this child's startup is eligible for a fresh fixture.
        let bind_error = TcpListener::bind(("127.0.0.1", port)).unwrap_err();
        assert_eq!(bind_error.kind(), std::io::ErrorKind::AddrInUse);
        let collision_line =
            format!("app.oox: runtime error: failed to bind 127.0.0.1:{port}: {bind_error}");
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "oxide-script-serve-{}-{stamp}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join("runtime")).unwrap();
        fs::write(
            root.join("runtime/host-abi-v1.manifest"),
            include_bytes!("../../../runtime/host-abi-v1.manifest"),
        )
        .unwrap();
        fs::write(
            root.join("app.oox"),
            format!(
                r#"
fn health(request: Request) -> Response {{ return Response.text("healthy"); }}
fn redirect(request: Request) -> Response {{ return Response.redirect([request query: "target"]); }}
fn file(request: Request) -> Response {{ return Response.file("media/private-input.bin", "application/octet-stream"); }}
fn upload(request: Request) -> Response {{ return Response.text(Media.saveBase64("dXBsb2FkZWQ=", "media/private-input.bin")); }}
fn nestedUpload(request: Request) -> Response {{ return Response.text(Media.saveBase64("dXBsb2FkZWQ=", "media/linked/private-input.bin")); }}
fn encodedUpload(request: Request) -> Response {{ return Response.text(Media.saveBase64([request query: "data"], "media/private-input.bin")); }}
fn serviceRegistry(request: Request) -> Response {{ return Response.text(Service.registry()); }}
fn servicePeers(request: Request) -> Response {{ return Response.text(Service.peers()); }}
fn serviceAdvertise(request: Request) -> Response {{ let peer = Service.advertise("repair-attempt", "127.0.0.1:1"); return Response.text([peer name]); }}
fn serviceDiscover(request: Request) -> Response {{ let peer = Service.discover("health-fixture"); return Response.text([peer name]); }}
fn serviceCheck(request: Request) -> Response {{ return Response.text(Service.check("health-fixture")); }}
fn serviceRoute(request: Request) -> Response {{ let peer = Service.route("first"); return Response.text([peer name]); }}
fn privateRead(request: Request) -> Response {{ return Response.text(Config.get("custom.credential")); }}
fn privateWrite(request: Request) -> Response {{ Config.set("custom.credential", "replacement"); return Response.text("replaced"); }}
fn missingRead(request: Request) -> Response {{ return Response.text(Config.get("custom.missing")); }}
fn missingWrite(request: Request) -> Response {{ Config.set("custom.missing", "replacement"); return Response.text("replaced"); }}
fn adminRead(request: Request) -> Response {{ return Response.text(Config.get("server.admin_token")); }}
fn adminWrite(request: Request) -> Response {{ Config.set("server.admin_token", "replacement"); return Response.text("replaced"); }}
fn policyWrite(request: Request) -> Response {{ Config.set("payment.provider_api_url", "https://replacement.invalid"); return Response.text("replaced"); }}
fn privateExplicit(request: Request) -> Response {{ return Response.text(Bytes.sha256(Bytes.fromUtf8(Secret.require("custom.credential")))); }}
fn main() {{
    let app = Api.new();
    [app get: "/health" use: health];
    [app get: "/redirect" use: redirect];
    [app get: "/file" use: file];
    [app get: "/upload" use: upload];
    [app get: "/nested-upload" use: nestedUpload];
    [app get: "/encoded-upload" use: encodedUpload];
    [app get: "/service-registry" use: serviceRegistry];
    [app get: "/service-peers" use: servicePeers];
    [app get: "/service-advertise" use: serviceAdvertise];
    [app get: "/service-discover" use: serviceDiscover];
    [app get: "/service-check" use: serviceCheck];
    [app get: "/service-route" use: serviceRoute];
    [app get: "/private-read" use: privateRead];
    [app get: "/private-write" use: privateWrite];
    [app get: "/missing-read" use: missingRead];
    [app get: "/missing-write" use: missingWrite];
    [app get: "/admin-read" use: adminRead];
    [app get: "/admin-write" use: adminWrite];
    [app get: "/policy-write" use: policyWrite];
    [app get: "/private-explicit" use: privateExplicit];
    [app listen: {port}];
}}
"#
            ),
        )
        .unwrap();
        fs::write(
            root.join("oox.pkg"),
            format!(
                r#"name "script-serve"
version "0.1.0"
main "app.oox"
source "app.oox"
profile "local"
set server.read_timeout_ms "500"
set server.write_timeout_ms "500"
set server.rate_limit_requests "1000"
secret server.admin_token "OOX_TEST_ADMIN_TOKEN"
secret custom.credential "OOX_TEST_ADMIN_TOKEN"
secret custom.missing "OOX_TEST_MISSING_CREDENTIAL"
set media.max_bytes "{media_limit}"
set load.target "http://127.0.0.1:{port}"
set load.paths "/health"
set load.requests "3"
"#
            ),
        )
        .unwrap();
        if let Some(body) = peer_state {
            let directory = root.join("build/runtime/peers");
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("6865616c74682d66697874757265.json"), body).unwrap();
        }
        // Transfer the reservation directly. Collision tests retain it so
        // no other fixture can claim the port between close and rebind.
        before_spawn(&root, listener);
        let child = Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .current_dir(&root)
            .env_clear()
            .env("OOX_TEST_ADMIN_TOKEN", "integration-admin")
            .args(["serve", "app.oox", "--skip-model-hydration"])
            .stdout(fs::File::create(root.join("server.stdout")).unwrap())
            .stderr(fs::File::create(root.join("server.stderr")).unwrap())
            .spawn()
            .unwrap();
        let mut server = Self { child, root, port };
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = server.child.try_wait().unwrap() {
                let diagnostic =
                    fs::read_to_string(server.root.join("server.stderr")).unwrap_or_default();
                if !status.success() && diagnostic.lines().any(|line| line == collision_line) {
                    // Dropping the failed fixture reaps its child and removes its private files.
                    return Err(diagnostic);
                }
                panic!("script server exited during startup: {diagnostic}");
            }
            // A different server may own the released port. Do not probe it until
            // our child has announced a successful bind through its private output.
            let announced = fs::read_to_string(server.root.join("server.stdout"))
                .unwrap_or_default()
                .lines()
                .any(|line| {
                    line == format!("Objective Oxide API listening on http://127.0.0.1:{port}")
                });
            if !announced {
                assert!(
                    Instant::now() < deadline,
                    "script server did not announce startup"
                );
                thread::sleep(Duration::from_millis(10));
                continue;
            }
            match server.request("/health") {
                Ok(response) => {
                    assert!(response.starts_with("HTTP/1.1 200 "), "{response}");
                    assert!(response.ends_with("healthy"), "{response}");
                    return Ok(server);
                }
                Err(_) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                Err(error) => panic!("script server did not become healthy: {error}"),
            }
        }
    }

    fn request(&self, path: &str) -> std::io::Result<String> {
        self.request_with_token(path, None)
    }

    fn request_with_token(&self, path: &str, token: Option<&str>) -> std::io::Result<String> {
        let mut stream = TcpStream::connect_timeout(
            &format!("127.0.0.1:{}", self.port).parse().unwrap(),
            Duration::from_millis(200),
        )?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n"
        )?;
        if let Some(token) = token {
            write!(stream, "X-Oox-Admin-Token: {token}\r\n")?;
        }
        write!(stream, "\r\n")?;
        let mut response = String::new();
        stream.take(16 * 1024).read_to_string(&mut response)?;
        Ok(response)
    }
}

#[test]
fn script_secret_bindings_refuse_config_access_and_keep_serving() {
    let server = Server::start();
    let explicit = server.request("/private-explicit").unwrap();
    assert!(explicit.starts_with("HTTP/1.1 200 "));
    assert!(explicit.ends_with(&format!("{:x}", Sha256::digest(b"integration-admin"))));
    assert!(!explicit.contains("integration-admin"));
    for path in [
        "/private-read",
        "/private-write",
        "/missing-read",
        "/missing-write",
        "/admin-read",
        "/admin-write",
        "/policy-write",
    ] {
        let response = server.request(path).unwrap();
        assert!(response.starts_with("HTTP/1.1 500 "), "{path}: {response}");
        assert!(!response.contains("integration-admin"));
        assert!(!response.contains("replacement"));
        let healthy = server.request("/health").unwrap();
        assert!(healthy.starts_with("HTTP/1.1 200 "));
        assert!(healthy.ends_with("healthy"));
        let metrics = server
            .request_with_token("/metrics", Some("integration-admin"))
            .unwrap();
        assert!(metrics.starts_with("HTTP/1.1 200 "), "{metrics}");
        assert!(!metrics.contains("integration-admin"));
        assert!(
            server
                .request_with_token("/metrics", Some("replacement"))
                .unwrap()
                .starts_with("HTTP/1.1 404 ")
        );
    }
}

#[cfg(unix)]
#[test]
fn script_media_files_refuse_oversize_and_fifo_then_recover() {
    let server = Server::start();
    fs::create_dir(server.root.join("media")).unwrap();
    let path = server.root.join("media/private-input.bin");
    fs::write(&path, vec![b'x'; 12 * 1024 * 1024 + 1]).unwrap();
    for fifo in [false, true] {
        if fifo {
            fs::remove_file(&path).unwrap();
            assert!(
                Command::new("/usr/bin/mkfifo")
                    .arg(&path)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        for (endpoint, status, body) in [
            ("/file", "500", r#"{"error":"internal server error"}"#),
            (
                "/media/private-input.bin",
                "404",
                r#"{"error":"media not found"}"#,
            ),
        ] {
            let response = server.request(endpoint).unwrap();
            assert!(
                response.starts_with(&format!("HTTP/1.1 {status} ")),
                "{}",
                &response[..response.len().min(200)]
            );
            assert!(response.ends_with(body));
            assert!(!response.contains("private-input.bin"));
        }
        assert!(server.request("/health").unwrap().ends_with("healthy"));
    }
    fs::remove_file(&path).unwrap();
    fs::write(&path, b"recovered media").unwrap();
    for endpoint in ["/file", "/media/private-input.bin"] {
        let response = server.request(endpoint).unwrap();
        assert!(response.starts_with("HTTP/1.1 200 "));
        assert!(response.ends_with("recovered media"));
    }
}

#[cfg(unix)]
#[test]
fn script_media_reads_refuse_leaf_parent_and_root_symlink_escape() {
    let server = Server::start();
    let media = server.root.join("media");
    let outside = server.root.join("outside");
    fs::create_dir(&media).unwrap();
    fs::create_dir(&outside).unwrap();
    let secret = outside.join("private-input.bin");
    let canary = "outside-media-private-canary";
    fs::write(&secret, canary).unwrap();
    std::os::unix::fs::symlink(&secret, media.join("private-input.bin")).unwrap();
    for (endpoint, status) in [("/file", "500"), ("/media/private-input.bin", "404")] {
        let response = server.request(endpoint).unwrap();
        assert!(
            response.starts_with(&format!("HTTP/1.1 {status} ")),
            "{response}"
        );
        assert!(!response.contains(canary));
        assert!(!response.contains("outside"));
    }
    fs::remove_file(media.join("private-input.bin")).unwrap();
    std::os::unix::fs::symlink(&outside, media.join("linked")).unwrap();
    let response = server.request("/media/linked/private-input.bin").unwrap();
    assert!(response.starts_with("HTTP/1.1 404 "), "{response}");
    assert!(!response.contains(canary));
    fs::remove_file(media.join("linked")).unwrap();
    fs::remove_dir(&media).unwrap();
    std::os::unix::fs::symlink("outside", &media).unwrap();
    for (endpoint, status) in [("/file", "500"), ("/media/private-input.bin", "404")] {
        let response = server.request(endpoint).unwrap();
        assert!(
            response.starts_with(&format!("HTTP/1.1 {status} ")),
            "{response}"
        );
        assert!(!response.contains(canary));
    }
    fs::remove_file(&media).unwrap();
    fs::create_dir(&media).unwrap();
    fs::write(media.join("private-input.bin"), "repaired media").unwrap();
    for endpoint in ["/file", "/media/private-input.bin"] {
        let response = server.request(endpoint).unwrap();
        assert!(response.starts_with("HTTP/1.1 200 "));
        assert!(response.ends_with("repaired media"));
    }
    assert_eq!(fs::read_to_string(secret).unwrap(), canary);
    assert!(server.request("/health").unwrap().ends_with("healthy"));
}

#[cfg(unix)]
#[test]
fn script_media_uploads_refuse_symlink_escape_without_overwriting_outside_files() {
    let server = Server::start();
    let media = server.root.join("media");
    let outside = server.root.join("outside");
    fs::create_dir(&media).unwrap();
    fs::create_dir(&outside).unwrap();
    let secret = outside.join("private-input.bin");
    let canary = "outside-upload-private-canary";
    fs::write(&secret, canary).unwrap();
    std::os::unix::fs::symlink(&secret, media.join("private-input.bin")).unwrap();
    let leaf = server.request("/upload").unwrap();
    assert_eq!(
        fs::read_to_string(&secret).unwrap(),
        canary,
        "upload overwrote a file outside media"
    );
    assert!(leaf.starts_with("HTTP/1.1 500 "), "{leaf}");
    fs::remove_file(media.join("private-input.bin")).unwrap();
    std::os::unix::fs::symlink(&outside, media.join("linked")).unwrap();
    let parent = server.request("/nested-upload").unwrap();
    assert_eq!(fs::read_to_string(&secret).unwrap(), canary);
    assert!(parent.starts_with("HTTP/1.1 500 "), "{parent}");
    fs::remove_file(media.join("linked")).unwrap();
    fs::remove_dir(&media).unwrap();
    std::os::unix::fs::symlink("outside", &media).unwrap();
    let root = server.request("/upload").unwrap();
    assert_eq!(fs::read_to_string(&secret).unwrap(), canary);
    assert!(root.starts_with("HTTP/1.1 500 "), "{root}");
    for response in [leaf, parent, root] {
        assert!(response.ends_with(r#"{"error":"internal server error"}"#));
        assert!(!response.contains(canary));
        assert!(!response.contains("private-input.bin"));
    }
    fs::remove_file(&media).unwrap();
    for (endpoint, relative) in [
        ("/upload", "private-input.bin"),
        ("/nested-upload", "linked/private-input.bin"),
    ] {
        assert!(
            server
                .request(endpoint)
                .unwrap()
                .starts_with("HTTP/1.1 200 ")
        );
        assert_eq!(fs::read(media.join(relative)).unwrap(), b"uploaded");
        assert!(
            server
                .request(&format!("/media/{relative}"))
                .unwrap()
                .ends_with("uploaded")
        );
    }
    fs::write(
        media.join(".oox-upload-fixture.tmp"),
        b"private staging canary",
    )
    .unwrap();
    let staging = server.root.join("build/runtime/media-publication");
    assert_eq!(fs::read_dir(&staging).unwrap().count(), 0);
    fs::write(
        staging.join(".oox-upload-fixture.tmp"),
        b"private staging canary",
    )
    .unwrap();
    for (path, status) in [
        (
            "/build/runtime/media-publication/.oox-upload-fixture.tmp",
            "404",
        ),
        (
            "/media/../build/runtime/media-publication/.oox-upload-fixture.tmp",
            "403",
        ),
    ] {
        let response = server.request(path).unwrap();
        assert!(
            response.starts_with(&format!("HTTP/1.1 {status} ")),
            "{response}"
        );
        assert!(!response.contains("private staging canary"));
    }
    for path in [
        "/media/.oox-upload-fixture.tmp",
        "/media/.OOX-UPLOAD-fixture.tmp",
    ] {
        let response = server.request(path).unwrap();
        assert!(response.starts_with("HTTP/1.1 403 "), "{response}");
        assert!(!response.contains("private staging canary"));
    }
    assert!(server.request("/health").unwrap().ends_with("healthy"));
}

#[test]
fn script_media_upload_decoder_refuses_malformed_and_oversize_before_publication() {
    let server = Server::start_with_media_limit(None, 2);
    fs::create_dir(server.root.join("media")).unwrap();
    let path = server.root.join("media/private-input.bin");
    fs::write(&path, b"kept").unwrap();
    for encoded in [
        "Zg==ignored",
        "Zg===",
        "Zh==",
        "AA=A",
        "A",
        "data:text/plain;base64,ignored,YWI=",
        "YWJj",
    ] {
        let response = server
            .request(&format!("/encoded-upload?data={}", query_encode(encoded)))
            .unwrap();
        assert_eq!(
            fs::read(&path).unwrap(),
            b"kept",
            "decoder published refused input {encoded:?}"
        );
        assert!(
            response.starts_with("HTTP/1.1 500 "),
            "{encoded:?}: {response}"
        );
        assert!(response.ends_with(r#"{"error":"internal server error"}"#));
        assert!(
            !server.root.join("build/runtime/media-publication").exists(),
            "refused input reached publication"
        );
    }
    for encoded in ["YWI=", "YWI", "Y W\tI=\n", "data:text/plain;base64,YWI="] {
        let response = server
            .request(&format!("/encoded-upload?data={}", query_encode(encoded)))
            .unwrap();
        assert!(
            response.starts_with("HTTP/1.1 200 "),
            "{encoded:?}: {response}"
        );
        assert_eq!(fs::read(&path).unwrap(), b"ab");
    }
    assert!(server.request("/health").unwrap().ends_with("healthy"));
}

fn query_encode(text: &str) -> String {
    text.bytes().map(|byte| format!("%{byte:02X}")).collect()
}

#[test]
fn script_job_endpoints_redact_store_failures_and_preserve_missing_ids() {
    let server = Server::start();
    let missing = server.request("/jobs/2").unwrap();
    assert!(missing.starts_with("HTTP/1.1 404 "), "{missing}");
    let directory = server.root.join("build/runtime/jobs");
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("1.json");
    fs::write(
        &path,
        br#"{"id":1,"name":"visible-job","status":"running"}"#,
    )
    .unwrap();
    assert!(
        server
            .request("/jobs/1")
            .unwrap()
            .starts_with("HTTP/1.1 200 ")
    );
    let malformed = b"private-job-state-marker: malformed JSON";
    fs::write(&path, malformed).unwrap();
    let endpoints = [
        "/jobs",
        "/jobs?status=running",
        "/jobs/summary",
        "/jobs/1",
        "/jobs/1/events",
    ];
    for endpoint in endpoints {
        let response = server.request(endpoint).unwrap();
        assert!(
            response.starts_with("HTTP/1.1 503 "),
            "{endpoint}: {response}"
        );
        assert!(
            response.ends_with(r#"{"error":"job registry unavailable"}"#),
            "{response}"
        );
        for private in [
            "private-job-state-marker",
            "build/runtime/jobs",
            "invalid job state",
            "visible-job",
        ] {
            assert!(!response.contains(private), "{response}");
        }
    }
    assert_eq!(fs::read(&path).unwrap(), malformed);
    assert!(server.request("/health").unwrap().ends_with("healthy"));
    fs::write(
        &path,
        br#"{"id":1,"name":"repaired-job","status":"complete"}"#,
    )
    .unwrap();
    for endpoint in endpoints {
        let response = server.request(endpoint).unwrap();
        assert!(
            response.starts_with("HTTP/1.1 200 "),
            "{endpoint}: {response}"
        );
    }
    let backup = server.root.join("jobs-http-backup");
    fs::rename(&directory, &backup).unwrap();
    fs::write(&directory, b"private-root-marker").unwrap();
    for endpoint in endpoints {
        let response = server.request(endpoint).unwrap();
        assert!(
            response.starts_with("HTTP/1.1 503 "),
            "{endpoint}: {response}"
        );
        assert!(
            response.ends_with(r#"{"error":"job registry unavailable"}"#),
            "{response}"
        );
    }
    assert_eq!(fs::read(&directory).unwrap(), b"private-root-marker");
    fs::remove_file(&directory).unwrap();
    fs::rename(backup, directory).unwrap();
    assert!(
        server
            .request("/jobs/2")
            .unwrap()
            .starts_with("HTTP/1.1 404 ")
    );
    assert!(
        server
            .request("/jobs?status=invalid")
            .unwrap()
            .starts_with("HTTP/1.1 400 ")
    );
    assert!(
        server
            .request("/jobs/not-an-id")
            .unwrap()
            .starts_with("HTTP/1.1 400 ")
    );
    assert!(server.request("/jobs/1").unwrap().contains("repaired-job"));
    fs::remove_file(path).unwrap();
    let cached = server.request("/jobs/1").unwrap();
    assert!(cached.starts_with("HTTP/1.1 200 "), "{cached}");
    assert!(cached.contains("repaired-job"), "{cached}");
    let missing_events = server.request("/jobs/2/events").unwrap();
    assert!(
        missing_events.starts_with("HTTP/1.1 200 "),
        "{missing_events}"
    );
    assert!(
        missing_events.contains("unknown job `2`"),
        "{missing_events}"
    );
    assert!(
        server
            .request("/jobs/not-an-id/events")
            .unwrap()
            .starts_with("HTTP/1.1 400 ")
    );
}

#[test]
fn script_peer_registry_startup_failure_is_visible_and_repairable() {
    let malformed = b"private-startup-peer-marker: invalid JSON";
    let server = Server::start_with_peer_state(Some(malformed));
    let directory = server.root.join("build/runtime/peers");
    let path = directory.join("6865616c74682d66697874757265.json");
    for endpoint in ["/peers", "/peers/health"] {
        let response = server
            .request_with_token(endpoint, Some("integration-admin"))
            .unwrap();
        assert!(
            response.starts_with("HTTP/1.1 503 "),
            "{endpoint}: {response}"
        );
        assert!(
            response.ends_with(r#"{"error":"peer registry unavailable"}"#),
            "{response}"
        );
        assert!(
            !response.contains("private-startup-peer-marker"),
            "{response}"
        );
        assert!(
            !response.contains(&server.root.to_string_lossy().to_string()),
            "{response}"
        );
        assert!(
            server
                .request(endpoint)
                .unwrap()
                .starts_with("HTTP/1.1 404 ")
        );
    }
    let operations = [
        "/service-registry",
        "/service-peers",
        "/service-advertise",
        "/service-discover",
        "/service-check",
        "/service-route",
    ];
    for endpoint in operations {
        let response = server.request(endpoint).unwrap();
        assert!(
            response.starts_with("HTTP/1.1 500 "),
            "{endpoint}: {response}"
        );
        assert!(
            !response.contains("private-startup-peer-marker"),
            "{response}"
        );
    }
    assert_eq!(fs::read(&path).unwrap(), malformed);
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
    assert!(server.request("/health").unwrap().ends_with("healthy"));
    fs::write(
        &path,
        br#"{"name":"health-fixture","address":"127.0.0.1:1"}"#,
    )
    .unwrap();
    let repaired = server.request("/service-registry").unwrap();
    assert!(repaired.starts_with("HTTP/1.1 200 "), "{repaired}");
    assert!(repaired.contains("health-fixture"), "{repaired}");
    for endpoint in operations {
        let response = server.request(endpoint).unwrap();
        assert!(
            response.starts_with("HTTP/1.1 200 "),
            "{endpoint}: {response}"
        );
    }
    for endpoint in ["/peers", "/peers/health"] {
        let response = server
            .request_with_token(endpoint, Some("integration-admin"))
            .unwrap();
        assert!(
            response.starts_with("HTTP/1.1 200 "),
            "{endpoint}: {response}"
        );
        assert!(response.contains("health-fixture"), "{response}");
    }
}

#[test]
fn script_peer_health_refuses_failed_publication_and_invalidates_cached_health() {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let body = serde_json::json!({
        "name": "health-fixture", "address": "127.0.0.1:1", "healthy": true,
        "lastStatus": 200, "lastHealthAt": now, "createdAt": now, "updatedAt": now
    })
    .to_string();
    let server = Server::start_with_peer_state(Some(body.as_bytes()));
    let request = |path| {
        server
            .request_with_token(path, Some("integration-admin"))
            .unwrap()
    };
    let initial = request("/peers");
    assert!(initial.starts_with("HTTP/1.1 200 "), "{initial}");
    assert!(initial.contains(r#""healthy":true"#), "{initial}");
    let path = server
        .root
        .join("build/runtime/peers/6865616c74682d66697874757265.json");
    let backup = server.root.join("peer-backup.json");
    fs::rename(&path, &backup).unwrap();
    fs::create_dir(&path).unwrap();
    let failed = request("/peers/health");
    assert!(failed.starts_with("HTTP/1.1 503 "), "{failed}");
    assert!(
        failed.ends_with(r#"{"error":"peer health refresh unavailable"}"#),
        "{failed}"
    );
    assert!(!failed.contains("health-fixture"), "{failed}");
    assert!(!failed.contains("127.0.0.1"), "{failed}");
    assert!(path.is_dir());
    assert_eq!(fs::read(&backup).unwrap(), body.as_bytes());
    let invalidated = request("/peers");
    assert!(invalidated.contains(r#""healthy":false"#), "{invalidated}");
    assert!(
        server
            .request("/peers/health")
            .unwrap()
            .starts_with("HTTP/1.1 404 ")
    );
    assert!(server.request("/health").unwrap().ends_with("healthy"));
    fs::remove_dir(&path).unwrap();
    fs::rename(backup, &path).unwrap();
    let recovered = request("/peers/health");
    assert!(recovered.starts_with("HTTP/1.1 200 "), "{recovered}");
    assert!(recovered.contains("health-fixture"), "{recovered}");
    let persisted: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(persisted["lastHealthAt"].as_i64().unwrap() >= now);
    assert!(request("/peers").ends_with(recovered.split("\r\n\r\n").nth(1).unwrap()));
}

#[test]
fn script_metrics_refuses_unavailable_job_state_and_recovers() {
    let server = Server::start();
    let metrics = || {
        server
            .request_with_token("/metrics", Some("integration-admin"))
            .unwrap()
    };
    let healthy = metrics();
    assert!(healthy.starts_with("HTTP/1.1 200 "), "{healthy}");
    assert!(
        healthy.contains("objective_oxide_jobs_active 0\n"),
        "{healthy}"
    );
    let jobs = server.root.join("build/runtime/jobs");
    fs::create_dir_all(&jobs).unwrap();
    let path = jobs.join("1.json");
    let malformed = br#"{"id":1,"name":"private-health-marker""#;
    fs::write(&path, malformed).unwrap();
    let unavailable = metrics();
    assert!(unavailable.starts_with("HTTP/1.1 503 "), "{unavailable}");
    assert!(
        unavailable
            .to_ascii_lowercase()
            .contains("content-type: application/json"),
        "{unavailable}"
    );
    assert!(
        unavailable.ends_with(r#"{"error":"job registry unavailable"}"#),
        "{unavailable}"
    );
    assert!(
        !unavailable.contains("objective_oxide_jobs_active"),
        "{unavailable}"
    );
    assert!(
        !unavailable.contains("private-health-marker"),
        "{unavailable}"
    );
    assert!(
        !unavailable.contains(&server.root.to_string_lossy().to_string()),
        "{unavailable}"
    );
    assert_eq!(fs::read(&path).unwrap(), malformed);
    assert!(
        server
            .request("/metrics")
            .unwrap()
            .starts_with("HTTP/1.1 404 ")
    );
    assert!(
        server
            .request_with_token("/metrics", Some("wrong-token"))
            .unwrap()
            .starts_with("HTTP/1.1 404 ")
    );
    assert!(server.request("/health").unwrap().ends_with("healthy"));
    fs::write(&path, br#"{"id":1,"name":"active","status":"running"}"#).unwrap();
    let recovered = metrics();
    assert!(recovered.starts_with("HTTP/1.1 200 "), "{recovered}");
    assert!(
        recovered.contains("objective_oxide_jobs_active 1\n"),
        "{recovered}"
    );
    fs::remove_file(&path).unwrap();
    let empty = metrics();
    assert!(empty.starts_with("HTTP/1.1 200 "), "{empty}");
    assert!(empty.contains("objective_oxide_jobs_active 0\n"), "{empty}");
    let backup = server.root.join("jobs-backup");
    fs::rename(&jobs, &backup).unwrap();
    fs::write(&jobs, b"private-root-marker").unwrap();
    let invalid_root = metrics();
    assert!(invalid_root.starts_with("HTTP/1.1 503 "), "{invalid_root}");
    assert!(
        invalid_root.ends_with(r#"{"error":"job registry unavailable"}"#),
        "{invalid_root}"
    );
    assert!(
        !invalid_root.contains("objective_oxide_jobs_active"),
        "{invalid_root}"
    );
    assert!(
        !invalid_root.contains("private-root-marker"),
        "{invalid_root}"
    );
    assert_eq!(fs::read(&jobs).unwrap(), b"private-root-marker");
    fs::remove_file(&jobs).unwrap();
    fs::rename(backup, jobs).unwrap();
    let repaired = metrics();
    assert!(repaired.starts_with("HTTP/1.1 200 "), "{repaired}");
    assert!(
        repaired.contains("objective_oxide_jobs_active 0\n"),
        "{repaired}"
    );
}

#[test]
fn script_serve_contains_unsafe_redirects_and_keeps_serving() {
    let server = Server::start();
    let mut rejected = vec![
        "/\\outside.example/path".to_string(),
        "/\t//outside.example/path".into(),
        "//outside.example/path".into(),
    ];
    rejected.extend(
        (0u8..32)
            .chain(std::iter::once(127))
            .map(|point| format!("/safe{}path", char::from(point))),
    );
    for target in rejected {
        let response = server
            .request(&format!("/redirect?target={}", query_encode(&target)))
            .unwrap();
        assert!(
            response.starts_with("HTTP/1.1 500 "),
            "{target:?}: {response}"
        );
        assert!(
            !response.to_ascii_lowercase().contains("\r\nlocation:"),
            "{response}"
        );
        assert!(
            !response.contains("outside.example"),
            "target leaked into response: {response}"
        );
        assert!(server.request("/health").unwrap().ends_with("healthy"));
    }
    for target in ["/", "/local?q=one#section", "/%5Coutside", "/%09/local"] {
        let response = server
            .request(&format!("/redirect?target={}", query_encode(target)))
            .unwrap();
        assert!(response.starts_with("HTTP/1.1 303 "), "{response}");
        assert!(
            response.contains(&format!("\r\nLocation: {target}\r\n")),
            "{response}"
        );
    }
}

#[test]
fn load_command_records_real_script_server_requests() {
    let server = Server::start();
    let result = Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
        .current_dir(&server.root)
        .env_clear()
        .arg("load-test")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report =
        fs::read_to_string(server.root.join("build/load/script-serve-0.1.0.load.csv")).unwrap();
    let rows: Vec<_> = report.lines().collect();
    assert_eq!(rows.len(), 7, "{report}");
    let digest = rows[0].strip_prefix("package_sha256=").unwrap();
    assert_eq!(digest.len(), 64);
    assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert!(
        rows[1]
            .strip_prefix("captured_unix_ms=")
            .unwrap()
            .parse::<u128>()
            .unwrap()
            > 0
    );
    assert_eq!(rows[2], "path,request,status,bytes,elapsed_us");
    let mut elapsed = 0u128;
    for (index, row) in rows[3..6].iter().enumerate() {
        let columns: Vec<_> = row.split(',').collect();
        assert_eq!(
            &columns[..4],
            &["/health", &(index + 1).to_string(), "200", "7"]
        );
        elapsed += columns[4].parse::<u128>().unwrap();
    }
    assert_eq!(rows[6], format!("TOTAL,3,0,0,{elapsed}"));
    assert!(server.request("/health").unwrap().ends_with("healthy"));
}

#[test]
fn load_command_refuses_success_when_script_handler_fails() {
    let server = Server::start();
    let manifest = fs::read_to_string(server.root.join("oox.pkg")).unwrap();
    fs::write(
        server.root.join("oox.pkg"),
        manifest.replace("set load.paths \"/health\"", "set load.paths \"/redirect\""),
    )
    .unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
        .current_dir(&server.root)
        .env_clear()
        .arg("load-test")
        .output()
        .unwrap();
    assert!(
        !result.status.success(),
        "failed handlers were reported successful"
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("3 requests, 3 failures"));
    let report =
        fs::read_to_string(server.root.join("build/load/script-serve-0.1.0.load.csv")).unwrap();
    let rows: Vec<_> = report.lines().collect();
    assert_eq!(rows.len(), 7, "{report}");
    for (index, row) in rows[3..6].iter().enumerate() {
        assert!(
            row.starts_with(&format!("/redirect,{},500,", index + 1)),
            "{report}"
        );
    }
    assert!(rows[6].starts_with("TOTAL,3,3,0,"), "{report}");
    assert!(server.request("/health").unwrap().ends_with("healthy"));
}

#[test]
fn script_fixture_recovers_from_a_stolen_port_without_probing_the_other_listener() {
    let mut occupied = None;
    let mut roots = Vec::new();
    let server = Server::start_with_setup(None, 1024, |root, listener| {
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
    assert!(server.request("/health").unwrap().ends_with("healthy"));
    drop(server);
    assert!(roots.iter().all(|root| !root.exists()));
}

#[test]
fn script_fixture_bind_collision_retries_are_bounded_and_cleaned_up() {
    let mut occupied = Vec::new();
    let mut roots = Vec::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Server::start_with_setup(None, 1024, |root, listener| {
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
fn script_fixture_does_not_retry_other_startup_failures() {
    let mut roots = Vec::new();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Server::start_with_setup(None, 1024, |root, _| {
            roots.push(root.to_owned());
            fs::write(
                root.join("app.oox"),
                "fn main() { Runtime.fail(\"fixture startup failure\"); }",
            )
            .unwrap();
        })
    }));
    let panic = result.err().expect("genuine startup failure must fail");
    let message = panic.downcast_ref::<String>().unwrap();
    assert!(
        message.contains("script server exited during startup"),
        "{message}"
    );
    assert!(message.contains("fixture startup failure"), "{message}");
    assert_eq!(roots.len(), 1, "non-bind failures must never be retried");
    assert!(roots.iter().all(|root| !root.exists()));
}
