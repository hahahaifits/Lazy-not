//! Clamps, invariants, and E(t) behaviour.

mod support;

use core::{snapshot, CardStatus, EventKind, TaskKind};
use support::*;

const TOLERANCE: f32 = 0.01;

#[test]
fn achievement_is_clamped_to_target() {
    let tasks = vec![task(
        1,
        "Baca jurnal",
        "Akademik",
        TaskKind::Count,
        20,
        1,
        None,
    )];
    let events = vec![event(1, &tasks[0], at(9, 0), EventKind::Progress(30))];

    let snap = snapshot(&tasks, &events, None, at(12, 0));
    assert_eq!(snap.cards[0].achieved, 20);
    assert!((snap.cards[0].ratio - 1.0).abs() < TOLERANCE);
    assert_eq!(snap.cards[0].status, CardStatus::Done);
    assert!((snap.score - 100.0).abs() < TOLERANCE);
}

#[test]
fn timer_minutes_are_clamped_to_target() {
    let tasks = vec![task(
        1,
        "Olahraga",
        "Fisik",
        TaskKind::Duration,
        20,
        1,
        None,
    )];
    let events = vec![
        event(1, &tasks[0], at(10, 0), EventKind::Start),
        event(2, &tasks[0], at(11, 0), EventKind::Pause),
    ];

    let snap = snapshot(&tasks, &events, None, at(12, 0));
    assert_eq!(snap.cards[0].achieved, 20);
    assert!((snap.cards[0].ratio - 1.0).abs() < TOLERANCE);
    assert_eq!(snap.cards[0].status, CardStatus::Done);
}

#[test]
fn open_timer_runs_until_now() {
    let tasks = vec![task(
        1,
        "Olahraga",
        "Fisik",
        TaskKind::Duration,
        30,
        1,
        None,
    )];
    let events = vec![event(1, &tasks[0], at(10, 0), EventKind::Start)];

    let snap = snapshot(&tasks, &events, None, at(10, 10));
    assert_eq!(snap.cards[0].achieved, 10);
    assert!((snap.cards[0].ratio - 10.0 / 30.0).abs() < TOLERANCE);
    assert_eq!(snap.cards[0].status, CardStatus::Running);
}

#[test]
fn negative_progress_reverts_a_check() {
    let tasks = vec![task(
        1,
        "Rapikan meja",
        "Rumah",
        TaskKind::Check,
        0,
        1,
        None,
    )];
    let events = vec![
        event(1, &tasks[0], at(9, 0), EventKind::Progress(1)),
        event(2, &tasks[0], at(9, 5), EventKind::Progress(-1)),
    ];

    let snap = snapshot(&tasks, &events, None, at(12, 0));
    assert_eq!(snap.cards[0].achieved, 0);
    assert!((snap.cards[0].ratio - 0.0).abs() < TOLERANCE);
    assert_eq!(snap.cards[0].status, CardStatus::Todo);
    assert!((snap.score - 0.0).abs() < TOLERANCE);
}

#[test]
fn check_task_without_target_is_allowed() {
    let tasks = vec![task(
        1,
        "Rapikan meja",
        "Rumah",
        TaskKind::Check,
        0,
        1,
        None,
    )];
    let events = vec![event(1, &tasks[0], at(9, 0), EventKind::Progress(1))];

    let snap = snapshot(&tasks, &events, None, at(12, 0));
    assert!((snap.score - 100.0).abs() < TOLERANCE);
    assert_eq!(snap.grade, core::Grade::S);
}

#[test]
#[should_panic(expected = "weight 0")]
fn zero_weight_panics() {
    let tasks = vec![task(1, "Olahraga", "Fisik", TaskKind::Check, 0, 0, None)];
    let _ = snapshot(&tasks, &[], None, at(12, 0));
}

#[test]
#[should_panic(expected = "target 0")]
fn count_with_zero_target_panics() {
    let tasks = vec![task(
        1,
        "Baca jurnal",
        "Akademik",
        TaskKind::Count,
        0,
        1,
        None,
    )];
    let _ = snapshot(&tasks, &[], None, at(12, 0));
}

#[test]
#[should_panic(expected = "target 0")]
fn duration_with_zero_target_panics() {
    let tasks = vec![task(1, "Olahraga", "Fisik", TaskKind::Duration, 0, 1, None)];
    let _ = snapshot(&tasks, &[], None, at(12, 0));
}

#[test]
fn task_without_due_time_moves_from_08_to_22() {
    let tasks = vec![task(
        1,
        "Baca jurnal",
        "Akademik",
        TaskKind::Count,
        10,
        1,
        None,
    )];

    let snap = snapshot(&tasks, &[], None, at(15, 0));
    assert!(
        (snap.expected - 50.0).abs() < TOLERANCE,
        "expected = {}, want 50",
        snap.expected
    );
}

#[test]
fn expected_ratio_uses_thirty_minute_window_for_count() {
    let tasks = vec![task(
        1,
        "Baca jurnal",
        "Akademik",
        TaskKind::Count,
        10,
        1,
        Some((19, 30)),
    )];

    let before = snapshot(&tasks, &[], None, at(18, 0));
    assert!(
        (before.expected - 0.0).abs() < TOLERANCE,
        "18:00 is before 19:00"
    );

    let halfway = snapshot(&tasks, &[], None, at(19, 15));
    assert!(
        (halfway.expected - 50.0).abs() < TOLERANCE,
        "19:15 is halfway through 19:00-19:30, got {}",
        halfway.expected
    );

    let after = snapshot(&tasks, &[], None, at(20, 0));
    assert!(
        (after.expected - 100.0).abs() < TOLERANCE,
        "20:00 is past 19:30"
    );
}

#[test]
fn expected_ratio_uses_target_minutes_for_duration() {
    let tasks = vec![task(
        1,
        "Olahraga",
        "Fisik",
        TaskKind::Duration,
        20,
        1,
        Some((7, 0)),
    )];

    // 20 minutes before 07:00 is 06:40, so 06:50 is halfway.
    let snap = snapshot(&tasks, &[], None, at(6, 50));
    assert!(
        (snap.expected - 50.0).abs() < TOLERANCE,
        "expected = {}, want 50",
        snap.expected
    );
}
