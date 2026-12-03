pub mod pollfd;

use std::{arch::asm, io};

use crate::watcher::poll::pollfd::PollFD;

pub fn poll(fds: &mut [PollFD]) -> io::Result<()> {
    const POLL: u32 = 7;
    const NO_TIMEOUT: i32 = -1;

    let res: i32;

    unsafe {
        asm!(
            "syscall",
                inlateout("rax")POLL => res,
                in("rdi") fds.as_mut_ptr(),
                in("rsi") fds.len(),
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
