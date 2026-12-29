//! Progres (S), expected position E(t), pace, momentum (M), and grade.
//!
//! Everything here is a pure function of the append-only event log and the injected `now`; no
//! aggregate is stored anywhere.

use chrono::{Duration as TimeDelta, NaiveDateTime, NaiveTime};

use crate::{Card, CardStatus, Event, EventKind, Grade, Snapshot, Task, TaskId, TaskKind};

/// Momentum smoothing factor from ADR-0004. It becomes a user setting in M2.1.
pub const DEFAULT_ALPHA: f32 = 0.2;

/// Expectation window for `Check` and `Count` tasks that have a due time.
const CHECK_COUNT_WINDOW_MINUTES: f32 = 30.0;

/// Tasks without a due time are expected to move gradually between these hours.
const GRADUAL_START_HOUR: u32 = 8;
const GRADUAL_END_HOUR: u32 = 22;

/// Computes the board cards and the meters for one instant.
///
/// `tasks` is exactly the set being scored; picking "today" (the 04:00 day boundary) belongs to
/// `store`/`app`. `prev_momentum` is yesterday's momentum: `None` on the first day.
///
/// # Panics
///
/// Panics with a message when a task has `weight = 0`, or when a `Count`/`Duration` task has
/// `target = 0`. These invariants must survive release builds, so they are not `debug_assert!`.
pub fn snapshot(
    tasks: &[Task],
    events: &[Event],
    prev_momentum: Option<f32>,
    now: NaiveDateTime,
) -> Snapshot {
    let mut cards = Vec::with_capacity(tasks.len());
    let mut total_weight = 0.0_f32;
    let mut weighted_ratio = 0.0_f32;
    let mut weighted_expected = 0.0_f32;

    for task in tasks {
        assert!(
            task.weight > 0,
            "task {id} has weight 0; weight must be at least 1",
            id = task.id
        );
        if matches!(task.kind, TaskKind::Count | TaskKind::Duration) {
            assert!(
                task.target > 0,
                "task {id} is a {kind:?} task with target 0; target must be at least 1",
                id = task.id,
                kind = task.kind
            );
        }

        let tally = tally_progress(task, events, now);
        let achieved = achieved_amount(task, &tally);
        let ratio = completion_ratio(task, &tally);
        let status = card_status(task, &tally);
        let weight = task.weight as f32;

        total_weight += weight;
        weighted_ratio += weight * ratio;
        weighted_expected += weight * expected_ratio(task, now);

        cards.push(Card {
            task_id: task.id,
            title: task.title.clone(),
            category: task.category.clone(),
            kind: task.kind,
            target: task.target,
            achieved: achieved.floor() as u32,
            ratio,
            status,
            timer_running: tally.running,
            late: is_late(task, status, now),
        });
    }

    let (score, expected) = if total_weight > 0.0 {
        (
            100.0 * weighted_ratio / total_weight,
            100.0 * weighted_expected / total_weight,
        )
    } else {
        (0.0, 0.0)
    };

    // First day: M = S. A day without tasks leaves M untouched (ADR-0004).
    let momentum = if tasks.is_empty() {
        prev_momentum.unwrap_or(0.0)
    } else {
        match prev_momentum {
            Some(previous) => DEFAULT_ALPHA * score + (1.0 - DEFAULT_ALPHA) * previous,
            None => score,
        }
    };

    Snapshot {
        cards,
        score,
        expected,
        momentum,
        prev_momentum,
        grade: grade_for(score),
    }
}

/// Letter grade for a Progres value.
pub fn grade_for(score: f32) -> Grade {
    if score >= 95.0 {
        Grade::S
    } else if score >= 85.0 {
        Grade::A
    } else if score >= 70.0 {
        Grade::B
    } else if score >= 40.0 {
        Grade::C
    } else {
        Grade::D
    }
}

/// The grade band above `score` and the score it starts at, or `None` at the top band.
///
/// The bounds are exactly the ones [`grade_for`] uses (`58 -> Some((B, 70.0))`, `70 ->
/// Some((A, 85.0))`, `95 -> None`); the HUD prints "B mulai dari 70" from it (PLAN M4.1 R2).
pub fn next_grade(score: f32) -> Option<(Grade, f32)> {
    if score >= 95.0 {
        None
    } else if score >= 85.0 {
        Some((Grade::S, 95.0))
    } else if score >= 70.0 {
        Some((Grade::A, 85.0))
    } else if score >= 40.0 {
        Some((Grade::B, 70.0))
    } else {
        Some((Grade::C, 40.0))
    }
}

/// What the event log says about one task at `now`.
pub(crate) struct Tally {
    net_progress: i64,
    timer_minutes: f32,
    net_correction: i64,
    running: bool,
}

