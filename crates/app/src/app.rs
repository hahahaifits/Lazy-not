//! The eframe application: `logic` reads and computes, `ui` only draws.
//!
//! `logic` is the single place that reads the wall clock, opens and reads the store, and computes a
//! [`Snapshot`]. `ui` draws the last snapshot and nothing else, so no frame touches SQLite
//! (PLAN M3.1 R2, R8).

use std::path::PathBuf;
use std::time::Duration;

use chrono::{Local, NaiveDate, NaiveDateTime};
use core::{day_of, parse_days_text, snapshot, Snapshot, TaskId};
use eframe::egui;
use store::{DayData, NewDayTask, Store, StoreError};

use crate::board;
use crate::icons::Icon;

/// Environment variable that points the app at another database file.
pub const DB_ENV: &str = "TARGET_HARIAN_DB";
/// Database file next to the executable when the variable is not set.
pub const DB_FILE_NAME: &str = "target-harian.sqlite";
/// `day_start_hour` used when the setting row is missing (locked decision: 04:00).
pub const DEFAULT_DAY_START_HOUR: u32 = 4;
/// Longest gap between repaints while nothing happens: keeps "telat" and E(t) fresh.
pub const REPAINT_AFTER: Duration = Duration::from_secs(30);
/// Ids one millisecond can carry before the millisecond is advanced.
const IDS_PER_MILLIS: u128 = 4096;

/// The board window.
#[derive(Debug)]
pub struct TargetHarianApp {
    /// The local file; `None` until the first `logic` pass succeeds.
    store: Option<Store>,
    /// Set when opening the file failed, so the app does not retry on every pass.
    open_failed: bool,
    /// Cutoff read from `setting`, in `0..=23`.
    day_start_hour: u32,
    /// The day the cached rows belong to.
    data_day: Option<NaiveDate>,
    /// Rows of the current day, kept so `snapshot` can be recomputed without reading SQLite.
    data: Option<DayData>,
    /// The last computed board; `ui` draws this and nothing else.
    snapshot: Option<Snapshot>,
    /// User-facing failure of the last pass, shown instead of the board.
    failure: Option<String>,
    /// Id source for the tasks of a newly materialised day.
    ids: IdMaker,
}

impl Default for TargetHarianApp {
    fn default() -> Self {
        Self {
            store: None,
            open_failed: false,
            day_start_hour: DEFAULT_DAY_START_HOUR,
            data_day: None,
            data: None,
            snapshot: None,
            failure: None,
            ids: IdMaker::new(0),
        }
    }
}

impl eframe::App for TargetHarianApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // The clock is read once: the local wall clock dates the Hari, the same instant as Unix
        // milliseconds stamps the ids (PLAN R-3).
        let now = Local::now();
        self.refresh(now.naive_local(), unix_millis(now));
        ctx.request_repaint_after(REPAINT_AFTER);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Frame::central_panel(ui.style()).show(ui, |ui| self.draw(ui));
    }
}

