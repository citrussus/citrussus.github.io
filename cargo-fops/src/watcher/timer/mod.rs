pub mod itimerspec;

use std::{
    arch::asm,
    fs::File,
    io::{self, Read},
    os::fd::{AsRawFd, FromRawFd},
    time::Duration,
};

use crate::watcher::timer::itimerspec::ITimerSpec;

pub struct TimerFD {
    file: File,
}

impl TimerFD {
    pub fn new() -> io::Result<Self> {
        const TIMERFD_CREATE: u32 = 283;
        const CLOCK_MONOTONIC: i32 = 1;
        const TFD_NONBLOCK: i32 = 0o4000;

        let res: i32;
        unsafe {
            asm!(
                "syscall",
                    inlateout("rax") TIMERFD_CREATE => res,
                    in("rdi") CLOCK_MONOTONIC,
                    in("rsi") TFD_NONBLOCK,
                    out("rcx") _,
                    out("r11") _,
            )
        }

        if res < 0 {
            return Err(io::Error::from_raw_os_error(-res));
        }

        let file = unsafe { File::from_raw_fd(res) };
        Ok(Self { file })
    }

    pub fn start_or_reset(&mut self, duration: Duration) -> io::Result<()> {
        const TIMERFD_SETTIME: u32 = 286;
        const FLAGS: u32 = 0;
        let itimer = ITimerSpec::oneshot(duration.into());
        let mut old_itimer = ITimerSpec::ZERO;

        let res: i32;
        unsafe {
            asm!(
                "syscall",
                    inlateout("rax") TIMERFD_SETTIME => res,
                    in("rdi") self.file.as_raw_fd(),
                    in("rsi") FLAGS,
                    in("rdx") &itimer,
                    in("r10") &mut old_itimer,
                    out("rcx") _,
                    out("r11") _,
            )
        }

        if res < 0 {
            return Err(io::Error::from_raw_os_error(-res));
        }

        Ok(())
    }

    pub fn expire(&mut self) -> io::Result<u64> {
        let mut bytes = [0u8; 8];
        let n = self.file.read(&mut bytes)?;

        if n != 8 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!("timerfd returned less bytes than expected ({n})"),
            ));
        }

        Ok(u64::from_ne_bytes(bytes))
    }
}

impl AsRawFd for TimerFD {
    fn as_raw_fd(&self) -> std::os::unix::prelude::RawFd {
        self.file.as_raw_fd()
    }
}
