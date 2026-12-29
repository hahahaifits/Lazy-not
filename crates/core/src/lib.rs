//! Pure domain logic for Target Harian.
//!
//! This crate holds types and calculations only: no egui, no SQLite, and no clock. Time and
//! entropy always arrive as parameters, which keeps `snapshot()` reproducible in tests.

mod action;
mod id;
mod import;
mod model;
mod score;

pub use action::{record_action, ActionError};
pub use id::{EventId, IdParseError, TaskId};
pub use import::{import_csv, DayEntry, Days, ImportError, ImportOutcome, ImportRow};
pub use model::{Action, Card, CardStatus, Event, EventKind, Grade, Snapshot, Task, TaskKind};
pub use score::{grade_for, snapshot, DEFAULT_ALPHA};
