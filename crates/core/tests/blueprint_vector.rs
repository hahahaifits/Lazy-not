//! The Blueprint example at 19:09 and the momentum rules from ADR-0004.

mod support;

use core::{snapshot, CardStatus, Grade};
use support::*;

const TOLERANCE: f32 = 0.01;

#[test]
fn blueprint_19_09() {
    let tasks = blueprint_tasks();
    let events = blueprint_events(&tasks);

    let snap = snapshot(&tasks, &events, Some(80.0), at(19, 9));

    assert!(
        (snap.score - 58.333).abs() < TOLERANCE,
        "score = {}, want 58.333",
        snap.score
    );
    assert!(
        (snap.expected - 48.333).abs() < TOLERANCE,
        "expected = {}, want 48.333",
        snap.expected
    );
    assert!(
        (snap.pace() - 10.0).abs() < TOLERANCE,
        "pace = {}, want +10",
        snap.pace()
    );
    assert_eq!(snap.grade, Grade::C);
    assert!(
        (snap.momentum - 75.667).abs() < TOLERANCE,
        "momentum = {}, want 75.667",
        snap.momentum
    );

    // Rounded values printed by the Blueprint HUD.
    assert_eq!(snap.score.round() as u32, 58);
    assert_eq!(snap.expected.round() as u32, 48);
    assert_eq!(snap.pace().round() as i32, 10);
    assert_eq!(snap.momentum.round() as u32, 76);
}

#[test]
fn blueprint_19_09_cards() {
    let tasks = blueprint_tasks();
    let events = blueprint_events(&tasks);

    let snap = snapshot(&tasks, &events, Some(80.0), at(19, 9));
    assert_eq!(snap.cards.len(), 3);

    let olahraga = &snap.cards[0];
    assert_eq!(olahraga.title, "Olahraga");
    assert_eq!(olahraga.category, "Fisik");
    assert_eq!(olahraga.target, 20);
    assert_eq!(olahraga.achieved, 20);
    assert!((olahraga.ratio - 1.0).abs() < TOLERANCE);
    assert_eq!(olahraga.status, CardStatus::Done);
    assert!(!olahraga.late, "Olahraga finished before its due time");

    let jurnal = &snap.cards[1];
    assert_eq!(jurnal.title, "Baca jurnal");
    assert_eq!(jurnal.target, 10);
    assert_eq!(jurnal.achieved, 5);
    assert!((jurnal.ratio - 0.5).abs() < TOLERANCE);
    assert_eq!(jurnal.status, CardStatus::Running);

    let meja = &snap.cards[2];
    assert_eq!(meja.title, "Rapikan meja");
    assert_eq!(meja.achieved, 0);
    assert!((meja.ratio - 0.0).abs() < TOLERANCE);
    assert_eq!(meja.status, CardStatus::Todo);
}

#[test]
fn late_card_is_flagged() {
    let tasks = blueprint_tasks();
    let events = blueprint_events(&tasks);

    // 19:45: the jurnal task is past its 19:30 due time and still unfinished.
    let snap = snapshot(&tasks, &events, Some(80.0), at(19, 45));
    assert!(snap.cards[1].late, "jurnal is past 19:30 and unfinished");
    assert!(!snap.cards[0].late, "a finished card is never late");
    assert!(!snap.cards[2].late, "meja is not due until 21:00");
}

#[test]
fn first_day_momentum_is_score() {
    let tasks = blueprint_tasks();
    let events = blueprint_events(&tasks);

    let snap = snapshot(&tasks, &events, None, at(19, 9));
    assert!(
        (snap.momentum - snap.score).abs() < TOLERANCE,
        "first day: momentum {} must equal score {}",
        snap.momentum,
        snap.score
    );
}

#[test]
fn empty_day_keeps_momentum() {
    let snap = snapshot(&[], &[], Some(80.0), at(19, 9));
    assert!(snap.cards.is_empty());
    assert!(
        (snap.score - 0.0).abs() < TOLERANCE,
        "score = {}",
        snap.score
    );
    assert!(
        (snap.momentum - 80.0).abs() < TOLERANCE,
        "momentum = {}, want 80.0",
        snap.momentum
    );
    assert_eq!(snap.grade, Grade::D);

    let first_day = snapshot(&[], &[], None, at(19, 9));
    assert!((first_day.momentum - 0.0).abs() < TOLERANCE);
}
