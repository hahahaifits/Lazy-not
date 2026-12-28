//! Canonical UUIDv7 identifiers built from injected milliseconds and entropy.

use core::{EventId, TaskId};

const MILLIS: u64 = 1_798_000_000_000; // 2026-12-28-ish, exact date is irrelevant

fn version_digit(id: &str) -> char {
    id.chars()
        .nth(14)
        .expect("canonical UUID has 36 characters")
}

fn variant_digit(id: &str) -> char {
    id.chars()
        .nth(19)
        .expect("canonical UUID has 36 characters")
}

#[test]
fn task_id_is_canonical_uuid_v7() {
    let id = TaskId::new(MILLIS, 0).to_string();
    assert_eq!(id.len(), 36, "id = {id}");
    assert_eq!(version_digit(&id), '7', "id = {id}");
    assert!(
        matches!(variant_digit(&id), '8' | '9' | 'a' | 'b'),
        "variant digit = {}, id = {id}",
        variant_digit(&id)
    );
}

#[test]
fn event_id_is_canonical_uuid_v7() {
    let id = EventId::new(MILLIS, 7).to_string();
    assert_eq!(id.len(), 36, "id = {id}");
    assert_eq!(version_digit(&id), '7', "id = {id}");
}

#[test]
fn ids_differ_when_entropy_differs() {
    assert_ne!(TaskId::new(MILLIS, 0), TaskId::new(MILLIS, 1));
    assert_ne!(EventId::new(MILLIS, 0), EventId::new(MILLIS, 1));
}

#[test]
fn ids_sort_by_millisecond() {
    let earlier = TaskId::new(MILLIS, 5);
    let later = TaskId::new(MILLIS + 1, 0);
    assert!(earlier < later, "{earlier} must sort before {later}");
}

#[test]
fn ids_sort_by_entropy_within_one_millisecond() {
    let first = EventId::new(MILLIS, 1);
    let second = EventId::new(MILLIS, 2);
    assert!(first < second, "{first} must sort before {second}");
}
