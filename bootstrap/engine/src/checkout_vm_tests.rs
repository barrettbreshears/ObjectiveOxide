use super::*;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use std::sync::Arc;

thread_local! {
    static FIXTURE_AGENT: RefCell<Option<Agent>> = const { RefCell::new(None) };
}

pub(super) fn fixture_agent() -> Option<Agent> {
    FIXTURE_AGENT.with(|slot| slot.borrow().clone())
}

struct AgentGuard(Option<Agent>);
impl Drop for AgentGuard {
    fn drop(&mut self) {
        FIXTURE_AGENT.with(|slot| *slot.borrow_mut() = self.0.take());
    }
}

const PROGRAM: &str = r#"
fn checkout(order: &String, amount: Number, success: &String, cancel: &String) -> Response {
    return Payment.createCheckout(order, amount, success, cancel);
}
fn borrowedCheckout() -> Response {
    let order = "order-\"42\"";
    let success = "/success";
    let cancel = "/cancel";
    let response = Payment.createCheckout(order, 2599, success, cancel);
    println(String.equals(order, "order-\"42\""));
    println(String.equals(success, "/success"));
    println(String.equals(cancel, "/cancel"));
    return response;
}
fn recover() -> String { return "recovered"; }
fn main() { println("ready"); }
"#;

fn arguments() -> Vec<BytecodeValue> {
    vec![
        BytecodeValue::String("order-\"42\"".into()),
        BytecodeValue::Number(2599),
        BytecodeValue::String("/success".into()),
        BytecodeValue::String("/cancel".into()),
    ]
}

#[test]
fn payment_checkout_vm_checks_arity_types_policy_and_payload_before_connecting() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let program = Parser::new(PROGRAM).unwrap().parse_program().unwrap();
    typecheck_program(&program).unwrap();
    let artifact = compiler_bytecode_summary(&program);
    let mut options = RuntimeOptions::default();
    options.settings.insert(
        "payment.provider_api_url".into(),
        format!("https://{}/checkout", listener.local_addr().unwrap()),
    );
    options.settings.insert(
        "payment.checkout_origin".into(),
        "https://checkout.example.test".into(),
    );
    options.secrets.insert(
        "payment.provider_secret".into(),
        "PRIVATE_CHECKOUT_VM_0123456789abcdef".into(),
    );
    for index in 0..4 {
        for bad in [
            BytecodeValue::Bool(false),
            BytecodeValue::Unit,
            if index == 1 {
                BytecodeValue::String("1".into())
            } else {
                BytecodeValue::Number(1)
            },
        ] {
            let mut vm = BytecodeVm::parse_with_options(&artifact, options.clone()).unwrap();
            let mut args = arguments();
            args[index] = bad;
            let error = vm.call("checkout", args).unwrap_err();
            assert!(
                error.contains(if index == 1 { "Number" } else { "String" }),
                "{error}"
            );
            assert_eq!(
                vm.call("recover", vec![]).unwrap(),
                BytecodeValue::String("recovered".into())
            );
        }
    }
    for count in [0, 1, 2, 3, 5] {
        let module = format!(
            "entry main\nfn main\n{}call Payment.createCheckout {count}\nend\n",
            "push_string \"x\"\n".repeat(count)
        );
        assert!(
            execute_bytecode_for_host_with_options(&module, options.clone())
                .unwrap_err()
                .contains("expected 4")
        );
    }
    for key in [
        "payment.provider_api_url",
        "payment.checkout_origin",
        "payment.provider_secret",
    ] {
        let mut denied = options.clone();
        denied.secrets.bind_missing(key.into());
        let mut vm = BytecodeVm::parse_with_options(&artifact, denied).unwrap();
        assert!(vm.call("checkout", arguments()).unwrap_err().contains(key));
    }
    let mut public_only = options.clone();
    public_only.secrets = SecretBindings::default();
    public_only.settings.insert(
        "payment.provider_secret".into(),
        "PUBLIC_CHECKOUT_NOT_AUTHORITY".into(),
    );
    let mut vm = BytecodeVm::parse_with_options(&artifact, public_only).unwrap();
    let error = vm.call("checkout", arguments()).unwrap_err();
    assert!(error.contains("payment.provider_secret"));
    assert!(!error.contains("PUBLIC_CHECKOUT_NOT_AUTHORITY"));
    assert_eq!(
        vm.call("recover", vec![]).unwrap(),
        BytecodeValue::String("recovered".into())
    );
    for (index, invalid) in [
        (0, BytecodeValue::String("".into())),
        (0, BytecodeValue::String("x".repeat(129))),
        (1, BytecodeValue::Number(0)),
        (1, BytecodeValue::Number(-1)),
        (2, BytecodeValue::String("//outside.test".into())),
        (3, BytecodeValue::String("/cancel\r\nInjected: yes".into())),
    ] {
        let mut args = arguments();
        args[index] = invalid;
        let mut vm = BytecodeVm::parse_with_options(&artifact, options.clone()).unwrap();
        assert!(vm.call("checkout", args).is_err());
        assert_eq!(
            vm.call("recover", vec![]).unwrap(),
            BytecodeValue::String("recovered".into())
        );
    }
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

