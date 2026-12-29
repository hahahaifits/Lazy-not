//! One running copy: a lock file next to the database.
//!
//! The file is locked with `std::fs::File::try_lock`, so a second launch finds the lock held and
//! exits before it opens a window, an icon, or the database (PLAN M5.1 R6). The file itself is
//! never deleted: removing a locked file would let two processes lock two different files, and the
//! operating system releases the handle when the process ends.

use std::fmt;
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

/// The lock file that belongs to a database file, e.g. `target-harian.lock`.
pub fn lock_path(database: &Path) -> PathBuf {
    database.with_extension("lock")
}

/// A held lock: dropping it closes the handle and with it the lock.
#[derive(Debug)]
pub struct Instance {
    /// Held only for its lock; the field has to stay alive as long as the app runs.
    _file: File,
}

/// Why a launch cannot continue.
#[derive(Debug)]
pub enum InstanceError {
    /// Another process, or another handle in this one, holds the lock.
    AlreadyRunning,
    /// The lock file could not be opened or locked.
    Io(io::Error),
}

impl fmt::Display for InstanceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InstanceError::AlreadyRunning => write!(formatter, "aplikasi sudah berjalan"),
            InstanceError::Io(error) => {
                write!(formatter, "berkas kunci tidak dapat dipakai: {error}")
            }
        }
    }
}

impl std::error::Error for InstanceError {}

/// Takes the lock at `path`, creating the file when it is missing.
pub fn acquire(path: &Path) -> Result<Instance, InstanceError> {
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(path)
        .map_err(InstanceError::Io)?;
    match file.try_lock() {
        Ok(()) => Ok(Instance { _file: file }),
        Err(TryLockError::WouldBlock) => Err(InstanceError::AlreadyRunning),
        Err(TryLockError::Error(error)) => Err(InstanceError::Io(error)),
    }
}
