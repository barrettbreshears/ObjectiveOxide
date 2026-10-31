use std::io::{self, BufRead, Write};

const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;
const OVERSIZED: &str = "request exceeds the 16777216 byte editor frame limit";
const INVALID_UTF8: &str = "editor frame must be UTF-8";

enum Frame {
    Request(String),
    Rejected(&'static str),
}

fn read_frame(input: &mut impl BufRead, limit: usize) -> io::Result<Option<Frame>> {
    let mut bytes = Vec::new();
    let mut oversized = false;
    loop {
        let available = match input.fill_buf() {
            Ok(available) => available,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let eof = available.is_empty();
        if eof && bytes.is_empty() && !oversized {
            return Ok(None);
        }
        let newline = available.iter().position(|byte| *byte == b'\n');
        let length = newline.unwrap_or(available.len());
        if !oversized {
            if length > limit - bytes.len() {
                oversized = true;
                bytes.clear();
            } else {
                bytes.extend_from_slice(&available[..length]);
            }
        }
        input.consume(length + usize::from(newline.is_some()));
        // Drain refused frames through their delimiter so the next request is independent.
        if eof || newline.is_some() {
            return Ok(Some(if oversized {
                Frame::Rejected(OVERSIZED)
            } else {
                match String::from_utf8(bytes) {
                    Ok(request) => Frame::Request(request),
                    Err(_) => Frame::Rejected(INVALID_UTF8),
                }
            }));
        }
    }
}

pub(crate) fn serve(
    mut input: impl BufRead,
    mut output: impl Write,
    mut handle: impl FnMut(&str) -> String,
) -> io::Result<()> {
    while let Some(frame) = read_frame(&mut input, MAX_FRAME_BYTES)? {
        let response = match frame {
            Frame::Request(request) => {
                let request = request.trim();
                if request.is_empty() {
                    continue;
                }
                handle(request)
            }
            Frame::Rejected(message) => super::lsp_error_response("", message),
        };
        writeln!(output, "{response}")?;
        output.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Cursor};

    #[test]
    fn frame_limit_is_exact_and_drains_through_newline_or_eof() {
        let mut input = BufReader::with_capacity(2, Cursor::new(b"1234\n12345\nok\n12345"));
        assert!(
            matches!(read_frame(&mut input, 4).unwrap(), Some(Frame::Request(s)) if s == "1234")
        );
        assert!(matches!(
            read_frame(&mut input, 4).unwrap(),
            Some(Frame::Rejected(OVERSIZED))
        ));
        assert!(matches!(read_frame(&mut input, 4).unwrap(), Some(Frame::Request(s)) if s == "ok"));
        assert!(matches!(
            read_frame(&mut input, 4).unwrap(),
            Some(Frame::Rejected(OVERSIZED))
        ));
        assert!(read_frame(&mut input, 4).unwrap().is_none());
    }

    #[test]
    fn invalid_utf8_is_one_refusal_and_crlf_blank_and_final_frames_work() {
        let mut output = Vec::new();
        let mut handled = Vec::new();
        serve(
            Cursor::new(b" \r\n\xff\nfirst\r\nlast"),
            &mut output,
            |line| {
                handled.push(line.to_owned());
                "{}".into()
            },
        )
        .unwrap();
        assert_eq!(handled, ["first", "last"]);
        let rows = String::from_utf8(output).unwrap();
        assert_eq!(rows.lines().count(), 3);
        assert!(rows.contains(INVALID_UTF8));
        assert!(rows.ends_with("{}\n{}\n"));
    }

    #[test]
    fn output_failure_stops_before_handling_another_request() {
        struct Broken;
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut count = 0;
        let error = serve(Cursor::new(b"one\ntwo\n"), Broken, |_| {
            count += 1;
            "{}".into()
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(count, 1);
    }

    #[test]
    fn interrupted_input_retries_but_read_failure_does_not_dispatch_partial_frames() {
        struct Failing(usize);
        impl std::io::Read for Failing {
            fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
                self.0 += 1;
                match self.0 {
                    1 => Err(io::ErrorKind::Interrupted.into()),
                    2 => {
                        bytes[..4].copy_from_slice(b"part");
                        Ok(4)
                    }
                    _ => Err(io::ErrorKind::PermissionDenied.into()),
                }
            }
        }
        let mut count = 0;
        let error = serve(BufReader::new(Failing(0)), Vec::new(), |_| {
            count += 1;
            "{}".into()
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(count, 0);
    }
}
