//! What each card offers as a click, checked without a window (PLAN M3.2 R6, R11).
//!
//! A "click" here is one call to the queue; the amount box is the only control that also needs a
//! typed number, and typing is not a click.

use app::controls::{self, Control};
use core::{Action, Card, CardStatus, TaskId, TaskKind};

/// One fixed id: `TaskId::new` is not deterministic (its remaining bits come from the OS random
/// source), so a parsed canonical UUIDv7 is the only way two calls return the same value.
fn task() -> TaskId {
    "01900000-0000-7000-8000-000000000001"
        .parse()
        .expect("the fixture id is canonical UUIDv7")
}

fn card(kind: TaskKind, status: CardStatus, timer_running: bool) -> Card {
    Card {
        task_id: task(),
        title: "Contoh".to_string(),
        category: "Umum".to_string(),
        kind,
        target: 10,
        achieved: 0,
        ratio: 0.0,
        status,
        timer_running,
        late: false,
    }
}

fn actions(kind: TaskKind, status: CardStatus, running: bool) -> Vec<Action> {
    controls::card_controls(&card(kind, status, running))
        .iter()
        .filter_map(|control| control.action())
        .collect()
}

#[test]
fn a_check_card_offers_one_finish_button_and_undo() {
    let controls = controls::card_controls(&card(TaskKind::Check, CardStatus::Todo, false));
    assert_eq!(
        controls,
        vec![
            Control::OneClick(Action::Check(task())),
            Control::OneClick(Action::Undo(task())),
        ]
    );
}

#[test]
fn a_count_card_offers_plus_one_plus_five_and_one_amount_box() {
    let controls = controls::card_controls(&card(TaskKind::Count, CardStatus::Todo, false));
    assert_eq!(
        controls,
        vec![
            Control::OneClick(Action::Add(task(), 1)),
            Control::OneClick(Action::Add(task(), 5)),
            Control::Amount(task()),
            Control::OneClick(Action::Undo(task())),
        ]
    );
    assert_eq!(
        controls
            .iter()
            .filter(|control| matches!(control, Control::Amount(_)))
            .count(),
        1,
        "exactly one typed-amount control"
    );
}

#[test]
fn a_duration_card_offers_start_or_pause_following_the_timer() {
    let idle = controls::card_controls(&card(TaskKind::Duration, CardStatus::Todo, false));
    assert_eq!(
        idle,
        vec![
            Control::OneClick(Action::Start(task())),
            Control::OneClick(Action::Undo(task())),
        ]
    );

    let running = controls::card_controls(&card(TaskKind::Duration, CardStatus::Running, true));
    assert_eq!(
        running,
        vec![
            Control::OneClick(Action::Pause(task())),
            Control::OneClick(Action::Undo(task())),
        ],
        "a running timer offers pause, never a second start"
    );
}

#[test]
fn a_done_card_hides_check_add_and_start_but_keeps_undo() {
    for (kind, running) in [
        (TaskKind::Check, false),
        (TaskKind::Count, false),
        (TaskKind::Duration, false),
    ] {
        let controls = controls::card_controls(&card(kind, CardStatus::Done, running));
        assert_eq!(
            controls,
            vec![Control::OneClick(Action::Undo(task()))],
            "{kind:?} done keeps only undo"
        );
    }
}

#[test]
fn a_done_timer_can_still_be_paused() {
    // The target may be reached while the segment is still open; without the pause button that
    // segment could never be closed, and undo is refused while a timer runs.
    let controls = controls::card_controls(&card(TaskKind::Duration, CardStatus::Done, true));
    assert_eq!(
        controls,
        vec![
            Control::OneClick(Action::Pause(task())),
            Control::OneClick(Action::Undo(task())),
        ]
    );
    assert!(
        !actions(TaskKind::Duration, CardStatus::Done, true).contains(&Action::Start(task())),
        "a done card offers no start"
    );
}

#[test]
fn no_control_asks_for_a_second_click() {
    for kind in [TaskKind::Check, TaskKind::Count, TaskKind::Duration] {
        for status in [CardStatus::Todo, CardStatus::Running, CardStatus::Done] {
            for running in [false, true] {
                let controls = controls::card_controls(&card(kind, status, running));
                let typed = controls
                    .iter()
                    .filter(|control| control.action().is_none())
                    .count();
                assert!(
                    typed <= 1,
                    "{kind:?}/{status:?} has {typed} controls that are not one click"
                );
                assert_eq!(
                    controls.last(),
                    Some(&Control::OneClick(Action::Undo(task()))),
                    "undo stays reachable"
                );
            }
        }
    }
}

#[test]
fn a_typed_amount_becomes_one_add_action() {
    assert_eq!(
        controls::add_amount_action(task(), " 3 "),
        Ok(Action::Add(task(), 3))
    );
    assert_eq!(
        controls::add_amount_action(task(), "0"),
        Err("jumlah harus minimal 1".to_string()),
        "the message matches core's own wording for zero"
    );
    assert!(controls::add_amount_action(task(), "").is_err());
    assert!(controls::add_amount_action(task(), "dua").is_err());
    assert!(controls::add_amount_action(task(), "-1").is_err());
}

#[test]
fn every_control_carries_a_label_and_a_tooltip() {
    for kind in [TaskKind::Check, TaskKind::Count, TaskKind::Duration] {
        for control in controls::card_controls(&card(kind, CardStatus::Running, true)) {
            assert!(
                !controls::control_label(control).trim().is_empty(),
                "{control:?} has a label"
            );
            assert!(
                !controls::control_tooltip(control).trim().is_empty(),
                "{control:?} has a tooltip"
            );
        }
    }
}