impl TargetHarianApp {
    /// The board of the last completed pass, for drawing and for the headless test.
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }

    /// The failure of the last pass, if it left the board without data.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    /// The Hari the cached rows belong to, once a pass has loaded one.
    pub fn data_day(&self) -> Option<NaiveDate> {
        self.data_day
    }

    /// One pass over the data: open the file if needed, load the Hari when it changes, recompute the
    /// snapshot from the cached rows.
    ///
    /// `now` is the local wall clock used for the Hari and for `snapshot`; `now_millis` is the same
    /// instant as Unix milliseconds, so a new id carries a real Unix timestamp.
    fn refresh(&mut self, now: NaiveDateTime, now_millis: u64) {
        // The id clock moves to this pass's instant before any id is made: a Hari materialised
        // after midnight carries the time it was written, not the time the window opened (R-4).
        self.ids.advance_to(now_millis);

        if self.store.is_none() {
            if self.open_failed {
                return;
            }
            match open_store() {
                Ok(store) => match read_day_start_hour(&store) {
                    Ok(hour) => {
                        self.day_start_hour = hour;
                        self.store = Some(store);
                    }
                    Err(message) => {
                        self.open_failed = true;
                        self.failure = Some(message);
                        return;
                    }
                },
                Err(message) => {
                    self.open_failed = true;
                    self.failure = Some(message);
                    return;
                }
            }
        }

        let day = day_of(now, self.day_start_hour);
        let Some(store) = &self.store else {
            return;
        };
        if self.data_day != Some(day) {
            match load_day(store, day, &mut self.ids) {
                Ok(data) => {
                    self.data = Some(data);
                    self.data_day = Some(day);
                }
                Err(message) => {
                    self.failure = Some(message);
                    return;
                }
            }
        }

        if let Some(data) = &self.data {
            // Recomputed from the cached rows: no SQLite read per frame (R8). Momentum yesterday is
            // M4.1, so `prev_momentum` stays `None`.
            self.snapshot = Some(snapshot(&data.tasks, &data.events, None, now));
            self.failure = None;
        }
    }

    fn draw(&self, ui: &mut egui::Ui) {
        if let Some(message) = &self.failure {
            let tint = ui.visuals().error_fg_color;
            ui.horizontal(|ui| {
                ui.add(Icon::Error.image(tint, crate::icons::INLINE_SIZE));
                ui.label(egui::RichText::new(message).color(tint));
            });
            return;
        }
        match &self.snapshot {
            Some(snapshot) => board::draw(ui, snapshot),
            None => {
                let tint = ui.visuals().weak_text_color();
                ui.label(egui::RichText::new(board::EMPTY_BOARD).color(tint));
            }
        }
    }
}

/// The file this run reads: `TARGET_HARIAN_DB`, else `target-harian.sqlite` next to the binary.
///
/// A data folder of its own needs the `directories` crate, which is deferred to M5.
pub fn database_path() -> PathBuf {
    if let Some(value) = std::env::var_os(DB_ENV) {
        if !value.is_empty() {
            return PathBuf::from(value);
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(DB_FILE_NAME)))
        .unwrap_or_else(|| PathBuf::from(DB_FILE_NAME))
}

fn open_store() -> Result<Store, String> {
    let path = database_path();
    Store::open(&path).map_err(|error| format!("database {}: {error}", path.display()))
}

/// Reads `day_start_hour`; the schema already stores the 04:00 default.
fn read_day_start_hour(store: &Store) -> Result<u32, String> {
    let Some(text) = store.get_setting("day_start_hour").map_err(store_message)? else {
        return Ok(DEFAULT_DAY_START_HOUR);
    };
    let hour: u32 = text
        .trim()
        .parse()
        .map_err(|_| format!("jam mulai hari bukan angka: `{text}`"))?;
    if hour > 23 {
        return Err(format!("jam mulai hari harus 0-23, bukan {hour}"));
    }
    Ok(hour)
}

/// Materialises the day once, then reads it: one write transaction and one read per Hari.
fn load_day(store: &Store, day: NaiveDate, ids: &mut IdMaker) -> Result<DayData, String> {
    let templates = store.templates().map_err(store_message)?;
    let mut entries = Vec::with_capacity(templates.len());
    for template in &templates {
        let days = parse_days_text(&template.days)
            .map_err(|error| format!("template `{}`: {error}", template.title))?;
        if days.includes(day) {
            entries.push(NewDayTask {
                template_id: template.id,
                task_id: ids.next(),
            });
        }
    }
    store
        .materialize_day(day, &entries)
        .map_err(store_message)?;
    store.day_data(day).map_err(store_message)
}

fn store_message(error: StoreError) -> String {
    format!("data tidak dapat dibaca: {error}")
}

/// Local id source: the caller's millisecond clock plus a counter inside that millisecond.
///
/// `core` masks the counter to 12 bits, so an overflow advances the millisecond instead of reusing
/// a value.
#[derive(Debug, Clone, Copy)]
struct IdMaker {
    millis: u64,
    counter: u128,
}

impl IdMaker {
    fn new(millis: u64) -> Self {
        Self { millis, counter: 0 }
    }

