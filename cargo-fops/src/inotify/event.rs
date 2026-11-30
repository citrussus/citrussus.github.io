use std::ffi::{OsStr, OsString};

use crate::inotify::mask::InotifyMask;

#[derive(Debug)]
pub struct InotifyEvent {
    watch_descriptor: i32,
    mask: InotifyMask,
    name: OsString,
}

impl InotifyEvent {
    pub fn name(&self) -> &OsStr {
        &self.name
    }

    pub fn mask(&self) -> InotifyMask {
        self.mask
    }

    pub fn wd(&self) -> i32 {
        self.watch_descriptor
    }
}

impl InotifyEvent {
    pub fn new(watch_descriptor: i32, mask: InotifyMask, name: OsString) -> Self {
        Self {
            watch_descriptor,
            mask,
            name,
        }
    }
}
