//! Statistics vectors from the Blueprint: per-category scores, one Hari's score with its raw timer
//! minutes, the seven-day window, active days, and personal records (PLAN M4.2 R2).
//!
//! Every value here is a pure function of the injected rows and instant; no test reads a clock.

mod support;

use chrono::{Datelike, NaiveDate, Weekday};
use core::{
    active_days, category_scores, day_score, last_seven, records, snapshot, DayScore, EventKind,
    TaskKind,
};
use support::*;

const TOLERANCE: f32 = 0.01;

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("fixture date is valid")
}

fn assert_close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{actual} is not {expected} within 0.01"
    );
}

/// One recorded Hari with an explicit focus total, so the record vector pins both maxima.
fn score_of(day: NaiveDate, score: f32, focus_minutes: f32) -> DayScore {
    DayScore {
        day,
        score,
        focus_minutes,
    }
}

#[test]
fn the_blueprint_categories_are_weighted_ratios() {
    let tasks = blueprint_tasks();
    let events = blueprint_events(&tasks);

    let scores = category_scores(&tasks, &events, at(19, 9));
    let names: Vec<&str> = scores.iter().map(|score| score.category.as_str()).collect();
    assert_eq!(
        names,
        ["Fisik", "Akademik", "Rumah"],
        "highest score first, equal scores by category name"
    );
    assert_close(scores[0].score, 100.0);
    assert_close(scores[1].score, 50.0);
    assert_close(scores[2].score, 0.0);
}

#[test]
fn two_tasks_in_one_category_average_by_weight() {
    let tasks = vec![
        task(10, "Satu", "Fisik", TaskKind::Count, 10, 2, None),
        task(11, "Dua", "Fisik", TaskKind::Count, 10, 1, None),
    ];
    let events = vec![
        event(20, &tasks[0], at(9, 0), EventKind::Progress(10)),
        event(21, &tasks[1], at(9, 0), EventKind::Progress(5)),
    ];

    let scores = category_scores(&tasks, &events, at(12, 0));
    assert_eq!(scores.len(), 1);
    assert_eq!(scores[0].category, "Fisik");
    // (2 * 1 + 1 * 0.5) / 3 = 83.33.
    assert_close(scores[0].score, 83.333);
}

#[test]
fn an_empty_category_is_one_group() {
    let tasks = vec![
        task(30, "Satu", "", TaskKind::Check, 0, 1, None),
        task(31, "Dua", "", TaskKind::Check, 0, 1, None),
    ];
    let events = vec![event(40, &tasks[0], at(9, 0), EventKind::Progress(1))];

    let scores = category_scores(&tasks, &events, at(12, 0));
    assert_eq!(scores.len(), 1, "every empty category is the same group");
    assert_eq!(scores[0].category, "");
    // One of two equal-weight checks done: (1 * 1 + 1 * 0) / 2 = 50.
    assert_close(scores[0].score, 50.0);
}

#[test]
fn no_task_means_no_category() {
    assert!(category_scores(&[], &[], at(19, 9)).is_empty());
}

#[test]
fn a_hari_score_is_the_snapshot_score_with_raw_timer_minutes() {
    let tasks = blueprint_tasks();
    let mut events = blueprint_events(&tasks);
    let day = date(2026, 12, 28);
    let now = at(19, 9);

    let scored = day_score(day, &tasks, &events, now);
    assert_eq!(scored.day, day);
    assert_close(scored.score, 58.333);
    assert_close(scored.score, snapshot(&tasks, &events, None, now).score);
    // The single 06:30-06:50 segment: 20 minutes.
    assert_close(scored.focus_minutes, 20.0);

    // A segment still open at `now` counts up to `now`; it is not capped at the target either.
    events.push(event(9, &tasks[0], at(19, 0), EventKind::Start));
    let open = day_score(day, &tasks, &events, now);
    assert_close(open.focus_minutes, 29.0);
    assert_close(open.score, 58.333);
}

