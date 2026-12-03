use std::{
    fmt::Debug,
    ops::{BitAnd, BitOr, Deref, Not},
};

#[derive(PartialEq, Eq, Clone, Copy)]
pub struct InotifyMask(u32);

macro_rules! debug_bitflag {
    ($self:ident, $flags:ident, $($name:ident),* $(,)?) => {
        $(
            if $self.contains(Self::$name) {
                $flags.entry(&stringify!($name));
            }
        )*
    };
}

impl InotifyMask {
    /// File was accessed
    pub const ACCESS: Self = Self(0x00000001);
    /// File was modified
    pub const MODIFY: Self = Self(0x00000002);
    /// Metadata changed
    pub const ATTRIB: Self = Self(0x00000004);
    /// Writable file was closed
    pub const CLOSE_WRITE: Self = Self(0x00000008);
    /// Unwritable file closed
    pub const CLOSE_NOWRITE: Self = Self(0x00000010);
    /// File was opened
    pub const OPEN: Self = Self(0x00000020);
    /// File was moved from X
    pub const MOVED_FROM: Self = Self(0x00000040);
    /// File was moved to Y
    pub const MOVED_TO: Self = Self(0x00000080);
    /// Subfile was created
    pub const CREATE: Self = Self(0x00000100);
    /// Subfile was deleted
    pub const DELETE: Self = Self(0x00000200);
    /// Self was deleted
    pub const DELETE_SELF: Self = Self(0x00000400);
    /// Self was moved
    pub const MOVE_SELF: Self = Self(0x00000800);

    /// All (writable) Events
    pub const ALL: Self = Self::ACCESS
        .union(Self::MODIFY)
        .union(Self::ATTRIB)
        .union(Self::CLOSE_WRITE)
        .union(Self::CLOSE_NOWRITE)
        .union(Self::OPEN)
        .union(Self::MOVED_FROM)
        .union(Self::MOVED_TO)
        .union(Self::CREATE)
        .union(Self::DELETE)
        .union(Self::DELETE_SELF)
        .union(Self::MOVE_SELF);

    /// File was ignored
    pub const IGNORED: Self = Self(0x00008000);

    /// Event occurred against dir
    pub const IS_DIR: Self = Self(0x40000000);

    pub const fn new(flags: u32) -> Self {
        Self(flags)
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn intersect(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    pub const fn invert(self) -> Self {
        Self(!self.0)
    }

    pub const fn as_bits(self) -> u32 {
        self.0
    }
}

impl Debug for InotifyMask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("InotifyMask(")?;

        let mut flags = f.debug_list();

        debug_bitflag!(
            self,
            flags,
            ACCESS,
            MODIFY,
            ATTRIB,
            CLOSE_WRITE,
            CLOSE_NOWRITE,
            OPEN,
            MOVED_FROM,
            MOVED_TO,
            CREATE,
            DELETE,
            DELETE_SELF,
            MOVE_SELF,
        );

        flags.finish()?;

        f.write_str(")")
    }
}

impl BitOr for InotifyMask {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl BitAnd for InotifyMask {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        self.intersect(rhs)
    }
}

impl Not for InotifyMask {
    type Output = Self;

    fn not(self) -> Self::Output {
        self.invert()
    }
}

impl Deref for InotifyMask {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
