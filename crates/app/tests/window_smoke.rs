//! One real pass of `logic` and one real `ui` pass, without opening a window.
//!
//! This drives the `eframe::App` impl itself — the same code the binary runs — on a bare
//! `egui::Context` with a kittest `Frame`, the constructor eframe provides for exactly this. The
//! database path comes from `TARGET_HARIAN_DB`, which is process-wide, so the phases run in a single
//! test instead of racing each other.

use std::path::{Path, PathBuf};

use app::app::DB_ENV;
use app::TargetHarianApp;
use core::{import_csv, parse_days_text, TaskId};
use eframe::egui;
use store::Store;

/// The Hari cutoff the fixture file uses: the app's default, 04:00.
const DAY_START_HOUR: u32 = 4;

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun
Kerjakan tugas,Akademik,duration,45,menit,13:45,3,mon;thu";

fn temp_db(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-smoke-{pid}-{name}.sqlite",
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
fn seed_templates(path: &Path) {
    let outcome = import_csv(BLUEPRINT);
    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    let ids: Vec<TaskId> = (0..outcome.rows.len())
        .map(|index| TaskId::new(1_000 + index as u64, 0))
        .collect();
    let store = Store::open(path).expect("open");
    store.import_templates(&outcome, &ids).expect("import");
}

/// The Hari today, by the same rule the app uses.
fn today() -> chrono::NaiveDate {
    core::day_of(chrono::Local::now().naive_local(), DAY_START_HOUR)
}

/// The titles the app must materialise today: the fixture templates whose stored `days` match the
/// Hari, read back with the same `parse_days_text` the app uses.
///
/// Computed from the fixture instead of a fixed number, so the test holds on every weekday — on a
/// Monday or Thursday `mon;thu` applies as well (PLAN R-2).
fn expected_titles(path: &Path) -> Vec<String> {
    let day = today();
    let store = Store::open(path).expect("open");
    let mut titles: Vec<String> = store
        .templates()
        .expect("list templates")
        .iter()
        .filter(|template| {
            parse_days_text(&template.days)
                .expect("the fixture `days` parse")
                .includes(day)
        })
        .map(|template| template.title.clone())
        .collect();
    titles.sort();
    titles
}

/// A fresh app plus the parts of eframe a window would provide.
fn harness() -> (egui::Context, eframe::Frame, TargetHarianApp) {
    let ctx = egui::Context::default();
    egui_extras::install_image_loaders(&ctx);
    (
        ctx,
        eframe::Frame::_new_kittest(),
        TargetHarianApp::default(),
    )
}

/// One `logic` pass and one `ui` pass, exactly as the running app does them.
///
/// Returns the laid-out width and how many textures the pass queued for upload, so a caller can see
/// that the board produced both a layout and icon textures.
fn one_frame(
    app: &mut TargetHarianApp,
    ctx: &egui::Context,
    frame: &mut eframe::Frame,
) -> (f32, usize) {
    eframe::App::logic(app, ctx, frame);
    let mut width = 0.0;
    // `run_ui` hands over the root `Ui`, which is what eframe hands to `App::ui`.
    let mut output = ctx.run_ui(Default::default(), |ui| {
        eframe::App::ui(app, ui, frame);
        width = ui.min_rect().width();
    });
    let textures = output.textures_delta.set.len();
    // Nothing here uploads to a GPU, so the queued deltas are cleared instead of applied.
    output.textures_delta.clear();
    (width, textures)
}

#[test]
fn the_window_reads_the_day_draws_it_and_reports_a_broken_file() {
    // Phase 1: a seeded file — `logic` materialises today's Hari and computes a board.
    let good = temp_db("good");
    seed_templates(&good);
    std::env::set_var(DB_ENV, &good);
    let (ctx, mut frame, mut app) = harness();

    let (width, textures) = one_frame(&mut app, &ctx, &mut frame);
    assert!(width > 0.0, "the board was laid out");
    assert!(
        textures > 0,
        "the pass queued icon textures: the SVGs were decoded and drawn"
    );
    assert_eq!(app.failure(), None, "the fixture must load cleanly");

    let snapshot = app.snapshot().expect("logic computed a board");
    let mut titles: Vec<String> = snapshot
        .cards
        .iter()
        .map(|card| card.title.clone())
        .collect();
    titles.sort();
    let expected = expected_titles(&good);
    assert!(
        !expected.is_empty(),
        "the fixture always has a template for today"
    );
    assert_eq!(
        titles, expected,
        "the board holds the templates whose `days` match the Hari"
    );
    assert_eq!(
        app.data_day(),
        Some(today()),
        "the four-in-the-morning boundary decides the Hari"
    );

    // The materialised ids carry real Unix milliseconds, not the local wall clock read as UTC
    // (PLAN R-3): a shifted timestamp would be hours away from `now`.
    {
        let store = Store::open(&good).expect("reopen the fixture");
        let data = store.day_data(today()).expect("read the materialised day");
        assert!(!data.tasks.is_empty(), "the pass materialised the day");
        let now_millis = chrono::Local::now().timestamp_millis();
        for task in &data.tasks {
            let (seconds, nanos) = task
                .id
                .as_uuid()
                .get_timestamp()
                .expect("a version-7 id carries its timestamp")
                .to_unix();
            let millis = seconds as i64 * 1_000 + i64::from(nanos / 1_000_000);
            assert!(
                (millis - now_millis).abs() < 60_000,
                "id {} carries {millis} ms instead of the current Unix time {now_millis} ms",
                task.id
            );
        }
    }

    // A second pass recomputes from the cache and keeps the same board.
    let (width, textures) = one_frame(&mut app, &ctx, &mut frame);
    assert!(width > 0.0);
    assert_eq!(
        textures, 0,
        "a second pass re-uploads nothing: the icons and board are cached"
    );
    assert_eq!(
        app.snapshot().map(|board| board.cards.len()),
        Some(expected.len()),
        "a second pass keeps the same cards"
    );
    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&good);

    // Phase 2: a path SQLite cannot open — a message, no panic, window still draws.
    let broken = temp_db("broken");
    std::fs::create_dir_all(&broken).expect("create directory");
    std::env::set_var(DB_ENV, &broken);
    let (ctx, mut frame, mut app) = harness();

    let (width, textures) = one_frame(&mut app, &ctx, &mut frame);
    assert!(width > 0.0, "the error line was laid out");
    assert!(textures > 0, "the error icon was drawn");
    let message = app.failure().expect("a failure was reported");
    assert!(
        message.contains("database"),
        "the message names the file: {message}"
    );
    assert!(app.snapshot().is_none(), "no board is drawn from nothing");
    std::env::remove_var(DB_ENV);
    drop(app);
    let _ = std::fs::remove_dir_all(&broken);

    // Phase 3: `day_start_hour` outside 0-23 is refused with a message.
    let bad_hour = temp_db("bad-hour");
    {
        let store = Store::open(&bad_hour).expect("open");
        store
            .set_setting("day_start_hour", "27")
            .expect("write setting");
    }
    std::env::set_var(DB_ENV, &bad_hour);
    let (ctx, mut frame, mut app) = harness();

    let (width, textures) = one_frame(&mut app, &ctx, &mut frame);
    assert!(width > 0.0);
    assert!(textures > 0, "the error icon was drawn");
    let message = app.failure().expect("a failure was reported");
    assert!(
        message.contains("0-23"),
        "the message states the accepted range: {message}"
    );
    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&bad_hour);
}
