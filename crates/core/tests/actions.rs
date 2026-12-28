//! One user `Action` becomes exactly one append-only `event`; undo becomes one correction.

mod support;

use core::{
    record_action, snapshot, Action, ActionError, CardStatus, Event, EventId, EventKind, Task,
    TaskId, TaskKind,
};
use support::*;

/// A fresh id per call.
///
/// `EventId::new` is not deterministic (its remaining bits come from the OS random source, see
/// REVIEW-M1.2 finding 7), so a test builds one id, passes it, and compares against that same
/// value; it never builds two ids from one `(millis, entropy)` pair and expects them to match.
fn event_id(millis: u64) -> EventId {
    EventId::new(1_798_000_000_000 + millis, 0)
}

fn check_task() -> Task {
    task(1, "Rapikan meja", "Rumah", TaskKind::Check, 0, 1, None)
}

fn count_task() -> Task {
    task(2, "Baca jurnal", "Akademik", TaskKind::Count, 10, 1, None)
}

fn duration_task() -> Task {
    task(3, "Olahraga", "Fisik", TaskKind::Duration, 20, 1, None)
}

#[test]
fn check_becomes_progress_and_undo_restores_todo() {
    let tasks = vec![check_task()];
    let task_id = tasks[0].id;
    let now = at(9, 0);

    let id = event_id(1);
    let checked = record_action(&tasks, &[], Action::Check(task_id), now, id)
        .expect("fresh check is allowed");
    assert_eq!(checked.id, id);
    assert_eq!(checked.task_id, task_id);
    assert_eq!(checked.at, now);
    assert_eq!(checked.kind, EventKind::Progress(1));

    let mut events = vec![checked];
    let snap = snapshot(&tasks, &events, None, now);
    assert_eq!(snap.cards[0].achieved, 1);
    assert_eq!(snap.cards[0].status, CardStatus::Done);

    let undo = record_action(
        &tasks,
        &events,
        Action::Undo(task_id),
        at(9, 5),
        event_id(2),
    )
    .expect("undoing the last action is allowed");
    assert_eq!(undo.kind, EventKind::Correction(-1));
    events.push(undo);

    let snap = snapshot(&tasks, &events, None, at(9, 6));
    assert_eq!(snap.cards[0].achieved, 0);
    assert_eq!(snap.cards[0].status, CardStatus::Todo);
    assert!((snap.score - 0.0).abs() < 0.01, "score = {}", snap.score);
}

#[test]
fn count_add_five_and_undo_twice_is_rejected() {
    let tasks = vec![count_task()];
    let task_id = tasks[0].id;
    let now = at(19, 0);

    let added = record_action(&tasks, &[], Action::Add(task_id, 5), now, event_id(3))
        .expect("adding to a fresh count task is allowed");
    assert_eq!(added.kind, EventKind::Progress(5));
    let mut events = vec![added];

    let snap = snapshot(&tasks, &events, None, now);
    assert_eq!(snap.cards[0].achieved, 5);
    assert_eq!(snap.cards[0].status, CardStatus::Running);

    let undo = record_action(
        &tasks,
        &events,
        Action::Undo(task_id),
        at(19, 5),
        event_id(4),
    )
    .expect("undoing the last action is allowed");
    assert_eq!(undo.kind, EventKind::Correction(-5));
    events.push(undo);

    let snap = snapshot(&tasks, &events, None, at(19, 6));
    assert_eq!(snap.cards[0].achieved, 0);
    assert_eq!(snap.cards[0].status, CardStatus::Todo);

    // A second undo has nothing left: an error, not `Correction(0)` and not a negative amount.
    let again = record_action(
        &tasks,
        &events,
        Action::Undo(task_id),
        at(19, 7),
        event_id(5),
    );
    assert_eq!(again, Err(ActionError::NothingToUndo(task_id)));
}

#[test]
fn duration_segment_and_undo_remove_its_minutes() {
    let tasks = vec![duration_task()];
    let task_id = tasks[0].id;

    let start = record_action(&tasks, &[], Action::Start(task_id), at(6, 30), event_id(6))
        .expect("starting a fresh timer is allowed");
    assert_eq!(start.kind, EventKind::Start);

    let pause = record_action(
        &tasks,
        std::slice::from_ref(&start),
        Action::Pause(task_id),
        at(6, 40),
        event_id(7),
    )
    .expect("pausing an open segment is allowed");
    assert_eq!(pause.kind, EventKind::Pause);

    let mut events = vec![start, pause];
    let snap = snapshot(&tasks, &events, None, at(6, 40));
    assert_eq!(snap.cards[0].achieved, 10);
    assert_eq!(snap.cards[0].status, CardStatus::Running);

    let undo = record_action(
        &tasks,
        &events,
        Action::Undo(task_id),
        at(6, 45),
        event_id(8),
    )
    .expect("undoing a closed segment is allowed");
    assert_eq!(undo.kind, EventKind::Correction(-10));
    events.push(undo);

    let snap = snapshot(&tasks, &events, None, at(6, 46));
    assert_eq!(snap.cards[0].achieved, 0);
    assert_eq!(snap.cards[0].status, CardStatus::Todo);
}

