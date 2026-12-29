//! The CSV import section: a preview that writes nothing, then one transaction of `template`
//! rows (PLAN M3.3).
//!
//! The pure tests read the seam `import_screen::read_csv` and the text helpers; the last test
//! drives the real `logic` pass over a `%TEMP%` database and a `%TEMP%` CSV. The database path
//! comes from `TARGET_HARIAN_DB`, which is process-wide, so that phase runs in one test.

use std::path::{Path, PathBuf};

use app::app::{DB_ENV, REPAINT_AFTER};
use app::import_screen::ImportState;
use app::{import_screen, TargetHarianApp};
use chrono::{NaiveDate, NaiveDateTime};
use core::{import_csv, TaskId};
use store::{ImportPreview, ImportReport, PreviewRow, Store};

/// Two valid rows and one row the parser rejects at physical line 4.
const MIXED: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon;thu
Rusak,Uji,count,banyak,halaman,,1,";

/// A file with a header this importer does not know.
const WRONG_HEADER: &str = "nama,jam
Olahraga,06:50";

/// A file with only the expected header: no valid row and no rejected row.
const HEADER_ONLY: &str = "title,category,type,target,unit,due_time,weight,days\n";

fn temp_file(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-import-{pid}-{name}",
        pid = std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    path
}

fn remove_file(path: &Path) {
    for _ in 0..10 {
        if std::fs::remove_file(path).is_ok() || !path.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// Noon of a fixed date, so the 04:00 Hari cutoff does not decide the date.
fn now() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, 29)
        .and_then(|date| date.and_hms_opt(12, 0, 0))
        .unwrap_or_default()
}

const NOW_MILLIS: u64 = 4_600_000;

/// `template`, `task_harian`, and `event` rows of one Hari, read straight from the file.
fn counts(path: &Path, day: NaiveDate) -> (usize, usize, usize) {
    let store = Store::open(path).expect("open the fixture database");
    let templates = store.templates().expect("read the template list").len();
    let data = store.day_data(day).expect("read the recorded Hari");
    (templates, data.tasks.len(), data.events.len())
}

/// Every text line the import panel draws from one state, without a window (R-2).
fn displayed_lines(state: &ImportState) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(error) = &state.error {
        lines.push(error.clone());
    } else if let Some(result) = &state.result {
        lines.push(result.clone());
    }
    if let Some(preview) = &state.preview {
        lines.push(import_screen::preview_summary(preview));
        for stored in &preview.rows {
            lines.push(format!(
                "{} {}",
                import_screen::row_marker(stored.already_stored),
                import_screen::row_text(&stored.row)
            ));
        }
        lines.extend(import_screen::rejection_lines(state));
    }
    lines
}

/// Unix milliseconds an id carries, read back from its UUIDv7 timestamp.
fn id_millis(id: TaskId) -> u64 {
    let timestamp = id
        .as_uuid()
        .get_timestamp()
        .expect("an id made by the app is UUIDv7");
    let (seconds, nanos) = timestamp.to_unix();
    seconds * 1_000 + u64::from(nanos) / 1_000_000
}

#[test]
fn read_csv_turns_every_bad_input_into_one_sentence() {
    let missing = temp_file("missing.csv");
    let message = import_screen::read_csv(&missing).expect_err("a missing file is refused");
    assert!(
        message.contains("tidak dapat dibuka"),
        "a missing file says so: {message}"
    );

    let directory = std::env::temp_dir();
    let message = import_screen::read_csv(&directory).expect_err("a folder is refused");
    assert!(
        message.contains("folder"),
        "a directory says it is one: {message}"
    );

    let empty = temp_file("empty.csv");
    std::fs::write(&empty, "").expect("write the empty fixture");
    let message = import_screen::read_csv(&empty).expect_err("an empty file is refused");
    assert!(
        message.contains("kosong"),
        "an empty file says so: {message}"
    );
    remove_file(&empty);

    let binary = temp_file("binary.csv");
    std::fs::write(&binary, [0xff, 0xfe, 0x00, 0x01]).expect("write the binary fixture");
    let message = import_screen::read_csv(&binary).expect_err("non UTF-8 is refused");
    assert!(
        message.contains("UTF-8"),
        "a non UTF-8 file says so: {message}"
    );
    remove_file(&binary);

    let broken_header = temp_file("header.csv");
    std::fs::write(&broken_header, WRONG_HEADER).expect("write the wrong header fixture");
    let outcome = import_screen::read_csv(&broken_header).expect("the file is still readable");
    assert!(outcome.rows.is_empty(), "a wrong header has no valid row");
    assert_eq!(
        outcome.errors.len(),
        1,
        "a wrong header is one file-level error: {:?}",
        outcome.errors
    );
    assert_eq!(outcome.errors[0].line, 1, "the header is physical line 1");
    remove_file(&broken_header);
}

