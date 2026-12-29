//! Versioned schema: one SQL block per version step, applied inside a transaction.
//!
//! `PRAGMA user_version` holds the version of the file. A file whose version is higher than
//! [`SCHEMA_VERSION`] is refused, never silently ignored: an older program writing into a newer
//! schema is how data gets lost.

use rusqlite::Connection;

use crate::error::{database, StoreError};

/// Schema version this program writes and understands.
pub const SCHEMA_VERSION: i64 = 1;

/// One migration per version step: `MIGRATIONS[n]` upgrades version `n` to version `n + 1`.
const MIGRATIONS: &[&str] = &[MIGRATION_1];

/// Version 1: the four tables, the append-only triggers, and the starting settings.
///
/// Invariants that must survive a release build live here as `CHECK` constraints rather than as
/// debug-only assertions: `weight >= 1`, `target >= 1` for `count`/`duration`, and the sign of
/// `event.value` per event kind (a `correction` may only be negative, a `progress` only positive,
/// `start`/`pause` exactly zero).
const MIGRATION_1: &str = r#"
CREATE TABLE template (
  id       TEXT PRIMARY KEY NOT NULL,
  title    TEXT NOT NULL,
  category TEXT NOT NULL,
  kind     TEXT NOT NULL CHECK (kind IN ('check','count','duration')),
  target   INTEGER NOT NULL DEFAULT 0 CHECK (target >= 0),
  unit     TEXT,
  due_time TEXT,
  weight   INTEGER NOT NULL DEFAULT 1 CHECK (weight >= 1),
  days     TEXT NOT NULL DEFAULT '',           -- raw `days` text; interpreted by the CSV import
  CHECK (kind = 'check' OR target >= 1)
);
CREATE TABLE task_harian (
  id          TEXT PRIMARY KEY NOT NULL,
  template_id TEXT NOT NULL REFERENCES template(id) ON DELETE RESTRICT,
  day         TEXT NOT NULL,                    -- Hari label (YYYY-MM-DD) chosen by the caller
  title       TEXT NOT NULL,
  category    TEXT NOT NULL,
  kind        TEXT NOT NULL CHECK (kind IN ('check','count','duration')),
  target      INTEGER NOT NULL DEFAULT 0 CHECK (target >= 0),
  unit        TEXT,
  due_time    TEXT,
  weight      INTEGER NOT NULL DEFAULT 1 CHECK (weight >= 1),
  UNIQUE (template_id, day),
  CHECK (kind = 'check' OR target >= 1)
);
CREATE TABLE event (
  id      TEXT PRIMARY KEY NOT NULL,
  task_id TEXT NOT NULL REFERENCES task_harian(id) ON DELETE RESTRICT,
  at      TEXT NOT NULL,                        -- 'YYYY-MM-DD HH:MM:SS' local wall clock (P-TZ-A)
  kind    TEXT NOT NULL CHECK (kind IN ('progress','start','pause','correction')),
  value   INTEGER NOT NULL DEFAULT 0,
  CHECK ((kind = 'progress'   AND value > 0)
      OR (kind = 'correction' AND value < 0)
      OR (kind IN ('start','pause') AND value = 0))
);
CREATE TABLE setting (
  key   TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL
);
CREATE TRIGGER event_no_update BEFORE UPDATE ON event
BEGIN SELECT RAISE(ABORT, 'event is append-only'); END;
CREATE TRIGGER event_no_delete BEFORE DELETE ON event
BEGIN SELECT RAISE(ABORT, 'event is append-only'); END;
-- `INSERT OR REPLACE` deletes the conflicting row first, and SQLite only fires delete triggers
-- for that delete when `PRAGMA recursive_triggers` is on. Refusing the insert itself keeps the
-- file append-only even on a connection that never set the pragma.
CREATE TRIGGER event_no_duplicate_id BEFORE INSERT ON event
WHEN EXISTS (SELECT 1 FROM event WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, 'event is append-only'); END;
INSERT INTO setting (key, value) VALUES ('day_start_hour', '4');
"#;

/// Brings the connection's file up to [`SCHEMA_VERSION`].
///
/// Idempotent: a file that is already current is left alone, so reopening the app runs no work.
/// All steps of one upgrade share a transaction: either the version bump and the DDL both land,
/// or neither does.
pub(crate) fn migrate(conn: &Connection) -> Result<(), StoreError> {
    let found = read_version(conn)?;
    if found > SCHEMA_VERSION {
        return Err(StoreError::UnknownSchemaVersion {
            found,
            known: SCHEMA_VERSION,
        });
    }
    if found == SCHEMA_VERSION {
        return Ok(());
    }

    let tx = conn
        .unchecked_transaction()
        .map_err(|error| database("mulai migrasi", error))?;
    // Re-read inside the transaction: another connection may have migrated between the first read
    // and this point.
    let current = read_version(&tx)?;
    for (index, sql) in MIGRATIONS.iter().enumerate() {
        let target = index as i64 + 1;
        if current >= target {
            continue;
        }
        tx.execute_batch(sql)
            .map_err(|error| database("jalankan migrasi", error))?;
        // `PRAGMA user_version = n` cannot be parameterised; `n` is a program constant here.
        tx.pragma_update(None, "user_version", target)
            .map_err(|error| database("tulis versi skema", error))?;
    }
    tx.commit()
        .map_err(|error| database("selesaikan migrasi", error))
}

/// The schema version stored in the file's header.
fn read_version(conn: &Connection) -> Result<i64, StoreError> {
    conn.pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|error| database("baca versi skema", error))
}
