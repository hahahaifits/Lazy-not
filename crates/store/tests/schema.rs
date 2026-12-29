//! Building the file, migrating it, and refusing a file from the future.

mod support;

use std::path::Path;

use core::{EventKind, TaskKind};
use store::{Store, StoreError, SCHEMA_VERSION};

#[test]
fn a_new_file_gets_the_whole_schema() {
    let path = support::temp_db_path("new-file");
    {
        let store = Store::open(&path).expect("open a new database");
        assert_eq!(SCHEMA_VERSION, 1);
        assert_eq!(store.schema_version().expect("version"), 1);
        assert_eq!(
            store
                .get_setting("day_start_hour")
                .expect("read setting")
                .as_deref(),
            Some("4")
        );
        assert_eq!(
            store
                .get_setting("tidak_ada")
                .expect("read missing setting"),
            None
        );
    }

    assert_eq!(
        objects(&path, "table"),
        ["event", "setting", "task_harian", "template"]
    );
    assert_eq!(
        objects(&path, "trigger"),
        [
            "event_no_delete",
            "event_no_duplicate_id",
            "event_no_update"
        ]
    );

    support::remove_db(&path);
}

#[test]
fn an_in_memory_file_gets_the_same_schema() {
    let store = Store::open_in_memory().expect("open an in-memory database");
    assert_eq!(store.schema_version().expect("version"), 1);
    assert_eq!(
        store
            .get_setting("day_start_hour")
            .expect("read setting")
            .as_deref(),
        Some("4")
    );
}

#[test]
fn reopening_runs_no_migration_and_keeps_the_data() {
    let path = support::temp_db_path("reopen");
    let day = support::date(2026, 12, 29);
    let template = support::template(1, "Baca buku", TaskKind::Count, 10);
    let task = support::task(2, "Baca buku", TaskKind::Count, 10);
    let event = support::event(3, task.id, support::stamp(9, 0, 0), EventKind::Progress(4));

    {
        let store = Store::open(&path).expect("open a new database");
        store.insert_template(&template).expect("write template");
        store
            .insert_task(template.id, day, &task)
            .expect("write task");
        store.append_event(&event).expect("append event");
    }

    {
        let store = Store::open(&path).expect("reopen the database");
        assert_eq!(store.schema_version().expect("version"), 1);
        assert_eq!(
            store.template(template.id).expect("read template"),
            Some(template.clone())
        );
        let data = store.day_data(day).expect("read day");
        assert_eq!(data.tasks, vec![task]);
        assert_eq!(data.events, vec![event]);
    }

    // The seed setting was not inserted a second time: the migration did not run again.
    let conn = support::raw(&path);
    let settings: i64 = conn
        .query_row("SELECT COUNT(*) FROM setting", [], |row| row.get(0))
        .expect("count settings");
    assert_eq!(settings, 1);
    drop(conn);

    support::remove_db(&path);
}

#[test]
fn a_newer_schema_version_is_refused() {
    let path = support::temp_db_path("from-the-future");
    {
        Store::open(&path).expect("create the database");
    }
    {
        let conn = support::raw(&path);
        conn.pragma_update(None, "user_version", 99)
            .expect("bump the version");
    }

    let error = match Store::open(&path) {
        Ok(_) => panic!("a file with schema version 99 must not open"),
        Err(error) => error,
    };
    assert_eq!(
        error,
        StoreError::UnknownSchemaVersion {
            found: 99,
            known: SCHEMA_VERSION
        }
    );
    let message = error.to_string();
    assert!(message.contains("99"), "message = {message}");

    support::remove_db(&path);
}

/// Names of schema objects of one kind, sorted.
fn objects(path: &Path, kind: &str) -> Vec<String> {
    let conn = support::raw(path);
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = ?1 ORDER BY name")
        .expect("prepare the object query");
    let names = stmt
        .query_map([kind], |row| row.get::<_, String>(0))
        .expect("query schema objects")
        .map(|name| name.expect("read one object name"))
        .collect();
    names
}
