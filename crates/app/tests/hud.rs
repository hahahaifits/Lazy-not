//! The meter strip: four texts that are pure functions, and the momentum history read once
//! (PLAN M4.1 R6, R10).
//!
//! The database path comes from `TARGET_HARIAN_DB`, which is process-wide, so every phase that
//! needs a file runs inside one test; the pure text checks take no database at all.

use std::path::{Path, PathBuf};

use app::app::DB_ENV;
use app::{board, hud, TargetHarianApp};
use chrono::{Datelike, NaiveDate, NaiveDateTime};
use core::{Action, Card, Event, EventId, EventKind, Grade, Snapshot, Task, TaskId, DEFAULT_ALPHA};
use store::{NewDayTask, Store, TemplateRecord};

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun";

/// One template that applies on Monday and Thursday only, so a pass on another Hari materialises
/// nothing (R-2).
const MONDAY_ONLY: &str = "title,category,type,target,unit,due_time,weight,days
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon;thu";

fn temp_db(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-hud-{pid}-{name}.sqlite",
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

/// Imports `text`; every day is left for `materialise` or the app to create.
fn seed_text(path: &Path, text: &str) {
    let outcome = core::import_csv(text);
    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    let ids: Vec<TaskId> = (0..outcome.rows.len())
        .map(|index| TaskId::new(1_000 + index as u64, 0))
        .collect();
    let store = Store::open(path).expect("open");
    store.import_templates(&outcome, &ids).expect("import");
}

/// Imports the Blueprint rows; every day is left for `materialise` or the app to create.
fn seed(path: &Path) {
    seed_text(path, BLUEPRINT);
}

fn day(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("fixture date is valid")
}

fn at(date: NaiveDate, hour: u32, minute: u32) -> NaiveDateTime {
    date.and_hms_opt(hour, minute, 0)
        .expect("fixture timestamp is valid")
}

/// Copies every stored template into `on` and returns the rows it left behind.
///
/// The ids are derived from the date, so two Haris never share one.
fn materialise(store: &Store, on: NaiveDate) -> Vec<Task> {
    let templates = store.templates().expect("list templates");
    let date = on.year() as u64 * 10_000 + on.month() as u64 * 100 + on.day() as u64;
    let entries: Vec<NewDayTask> = templates
        .iter()
        .enumerate()
        .map(|(index, template)| NewDayTask {
            template_id: template.id,
            task_id: TaskId::new(date * 100 + index as u64, 0),
        })
        .collect();
    store.materialize_day(on, &entries).expect("materialise");
    store.day_data(on).expect("read the recorded Hari").tasks
}

fn task<'a>(tasks: &'a [Task], title: &str) -> &'a Task {
    tasks
        .iter()
        .find(|task| task.title == title)
        .unwrap_or_else(|| panic!("no task titled `{title}`"))
}

/// Appends one event at a fixed instant of `on`.
fn append(store: &Store, task: &Task, on: NaiveDate, hour: u32, minute: u32, kind: EventKind) {
    let at = at(on, hour, minute);
    let event = Event {
        id: EventId::new(at.and_utc().timestamp_millis() as u64, 0),
        task_id: task.id,
        at,
        kind,
    };
    store
        .append_event(&event)
        .expect("append the fixture event");
}

fn assert_close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.01,
        "{actual} is not {expected} within 0.01"
    );
}

/// The four texts, built from a `Snapshot` that was not computed by `core`, so each meter is
/// pinned to one number instead of to the Blueprint example alone.
fn meter(score: f32, expected: f32, momentum: f32, prev: Option<f32>, grade: Grade) -> Snapshot {
    Snapshot {
        cards: Vec::new(),
        score,
        expected,
        momentum,
        prev_momentum: prev,
        grade,
    }
}

