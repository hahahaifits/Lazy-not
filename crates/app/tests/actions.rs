//! One click, one event; undo puts the numbers back; a running timer keeps counting (PLAN M3.2).
//!
//! The database path comes from `TARGET_HARIAN_DB`, which is process-wide, so every phase runs in
//! one test instead of racing other tests over the variable. The last phase drives the real
//! `eframe::App::logic` and `ui`, exactly as the window does.

use std::path::{Path, PathBuf};

use app::app::{DB_ENV, REPAINT_AFTER, TIMER_REPAINT_AFTER};
use app::TargetHarianApp;
use chrono::{NaiveDate, NaiveDateTime};
use core::{
    day_of, import_csv, Action, Card, CardStatus, Event, EventKind, Snapshot, TaskId, TaskKind,
};
use eframe::egui;
use store::Store;

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun";

/// The Hari cutoff the fixture file uses: the app's default, 04:00.
const DAY_START_HOUR: u32 = 4;

fn temp_db(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-actions-{pid}-{name}.sqlite",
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

/// Imports the Blueprint rows; the day itself is left for the app to materialise.
fn seed(path: &Path) {
    let outcome = import_csv(BLUEPRINT);
    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    let ids: Vec<TaskId> = (0..outcome.rows.len())
        .map(|index| TaskId::new(1_000 + index as u64, 0))
        .collect();
    let store = Store::open(path).expect("open");
    store.import_templates(&outcome, &ids).expect("import");
}

fn at(day: NaiveDate, hour: u32, minute: u32) -> NaiveDateTime {
    day.and_hms_opt(hour, minute, 0)
        .expect("fixture timestamp is valid")
}

fn day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 29).expect("2026-12-29 is a valid date")
}

fn events_of(path: &Path, day: NaiveDate) -> Vec<Event> {
    Store::open(path)
        .expect("open the fixture")
        .day_data(day)
        .expect("read the recorded Hari")
        .events
}

fn card<'a>(snapshot: &'a Snapshot, title: &str) -> &'a Card {
    snapshot
        .cards
        .iter()
        .find(|card| card.title == title)
        .unwrap_or_else(|| panic!("no card titled `{title}`"))
}

fn assert_close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.01,
        "{actual} is not {expected} within 0.01"
    );
}

