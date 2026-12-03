pub mod inotify;
pub mod poll;
pub mod timer;

pub mod fs_watcher;
pub mod poll_manager;
pub mod refresh_server;

use std::{io, os::fd::AsRawFd, time::Duration};

use thiserror::Error;

use crate::{
    parser::WatchArgs,
    runner,
    watcher::{
        fs_watcher::FsWatcher,
        poll::pollfd::{PollEvents, PollFD},
        poll_manager::{IDAlreadyExists, PollManager},
        refresh_server::RefreshServer,
        timer::TimerFD,
    },
};

#[derive(Debug, Error)]
pub enum WatchError {
    #[error("(io) {0}")]
    Io(#[from] io::Error),
    #[error("(poll_manager) {0}")]
    DuplicatePoll(#[from] IDAlreadyExists),
}

pub fn watch(WatchArgs { package, root, .. }: &WatchArgs) -> Result<(), WatchError> {
    let mut manager = PollManager::new();

    let mut fs_watcher = FsWatcher::new(root.clone())?;
    let poll_fs_watcher = PollFD::new(fs_watcher.as_raw_fd(), PollEvents::new().listen_readable());

    let mut run_debounce = TimerFD::new()?;
    let poll_run_debounce = PollFD::new(
        run_debounce.as_raw_fd(),
        PollEvents::new().listen_readable(),
    );

    let mut refresh_server = RefreshServer::bind("127.0.0.1:6768")?;
    let poll_refresh_server = PollFD::new(
        refresh_server.as_raw_fd(),
        PollEvents::new().listen_readable(),
    );

    let fs_sub = manager.subscribe(&poll_fs_watcher);
    let run_sub = manager.subscribe(&poll_run_debounce);
    let refresh_sub = manager.subscribe(&poll_refresh_server);

    loop {
        for event in manager.next_events()? {
            let id = event.id();
            let revents = event.revents();
            if id == fs_sub && revents.is_readable() {
                let should_rebuild = fs_watcher.handle_events()?;
                if should_rebuild {
                    run_debounce.start_or_reset(Duration::from_millis(200))?;
                }
            } else if id == run_sub && revents.is_readable() {
                run_debounce.expire()?;

                runner::run(false, package.as_deref())?;
                // refresh_server.publish_refresh()?;
            } else if id == refresh_sub && revents.is_readable() {
                for (poll_fd, stream) in refresh_server.handle_incoming()? {
                    let new_id = manager.subscribe(&poll_fd);
                    refresh_server.subscribe(new_id, stream);
                }
            } else if refresh_server.contains(&id) {
                let should_unsubscribe = refresh_server.handle_connection(id, revents)?;
                if should_unsubscribe {
                    manager.unsubscribe(id);
                }
            } else {
                eprintln!("Received unhandled event: {event:?}");
            }
        }
    }
}