#[test]
fn repeated_segments_add_up_and_stop_at_target() {
    let tasks = vec![duration_task()];
    let task_id = tasks[0].id;
    let mut events = Vec::new();

    let segments = [((9, 0), (9, 10)), ((9, 20), (9, 30)), ((9, 40), (10, 0))];
    for (index, ((start_hour, start_minute), (pause_hour, pause_minute))) in
        segments.into_iter().enumerate()
    {
        let start = record_action(
            &tasks,
            &events,
            Action::Start(task_id),
            at(start_hour, start_minute),
            event_id(20 + index as u64 * 2),
        )
        .expect("starting after a pause is allowed");
        events.push(start);

        let pause = record_action(
            &tasks,
            &events,
            Action::Pause(task_id),
            at(pause_hour, pause_minute),
            event_id(21 + index as u64 * 2),
        )
        .expect("pausing an open segment is allowed");
        events.push(pause);
    }

    let snap = snapshot(&tasks, &events, None, at(10, 0));
    assert_eq!(snap.cards[0].achieved, 20);
    assert_eq!(snap.cards[0].status, CardStatus::Done);
}

#[test]
fn wrong_kind_and_empty_actions_are_errors() {
    let tasks = vec![check_task(), count_task(), duration_task()];
    let check_id = tasks[0].id;
    let count_id = tasks[1].id;
    let duration_id = tasks[2].id;

    assert_eq!(
        record_action(
            &tasks,
            &[],
            Action::Add(count_id, 0),
            at(9, 0),
            event_id(40)
        ),
        Err(ActionError::ZeroAmount)
    );
    assert_eq!(
        record_action(&tasks, &[], Action::Check(count_id), at(9, 0), event_id(41)),
        Err(ActionError::WrongKind {
            task_id: count_id,
            kind: TaskKind::Count,
        })
    );
    assert_eq!(
        record_action(
            &tasks,
            &[],
            Action::Add(duration_id, 5),
            at(9, 0),
            event_id(42)
        ),
        Err(ActionError::WrongKind {
            task_id: duration_id,
            kind: TaskKind::Duration,
        })
    );
    assert_eq!(
        record_action(&tasks, &[], Action::Start(check_id), at(9, 0), event_id(43)),
        Err(ActionError::WrongKind {
            task_id: check_id,
            kind: TaskKind::Check,
        })
    );
    assert_eq!(
        record_action(&tasks, &[], Action::Pause(count_id), at(9, 0), event_id(44)),
        Err(ActionError::WrongKind {
            task_id: count_id,
            kind: TaskKind::Count,
        })
    );
    // Undo without a single event.
    assert_eq!(
        record_action(&tasks, &[], Action::Undo(check_id), at(9, 0), event_id(45)),
        Err(ActionError::NothingToUndo(check_id))
    );
    // Pause without an open segment.
    assert_eq!(
        record_action(
            &tasks,
            &[],
            Action::Pause(duration_id),
            at(9, 0),
            event_id(46)
        ),
        Err(ActionError::NotRunning(duration_id))
    );
}

#[test]
fn unknown_task_is_an_error() {
    let tasks = vec![check_task()];
    let ghost = TaskId::new(99, 0);

    assert_eq!(
        record_action(&tasks, &[], Action::Check(ghost), at(9, 0), event_id(50)),
        Err(ActionError::TaskNotFound(ghost))
    );
}

#[test]
fn double_start_finished_check_and_running_undo_are_errors() {
    let tasks = vec![check_task(), duration_task()];
    let check_id = tasks[0].id;
    let duration_id = tasks[1].id;

    let checked = record_action(&tasks, &[], Action::Check(check_id), at(9, 0), event_id(60))
        .expect("fresh check is allowed");
    assert_eq!(
        record_action(
            &tasks,
            &[checked],
            Action::Check(check_id),
            at(9, 1),
            event_id(61)
        ),
        Err(ActionError::AlreadyDone(check_id))
    );

    let started = record_action(
        &tasks,
        &[],
        Action::Start(duration_id),
        at(10, 0),
        event_id(62),
    )
    .expect("starting a fresh timer is allowed");
    let log = std::slice::from_ref(&started);
    assert_eq!(
        record_action(
            &tasks,
            log,
            Action::Start(duration_id),
            at(10, 1),
            event_id(63)
        ),
        Err(ActionError::TimerRunning(duration_id))
    );
    // Undo while the timer is still open: pause first.
    assert_eq!(
        record_action(
            &tasks,
            log,
            Action::Undo(duration_id),
            at(10, 5),
            event_id(64)
        ),
        Err(ActionError::TimerRunning(duration_id))
    );
}

#[test]
fn undo_of_a_zero_length_segment_is_an_error() {
    let tasks = vec![duration_task()];
    let task_id = tasks[0].id;

    let start = record_action(&tasks, &[], Action::Start(task_id), at(10, 0), event_id(70))
        .expect("starting a fresh timer is allowed");
    let pause = record_action(
        &tasks,
        std::slice::from_ref(&start),
        Action::Pause(task_id),
        at(10, 0),
        event_id(71),
    )
    .expect("pausing an open segment is allowed");

    assert_eq!(
        record_action(
            &tasks,
            &[start, pause],
            Action::Undo(task_id),
            at(10, 1),
            event_id(72)
        ),
        Err(ActionError::NothingToUndo(task_id))
    );
}

#[test]
fn the_event_slice_is_never_edited() {
    let tasks = vec![duration_task()];
    let task_id = tasks[0].id;
    let mut events: Vec<Event> = vec![event(80, &tasks[0], at(10, 0), EventKind::Start)];

    let before = events.clone();
    let pause = record_action(
        &tasks,
        &events,
        Action::Pause(task_id),
        at(10, 10),
        event_id(81),
    )
    .expect("pausing an open segment is allowed");
    assert_eq!(events, before, "recording must not touch the input log");

    events.push(pause);
    let before_undo = events.clone();
    let undo = record_action(
        &tasks,
        &events,
        Action::Undo(task_id),
        at(10, 15),
        event_id(82),
    )
    .expect("undoing a closed segment is allowed");
    assert_eq!(events, before_undo, "undo must not touch the input log");
    let _ = undo;
}
