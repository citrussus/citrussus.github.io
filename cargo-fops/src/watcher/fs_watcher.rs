use std::{
    fs, io,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    str::FromStr,
};

use crate::watcher::inotify::{Inotify, mask::InotifyMask};

#[derive(Debug)]
pub struct FsWatcher {
    inotify: Inotify,
    wds: Vec<(PathBuf, i32)>,
    mask: InotifyMask,
}

impl FsWatcher {
    pub fn new(root: PathBuf) -> io::Result<Self> {
        let inotify = Inotify::new()?;
        let mask = InotifyMask::CLOSE_WRITE
            | InotifyMask::MODIFY
            | InotifyMask::MOVED_FROM
            | InotifyMask::MOVED_TO
            | InotifyMask::CREATE
            | InotifyMask::DELETE;

        let mut res = Self {
            inotify,
            wds: Vec::new(),
            mask,
        };
        res.watch_recursive(root)?;

        Ok(res)
    }

    pub fn handle_events(&mut self) -> io::Result<bool> {
        let mut should_rebuild = false;

        for event in self.inotify.events()?.into_iter() {
            let mask = event.mask();

            if (mask.contains(InotifyMask::CREATE | InotifyMask::IS_DIR)
                || mask.contains(InotifyMask::MOVED_TO | InotifyMask::IS_DIR))
                && let Some(name) = event.name()
                && let Some((parent, _)) = self.wds.iter().find(|(_, wd)| *wd == event.wd())
            {
                let mut path = parent.clone();
                path.push(name);

                self.watch_recursive(path)?;
            }

            if mask.contains(InotifyMask::IGNORED)
                && let Some(i) = self.wds.iter().position(|(_, wd)| *wd == event.wd())
            {
                self.wds.swap_remove(i);
            }

            should_rebuild = should_rebuild
                || event
                    .name()
                    .and_then(|s| s.to_str())
                    .and_then(|s| PathBuf::from_str(s).ok())
                    .is_some_and(is_source_file);
        }

        Ok(should_rebuild)
    }

    fn watch_recursive(&mut self, path: impl Into<PathBuf>) -> io::Result<()> {
        let path = path.into();
        let wd = self.inotify.watch(&path, self.mask)?;

        for res_entry in fs::read_dir(&path)? {
            let entry = res_entry?;

            if entry.file_type()?.is_dir() {
                self.watch_recursive(entry.path())?;
            }
        }

        self.wds.push((path, wd));

        Ok(())
    }
}

fn is_source_file(s: impl AsRef<Path>) -> bool {
    let extensions = ["rs", "toml", "html", "js", "css"];

    s.as_ref()
        .file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|filename| !filename.starts_with("."))
        && s.as_ref()
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| extensions.contains(&ext))
}

impl AsRawFd for FsWatcher {
    fn as_raw_fd(&self) -> std::os::unix::prelude::RawFd {
        self.inotify.as_raw_fd()
    }
}
