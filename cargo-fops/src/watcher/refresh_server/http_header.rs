use std::io;

use crate::watcher::refresh_server::tcp_buf_stream::TcpBufStream;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpHeader {}

impl HttpHeader {
    pub fn from_tcp(stream: &mut TcpBufStream) -> io::Result<Self> {
        todo!()
    }
}
