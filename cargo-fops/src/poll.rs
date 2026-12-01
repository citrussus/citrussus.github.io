use std::{
    arch::asm,
    io,
    os::fd::{AsRawFd, BorrowedFd},
};

pub fn poll_for_read(fds: &[BorrowedFd]) -> io::Result<Vec<PollFD>> {
    const POLL: u32 = 7;
    const NO_TIMEOUT: i32 = -1;

    let mut poll_fds = fds
        .iter()
        .map(|fd| PollFD::new(*fd).poll_in())
        .collect::<Vec<_>>();

    let res: i32;

    unsafe {
        asm!(
            "syscall",
                inlateout("rax")POLL => res,
                in("rdi") poll_fds.as_mut_ptr(),
                in("rsi") poll_fds.len(),
                in("rdx") NO_TIMEOUT,
                out("rcx") _,
                out("r11") _,
        )
    }

    if res < 0 {
        return Err(io::Error::from_raw_os_error(-res));
    }

    Ok(poll_fds)
}

#[repr(C)]
pub struct PollFD {
    fd: i32,
    events: i16,
    revents: i16,
}

const POLLIN: i16 = 0x1;
const POLLOUT: i16 = 0x4;
// const POLLHUP: i16 = 0x10;

impl PollFD {
    pub fn new(fd: BorrowedFd) -> Self {
        Self {
            fd: fd.as_raw_fd(),
            events: 0,
            revents: 0,
        }
    }

    /// Subscribe to POLLIN events
    pub fn poll_in(mut self) -> Self {
        self.events |= POLLIN;
        self
    }

    /// Subscribe to POLLOUT events
    pub fn poll_out(mut self) -> Self {
        self.events |= POLLOUT;
        self
    }

    /// Checks if POLLIN is ready
    pub fn is_readable(&self) -> bool {
        self.revents & POLLIN != 0
    }

    /// Checks if POLLOUT is ready
    pub fn is_writable(&self) -> bool {
        self.revents & POLLOUT != 0
    }
}
