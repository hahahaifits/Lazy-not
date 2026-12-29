//! `day_of` (the Hari boundary) and the `days` schedule rule (P-DAYS-A, 2026-12-29).
//!
//! Both are pure functions: the instant and the cutoff hour arrive as parameters, so these tests
//! never read a clock.

use chrono::{NaiveDate, NaiveDateTime};
use core::{day_of, parse_days_text};

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("fixture date is valid")
}

fn at(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> NaiveDateTime {
    date(year, month, day)
        .and_hms_opt(hour, minute, 0)
        .expect("fixture timestamp is valid")
}

#[test]
fn four_in_the_morning_starts_the_next_hari() {
    // The 04:00 boundary is a locked decision (ROADMAP.md §4).
    assert_eq!(day_of(at(2026, 12, 29, 3, 59), 4), date(2026, 12, 28));
    assert_eq!(day_of(at(2026, 12, 29, 4, 0), 4), date(2026, 12, 29));
    assert_eq!(day_of(at(2026, 12, 29, 23, 59), 4), date(2026, 12, 29));
}

#[test]
fn another_cutoff_hour_moves_the_break() {
    assert_eq!(day_of(at(2026, 12, 29, 5, 59), 6), date(2026, 12, 28));
    assert_eq!(day_of(at(2026, 12, 29, 6, 0), 6), date(2026, 12, 29));
}

#[test]
fn a_midnight_cutoff_keeps_the_plain_date() {
    assert_eq!(day_of(at(2026, 12, 29, 0, 0), 0), date(2026, 12, 29));
    assert_eq!(day_of(at(2026, 12, 29, 23, 59), 0), date(2026, 12, 29));
    assert_eq!(day_of(at(2026, 12, 29, 0, 0), 23), date(2026, 12, 28));
}

#[test]
#[should_panic(expected = "day_start_hour")]
fn an_hour_outside_the_clock_is_refused() {
    let _ = day_of(at(2026, 12, 29, 3, 59), 24);
}

#[test]
fn an_empty_schedule_matches_every_date() {
    // P-DAYS-A: a template without `days` appears on every Hari.
    let days = parse_days_text("").expect("empty schedule is valid");
    assert!(days.includes(date(2026, 12, 28)));
    assert!(days.includes(date(2026, 12, 29)));
    assert!(days.includes(date(2030, 1, 1)));
}

#[test]
fn a_weekday_matches_only_that_weekday() {
    // 2026-12-28 is a Monday, 2026-12-31 a Thursday.
    let days = parse_days_text("thu").expect("weekday schedule is valid");
    assert!(!days.includes(date(2026, 12, 28)));
    assert!(days.includes(date(2026, 12, 31)));
    assert!(days.includes(date(2027, 1, 7)));
}

#[test]
fn a_single_date_matches_only_that_date() {
    let days = parse_days_text("2026-12-29").expect("date schedule is valid");
    assert!(days.includes(date(2026, 12, 29)));
    assert!(!days.includes(date(2026, 12, 28)));
    assert!(!days.includes(date(2027, 12, 29)));
}

#[test]
fn a_full_range_matches_every_day_of_the_week() {
    let days = parse_days_text("mon-sun").expect("range schedule is valid");
    // Monday 2026-12-28 through Sunday 2027-01-03.
    let week = [
        date(2026, 12, 28),
        date(2026, 12, 29),
        date(2026, 12, 30),
        date(2026, 12, 31),
        date(2027, 1, 1),
        date(2027, 1, 2),
        date(2027, 1, 3),
    ];
    for day in week {
        assert!(days.includes(day), "{day} should match mon-sun");
    }
}

#[test]
fn a_two_day_list_matches_both_and_nothing_else() {
    let days = parse_days_text("mon;thu").expect("list schedule is valid");
    assert!(days.includes(date(2026, 12, 28)));
    assert!(!days.includes(date(2026, 12, 29)));
    assert!(days.includes(date(2026, 12, 31)));
}

#[test]
fn broken_days_text_is_an_error_not_a_mismatch() {
    for text in ["xyz", "mon-funday", "2026-13-01"] {
        let error = parse_days_text(text).expect_err("broken schedule must be refused");
        assert!(
            !error.to_string().is_empty(),
            "the error for `{text}` needs a message"
        );
    }
}
