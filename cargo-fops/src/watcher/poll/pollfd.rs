use std::os::fd::{AsRawFd, RawFd};

const POLLIN: i16 = 0x1;
const POLLOUT: i16 = 0x4;
const POLLERR: i16 = 0x8;
const POLLHUP: i16 = 0x10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PollEvents(i16);

impl PollEvents {
    pub const fn new() -> Self {
        Self(0)
    }

    pub const fn listen_readable(mut self) -> Self {
        self.0 |= POLLIN;
        self
    }

    pub const fn unlisten_readable(mut self) -> Self {
        self.0 &= !POLLIN;
        self
    }

    pub const fn listen_writable(mut self) -> Self {
        self.0 |= POLLOUT;
        self
    }

    pub const fn unlisten_writable(mut self) -> Self {
        self.0 &= !POLLOUT;
        self
    }
}

impl Default for PollEvents {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PollRevents(i16);

impl PollRevents {
    pub const fn new() -> Self {
        Self(0)
    }

    pub const fn is_any(&self) -> bool {
        self.0 != 0
    }

    pub const fn is_error(&self) -> bool {
        self.0 & POLLERR != 0
    }

    pub const fn is_hung_up(&self) -> bool {
        self.0 & POLLHUP != 0
    }

    pub const fn is_readable(&self) -> bool {
        self.0 & POLLIN != 0
    }

    pub const fn is_writable(&self) -> bool {
        self.0 & POLLOUT != 0
    }
}

impl Default for PollRevents {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(C)]
pub struct PollFD {
    fd: i32,
    events: PollEvents,
    revents: PollRevents,
}

impl PollFD {
    pub const fn new(fd: RawFd, events: PollEvents) -> Self {
        Self {
            fd,
            events,
            revents: PollRevents::new(),
        }
    }

    pub const fn events(&self) -> PollEvents {
        self.events
    }

    pub const fn revents(&self) -> PollRevents {
        self.revents
    }
}

impl AsRawFd for PollFD {
    fn as_raw_fd(&self) -> std::os::unix::prelude::RawFd {
        self.fd
    }
}