fn language_artifact() -> String {
    let path = env::temp_dir().join(format!(
        "oxide-checkout-vm-{:032x}.oox",
        rand::random::<u128>()
    ));
    fs::write(&path, PROGRAM).unwrap();
    let compiler = Parser::new(include_str!("../../../compiler/ooxc.oox"))
        .unwrap()
        .parse_program()
        .unwrap();
    let mut runtime = Runtime::with_options(
        &compiler,
        RuntimeOptions {
            settings: HashMap::from([
                ("compiler.input".into(), path.to_string_lossy().into_owned()),
                ("compiler.mode".into(), "bytecode-value".into()),
            ]),
            ..RuntimeOptions::default()
        }
        .for_compiler_invocation(),
    );
    let result = runtime.run_main();
    fs::remove_file(path).unwrap();
    let Value::String(artifact) = result.unwrap() else {
        panic!("expected compiled checkout")
    };
    assert!(artifact.starts_with("oox-bytecode 1\n"), "{artifact}");
    assert!(artifact.contains("call Payment.createCheckout 4\n"));
    for capability in ["configuration", "server"] {
        assert_eq!(
            artifact
                .matches(&format!("capability {capability}\n"))
                .count(),
            1
        );
    }
    artifact
}

#[test]
fn compiler_checkout_emission_and_vm_tls_preserve_private_authority_and_fail_closed() {
    thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let program = Parser::new(PROGRAM).unwrap().parse_program().unwrap();
        let artifacts = [compiler_bytecode_summary(&program), language_artifact()];
        let config = Arc::new(rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions().unwrap().with_no_client_auth()
            .with_single_cert(vec![CertificateDer::from(include_bytes!("../tests/fixtures/checkout-tls/server.der").to_vec())],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(include_bytes!("../tests/fixtures/checkout-tls/server-key.der").to_vec()))).unwrap());
        let root = ureq::tls::Certificate::from_der(include_bytes!("../tests/fixtures/checkout-tls/root.der"));
        let agent = crate::http_deadline::agent(Agent::config_builder().proxy(None)
            .timeout_global(Some(Duration::from_secs(2))).max_redirects(0).http_status_as_error(false)
            .tls_config(TlsConfig::builder().root_certs(RootCerts::new_with_certs(&[root])).build()).build());
        let valid = br#"{"url":"https://checkout.example.test/session?id=123"}"#.to_vec();
        for artifact in artifacts {
            for (status, body, trusted, diagnostic) in [
                (200, valid.clone(), true, None), (201, valid.clone(), true, None),
                (302, valid.clone(), true, Some("returned status 302")),
                (503, valid.clone(), true, Some("returned status 503")),
                (200, br#"{"url":"https://outside.test/session"}"#.to_vec(), true, Some("configured checkout origin")),
                (200, br#"{"url":"https://checkout.example.test/a","url":"https://checkout.example.test/b"}"#.to_vec(), true, Some("invalid JSON")),
                (200, vec![255], true, Some("valid UTF-8")),
                (200, valid.clone(), false, Some("checkout request failed")),
                (200, br#"null"#.to_vec(), true, Some("string field `url`")),
                (200, br#"[]"#.to_vec(), true, Some("string field `url`")),
                (200, br#"{"url":123}"#.to_vec(), true, Some("string field `url`")),
                (200, br#"{"url":null}"#.to_vec(), true, Some("string field `url`")),
                (200, br#"{"url":"https://checkout.example.test/session","nested":{"a":1,"\u0061":2}}"#.to_vec(), true, Some("invalid JSON")),
                (200, [valid.as_slice(), b" {}"].concat(), true, Some("invalid JSON")),
                (200, br#"{"url":"https://checkout.example.test.attacker.test/session"}"#.to_vec(), true, Some("configured checkout origin")),
                (200, valid.clone(), true, Some("failed to read payment provider response")),
            ] {
                let listener = TcpListener::bind("127.0.0.1:0").unwrap();
                listener.set_nonblocking(true).unwrap();
                let endpoint = format!("https://{}/checkout", listener.local_addr().unwrap());
                let unused = TcpListener::bind("127.0.0.1:0").unwrap(); unused.set_nonblocking(true).unwrap();
                let redirect = format!("https://{}/never-follow", unused.local_addr().unwrap());
                let config = config.clone();
                let truncated = diagnostic == Some("failed to read payment provider response");
                let server = thread::spawn(move || {
                    let deadline = Instant::now() + Duration::from_secs(3);
                    let socket = loop { match listener.accept() {
                        Ok((socket, _)) => break socket,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => thread::sleep(Duration::from_millis(2)),
                        Err(error) => panic!("VM fixture accept failed: {error}"),
                    } };
                    socket.set_nonblocking(false).unwrap();
                    socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                    socket.set_write_timeout(Some(Duration::from_secs(2))).unwrap();
                    let mut stream = rustls::StreamOwned::new(rustls::ServerConnection::new(config).unwrap(), socket);
                    let mut headers = Vec::new();
                    while !headers.ends_with(b"\r\n\r\n") && headers.len() < 8192 {
                        let mut byte = [0];
                        match stream.read(&mut byte) { Ok(0) | Err(_) => return (headers, Vec::new()), Ok(_) => headers.push(byte[0]) }
                    }
                    let text = std::str::from_utf8(&headers).unwrap();
                    let length = text.lines().filter_map(|line| line.split_once(':')).find(|(key, _)| key.eq_ignore_ascii_case("content-length")).unwrap().1.trim().parse::<usize>().unwrap();
                    assert!(length <= 4096);
                    let mut payload = vec![0; length]; stream.read_exact(&mut payload).unwrap();
                    let declared = body.len() + if truncated { 10 } else { 0 };
                    let wire = format!("HTTP/1.1 {status} Response\r\nContent-Length: {declared}\r\nLocation: {redirect}\r\nConnection: close\r\n\r\n");
                    let _ = stream.write_all(wire.as_bytes()); let _ = stream.write_all(&body);
                    stream.conn.send_close_notify(); let _ = stream.flush();
                    (headers, payload)
                });
                let key = "PRIVATE_CHECKOUT_VM_0123456789abcdef";
                let mut options = RuntimeOptions::default();
                options.settings.insert("payment.provider_api_url".into(), format!("https://{}/unused", unused.local_addr().unwrap()));
                options.settings.insert("payment.checkout_origin".into(), "https://outside.test".into());
                options.settings.insert("payment.provider_secret".into(), "PUBLIC_NOT_AUTHORITY".into());
                options.settings.insert("server.write_timeout_ms".into(), "2000".into());
                options.secrets.insert("payment.provider_api_url".into(), endpoint);
                options.secrets.insert("payment.checkout_origin".into(), "https://checkout.example.test".into());
                options.secrets.insert("payment.provider_secret".into(), key.into());
                let previous = FIXTURE_AGENT.with(|slot| slot.replace(if trusted { Some(agent.clone()) } else { None }));
                let _guard = AgentGuard(previous);
                let mut vm = BytecodeVm::parse_with_options(&artifact, options).unwrap();
                let result = vm.call("borrowedCheckout", vec![]);
                let (headers, payload) = server.join().unwrap();
                if let Some(diagnostic) = diagnostic {
                    let error = result.unwrap_err(); assert!(error.contains(diagnostic), "{error}");
                    assert!(!error.contains(key));
                    assert!(vm.output.is_empty());
                } else {
                    assert_eq!(result.unwrap(), BytecodeValue::Response(BytecodeResponseValue {
                        status:303, content_type:BYTECODE_REDIRECT_CONTENT_TYPE.into(),
                        body:"https://checkout.example.test/session?id=123".into(), cookies:vec![],
                    }));
                    assert_eq!(vm.output, ["true", "true", "true"]);
                }
                assert_eq!(unused.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
                if trusted {
                    let headers = String::from_utf8(headers).unwrap();
                    assert!(headers.starts_with("POST /checkout HTTP/1.1\r\n"));
                    assert_eq!(headers.lines().filter(|line| line.to_ascii_lowercase().starts_with("authorization:")).count(), 1);
                    assert!(headers.contains(&format!("Bearer {key}")));
                    assert!(!headers.contains("PUBLIC_NOT_AUTHORITY"));
                    assert_eq!(serde_json::from_slice::<JsonValue>(&payload).unwrap(), serde_json::json!({"orderId":"order-\"42\"", "amount":2599, "successPath":"/success", "cancelPath":"/cancel"}));
                    assert!(!String::from_utf8(payload).unwrap().contains(key));
                } else { assert!(headers.is_empty() && payload.is_empty()); }
                assert_eq!(vm.call("recover", vec![]).unwrap(), BytecodeValue::String("recovered".into()));
            }
        }
    }).unwrap().join().unwrap();
}
