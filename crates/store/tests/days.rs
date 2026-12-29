//! Which Haris the file has a recorded day task for (PLAN M4.1 R3).
//!
//! The list is what the app walks to score yesterday's momentum; it must be one read, ascending,
//! and it must not invent a Hari that has no `task_harian` row.
//!
//! Every test drops its `Store` before removing the file: Windows refuses to delete a file that
//! still has an open handle.

mod support;

use core::{import_csv, TaskId};
use store::{NewDayTask, Store};

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun";

/// Imports the fixture rows and returns one id per stored template, in `templates()` order.
fn imported(path: &std::path::Path) -> Vec<TaskId> {
    let store = Store::open(path).expect("open");
    let outcome = import_csv(BLUEPRINT);
    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    let ids: Vec<TaskId> = (0..outcome.rows.len())
        .map(|index| TaskId::new(1_000 + index as u64, 0))
        .collect();
    store.import_templates(&outcome, &ids).expect("import");
    store
        .templates()
        .expect("list templates")
        .into_iter()
        .map(|template| template.id)
        .collect()
}

#[test]
fn a_new_file_has_no_day_with_tasks() {
    let path = support::temp_db_path("days-empty");
    {
        let store = Store::open(&path).expect("open");
        assert!(
            store.days_with_tasks().expect("read").is_empty(),
            "a fresh file has no recorded Hari"
        );
    }
    support::remove_db(&path);
}

#[test]
fn each_recorded_day_is_listed_once_oldest_first() {
    let path = support::temp_db_path("days-order");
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
        // Importing a template is not a recorded Hari: the list stays empty until a day is
        // materialised.
        assert!(
            store.days_with_tasks().expect("read").is_empty(),
            "a template without a day task adds no Hari"
        );

        // Written out of order, so the answer cannot be the insertion order.
        for (offset, day) in [
            support::date(2026, 12, 29),
            support::date(2026, 12, 27),
            support::date(2026, 12, 31),
        ]
        .into_iter()
        .enumerate()
        {
            let written = store
                .materialize_day(
                    day,
                    &entries
                        .iter()
                        .enumerate()
                        .map(|(index, entry)| NewDayTask {
                            template_id: entry.template_id,
                            task_id: TaskId::new(10_000 + (offset * 10 + index) as u64, 0),
                        })
                        .collect::<Vec<NewDayTask>>(),
                )
                .expect("materialise");
            assert_eq!(written.written, entries.len());
        }

        let days = store.days_with_tasks().expect("read");
        assert_eq!(
            days,
            [
                support::date(2026, 12, 27),
                support::date(2026, 12, 29),
                support::date(2026, 12, 31)
            ],
            "oldest first, each Hari once, and the untouched 2026-12-28 is absent"
        );

        // A second read is the same answer: the call is a read, not a roll-up written once.
        assert_eq!(store.days_with_tasks().expect("read again"), days);
    }
    support::remove_db(&path);
}
