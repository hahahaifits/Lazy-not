//! The CSV import path: a read-only preview, then one all-or-nothing write.
//!
//! Every test drops its `Store` before removing the file: Windows refuses to delete a file that
//! still has an open handle.

mod support;

use core::{import_csv, ImportError, TaskId, TaskKind};
use store::{ImportPreview, Store, StoreError, TemplateRecord};

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun
Kerjakan tugas,Akademik,duration,45,menit,13:45,3,mon;thu";

const ONE_BAD_LINE: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,gelap,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun";

const WEEK: &str = "mon;tue;wed;thu;fri;sat;sun";

/// One id per row, minted by the caller as the schema rule requires.
fn ids(count: usize, first_millis: u64) -> Vec<TaskId> {
    (0..count)
        .map(|index| TaskId::new(first_millis + index as u64, 0))
        .collect()
}

fn titles_of(preview: &ImportPreview) -> Vec<&str> {
    preview
        .rows
        .iter()
        .map(|row| row.row.title.as_str())
        .collect()
}

fn error_lines(errors: &[ImportError]) -> Vec<u32> {
    errors.iter().map(|error| error.line).collect()
}

fn find<'a>(list: &'a [TemplateRecord], title: &str) -> &'a TemplateRecord {
    list.iter()
        .find(|template| template.title == title)
        .unwrap_or_else(|| panic!("no template titled `{title}`"))
}

#[test]
fn a_preview_lists_the_blueprint_rows_and_writes_nothing() {
    let path = support::temp_db_path("preview");
    let outcome = import_csv(BLUEPRINT);

    {
        let store = Store::open(&path).expect("open");
        let preview = store.preview_import(&outcome).expect("preview");
        assert!(preview.errors.is_empty(), "errors: {:?}", preview.errors);
        assert_eq!(
            titles_of(&preview),
            ["Olahraga", "Baca jurnal", "Rapikan meja", "Kerjakan tugas"]
        );
        assert!(
            preview.rows.iter().all(|row| !row.already_stored),
            "an empty file stores none of these rows"
        );
        assert!(
            store.templates().expect("list templates").is_empty(),
            "a preview must not write"
        );
    }

    let conn = support::raw(&path);
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM template", [], |row| row.get(0))
        .expect("count templates");
    assert_eq!(count, 0, "a preview must not write");
    drop(conn);

    support::remove_db(&path);
}

#[test]
fn a_preview_keeps_the_good_rows_and_names_the_bad_line() {
    let path = support::temp_db_path("preview-bad-line");
    let outcome = import_csv(ONE_BAD_LINE);

    {
        let store = Store::open(&path).expect("open");
        let preview = store.preview_import(&outcome).expect("preview");
        assert_eq!(titles_of(&preview), ["Olahraga", "Rapikan meja"]);
        assert_eq!(preview.errors.len(), 1, "errors: {:?}", preview.errors);
        assert_eq!(
            preview.errors[0].line, 3,
            "the bad row is line 3 of the file"
        );
        assert!(
            preview.errors[0].message.contains("type"),
            "message = {}",
            preview.errors[0].message
        );
    }

    support::remove_db(&path);
}

#[test]
fn preview_errors_keep_the_parser_line_numbers() {
    let path = support::temp_db_path("error-lines");
    let outcome = import_csv(ONE_BAD_LINE);

    {
        let store = Store::open(&path).expect("open");
        let preview = store.preview_import(&outcome).expect("preview");
        assert_eq!(error_lines(&preview.errors), error_lines(&outcome.errors));
    }

    support::remove_db(&path);
}

#[test]
fn applying_the_blueprint_writes_every_column() {
    let path = support::temp_db_path("apply");
    let outcome = import_csv(BLUEPRINT);

    {
        let store = Store::open(&path).expect("open");
        let report = store
            .import_templates(&outcome, &ids(outcome.rows.len(), 1))
            .expect("import");
        assert_eq!(report.written, 4);
        assert_eq!(report.skipped, 0);

        let stored = store.templates().expect("list templates");
        assert_eq!(stored.len(), 4);

        let sport = find(&stored, "Olahraga");
        assert_eq!(sport.category, "Fisik");
        assert_eq!(sport.kind, TaskKind::Duration);
        assert_eq!(sport.target, 20);
        assert_eq!(sport.unit.as_deref(), Some("menit"));
        assert_eq!(sport.due_time, Some(support::time(6, 50, 0)));
        assert_eq!(sport.weight, 2);
        assert_eq!(sport.days, WEEK);

        let journal = find(&stored, "Baca jurnal");
        assert_eq!(journal.kind, TaskKind::Count);
        assert_eq!(journal.target, 10);
        assert_eq!(journal.unit.as_deref(), Some("halaman"));
        assert_eq!(journal.weight, 3);
        assert_eq!(journal.days, WEEK);

        let desk = find(&stored, "Rapikan meja");
        assert_eq!(desk.kind, TaskKind::Check);
        assert_eq!(desk.target, 0, "a check task keeps target 0");
        assert_eq!(desk.unit, None);
        assert_eq!(desk.due_time, Some(support::time(21, 0, 0)));
        assert_eq!(desk.weight, 1);
        assert_eq!(desk.days, WEEK);

        let homework = find(&stored, "Kerjakan tugas");
        assert_eq!(homework.target, 45);
        assert_eq!(homework.weight, 3);
        assert_eq!(homework.days, "mon;thu", "a `;` list keeps its two entries");
    }

    support::remove_db(&path);
}

