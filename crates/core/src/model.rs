//! Domain types: tasks, events, cards, the computed snapshot, and user actions.

use chrono::{NaiveDateTime, NaiveTime};

use crate::{EventId, TaskId};

/// How a task is recorded: a single check, a count, or timer minutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskKind {
    Check,
    Count,
    Duration,
}

/// One `task_harian`: a copy of a template for a single day.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: TaskId,
    pub title: String,
    pub category: String,
    pub kind: TaskKind,
    /// Target amount: pages for `Count`, minutes for `Duration`. Ignored for `Check`, where it may
    /// be `0` (the CSV leaves it empty).
    pub target: u32,
    /// Weight in the Progres and Pace sums; must be at least 1.
    pub weight: u32,
    /// Latest sensible finish time; `None` spreads the expectation over 08:00-22:00.
    pub due_time: Option<NaiveTime>,
}

/// The kind of one append-only log entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// Progress delta. New actions emit this with a positive amount only; negative values are
    /// still read so older logs keep their meaning.
    Progress(i64),
    /// Start of a timer segment.
    Start,
    /// End of a timer segment; the pair `Start`-`Pause` is the stored segment.
    Pause,
    /// Correction of an earlier event: the basis of undo. Always negative, never zero.
    Correction(i64),
}

/// One entry of the append-only `event` log.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub id: EventId,
    pub task_id: TaskId,
    pub at: NaiveDateTime,
    pub kind: EventKind,
}

/// Board column of one card: "Belum", "Jalan", "Selesai".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardStatus {
    Todo,
    Running,
    Done,
}

/// One card of the board, ready to be drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub task_id: TaskId,
    pub title: String,
    pub category: String,
    pub kind: TaskKind,
    pub target: u32,
    /// Progress so far: `1` for a checked `Check` task, otherwise progress plus timer minutes minus
    /// corrections, capped at `target`.
    pub achieved: u32,
    pub ratio: f32,
    pub status: CardStatus,
    /// True when this task's timer has a segment that has not been paused yet.
    ///
    /// The board draws "Mulai" or "Jeda" from this value instead of recomputing the timer rule
    /// (PLAN M3.2 A-TIMER-VISIBLE).
    pub timer_running: bool,
    /// True when the due time has passed and the task is still unfinished.
    pub late: bool,
}

/// Daily letter grade derived from Progres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grade {
    S,
    A,
    B,
    C,
    D,
}

/// Everything the HUD and the board draw at one instant.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub cards: Vec<Card>,
    /// Progres (S), 0-100.
    pub score: f32,
    /// Expected position at this hour, E(t), 0-100; the pace line.
    pub expected: f32,
    pub momentum: f32,
    /// Yesterday's momentum exactly as `snapshot()` was given it: `None` when no earlier Hari has
    /// a score. It is an input, not a result, so the HUD never guesses it (PLAN M4.1 A-PREV-FIELD).
    pub prev_momentum: Option<f32>,
    pub grade: Grade,
}

impl Snapshot {
    /// Pace: positive means ahead of schedule.
    pub fn pace(&self) -> f32 {
        self.score - self.expected
    }
}

/// A request from the user that changes data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Check(TaskId),
    Add(TaskId, u32),
    Start(TaskId),
    Pause(TaskId),
    Undo(TaskId),
}

impl Action {
    /// The task this action applies to.
    pub(crate) fn task_id(&self) -> TaskId {
        match self {
            Action::Check(id)
            | Action::Add(id, _)
            | Action::Start(id)
            | Action::Pause(id)
            | Action::Undo(id) => *id,
        }
    }
}
