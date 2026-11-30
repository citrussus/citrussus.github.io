use std::io;

use crate::{
    generate,
    inotify::{Inotify, event::InotifyEvent, mask::InotifyMask},
    parser::{BuildArgs, WatchArgs},
};

pub fn watch(WatchArgs { package, root, .. }: &WatchArgs) -> io::Result<()> {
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
        }
    }
}
