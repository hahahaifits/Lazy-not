//! The only place that reads and writes the SQLite file.

use std::collections::HashSet;
use std::path::Path;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use core::{
    Days, Event, EventId, EventKind, IdParseError, ImportError, ImportOutcome, ImportRow, Task,
    TaskId, TaskKind,
};
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::{database, StoreError};
use crate::schema;

/// How a Hari label is written: `YYYY-MM-DD`, chosen by the caller.
const DAY_FORMAT: &str = "%Y-%m-%d";
/// How `event.at` is written: local wall clock, whole seconds (P-TZ-A).
const TIMESTAMP_FORMAT: &str = "%Y-%m-%d %H:%M:%S";
/// How a due time is written: `HH:MM:SS`.
const TIME_FORMAT: &str = "%H:%M:%S";

/// One `template` row: the reusable definition a day's tasks are copied from.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateRecord {
    pub id: TaskId,
    pub title: String,
    pub category: String,
    pub kind: TaskKind,
    pub target: u32,
    pub unit: Option<String>,
    pub due_time: Option<NaiveTime>,
    pub weight: u32,
    /// Raw text of the `days` column. Ranges, dates, and `;` lists are interpreted by the CSV
    /// import, not here.
    pub days: String,
}

/// Everything one Hari needs for `core::snapshot`, read in a single call.
///
/// Both halves come from the same read snapshot, so a caller can never combine yesterday's tasks
/// with today's events.
#[derive(Debug, Clone, PartialEq)]
pub struct DayData {
    pub tasks: Vec<Task>,
    pub events: Vec<Event>,
}

/// The per-connection switches this crate depends on, read back for diagnostics and tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionFlags {
    pub foreign_keys: bool,
    pub recursive_triggers: bool,
}

/// One valid import row with the answer to "is this row already in the file?".
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewRow {
    pub row: ImportRow,
    /// True when a `template` row with the same `(title, category)` pair is stored.
    pub already_stored: bool,
}

/// What an import would do. A preview writes nothing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImportPreview {
    /// The valid rows, in file order.
    pub rows: Vec<PreviewRow>,
    /// The rejected rows, in file order, each with its physical line number.
    pub errors: Vec<ImportError>,
}

/// What one apply pass did: rows written, rows left alone because they were already there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportReport {
    pub written: usize,
    pub skipped: usize,
}

/// What one materialisation did: rows written, rows left alone because the day had them already.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterializeReport {
    pub written: usize,
    pub skipped: usize,
}

/// One row to create for a Hari: the template to copy and the id made by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewDayTask {
    pub template_id: TaskId,
    pub task_id: TaskId,
}

