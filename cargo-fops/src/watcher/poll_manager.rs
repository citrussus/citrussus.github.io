use std::{
    io,
    os::fd::{AsRawFd, RawFd},
};

use thiserror::Error;

use crate::watcher::poll::{
    poll,
    pollfd::{PollEvents, PollFD, PollRevents},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionID(u32);

impl SubscriptionID {
    pub const fn new(id: u32) -> Self {
        Self(id)
    }
}

#[derive(Debug)]
struct Subscription {
    id: SubscriptionID,
    fd: RawFd,
    events: PollEvents,
}

impl Subscription {
    pub const fn new(id: SubscriptionID, fd: RawFd, events: PollEvents) -> Self {
        Self { id, fd, events }
    }

    pub const fn id(&self) -> SubscriptionID {
        self.id
    }

    pub const fn fd(&self) -> RawFd {
        self.fd
    }

    pub const fn events(&self) -> PollEvents {
        self.events
    }
}

#[derive(Debug)]
pub struct PollResponse {
    id: SubscriptionID,
    revents: PollRevents,
}

impl PollResponse {
    pub const fn new(id: SubscriptionID, revents: PollRevents) -> Self {
        Self { id, revents }
    }

    pub const fn id(&self) -> SubscriptionID {
        self.id
    }

    pub const fn revents(&self) -> PollRevents {
        self.revents
    }
}

#[derive(Debug)]
pub struct PollManager {
    next_id: u32,
    subscriptions: Vec<Subscription>,
}

#[derive(Debug, Error)]
#[error("ID already exists")]
pub struct IDAlreadyExists;

impl PollManager {
    pub const fn new() -> Self {
        Self {
            next_id: 0,
            subscriptions: Vec::new(),
        }
    }

    pub fn subscribe_with_id(
        &mut self,
        poll_fd: &PollFD,
        id: SubscriptionID,
    ) -> Result<(), IDAlreadyExists> {
        if self
            .subscriptions
            .iter()
            .any(|subscription| subscription.id() == id)
        {
            return Err(IDAlreadyExists);
        }

        let subscription = Subscription::new(id, poll_fd.as_raw_fd(), poll_fd.events());

        self.subscriptions.push(subscription);

        Ok(())
    }

    pub fn subscribe(&mut self, event: &PollFD) -> SubscriptionID {
        let mut id = self.next_id;

        while self.subscribe_with_id(event, SubscriptionID(id)).is_err() {
            id += 1;
        }

        self.next_id = id + 1;
        SubscriptionID(id)
    }

    pub fn unsubscribe(&mut self, event: SubscriptionID) -> Option<()> {
        let i = self
            .subscriptions
            .iter()
            .position(|subscription| subscription.id() == event)?;
        self.subscriptions.remove(i);

        Some(())
    }

    pub fn next_events(&mut self) -> io::Result<Vec<PollResponse>> {
        let mut fds = self
            .subscriptions
            .iter()
            .map(|subscription| PollFD::new(subscription.fd(), subscription.events()))
            .collect::<Vec<_>>();

        poll(&mut fds)?;

        Ok(fds
            .into_iter()
            .enumerate()
            .filter_map(|(i, poll_fd)| {
                if poll_fd.revents().is_any() {
                    return Some(PollResponse::new(
                        self.subscriptions[i].id,
                        poll_fd.revents(),
                    ));
                }
                None
            })
            .collect())
    }
}

impl Default for PollManager {
    fn default() -> Self {
        Self::new()
    }
}
