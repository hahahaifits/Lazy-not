//! The add/edit form's rules, checked without a window (PLAN M3.2 R8, R11).
//!
//! These are the same rules the CSV import applies, so the form cannot store a template the
//! importer would refuse.

use app::form::{self, TaskForm};
use chrono::NaiveTime;
use core::{TaskId, TaskKind};
use store::TemplateRecord;

fn clock(hour: u32, minute: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(hour, minute, 0).expect("fixture time is valid")
}

fn record() -> TemplateRecord {
    TemplateRecord {
        id: TaskId::new(7_000, 0),
        title: "Baca jurnal".to_string(),
        category: "Akademik".to_string(),
        kind: TaskKind::Count,
        target: 10,
        unit: Some("halaman".to_string()),
        due_time: Some(clock(19, 30)),
        weight: 3,
        days: "mon;thu".to_string(),
    }
}

#[test]
fn a_count_form_reads_into_the_import_rules() {
    let mut form = TaskForm::new_task();
    form.title = "  Baca jurnal  ".to_string();
    form.category = " Akademik ".to_string();
    form.kind = TaskKind::Count;
    form.target = "10".to_string();
    form.unit = " halaman ".to_string();
    form.due_time = "19:30".to_string();
    form.weight = "3".to_string();
    form.days = "mon;thu".to_string();

    let input = form::validate(&form).expect("the fixture form is valid");
    assert_eq!(input.title, "Baca jurnal", "the title is trimmed");
    assert_eq!(input.category, "Akademik");
    assert_eq!(input.kind, TaskKind::Count);
    assert_eq!(input.target, 10);
    assert_eq!(input.unit.as_deref(), Some("halaman"));
    assert_eq!(input.due_time, Some(clock(19, 30)));
    assert_eq!(input.weight, 3);
    assert_eq!(input.days.to_string(), "mon;thu");
}

#[test]
fn a_check_task_needs_no_target() {
    let mut form = TaskForm::new_task();
    form.title = "Rapikan meja".to_string();
    assert_eq!(form.target, "", "a new Cek form starts with an empty box");

    let input = form::validate(&form).expect("a check task has no target");
    assert_eq!(input.kind, TaskKind::Check);
    assert_eq!(input.target, 0);
    assert_eq!(input.weight, 1, "an empty weight defaults to 1");
    assert_eq!(input.days.to_string(), "", "no days means every Hari");
    assert_eq!(input.due_time, None);

    // R-6: an empty box means 0, but text that is not a number is refused for every kind, as the
    // import refuses it. It must never become a stored 0 without a sentence.
    form.target = "3x".to_string();
    assert_eq!(
        form::validate(&form).unwrap_err(),
        "`target` bukan angka: `3x`"
    );
    form.target = "99999999999".to_string();
    assert!(
        form::validate(&form).is_err(),
        "an amount that overflows u32 is refused, not read as 0"
    );
}

#[test]
fn invalid_input_is_refused_with_a_sentence() {
    let mut form = TaskForm::new_task();
    form.kind = TaskKind::Count;
    form.target = "10".to_string();
    assert_eq!(form::validate(&form).unwrap_err(), "`title` kosong");

    form.title = "Baca jurnal".to_string();
    form.target = "0".to_string();
    assert_eq!(form::validate(&form).unwrap_err(), "`target` minimal 1");

    form.target = "dua".to_string();
    assert_eq!(
        form::validate(&form).unwrap_err(),
        "`target` bukan angka: `dua`"
    );

    form.target = "10".to_string();
    form.weight = "0".to_string();
    assert_eq!(form::validate(&form).unwrap_err(), "`weight` minimal 1");

    form.weight = "1".to_string();
    form.days = "funday".to_string();
    assert!(
        form::validate(&form).unwrap_err().contains("`days`"),
        "a broken schedule stays visible"
    );

    form.days = String::new();
    form.due_time = "9:5".to_string();
    assert!(
        form::validate(&form).unwrap_err().contains("HH:MM"),
        "a due time is strict HH:MM"
    );

    form.due_time = "25:00".to_string();
    assert!(
        form::validate(&form).is_err(),
        "an impossible clock is refused"
    );
}

#[test]
fn the_form_edits_a_stored_template_without_losing_it() {
    let record = record();
    let form = TaskForm::from_record(&record);

    assert_eq!(form.editing, Some(record.id));
    assert_eq!(form.due_time, "19:30");
    let input = form::validate(&form).expect("the stored values are valid");
    assert_eq!(input.title, record.title);
    assert_eq!(input.target, record.target);
    assert_eq!(input.weight, record.weight);
    assert_eq!(input.days.to_string(), record.days);
}

/// R-2: a stored Cek target is shown in the box, read back on save, and never dropped silently
/// (the import accepts a `target` for `check`, so the form may too).
#[test]
fn a_check_form_keeps_a_target_it_was_given() {
    let mut stored = record();
    stored.kind = TaskKind::Check;
    stored.target = 3;

    let form = TaskForm::from_record(&stored);
    assert_eq!(form.target, "3", "the stored amount is visible in the box");
    let input = form::validate(&form).expect("the stored values are valid");
    assert_eq!(input.target, 3, "saving untouched keeps the stored target");

    let mut filled = TaskForm::new_task();
    filled.title = "Cek".to_string();
    filled.kind = TaskKind::Check;
    filled.target = "3".to_string();
    let input = form::validate(&filled).expect("a filled Cek target is valid");
    assert_eq!(input.target, 3, "a typed Cek target is kept");

    let mut empty = TaskForm::new_task();
    empty.title = "Cek".to_string();
    empty.kind = TaskKind::Check;
    let input = form::validate(&empty).expect("a Cek needs no target");
    assert_eq!(input.target, 0, "an empty box still means 0");
}

#[test]
fn a_template_line_names_type_amount_and_schedule() {
    assert_eq!(
        form::template_line(&record()),
        "Jumlah · 10 halaman · mon;thu"
    );

    let mut every_day = record();
    every_day.days = String::new();
    every_day.kind = TaskKind::Check;
    every_day.target = 0;
    every_day.unit = None;
    assert_eq!(form::template_line(&every_day), "Cek · setiap Hari");
}
