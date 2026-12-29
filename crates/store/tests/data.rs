//! Round trips, the append-only log, and the invariants the schema refuses to store.

mod support;

use chrono::Timelike;
use core::{EventKind, TaskId, TaskKind};
use rusqlite::params;
use store::Store;

#[test]
fn a_setting_is_one_value_per_key() {
    let path = support::temp_db_path("settings");
    {
        let store = Store::open(&path).expect("open");
        store
            .set_setting("alpha", "0.2")
            .expect("write a new setting");
        store
            .set_setting("alpha", "0.3")
            .expect("overwrite the setting");
        assert_eq!(
            store.get_setting("alpha").expect("read").as_deref(),
            Some("0.3")
        );
        assert_eq!(
            store
                .get_setting("day_start_hour")
                .expect("read")
                .as_deref(),
            Some("4")
        );
    }

    let conn = support::raw(&path);
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM setting", [], |row| row.get(0))
        .expect("count settings");
    assert_eq!(count, 2, "one row per key, not one row per write");
    drop(conn);

    support::remove_db(&path);
}

#[test]
fn a_template_round_trips_every_column() {
    let path = support::temp_db_path("template");
    let store = Store::open(&path).expect("open");

    let mut full = support::template(1, "Baca buku", TaskKind::Count, 10);
    full.category = "Belajar".to_string();
    full.unit = Some("halaman".to_string());
    full.due_time = Some(support::time(20, 30, 0));
    full.weight = 3;
    full.days = "mon;thu".to_string();
    store
        .insert_template(&full)
        .expect("write a template with a unit");

    let mut bare = support::template(2, "Olahraga", TaskKind::Duration, 30);
    bare.unit = None;
    bare.due_time = Some(support::time(7, 0, 0));
    store
        .insert_template(&bare)
        .expect("write a template without a unit");

    assert_eq!(store.template(full.id).expect("read"), Some(full));
    let read = store
        .template(bare.id)
        .expect("read")
        .expect("the template exists");
    assert_eq!(read, bare);
    assert_eq!(read.unit, None);
    assert_eq!(store.template(TaskId::new(999, 0)).expect("read"), None);
    drop(store);

    support::remove_db(&path);
}

#[test]
fn a_task_round_trips_and_a_template_appears_once_per_day() {
    let path = support::temp_db_path("task");
    let day = support::date(2026, 12, 29);
    let next_day = support::date(2026, 12, 30);
    let store = Store::open(&path).expect("open");
    let template = support::template(1, "Baca buku", TaskKind::Count, 10);
    store.insert_template(&template).expect("write template");

    let mut task = support::task(2, "Baca buku", TaskKind::Count, 10);
    task.due_time = Some(support::time(21, 0, 0));
    task.weight = 2;
    store
        .insert_task(template.id, day, &task)
        .expect("write task");

    let data = store.day_data(day).expect("read day");
    assert_eq!(data.tasks, vec![task.clone()]);
    assert!(data.events.is_empty());

    let same_day = support::task(3, "Baca buku lagi", TaskKind::Count, 5);
    let duplicate = store.insert_task(template.id, day, &same_day);
    assert!(duplicate.is_err(), "one template may appear once per day");

    let next = support::task(4, "Baca buku", TaskKind::Count, 10);
    store
        .insert_task(template.id, next_day, &next)
        .expect("the same template on another day");
    drop(store);

    support::remove_db(&path);
}