#[test]
fn a_mixed_file_keeps_the_physical_line_of_each_rejection() {
    let path = temp_file("mixed.csv");
    std::fs::write(&path, MIXED).expect("write the mixed fixture");

    let outcome = import_screen::read_csv(&path).expect("the mixed file is readable");
    assert_eq!(outcome.rows.len(), 2, "two rows are valid");
    assert_eq!(outcome.errors.len(), 1, "one row is rejected");
    assert_eq!(
        outcome.errors[0].line, 4,
        "the rejection names the physical line, not the row's place in the valid list"
    );

    assert_eq!(
        import_screen::row_text(&outcome.rows[0]),
        "Olahraga · Durasi · 20 menit · setiap Hari"
    );
    assert_eq!(
        import_screen::row_text(&outcome.rows[1]),
        "Baca jurnal · Jumlah · 10 halaman · mon;thu"
    );

    let preview = ImportPreview {
        rows: outcome
            .rows
            .iter()
            .cloned()
            .map(|row| PreviewRow {
                row,
                already_stored: false,
            })
            .collect(),
        errors: outcome.errors.clone(),
    };
    assert_eq!(
        import_screen::preview_summary(&preview),
        "2 baris sah, 1 baris ditolak"
    );
    assert_eq!(import_screen::row_marker(false), "baru");
    assert_eq!(import_screen::row_marker(true), "sudah ada");

    assert_eq!(
        import_screen::no_rows_sentence(&preview),
        None,
        "a preview with valid rows needs no sentence"
    );
    let failing = import_csv(WRONG_HEADER);
    assert!(failing.rows.is_empty(), "the wrong header stores nothing");
    let failing_preview = ImportPreview {
        rows: Vec::new(),
        errors: failing.errors,
    };
    let sentence = import_screen::no_rows_sentence(&failing_preview)
        .expect("a file without a valid row gets its sentence");
    assert!(
        sentence.contains("tidak ada baris sah") && sentence.contains("baris 1"),
        "the sentence carries the file-level reason: {sentence}"
    );

    assert_eq!(
        import_screen::save_sentence(&ImportReport {
            written: 2,
            skipped: 1
        }),
        "2 task tersimpan, 1 sudah ada"
    );

    remove_file(&path);
}

#[test]
fn a_wrong_header_is_stated_once_through_pure_lines() {
    let outcome = import_csv(WRONG_HEADER);
    let preview = ImportPreview {
        rows: Vec::new(),
        errors: outcome.errors,
    };
    let sentence = import_screen::no_rows_sentence(&preview)
        .expect("a file without a valid row gets its sentence");
    let mut state = ImportState::default();
    state.preview = Some(preview);
    state.error = Some(sentence);

    assert!(state
        .error
        .as_deref()
        .is_some_and(|text| text.contains("baris 1")));
    assert!(
        import_screen::rejection_lines(&state).is_empty(),
        "the error sentence already states the only rejection"
    );
    let lines = displayed_lines(&state);
    assert_eq!(
        lines.iter().filter(|line| line.contains("baris 1")).count(),
        1,
        "one fact, one line: {lines:?}"
    );

    let mixed = import_csv(MIXED);
    let preview = ImportPreview {
        rows: mixed
            .rows
            .iter()
            .cloned()
            .map(|row| PreviewRow {
                row,
                already_stored: false,
            })
            .collect(),
        errors: mixed.errors,
    };
    assert_eq!(import_screen::no_rows_sentence(&preview), None);
    let mut mixed_state = ImportState::default();
    mixed_state.preview = Some(preview);
    let rejected = import_screen::rejection_lines(&mixed_state);
    assert_eq!(
        rejected.len(),
        1,
        "a mixed file keeps its rejection: {rejected:?}"
    );
    assert!(rejected[0].contains("baris 4"), "{rejected:?}");
}

#[test]
fn a_failure_and_a_success_never_share_the_state() {
    let mut state = ImportState::default();
    state.succeed("2 task tersimpan, 0 sudah ada");
    assert_eq!(
        state.result.as_deref(),
        Some("2 task tersimpan, 0 sudah ada")
    );
    assert_eq!(state.error, None);

    state.fail("data tidak tersimpan: disk penuh");
    assert_eq!(
        state.error.as_deref(),
        Some("data tidak tersimpan: disk penuh")
    );
    assert_eq!(
        state.result, None,
        "a failure drops the earlier success sentence"
    );

    state.succeed("0 task tersimpan, 2 sudah ada");
    assert_eq!(
        state.error, None,
        "a success drops the earlier failure sentence"
    );
    assert_eq!(
        state.result.as_deref(),
        Some("0 task tersimpan, 2 sudah ada")
    );
}

