pub mod event;
pub mod mask;

use std::{
    arch::asm,
    ffi::{CStr, CString, OsStr},
    fmt::Debug,
    fs::File,
    io::{self, Read},
    os::{
        fd::{AsFd, AsRawFd, FromRawFd},
        unix::ffi::OsStrExt,
    },
    path::Path,
};

use crate::inotify::{event::InotifyEvent, mask::InotifyMask};
use crate::poll::poll_for_read;

#[derive(Debug)]
pub struct Inotify {
    fd: File,
}

impl Inotify {
    /// Initialize a new inotify instance
    pub fn new() -> io::Result<Self> {
        const INOTIFY_INIT1: u32 = 294;
        const IN_NONBLOCK: i32 = 1 << 11;

        let fd: i32;
        unsafe {
            asm! {
                "syscall",
                inlateout("rax") INOTIFY_INIT1 => fd,
                in("rdi") IN_NONBLOCK,
                lateout("rcx") _,
                lateout("r11") _,
            }
        }

        if fd < 0 {
            return Err(io::Error::from_raw_os_error(-fd));
        }

        Ok(Self {
            fd: unsafe { File::from_raw_fd(fd) },
        })
    }

    /// Add a watched file or directory to the inotify instance returning the watch descriptor
    pub fn watch(&mut self, path: impl AsRef<Path>, mask: InotifyMask) -> io::Result<i32> {
        const INOTIFY_ADD_WATCH: u32 = 254;

        let path = CString::new(path.as_ref().as_os_str().as_encoded_bytes())?;

        let wd: i32;
        unsafe {
            asm! {
                "syscall",
                inlateout("rax") INOTIFY_ADD_WATCH => wd,
                in("rdi") self.fd.as_raw_fd(),
                in("rsi") path.as_ptr(),
                in("rdx") mask.as_bits(),
                lateout("rcx") _,
                lateout("r11") _,
            }
        }

        if wd < 0 {
            return Err(io::Error::from_raw_os_error(-wd));
        }

        Ok(wd)
    }

    /// Waits for the next batch of inotify events
    pub fn wait_for_events(&mut self) -> io::Result<Vec<InotifyEvent>> {
        poll_for_read(&[self.fd.as_fd()])?;

        const BUFSIZE: usize = 2048;

        let mut events = Vec::<InotifyEvent>::new();
        let mut buf = [0u8; BUFSIZE];

        loop {
            // Populate buffer
            let bytes_read = loop {
                let res = self.fd.read(&mut buf);

                match res {
                    Ok(bytes_read) => break bytes_read,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                        continue;
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        return Ok(events);
                    }
                    Err(e) => return Err(e),
                };
            };

            // Parse all available events
            let mut start = 0;
            while start < bytes_read {
                let header = InotifyHeader::from_bytes(&buf[start..start + 16].try_into().unwrap());
                start += 16;

                let name = OsStr::from_bytes(
                    CStr::from_bytes_until_nul(&buf[start..start + header.len()])
                        .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?
                        .to_bytes(),
                )
                .to_os_string();
                start += header.len();

                let event = InotifyEvent::new(header.watch_descriptor(), header.mask(), name);
                events.push(event);
            }
        }
    }
}

#[derive(Debug)]
struct InotifyHeader {
    watch_descriptor: i32,
    mask: InotifyMask,
    // cookie: u32,
    len: u32,
}

impl InotifyHeader {
    pub fn from_bytes(bytes: &[u8; 16]) -> Self {
        Self {
            watch_descriptor: i32::from_ne_bytes(bytes[0..4].try_into().unwrap()),
            mask: InotifyMask::new(u32::from_ne_bytes(bytes[4..8].try_into().unwrap())),
            // cookie: u32::from_ne_bytes(bytes[8..12].try_into().unwrap()),
            len: u32::from_ne_bytes(bytes[12..16].try_into().unwrap()),
        }
    }

    pub fn watch_descriptor(&self) -> i32 {
        self.watch_descriptor
    }
    pub fn mask(&self) -> InotifyMask {
        self.mask
    }
    pub fn len(&self) -> usize {
        self.len as usize
    }
}
