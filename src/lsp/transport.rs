//! The LSP base protocol: each message is a header block and a JSON body.
//!
//! ```text
//! Content-Length: 52\r\n
//! \r\n
//! {"jsonrpc":"2.0","id":1,"method":"initialize",...}
//! ```
//!
//! `read_message` needs only `Content-Length` and ignores other headers
//! (`Content-Type`). It reads exactly the body length, so it works with
//! partial reads from a pipe.

use std::io::{self, BufRead, Write};

use super::json::{Json, parse};

/// The largest body that `read_message` accepts (64 MiB).
const MAX_BODY: usize = 64 << 20;

/// Write `body` as one framed message, and flush.
///
/// # Errors
///
/// Returns the error of the writer.
pub fn write_message(w: &mut impl Write, body: &Json) -> io::Result<()> {
    let text = body.to_string();
    write!(w, "Content-Length: {}\r\n\r\n{text}", text.len())?;
    w.flush()
}

/// Read one framed message.
///
/// # Errors
///
/// `UnexpectedEof` at the end of the stream, `InvalidData` for a bad
/// header or body.
pub fn read_message(r: &mut impl BufRead) -> io::Result<Json> {
    let length = read_headers(r)?;
    let mut body = vec![0; length];
    r.read_exact(&mut body)?;
    let text = String::from_utf8(body).map_err(|e| invalid(e.to_string()))?;
    parse(&text).map_err(|e| invalid(e.to_string()))
}

/// Read the header lines up to the empty line. Return the content length.
fn read_headers(r: &mut impl BufRead) -> io::Result<usize> {
    let mut length = None;
    let mut line = String::new();
    loop {
        line.clear();
        if r.read_line(&mut line)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse::<usize>().ok();
        }
    }
    match length {
        Some(n) if n <= MAX_BODY => Ok(n),
        Some(_) => Err(invalid("message too large".into())),
        None => Err(invalid("no Content-Length header".into())),
    }
}

fn invalid(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Read};

    use super::*;
    use crate::obj;

    #[test]
    fn transport_roundtrip() {
        let mut out = Vec::new();
        let a = obj! { "id" => 1, "text" => "é" };
        let b = obj! { "method" => "exit" };
        write_message(&mut out, &a).expect("write");
        write_message(&mut out, &b).expect("write");
        assert!(out.starts_with(b"Content-Length: 20\r\n\r\n{"));
        let mut r = BufReader::new(out.as_slice());
        assert_eq!(read_message(&mut r).expect("a"), a);
        assert_eq!(read_message(&mut r).expect("b"), b);
        let end = read_message(&mut r).expect_err("eof");
        assert_eq!(end.kind(), io::ErrorKind::UnexpectedEof);
    }

    /// A reader that returns at most one byte per read.
    struct Trickle<'a>(&'a [u8]);

    impl Read for Trickle<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let Some((first, rest)) = self.0.split_first() else {
                return Ok(0);
            };
            buf[0] = *first;
            self.0 = rest;
            Ok(1)
        }
    }

    #[test]
    fn transport_partial_reads() {
        let input = b"Content-Type: x\r\nContent-Length: 8\r\n\r\n[1,true]";
        let mut r = BufReader::with_capacity(1, Trickle(input));
        let value = read_message(&mut r).expect("message");
        assert_eq!(value.to_string(), "[1,true]");
    }

    #[test]
    fn missing_length_is_an_error() {
        let mut r = BufReader::new(&b"X: 1\r\n\r\n{}"[..]);
        assert_eq!(
            read_message(&mut r).expect_err("bad").kind(),
            io::ErrorKind::InvalidData
        );
    }
}
