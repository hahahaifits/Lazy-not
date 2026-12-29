//! Typed failures of the store. No `String` errors, no panics.

use std::fmt;

use core::TaskId;

/// Why a store operation could not complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// SQLite rejected the statement or the connection: a `CHECK`/`UNIQUE`/foreign-key violation,
    /// a refused `event` edit, or a file that cannot be read.
    Database {
        operation: &'static str,
        message: String,
    },
    /// The file was written by a newer program than this one; opening it would lose data.
    UnknownSchemaVersion { found: i64, known: i64 },
    /// An import needs exactly one caller-made id per valid row; the counts differed.
    IdCount { rows: usize, ids: usize },
    /// A day's copy was asked for a template that is not in the file; nothing was written.
    MissingTemplate { id: TaskId },
    /// An edit named a template that is not in the file; nothing was written.
    UnknownTemplate { id: TaskId },
    /// Text read back from the database does not mean what its column promises.
    Corrupt { what: &'static str, message: String },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Database { operation, message } => {
                write!(f, "database menolak {operation}: {message}")
            }
            StoreError::UnknownSchemaVersion { found, known } => write!(
                f,
                "versi skema {found} lebih baru dari yang dikenal program ini ({known}); perbarui aplikasi"
            ),
            StoreError::IdCount { rows, ids } => write!(
                f,
                "jumlah id ({ids}) tidak sama dengan jumlah baris sah ({rows})"
            ),
            StoreError::MissingTemplate { id } => write!(
                f,
                "template {id} tidak ada di database; tidak ada task yang dibuat untuk Hari ini"
            ),
            StoreError::UnknownTemplate { id } => {
                write!(f, "template {id} tidak ada di database; tidak ada yang diubah")
            }
            StoreError::Corrupt { what, message } => {
                write!(f, "{what} di database rusak: {message}")
            }
        }
    }
}

impl std::error::Error for StoreError {}

/// Wraps a rusqlite failure with the operation that caused it.
pub(crate) fn database(operation: &'static str, error: rusqlite::Error) -> StoreError {
    StoreError::Database {
        operation,
        message: error.to_string(),
    }
}
