//! The statistics block: the texts as pure functions, and the cache the `logic` path fills
//! (PLAN M4.2 R5, R6, R10, R11).
//!
//! The database path comes from `TARGET_HARIAN_DB`, which is process-wide, so the phases that need
//! a file run inside one test; the pure text checks take no database at all.

use std::path::{Path, PathBuf};

use app::app::DB_ENV;
use app::{stats, TargetHarianApp};
use chrono::{Datelike, NaiveDate, NaiveDateTime};
use core::{
    category_scores, day_score, last_seven, records, DayScore, Event, EventId, EventKind, Task,
    TaskId,
};
use store::{NewDayTask, Store, TemplateRecord};

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun";

/// One template that applies on Monday and Thursday only, so a Tuesday pass materialises nothing
/// while the two recorded Haris can still be materialised by hand.
const MONDAY_ONLY: &str = "title,category,type,target,unit,due_time,weight,days
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon;thu";

/// A single 600-minute timer task: the A-DAY-END fixture (R11).
const LONG_TIMER: &str = "title,category,type,target,unit,due_time,weight,days
Kerja panjang,Fokus,duration,600,menit,,1,mon-sun";

fn temp_db(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-stats-{pid}-{name}.sqlite",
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

/// The last instant of a Hari, from the locked 04:00 cutoff: the app's own `day_end` rule.
fn day_end(date: NaiveDate) -> NaiveDateTime {
    let next = date.succ_opt().expect("a fixture Hari has a next Hari");
    next.and_hms_opt(4, 0, 0).expect("04:00 is a valid time") - chrono::Duration::seconds(1)
}

/// Copies every stored template into `on` and returns the rows it left behind.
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

fn assert_close(actual: f32, expected: f32, tolerance: f32) {
    assert!(
        (actual - expected).abs() < tolerance,
        "{actual} is not {expected} within {tolerance}"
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

#[test]
fn the_category_lines_are_whole_percentages() {
    let lines: Vec<String> = [
        core::CategoryScore {
            category: "Fisik".to_string(),
            score: 100.0,
        },
        core::CategoryScore {
            category: "Akademik".to_string(),
            score: 50.0,
        },
        core::CategoryScore {
            category: "Rumah".to_string(),
            score: 0.0,
        },
    ]
    .iter()
    .map(stats::category_line)
    .collect();
    assert_eq!(lines, ["Fisik · 100%", "Akademik · 50%", "Rumah · 0%"]);

    // A category without a name keeps one label, and a value that rounds to zero never prints -0.
    let unnamed = core::CategoryScore {
        category: String::new(),
        score: 0.4,
    };
    assert_eq!(stats::category_line(&unnamed), "Tanpa kategori · 0%");
    let negative_zero = core::CategoryScore {
        category: "Fisik".to_string(),
        score: -0.4,
    };
    assert_eq!(stats::category_line(&negative_zero), "Fisik · 0%");
}

#[test]
fn the_week_lines_name_the_weekday_and_the_date() {
    let end = day(2026, 12, 29);
    let recorded = [
        DayScore {
            day: day(2026, 12, 23),
            score: 80.0,
            focus_minutes: 120.0,
        },
        DayScore {
            day: day(2026, 12, 27),
            score: 50.0,
            focus_minutes: 60.0,
        },
        DayScore {
            day: day(2026, 12, 29),
            score: 0.0,
            focus_minutes: 360.0,
        },
    ];

    let week = last_seven(end, &recorded);
    let lines: Vec<String> = week.iter().map(stats::week_line).collect();
    assert_eq!(
        lines,
        [
            "Rab 23 · 80%",
            "Kam 24 · —",
            "Jum 25 · —",
            "Sab 26 · —",
            "Min 27 · 50%",
            "Sen 28 · —",
            "Sel 29 · 0%",
        ]
    );
    assert_eq!(stats::active_line(&week), "Hari aktif · 2 dari 7");
    assert_eq!(
        stats::focus_line(Some(&recorded[2])),
        "Menit fokus hari ini · 360"
    );
    assert_eq!(stats::focus_line(None), "Menit fokus hari ini · 0");
    assert_eq!(
        stats::record_line(&records(&recorded)),
        "Rekor · skor 80 · fokus 360 menit"
    );
}

#[test]
fn an_empty_history_says_so() {
    let week = last_seven(day(2026, 12, 29), &[]);
    let lines: Vec<String> = week.iter().map(stats::week_line).collect();
    assert_eq!(lines.len(), 7);
    assert!(lines.iter().all(|line| line.ends_with(" · —")));
    assert_eq!(stats::active_line(&week), "Hari aktif · 0 dari 7");
    assert_eq!(stats::record_line(&records(&[])), "Rekor · belum ada");
}

/// R11: a timer left running in a past Hari is scored at that Hari's end, not at today's instant.
#[test]
fn a_timer_left_running_is_scored_at_its_own_day_end() {
    let db = temp_db("day-end");
    seed_text(&db, LONG_TIMER);
    let past = day(2026, 12, 27);
    let today = day(2026, 12, 28);
    {
        let store = Store::open(&db).expect("open");
        let tasks = materialise(&store, past);
        // 22:00 with no Pause: 5 h 59 m 59 s by the end of the Hari, and 14 h by noon of the next.
        append(
            &store,
            task(&tasks, "Kerja panjang"),
            past,
            22,
            0,
            EventKind::Start,
        );
    }
    std::env::set_var(DB_ENV, &db);
    let mut app = TargetHarianApp::default();
    let now = at(today, 12, 0);
    let millis = 1_790_000_000_000;

    app.pass_at(now, millis);
    assert_eq!(app.failure(), None, "the fixture loads cleanly");
    assert_eq!(app.data_day(), Some(today));
    assert_eq!(app.history_loads(), 1);

    let store = Store::open(&db).expect("open");
    let rows = store.day_data(past).expect("read the past Hari");
    let scored = day_score(past, &rows.tasks, &rows.events, day_end(past));
    assert_close(scored.score, 60.0, 0.02);
    assert_close(scored.focus_minutes, 359.98, 0.02);

    // The same rows at today's instant would be worth 100: that is the mistake this pins down.
    assert_close(
        day_score(past, &rows.tasks, &rows.events, now).score,
        100.0,
        0.02,
    );
    let board = app.snapshot().expect("a board");
    assert_close(
        board.prev_momentum.expect("the past Hari has a score"),
        60.0,
        0.02,
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&db);
}

#[test]
fn the_strip_shows_the_blueprint_numbers_and_caches_the_history_once() {
    // Phase 1: a recorded Hari with tasks, so the category block and the focus line have numbers.
    let db = temp_db("today");
    let today = day(2026, 12, 28);
    seed(&db);
    {
        let store = Store::open(&db).expect("open");
        let tasks = materialise(&store, today);
        append(
            &store,
            task(&tasks, "Olahraga"),
            today,
            6,
            30,
            EventKind::Start,
        );
        append(
            &store,
            task(&tasks, "Olahraga"),
            today,
            6,
            50,
            EventKind::Pause,
        );
        append(
            &store,
            task(&tasks, "Baca jurnal"),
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
    let strip = app.stats().expect("the pass built a strip").clone();
    assert_eq!(
        strip.categories,
        ["Fisik · 100%", "Akademik · 50%", "Rumah · 0%"],
        "the Blueprint's category summary, highest first"
    );
    assert_eq!(strip.focus, "Menit fokus hari ini · 20");
    assert_eq!(
        strip.week.last().map(String::as_str),
        Some("Sen 28 · 58%"),
        "the running Hari is the last row of the window"
    );
    assert_eq!(strip.active, "Hari aktif · 1 dari 7");
    assert_eq!(
        strip.record, "Rekor · skor 58 · fokus 20 menit",
        "the record includes the running Hari"
    );

    // The strip is exactly what the core functions produce from the same rows.
    let store = Store::open(&db).expect("open");
    let rows = store.day_data(today).expect("read the Hari");
    let scored = day_score(today, &rows.tasks, &rows.events, now);
    let expected_categories: Vec<String> = category_scores(&rows.tasks, &rows.events, now)
        .iter()
        .map(stats::category_line)
        .collect();
    assert_eq!(strip.categories, expected_categories);
    let expected_week: Vec<String> = last_seven(today, &[scored])
        .iter()
        .map(stats::week_line)
        .collect();
    assert_eq!(strip.week, expected_week);
    assert_eq!(strip.record, stats::record_line(&records(&[scored])));
    assert_close(scored.score, 58.333, 0.01);

    // Phase 2: two idle passes add no read and no write, and the strip does not move.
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
    assert_eq!(everything(&db), before, "two idle passes write nothing");
    assert_eq!(
        app.stats().expect("a strip"),
        &strip,
        "the cached strip does not move while nothing moves"
    );

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&db);

    // Phase 3: the pass that really scores the history writes nothing, and its strip matches the
    // core functions on two past Haris (S = 50 and S = 100) with no tasks on the running Hari.
    let history = temp_db("history");
    seed_text(&history, MONDAY_ONLY);
    let a_day = day(2026, 12, 25);
    let b_day = day(2026, 12, 26);
    let c_day = day(2026, 12, 29);
    {
        let store = Store::open(&history).expect("open");
        let a = materialise(&store, a_day);
        // Half of the only template: S_A = 50.
        append(
            &store,
            task(&a, "Baca jurnal"),
            a_day,
            12,
            0,
            EventKind::Progress(5),
        );
        let b = materialise(&store, b_day);
        // Finished with a 20-minute segment: S_B = 100, focus 20.
        append(
            &store,
            task(&b, "Baca jurnal"),
            b_day,
            6,
            30,
            EventKind::Start,
        );
        append(
            &store,
            task(&b, "Baca jurnal"),
            b_day,
            6,
            50,
            EventKind::Pause,
        );
        append(
            &store,
            task(&b, "Baca jurnal"),
            b_day,
            19,
            0,
            EventKind::Progress(10),
        );
    }
    std::env::set_var(DB_ENV, &history);
    let mut app = TargetHarianApp::default();
    let before = everything(&history);
    app.pass_at(at(c_day, 12, 0), millis);
    assert_eq!(app.failure(), None, "the fixture loads cleanly");
    assert_eq!(app.data_day(), Some(c_day));
    assert_eq!(
        app.history_loads(),
        1,
        "the zero-write claim is measured on a pass that scored the history"
    );

    let strip = app.stats().expect("the pass built a strip").clone();
    assert!(
        strip.categories.is_empty(),
        "a Hari without tasks has no category block"
    );
    assert_eq!(strip.focus, "Menit fokus hari ini · 0");

    let store = Store::open(&history).expect("open");
    let a = store.day_data(a_day).expect("read Hari A");
    let b = store.day_data(b_day).expect("read Hari B");
    let recorded = [
        day_score(a_day, &a.tasks, &a.events, day_end(a_day)),
        day_score(b_day, &b.tasks, &b.events, day_end(b_day)),
    ];
    assert_close(recorded[0].score, 50.0, 0.01);
    assert_close(recorded[1].score, 100.0, 0.01);
    let week = last_seven(c_day, &recorded);
    let expected_week: Vec<String> = week.iter().map(stats::week_line).collect();
    assert_eq!(
        strip.week, expected_week,
        "the strip is the core window over the recorded Haris"
    );
    assert_eq!(
        expected_week[2], "Jum 25 · 50%",
        "Hari A is the third row of the window"
    );
    assert_eq!(
        expected_week[3], "Sab 26 · 100%",
        "Hari B is the fourth row of the window"
    );
    assert_eq!(strip.active, stats::active_line(&week));
    assert_eq!(strip.active, "Hari aktif · 2 dari 7");
    assert_eq!(strip.record, stats::record_line(&records(&recorded)));
    assert_eq!(strip.record, "Rekor · skor 100 · fokus 20 menit");
    assert_eq!(
        everything(&history),
        before,
        "one pass that scored the history and materialised nothing wrote no row"
    );

    // Phase 4: two idle passes change neither the counters, the strip, nor a single row.
    let day_loads = app.day_loads();
    let history_loads = app.history_loads();
    let again = everything(&history);
    app.pass_at(at(c_day, 12, 0), millis);
    app.pass_at(at(c_day, 12, 0), millis);
    assert_eq!(app.day_loads(), day_loads, "an idle pass reads no Hari");
    assert_eq!(
        app.history_loads(),
        history_loads,
        "an idle pass does not score the history again"
    );
    assert_eq!(everything(&history), again, "two idle passes write nothing");
    assert_eq!(app.stats().expect("a strip"), &strip);

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&history);
}