#[test]
fn events_round_trip_all_four_kinds_in_time_order() {
    let path = support::temp_db_path("events");
    let day = support::date(2026, 12, 29);
    let start_at = support::stamp(9, 0, 0)
        .with_nanosecond(123_456_789)
        .expect("the fixture timestamp keeps its fraction");

    let events = {
        let store = Store::open(&path).expect("open");
        let template = support::template(1, "Olahraga", TaskKind::Duration, 30);
        store.insert_template(&template).expect("write template");
        let task = support::task(2, "Olahraga", TaskKind::Duration, 30);
        store
            .insert_task(template.id, day, &task)
            .expect("write task");

        let events = vec![
            support::event(
                10,
                task.id,
                support::stamp(11, 0, 0),
                EventKind::Progress(5),
            ),
            support::event(11, task.id, start_at, EventKind::Start),
            support::event(12, task.id, support::stamp(11, 30, 0), EventKind::Pause),
            support::event(
                13,
                task.id,
                support::stamp(12, 0, 0),
                EventKind::Correction(-2),
            ),
        ];
        // Written out of order on purpose: the order comes from the query, not the inserts.
        for event in [&events[2], &events[3], &events[0], &events[1]] {
            store.append_event(event).expect("append event");
        }
        events
    };

    {
        let store = Store::open(&path).expect("reopen");
        let data = store.day_data(day).expect("read day");
        assert_eq!(data.events.len(), 4);

        let times: Vec<_> = data.events.iter().map(|event| event.at).collect();
        let mut sorted = times.clone();
        sorted.sort();
        assert_eq!(times, sorted, "events come back in time order");

        let start = data
            .events
            .iter()
            .find(|event| event.id == events[1].id)
            .expect("the start event is stored");
        assert_eq!(
            start.at,
            support::stamp(9, 0, 0),
            "sub-second digits are dropped on write"
        );
        assert_eq!(start.kind, EventKind::Start);

        let correction = data
            .events
            .iter()
            .find(|event| event.id == events[3].id)
            .expect("the correction is stored");
        assert_eq!(correction.kind, EventKind::Correction(-2));
    }

    support::remove_db(&path);
}

#[test]
fn an_event_can_be_neither_changed_nor_removed_nor_replaced() {
    let path = support::temp_db_path("append-only");
    let day = support::date(2026, 12, 29);
    let (task, event) = {
        let store = Store::open(&path).expect("open");
        let template = support::template(1, "Baca buku", TaskKind::Count, 10);
        store.insert_template(&template).expect("write template");
        let task = support::task(2, "Baca buku", TaskKind::Count, 10);
        store
            .insert_task(template.id, day, &task)
            .expect("write task");
        let event = support::event(3, task.id, support::stamp(9, 0, 0), EventKind::Progress(3));
        store.append_event(&event).expect("append event");

        let twice = store.append_event(&event);
        assert!(twice.is_err(), "the same id may not be appended twice");
        (task, event)
    };

    let conn = support::raw(&path);

    let update = conn
        .execute(
            "UPDATE event SET value = value + 1 WHERE id = ?1",
            [event.id.to_string()],
        )
        .expect_err("UPDATE must be refused");
    assert!(
        update.to_string().contains("event is append-only"),
        "message = {update}"
    );

    let delete = conn
        .execute("DELETE FROM event WHERE id = ?1", [event.id.to_string()])
        .expect_err("DELETE must be refused");
    assert!(
        delete.to_string().contains("event is append-only"),
        "message = {delete}"
    );

    let replace = conn
        .execute(
            "INSERT OR REPLACE INTO event (id, task_id, at, kind, value)
             VALUES (?1, ?2, ?3, 'start', 0)",
            params![
                event.id.to_string(),
                task.id.to_string(),
                "2026-12-29 23:59:59"
            ],
        )
        .expect_err("INSERT OR REPLACE must be refused");
    assert!(
        replace.to_string().contains("event is append-only"),
        "message = {replace}"
    );

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM event", [], |row| row.get(0))
        .expect("count events");
    assert_eq!(count, 1, "no row was added or removed");
    let value: i64 = conn
        .query_row(
            "SELECT value FROM event WHERE id = ?1",
            [event.id.to_string()],
            |row| row.get(0),
        )
        .expect("read the value");
    assert_eq!(value, 3, "the value was not touched");
    drop(conn);

    support::remove_db(&path);
}

