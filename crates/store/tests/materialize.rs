//! Materialising one Hari: a copy of the templates that apply, written once.
//!
//! Every test drops its `Store` before removing the file: Windows refuses to delete a file that
//! still has an open handle.

mod support;

use core::{import_csv, TaskId};
use store::{NewDayTask, Store, StoreError};

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun
Kerjakan tugas,Akademik,duration,45,menit,13:45,3,mon;thu";

/// Rows of `task_harian` for one day, read with SQL so `unit` is visible too.
fn rows(path: &std::path::Path, day: &str) -> Vec<(String, Option<String>, String)> {
    let conn = support::raw(path);
    let mut stmt = conn
        .prepare("SELECT title, unit, id FROM task_harian WHERE day = ?1 ORDER BY title, id")
        .expect("prepare");
    let found = stmt
        .query_map([day], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .expect("query")
        .collect::<Result<Vec<_>, _>>()
        .expect("collect");
    found
}

/// Imports the Blueprint rows and returns one id per template, in title order.
fn imported(path: &std::path::Path) -> Vec<TaskId> {
    let store = Store::open(path).expect("open");
    let outcome = import_csv(BLUEPRINT);
    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);

    let ids: Vec<TaskId> = (0..outcome.rows.len())
        .map(|index| TaskId::new(1_000 + index as u64, 0))
        .collect();
    store.import_templates(&outcome, &ids).expect("import");
    let mut stored: Vec<TaskId> = store
        .templates()
        .expect("list templates")
        .into_iter()
        .map(|template| template.id)
        .collect();
    stored.sort();
    stored
}

#[test]
fn importing_templates_writes_no_day_task() {
    // Closes REVIEW-M2.2 Celah 2: the import path never writes `task_harian`.
    let path = support::temp_db_path("materialize-empty");
    let _templates = imported(&path);
    let store = Store::open(&path).expect("reopen");
    let data = store.day_data(support::date(2026, 12, 28)).expect("read");
    assert!(data.tasks.is_empty(), "import must not create day tasks");
    drop(store);
    assert!(rows(&path, "2026-12-28").is_empty());
    support::remove_db(&path);
}

#[test]
fn one_call_copies_every_template_of_the_day() {
    let path = support::temp_db_path("materialize-copy");
    let templates = imported(&path);
    let entries: Vec<NewDayTask> = templates
        .iter()
        .enumerate()
        .map(|(index, template_id)| NewDayTask {
            template_id: *template_id,
            task_id: TaskId::new(9_000 + index as u64, 0),
        })
        .collect();

    {
        let store = Store::open(&path).expect("open");
        let report = store
            .materialize_day(support::date(2026, 12, 28), &entries)
            .expect("materialise");
        assert_eq!(report.written, 4);
        assert_eq!(report.skipped, 0);

        let data = store.day_data(support::date(2026, 12, 28)).expect("read");
        assert_eq!(data.tasks.len(), 4);
        let titles: Vec<&str> = data.tasks.iter().map(|task| task.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Baca jurnal", "Kerjakan tugas", "Olahraga", "Rapikan meja"]
        );
        let jurnal = data
            .tasks
            .iter()
            .find(|task| task.title == "Baca jurnal")
            .expect("Baca jurnal is copied");
        assert_eq!(jurnal.category, "Akademik");
        assert_eq!(jurnal.target, 10);
        assert_eq!(jurnal.weight, 3);
        assert_eq!(jurnal.due_time, Some(support::time(19, 30, 0)));
    }

    // The read-back ids are the ones the caller made, and `unit` travels with the copy.
    let stored = rows(&path, "2026-12-28");
    let units: Vec<Option<&str>> = stored.iter().map(|row| row.1.as_deref()).collect();
    assert_eq!(
        units,
        [Some("halaman"), Some("menit"), Some("menit"), None],
        "unit is copied from the template, including the empty one"
    );
    let mut wanted: Vec<String> = entries
        .iter()
        .map(|entry| entry.task_id.to_string())
        .collect();
    let mut found: Vec<String> = stored.into_iter().map(|row| row.2).collect();
    wanted.sort();
    found.sort();
    assert_eq!(found, wanted, "task ids come from the caller");
    support::remove_db(&path);
}

