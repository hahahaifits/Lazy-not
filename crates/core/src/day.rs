//! The Hari boundary: which date a wall-clock instant belongs to.
//!
//! A Hari starts at `day_start_hour` (04:00 by default, a locked decision), not at midnight. The
//! instant arrives as a parameter, so this module never reads a clock.

use chrono::{NaiveDate, NaiveDateTime, Timelike};

/// The Hari that `now` belongs to, given the `day_start_hour` cutoff.
///
/// `03:59` with a cutoff of `4` is still the previous date; `04:00` is the date of `now`.
///
/// # Panics
///
/// Panics with a message when `day_start_hour` is not a clock hour (`0..=23`). That invariant must
/// survive a release build, so it is not a `debug_assert!`.
pub fn day_of(now: NaiveDateTime, day_start_hour: u32) -> NaiveDate {
    assert!(
        day_start_hour < 24,
        "day_start_hour must be a clock hour 0-23, got {day_start_hour}"
    );
    if now.hour() >= day_start_hour {
        return now.date();
    }
    // Only the very first representable date has no previous day; a wall clock never reaches it.
    now.date()
        .pred_opt()
        .expect("a wall-clock date always has a previous day")
}
