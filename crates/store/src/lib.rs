//! SQLite storage for Target Harian: one local file, four tables, append-only events.
//!
//! Shape of the file, schema version 1: `template`, `task_harian`, `event`, `setting`.
//!
//! Two rules this crate keeps:
//!
//! - **No clock.** A timestamp always arrives as a value (in [`core::Event`] or as an argument);
//!   `chrono` is built without its `clock` feature, so reading the wall clock here would not even
//!   compile.
//! - **Append-only events.** `UPDATE` and `DELETE` on `event` are refused by triggers in the
//!   schema, and nothing in this crate offers a way to change or remove one. A correction is a new
//!   event, never an edit.
//!
//! `event.at` is stored as local wall-clock text `YYYY-MM-DD HH:MM:SS` with no zone column (owner
//! decision P-TZ-A, 2026-12-29). Sub-second digits are dropped on write; see [`Store::append_event`].
//!
//! This crate computes no score and stores no aggregate: it only hands [`DayData`] to
//! [`core::snapshot`].

mod error;
mod schema;
mod store;

pub use error::StoreError;
pub use schema::SCHEMA_VERSION;
pub use store::{
    ConnectionFlags, DayData, ImportPreview, ImportReport, MaterializeReport, NewDayTask,
    PreviewRow, Store, TemplateRecord,
};