/// Handle on one SQLite file.
#[derive(Debug)]
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens (or creates) the database file at `path` and brings its schema up to date.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let conn = Connection::open(path).map_err(|error| database("buka database", error))?;
        Self::prepare(conn, "siapkan database")
    }

    /// Opens a private in-memory database with the same schema. For tests.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()
            .map_err(|error| database("buka database di memori", error))?;
        Self::prepare(conn, "siapkan database di memori")
    }

    /// Per-connection switches, then the migration. Every connection goes through here.
    fn prepare(conn: Connection, operation: &'static str) -> Result<Self, StoreError> {
        // Foreign keys are off by default in SQLite; without this a broken reference would be
        // stored silently instead of failing.
        conn.pragma_update(None, "foreign_keys", true)
            .map_err(|error| database(operation, error))?;
        // `INSERT OR REPLACE` deletes the conflicting row first, and SQLite only fires delete
        // triggers for that when recursive triggers are enabled. Switching them on is what closes
        // the replace path around `event` as well.
        conn.pragma_update(None, "recursive_triggers", true)
            .map_err(|error| database(operation, error))?;
        schema::migrate(&conn)?;
        Ok(Self { conn })
    }

    /// The schema version stored in the file.
    pub fn schema_version(&self) -> Result<i64, StoreError> {
        self.conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|error| database("baca versi skema", error))
    }

    /// The switches [`Store::prepare`] sets on every connection, read back from SQLite.
    pub fn connection_flags(&self) -> Result<ConnectionFlags, StoreError> {
        Ok(ConnectionFlags {
            foreign_keys: self.pragma_flag("foreign_keys")?,
            recursive_triggers: self.pragma_flag("recursive_triggers")?,
        })
    }

    fn pragma_flag(&self, name: &str) -> Result<bool, StoreError> {
        let value: i64 = self
            .conn
            .pragma_query_value(None, name, |row| row.get(0))
            .map_err(|error| database("baca pragma koneksi", error))?;
        Ok(value != 0)
    }

    /// Reads one setting; `None` when the key has never been written.
    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.conn
            .query_row("SELECT value FROM setting WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|error| database("baca setting", error))
    }

    /// Writes one setting, replacing the value of an existing key. A setting is one value per key.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO setting (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .map_err(|error| database("tulis setting", error))?;
        Ok(())
    }

    /// Adds one template.
    pub fn insert_template(&self, template: &TemplateRecord) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO template (id, title, category, kind, target, unit, due_time, weight, days)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    template.id.to_string(),
                    template.title,
                    template.category,
                    kind_text(template.kind),
                    template.target,
                    template.unit,
                    template.due_time.map(time_text),
                    template.weight,
                    template.days,
                ],
            )
            .map_err(|error| database("tulis template", error))?;
        Ok(())
    }

    /// Replaces the values of an existing template.
    ///
    /// Only the `template` row changes: `task_harian` and `event` of a recorded Hari are history
    /// and stay untouched (PLAN M3.2 R8, A-EDIT-FUTURE). An unknown id writes nothing.
    pub fn update_template(&self, template: &TemplateRecord) -> Result<(), StoreError> {
        let changed = self
            .conn
            .execute(
                "UPDATE template
                 SET title = ?2, category = ?3, kind = ?4, target = ?5, unit = ?6,
                     due_time = ?7, weight = ?8, days = ?9
                 WHERE id = ?1",
                params![
                    template.id.to_string(),
                    template.title,
                    template.category,
                    kind_text(template.kind),
                    template.target,
                    template.unit,
                    template.due_time.map(time_text),
                    template.weight,
                    template.days,
                ],
            )
            .map_err(|error| database("ubah template", error))?;
        if changed == 0 {
            return Err(StoreError::UnknownTemplate { id: template.id });
        }
        Ok(())
    }

    /// Reads one template; `None` when the id is not in the file.
    pub fn template(&self, id: TaskId) -> Result<Option<TemplateRecord>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, title, category, kind, target, unit, due_time, weight, days
                 FROM template WHERE id = ?1",
            )
            .map_err(|error| database("baca template", error))?;
        let mut rows = stmt
            .query([id.to_string()])
            .map_err(|error| database("baca template", error))?;
        match rows
            .next()
            .map_err(|error| database("baca template", error))?
        {
            None => Ok(None),
            Some(row) => Ok(Some(template_from_row(row)?)),
        }
    }

    /// Reads every template, ordered by `title, id`.
    ///
    /// Equal titles are broken by id, so the list never depends on the order rows were written.
    pub fn templates(&self) -> Result<Vec<TemplateRecord>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, title, category, kind, target, unit, due_time, weight, days
                 FROM template ORDER BY title, id",
            )
            .map_err(|error| database("baca daftar template", error))?;
        let mut rows = stmt
            .query([])
            .map_err(|error| database("baca daftar template", error))?;
        let mut templates = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|error| database("baca daftar template", error))?
        {
            templates.push(template_from_row(row)?);
        }
        Ok(templates)
    }

    /// Reads what an import would do, without writing, reading a clock, or making an id.
    pub fn preview_import(&self, outcome: &ImportOutcome) -> Result<ImportPreview, StoreError> {
        let stored = template_keys(&self.conn)?;
        let rows = outcome
            .rows
            .iter()
            .map(|row| PreviewRow {
                row: row.clone(),
                already_stored: stored.contains(&import_key(row)),
            })
            .collect();
        Ok(ImportPreview {
            rows,
            errors: outcome.errors.clone(),
        })
    }

    /// Writes the valid rows that are not stored yet: all of them, or none.
    ///
    /// `ids` holds exactly one caller-made id per valid row, in the order of `outcome.rows`. A row
    /// counts as stored when its `(title, category)` pair is in the file, so the same text applied
    /// twice writes nothing the second time. Any SQLite failure in the middle of the batch rolls
    /// the whole batch back. Only `template` is written; one task per date is a later job.
    pub fn import_templates(
        &self,
        outcome: &ImportOutcome,
        ids: &[TaskId],
    ) -> Result<ImportReport, StoreError> {
        if ids.len() != outcome.rows.len() {
            return Err(StoreError::IdCount {
                rows: outcome.rows.len(),
                ids: ids.len(),
            });
        }

        let tx = self
            .conn
            .unchecked_transaction()
            .map_err(|error| database("mulai impor", error))?;
        let mut stored = template_keys(&tx)?;
        let mut report = ImportReport {
            written: 0,
            skipped: 0,
        };

        for (row, id) in outcome.rows.iter().zip(ids) {
            if !stored.insert(import_key(row)) {
                report.skipped += 1;
                continue;
            }
            tx.execute(
                "INSERT INTO template (id, title, category, kind, target, unit, due_time, weight, days)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id.to_string(),
                    row.title,
                    row.category,
                    kind_text(row.kind),
                    row.target,
                    row.unit,
                    row.due_time.map(time_text),
                    row.weight,
                    days_text(row.days.as_ref()),
                ],
            )
            .map_err(|error| database("tulis template impor", error))?;
            report.written += 1;
        }

        tx.commit()
            .map_err(|error| database("selesaikan impor", error))?;
        Ok(report)
    }

    /// Adds one day's copy of a template.
    ///
    /// `unit` lives on `template` only; `core::Task` has no such field, so the copy keeps `NULL`
    /// there until a caller actually needs it.
    pub fn insert_task(
        &self,
        template_id: TaskId,
        day: NaiveDate,
        task: &Task,
    ) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO task_harian
                     (id, template_id, day, title, category, kind, target, unit, due_time, weight)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8, ?9)",
                params![
                    task.id.to_string(),
                    template_id.to_string(),
                    day_text(day),
                    task.title,
                    task.category,
                    kind_text(task.kind),
                    task.target,
                    task.due_time.map(time_text),
                    task.weight,
                ],
            )
            .map_err(|error| database("tulis task", error))?;
        Ok(())
    }

    /// Copies the templates that apply to one Hari into `task_harian`.
    ///
    /// The caller decides which templates apply (the `days` rule lives in `core`) and makes every
    /// id: this crate reads no clock and no entropy source. Each row copies `title`, `category`,
    /// `kind`, `target`, `unit`, `due_time`, and `weight` from its template, so the copy keeps the
    /// unit the template was imported with.
    ///
    /// Idempotent: `UNIQUE (template_id, day)` means a second call for the same Hari writes
    /// nothing. All rows of one call share a transaction: a template id that is not stored rolls
    /// the whole call back instead of leaving half a day behind.
    pub fn materialize_day(
        &self,
        day: NaiveDate,
        entries: &[NewDayTask],
    ) -> Result<MaterializeReport, StoreError> {
        if entries.is_empty() {
            return Ok(MaterializeReport {
                written: 0,
                skipped: 0,
            });
        }

        let tx = self
            .conn
            .unchecked_transaction()
            .map_err(|error| database("mulai materialisasi Hari", error))?;
        let mut report = MaterializeReport {
            written: 0,
            skipped: 0,
        };

        for entry in entries {
            if !template_exists(&tx, entry.template_id)? {
                return Err(StoreError::MissingTemplate {
                    id: entry.template_id,
                });
            }
            let changed = tx
                .execute(
                    "INSERT OR IGNORE INTO task_harian
                         (id, template_id, day, title, category, kind, target, unit, due_time, weight)
                     SELECT ?1, t.id, ?2, t.title, t.category, t.kind, t.target, t.unit,
                            t.due_time, t.weight
                     FROM template t WHERE t.id = ?3",
                    params![
                        entry.task_id.to_string(),
                        day_text(day),
                        entry.template_id.to_string(),
                    ],
                )
                .map_err(|error| database("tulis task harian", error))?;
            if changed == 0 {
                report.skipped += 1;
            } else {
                report.written += 1;
            }
        }

        tx.commit()
            .map_err(|error| database("selesaikan materialisasi Hari", error))?;
        Ok(report)
    }

    /// Appends one event. There is no update and no delete counterpart.
    ///
    /// `at` keeps whole seconds: sub-second digits are dropped before writing, so reading the row
    /// back gives exactly the stored time instead of an invented fraction (P-TZ-A).
    pub fn append_event(&self, event: &Event) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO event (id, task_id, at, kind, value) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    event.id.to_string(),
                    event.task_id.to_string(),
                    timestamp_text(event.at),
                    event_kind_text(event.kind),
                    event_value(event.kind),
                ],
            )
            .map_err(|error| database("tulis event", error))?;
        Ok(())
    }

    /// Every Hari that has at least one `task_harian` row, oldest first.
    ///
    /// One read, no clock, no write. A Hari whose templates were imported but never materialised
    /// is absent, which is what the momentum history wants (PLAN M4.1 R3, R5).
    pub fn days_with_tasks(&self) -> Result<Vec<NaiveDate>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT day FROM task_harian ORDER BY day")
            .map_err(|error| database("baca daftar Hari", error))?;
        let mut rows = stmt
            .query([])
            .map_err(|error| database("baca daftar Hari", error))?;
        let mut days = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|error| database("baca daftar Hari", error))?
        {
            let text: String = row_get(row, 0, "day task")?;
            days.push(parse_day("day task", &text)?);
        }
        Ok(days)
    }

    /// Reads the tasks of one Hari and their events, both in a stable order.
    ///
    /// Tasks are ordered by `title, id`; events by `at, id`. Both queries run inside one read
    /// transaction, so the returned pair is one consistent view.
    pub fn day_data(&self, day: NaiveDate) -> Result<DayData, StoreError> {
        let tx = self
            .conn
            .unchecked_transaction()
            .map_err(|error| database("mulai baca Hari", error))?;
        let day = day_text(day);

        let mut task_stmt = tx
            .prepare(
                "SELECT id, title, category, kind, target, weight, due_time
                 FROM task_harian WHERE day = ?1 ORDER BY title, id",
            )
            .map_err(|error| database("baca task", error))?;
        let mut task_rows = task_stmt
            .query([&day])
            .map_err(|error| database("baca task", error))?;
        let mut tasks = Vec::new();
        while let Some(row) = task_rows
            .next()
            .map_err(|error| database("baca task", error))?
        {
            tasks.push(task_from_row(row)?);
        }
        drop(task_rows);
        drop(task_stmt);

        let mut event_stmt = tx
            .prepare(
                "SELECT e.id, e.task_id, e.at, e.kind, e.value
                 FROM event e
                 JOIN task_harian t ON t.id = e.task_id
                 WHERE t.day = ?1
                 ORDER BY e.at, e.id",
            )
            .map_err(|error| database("baca event", error))?;
        let mut event_rows = event_stmt
            .query([&day])
            .map_err(|error| database("baca event", error))?;
        let mut events = Vec::new();
        while let Some(row) = event_rows
            .next()
            .map_err(|error| database("baca event", error))?
        {
            events.push(event_from_row(row)?);
        }
        drop(event_rows);
        drop(event_stmt);

        tx.commit()
            .map_err(|error| database("selesaikan baca Hari", error))?;
        Ok(DayData { tasks, events })
    }
}

