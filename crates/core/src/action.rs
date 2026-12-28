//! Turning one user `Action` into exactly one new log entry.
//!
//! The log is append-only: nothing here edits, removes, or reorders an earlier event. Undo erases
//! nothing either; it appends a `Correction` whose negative amount cancels the amount that the
//! task's last action added.

use std::fmt;

use chrono::NaiveDateTime;

use crate::score::{minutes_between, task_events, task_status, timer_running};
use crate::{Action, CardStatus, Event, EventId, EventKind, Task, TaskId, TaskKind};

/// Why an action could not become an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    /// No task with this id in the list being scored.
    TaskNotFound(TaskId),
    /// The action does not apply to this kind of task.
    WrongKind { task_id: TaskId, kind: TaskKind },
    /// The `Check` task is already finished.
    AlreadyDone(TaskId),
    /// A timer segment is already open, or undo was asked for while one is open.
    TimerRunning(TaskId),
    /// `Pause` without an open segment.
    NotRunning(TaskId),
    /// `Add` with an amount of zero.
    ZeroAmount,
    /// No earlier action with a non-zero amount is left to cancel.
    NothingToUndo(TaskId),
}

impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ActionError::TaskNotFound(id) => {
                write!(f, "task {id} tidak ditemukan")
            }
            ActionError::WrongKind { task_id, kind } => {
                let kind = kind_label(*kind);
                write!(f, "task {task_id} bertipe {kind}; aksi ini tidak berlaku")
            }
            ActionError::AlreadyDone(id) => {
                write!(f, "task {id} sudah selesai")
            }
            ActionError::TimerRunning(id) => {
                write!(f, "timer task {id} sedang berjalan; jeda dulu")
            }
            ActionError::NotRunning(id) => {
                write!(f, "timer task {id} sedang tidak berjalan")
            }
            ActionError::ZeroAmount => f.write_str("jumlah harus minimal 1"),
            ActionError::NothingToUndo(id) => {
                write!(f, "tidak ada aksi pada task {id} yang bisa dibatalkan")
            }
        }
    }
}

/// Records one user action as exactly one new event at `now`.
///
/// The caller supplies `id` (a UUIDv7 built from its own clock and entropy) and appends the
/// returned event to the log itself. `events` is only read, never changed.
pub fn record_action(
    tasks: &[Task],
    events: &[Event],
    action: Action,
    now: NaiveDateTime,
    id: EventId,
) -> Result<Event, ActionError> {
    let task_id = action.task_id();
    let task = tasks
        .iter()
        .find(|task| task.id == task_id)
        .ok_or(ActionError::TaskNotFound(task_id))?;

    let kind = match action {
        Action::Check(id) => {
            expect_kind(task, TaskKind::Check)?;
            if task_status(task, events, now) == CardStatus::Done {
                return Err(ActionError::AlreadyDone(id));
            }
            EventKind::Progress(1)
        }
        Action::Add(_, amount) => {
            expect_kind(task, TaskKind::Count)?;
            if amount == 0 {
                return Err(ActionError::ZeroAmount);
            }
            EventKind::Progress(i64::from(amount))
        }
        Action::Start(id) => {
            expect_kind(task, TaskKind::Duration)?;
            if timer_running(task, events, now) {
                return Err(ActionError::TimerRunning(id));
            }
            EventKind::Start
        }
        Action::Pause(id) => {
            expect_kind(task, TaskKind::Duration)?;
            if !timer_running(task, events, now) {
                return Err(ActionError::NotRunning(id));
            }
            EventKind::Pause
        }
        Action::Undo(_) => EventKind::Correction(-undo_amount(task, events, now)?),
    };

    Ok(Event {
        id,
        task_id: task.id,
        at: now,
        kind,
    })
}

fn expect_kind(task: &Task, expected: TaskKind) -> Result<(), ActionError> {
    if task.kind == expected {
        Ok(())
    } else {
        Err(ActionError::WrongKind {
            task_id: task.id,
            kind: task.kind,
        })
    }
}

/// The positive amount that the task's last action added, to be cancelled by one correction.
///
/// `Progress(d)` cancels `d`; a `Pause` cancels the rounded minutes of its segment. An open timer
/// has no closed amount yet, and a `Correction` is already an undo, so both are rejected.
fn undo_amount(task: &Task, events: &[Event], now: NaiveDateTime) -> Result<i64, ActionError> {
    if timer_running(task, events, now) {
        return Err(ActionError::TimerRunning(task.id));
    }

    let relevant = task_events(task.id, events, now);
    let last_index = relevant
        .len()
        .checked_sub(1)
        .ok_or(ActionError::NothingToUndo(task.id))?;
    let last = relevant[last_index];

    let amount = match last.kind {
        EventKind::Progress(delta) => delta,
        EventKind::Pause => {
            let start = relevant[..last_index]
                .iter()
                .rev()
                .find(|event| matches!(event.kind, EventKind::Start))
                .ok_or(ActionError::NothingToUndo(task.id))?;
            minutes_between(start.at, last.at).round() as i64
        }
        EventKind::Correction(_) | EventKind::Start => {
            return Err(ActionError::NothingToUndo(task.id));
        }
    };

    if amount <= 0 {
        return Err(ActionError::NothingToUndo(task.id));
    }
    Ok(amount)
}

fn kind_label(kind: TaskKind) -> &'static str {
    match kind {
        TaskKind::Check => "cek",
        TaskKind::Count => "jumlah",
        TaskKind::Duration => "durasi",
    }
}
