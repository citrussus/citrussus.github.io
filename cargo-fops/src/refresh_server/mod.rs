mod sha1;
mod socketpair;

use std::{
    collections::HashMap,
    fs::File,
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
    os::fd::AsFd,
};

use crate::{poll::poll_for_read, refresh_server::socketpair::socket_pair};

#[derive(Debug)]
pub enum RefreshCommand {
    Refresh,
}

const REFRESH: &[u8] = &[1];

impl RefreshCommand {
    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        match bytes {
            REFRESH => Some(Self::Refresh),
            _ => None,
        }
    }

    fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Refresh => REFRESH,
        }
    }
}

impl TryFrom<&[u8]> for RefreshCommand {
    type Error = ();

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::from_bytes(value).ok_or(())
    }
}

pub struct RefreshServerHandle {
    socket: File,
}

impl RefreshServerHandle {
    pub fn new(socket: File) -> Self {
        Self { socket }
    }

    pub fn refresh(&mut self) -> io::Result<()> {
        self.socket.write_all(RefreshCommand::Refresh.as_bytes())
    }
}

pub struct RefreshServer {
    socket: File,
}

impl RefreshServer {
    pub fn new(socket: File) -> Self {
        Self { socket }
    }

    pub fn run(mut self) -> io::Result<()> {
        let tcp_listener = TcpListener::bind("localhost:6768")?;
        tcp_listener.set_nonblocking(true)?;

        let mut connections: Vec<TcpStream> = Vec::new();

        loop {
            let mut pollfds = vec![self.socket.as_fd(), tcp_listener.as_fd()];
            pollfds.extend(connections.iter().map(|owned| owned.as_fd()));

            let pollfd = poll_for_read(&pollfds)?;

            if pollfd[0].is_readable() {
                let mut packet = [0u8];
                self.socket.read_exact(&mut packet)?; // TODO: Handle io::ErrorKind::WouldBlock

                let command = RefreshCommand::from_bytes(&packet).unwrap();

                println!("received a refresh request : {command:?}")
            }

            if pollfd[1].is_readable() {
                let (connection, _) = tcp_listener.accept()?;
                connection.set_nonblocking(true)?;

                connections.push(connection);
            }

            for (i, con_pollfd) in pollfd.iter().skip(2).enumerate() {
                if con_pollfd.is_readable() {
                    let connection = &mut connections[i];

                    let mut request: Vec<u8> = Vec::new();
                    if let Err(e) = connection.read_to_end(&mut request)
                        && e.kind() != io::ErrorKind::WouldBlock
                    {
                        return Err(e);
                    }

                    let request_string = match String::from_utf8(request) {
                        Ok(s) => s,
                        Err(e) => {
                            eprintln!("Received malformed request: {e}");

                            continue;
                        }
                    };

                    let mut lines = request_string.split("\r\n");

                    if lines.next() != Some("GET / HTTP/1.1") {
                        continue;
                    };

                    let fields = HashMap::<&str, &str>::from_iter(
                        lines.filter_map(|line| line.split_once(": ")),
                    );

                    if fields
                        .get("Upgrade")
                        .is_some_and(|field| *field == "websocket")
                        && fields
                            .get("Connection")
                            .is_some_and(|field| *field == "Upgrade")
                    {
                        continue;
                    };
                };
            }
        }
    }
}

pub fn new() -> io::Result<(RefreshServerHandle, RefreshServer)> {
    let (sender, receiver) = socket_pair()?;

    Ok((
        RefreshServerHandle::new(sender),
        RefreshServer::new(receiver),
    ))
}
