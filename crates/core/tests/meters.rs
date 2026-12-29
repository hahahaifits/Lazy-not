//! Meter inputs for the HUD: yesterday's momentum as a value, and the next grade band
//! (PLAN M4.1 R2).
//!
//! Momentum history itself is assembled by `app`; this crate only has to hand the input back
//! unchanged and to name the band above the current score.

mod support;

use core::{grade_for, next_grade, snapshot, Grade};
use support::*;

const TOLERANCE: f32 = 0.01;

#[test]
fn the_snapshot_carries_the_previous_momentum_it_was_given() {
    let tasks = blueprint_tasks();
    let events = blueprint_events(&tasks);

    let with_history = snapshot(&tasks, &events, Some(80.0), at(19, 9));
    assert_eq!(
        with_history.prev_momentum,
        Some(80.0),
        "the input value is kept as given, not recomputed"
    );
    assert!(
        (with_history.momentum - 75.667).abs() < TOLERANCE,
        "momentum = {}, want 75.667",
        with_history.momentum
    );

    let first_day = snapshot(&tasks, &events, None, at(19, 9));
    assert_eq!(first_day.prev_momentum, None, "a first day has no history");
    assert!(
        (first_day.momentum - first_day.score).abs() < TOLERANCE,
        "first day: momentum {} must equal score {}",
        first_day.momentum,
        first_day.score
    );

    // A day without tasks leaves M alone and still reports the input it was handed.
    let empty = snapshot(&[], &[], Some(80.0), at(19, 9));
    assert_eq!(empty.prev_momentum, Some(80.0));
    assert!(
        (empty.momentum - 80.0).abs() < TOLERANCE,
        "an empty day keeps momentum at 80, got {}",
        empty.momentum
    );

    let empty_first_day = snapshot(&[], &[], None, at(19, 9));
    assert_eq!(empty_first_day.prev_momentum, None);
}

#[test]
fn the_next_grade_is_the_band_above() {
    assert_eq!(next_grade(58.0), Some((Grade::B, 70.0)));
    assert_eq!(next_grade(70.0), Some((Grade::A, 85.0)));
    assert_eq!(next_grade(85.0), Some((Grade::S, 95.0)));
    assert_eq!(next_grade(95.0), None, "S is the last band");
    assert_eq!(next_grade(100.0), None);
    assert_eq!(next_grade(40.0), Some((Grade::B, 70.0)));
    assert_eq!(next_grade(39.9), Some((Grade::C, 40.0)));
    assert_eq!(next_grade(0.0), Some((Grade::C, 40.0)));
}

#[test]
fn the_next_grade_agrees_with_grade_for_on_the_whole_range() {
    for whole in 0..=100 {
        let score = whole as f32;
        let here = grade_for(score);
        match next_grade(score) {
            Some((next, threshold)) => {
                assert!(
                    threshold > score,
                    "at {score}: the next band starts at {threshold}, not above the score"
                );
                assert_eq!(
                    grade_for(threshold),
                    next,
                    "at {score}: {threshold} must already be {next:?}"
                );
                assert_ne!(
                    grade_for(threshold - 0.01),
                    next,
                    "at {score}: nothing below {threshold} may already be {next:?}"
                );
                assert_ne!(here, next, "at {score}: {next:?} is not a next band");
                // Every value between the score and the threshold keeps the current grade, so the
                // table of `next_grade` is exactly the one `grade_for` uses.
                let mut value = score;
                while value < threshold {
                    assert_eq!(
                        grade_for(value),
                        here,
                        "at {score}: {value} must still be {here:?}"
                    );
                    value += 0.5;
                }
            }
            None => assert_eq!(
                here,
                Grade::S,
                "at {score}: only the last band has no next band"
            ),
        }
    }
}
