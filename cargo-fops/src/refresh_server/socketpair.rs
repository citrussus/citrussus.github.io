use std::{arch::asm, fs::File, io, os::fd::FromRawFd};

pub fn socket_pair() -> io::Result<(File, File)> {
    const SOCKETPAIR: u32 = 53;
    const AF_UNIX: u32 = 1;

    const SOCK_SEQPACKET: u32 = 5;
    const SOCK_NONBLOCK: u32 = 0o4000;
    const SOCK_CLOEXEC: u32 = 0o2000000;

    const DEFAULT_PROTOCOL: u32 = 0;

    let mut sockets: [i32; 2] = [0; 2];
    let res: i32;

    unsafe {
        asm!(
            "syscall",
            inlateout("rax") SOCKETPAIR => res,
            in("rdi") AF_UNIX,
            in("rsi") SOCK_SEQPACKET | SOCK_NONBLOCK | SOCK_CLOEXEC,
            in("rdx") DEFAULT_PROTOCOL,
            in("r10") sockets.as_mut_ptr(),
            out("rcx") _,
            out("r11") _,
        )
    }

    if res < 0 {
        return Err(io::Error::from_raw_os_error(-res));
    }

    let sockets = unsafe { (File::from_raw_fd(sockets[0]), File::from_raw_fd(sockets[1])) };

    Ok(sockets)
}
