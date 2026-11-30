use std::{arch::asm, fs::File, io, os::fd::AsRawFd};

pub fn poll_for_inotify(fd: &File) -> io::Result<()> {
    const POLL: u32 = 7;
    const NFDS: i32 = 1;
    const NO_TIMEOUT: i32 = -1;

    let mut poll_fd = PollFD::new(fd.as_raw_fd(), 0).set_poll_in();

    let res: i32;

    unsafe {
        asm!(
            "syscall",
                inlateout("rax")POLL => res,
                in("rdi") &mut poll_fd,
                in("rsi") NFDS,
                in("rdx") NO_TIMEOUT,
                out("rcx") _,
                out("r11") _,
        )
    }

    if res < 0 {
        return Err(io::Error::from_raw_os_error(-res));
    }

    Ok(())
}

#[repr(C)]
struct PollFD {
    fd: i32,
    events: i16,
    revents: i16,
}

impl PollFD {
    pub fn new(fd: i32, events: i16) -> Self {
        Self {
            fd,
            events,
            revents: 0,
        }
    }

    /// Subscribe to POLLIN events
    pub fn set_poll_in(mut self) -> Self {
        const POLLIN: i16 = 0x0001;

        self.events |= POLLIN;
        self
    }
}