#[test]
fn the_schema_refuses_rows_the_core_could_not_score() {
    let path = support::temp_db_path("rejections");
    let day = support::date(2026, 12, 29);
    let (template_id, task_id) = {
        let store = Store::open(&path).expect("open");
        let template = support::template(1, "Baca buku", TaskKind::Count, 10);
        store.insert_template(&template).expect("write template");
        let task = support::task(2, "Baca buku", TaskKind::Count, 10);
        store
            .insert_task(template.id, day, &task)
            .expect("write task");
        (template.id, task.id)
    };

    let conn = support::raw(&path);

    let bad_events = [
        ("progress", 0_i64),
        ("progress", -1),
        ("correction", 0),
        ("correction", 5),
        ("start", 1),
        ("pause", -1),
        ("selesai", 0),
    ];
    for (index, (kind, value)) in bad_events.iter().enumerate() {
        let result = conn.execute(
            "INSERT INTO event (id, task_id, at, kind, value) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                format!("raw-event-{index}"),
                task_id.to_string(),
                "2026-12-29 09:00:00",
                kind,
                value
            ],
        );
        assert!(
            result.is_err(),
            "the schema accepted kind = {kind}, value = {value}"
        );
    }

    let weight_zero = conn.execute(
        "INSERT INTO template (id, title, category, kind, target, weight, days)
         VALUES ('raw-weight', 'x', 'y', 'check', 0, 0, '')",
        [],
    );
    assert!(weight_zero.is_err(), "weight 0 must be refused");

    let count_without_target = conn.execute(
        "INSERT INTO template (id, title, category, kind, target, weight, days)
         VALUES ('raw-count', 'x', 'y', 'count', 0, 1, '')",
        [],
    );
    assert!(
        count_without_target.is_err(),
        "a count with target 0 must be refused"
    );

    let check_without_target = conn.execute(
        "INSERT INTO template (id, title, category, kind, target, weight, days)
         VALUES ('raw-check', 'x', 'y', 'check', 0, 1, '')",
        [],
    );
    assert!(
        check_without_target.is_ok(),
        "a check task may have target 0"
    );

    let duplicate_day = conn.execute(
        "INSERT INTO task_harian (id, template_id, day, title, category, kind, target, weight)
         VALUES ('raw-duplicate', ?1, '2026-12-29', 'x', 'y', 'count', 5, 1)",
        [template_id.to_string()],
    );
    assert!(
        duplicate_day.is_err(),
        "one template may appear once per day"
    );

    let orphan_task = conn.execute(
        "INSERT INTO task_harian (id, template_id, day, title, category, kind, target, weight)
         VALUES ('raw-orphan', 'tidak-ada', '2026-12-29', 'x', 'y', 'check', 0, 1)",
        [],
    );
    assert!(
        orphan_task.is_err(),
        "a task may not reference a missing template"
    );

    let orphan_event = conn.execute(
        "INSERT INTO event (id, task_id, at, kind, value)
         VALUES ('raw-orphan-event', 'tidak-ada', '2026-12-29 09:00:00', 'start', 0)",
        [],
    );
    assert!(
        orphan_event.is_err(),
        "an event may not reference a missing task"
    );
    drop(conn);

    support::remove_db(&path);
}

#[test]
fn a_store_connection_turns_on_its_two_switches() {
    let flags = Store::open_in_memory()
        .expect("open")
        .connection_flags()
        .expect("read the flags");

    assert!(flags.foreign_keys, "foreign keys must be enforced");
    assert!(
        flags.recursive_triggers,
        "recursive triggers must be on, or REPLACE slips past the event triggers"
    );
}

#[test]
fn a_replace_without_recursive_triggers_is_still_refused() {
    let path = support::temp_db_path("replace-without-pragma");
    let day = support::date(2026, 12, 29);
    let event = {
        let store = Store::open(&path).expect("open");
        let template = support::template(1, "Baca buku", TaskKind::Count, 10);
        store.insert_template(&template).expect("write template");
        let task = support::task(2, "Baca buku", TaskKind::Count, 10);
        store
            .insert_task(template.id, day, &task)
            .expect("write task");
        let event = support::event(3, task.id, support::stamp(9, 0, 0), EventKind::Progress(3));
        store.append_event(&event).expect("append event");
        event
    };

    // No pragma is enabled here: the file itself must refuse the replace.
    let conn = support::raw_plain(&path);
    let pragma: i64 = conn
        .query_row("PRAGMA recursive_triggers", [], |row| row.get(0))
        .expect("read the pragma");
    assert_eq!(pragma, 0, "the fixture connection has the pragma off");

    let replace = conn
        .execute(
            "INSERT OR REPLACE INTO event (id, task_id, at, kind, value)
             VALUES (?1, ?2, '2026-12-29 23:59:59', 'start', 0)",
            params![event.id.to_string(), event.task_id.to_string()],
        )
        .expect_err("INSERT OR REPLACE must be refused without recursive triggers");
    assert!(
        replace.to_string().contains("event is append-only"),
        "message = {replace}"
    );

    let rows: i64 = conn
        .query_row("SELECT COUNT(*) FROM event", [], |row| row.get(0))
        .expect("count events");
    assert_eq!(rows, 1, "no row was added");
    let value: i64 = conn
        .query_row(
            "SELECT value FROM event WHERE id = ?1",
            [event.id.to_string()],
            |row| row.get(0),
        )
        .expect("read the value");
    assert_eq!(value, 3, "the stored value was not overwritten");
    drop(conn);

    support::remove_db(&path);
}