fn template_from_row(row: &Row<'_>) -> Result<TemplateRecord, StoreError> {
    let id: String = row_get(row, 0, "id template")?;
    let title: String = row_get(row, 1, "title template")?;
    let category: String = row_get(row, 2, "category template")?;
    let kind: String = row_get(row, 3, "kind template")?;
    let target: i64 = row_get(row, 4, "target template")?;
    let unit: Option<String> = row_get(row, 5, "unit template")?;
    let due_time: Option<String> = row_get(row, 6, "due_time template")?;
    let weight: i64 = row_get(row, 7, "weight template")?;
    let days: String = row_get(row, 8, "days template")?;

    Ok(TemplateRecord {
        id: parse_task_id("id template", &id)?,
        title,
        category,
        kind: parse_kind(&kind)?,
        target: count_u32("target template", target)?,
        unit,
        due_time: match due_time {
            Some(text) => Some(parse_time("due_time template", &text)?),
            None => None,
        },
        weight: count_u32("weight template", weight)?,
        days,
    })
}

fn task_from_row(row: &Row<'_>) -> Result<Task, StoreError> {
    let id: String = row_get(row, 0, "id task")?;
    let title: String = row_get(row, 1, "title task")?;
    let category: String = row_get(row, 2, "category task")?;
    let kind: String = row_get(row, 3, "kind task")?;
    let target: i64 = row_get(row, 4, "target task")?;
    let weight: i64 = row_get(row, 5, "weight task")?;
    let due_time: Option<String> = row_get(row, 6, "due_time task")?;

    Ok(Task {
        id: parse_task_id("id task", &id)?,
        title,
        category,
        kind: parse_kind(&kind)?,
        target: count_u32("target task", target)?,
        weight: count_u32("weight task", weight)?,
        due_time: match due_time {
            Some(text) => Some(parse_time("due_time task", &text)?),
            None => None,
        },
    })
}