#[test]
fn the_ids_come_from_the_caller() {
    let path = support::temp_db_path("ids");
    let outcome = import_csv(BLUEPRINT);
    let given = ids(outcome.rows.len(), 1000);

    {
        let store = Store::open(&path).expect("open");
        store.import_templates(&outcome, &given).expect("import");

        let stored: Vec<TaskId> = store
            .templates()
            .expect("list templates")
            .iter()
            .map(|template| template.id)
            .collect();
        let mut expected = given.clone();
        expected.sort();
        let mut sorted = stored.clone();
        sorted.sort();
        assert_eq!(
            sorted, expected,
            "every written row carries its own caller id"
        );
    }

    support::remove_db(&path);
}

#[test]
fn importing_the_same_text_twice_writes_nothing_the_second_time() {
    let path = support::temp_db_path("idempotent");
    let outcome = import_csv(BLUEPRINT);

    {
        let store = Store::open(&path).expect("open");
        store
            .import_templates(&outcome, &ids(outcome.rows.len(), 1))
            .expect("first import");
        let second = store
            .import_templates(&outcome, &ids(outcome.rows.len(), 100))
            .expect("second import");

        assert_eq!(second.written, 0);
        assert_eq!(second.skipped, 4);
        assert_eq!(store.templates().expect("list templates").len(), 4);

        let preview = store.preview_import(&outcome).expect("preview");
        assert!(
            preview.rows.iter().all(|row| row.already_stored),
            "every row of the same text is already stored"
        );
    }

    support::remove_db(&path);
}

#[test]
fn a_row_without_days_stores_the_empty_text() {
    let path = support::temp_db_path("no-days");
    let text = "title,category,type,target,unit,due_time,weight,days
Baca jurnal,Akademik,check,,,,1,";
    let outcome = import_csv(text);

    {
        let store = Store::open(&path).expect("open");
        store
            .import_templates(&outcome, &ids(outcome.rows.len(), 1))
            .expect("import");

        let stored = store.templates().expect("list templates");
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].days, "", "an absent `days` column stores no text");
    }

    support::remove_db(&path);
}

#[test]
fn a_title_in_another_category_is_another_row() {
    let path = support::temp_db_path("dedupe");
    let text = "title,category,type,target,unit,due_time,weight,days
Baca jurnal,Akademik,count,10,halaman,,1,
Baca jurnal,Fisik,count,10,halaman,,1,";
    let outcome = import_csv(text);

    {
        let store = Store::open(&path).expect("open");
        let report = store
            .import_templates(&outcome, &ids(outcome.rows.len(), 1))
            .expect("import");
        assert_eq!(report.written, 2, "the pair (title, category) is the key");
    }

    support::remove_db(&path);
}

#[test]
fn a_failing_row_rolls_back_the_whole_batch() {
    let path = support::temp_db_path("atomic");
    let outcome = import_csv(BLUEPRINT);
    let mut given = ids(outcome.rows.len(), 1);
    // The third row reuses the first id: SQLite refuses it in the middle of the batch.
    given[2] = given[0];

    {
        let store = Store::open(&path).expect("open");
        let error = store
            .import_templates(&outcome, &given)
            .expect_err("a duplicate id must fail the batch");
        assert!(
            matches!(error, StoreError::Database { .. }),
            "error = {error:?}"
        );
        assert!(
            store.templates().expect("list templates").is_empty(),
            "no row of the batch may survive a failure"
        );
    }

    support::remove_db(&path);
}

#[test]
fn ids_must_match_the_valid_rows() {
    let path = support::temp_db_path("id-count");
    let outcome = import_csv(BLUEPRINT);

    {
        let store = Store::open(&path).expect("open");
        let error = store
            .import_templates(&outcome, &ids(outcome.rows.len() - 1, 1))
            .expect_err("a short id list must be refused");
        assert_eq!(
            error,
            StoreError::IdCount {
                rows: outcome.rows.len(),
                ids: outcome.rows.len() - 1
            }
        );
        assert!(store.templates().expect("list templates").is_empty());
    }

    support::remove_db(&path);
}

#[test]
fn the_file_reopens_with_the_same_rows() {
    let path = support::temp_db_path("reopen");
    let outcome = import_csv(BLUEPRINT);
    let given = ids(outcome.rows.len(), 1);

    let before = {
        let store = Store::open(&path).expect("open");
        store.import_templates(&outcome, &given).expect("import");
        assert_eq!(store.schema_version().expect("version"), 1);
        store.templates().expect("list templates")
    };
    assert_eq!(before.len(), 4);

    {
        let store = Store::open(&path).expect("reopen");
        assert_eq!(store.schema_version().expect("version"), 1);
        assert_eq!(
            store.templates().expect("list templates"),
            before,
            "reopening the same file gives the same rows and columns"
        );
    }

    support::remove_db(&path);
}