#[test]
fn one_click_is_one_event_undo_restores_the_numbers_and_the_timer_keeps_counting() {
    // Phase 1: an injected clock, so every number is reproducible.
    let db = temp_db("numbers");
    seed(&db);
    std::env::set_var(DB_ENV, &db);
    let mut app = TargetHarianApp::default();
    let now = at(day(), 19, 0);
    let millis = 1_790_000_000_000;

    app.pass_at(now, millis);
    assert_eq!(app.failure(), None, "the fixture loads cleanly");
    let baseline = app.snapshot().expect("the pass computed a board").clone();
    assert_eq!(baseline.cards.len(), 3);
    assert!(
        baseline
            .cards
            .iter()
            .all(|card| card.status == CardStatus::Todo),
        "a fresh Hari has no card in Jalan or Selesai"
    );
    assert_eq!(app.day_loads(), 1, "one read for the first pass");
    let count = card(&baseline, "Baca jurnal").task_id;
    let duration = card(&baseline, "Olahraga").task_id;
    let check = card(&baseline, "Rapikan meja").task_id;

    // One click = one action = one event.
    app.queue_action(Action::Add(count, 5));
    app.pass_at(now, millis);
    let added = app.snapshot().expect("a board").clone();
    assert_eq!(card(&added, "Baca jurnal").achieved, 5);
    assert_eq!(
        card(&added, "Baca jurnal").status,
        CardStatus::Running,
        "the card moved to Jalan"
    );
    assert!(added.score > baseline.score, "the score grew");
    let events = events_of(&db, day());
    assert_eq!(events.len(), 1, "one click, one row");
    assert_eq!(events[0].kind, EventKind::Progress(5));
    let first_event = events[0].clone();

    // Undo: one negative correction, the numbers return, nothing is removed or rewritten.
    app.queue_action(Action::Undo(count));
    app.pass_at(now, millis);
    let undone = app.snapshot().expect("a board").clone();
    assert_close(undone.score, baseline.score);
    assert_close(undone.expected, baseline.expected);
    assert_close(undone.momentum, baseline.momentum);
    assert_eq!(card(&undone, "Baca jurnal").achieved, 0);
    assert_eq!(card(&undone, "Baca jurnal").status, CardStatus::Todo);
    let events = events_of(&db, day());
    assert_eq!(events.len(), 2, "the correction is one more row");
    assert_eq!(events[0], first_event, "the earlier row is untouched");
    assert_eq!(events[1].kind, EventKind::Correction(-5));

    // Two clicks in one pass are two rows.
    app.queue_action(Action::Add(count, 5));
    app.queue_action(Action::Add(count, 5));
    app.pass_at(now, millis);
    let finished = app.snapshot().expect("a board").clone();
    assert_eq!(card(&finished, "Baca jurnal").achieved, 10);
    assert_eq!(card(&finished, "Baca jurnal").status, CardStatus::Done);
    assert_eq!(events_of(&db, day()).len(), 4, "two clicks, two rows");

    // A click that core refuses writes nothing and leaves one sentence.
    app.queue_action(Action::Undo(duration));
    app.pass_at(now, millis);
    assert_eq!(events_of(&db, day()).len(), 4, "no last action, no row");
    assert!(app.notice().is_some(), "the refusal is shown");

    app.queue_action(Action::Add(count, 0));
    app.pass_at(now, millis);
    assert_eq!(events_of(&db, day()).len(), 4, "zero adds no row");
    assert!(app.notice().is_some());

    app.queue_action(Action::Check(count));
    app.pass_at(now, millis);
    assert_eq!(
        events_of(&db, day()).len(),
        4,
        "a count task cannot be checked"
    );
    assert!(app.notice().is_some());

    // The check card finishes in one click and moves to Selesai.
    app.queue_action(Action::Check(check));
    app.pass_at(now, millis);
    let checked = app.snapshot().expect("a board").clone();
    assert_eq!(card(&checked, "Rapikan meja").status, CardStatus::Done);
    assert_eq!(events_of(&db, day()).len(), 5);

    // The timer: start, one minute later the card counts it, and the repaint follows it.
    app.queue_action(Action::Start(duration));
    app.pass_at(now, millis);
    let running = app.snapshot().expect("a board").clone();
    assert!(card(&running, "Olahraga").timer_running);
    assert_eq!(
        app.repaint_after(),
        TIMER_REPAINT_AFTER,
        "one second while the timer runs"
    );
    let loads = app.day_loads();

    let later = now + chrono::Duration::seconds(60);
    app.pass_at(later, millis + 60_000);
    let grown = app.snapshot().expect("a board").clone();
    assert_eq!(
        card(&grown, "Olahraga").achieved,
        1,
        "a minute later the card counts one minute"
    );
    assert_eq!(
        app.day_loads(),
        loads,
        "the cached rows carry the minute; no new read"
    );

    // A second start while the timer runs is refused without a new row.
    let before_second_start = events_of(&db, day()).len();
    app.queue_action(Action::Start(duration));
    app.pass_at(later, millis + 60_000);
    let before_undo = events_of(&db, day()).len();
    assert_eq!(
        before_undo, before_second_start,
        "a start while the timer runs writes no row"
    );
    assert!(app.notice().is_some(), "a second start is refused");

    app.queue_action(Action::Undo(duration));
    app.pass_at(later, millis + 60_000);
    assert_eq!(
        events_of(&db, day()).len(),
        before_undo,
        "undo waits for the pause"
    );
    assert!(app.notice().is_some());

    app.queue_action(Action::Pause(duration));
    app.pass_at(later, millis + 60_000);
    let paused = app.snapshot().expect("a board").clone();
    assert!(!card(&paused, "Olahraga").timer_running);
    assert_eq!(
        app.repaint_after(),
        REPAINT_AFTER,
        "the slow repaint returns after the pause"
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&db);

    // Phase 2: the real `logic` and `ui` passes, on the real clock.
    let live = temp_db("live");
    seed(&live);
    std::env::set_var(DB_ENV, &live);
    let ctx = egui::Context::default();
    egui_extras::install_image_loaders(&ctx);
    let mut frame = eframe::Frame::_new_kittest();
    let mut app = TargetHarianApp::default();
    eframe::App::logic(&mut app, &ctx, &mut frame);
    let today = day_of(chrono::Local::now().naive_local(), DAY_START_HOUR);
    let board = app
        .snapshot()
        .expect("the live pass materialised today and computed a board")
        .clone();
    let count = card(&board, "Baca jurnal").task_id;
    let before = events_of(&live, today).len();

    app.queue_action(Action::Add(count, 1));
    eframe::App::logic(&mut app, &ctx, &mut frame);
    let after = events_of(&live, today);
    assert_eq!(after.len(), before + 1, "one click, one row through logic");
    assert_eq!(
        after.last().map(|event| event.kind),
        Some(EventKind::Progress(1))
    );

    // Drawing writes nothing, whatever was clicked.
    let mut output = ctx.run_ui(Default::default(), |ui| {
        eframe::App::ui(&mut app, ui, &mut frame)
    });
    output.textures_delta.clear();
    assert_eq!(
        events_of(&live, today).len(),
        before + 1,
        "the ui pass writes no event"
    );

    // R-7: a sentence born while drawing (the amount box) stays until one `ui` pass has drawn it.
    // `refresh` used to clear it at the start of every pass, so it was wiped before it was ever
    // seen; eframe runs `logic` before `ui` in the same pass.
    app.apply_intents(vec![app::board::Intent::Message(
        "jumlah bukan angka: `x`".to_string(),
    )]);
    assert_eq!(
        app.notice(),
        Some("jumlah bukan angka: `x`"),
        "the sentence is waiting for the next draw"
    );
    eframe::App::logic(&mut app, &ctx, &mut frame);
    assert_eq!(
        app.notice(),
        Some("jumlah bukan angka: `x`"),
        "a sentence from the draw path survives the next logic pass"
    );
    let mut output = ctx.run_ui(Default::default(), |ui| {
        eframe::App::ui(&mut app, ui, &mut frame)
    });
    output.textures_delta.clear();
    assert_eq!(
        app.notice(),
        None,
        "the sentence was drawn once and then dropped"
    );
    let mut output = ctx.run_ui(Default::default(), |ui| {
        eframe::App::ui(&mut app, ui, &mut frame)
    });
    output.textures_delta.clear();
    assert_eq!(app.notice(), None, "a later pass does not repeat it");

    // The form writes exactly one template, and exactly one copy of it for today.
    let templates_before = app.templates().len();
    app.begin_new_task();
    {
        let form = app.form_mut().expect("a form is open");
        form.title = "Minum air".to_string();
        form.category = "Fisik".to_string();
        form.kind = TaskKind::Check;
        form.days = String::new();
    }
    assert!(app.request_save());
    eframe::App::logic(&mut app, &ctx, &mut frame);
    assert!(app.form().is_none(), "a saved form closes");
    assert_eq!(
        app.templates().len(),
        templates_before + 1,
        "one template written"
    );
    let board = app.snapshot().expect("a board").clone();
    assert!(
        board.cards.iter().any(|card| card.title == "Minum air"),
        "the new task shows up today"
    );
    {
        let store = Store::open(&live).expect("open");
        let data = store.day_data(today).expect("read today");
        assert_eq!(
            data.tasks
                .iter()
                .filter(|task| task.title == "Minum air")
                .count(),
            1,
            "exactly one task_harian row for today"
        );
    }

    // An invalid form writes nothing and keeps its reason on screen.
    let templates_after = app.templates().len();
    app.begin_new_task();
    assert!(app.request_save());
    eframe::App::logic(&mut app, &ctx, &mut frame);
    let refused = app.form().expect("the refused form stays open");
    assert!(refused.error.is_some(), "the reason is shown");
    assert_eq!(
        app.templates().len(),
        templates_after,
        "an invalid form writes nothing"
    );

    // Every named class of invalid input is refused on the real `logic` path, not only inside
    // `form::validate`: no template row is written and the reason stays on screen (R-3).
    fn fill_valid(form: &mut app::form::TaskForm) {
        form.title = "Task uji".to_string();
        form.category = "Uji".to_string();
        form.kind = TaskKind::Count;
        form.target = "10".to_string();
        form.weight = "1".to_string();
        form.days = String::new();
    }

    let stored_templates = || {
        Store::open(&live)
            .expect("open")
            .templates()
            .expect("read the template list")
            .len()
    };

    // A weight below one.
    let templates_before_weight = app.templates().len();
    app.begin_new_task();
    {
        let form = app.form_mut().expect("a form is open");
        fill_valid(form);
        form.weight = "0".to_string();
    }
    assert!(app.request_save());
    eframe::App::logic(&mut app, &ctx, &mut frame);
    assert_eq!(
        app.form().and_then(|form| form.error.as_deref()),
        Some("`weight` minimal 1"),
        "a weight below one is refused in Indonesian"
    );
    assert_eq!(
        app.templates().len(),
        templates_before_weight,
        "no template reaches the board cache"
    );
    assert_eq!(
        stored_templates(),
        templates_before_weight,
        "no template reaches the file"
    );

    // A target below one on a Jumlah task.
    app.begin_new_task();
    {
        let form = app.form_mut().expect("a form is open");
        fill_valid(form);
        form.target = "0".to_string();
    }
    assert!(app.request_save());
    eframe::App::logic(&mut app, &ctx, &mut frame);
    assert_eq!(
        app.form().and_then(|form| form.error.as_deref()),
        Some("`target` minimal 1"),
        "a target below one is refused in Indonesian"
    );
    assert_eq!(
        stored_templates(),
        templates_before_weight,
        "the file still has no new template"
    );

    // A schedule that does not parse.
    app.begin_new_task();
    {
        let form = app.form_mut().expect("a form is open");
        fill_valid(form);
        form.days = "funday".to_string();
    }
    assert!(app.request_save());
    eframe::App::logic(&mut app, &ctx, &mut frame);
    let reason = app
        .form()
        .and_then(|form| form.error.clone())
        .expect("a broken schedule keeps its reason on screen");
    assert!(
        reason.contains("`days`"),
        "the reason names the schedule: {reason}"
    );
    assert_eq!(
        stored_templates(),
        templates_before_weight,
        "the file still has no new template"
    );

    // Editing a template leaves the recorded Hari alone.
    let template_id = app
        .templates()
        .iter()
        .find(|template| template.title == "Baca jurnal")
        .expect("the fixture template is stored")
        .id;
    let history = {
        let store = Store::open(&live).expect("open");
        store.day_data(today).expect("read the recorded Hari")
    };
    assert!(app.begin_edit_task(template_id));
    app.form_mut().expect("the edit form is open").title = "Baca jurnal malam".to_string();
    assert!(app.request_save());
    eframe::App::logic(&mut app, &ctx, &mut frame);
    assert!(app.form().is_none(), "the edit is saved");
    let history_after = {
        let store = Store::open(&live).expect("open");
        store.day_data(today).expect("read the recorded Hari again")
    };
    assert_eq!(
        history_after.tasks, history.tasks,
        "the recorded cards keep their values"
    );
    assert_eq!(
        history_after.events, history.events,
        "the recorded events are untouched"
    );
    assert_eq!(
        app.templates()
            .iter()
            .find(|template| template.id == template_id)
            .expect("the template is still stored")
            .title,
        "Baca jurnal malam",
        "the template carries the new title"
    );

    // A Cek template keeps the target the user did not touch (R-2, import rule: empty means 0).
    app.begin_new_task();
    {
        let form = app.form_mut().expect("a form is open");
        fill_valid(form);
        form.kind = TaskKind::Check;
        form.target = "3".to_string();
    }
    assert!(app.request_save());
    eframe::App::logic(&mut app, &ctx, &mut frame);
    let check_template = app
        .templates()
        .iter()
        .find(|template| template.title == "Task uji")
        .expect("the Cek template is stored")
        .clone();
    assert_eq!(check_template.kind, TaskKind::Check);
    assert_eq!(
        check_template.target, 3,
        "a Cek form may fill a target and keeps it"
    );

    assert!(app.begin_edit_task(check_template.id));
    app.form_mut().expect("the edit form is open").title = "Task uji baru".to_string();
    assert!(app.request_save());
    eframe::App::logic(&mut app, &ctx, &mut frame);
    let renamed = app
        .templates()
        .iter()
        .find(|template| template.id == check_template.id)
        .expect("the template is still stored")
        .clone();
    assert_eq!(renamed.title, "Task uji baru");
    assert_eq!(
        renamed.target, 3,
        "editing the title leaves the stored target alone"
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&live);
}