fn event_from_row(row: &Row<'_>) -> Result<Event, StoreError> {
    let id: String = row_get(row, 0, "id event")?;
    let task_id: String = row_get(row, 1, "task_id event")?;
    let at: String = row_get(row, 2, "at event")?;
    let kind: String = row_get(row, 3, "kind event")?;
    let value: i64 = row_get(row, 4, "value event")?;

    let kind = match kind.as_str() {
        "progress" => EventKind::Progress(value),
        "correction" => EventKind::Correction(value),
        "start" => EventKind::Start,
        "pause" => EventKind::Pause,
        other => {
            return Err(StoreError::Corrupt {
                what: "kind event",
                message: format!("jenis {other} tidak dikenal"),
            })
        }
    };

    Ok(Event {
        id: parse_event_id("id event", &id)?,
        task_id: parse_task_id("task_id event", &task_id)?,
        at: parse_timestamp("at event", &at)?,
        kind,
    })
}

/// True when a template with this id is in the file.
fn template_exists(conn: &Connection, id: TaskId) -> Result<bool, StoreError> {
    conn.query_row(
        "SELECT 1 FROM template WHERE id = ?1",
        [id.to_string()],
        |_| Ok(()),
    )
    .optional()
    .map_err(|error| database("baca template", error))
    .map(|found| found.is_some())
}

