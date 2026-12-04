use crate::watcher::refresh_server::http_header::{HttpHeader, HttpMethod};

pub enum Route {
    WebsocketConnect { key: Vec<u8> },
}

impl Route {
    pub fn from_header(header: &HttpHeader) -> Option<Self> {
        if header.method() == HttpMethod::Get
            && header
                .field(b"Connection")
                .is_some_and(|connection| connection == b"Upgrade")
            && header
                .field(b"Upgrade")
                .is_some_and(|connection| connection == b"websocket")
            && let Some(key) = header.field(b"Sec-WebSocket-Key")
        {
            return Some(Self::WebsocketConnect { key: key.to_vec() });
        }

        None
    }
}