#[test]
fn the_four_meter_texts_are_whole_numbers_with_direction() {
    let blueprint = meter(58.333, 48.333, 75.667, Some(80.0), Grade::C);
    assert_eq!(hud::progress_text(&blueprint), "Progres hari ini · 58%");
    assert_eq!(hud::pace_text(&blueprint), "Pace · +10 di depan");
    assert_eq!(hud::momentum_text(&blueprint), "Momentum · 76 (kemarin 80)");
    assert_eq!(
        hud::grade_text(&blueprint),
        "Grade sementara · C · B mulai dari 70"
    );

    let behind = meter(40.0, 47.0, 40.0, None, Grade::C);
    assert_eq!(hud::pace_text(&behind), "Pace · 7 di belakang");
    assert_eq!(
        hud::momentum_text(&behind),
        "Momentum · 40",
        "a first day has no yesterday to show"
    );
    assert!(!hud::momentum_text(&behind).contains("kemarin"));

    // A round to zero is "on the line", and a tiny deficit never prints as "-0".
    let level = meter(50.0, 50.4, 50.0, None, Grade::C);
    assert_eq!(hud::pace_text(&level), "Pace · tepat di garis");

    let top = meter(97.0, 90.0, 96.4, Some(95.0), Grade::S);
    assert_eq!(hud::pace_text(&top), "Pace · +7 di depan");
    assert_eq!(hud::progress_text(&top), "Progres hari ini · 97%");
    assert_eq!(hud::grade_text(&top), "Grade sementara · S");

    // Half values round away from zero, so the strip never shows a fraction.
    let half = meter(84.5, 84.0, 84.5, None, Grade::B);
    assert_eq!(hud::progress_text(&half), "Progres hari ini · 85%");
    assert_eq!(
        hud::grade_text(&half),
        "Grade sementara · B · A mulai dari 85"
    );
}

/// The rows of one recorded Hari, read back with the store's own API.
type DayRows = (NaiveDate, Vec<Task>, Vec<Event>);

/// Every number the file holds: templates, and the rows of every recorded Hari.
fn everything(path: &Path) -> (Vec<TemplateRecord>, Vec<DayRows>) {
    let store = Store::open(path).expect("open");
    let templates = store.templates().expect("list templates");
    let days = store.days_with_tasks().expect("list the recorded days");
    let mut rows = Vec::new();
    for day in days {
        let data = store.day_data(day).expect("read the recorded Hari");
        rows.push((day, data.tasks, data.events));
    }
    (templates, rows)
}

fn card<'a>(snapshot: &'a Snapshot, title: &str) -> &'a Card {
    snapshot
        .cards
        .iter()
        .find(|card| card.title == title)
        .unwrap_or_else(|| panic!("no card titled `{title}`"))
}