/// The key an import uses to decide whether a row is already stored.
fn import_key(row: &ImportRow) -> (String, String) {
    (row.title.clone(), row.category.clone())
}

/// The `(title, category)` pairs already in `template`.
fn template_keys(conn: &Connection) -> Result<HashSet<(String, String)>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT title, category FROM template")
        .map_err(|error| database("baca kunci template", error))?;
    let mut rows = stmt
        .query([])
        .map_err(|error| database("baca kunci template", error))?;
    let mut keys = HashSet::new();
    while let Some(row) = rows
        .next()
        .map_err(|error| database("baca kunci template", error))?
    {
        let title: String = row_get(row, 0, "title template")?;
        let category: String = row_get(row, 1, "category template")?;
        keys.insert((title, category));
    }
    Ok(keys)
}

/// The canonical `days` text for an imported row; empty when the column was absent or empty.
fn days_text(days: Option<&Days>) -> String {
    days.map(ToString::to_string).unwrap_or_default()
}

fn row_get<T: rusqlite::types::FromSql>(
    row: &Row<'_>,
    index: usize,
    what: &'static str,
) -> Result<T, StoreError> {
    row.get(index).map_err(|error| StoreError::Corrupt {
        what,
        message: error.to_string(),
    })
}

fn parse_task_id(what: &'static str, text: &str) -> Result<TaskId, StoreError> {
    text.parse::<TaskId>()
        .map_err(|error| corrupt_id(what, text, error))
}

