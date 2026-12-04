pub mod http_header;
pub mod route;
pub mod sha1;
pub mod tcp_buf_stream;

use std::{
    io::{self, Write},
    net::{TcpListener, ToSocketAddrs},
    os::fd::AsRawFd,
};

use crate::watcher::{
    poll::pollfd::{PollEvents, PollFD, PollRevents},
    poll_manager::SubscriptionID,
    refresh_server::{http_header::HttpHeader, route::Route, tcp_buf_stream::TcpBufStream},
};

pub struct RefreshServer {
    listener: TcpListener,

    /// Connections which have not been routed yet, caused when only a partial header was sent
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
        let mut new_connections = Vec::new();

        loop {
            let maybe_connection = self.listener.accept();

            let (tcp_stream, _) = match maybe_connection {
                Ok((tcp_stream, addr)) => (tcp_stream, addr),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            };

            let mut tcp_stream = TcpBufStream::new(tcp_stream);

            let header = match HttpHeader::from_tcp(&mut tcp_stream) {
                Ok(header) => header,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    self.pending.push(tcp_stream);
                    continue;
                }
                Err(e) => return Err(e),
            };

            match Route::from_header(&header) {
                Some(Route::WebsocketConnect { key }) => {
                    self.respond_websocket_connect(&mut tcp_stream, &key)?;
                    let poll_fd =
                        PollFD::new(tcp_stream.as_raw_fd(), PollEvents::new().listen_writable());

                    new_connections.push((poll_fd, tcp_stream));
                }
                None => {
                    println!("WARNING: Received unhandled request")
                }
            };
        }

        // TODO: Handle pending connections

        Ok(new_connections)
    }

    fn respond_websocket_connect(
        &mut self,
        stream: &mut TcpBufStream,
        key: &[u8],
    ) -> io::Result<()> {
        const WEBSOCKET_SALT: &[u8] = b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

        let mut response_key = key.to_vec();
        response_key.extend_from_slice(WEBSOCKET_SALT);

        let response_hash = sha1::hash_to_b64(&response_key);

        stream.write_all(
            b"HTTP/1.1 101 Switching Protocols\r\n\
Upgrade: websocket\r\n\
Connection: upgrade\r\n\
Sec-WebSocket-Accept: ",
        )?;
        stream.write_all(&response_hash)?;
        stream.write_all(b"\r\n\r\n")?;

        Ok(())
    }

    pub fn subscribe(&mut self, id: SubscriptionID, stream: TcpBufStream) {
        self.ongoing.push(Connection::new(id, stream));
    }

    pub fn contains(&self, id: &SubscriptionID) -> bool {
        self.ongoing.iter().any(|connection| connection.id() == *id)
    }

    /// returns whether the connection should be unsubscribed from polling
    pub fn handle_connection(
        &mut self,
        id: SubscriptionID,
        revents: PollRevents,
    ) -> io::Result<bool> {
        if revents.is_hung_up()
            && let Some(i) = self.ongoing.iter().position(|con| con.id() == id)
        {
            self.ongoing.swap_remove(i);
            return Ok(true);
        }

        Ok(false)
    }

    pub fn publish_refresh(&mut self) -> io::Result<()> {
        for connection in &mut self.ongoing {
            connection.stream.write_all(b"\x81\x0crefresh pls.")?;
        }

        Ok(())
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
