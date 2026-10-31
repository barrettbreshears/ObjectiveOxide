use super::*;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use std::sync::Arc;

#[test]
fn payment_checkout_shared_transport_posts_exact_request_over_tls_and_refuses_bad_results() {
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(
        vec![CertificateDer::from(
            include_bytes!("../tests/fixtures/checkout-tls/server.der").to_vec(),
        )],
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
            include_bytes!("../tests/fixtures/checkout-tls/server-key.der").to_vec(),
        )),
    )
    .unwrap();
    let config = Arc::new(config);
    let valid = br#"{"url":"https://checkout.example.test/session?id=123"}"#.to_vec();
    for (status, body, truncated, trusted, diagnostic) in [
        (200, valid.clone(), false, true, None),
        (201, valid.clone(), false, true, None),
        (302, valid.clone(), false, true, Some("returned status 302")),
        (503, valid.clone(), false, true, Some("returned status 503")),
        (200, br#"{"url":"https://outside.test/session"}"#.to_vec(), false, true, Some("configured checkout origin")),
        (200, br#"{"url":"https://checkout.example.test/one","url":"https://checkout.example.test/two"}"#.to_vec(), false, true, Some("invalid JSON")),
        (200, br#"{"id":"missing-url"}"#.to_vec(), false, true, Some("string field `url`")),
        (200, vec![255], false, true, Some("valid UTF-8")),
        (200, valid.clone(), true, true, Some("failed to read payment provider response")),
        (200, valid.clone(), false, false, Some("checkout request failed")),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let endpoint = format!("https://{}/checkout", listener.local_addr().unwrap());
        let config = config.clone();
        let server = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(3);
            let socket = loop { match listener.accept() {
                Ok((socket, _)) => break socket,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => thread::sleep(Duration::from_millis(2)),
                Err(error) => panic!("checkout POST TLS accept failed: {error}"),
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
            let mut payload = vec![0; length];
            stream.read_exact(&mut payload).unwrap();
            let declared = body.len() + if truncated { 10 } else { 0 };
            let mut wire = format!("HTTP/1.1 {status} Response\r\nContent-Length: {declared}\r\nConnection: close\r\n\r\n").into_bytes();
            wire.extend_from_slice(&body);
            let _ = stream.write_all(&wire);
            let _ = stream.flush();
            (headers, payload)
        });
        let key = "PRIVATE_CHECKOUT_0123456789abcdef_fixture";
        let mut options = RuntimeOptions::default();
        options.settings.insert("payment.provider_api_url".into(), endpoint);
        options.settings.insert("payment.checkout_origin".into(), "https://checkout.example.test".into());
        options.secrets.insert("payment.provider_secret".into(), key.into());
        let request = PaymentCheckoutRequest::prepare(&options, "order-\"42\"", 2599, "/success", "/cancel").ok().unwrap();
        let agent = if trusted {
            let root = ureq::tls::Certificate::from_der(include_bytes!("../tests/fixtures/checkout-tls/root.der"));
            crate::http_deadline::agent(Agent::config_builder().timeout_global(Some(Duration::from_secs(2))).max_redirects(0).http_status_as_error(false).tls_config(TlsConfig::builder().root_certs(RootCerts::new_with_certs(&[root])).build()).build())
        } else { payment_checkout_agent(2000) };
        let result = request.send(&agent, Instant::now(), Duration::from_secs(2));
        let (headers, payload) = server.join().unwrap();
        if let Some(diagnostic) = diagnostic {
            let error = result.unwrap_err();
            assert!(error.message.contains(diagnostic), "{error:?}");
            assert!(!error.message.contains(key));
        } else { assert_eq!(result.unwrap(), "https://checkout.example.test/session?id=123"); }
        if trusted {
            let headers = String::from_utf8(headers).unwrap();
            assert!(headers.starts_with("POST /checkout HTTP/1.1\r\n"), "{headers}");
            let authorization: Vec<_> = headers.lines().filter_map(|line| line.split_once(':')).filter(|(key, _)| key.eq_ignore_ascii_case("authorization")).collect();
            assert_eq!(authorization.len(), 1);
            assert_eq!(authorization[0].1.trim(), format!("Bearer {key}"));
            assert!(headers.lines().filter_map(|line| line.split_once(':')).any(|(key, value)| key.eq_ignore_ascii_case("content-type") && value.trim() == "application/json"));
            assert_eq!(serde_json::from_slice::<JsonValue>(&payload).unwrap(), serde_json::json!({"orderId":"order-\"42\"", "amount":2599, "successPath":"/success", "cancelPath":"/cancel"}));
            assert!(!String::from_utf8(payload).unwrap().contains(key));
        } else { assert!(headers.is_empty() && payload.is_empty(), "untrusted TLS peer received application bytes"); }
    }
}

#[test]
fn payment_checkout_tls_rejects_untrusted_root_before_sending_credentials() {
    let certificate = include_bytes!("../tests/fixtures/checkout-tls/server.der");
    let key = include_bytes!("../tests/fixtures/checkout-tls/server-key.der");
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(
        vec![CertificateDer::from(certificate.to_vec())],
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.to_vec())),
    )
    .unwrap();
    let config = Arc::new(config);
    // The trusted control proves the server, certificate dates and SAN are valid.
    for trusted in [true, false] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let endpoint = format!("https://{}/checkout", listener.local_addr().unwrap());
        let config = config.clone();
        let server = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(3);
            let socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(error)
                        if error.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(2));
                    }
                    Err(error) => panic!("TLS fixture accept failed: {error}"),
                }
            };
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            socket
                .set_write_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let connection = rustls::ServerConnection::new(config).unwrap();
            let mut stream = rustls::StreamOwned::new(connection, socket);
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") && request.len() < 8192 {
                let mut byte = [0];
                match stream.read(&mut byte) {
                    Ok(0) | Err(_) => return request,
                    Ok(_) => request.push(byte[0]),
                }
            }
            let body = r#"{"url":"https://checkout.example.test/session?id=123"}"#;
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            stream.flush().unwrap();
            request
        });
        let agent = if trusted {
            let root = ureq::tls::Certificate::from_der(include_bytes!(
                "../tests/fixtures/checkout-tls/root.der"
            ));
            crate::http_deadline::agent(
                Agent::config_builder()
                    .timeout_global(Some(Duration::from_secs(2)))
                    .max_redirects(0)
                    .http_status_as_error(false)
                    .tls_config(
                        TlsConfig::builder()
                            .root_certs(RootCerts::new_with_certs(&[root]))
                            .build(),
                    )
                    .build(),
            )
        } else {
            payment_checkout_agent(2000)
        };
        let result = agent
            .get(&endpoint)
            .header("Authorization", "Bearer synthetic-checkout-test-secret")
            .call();
        let request = server.join().unwrap();
        if trusted {
            let mut response = result.unwrap();
            let body = read_payment_provider_body(&mut response, 256).unwrap();
            assert_eq!(
                payment_checkout_target_from_body(&body, "https://checkout.example.test").unwrap(),
                "https://checkout.example.test/session?id=123"
            );
            let request = String::from_utf8(request).unwrap();
            assert!(request.contains("Bearer synthetic-checkout-test-secret"));
        } else {
            // Platform verification may wrap rustls certificate errors in I/O errors.
            let certificate_rejected = match &result {
                Err(ureq::Error::Rustls(rustls::Error::InvalidCertificate(_))) => true,
                Err(ureq::Error::Io(error)) => matches!(
                    error
                        .get_ref()
                        .and_then(|inner| inner.downcast_ref::<rustls::Error>()),
                    Some(rustls::Error::InvalidCertificate(_))
                ),
                _ => false,
            };
            assert!(
                certificate_rejected,
                "expected certificate rejection, got {result:?}"
            );
            assert!(
                request.is_empty(),
                "untrusted server received application bytes"
            );
        }
    }
}
