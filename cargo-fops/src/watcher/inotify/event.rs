use std::ffi::{OsStr, OsString};

use crate::watcher::inotify::mask::InotifyMask;

#[derive(Debug)]
pub struct InotifyEvent {
    watch_descriptor: i32,
    mask: InotifyMask,
    name: Option<OsString>,
}

impl InotifyEvent {
    pub fn name(&self) -> Option<&OsStr> {
        self.name.as_deref()
    }

    pub const fn mask(&self) -> InotifyMask {
        self.mask
    }

    pub const fn wd(&self) -> i32 {
        self.watch_descriptor
    }
}

impl InotifyEvent {
    pub const fn new(watch_descriptor: i32, mask: InotifyMask, name: Option<OsString>) -> Self {
        Self {
            watch_descriptor,
            mask,
            name,
        }
    }
}