#[test]
fn progress_and_corrections_do_not_change_focus_minutes() {
    let tasks = blueprint_tasks();
    let mut events = blueprint_events(&tasks);
    let day = date(2026, 12, 28);

    assert_close(
        day_score(day, &tasks, &events, at(19, 9)).focus_minutes,
        20.0,
    );

    events.push(event(7, &tasks[1], at(19, 5), EventKind::Correction(-2)));
    events.push(event(8, &tasks[1], at(19, 6), EventKind::Progress(3)));
    assert_close(
        day_score(day, &tasks, &events, at(19, 9)).focus_minutes,
        20.0,
    );
}

#[test]
fn the_week_window_is_seven_days_ending_today() {
    let end = date(2026, 12, 29);
    let recorded = [
        score_of(date(2026, 12, 23), 80.0, 120.0),
        score_of(date(2026, 12, 27), 50.0, 400.0),
        score_of(date(2026, 12, 29), 0.0, 20.0),
        // Outside the window on both sides: ignored.
        score_of(date(2026, 12, 10), 99.0, 999.0),
        score_of(date(2027, 1, 2), 99.0, 999.0),
    ];

    let week = last_seven(end, &recorded);
    let days: Vec<NaiveDate> = week.iter().map(|entry| entry.day).collect();
    assert_eq!(
        days,
        [
            date(2026, 12, 23),
            date(2026, 12, 24),
            date(2026, 12, 25),
            date(2026, 12, 26),
            date(2026, 12, 27),
            date(2026, 12, 28),
            date(2026, 12, 29),
        ],
        "exactly seven Haris, oldest first, ending on `end`"
    );
    assert_eq!(week[0].day.weekday(), Weekday::Wed, "2026-12-23 is a Rabu");

    assert_close(week[0].score.expect("23 is recorded"), 80.0);
    assert!(week[1].score.is_none(), "24 has no day task");
    assert!(week[2].score.is_none(), "25 has no day task");
    assert!(week[3].score.is_none(), "26 has no day task");
    assert_close(week[4].score.expect("27 is recorded"), 50.0);
    assert!(week[5].score.is_none(), "28 has no day task");
    assert_close(week[6].score.expect("29 is recorded"), 0.0);
}

#[test]
fn active_days_count_scores_of_fifty_or_more() {
    let end = date(2026, 12, 29);
    let recorded = [
        score_of(date(2026, 12, 23), 80.0, 120.0),
        score_of(date(2026, 12, 27), 50.0, 400.0),
        score_of(date(2026, 12, 29), 0.0, 20.0),
    ];

    assert_eq!(active_days(&last_seven(end, &recorded)), 2);

    // 49.9 is not active; 50.0 is.
    let edge = [
        score_of(date(2026, 12, 28), 49.9, 0.0),
        score_of(date(2026, 12, 29), 50.0, 0.0),
    ];
    assert_eq!(active_days(&last_seven(end, &edge)), 1);
}

#[test]
fn records_take_the_best_of_every_recorded_hari() {
    let recorded = [
        score_of(date(2026, 12, 23), 80.0, 120.0),
        score_of(date(2026, 12, 27), 50.0, 400.0),
        score_of(date(2026, 12, 29), 0.0, 20.0),
    ];

    let best = records(&recorded);
    assert_close(best.score.expect("three Haris are recorded"), 80.0);
    assert_close(best.focus_minutes.expect("three Haris are recorded"), 400.0);
}

#[test]
fn an_empty_history_has_seven_empty_rows_and_no_record() {
    let week = last_seven(date(2026, 12, 29), &[]);
    assert_eq!(week.len(), 7);
    assert!(week.iter().all(|entry| entry.score.is_none()));
    assert_eq!(active_days(&week), 0);

    let best = records(&[]);
    assert_eq!(best.score, None);
    assert_eq!(best.focus_minutes, None);
}
