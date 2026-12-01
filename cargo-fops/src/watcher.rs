use std::{io, process::exit, sync::mpsc::SendError, thread};

use thiserror::Error;

use crate::{
    generate,
    inotify::{Inotify, event::InotifyEvent, mask::InotifyMask},
    parser::{BuildArgs, WatchArgs},
    refresh_server::{self, RefreshCommand},
};

#[derive(Debug, Error)]
pub enum WatchError {
    #[error("(io) {0}")]
    Io(#[from] io::Error),
    #[error("(sender) {0}")]
    Send(#[from] SendError<RefreshCommand>),
}

pub fn watch(WatchArgs { package, root, .. }: &WatchArgs) -> Result<(), WatchError> {
    let (mut handle, server) = refresh_server::new()?;

    thread::spawn(move || {
        if let Err(e) = server.run() {
            eprintln!("server error: {e}");
            exit(1);
        }
    });

    let mut inotify = Inotify::new()?;
    inotify.watch(root, InotifyMask::CLOSE_WRITE | InotifyMask::MOVED_TO)?;

    let build_args = BuildArgs {
        package: package.clone(),
        is_release: false,
    };

    let filter = |event: InotifyEvent| event.name().to_string_lossy().ends_with(".rs");

    generate(&build_args)?;
    loop {
        let events = inotify.wait_for_events()?;
        if events.into_iter().any(filter) {
            generate(&build_args)?;
            handle.refresh()?;
        }
    }
}
