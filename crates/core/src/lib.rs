//! Pure domain logic for Target Harian.
//!
//! This crate holds types and calculations only: no egui, no SQLite, and no clock. Time and
//! entropy always arrive as parameters, which keeps `snapshot()` reproducible in tests.

mod action;
mod day;
mod id;
mod import;
mod model;
mod score;
mod stats;

pub use action::{record_action, ActionError};
pub use day::day_of;
pub use id::{EventId, IdParseError, TaskId};
pub use import::{
    import_csv, parse_days_text, DayEntry, Days, DaysTextError, ImportError, ImportOutcome,
    ImportRow,
};
pub use model::{Action, Card, CardStatus, Event, EventKind, Grade, Snapshot, Task, TaskKind};
pub use score::{grade_for, next_grade, snapshot, DEFAULT_ALPHA};
pub use stats::{
    active_days, category_scores, day_score, focus_minutes, last_seven, records, CategoryScore,
    DayScore, Records, WeekEntry,
};
