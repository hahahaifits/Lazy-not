//! Canonical UUIDv7 identifiers.
//!
//! The timestamp and the entropy counter are injected by the caller; this module never reads the
//! system clock or a random source.

use std::fmt;
use std::str::FromStr;

use uuid::{Timestamp, Uuid};

/// Bits of the UUIDv7 `rand_a` field used as a monotonic counter inside one millisecond.
const COUNTER_BITS: u8 = 12;
/// Mask for the counter bits above, so a caller-supplied entropy value cannot leak into `rand_b`.
const COUNTER_MASK: u128 = (1 << COUNTER_BITS) - 1;

fn uuid_v7(millis: u64, entropy: u128) -> Uuid {
    let seconds = millis / 1_000;
    let subsec_nanos = ((millis % 1_000) * 1_000_000) as u32;
    let timestamp =
        Timestamp::from_unix_time(seconds, subsec_nanos, entropy & COUNTER_MASK, COUNTER_BITS);
    Uuid::new_v7(timestamp)
}

/// Why canonical UUIDv7 text could not be read back into an id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdParseError {
    /// The text is not a canonical UUID: exactly 36 lowercase hexadecimal digits in the
    /// hyphenated `8-4-4-4-12` layout.
    Malformed,
    /// The text is a UUID, but its version is not 7.
    NotVersion7 { version: usize },
}

impl fmt::Display for IdParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdParseError::Malformed => {
                f.write_str("teks id bukan UUID kanonik ber-hyphen 36 karakter")
            }
            IdParseError::NotVersion7 { version } => {
                write!(f, "id UUID versi {version}; id harus UUID versi 7")
            }
        }
    }
}

impl std::error::Error for IdParseError {}

macro_rules! uuid_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(Uuid);

        impl $name {
            /// Builds the identifier from a Unix timestamp in milliseconds and a 12-bit entropy
            /// counter. Both inputs are supplied by the caller.
            ///
            /// Values above `4095` in `entropy` are masked, so equal milliseconds stay sortable.
            pub fn new(millis: u64, entropy: u128) -> Self {
                Self(uuid_v7(millis, entropy))
            }

            /// The underlying UUID.
            pub fn as_uuid(&self) -> &Uuid {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = IdParseError;

            /// Reads the identifier back from its `Display` text.
            ///
            /// Only canonical text is accepted: lowercase hyphenated `8-4-4-4-12`, version 7. Any
            /// other spelling (simple, braced, URN, uppercase, padded) and any other UUID version
            /// is rejected, so a rewritten id cannot masquerade as a fresh one.
            fn from_str(text: &str) -> Result<Self, Self::Err> {
                let uuid = Uuid::parse_str(text).map_err(|_| IdParseError::Malformed)?;
                if uuid.to_string() != text {
                    return Err(IdParseError::Malformed);
                }
                match uuid.get_version_num() {
                    7 => Ok(Self(uuid)),
                    version => Err(IdParseError::NotVersion7 { version }),
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

uuid_id! {
    /// Identifier of a `Task` / `task_harian`.
    TaskId
}

uuid_id! {
    /// Identifier of one `Event` in the append-only log.
    EventId
}
