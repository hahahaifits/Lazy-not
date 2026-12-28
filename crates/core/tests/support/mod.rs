//! Shared fixtures for the `core` integration tests.
//!
//! Times are always built from constants: this crate never reads the system clock, and neither
//! do its tests.

// Each test binary includes this module and uses only part of it.
#![allow(dead_code)]

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use core::{Event, EventId, EventKind, Task, TaskId, TaskKind};

pub fn at(hour: u32, minute: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, 28)
        .expect("2026-12-28 is a valid date")
        .and_hms_opt(hour, minute, 0)
        .expect("fixture time is valid")
}

pub fn time(hour: u32, minute: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, minute, 0).expect("fixture time is valid")
}

#[allow(clippy::too_many_arguments)]
pub fn task(
    id_millis: u64,
    title: &str,
    category: &str,
    kind: TaskKind,
    target: u32,
    weight: u32,
    due_time: Option<(u32, u32)>,
) -> Task {
    Task {
        id: TaskId::new(id_millis, 0),
        title: title.to_string(),
        category: category.to_string(),
        kind,
        target,
        weight,
        due_time: due_time.map(|(hour, minute)| time(hour, minute)),
    }
}

pub fn event(id_millis: u64, task: &Task, at: NaiveDateTime, kind: EventKind) -> Event {
    Event {
        id: EventId::new(id_millis, 0),
        task_id: task.id,
        at,
        kind,
    }
}

/// The three tasks of the Blueprint example at 19:09 (S = 58, E = 48, pace +10, grade C, M = 76).
pub fn blueprint_tasks() -> Vec<Task> {
    vec![
        task(
            1,
            "Olahraga",
            "Fisik",
            TaskKind::Duration,
            20,
            2,
            Some((6, 50)),
        ),
        task(
            2,
            "Baca jurnal",
            "Akademik",
            TaskKind::Count,
            10,
            3,
            Some((19, 30)),
        ),
        task(
            3,
            "Rapikan meja",
            "Rumah",
            TaskKind::Check,
            0,
            1,
            Some((21, 0)),
        ),
    ]
}

/// Olahraga done through a 06:30-06:50 timer segment, jurnal at 5 of 10, meja untouched.
pub fn blueprint_events(tasks: &[Task]) -> Vec<Event> {
    vec![
        event(1, &tasks[0], at(6, 30), EventKind::Start),
        event(2, &tasks[0], at(6, 50), EventKind::Pause),
        event(3, &tasks[1], at(19, 0), EventKind::Progress(5)),
    ]
}
