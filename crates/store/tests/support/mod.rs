//! Shared fixtures for the `store` integration tests.
//!
//! Times are always built from constants: the store never reads a clock, and neither do its tests.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use core::{Event, EventId, EventKind, Task, TaskId, TaskKind};
use store::TemplateRecord;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A fresh `.sqlite` path under the temp directory. The caller removes the file.
pub fn temp_db_path(name: &str) -> PathBuf {
    let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-store-{pid}-{unique}-{name}.sqlite",
        pid = std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    path
}

/// Removes the test database, so a run leaves nothing behind.
///
/// Windows refuses to delete a file that still has an open handle, so every `Store` and raw
/// connection must be dropped before this call; the short retry covers the OS releasing the last
/// handle just after a `Connection` is dropped.
pub fn remove_db(path: &Path) {
    for _ in 0..10 {
        if std::fs::remove_file(path).is_ok() || !path.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// A raw connection with the same per-connection switches `Store` sets.
///
/// The append-only guard around `INSERT OR REPLACE` depends on recursive triggers being enabled,
/// so a raw test connection must enable them too; otherwise it would test a different file.
pub fn raw(path: &Path) -> rusqlite::Connection {
    let conn = rusqlite::Connection::open(path).expect("open a raw connection");
    conn.pragma_update(None, "foreign_keys", true)
        .expect("foreign_keys can be set");
    conn.pragma_update(None, "recursive_triggers", true)
        .expect("recursive_triggers can be set");
    conn
}

/// A raw connection with none of the switches `Store` sets: what a foreign tool would see.
///
/// Only the schema itself can hold the append-only rule shut here, because no pragma is enabled
/// on this connection.
pub fn raw_plain(path: &Path) -> rusqlite::Connection {
    rusqlite::Connection::open(path).expect("open a raw connection")
}

pub fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("fixture date is valid")
}

pub fn time(hour: u32, minute: u32, second: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, minute, second).expect("fixture time is valid")
}

/// A timestamp on 2026-12-29, the day the fixtures use.
pub fn stamp(hour: u32, minute: u32, second: u32) -> NaiveDateTime {
    date(2026, 12, 29)
        .and_hms_opt(hour, minute, second)
        .expect("fixture timestamp is valid")
}

pub fn template(id_millis: u64, title: &str, kind: TaskKind, target: u32) -> TemplateRecord {
    TemplateRecord {
        id: TaskId::new(id_millis, 0),
        title: title.to_string(),
        category: "Umum".to_string(),
        kind,
        target,
        unit: None,
        due_time: None,
        weight: 1,
        days: String::new(),
    }
}

pub fn task(id_millis: u64, title: &str, kind: TaskKind, target: u32) -> Task {
    Task {
        id: TaskId::new(id_millis, 0),
        title: title.to_string(),
        category: "Umum".to_string(),
        kind,
        target,
        weight: 1,
        due_time: None,
    }
}

pub fn event(id_millis: u64, task_id: TaskId, at: NaiveDateTime, kind: EventKind) -> Event {
    Event {
        id: EventId::new(id_millis, 0),
        task_id,
        at,
        kind,
    }
}
