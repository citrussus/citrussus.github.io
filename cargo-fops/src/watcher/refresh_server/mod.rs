pub mod http_header;
pub mod route;
pub mod sha1;
pub mod tcp_buf_stream;

use std::{
    io,
    net::{TcpListener, ToSocketAddrs},
    os::fd::AsRawFd,
};

use crate::watcher::{
    poll::pollfd::{PollFD, PollRevents},
    poll_manager::SubscriptionID,
    refresh_server::{http_header::HttpHeader, route::Route, tcp_buf_stream::TcpBufStream},
};

pub struct RefreshServer {
    listener: TcpListener,

    pending: Vec<TcpBufStream>,
    ongoing: Vec<Connection>,
}

impl RefreshServer {
    pub fn bind(addr: impl ToSocketAddrs) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;

        Ok(Self {
            listener,

            ongoing: Vec::new(),
            pending: Vec::new(),
        })
    }

    pub fn handle_incoming(&mut self) -> io::Result<Vec<(PollFD, TcpBufStream)>> {
        loop {
            let maybe_connection = self.listener.accept();

            let (connection, _) = match maybe_connection {
                Ok((tcp_stream, addr)) => (tcp_stream, addr),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            };

            let mut connection = TcpBufStream::new(connection);

            let header = match HttpHeader::from_tcp(&mut connection) {
                Ok(header) => header,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    self.pending.push(connection);
                    continue;
                }
                Err(e) => return Err(e),
            };

            match Route::from_header(&header) {
                Some(Route::WebsocketConnect) => todo!(),
                None => todo!(),
            }
        }

        todo!()
    }

    pub fn subscribe(&mut self, id: SubscriptionID, stream: TcpBufStream) {
        self.ongoing.push(Connection::new(id, stream));
    }

    pub fn contains(&self, id: &SubscriptionID) -> bool {
        self.ongoing.iter().any(|connection| connection.id() == *id)
    }

    pub fn handle_connection(&self, id: SubscriptionID, revents: PollRevents) -> io::Result<bool> {
        todo!()
    }

    pub fn publish_refresh(&self) -> io::Result<()> {
        todo!()
    }
}

impl AsRawFd for RefreshServer {
    fn as_raw_fd(&self) -> std::os::unix::prelude::RawFd {
        self.listener.as_raw_fd()
    }
}

pub struct Connection {
    id: SubscriptionID,
    stream: TcpBufStream,
}

impl Connection {
    pub fn new(id: SubscriptionID, stream: TcpBufStream) -> Self {
        Self { id, stream }
    }

    pub fn id(&self) -> SubscriptionID {
        self.id
    }
}
