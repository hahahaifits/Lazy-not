//! Statistics the board shows under the meters: per-category scores, one Hari's score with its raw
//! timer minutes, the seven-day window, active days, and personal records.
//!
//! Every value is a pure function of the task list, the append-only log, and the injected `now`;
//! nothing here reads a clock or stores an aggregate. The weighted sums reuse the locked helpers of
//! `score` (`tally_progress`, `completion_ratio`, `minutes_between`), so no statistic can drift
//! from the Progres formula (PLAN M4.2 R2).

use std::collections::BTreeMap;

use chrono::{Duration as TimeDelta, NaiveDate, NaiveDateTime};

use crate::score::{completion_ratio, minutes_between, tally_progress};
use crate::{Event, EventKind, Task, TaskId};

/// A Hari's Progres and its raw timer minutes: what the statistics cache keeps per recorded Hari.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayScore {
    pub day: NaiveDate,
    /// S, the value `snapshot()` computes for the same rows and instant.
    pub score: f32,
    /// Minutes of every `Start`-`Pause` pair, an open segment counted up to `now`: not capped by
    /// the task target and untouched by `Progress`/`Correction` (A-FOKUS).
    pub focus_minutes: f32,
}

/// One row of "7 hari terakhir": a Hari and its score when it was recorded.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeekEntry {
    pub day: NaiveDate,
    /// `None` when the Hari has no `task_harian` row, so the strip prints a dash (A-7HARI).
    pub score: Option<f32>,
}

/// One category's weighted ratio on the running Hari.
#[derive(Debug, Clone, PartialEq)]
pub struct CategoryScore {
    pub category: String,
    pub score: f32,
}

/// The best score and the most focus minutes over every recorded Hari.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Records {
    pub score: Option<f32>,
    pub focus_minutes: Option<f32>,
}

/// The locked weighted score S = 100 * sum(w_i r_i) / sum(w_i) over `tasks`.
///
/// The task invariants (weight at least 1, target at least 1 for Jumlah/Durasi) are the ones
/// `snapshot()` asserts; callers hand this function the same rows, so the checks keep one home.
fn weighted_score(tasks: &[Task], events: &[Event], now: NaiveDateTime) -> f32 {
    let mut total_weight = 0.0_f32;
    let mut weighted_ratio = 0.0_f32;
    for task in tasks {
        let tally = tally_progress(task, events, now);
        let weight = task.weight as f32;
        total_weight += weight;
        weighted_ratio += weight * completion_ratio(task, &tally);
    }
    if total_weight > 0.0 {
        100.0 * weighted_ratio / total_weight
    } else {
        0.0
    }
}

/// Minutes of every timer segment in `events`, paired exactly as `tally_progress` pairs them.
///
/// A `Start` opens a segment for its task, the next `Pause` of that task closes it, a segment still
/// open at `now` runs until `now`, and events later than `now` are ignored. `Progress` and
/// `Correction` do not move the total, and no total is capped by a task target (A-FOKUS).
pub fn focus_minutes(events: &[Event], now: NaiveDateTime) -> f32 {
    let mut relevant: Vec<&Event> = events.iter().filter(|event| event.at <= now).collect();
    relevant.sort_by_key(|event| event.at);

    let mut open: BTreeMap<TaskId, NaiveDateTime> = BTreeMap::new();
    let mut total = 0.0_f32;
    for event in relevant {
        match event.kind {
            EventKind::Start => {
                open.insert(event.task_id, event.at);
            }
            EventKind::Pause => {
                if let Some(start) = open.remove(&event.task_id) {
                    total += minutes_between(start, event.at);
                }
            }
            EventKind::Progress(_) | EventKind::Correction(_) => {}
        }
    }
    // A `BTreeMap` keeps the summing order fixed, so the same log always totals the same.
    for start in open.into_values() {
        total += minutes_between(start, now);
    }
    total
}

/// The statistics of one Hari at `now`: Progres and raw focus minutes.
pub fn day_score(day: NaiveDate, tasks: &[Task], events: &[Event], now: NaiveDateTime) -> DayScore {
    DayScore {
        day,
        score: weighted_score(tasks, events, now),
        focus_minutes: focus_minutes(events, now),
    }
}

/// Weighted ratio per `Task::category`, highest score first and equal scores by category name.
///
/// The category string is used exactly as the task carries it, so every task without a category
/// lands in one group; a Hari without tasks has no group at all (A-KATEGORI).
pub fn category_scores(tasks: &[Task], events: &[Event], now: NaiveDateTime) -> Vec<CategoryScore> {
    let mut groups: BTreeMap<String, (f32, f32)> = BTreeMap::new();
    for task in tasks {
        let tally = tally_progress(task, events, now);
        let weight = task.weight as f32;
        let group = groups.entry(task.category.clone()).or_insert((0.0, 0.0));
        group.0 += weight;
        group.1 += weight * completion_ratio(task, &tally);
    }

    let mut scores: Vec<CategoryScore> = groups
        .into_iter()
        .map(|(category, (weight, weighted_ratio))| CategoryScore {
            category,
            score: if weight > 0.0 {
                100.0 * weighted_ratio / weight
            } else {
                0.0
            },
        })
        .collect();
    scores.sort_by(|left, right| {
        right
            .score
            .total_cmp(&left.score)
            .then_with(|| left.category.cmp(&right.category))
    });
    scores
}

/// Seven Haris ending on `end`, oldest first; a recorded Hari carries its score, the rest `None`.
pub fn last_seven(end: NaiveDate, recorded: &[DayScore]) -> Vec<WeekEntry> {
    (0..7)
        .rev()
        .map(|offset| {
            let day = end - TimeDelta::days(i64::from(offset));
            let score = recorded
                .iter()
                .find(|record| record.day == day)
                .map(|record| record.score);
            WeekEntry { day, score }
        })
        .collect()
}

/// How many Haris of the window reached S >= 50 (A-AKTIF).
pub fn active_days(week: &[WeekEntry]) -> u32 {
    week.iter()
        .filter(|entry| matches!(entry.score, Some(score) if score >= 50.0))
        .count() as u32
}

/// The highest score and the most focus minutes over every recorded Hari (A-REKOR).
pub fn records(recorded: &[DayScore]) -> Records {
    let mut best = Records {
        score: None,
        focus_minutes: None,
    };
    for record in recorded {
        best.score = Some(
            best.score
                .map_or(record.score, |score| score.max(record.score)),
        );
        best.focus_minutes = Some(best.focus_minutes.map_or(record.focus_minutes, |focus| {
            focus.max(record.focus_minutes)
        }));
    }
    best
}
