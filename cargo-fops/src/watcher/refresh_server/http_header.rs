use std::io::{self, BufRead};

use crate::watcher::refresh_server::tcp_buf_stream::TcpBufStream;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
}

impl HttpMethod {
    pub fn from_byte_slice(bytes: &[u8]) -> Option<Self> {
        match bytes {
            b"GET" => Some(Self::Get),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpHeader {
    method: HttpMethod,
    fields: Vec<(Vec<u8>, Vec<u8>)>,
}

impl HttpHeader {
    pub fn from_tcp(stream: &mut TcpBufStream) -> io::Result<Self> {
        let mut header_buf = Vec::new();
        let mut already_consumed = 0usize;

        let header_len = loop {
            let buf = match stream.fill_buf() {
                Ok(buf) => buf,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    stream.rewind(already_consumed);
                    return Err(e);
                }
                Err(e) => return Err(e),
            };
            let buflen = buf.len();
            header_buf.extend_from_slice(buf);

            let start = already_consumed.saturating_sub(3);

            let Some(n) = header_buf
                .windows(4)
                .skip(start)
                .position(|a| a == b"\r\n\r\n")
            else {
                stream.consume(buflen);
                already_consumed += buflen;
                continue;
            };

            break start + n + 4;
        };

        stream.consume(header_len - already_consumed);

        let mut lines = header_buf
            .split(|byte| *byte == b'\n')
            .map(|line| line.trim_suffix(b"\r"))
            .filter(|line| !line.is_empty());

        let Some(request_line) = lines.next() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "HTTP request line is missing",
            ));
        };

        let mut parts = request_line.split(|byte| *byte == b' ');

        let (Some(method), Some(_), Some(_), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Malformed request line, it should have exactly 3 parts",
            ));
        };

        let Some(method) = HttpMethod::from_byte_slice(method) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Unknown method: {method:?}"),
            ));
        };

        let mut fields = Vec::new();

        for line in lines {
            let mut split_line = line.splitn(2, |byte| *byte == b':');
            let (Some(key), Some(value)) = (split_line.next(), split_line.next()) else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Malformed header",
                ));
            };

            fields.push((key.to_vec(), value.trim_prefix(b" ").to_vec()))
        }

        Ok(Self { method, fields })
    }

    pub fn method(&self) -> HttpMethod {
        self.method
    }

    pub fn field(&self, key: &[u8]) -> Option<&[u8]> {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_slice())
    }
}