fn parse_event_id(what: &'static str, text: &str) -> Result<EventId, StoreError> {
    text.parse::<EventId>()
        .map_err(|error| corrupt_id(what, text, error))
}

fn corrupt_id(what: &'static str, text: &str, error: IdParseError) -> StoreError {
    StoreError::Corrupt {
        what,
        message: format!("{text}: {error}"),
    }
}

fn parse_kind(text: &str) -> Result<TaskKind, StoreError> {
    match text {
        "check" => Ok(TaskKind::Check),
        "count" => Ok(TaskKind::Count),
        "duration" => Ok(TaskKind::Duration),
        other => Err(StoreError::Corrupt {
            what: "kind task",
            message: format!("jenis {other} tidak dikenal"),
        }),
    }
}

fn count_u32(what: &'static str, value: i64) -> Result<u32, StoreError> {
    u32::try_from(value).map_err(|_| StoreError::Corrupt {
        what,
        message: format!("nilai {value} di luar rentang 0..=4294967295"),
    })
}

fn parse_day(what: &'static str, text: &str) -> Result<NaiveDate, StoreError> {
    NaiveDate::parse_from_str(text, DAY_FORMAT).map_err(|error| StoreError::Corrupt {
        what,
        message: format!("{text}: {error}"),
    })
}

fn parse_time(what: &'static str, text: &str) -> Result<NaiveTime, StoreError> {
    NaiveTime::parse_from_str(text, TIME_FORMAT).map_err(|error| StoreError::Corrupt {
        what,
        message: format!("{text}: {error}"),
    })
}

fn parse_timestamp(what: &'static str, text: &str) -> Result<NaiveDateTime, StoreError> {
    NaiveDateTime::parse_from_str(text, TIMESTAMP_FORMAT).map_err(|error| StoreError::Corrupt {
        what,
        message: format!("{text}: {error}"),
    })
}

fn day_text(day: NaiveDate) -> String {
    day.format(DAY_FORMAT).to_string()
}

fn timestamp_text(at: NaiveDateTime) -> String {
    // Whole seconds only: the column keeps no fraction, so dropping it on write (instead of on
    // read) means a read-back value is exactly what is on disk.
    let whole_seconds = at.with_nanosecond(0).unwrap_or(at);
    whole_seconds.format(TIMESTAMP_FORMAT).to_string()
}

fn time_text(time: NaiveTime) -> String {
    time.format(TIME_FORMAT).to_string()
}

fn kind_text(kind: TaskKind) -> &'static str {
    match kind {
        TaskKind::Check => "check",
        TaskKind::Count => "count",
        TaskKind::Duration => "duration",
    }
}

fn event_kind_text(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Progress(_) => "progress",
        EventKind::Start => "start",
        EventKind::Pause => "pause",
        EventKind::Correction(_) => "correction",
    }
}

fn event_value(kind: EventKind) -> i64 {
    match kind {
        EventKind::Progress(delta) => delta,
        EventKind::Correction(delta) => delta,
        EventKind::Start | EventKind::Pause => 0,
    }
}