#[test]
fn the_strip_shows_the_blueprint_numbers_and_reads_the_history_once() {
    let yesterday = day(2026, 12, 27);
    let today = day(2026, 12, 28);

    // Phase 1: a past Hari worth S = 80, then the Blueprint example at 19:09.
    let db = temp_db("meters");
    seed(&db);
    {
        let store = Store::open(&db).expect("open");
        let first = materialise(&store, yesterday);
        // Timer 06:30-06:50 completes Olahraga, jurnal at 6 of 10, meja checked:
        // (2*1 + 3*0.6 + 1*1) / 6 = 80.
        append(
            &store,
            task(&first, "Olahraga"),
            yesterday,
            6,
            30,
            EventKind::Start,
        );
        append(
            &store,
            task(&first, "Olahraga"),
            yesterday,
            6,
            50,
            EventKind::Pause,
        );
        append(
            &store,
            task(&first, "Baca jurnal"),
            yesterday,
            19,
            0,
            EventKind::Progress(6),
        );
        append(
            &store,
            task(&first, "Rapikan meja"),
            yesterday,
            20,
            0,
            EventKind::Progress(1),
        );

        let second = materialise(&store, today);
        append(
            &store,
            task(&second, "Olahraga"),
            today,
            6,
            30,
            EventKind::Start,
        );
        append(
            &store,
            task(&second, "Olahraga"),
            today,
            6,
            50,
            EventKind::Pause,
        );
        append(
            &store,
            task(&second, "Baca jurnal"),
            today,
            19,
            0,
            EventKind::Progress(5),
        );
    }
    std::env::set_var(DB_ENV, &db);
    let mut app = TargetHarianApp::default();
    let now = at(today, 19, 9);
    let millis = 1_790_000_000_000;

    app.pass_at(now, millis);
    assert_eq!(app.failure(), None, "the fixture loads cleanly");
    let board = app.snapshot().expect("the pass computed a board").clone();
    assert_close(board.score, 58.333);
    assert_close(board.expected, 48.333);
    assert_close(board.pace(), 10.0);
    assert_eq!(board.grade, Grade::C);
    assert_close(board.prev_momentum.expect("yesterday has a score"), 80.0);
    assert_close(board.momentum, 75.667);

    // The four texts through the real `logic` path, exactly as the Blueprint prints them.
    assert_eq!(hud::progress_text(&board), "Progres hari ini · 58%");
    assert_eq!(hud::pace_text(&board), "Pace · +10 di depan");
    assert_eq!(hud::momentum_text(&board), "Momentum · 76 (kemarin 80)");
    assert_eq!(
        hud::grade_text(&board),
        "Grade sementara · C · B mulai dari 70"
    );
    assert_eq!(
        app.history_loads(),
        1,
        "one history read for the first pass"
    );
    assert_eq!(app.day_loads(), 1);

    // Phase 2: two idle passes re-read nothing and write nothing.
    let before = everything(&db);
    let day_loads = app.day_loads();
    let history_loads = app.history_loads();
    app.pass_at(now, millis);
    app.pass_at(now, millis);
    assert_eq!(
        app.day_loads(),
        day_loads,
        "an idle pass reads no Hari from SQLite"
    );
    assert_eq!(
        app.history_loads(),
        history_loads,
        "an idle pass does not score the history again"
    );
    assert_eq!(
        everything(&db),
        before,
        "two idle passes read no Hari and score no history, so template, task_harian, and event are unchanged"
    );
    let again = app.snapshot().expect("a board").clone();
    assert_eq!(
        again, board,
        "the cached meters do not move while nothing moves"
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&db);

    // Phase 3: a first Hari has no yesterday: M = S and no "(kemarin ...)".
    let fresh = temp_db("first-day");
    seed(&fresh);
    std::env::set_var(DB_ENV, &fresh);
    let mut app = TargetHarianApp::default();
    let now = at(day(2026, 12, 29), 19, 9);
    app.pass_at(now, millis);
    let first = app.snapshot().expect("a board").clone();
    assert_eq!(first.prev_momentum, None, "nothing was recorded before");
    assert_close(first.momentum, first.score);
    let count = card(&first, "Baca jurnal").task_id;

    app.queue_action(Action::Add(count, 5));
    app.pass_at(now, millis + 1_000);
    let grown = app.snapshot().expect("a board").clone();
    assert!(grown.score > 0.0, "the click moved the score");
    assert_eq!(grown.prev_momentum, None);
    assert_close(grown.momentum, grown.score);
    assert_eq!(
        hud::momentum_text(&grown),
        format!("Momentum · {}", grown.score.round() as i64)
    );
    assert!(!hud::momentum_text(&grown).contains("kemarin"));
    assert_eq!(
        app.history_loads(),
        1,
        "a write on the same Hari does not score the history again"
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&fresh);

    // Phase 4: an empty Hari in between does not change M, so the next recorded Hari still sees
    // the momentum of the last Hari that had tasks (PLAN R5).
    let gap = temp_db("gap");
    seed(&gap);
    let first_day = day(2026, 12, 27);
    let empty_day = day(2026, 12, 28);
    let next_day = day(2026, 12, 29);
    {
        let store = Store::open(&gap).expect("open");
        let tasks = materialise(&store, first_day);
        // Jurnal finished: 3 of 6 weight = S = 50.
        append(
            &store,
            task(&tasks, "Baca jurnal"),
            first_day,
            12,
            0,
            EventKind::Progress(10),
        );
    }
    std::env::set_var(DB_ENV, &gap);
    let mut app = TargetHarianApp::default();
    app.pass_at(at(next_day, 12, 0), millis);
    assert_eq!(app.failure(), None);
    let board = app.snapshot().expect("a board").clone();
    assert_close(
        board
            .prev_momentum
            .expect("the first recorded Hari has S = 50"),
        50.0,
    );
    assert_close(
        board.momentum,
        DEFAULT_ALPHA * board.score + (1.0 - DEFAULT_ALPHA) * 50.0,
    );
    {
        let store = Store::open(&gap).expect("open");
        assert_eq!(
            store.days_with_tasks().expect("list the recorded days"),
            [first_day, next_day],
            "the empty Hari in between holds no day task"
        );
        assert!(store
            .day_data(empty_day)
            .expect("read the empty Hari")
            .tasks
            .is_empty());
    }

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&gap);

    // Phase 5: a Hari without a single task still has a snapshot, so the strip has numbers to draw
    // next to the empty board (R7).
    let bare = temp_db("bare");
    std::env::set_var(DB_ENV, &bare);
    let mut app = TargetHarianApp::default();
    app.pass_at(at(next_day, 12, 0), millis);
    assert_eq!(app.failure(), None, "an empty file is not a failure");
    let empty = app.snapshot().expect("the pass computed an empty board");
    assert!(empty.cards.is_empty(), "no template, no card");
    assert_eq!(hud::progress_text(empty), "Progres hari ini · 0%");
    assert_eq!(hud::momentum_text(empty), "Momentum · 0");
    assert_eq!(hud::pace_text(empty), "Pace · tepat di garis");
    // That `draw` paints the strip above this sentence on an empty board is guarded by the order in
    // `App::draw`; this assertion only pins the sentence itself (R-5).
    assert_eq!(
        board::EMPTY_BOARD,
        "Belum ada task untuk hari ini.",
        "the empty-board sentence is unchanged"
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&bare);

    // Phase 6: the pass that really scores the history writes no row. The template applies on Monday
    // and Thursday only, so a Tuesday pass materialises nothing: the rows are compared across that
    // very pass, not across two idle ones (R-2).
    let readonly = temp_db("readonly");
    seed_text(&readonly, MONDAY_ONLY);
    let recorded = day(2026, 12, 21);
    let idle = day(2026, 12, 29);
    {
        let store = Store::open(&readonly).expect("open");
        let tasks = materialise(&store, recorded);
        // Half of the only template: S = 50.
        append(
            &store,
            task(&tasks, "Baca jurnal"),
            recorded,
            12,
            0,
            EventKind::Progress(5),
        );
    }
    std::env::set_var(DB_ENV, &readonly);
    let mut app = TargetHarianApp::default();
    let before = everything(&readonly);
    app.pass_at(at(idle, 12, 0), millis);
    assert_eq!(app.failure(), None, "the fixture loads cleanly");
    assert_eq!(app.data_day(), Some(idle));
    assert_eq!(
        app.history_loads(),
        1,
        "this pass scored the history, so the zero-write claim is measured on a reading pass"
    );
    let reading = app
        .snapshot()
        .expect("an empty Hari still has a board")
        .clone();
    assert_close(
        reading
            .prev_momentum
            .expect("the recorded Hari has a score"),
        50.0,
    );
    assert_eq!(
        hud::momentum_text(&reading),
        "Momentum · 50 (kemarin 50)",
        "the reading pass used the recorded Hari's momentum, and a Hari without tasks leaves M there"
    );
    assert_eq!(
        everything(&readonly),
        before,
        "one pass that scored the history and materialised nothing wrote no row in template, task_harian, or event"
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&readonly);

    // Phase 7: two past Haris with different scores chain through the locked formula: m_A = S_A,
    // m_B = 0.2 S_B + 0.8 m_A, and the running Hari sees m_B (R-3).
    let chain = temp_db("chain");
    seed(&chain);
    let a_day = day(2026, 12, 25);
    let b_day = day(2026, 12, 26);
    let c_day = day(2026, 12, 27);
    {
        let store = Store::open(&chain).expect("open");
        let a = materialise(&store, a_day);
        // Jurnal finished only: S_A = 50.
        append(
            &store,
            task(&a, "Baca jurnal"),
            a_day,
            12,
            0,
            EventKind::Progress(10),
        );
        let b = materialise(&store, b_day);
        // Everything finished: S_B = 100.
        append(&store, task(&b, "Olahraga"), b_day, 6, 30, EventKind::Start);
        append(&store, task(&b, "Olahraga"), b_day, 6, 50, EventKind::Pause);
        append(
            &store,
            task(&b, "Baca jurnal"),
            b_day,
            19,
            0,
            EventKind::Progress(10),
        );
        append(
            &store,
            task(&b, "Rapikan meja"),
            b_day,
            20,
            0,
            EventKind::Progress(1),
        );
    }
    std::env::set_var(DB_ENV, &chain);
    let mut app = TargetHarianApp::default();
    app.pass_at(at(c_day, 12, 0), millis);
    assert_eq!(app.failure(), None, "the fixture loads cleanly");
    let board = app.snapshot().expect("a board").clone();
    let a_momentum = 50.0;
    let b_momentum = DEFAULT_ALPHA * 100.0 + (1.0 - DEFAULT_ALPHA) * a_momentum;
    let previous = board.prev_momentum.expect("Hari A and Hari B have scores");
    assert_close(previous, b_momentum);
    assert!(
        (previous - a_momentum).abs() > 0.01 && (previous - 100.0).abs() > 0.01,
        "{previous} cannot be told apart from the first past Hari's score or a reversed chain"
    );
    assert_close(
        board.momentum,
        DEFAULT_ALPHA * board.score + (1.0 - DEFAULT_ALPHA) * b_momentum,
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&chain);

    // Phase 8: one instance across the 04:00 boundary. 04:30 of the next date is past the cutoff,
    // so the Hari changes without a restart: the history is scored again and Hari D's momentum
    // becomes Hari D+1's input, never a value left over from Hari D's own pass (R-4; the same guard
    // R-1 asks for).
    let boundary = temp_db("boundary");
    seed(&boundary);
    let d_day = day(2026, 12, 28);
    let e_day = day(2026, 12, 29);
    {
        let store = Store::open(&boundary).expect("open");
        let tasks = materialise(&store, d_day);
        // Jurnal finished: S_D = 50.
        append(
            &store,
            task(&tasks, "Baca jurnal"),
            d_day,
            12,
            0,
            EventKind::Progress(10),
        );
    }
    std::env::set_var(DB_ENV, &boundary);
    let mut app = TargetHarianApp::default();
    app.pass_at(at(d_day, 12, 0), millis);
    assert_eq!(
        app.history_loads(),
        1,
        "the first Hari scores the history once"
    );
    let first = app.snapshot().expect("a board for Hari D").clone();
    assert_eq!(
        first.prev_momentum, None,
        "nothing was recorded before Hari D"
    );
    assert_close(first.momentum, 50.0);

    app.pass_at(at(e_day, 4, 30), millis + 59_400_000);
    assert_eq!(app.failure(), None, "the new Hari loads cleanly");
    assert_eq!(
        app.data_day(),
        Some(e_day),
        "04:30 belongs to the next Hari"
    );
    assert_eq!(
        app.history_loads(),
        2,
        "a Hari change scores the history again without reopening the window"
    );
    let second = app.snapshot().expect("a board for Hari D+1").clone();
    assert_close(
        second.prev_momentum.expect("Hari D has a score"),
        first.momentum,
    );
    assert_close(
        second.momentum,
        DEFAULT_ALPHA * second.score + (1.0 - DEFAULT_ALPHA) * first.momentum,
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&boundary);
}