/// The events of one task that count at `now`, oldest first.
///
/// Events later than `now` are ignored, so a log may hold the whole day while `now` moves.
pub(crate) fn task_events(task_id: TaskId, events: &[Event], now: NaiveDateTime) -> Vec<&Event> {
    let mut relevant: Vec<&Event> = events
        .iter()
        .filter(|event| event.task_id == task_id && event.at <= now)
        .collect();
    relevant.sort_by_key(|event| event.at);
    relevant
}

pub(crate) fn tally_progress(task: &Task, events: &[Event], now: NaiveDateTime) -> Tally {
    let mut net_progress = 0_i64;
    let mut timer_minutes = 0.0_f32;
    let mut net_correction = 0_i64;
    let mut open_start: Option<NaiveDateTime> = None;

    for event in task_events(task.id, events, now) {
        match event.kind {
            EventKind::Progress(delta) => net_progress += delta,
            EventKind::Start => open_start = Some(event.at),
            EventKind::Pause => {
                if let Some(start) = open_start.take() {
                    timer_minutes += minutes_between(start, event.at);
                }
            }
            EventKind::Correction(delta) => net_correction += delta,
        }
    }

    if let Some(start) = open_start {
        timer_minutes += minutes_between(start, now);
    }

    Tally {
        net_progress,
        timer_minutes,
        net_correction,
        running: open_start.is_some(),
    }
}

/// Card status of one task at `now`: the same value `snapshot()` puts in `Card::status`.
pub(crate) fn task_status(task: &Task, events: &[Event], now: NaiveDateTime) -> CardStatus {
    let tally = tally_progress(task, events, now);
    card_status(task, &tally)
}

/// True when this task's timer has a segment that has not been paused yet.
pub(crate) fn timer_running(task: &Task, events: &[Event], now: NaiveDateTime) -> bool {
    tally_progress(task, events, now).running
}

pub(crate) fn minutes_between(start: NaiveDateTime, end: NaiveDateTime) -> f32 {
    let seconds = (end - start).num_seconds();
    if seconds <= 0 {
        0.0
    } else {
        seconds as f32 / 60.0
    }
}

/// Progress plus timer minutes minus corrections, summed first and clamped after: never negative
/// and never above the target.
fn achieved_amount(task: &Task, tally: &Tally) -> f32 {
    let progress = tally.net_progress as f32;
    let correction = tally.net_correction as f32;
    let raw = (progress + tally.timer_minutes + correction).max(0.0);
    match task.kind {
        TaskKind::Check => {
            if raw >= 1.0 {
                1.0
            } else {
                0.0
            }
        }
        TaskKind::Count | TaskKind::Duration => raw.min(task.target as f32),
    }
}

/// r_i, always inside 0..=1.
pub(crate) fn completion_ratio(task: &Task, tally: &Tally) -> f32 {
    let achieved = achieved_amount(task, tally);
    match task.kind {
        TaskKind::Check => {
            if achieved >= 1.0 {
                1.0
            } else {
                0.0
            }
        }
        TaskKind::Count | TaskKind::Duration => (achieved / task.target as f32).clamp(0.0, 1.0),
    }
}

fn card_status(task: &Task, tally: &Tally) -> CardStatus {
    if completion_ratio(task, tally) >= 1.0 {
        CardStatus::Done
    } else if tally.running || achieved_amount(task, tally) > 0.0 {
        CardStatus::Running
    } else {
        CardStatus::Todo
    }
}

fn is_late(task: &Task, status: CardStatus, now: NaiveDateTime) -> bool {
    match task.due_time {
        Some(due) => status != CardStatus::Done && now.time() > due,
        None => false,
    }
}

/// e_i(t): how far this task should have moved by `now`.
fn expected_ratio(task: &Task, now: NaiveDateTime) -> f32 {
    match task.due_time {
        Some(due) => {
            let window_minutes = match task.kind {
                TaskKind::Duration => task.target as f32,
                TaskKind::Check | TaskKind::Count => CHECK_COUNT_WINDOW_MINUTES,
            };
            let end = now.date().and_time(due);
            let start = end - TimeDelta::minutes(window_minutes as i64);
            elapsed_fraction(now, start, window_minutes)
        }
        None => {
            let start = now.date().and_time(gradual_start_time());
            let window_minutes = (GRADUAL_END_HOUR - GRADUAL_START_HOUR) as f32 * 60.0;
            elapsed_fraction(now, start, window_minutes)
        }
    }
}

fn gradual_start_time() -> NaiveTime {
    NaiveTime::from_hms_opt(GRADUAL_START_HOUR, 0, 0).expect("08:00 is a valid time")
}

fn elapsed_fraction(now: NaiveDateTime, start: NaiveDateTime, window_minutes: f32) -> f32 {
    let elapsed_minutes = (now - start).num_seconds() as f32 / 60.0;
    (elapsed_minutes / window_minutes).clamp(0.0, 1.0)
}
