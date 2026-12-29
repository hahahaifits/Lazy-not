//! The board built from a real SQLite file, computed without opening a window (PLAN M3.1 R10).
//!
//! The file lives in `%TEMP%` and is removed at the end; every `Store` is dropped first because
//! Windows refuses to delete a file that still has an open handle.

use std::path::{Path, PathBuf};

use app::board;
use app::icons::Icon;
use chrono::{NaiveDate, NaiveDateTime};
use core::{
    import_csv, snapshot, Card, CardStatus, Event, EventId, EventKind, Snapshot, TaskId, TaskKind,
};
use store::{NewDayTask, Store};

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun
Kerjakan tugas,Akademik,duration,45,menit,13:45,3,mon;thu";

fn temp_db(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-app-{pid}-{name}.sqlite",
        pid = std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    path
}

fn remove_db(path: &Path) {
    for _ in 0..10 {
        if std::fs::remove_file(path).is_ok() || !path.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("fixture date is valid")
}

fn stamp(day: NaiveDate, hour: u32, minute: u32) -> NaiveDateTime {
    day.and_hms_opt(hour, minute, 0)
        .expect("fixture timestamp is valid")
}

/// Imports the Blueprint rows, materialises Monday 2026-12-28, and books two events.
///
/// Returns the file path with the day's data already written.
fn blueprint_day(name: &str) -> PathBuf {
    let path = temp_db(name);
    let monday = date(2026, 12, 28);
    let outcome = import_csv(BLUEPRINT);
    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);

    let store = Store::open(&path).expect("open");
    let template_ids: Vec<TaskId> = (0..outcome.rows.len())
        .map(|index| TaskId::new(1_000 + index as u64, 0))
        .collect();
    store
        .import_templates(&outcome, &template_ids)
        .expect("import");

    let templates = store.templates().expect("list templates");
    let entries: Vec<NewDayTask> = templates
        .iter()
        .enumerate()
        .map(|(index, template)| NewDayTask {
            template_id: template.id,
            task_id: TaskId::new(2_000 + index as u64, 0),
        })
        .collect();
    store
        .materialize_day(monday, &entries)
        .expect("materialise");

    let data = store.day_data(monday).expect("read tasks");
    let id_of = |title: &str| {
        data.tasks
            .iter()
            .find(|task| task.title == title)
            .unwrap_or_else(|| panic!("no task titled `{title}`"))
            .id
    };

    // A count task half done, a check task done, and two duration tasks without an event.
    for (index, (title, amount)) in [("Baca jurnal", 5_i64), ("Rapikan meja", 1)]
        .iter()
        .enumerate()
    {
        store
            .append_event(&Event {
                id: EventId::new(3_000 + index as u64, 0),
                task_id: id_of(title),
                at: stamp(monday, 18, 0),
                kind: EventKind::Progress(*amount),
            })
            .expect("append event");
    }
    drop(store);
    path
}

/// The snapshot of the fixture day at one instant.
fn snapshot_at(path: &Path, at: NaiveDateTime) -> Snapshot {
    let store = Store::open(path).expect("open");
    let data = store.day_data(date(2026, 12, 28)).expect("read");
    snapshot(&data.tasks, &data.events, None, at)
}

fn cards_in(snapshot: &Snapshot, status: CardStatus) -> Vec<Card> {
    snapshot
        .cards
        .iter()
        .filter(|card| card.status == status)
        .cloned()
        .collect()
}

fn titles(cards: &[Card]) -> Vec<String> {
    let mut titles: Vec<String> = cards.iter().map(|card| card.title.clone()).collect();
    titles.sort();
    titles
}

fn card<'a>(snapshot: &'a Snapshot, title: &str) -> &'a Card {
    snapshot
        .cards
        .iter()
        .find(|card| card.title == title)
        .unwrap_or_else(|| panic!("no card titled `{title}`"))
}

#[test]
fn the_three_headings_are_the_blueprint_words() {
    let empty = snapshot(&[], &[], None, stamp(date(2026, 12, 28), 12, 0));
    let headings: Vec<&str> = board::columns(&empty)
        .iter()
        .map(|column| column.title)
        .collect();
    assert_eq!(headings, ["Belum", "Jalan", "Selesai"]);
    assert_eq!(board::EMPTY_BOARD, "Belum ada task untuk hari ini.");
}

#[test]
fn every_card_sits_in_the_column_of_its_status() {
    let path = blueprint_day("columns");
    let snapshot = snapshot_at(&path, stamp(date(2026, 12, 28), 19, 9));

    let columns = board::columns(&snapshot);
    assert_eq!(columns.len(), 3);
    assert_eq!(titles(&columns[0].cards), ["Kerjakan tugas", "Olahraga"]);
    assert_eq!(titles(&columns[1].cards), ["Baca jurnal"]);
    assert_eq!(titles(&columns[2].cards), ["Rapikan meja"]);

    // The same split as the pure `columns` function, read straight from the snapshot.
    assert_eq!(titles(&cards_in(&snapshot, CardStatus::Todo)).len(), 2);
    assert_eq!(
        titles(&cards_in(&snapshot, CardStatus::Done)),
        ["Rapikan meja"]
    );

    remove_db(&path);
}

