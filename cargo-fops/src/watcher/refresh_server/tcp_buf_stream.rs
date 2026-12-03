use std::{
    io::{BufRead, Read},
    net::TcpStream,
};

pub struct TcpBufStream {
    stream: TcpStream,
    buf: Vec<u8>,
    start: usize,
}

impl TcpBufStream {
    pub fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            buf: Vec::new(),
            start: 0,
        }
    }
}

impl Read for TcpBufStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.stream.read(buf)
    }
}

impl BufRead for TcpBufStream {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        let mut tmp = [0u8; 2048];
        let amount = self.stream.read(&mut tmp)?;

        self.buf.extend(&tmp[..amount]);

        Ok(&self.buf)
    }

    fn consume(&mut self, amount: usize) {
        self.start += amount;
    }
}
