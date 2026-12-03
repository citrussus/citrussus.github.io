use std::time::Duration;

pub type TimeT = i64;

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Timespec {
    secs: TimeT,
    nanosecs: TimeT,
}

impl Timespec {
    pub const ZERO: Self = Self::new(0, 0);

    pub const fn new(secs: TimeT, nanosecs: TimeT) -> Self {
        Self { secs, nanosecs }
    }
}

impl From<Duration> for Timespec {
    fn from(value: Duration) -> Self {
        Self {
            secs: value.as_secs() as TimeT,
            nanosecs: value.as_nanos() as TimeT,
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ITimerSpec {
    interval: Timespec,
    value: Timespec,
}

impl ITimerSpec {
    pub const ZERO: Self = Self::new(Timespec::ZERO, Timespec::ZERO);

    pub const fn new(interval: Timespec, value: Timespec) -> Self {
        Self { interval, value }
    }

    pub fn oneshot(value: Timespec) -> Self {
        Self {
            interval: Timespec::ZERO,
            value,
        }
    }
}
