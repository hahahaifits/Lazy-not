//! Pure domain logic for Target Harian.
//!
//! This crate holds types and calculations only: no egui, no SQLite, and no clock. Time and
//! entropy always arrive as parameters, which keeps `snapshot()` reproducible in tests.

mod id;
mod model;
mod score;

pub use id::{EventId, TaskId};
pub use model::{Action, Card, CardStatus, Event, EventKind, Grade, Snapshot, Task, TaskKind};
pub use score::{grade_for, snapshot, DEFAULT_ALPHA};
