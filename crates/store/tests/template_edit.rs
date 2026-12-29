//! Editing a template may not rewrite a Hari that is already recorded (PLAN M3.2 R8,
//! A-EDIT-FUTURE): `task_harian` and `event` of a past day are history.
//!
//! Every test drops its `Store` before removing the file: Windows refuses to delete a file that
//! still has an open handle.

mod support;

use core::{import_csv, EventKind, TaskId, TaskKind};
use store::{NewDayTask, Store, StoreError, TemplateRecord};

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun";

/// Imports the fixture, materialises one Hari, and books one event on the first task.
fn recorded_day(path: &std::path::Path) -> Store {
    let store = Store::open(path).expect("open");
    let outcome = import_csv(BLUEPRINT);
    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    let ids: Vec<TaskId> = (0..outcome.rows.len())
        .map(|index| TaskId::new(1_000 + index as u64, 0))
        .collect();
    store.import_templates(&outcome, &ids).expect("import");

    let day = support::date(2026, 12, 29);
    let entries: Vec<NewDayTask> = store
        .templates()
        .expect("list templates")
        .iter()
        .enumerate()
        .map(|(index, template)| NewDayTask {
            template_id: template.id,
            task_id: TaskId::new(2_000 + index as u64, 0),
        })
        .collect();
    store.materialize_day(day, &entries).expect("materialise");

    let data = store.day_data(day).expect("read the recorded day");
    store
        .append_event(&support::event(
            3_000,
            data.tasks[0].id,
            support::stamp(9, 0, 0),
            EventKind::Progress(1),
        ))
        .expect("append one event");
    store
}

#[test]
fn editing_a_template_leaves_the_recorded_day_alone() {
    let path = support::temp_db_path("template-edit-history");
    let store = recorded_day(&path);
    let day = support::date(2026, 12, 29);
    let before = store.day_data(day).expect("read the recorded day");

    let original = store
        .templates()
        .expect("list templates")
        .into_iter()
        .find(|template| template.title == "Baca jurnal")
        .expect("the fixture imports Baca jurnal");
    let mut edited: TemplateRecord = original.clone();
    edited.title = "Baca jurnal pagi".to_string();
    edited.target = 20;
    edited.days = "mon;thu".to_string();
    store.update_template(&edited).expect("update the template");

    // The recorded Hari is exactly what it was: same tasks, same events.
    let after = store.day_data(day).expect("read the recorded day again");
    assert_eq!(
        after, before,
        "editing a template must not rewrite a recorded Hari"
    );

    let stored = store
        .template(edited.id)
        .expect("read the template")
        .expect("the template still exists");
    assert_eq!(stored, edited, "the template carries the new values");

    // A Hari materialised after the edit uses the new values.
    let next = support::date(2026, 12, 31);
    let next_id = TaskId::new(9_000, 0);
    let report = store
        .materialize_day(
            next,
            &[NewDayTask {
                template_id: edited.id,
                task_id: next_id,
            }],
        )
        .expect("materialise the next Hari");
    assert_eq!(report.written, 1);
    let copy = store
        .day_data(next)
        .expect("read the next Hari")
        .tasks
        .into_iter()
        .find(|task| task.id == next_id)
        .expect("the copy is there");
    assert_eq!(copy.title, "Baca jurnal pagi");
    assert_eq!(copy.target, 20);
    assert_eq!(store.schema_version().expect("schema version"), 1);

    drop(store);
    support::remove_db(&path);
}

#[test]
fn updating_a_missing_template_writes_nothing() {
    let path = support::temp_db_path("template-edit-missing");
    let store = Store::open(&path).expect("open");
    let missing = support::template(7_000, "Tidak ada", TaskKind::Count, 5);

    let error = store
        .update_template(&missing)
        .expect_err("an unknown template cannot be updated");
    assert_eq!(
        error,
        StoreError::UnknownTemplate { id: missing.id },
        "the failure names the template"
    );
    assert!(
        store.templates().expect("list templates").is_empty(),
        "nothing was written"
    );

    drop(store);
    support::remove_db(&path);
}