#[test]
fn a_negative_target_and_a_duration_without_target_are_refused() {
    let path = support::temp_db_path("target-rejections");
    let template_id = {
        let store = Store::open(&path).expect("open");
        let template = support::template(1, "Baca buku", TaskKind::Count, 10);
        store.insert_template(&template).expect("write template");
        template.id
    };

    let conn = support::raw(&path);
    let negative = conn.execute(
        "INSERT INTO template (id, title, category, kind, target, weight, days)
         VALUES ('raw-negative', 'x', 'y', 'check', -1, 1, '')",
        [],
    );
    assert!(
        negative.is_err(),
        "a negative target must be refused on template"
    );

    let duration_zero = conn.execute(
        "INSERT INTO template (id, title, category, kind, target, weight, days)
         VALUES ('raw-duration', 'x', 'y', 'duration', 0, 1, '')",
        [],
    );
    assert!(
        duration_zero.is_err(),
        "a duration with target 0 must be refused on template"
    );

    let negative_task = conn.execute(
        "INSERT INTO task_harian (id, template_id, day, title, category, kind, target, weight)
         VALUES ('raw-negative-task', ?1, '2026-12-29', 'x', 'y', 'check', -1, 1)",
        [template_id.to_string()],
    );
    assert!(
        negative_task.is_err(),
        "a negative target must be refused on task_harian"
    );

    let duration_zero_task = conn.execute(
        "INSERT INTO task_harian (id, template_id, day, title, category, kind, target, weight)
         VALUES ('raw-duration-task', ?1, '2026-12-29', 'x', 'y', 'duration', 0, 1)",
        [template_id.to_string()],
    );
    assert!(
        duration_zero_task.is_err(),
        "a duration with target 0 must be refused on task_harian"
    );
    drop(conn);

    support::remove_db(&path);
}

#[test]
fn an_unknown_kind_is_refused_on_template_and_task_harian() {
    let path = support::temp_db_path("kind-rejections");
    let template_id = {
        let store = Store::open(&path).expect("open");
        let template = support::template(1, "Baca buku", TaskKind::Count, 10);
        store.insert_template(&template).expect("write template");
        template.id
    };

    let conn = support::raw(&path);
    let bad_template = conn.execute(
        "INSERT INTO template (id, title, category, kind, target, weight, days)
         VALUES ('raw-kind', 'x', 'y', 'gelap', 5, 1, '')",
        [],
    );
    assert!(
        bad_template.is_err(),
        "an unknown kind must be refused on template"
    );

    let bad_task = conn.execute(
        "INSERT INTO task_harian (id, template_id, day, title, category, kind, target, weight)
         VALUES ('raw-kind-task', ?1, '2026-12-29', 'x', 'y', 'gelap', 5, 1)",
        [template_id.to_string()],
    );
    assert!(
        bad_task.is_err(),
        "an unknown kind must be refused on task_harian"
    );
    drop(conn);

    support::remove_db(&path);
}