    /// Moves the clock to `now_millis`, never backwards and never back to a spent counter.
    ///
    /// A strictly later millisecond starts a fresh counter; an equal or earlier one keeps both
    /// fields, so no `(millis, counter)` pair is ever handed out twice and ids stay ordered by
    /// creation time.
    fn advance_to(&mut self, now_millis: u64) {
        if now_millis > self.millis {
            self.millis = now_millis;
            self.counter = 0;
        }
    }

    fn next(&mut self) -> TaskId {
        if self.counter >= IDS_PER_MILLIS {
            self.millis = self.millis.saturating_add(1);
            self.counter = 0;
        }
        let id = TaskId::new(self.millis, self.counter);
        self.counter += 1;
        id
    }
}

/// Unix milliseconds of a local instant; a clock before 1970 is clamped to 0.
///
/// The local wall clock is converted through the offset of the instant itself, so the value is the
/// time zone independent Unix time an id must carry, not the wall-clock reading dressed as UTC.
fn unix_millis(now: chrono::DateTime<Local>) -> u64 {
    now.timestamp_millis().max(0) as u64
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use core::import_csv;

    /// One template that applies to every Hari, so every day materialises a row.
    const EVERY_DAY: &str = "title,category,type,target,unit,due_time,weight,days
Jalan pagi,Fisik,duration,20,menit,06:50,2,mon-sun";

    fn temp_db(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "target-harian-id-{pid}-{name}.sqlite",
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

    /// Stores the fixture template; the day itself is left for `refresh` to materialise.
    fn seed(path: &Path) {
        let outcome = import_csv(EVERY_DAY);
        assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
        let ids: Vec<TaskId> = (0..outcome.rows.len())
            .map(|index| TaskId::new(2_000 + index as u64, 0))
            .collect();
        let opened = Store::open(path);
        assert!(opened.is_ok(), "the fixture file opens");
        if let Ok(store) = opened {
            let stored = store.import_templates(&outcome, &ids);
            assert!(stored.is_ok(), "the fixture templates are stored");
        }
    }

    /// Noon of a fixed date, so the Hari cutoff of 04:00 does not decide the date.
    fn noon(year: i32, month: u32, day: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(year, month, day)
            .and_then(|date| date.and_hms_opt(12, 0, 0))
            .unwrap_or_default()
    }

    /// R-4: the id clock follows the instant of every pass, so a Hari materialised hours after the
    /// window opened carries that later instant (a UUIDv7 has to carry its creation time).
    #[test]
    fn the_id_clock_moves_with_the_running_instant() {
        let path = temp_db("clock");
        seed(&path);
        std::env::set_var(DB_ENV, &path);
        let mut app = TargetHarianApp::default();

        let first_day = noon(2026, 12, 28);
        let first_millis = 1_000_000;
        app.refresh(first_day, first_millis);
        assert_eq!(app.data_day(), Some(first_day.date()));
        let base = app.ids.millis;

        // The next Hari starts one hour later without the app being reopened.
        let second_day = noon(2026, 12, 29);
        let second_millis = first_millis + 3_600_000;
        app.refresh(second_day, second_millis);
        assert_eq!(app.data_day(), Some(second_day.date()));
        assert!(
            app.ids.millis > base,
            "the id clock stayed at {base} ms while the pass ran at {second_millis} ms"
        );

        std::env::remove_var(DB_ENV);
        drop(app);
        remove_db(&path);
    }

    /// The clock only moves forward: a late or backwards wall clock must not hand out a
    /// `(millisecond, counter)` pair that was already spent.
    #[test]
    fn the_id_clock_never_moves_backwards() {
        let mut ids = IdMaker::new(5_000);
        let first = ids.next();
        ids.advance_to(4_000);
        assert_eq!(ids.millis, 5_000, "an earlier instant is ignored");
        assert_eq!(ids.counter, 1, "the spent counter is kept");
        let second = ids.next();
        assert_ne!(second, first);

        ids.advance_to(6_000);
        assert_eq!(ids.millis, 6_000, "a later instant is adopted");
        assert_eq!(ids.counter, 0, "a later millisecond starts a fresh counter");
    }
}
