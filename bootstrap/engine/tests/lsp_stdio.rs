use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

struct Host(Child);
impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn structured_requests_refuse_ambiguous_or_malformed_updates_without_losing_state() {
    let mut host = Host(
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .env_clear()
            .args(["lsp", "--stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut input = host.0.stdin.take().unwrap();
    let stdout = host.0.stdout.take().unwrap();
    let (send, receive) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let mut request = |line: &str| -> serde_json::Value {
        writeln!(input, "{line}").unwrap();
        input.flush().unwrap();
        let line = receive
            .recv_timeout(Duration::from_secs(5))
            .expect("structured editor request blocked")
            .unwrap();
        serde_json::from_str(&line).unwrap()
    };
    assert_eq!(
        request(r#"{"id":"open","method":"didOpen","path":"memory.oox","source":"fn main() {}"}"#)
            ["ok"],
        true
    );
    let nested = request(
        r#"{"extra":{"method":"didClose","path":"memory.oox"},"id":"nested","method":"diagnostics","path":"memory.oox"}"#,
    );
    assert_eq!(nested["id"], "nested");
    assert_eq!(nested["diagnostics"], serde_json::json!([]));
    for path in ["a".repeat(4096), "\u{00e9}".repeat(2048)] {
        assert_eq!(request(&serde_json::json!({"id":"exact","method":"didOpen","path":path,"source":"fn main() {}"}).to_string())["ok"], true);
        let oversized = format!("{path}x");
        for method in ["didOpen", "didChange", "didClose", "diagnostics"] {
            let response = request(&serde_json::json!({"id":"oversized","method":method,"path":oversized,"source":"not admitted"}).to_string());
            assert_eq!(response["ok"], false);
            assert!(response["id"].is_null());
            assert_eq!(response["error"], "editor path exceeds 4096 byte limit");
        }
        let recovered = request(
            &serde_json::json!({"id":"path-recover","method":"diagnostics","path":path})
                .to_string(),
        );
        assert_eq!(recovered["ok"], true);
        assert_eq!(recovered["diagnostics"], serde_json::json!([]));
        assert_eq!(
            request(&serde_json::json!({"method":"didClose","path":path}).to_string())["ok"],
            true
        );
    }
    for invalid in [
        r#"{"id":"bad","method":"didClose","path":"memory.oox""#,
        r#"{"id":"bad","method":"didClose","path":"memory.oox"} trailing"#,
        r#"[{"id":"bad","method":"didClose","path":"memory.oox"}]"#,
        r#"{"id":"bad","method":"didClose","method":"didClose","path":"memory.oox"}"#,
        r#"{"id":"bad","method":"didClose","m\u0065thod":"didClose","path":"memory.oox"}"#,
        r#"{"id":"bad","method":"didClose","path":"memory.oox","extra":{"a":1,"a":2}}"#,
        r#"{"id":"bad","method":"didChange","path":"memory.oox","source":"\q"}"#,
        r#"{"id":"bad","method":"didChange","path":"memory.oox","source":null,"text":"X","startLine":1,"startColumn":1,"endLine":1,"endColumn":1}"#,
        r#"{"id":"bad","method":"didChange","path":"memory.oox","text":"X","startLine":1.5,"startColumn":1,"endLine":1,"endColumn":1}"#,
        r#"{"id":"bad","method":"didChange","path":"memory.oox","text":"X","startLine":1e0,"startColumn":1,"endLine":1,"endColumn":1}"#,
        r#"{"id":"bad","method":"didClose","path":"memory.oox","source":{"DO_NOT_ECHO_MARKER":true}}"#,
    ] {
        let response = request(invalid);
        assert_eq!(response["ok"], false, "accepted {invalid}");
        assert!(response["id"].is_null());
        assert!(!response.to_string().contains("DO_NOT_ECHO_MARKER"));
        let recovered = request(r#"{"id":"recover","method":"diagnostics","path":"memory.oox"}"#);
        assert_eq!(recovered["ok"], true, "{recovered}");
        assert_eq!(recovered["diagnostics"], serde_json::json!([]));
    }
    assert_eq!(
        request(
            r#"{"id":"unicode","method":"didChange","path":"\u006demory.oox","source":"fn main() { println(\"\u00e9\uD83D\uDE00\"); }"}"#
        )["ok"],
        true
    );
    let formatted = request(r#"{"id":"formatted","method":"formatting","path":"memory.oox"}"#);
    assert_eq!(formatted["ok"], true);
    assert!(formatted["text"]
        .as_str()
        .unwrap()
        .contains("\u{00e9}\u{1f600}"));
    let controls = (0u8..32).map(char::from).collect::<String>() + "\"\\\u{00e9}\u{1f600}";
    let response = request(&serde_json::json!({"id":controls,"method":controls}).to_string());
    assert_eq!(response["id"], controls);
    assert_eq!(response["ok"], false);
    assert!(response["error"].as_str().unwrap().contains(&controls));
    drop(request);
    drop(input);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = host.0.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(
            Instant::now() < deadline,
            "editor did not exit after structured requests"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    reader.join().unwrap();
    assert!(receive.try_recv().is_err());
}

#[cfg(unix)]
#[test]
fn workspace_queries_fail_closed_for_disk_or_manifest_errors_and_recover() {
    use std::fs;
    use std::os::unix::ffi::OsStrExt;
    struct Root(std::path::PathBuf);
    impl Drop for Root {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let root = Root(std::env::temp_dir().join(format!(
        "oxide-editor-workspace-{}-{:032x}",
        std::process::id(),
        rand::random::<u128>()
    )));
    fs::create_dir(&root.0).unwrap();
    let manifest =
        "name \"fixture\"\nmain \"app.oox\"\napplication \"app.oox\"\nsource \"bad.oox\"\n";
    fs::write(root.0.join("oox.pkg"), manifest).unwrap();
    fs::write(root.0.join("app.oox"), "fn main() {}\n").unwrap();
    let path = root.0.join("bad.oox");
    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    let mut host = Host(
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .env_clear()
            .current_dir(&root.0)
            .args(["lsp", "--stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut input = host.0.stdin.take().unwrap();
    let stdout = host.0.stdout.take().unwrap();
    let (send, receive) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let mut request = |value: serde_json::Value| -> serde_json::Value {
        writeln!(input, "{value}").unwrap();
        input.flush().unwrap();
        let line = receive
            .recv_timeout(Duration::from_secs(5))
            .expect("workspace query blocked")
            .unwrap();
        serde_json::from_str(&line).unwrap()
    };
    let scan = |method: &str| serde_json::json!({"id":method,"method":method,"source":"helper","line":1,"column":1});
    for method in ["workspaceDiagnostics", "workspaceSymbols", "definition"] {
        let response = request(scan(method));
        assert_eq!(response["ok"], false, "{response}");
    }
    assert_eq!(
        request(serde_json::json!({"method":"didOpen","path":"bad.oox","source":"fn helper() {}"}))
            ["ok"],
        true
    );
    for method in ["workspaceDiagnostics", "workspaceSymbols", "definition"] {
        assert_eq!(request(scan(method))["ok"], true);
    }
    request(serde_json::json!({"method":"didClose","path":"bad.oox"}));
    assert_eq!(request(scan("workspaceDiagnostics"))["ok"], false);
    fs::remove_file(&path).unwrap();
    for kind in ["missing", "utf8", "oversized", "manifest"] {
        match kind {
            "missing" => {}
            "utf8" => fs::write(&path, [0xff]).unwrap(),
            "oversized" => fs::File::create(&path)
                .unwrap()
                .set_len(2 * 1024 * 1024 + 1)
                .unwrap(),
            "manifest" => {
                fs::write(&path, "fn helper() {}\n").unwrap();
                fs::write(root.0.join("oox.pkg"), "unknown \"directive\"\n").unwrap();
            }
            _ => unreachable!(),
        }
        for method in ["workspaceDiagnostics", "workspaceSymbols", "definition"] {
            let response = request(scan(method));
            assert_eq!(response["ok"], false, "{kind}/{method}: {response}");
        }
        fs::write(root.0.join("oox.pkg"), manifest).unwrap();
        fs::write(&path, "fn helper() {}\n").unwrap();
        for method in ["workspaceDiagnostics", "workspaceSymbols", "definition"] {
            assert_eq!(request(scan(method))["ok"], true);
        }
    }
    fs::remove_file(root.0.join("oox.pkg")).unwrap();
    assert_eq!(request(scan("workspaceDiagnostics"))["ok"], true);
    drop(request);
    drop(input);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = host.0.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(
            Instant::now() < deadline,
            "editor did not exit after workspace recovery"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    reader.join().unwrap();
    assert!(receive.try_recv().is_err());
}

#[cfg(unix)]
#[test]
fn source_queries_refuse_oversize_invalid_utf8_and_fifo_then_recover() {
    use std::fs;
    use std::os::unix::ffi::OsStrExt;
    struct Root(std::path::PathBuf);
    impl Drop for Root {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let root = Root(std::env::temp_dir().join(format!(
        "oxide-editor-query-{}-{:032x}",
        std::process::id(),
        rand::random::<u128>()
    )));
    fs::create_dir(&root.0).unwrap();
    let large = root.0.join("large.oox");
    fs::File::create(&large)
        .unwrap()
        .set_len(2 * 1024 * 1024 + 1)
        .unwrap();
    let invalid = root.0.join("invalid.oox");
    fs::write(&invalid, [0xff]).unwrap();
    let fifo = root.0.join("fifo.oox");
    let name = std::ffi::CString::new(fifo.as_os_str().as_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    let small = root.0.join("small.oox");
    fs::write(&small, "fn main() {}\n").unwrap();
    let requests = [
        serde_json::json!({"id":"open","method":"didOpen","path":"open.oox","source":"fn main() {}"}),
        serde_json::json!({"id":"large-inline","method":"diagnostics","path":"open.oox","source":"x".repeat(2 * 1024 * 1024 + 1)}),
        serde_json::json!({"id":"large-file","method":"diagnostics","path":large}),
        serde_json::json!({"id":"bad-utf8","method":"diagnostics","path":invalid}),
        serde_json::json!({"id":"fifo","method":"diagnostics","path":fifo}),
        serde_json::json!({"id":"recover","method":"diagnostics","path":"open.oox"}),
        serde_json::json!({"id":"small","method":"diagnostics","path":small}),
    ];
    let input = requests
        .iter()
        .map(|request| request.to_string() + "\n")
        .collect::<String>();
    let mut host = Host(
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .env_clear()
            .args(["lsp", "--stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut stdin = host.0.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let stdout = host.0.stdout.take().unwrap();
    let (send, receive) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    for (id, ok) in [
        ("open", true),
        ("large-inline", false),
        ("large-file", false),
        ("bad-utf8", false),
        ("fifo", false),
        ("recover", true),
        ("small", true),
    ] {
        let line = receive
            .recv_timeout(Duration::from_secs(5))
            .expect("editor source query blocked")
            .unwrap();
        let response: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(response["id"], id);
        assert_eq!(response["ok"], ok, "{response}");
        if !ok {
            assert!(response["error"].is_string());
        }
    }
    writer.join().unwrap().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = host.0.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(
            Instant::now() < deadline,
            "editor did not exit after source refusals"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    reader.join().unwrap();
    assert!(receive.try_recv().is_err());
    assert_eq!(fs::metadata(large).unwrap().len(), 2 * 1024 * 1024 + 1);
    assert_eq!(fs::read(invalid).unwrap(), [0xff]);
    assert_eq!(fs::read_to_string(small).unwrap(), "fn main() {}\n");
}

#[test]
fn stdio_replies_before_eof_and_recovers_after_refused_frames() {
    let mut host = Host(
        Command::new(env!("CARGO_BIN_EXE_objective-oxide"))
            .env_clear()
            .args(["lsp", "--stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut input = host.0.stdin.take().unwrap();
    let output = host.0.stdout.take().unwrap();
    let (send, receive) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(output).lines() {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let reply = || -> serde_json::Value {
        let line = receive
            .recv_timeout(Duration::from_secs(5))
            .expect("editor did not respond while stdin remained open")
            .unwrap();
        serde_json::from_str(&line).unwrap()
    };
    input.write_all(b"{\"id\":\"open\",\"method\":\"didOpen\",\"path\":\"session.oox\",\"source\":\"fn main() {}\"}\n").unwrap();
    input.flush().unwrap();
    let opened = reply();
    assert_eq!(opened["id"], "open");
    assert_eq!(opened["ok"], true);

    let writer = std::thread::spawn(move || {
        let frame = vec![b'x'; 16 * 1024 * 1024 + 1];
        input.write_all(&frame).unwrap();
        input
            .write_all(
                b"\n\xff\n{\"id\":\"recover\",\"method\":\"diagnostics\",\"path\":\"session.oox\"}",
            )
            .unwrap();
        // The final unterminated request must be processed when the pipe closes.
    });
    let oversized = reply();
    assert!(oversized["id"].is_null());
    assert_eq!(oversized["ok"], false);
    assert!(oversized
        .to_string()
        .contains("16777216 byte editor frame limit"));
    let invalid = reply();
    assert_eq!(invalid["ok"], false);
    assert!(invalid.to_string().contains("UTF-8"));
    let recovered = reply();
    assert_eq!(recovered["id"], "recover");
    assert_eq!(recovered["ok"], true);
    assert_eq!(recovered["diagnostics"], serde_json::json!([]));
    writer.join().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = host.0.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(Instant::now() < deadline, "editor did not exit after EOF");
        std::thread::sleep(Duration::from_millis(10));
    }
    reader.join().unwrap();
    assert!(receive.try_recv().is_err());
}
