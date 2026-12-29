//! Reading canonical UUIDv7 identifiers back from text (`FromStr`).
//!
//! `crates/store` stores ids as their `Display` text, so it needs the inverse: parse canonical
//! text back into `TaskId` / `EventId`. Anything that is not a canonical hyphenated UUIDv7 is
//! rejected, so a corrupted row cannot turn into a plausible id.

use core::{EventId, TaskId};

const MILLIS: u64 = 1_798_000_000_000; // 2026-12-28-ish, exact date is irrelevant

#[test]
fn task_id_round_trips_through_text() {
    let id = TaskId::new(MILLIS, 5);
    let text = id.to_string();
    let parsed: TaskId = text.parse().expect("canonical UUIDv7 text parses");
    assert_eq!(parsed, id);
    assert_eq!(parsed.to_string(), text);
}

#[test]
fn event_id_round_trips_through_text() {
    let id = EventId::new(MILLIS, 11);
    let text = id.to_string();
    let parsed: EventId = text.parse().expect("canonical UUIDv7 text parses");
    assert_eq!(parsed, id);
    assert_eq!(parsed.to_string(), text);
}

#[test]
fn non_canonical_uuid_text_is_rejected() {
    let canonical = TaskId::new(MILLIS, 9).to_string();
    let simple = canonical.replace('-', "");
    let braced = format!("{{{canonical}}}");
    let urn = format!("urn:uuid:{canonical}");
    let upper = canonical.to_uppercase();
    let padded = format!(" {canonical}");
    let truncated = &canonical[..35];
    let cases = [
        simple.as_str(),
        braced.as_str(),
        urn.as_str(),
        upper.as_str(),
        padded.as_str(),
        truncated,
        "bukan-uuid",
        "",
    ];

    for text in cases {
        assert!(
            text.parse::<TaskId>().is_err(),
            "TaskId accepted non-canonical text {text:?}"
        );
        assert!(
            text.parse::<EventId>().is_err(),
            "EventId accepted non-canonical text {text:?}"
        );
    }
}

#[test]
fn non_v7_uuid_is_rejected() {
    let v4 = "2f1b3a1e-1c9d-4b7a-8a10-0d5c6e7f8a9b";
    let nil = "00000000-0000-0000-0000-000000000000";

    for text in [v4, nil] {
        assert!(
            text.parse::<TaskId>().is_err(),
            "TaskId accepted a non-v7 uuid {text:?}"
        );
        assert!(
            text.parse::<EventId>().is_err(),
            "EventId accepted a non-v7 uuid {text:?}"
        );
    }
}

#[test]
fn parse_error_explains_the_two_failures_differently() {
    let malformed = "bukan-uuid"
        .parse::<TaskId>()
        .expect_err("non-uuid text must not parse");
    let wrong_version = "2f1b3a1e-1c9d-4b7a-8a10-0d5c6e7f8a9b"
        .parse::<TaskId>()
        .expect_err("uuid v4 must not parse");

    let malformed_text = malformed.to_string();
    let wrong_version_text = wrong_version.to_string();
    assert!(!malformed_text.is_empty(), "error message is empty");
    assert!(!wrong_version_text.is_empty(), "error message is empty");
    assert_ne!(
        malformed_text, wrong_version_text,
        "malformed text and wrong version should not report the same thing"
    );
}
