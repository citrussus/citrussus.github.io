use crate::watcher::refresh_server::http_header::HttpHeader;

pub enum Route {
    WebsocketConnect,
}

impl Route {
    pub fn from_header(header: &HttpHeader) -> Option<Self> {
        todo!()
    }
}