#[test]
fn rows_with_the_same_title_and_events_at_the_same_time_have_a_stable_order() {
    let path = support::temp_db_path("tiebreak");
    let day = support::date(2026, 12, 29);
    let store = Store::open(&path).expect("open");

    // Equal titles: the id breaks the tie, so the order does not depend on insert order.
    let later = support::template(6, "Baca buku", TaskKind::Count, 10);
    let earlier = support::template(5, "Baca buku", TaskKind::Count, 10);
    store.insert_template(&later).expect("write template");
    store.insert_template(&earlier).expect("write template");

    let task = support::task(20, "Baca buku", TaskKind::Count, 10);
    store
        .insert_task(earlier.id, day, &task)
        .expect("write task");

    // Equal timestamps: the id breaks the tie here as well.
    let later_event = support::event(11, task.id, support::stamp(9, 0, 0), EventKind::Progress(1));
    let earlier_event =
        support::event(10, task.id, support::stamp(9, 0, 0), EventKind::Progress(2));
    store.append_event(&later_event).expect("append event");
    store.append_event(&earlier_event).expect("append event");

    let ids: Vec<TaskId> = store
        .templates()
        .expect("list templates")
        .iter()
        .map(|template| template.id)
        .collect();
    assert_eq!(
        ids,
        [earlier.id, later.id],
        "templates are ordered by title, then id"
    );

    let data = store.day_data(day).expect("read the day");
    let event_ids: Vec<_> = data.events.iter().map(|event| event.id).collect();
    assert_eq!(
        event_ids,
        [earlier_event.id, later_event.id],
        "events at the same time are ordered by id"
    );
    drop(store);

    support::remove_db(&path);
}

#[test]
fn opening_a_store_creates_the_file() {
    let path = support::temp_db_path("creates-file");
    assert!(!path.exists(), "the fixture path starts empty");

    {
        let store = Store::open(&path).expect("open");
        assert_eq!(store.schema_version().expect("version"), 1);
    }

    assert!(path.exists(), "Store::open must create the database file");
    let length = std::fs::metadata(&path).expect("read the file size").len();
    assert!(length > 0, "the created file is not empty");

    support::remove_db(&path);
}

#[test]
fn day_data_holds_only_that_day() {
    let path = support::temp_db_path("days");
    let first_day = support::date(2026, 12, 29);
    let second_day = support::date(2026, 12, 30);

    let store = Store::open(&path).expect("open");
    let baca = support::template(1, "Baca buku", TaskKind::Count, 10);
    let alfa = support::template(2, "Alfa", TaskKind::Check, 0);
    store.insert_template(&baca).expect("write template");
    store.insert_template(&alfa).expect("write template");

    let baca_first = support::task(10, "Baca buku", TaskKind::Count, 10);
    let alfa_first = support::task(11, "Alfa", TaskKind::Check, 0);
    let baca_second = support::task(12, "Baca buku", TaskKind::Count, 10);
    store
        .insert_task(baca.id, first_day, &baca_first)
        .expect("write task");
    store
        .insert_task(alfa.id, first_day, &alfa_first)
        .expect("write task");
    store
        .insert_task(baca.id, second_day, &baca_second)
        .expect("write task");

    let baca_event = support::event(
        20,
        baca_first.id,
        support::stamp(9, 0, 0),
        EventKind::Progress(5),
    );
    let alfa_event = support::event(
        21,
        alfa_first.id,
        support::stamp(8, 0, 0),
        EventKind::Progress(1),
    );
    let second_day_event = support::event(
        22,
        baca_second.id,
        support::date(2026, 12, 30)
            .and_hms_opt(9, 0, 0)
            .expect("a valid timestamp"),
        EventKind::Progress(2),
    );
    for event in [&baca_event, &alfa_event, &second_day_event] {
        store.append_event(event).expect("append event");
    }

    let data = store.day_data(first_day).expect("read the first day");
    let titles: Vec<&str> = data.tasks.iter().map(|task| task.title.as_str()).collect();
    assert_eq!(titles, ["Alfa", "Baca buku"], "tasks are ordered by title");
    let event_ids: Vec<_> = data.events.iter().map(|event| event.id).collect();
    assert_eq!(
        event_ids,
        [alfa_event.id, baca_event.id],
        "events are ordered by time"
    );
    assert!(
        data.events.iter().all(|event| event.at.date() == first_day),
        "no event of another day is mixed in"
    );

    let other = store.day_data(second_day).expect("read the second day");
    assert_eq!(other.tasks, vec![baca_second]);
    assert_eq!(other.events, vec![second_day_event]);

    let empty = store
        .day_data(support::date(2027, 1, 1))
        .expect("read an empty day");
    assert!(empty.tasks.is_empty(), "an empty day has no tasks");
    assert!(empty.events.is_empty(), "an empty day has no events");
    drop(store);

    support::remove_db(&path);
}