#[test]
fn the_import_section_previews_first_and_saves_in_one_transaction() {
    let day = now().date();
    let db = temp_file("import.sqlite");
    let csv = temp_file("file.csv");
    std::fs::write(&csv, MIXED).expect("write the fixture CSV");

    std::env::set_var(DB_ENV, &db);
    let mut app = TargetHarianApp::default();
    app.pass_at(now(), NOW_MILLIS);
    assert_eq!(
        counts(&db, day),
        (0, 0, 0),
        "a fresh file has no template, task, or event"
    );

    // R-4: a save before any preview and a preview with an empty path box each say so and write
    // nothing in any of the three tables.
    app.request_import_save();
    app.pass_at(now(), NOW_MILLIS);
    assert_eq!(
        app.import().error.as_deref(),
        Some(import_screen::NO_PREVIEW),
        "a save without a preview is refused"
    );
    assert_eq!(app.import().result, None);
    assert_eq!(
        counts(&db, day),
        (0, 0, 0),
        "the refused save writes nothing"
    );

    app.request_import_preview();
    app.pass_at(now(), NOW_MILLIS);
    assert_eq!(
        app.import().error.as_deref(),
        Some(import_screen::EMPTY_PATH),
        "an empty path box is refused"
    );
    assert_eq!(app.import().result, None);
    assert_eq!(
        counts(&db, day),
        (0, 0, 0),
        "the refused preview writes nothing"
    );

    // A dropped file is previewed by `logic`; the preview writes nothing (R3).
    app.queue_dropped_file(csv.clone());
    app.pass_at(now(), NOW_MILLIS);
    {
        let state = app.import();
        assert_eq!(state.source.as_deref(), Some(csv.as_path()));
        let preview = state.preview.as_ref().expect("the preview is cached");
        assert_eq!(preview.rows.len(), 2, "two valid rows in the preview");
        assert_eq!(preview.rows[0].row.title, "Olahraga");
        assert_eq!(preview.errors.len(), 1, "the rejected row stays visible");
        assert_eq!(
            preview.errors[0].line, 4,
            "the rejection keeps its physical line"
        );
        assert_eq!(
            state.error.as_deref(),
            None,
            "a file with valid rows needs no failure sentence"
        );
    }
    assert_eq!(
        counts(&db, day),
        (0, 0, 0),
        "the preview writes no template, task, or event"
    );
    assert_eq!(
        app.snapshot().map(|snapshot| snapshot.cards.len()),
        Some(0),
        "the board is still empty after a preview"
    );

    // Saving writes exactly one template per new row, inside one call (R4). 2026-12-29 is a
    // Tuesday, so of the two new templates only the one without a `days` column appears today.
    app.request_import_save();
    app.pass_at(now(), NOW_MILLIS);
    assert_eq!(
        counts(&db, day),
        (2, 1, 0),
        "two templates and one copy for the template that applies today; no event"
    );
    assert_eq!(
        app.templates().len(),
        2,
        "the cache was reloaded in the same pass"
    );
    {
        let titles: Vec<&str> = app
            .templates()
            .iter()
            .map(|template| template.title.as_str())
            .collect();
        assert_eq!(
            titles,
            vec!["Baca jurnal", "Olahraga"],
            "only the valid rows were stored"
        );
        let board = app.snapshot().expect("a board after the save").clone();
        assert!(
            board.cards.iter().any(|card| card.title == "Olahraga"),
            "a new card appears without reopening the window (R7)"
        );
        assert!(
            board.cards.iter().all(|card| card.title != "Baca jurnal"),
            "a template whose days exclude today writes no card"
        );
        assert_eq!(
            app.import().result.as_deref(),
            Some("2 task tersimpan, 0 sudah ada")
        );
        assert_eq!(
            app.import()
                .preview
                .as_ref()
                .map(|preview| preview.errors.len()),
            Some(1),
            "the rejected row's sentence is still on screen"
        );
        assert_eq!(
            app.repaint_after(),
            REPAINT_AFTER,
            "the repaint rule is unchanged"
        );
    }

    // Ids come from the app's own clock, carry the pass instant, and never repeat (R4).
    {
        let store = Store::open(&db).expect("open the fixture");
        let ids: Vec<TaskId> = store
            .templates()
            .expect("read the templates")
            .iter()
            .map(|template| template.id)
            .collect();
        assert_eq!(ids.len(), 2);
        assert_ne!(ids[0], ids[1], "two templates never share an id");
        for id in &ids {
            assert_eq!(
                id_millis(*id),
                NOW_MILLIS,
                "the id carries the instant of the pass that wrote it"
            );
        }
    }

    // A second save of the same file writes nothing and says so.
    app.request_import_save();
    app.pass_at(now(), NOW_MILLIS);
    assert_eq!(
        counts(&db, day),
        (2, 1, 0),
        "the second save adds no row to any table"
    );
    assert_eq!(
        app.import().result.as_deref(),
        Some("0 task tersimpan, 2 sudah ada")
    );
    assert!(
        app.import()
            .preview
            .as_ref()
            .is_some_and(|preview| preview.rows.iter().all(|row| row.already_stored)),
        "the markers now say every row is stored"
    );

    // R-1: a refused press drops the success sentence of the save before it.
    app.request_import_preview();
    app.pass_at(now(), NOW_MILLIS);
    assert_eq!(
        app.import().error.as_deref(),
        Some(import_screen::EMPTY_PATH)
    );
    assert_eq!(
        app.import().result,
        None,
        "the earlier success sentence is gone when the path box is empty"
    );
    assert_eq!(
        counts(&db, day),
        (2, 1, 0),
        "the refused preview writes nothing"
    );

    // Every refused file leaves one sentence and writes nothing (R5, R8).
    let refused = [
        (temp_file("absent.csv"), "tidak dapat dibuka"),
        (std::env::temp_dir(), "folder"),
    ];
    for (path, expected) in refused {
        app.queue_dropped_file(path);
        app.pass_at(now(), NOW_MILLIS);
        let message = app
            .import()
            .error
            .clone()
            .expect("a refused file keeps its reason on screen");
        assert!(
            message.contains(expected),
            "`{expected}` expected in `{message}`"
        );
        assert_eq!(
            app.import().result,
            None,
            "a refused file drops the earlier success sentence (R-1)"
        );
        assert_eq!(counts(&db, day), (2, 1, 0), "a refused file writes nothing");
    }

    let broken = temp_file("broken.csv");
    std::fs::write(&broken, WRONG_HEADER).expect("write the wrong header fixture");
    app.queue_dropped_file(broken.clone());
    app.pass_at(now(), NOW_MILLIS);
    {
        let state = app.import();
        assert!(
            state
                .preview
                .as_ref()
                .is_some_and(|preview| preview.rows.is_empty()),
            "the wrong header leaves no valid row"
        );
        assert!(
            state
                .error
                .as_deref()
                .is_some_and(|message| message.contains("baris 1")),
            "the preview names the physical line: {:?}",
            state.error
        );
        assert_eq!(
            state.result, None,
            "the preview drops the earlier success sentence"
        );
        let lines = displayed_lines(state);
        assert_eq!(
            lines.iter().filter(|line| line.contains("baris 1")).count(),
            1,
            "one fact, one line (R-2): {lines:?}"
        );
    }
    app.request_import_save();
    app.pass_at(now(), NOW_MILLIS);
    assert_eq!(
        counts(&db, day),
        (2, 1, 0),
        "a save without a valid row writes nothing"
    );
    {
        let state = app.import();
        let first = state
            .preview
            .as_ref()
            .and_then(|preview| preview.errors.first())
            .map(ToString::to_string)
            .expect("the wrong header keeps its reason");
        assert!(
            first.contains("baris 1"),
            "the reason names physical line 1: {first}"
        );
        assert_eq!(
            state.error.as_deref(),
            Some(first.as_str()),
            "the refused save keeps the row's own reason, not a generic sentence (R-3)"
        );
        assert_eq!(
            state.result, None,
            "a refused save drops the earlier success sentence (R-1)"
        );
        let lines = displayed_lines(state);
        assert_eq!(
            lines.iter().filter(|line| line.contains("baris 1")).count(),
            1,
            "the refused save still shows the reason once (R-2): {lines:?}"
        );
    }
    remove_file(&broken);

    // A file with only the header has no valid row and no rejection: one sentence, zero writes.
    let header_only = temp_file("header-only.csv");
    std::fs::write(&header_only, HEADER_ONLY).expect("write the header-only fixture");
    app.queue_dropped_file(header_only.clone());
    app.pass_at(now(), NOW_MILLIS);
    {
        let state = app.import();
        assert!(
            state
                .preview
                .as_ref()
                .is_some_and(|preview| { preview.rows.is_empty() && preview.errors.is_empty() }),
            "a header-only file has no valid row and no rejection"
        );
        assert_eq!(
            state.error.as_deref(),
            Some(import_screen::NO_VALID_ROW),
            "a header-only file gets the generic sentence"
        );
    }
    app.request_import_save();
    app.pass_at(now(), NOW_MILLIS);
    {
        let state = app.import();
        assert_eq!(
            state.error.as_deref(),
            Some(import_screen::NO_VALID_ROW),
            "a save of the header-only preview says why it wrote nothing"
        );
        assert_eq!(state.result, None);
    }
    assert_eq!(
        counts(&db, day),
        (2, 1, 0),
        "a header-only file writes nothing"
    );
    remove_file(&header_only);

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_file(&csv);
    remove_file(&db);
}
