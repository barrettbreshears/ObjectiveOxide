use ureq::unversioned::resolver::DefaultResolver;
use ureq::unversioned::transport::{
    Buffers, ConnectionDetails, Connector, DefaultConnector, NextTimeout, Transport,
};
use ureq::{Agent, config::Config};

pub fn agent(config: Config) -> Agent {
    Agent::with_parts(
        config,
        DefaultConnector::default().chain(RejectExpiredConnector),
        DefaultResolver::default(),
    )
}

#[derive(Debug)]
struct RejectExpiredConnector;

impl<T: Transport> Connector<T> for RejectExpiredConnector {
    type Out = RejectExpiredTransport<T>;

    fn connect(
        &self,
        _: &ConnectionDetails,
        chained: Option<T>,
    ) -> Result<Option<Self::Out>, ureq::Error> {
        Ok(chained.map(RejectExpiredTransport))
    }
}

#[derive(Debug)]
struct RejectExpiredTransport<T>(T);

fn check_timeout(timeout: NextTimeout) -> Result<(), ureq::Error> {
    // ureq 3.4 maps an exhausted I/O budget to a one-second socket timeout.
    if timeout.after.is_zero() {
        return Err(ureq::Error::Timeout(timeout.reason));
    }
    Ok(())
}

impl<T: Transport> Transport for RejectExpiredTransport<T> {
    fn buffers(&mut self) -> &mut dyn Buffers {
        self.0.buffers()
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), ureq::Error> {
        check_timeout(timeout)?;
        self.0.transmit_output(amount, timeout)
    }

    fn maybe_await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
        check_timeout(timeout)?;
        self.0.maybe_await_input(timeout)
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
        check_timeout(timeout)?;
        self.0.await_input(timeout)
    }

    fn is_open(&mut self) -> bool {
        self.0.is_open()
    }

    fn is_tls(&self) -> bool {
        self.0.is_tls()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};
    use ureq::unversioned::transport::{LazyBuffers, time::Duration as TransportDuration};

    #[derive(Debug)]
    struct Probe {
        buffers: LazyBuffers,
        calls: usize,
        last: Option<NextTimeout>,
    }

    impl Transport for Probe {
        fn buffers(&mut self) -> &mut dyn Buffers {
            &mut self.buffers
        }
        fn transmit_output(&mut self, _: usize, timeout: NextTimeout) -> Result<(), ureq::Error> {
            self.calls += 1;
            self.last = Some(timeout);
            Ok(())
        }
        fn maybe_await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
            self.calls += 1;
            self.last = Some(timeout);
            Ok(false)
        }
        fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
            self.calls += 1;
            self.last = Some(timeout);
            Ok(true)
        }
        fn is_open(&mut self) -> bool {
            true
        }
        fn is_tls(&self) -> bool {
            true
        }
    }

    #[test]
    fn expired_timeouts_never_reach_transport_io() {
        let mut transport = RejectExpiredTransport(Probe {
            buffers: LazyBuffers::new(16, 16),
            calls: 0,
            last: None,
        });
        for reason in [
            ureq::Timeout::Global,
            ureq::Timeout::RecvBody,
            ureq::Timeout::SendRequest,
        ] {
            let timeout = NextTimeout {
                after: TransportDuration::from_millis(0),
                reason,
            };
            assert!(
                matches!(transport.transmit_output(4, timeout), Err(ureq::Error::Timeout(actual)) if actual == reason)
            );
            assert!(
                matches!(transport.maybe_await_input(timeout), Err(ureq::Error::Timeout(actual)) if actual == reason)
            );
            assert!(
                matches!(transport.await_input(timeout), Err(ureq::Error::Timeout(actual)) if actual == reason)
            );
        }
        assert_eq!(transport.0.calls, 0);
    }

    #[test]
    fn positive_and_unbounded_timeouts_preserve_transport_behavior() {
        let mut transport = RejectExpiredTransport(Probe {
            buffers: LazyBuffers::new(16, 16),
            calls: 0,
            last: None,
        });
        for after in [
            TransportDuration::Exact(Duration::from_nanos(1)),
            TransportDuration::NotHappening,
        ] {
            let timeout = NextTimeout {
                after,
                reason: ureq::Timeout::Global,
            };
            transport.transmit_output(4, timeout).unwrap();
            assert!(!transport.maybe_await_input(timeout).unwrap());
            assert!(transport.await_input(timeout).unwrap());
            assert_eq!(transport.0.last, Some(timeout));
        }
        assert_eq!(transport.0.calls, 6);
        assert!(transport.is_open());
        assert!(transport.is_tls());
        let _ = transport.buffers();
    }

    #[test]
    fn expired_body_budget_returns_before_another_socket_wait() {
        assert_expired_body_budget(agent(
            Agent::config_builder()
                .timeout_global(Some(Duration::from_millis(30)))
                .proxy(None)
                .build(),
        ));
    }

    pub(crate) fn assert_expired_body_budget(client: Agent) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let (release, wait) = mpsc::channel();
        let provider = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(2);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error)
                        if error.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(2))
                    }
                    Err(error) => panic!("deadline fixture accept failed: {error}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            stream
                .set_write_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 1024];
            while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                let count = stream.read(&mut buffer).unwrap();
                assert!(count > 0);
                request.extend_from_slice(&buffer[..count]);
                assert!(request.len() <= 8192);
            }
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\na")
                .unwrap();
            stream.flush().unwrap();
            let _ = wait.recv_timeout(Duration::from_secs(2));
        });
        let mut response = client.get(format!("http://{address}/")).call().unwrap();
        thread::sleep(Duration::from_millis(80));
        let started = Instant::now();
        let result = response.body_mut().with_config().limit(3).read_to_vec();
        let elapsed = started.elapsed();
        let _ = release.send(());
        provider.join().unwrap();
        assert!(result.is_err(), "incomplete body must not succeed");
        assert!(
            elapsed < Duration::from_millis(500),
            "expired budget waited {elapsed:?}"
        );
    }
}