#[test]
fn a_second_call_for_the_same_day_adds_nothing() {
    let path = support::temp_db_path("materialize-idempotent");
    let templates = imported(&path);

    let store = Store::open(&path).expect("open");
    let first: Vec<NewDayTask> = templates
        .iter()
        .enumerate()
        .map(|(index, template_id)| NewDayTask {
            template_id: *template_id,
            task_id: TaskId::new(2_000 + index as u64, 0),
        })
        .collect();
    assert_eq!(
        store
            .materialize_day(support::date(2026, 12, 28), &first)
            .expect("first call")
            .written,
        4
    );

    let second: Vec<NewDayTask> = templates
        .iter()
        .enumerate()
        .map(|(index, template_id)| NewDayTask {
            template_id: *template_id,
            task_id: TaskId::new(3_000 + index as u64, 0),
        })
        .collect();
    let report = store
        .materialize_day(support::date(2026, 12, 28), &second)
        .expect("second call");
    assert_eq!(report.written, 0);
    assert_eq!(report.skipped, 4);
    assert_eq!(
        store
            .day_data(support::date(2026, 12, 28))
            .expect("read")
            .tasks
            .len(),
        4
    );
    drop(store);

    // The ids of the second call were not used: the rows kept the ones written first.
    let mut found: Vec<String> = rows(&path, "2026-12-28")
        .into_iter()
        .map(|row| row.2)
        .collect();
    let mut wanted: Vec<String> = first
        .iter()
        .map(|entry| entry.task_id.to_string())
        .collect();
    found.sort();
    wanted.sort();
    assert_eq!(found, wanted, "the first ids stay in the file");
    support::remove_db(&path);
}

#[test]
fn only_the_named_templates_and_the_named_day_are_written() {
    let path = support::temp_db_path("materialize-scope");
    let templates = imported(&path);

    let store = Store::open(&path).expect("open");
    let monday = NewDayTask {
        template_id: templates[0],
        task_id: TaskId::new(4_000, 0),
    };
    let report = store
        .materialize_day(support::date(2026, 12, 28), &[monday])
        .expect("Monday");
    assert_eq!(report.written, 1);

    let tuesday = NewDayTask {
        template_id: templates[1],
        task_id: TaskId::new(4_001, 0),
    };
    assert_eq!(
        store
            .materialize_day(support::date(2026, 12, 29), &[tuesday])
            .expect("Tuesday")
            .written,
        1
    );
    assert_eq!(
        store
            .day_data(support::date(2026, 12, 28))
            .expect("read")
            .tasks
            .len(),
        1,
        "Tuesday's call must not touch Monday"
    );
    assert_eq!(
        store
            .day_data(support::date(2026, 12, 29))
            .expect("read")
            .tasks
            .len(),
        1
    );
    drop(store);
    assert_eq!(rows(&path, "2026-12-28").len(), 1);
    assert_eq!(rows(&path, "2026-12-29").len(), 1);
    support::remove_db(&path);
}

#[test]
fn a_template_that_is_not_stored_is_refused_and_writes_nothing() {
    let path = support::temp_db_path("materialize-missing");
    let templates = imported(&path);

    let store = Store::open(&path).expect("open");
    let entries = [
        NewDayTask {
            template_id: templates[0],
            task_id: TaskId::new(5_000, 0),
        },
        NewDayTask {
            template_id: TaskId::new(7_777, 0),
            task_id: TaskId::new(5_001, 0),
        },
    ];
    let error = store
        .materialize_day(support::date(2026, 12, 28), &entries)
        .expect_err("a missing template must be an error");
    assert!(
        matches!(error, StoreError::MissingTemplate { .. }),
        "unexpected error: {error:?}"
    );
    assert!(store
        .day_data(support::date(2026, 12, 28))
        .expect("read")
        .tasks
        .is_empty());
    drop(store);
    assert!(
        rows(&path, "2026-12-28").is_empty(),
        "the batch rolled back"
    );
    support::remove_db(&path);
}