#[test]
fn a_card_shows_its_type_the_amount_and_only_then_the_late_mark() {
    let path = blueprint_day("card-text");
    let early = snapshot_at(&path, stamp(date(2026, 12, 28), 19, 9));
    let late = snapshot_at(&path, stamp(date(2026, 12, 28), 22, 0));

    let jurnal = board::card_text(card(&early, "Baca jurnal"));
    assert_eq!(jurnal.kind, "Jumlah");
    assert_eq!(jurnal.category, "Akademik");
    assert_eq!(jurnal.title, "Baca jurnal");
    assert_eq!(jurnal.amount.as_deref(), Some("5/10"));
    assert!(!jurnal.late, "19:09 is before the 19:30 due time");

    let jurnal_late = board::card_text(card(&late, "Baca jurnal"));
    assert!(jurnal_late.late, "22:00 is past the 19:30 due time");

    let cek = board::card_text(card(&late, "Rapikan meja"));
    assert_eq!(cek.kind, "Cek");
    assert_eq!(cek.amount, None, "a check card carries no number");
    assert!(!cek.late, "a finished card is never late");

    let durasi = board::card_text(card(&late, "Olahraga"));
    assert_eq!(durasi.kind, "Durasi");
    assert_eq!(durasi.amount.as_deref(), Some("0/20"));
    assert!(durasi.late, "an unfinished card past its due time is late");

    assert_eq!(board::kind_label(TaskKind::Check), "Cek");
    assert_eq!(board::kind_label(TaskKind::Count), "Jumlah");
    assert_eq!(board::kind_label(TaskKind::Duration), "Durasi");

    remove_db(&path);
}

#[test]
fn the_two_instants_differ_only_in_what_grew_late() {
    let path = blueprint_day("late-diff");
    let early = snapshot_at(&path, stamp(date(2026, 12, 28), 19, 9));
    let late = snapshot_at(&path, stamp(date(2026, 12, 28), 22, 0));
    assert_eq!(early.cards.len(), late.cards.len());

    let late_early: Vec<&str> = early
        .cards
        .iter()
        .filter(|card| card.late)
        .map(|card| card.title.as_str())
        .collect();
    let late_late: Vec<&str> = late
        .cards
        .iter()
        .filter(|card| card.late)
        .map(|card| card.title.as_str())
        .collect();
    assert_eq!(late_early, ["Kerjakan tugas", "Olahraga"]);
    assert_eq!(
        late_late,
        ["Baca jurnal", "Kerjakan tugas", "Olahraga"],
        "the 19:30 task joins the late list at 22:00"
    );

    remove_db(&path);
}

#[test]
fn the_detail_line_carries_the_type_label_and_the_amount() {
    let path = blueprint_day("detail-line");
    let late = snapshot_at(&path, stamp(date(2026, 12, 28), 22, 0));

    let jurnal = board::detail_line(&board::card_text(card(&late, "Baca jurnal")));
    assert_eq!(
        jurnal, "Akademik · Jumlah · 5/10",
        "the type label is drawn as text, not only kept in a tooltip"
    );

    let cek = board::detail_line(&board::card_text(card(&late, "Rapikan meja")));
    assert_eq!(cek, "Rumah · Cek");
    assert!(!cek.contains('/'), "a check card carries no amount");

    let durasi = board::detail_line(&board::card_text(card(&late, "Olahraga")));
    assert_eq!(durasi, "Fisik · Durasi · 0/20");

    // A finished card is never marked late; the marker line is drawn from `CardText::late`.
    let done = board::card_text(card(&late, "Rapikan meja"));
    assert!(!done.late, "a finished card is never late");
    assert!(!cek.contains(board::LATE_LABEL));
    assert!(!board::detail_line(&done).contains(board::LATE_LABEL));
    assert!(
        board::card_text(card(&late, "Olahraga")).late,
        "an unfinished card past its due time still carries the mark"
    );

    remove_db(&path);
}

#[test]
fn the_icon_of_a_column_follows_its_status() {
    assert_eq!(Icon::for_status(CardStatus::Todo), Icon::Todo);
    assert_eq!(Icon::for_status(CardStatus::Running), Icon::Running);
    assert_eq!(Icon::for_status(CardStatus::Done), Icon::Done);
    assert_eq!(Icon::for_kind(TaskKind::Check), Icon::Check);
    assert_eq!(Icon::for_kind(TaskKind::Count), Icon::Count);
    assert_eq!(Icon::for_kind(TaskKind::Duration), Icon::Duration);
}

#[test]
fn a_day_without_tasks_has_no_card() {
    let quiet = date(2026, 12, 25);
    let snapshot = snapshot(&[], &[], None, stamp(quiet, 12, 0));
    assert!(snapshot.cards.is_empty());
    assert!(board::columns(&snapshot)
        .iter()
        .all(|column| column.cards.is_empty()));
}
