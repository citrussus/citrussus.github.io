use std::{
    io::{BufRead, Read, Write},
    net::TcpStream,
    os::fd::AsRawFd,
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

    // Un-consumes the stream
    pub fn rewind(&mut self, n: usize) {
        self.start -= n;
    }
}

impl Read for TcpBufStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let slice = self.fill_buf()?;
        let n = slice.len().min(buf.len());

        buf[..n].copy_from_slice(&slice[..n]);
        self.consume(n);

        Ok(n)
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

impl Write for TcpBufStream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.stream.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.stream.flush()
    }
}

impl AsRawFd for TcpBufStream {
    fn as_raw_fd(&self) -> std::os::unix::prelude::RawFd {
        self.stream.as_raw_fd()
    }
}
