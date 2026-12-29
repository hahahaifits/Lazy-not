//! `Card::timer_running` mirrors the timer state that `record_action` already enforces.
//!
//! The board needs the state to draw "Mulai" or "Jeda"; it must not copy `core::timer_running`
//! (PLAN M3.2 A-TIMER-VISIBLE), so the value travels in the card.

mod support;

use core::{
    record_action, snapshot, Action, ActionError, CardStatus, EventId, EventKind, TaskKind,
};
use support::*;

fn event_id(millis: u64) -> EventId {
    EventId::new(1_798_000_000_000 + millis, 0)
}

#[test]
fn an_open_segment_marks_the_card_as_running() {
    let tasks = vec![task(
        1,
        "Olahraga",
        "Fisik",
        TaskKind::Duration,
        20,
        2,
        None,
    )];
    let events = vec![event(1, &tasks[0], at(6, 30), EventKind::Start)];

    let running = snapshot(&tasks, &events, None, at(6, 35));
    assert!(
        running.cards[0].timer_running,
        "a Start without a Pause is a running timer"
    );
    assert_eq!(running.cards[0].status, CardStatus::Running);
    assert_eq!(running.cards[0].achieved, 5);

    // The card and the action rule agree: `Start` is refused while the timer runs.
    let refused = record_action(
        &tasks,
        &events,
        Action::Start(tasks[0].id),
        at(6, 36),
        event_id(1),
    );
    assert_eq!(
        refused,
        Err(ActionError::TimerRunning(tasks[0].id)),
        "the card must not claim a start that core refuses"
    );

    let mut closed = events.clone();
    closed.push(event(2, &tasks[0], at(6, 50), EventKind::Pause));
    let paused = snapshot(&tasks, &closed, None, at(6, 51));
    assert!(
        !paused.cards[0].timer_running,
        "a closed segment is not running"
    );
}

#[test]
fn a_finished_timer_still_shows_as_running_until_paused() {
    let tasks = vec![task(
        1,
        "Olahraga",
        "Fisik",
        TaskKind::Duration,
        20,
        2,
        None,
    )];
    let events = vec![event(1, &tasks[0], at(6, 30), EventKind::Start)];

    // Thirty minutes against a twenty-minute target: the card is done, but the segment is open.
    let snap = snapshot(&tasks, &events, None, at(7, 0));
    assert_eq!(snap.cards[0].status, CardStatus::Done);
    assert!(
        snap.cards[0].timer_running,
        "a done card that never paused still has an open segment"
    );
}

#[test]
fn only_duration_cards_can_be_running() {
    let tasks = blueprint_tasks();
    let events = blueprint_events(&tasks);
    let snap = snapshot(&tasks, &events, None, at(19, 9));

    let olahraga = snap
        .cards
        .iter()
        .find(|card| card.title == "Olahraga")
        .expect("the fixture has Olahraga");
    assert_eq!(olahraga.status, CardStatus::Done);
    assert!(!olahraga.timer_running, "its segment was closed at 06:50");
    assert!(snap
        .cards
        .iter()
        .filter(|card| card.kind != TaskKind::Duration)
        .all(|card| !card.timer_running));
}
