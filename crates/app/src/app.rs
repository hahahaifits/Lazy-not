//! The eframe application: `logic` reads, writes, and computes; `ui` only draws and collects
//! clicks.
//!
//! `logic` is the single place that reads the wall clock, opens the store, and computes a
//! [`Snapshot`]; `ui` pushes [`Action`]s into a queue instead of writing, so no frame touches
//! SQLite (PLAN M3.1 R2, M3.2 R2). One queued click becomes one event, written by `logic`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use chrono::{Duration as TimeDelta, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use core::{
    category_scores, day_of, day_score, focus_minutes, last_seven, parse_days_text, record_action,
    snapshot, Action, DayScore, Event, EventId, ImportOutcome, ImportRow, Snapshot, TaskId,
};
use eframe::egui;
use store::{DayData, NewDayTask, Store, StoreError, TemplateRecord};

use crate::autostart;
use crate::board;
use crate::form::{self, TaskForm};
use crate::hud;
use crate::icons::Icon;
use crate::import_screen::{self, ImportState};
use crate::stats;
use crate::tray;

/// Environment variable that points the app at another database file.
pub const DB_ENV: &str = "TARGET_HARIAN_DB";
/// Database file next to the executable when the variable is not set.
pub const DB_FILE_NAME: &str = "target-harian.sqlite";
/// `day_start_hour` used when the setting row is missing (locked decision: 04:00).
pub const DEFAULT_DAY_START_HOUR: u32 = 4;
/// Longest gap between repaints while nothing happens: keeps "telat" and E(t) fresh.
pub const REPAINT_AFTER: Duration = Duration::from_secs(30);
/// Gap between repaints while a duration timer runs, so its minutes stay current.
pub const TIMER_REPAINT_AFTER: Duration = Duration::from_secs(1);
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
    /// The stored templates, so the edit list needs no query per frame.
    templates: Vec<TemplateRecord>,
    /// Momentum of the last past Hari that had tasks, scored once per Hari change (R4).
    prev_momentum: Option<f32>,
    /// Score and focus minutes of every past Hari that had tasks; written together with
    /// `prev_momentum` and `history_day`, so a failed history read leaves the old cache behind.
    past: Vec<DayScore>,
    /// The Hari `prev_momentum` was scored for; left behind when a history read fails, so the
    /// failed read is retried and one Hari's momentum is never lent to another (R-1).
    history_day: Option<NaiveDate>,
    /// The last computed board; `ui` draws this and nothing else.
    snapshot: Option<Snapshot>,
    /// The statistics block of the last published board, computed in `publish_board` from the
    /// cached rows and the cached history, so `draw` never counts anything (PLAN M4.2 R5).
    stats: Option<stats::StatsStrip>,
    /// User-facing failure of the last pass, shown instead of the board.
    failure: Option<String>,
    /// User-facing verdict of the last click, shown above the board once and then dropped.
    ///
    /// It is not cleared by a `logic` pass: a sentence born while drawing would otherwise be wiped
    /// before the next draw ever shows it (R-7). `draw` takes it.
    notice: Option<String>,
    /// Clicks collected by `ui`, processed one by one in the next `logic` pass.
    queue: Vec<Action>,
    /// The add/edit form while it is open.
    form: Option<TaskForm>,
    /// The CSV import section: its cached preview and the presses waiting for `logic`.
    import: ImportState,
    /// What the user typed into each amount box.
    amounts: board::Amounts,
    /// How many times one Hari was read from SQLite; the swap of the cached day and a write are
    /// the only causes.
    day_loads: u32,
    /// How many times the past Haris were scored for yesterday's momentum; only a Hari change is
    /// a cause, so an idle pass never touches the history (R4).
    history_loads: u32,
    /// Id source for the tasks of a newly materialised day and for new events.
    ids: IdMaker,
    /// The notification-area icon; `None` when it could not be installed (R2c).
    tray: Option<tray::Tray>,
    /// True while an icon is installed: a close only hides when there is a way back (R2c, R3).
    tray_ready: bool,
    /// True while the window is hidden in the notification area (R3).
    hidden: bool,
    /// True once the user asked to quit: from then on a close request is not cancelled (R5).
    quitting: bool,
    /// True while the current close request has already been handled, so a stale one cannot hide
    /// the window a second time (R4b, A-CLOSE-STALE).
    close_handled: bool,
    /// A press on "Keluar", waiting for the next `logic` pass: no window command leaves `ui` (R-6).
    quit_requested: bool,
    /// Whether "run at Windows sign-in" is on, read once from the registry (R7).
    autostart: bool,
    /// The registry value the startup read and the click write share; a test points both at its own
    /// name, so the production value is never touched (R-3).
    autostart_value: String,
    /// A click on the checkbox, waiting for the next `logic` pass: the registry is never written
    /// while drawing (R-3).
    autostart_request: Option<bool>,
    /// How many recorded clicks were applied; a click that never reached `logic` is not counted
    /// (R-3).
    autostart_writes: u32,
}

impl Default for TargetHarianApp {
    fn default() -> Self {
        Self {
            store: None,
            open_failed: false,
            day_start_hour: DEFAULT_DAY_START_HOUR,
            data_day: None,
            data: None,
            templates: Vec::new(),
            prev_momentum: None,
            past: Vec::new(),
            history_day: None,
            snapshot: None,
            stats: None,
            failure: None,
            notice: None,
            queue: Vec::new(),
            form: None,
            import: ImportState::default(),
            amounts: HashMap::new(),
            day_loads: 0,
            history_loads: 0,
            ids: IdMaker::new(0),
            tray: None,
            tray_ready: false,
            hidden: false,
            quitting: false,
            close_handled: false,
            quit_requested: false,
            autostart: false,
            autostart_value: autostart::VALUE_NAME.to_string(),
            autostart_request: None,
            autostart_writes: 0,
        }
    }
}

impl eframe::App for TargetHarianApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // The clock is read once: the local wall clock dates the Hari, the same instant as Unix
        // milliseconds stamps the ids (PLAN R-3).
        let now = Local::now();
        self.refresh(now.naive_local(), unix_millis(now));
        // The window's own lifecycle is decided here, never in the message handler (R2a, R3, R4).
        self.handle_window(ctx);
        ctx.request_repaint_after(self.repaint_after());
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

    /// The statistics block of the last published board, for drawing and for the headless test.
    pub fn stats(&self) -> Option<&stats::StatsStrip> {
        self.stats.as_ref()
    }

    /// The failure of the last pass, if it left the board without data.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    /// The verdict of the last click, if it was refused.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    /// The Hari the cached rows belong to, once a pass has loaded one.
    pub fn data_day(&self) -> Option<NaiveDate> {
        self.data_day
    }

    /// The stored templates, in the order the edit list draws them.
    pub fn templates(&self) -> &[TemplateRecord] {
        &self.templates
    }

    /// The open form, if any.
    pub fn form(&self) -> Option<&TaskForm> {
        self.form.as_ref()
    }

    /// The open form, for a headless test that fills it in.
    pub fn form_mut(&mut self) -> Option<&mut TaskForm> {
        self.form.as_mut()
    }

    /// The CSV import section's cached state.
    pub fn import(&self) -> &ImportState {
        &self.import
    }

    /// Records a dropped file, exactly as a drop on the window does while drawing.
    pub fn queue_dropped_file(&mut self, path: PathBuf) {
        self.import.dropped_file(path);
    }

    /// Presses "Simpan" in the import section, exactly as the button does.
    pub fn request_import_save(&mut self) {
        self.import.request_save();
    }

    /// Presses "Pratinjau" in the import section, exactly as the button does.
    pub fn request_import_preview(&mut self) {
        self.import.request_preview();
    }

    /// How many times one Hari was read from SQLite since the window opened.
    pub fn day_loads(&self) -> u32 {
        self.day_loads
    }

    /// How many times the past Haris were scored for yesterday's momentum.
    pub fn history_loads(&self) -> u32 {
        self.history_loads
    }

    /// One-time startup: install the notification-area icon and read the autostart state.
    ///
    /// The registry is read once here, never per frame, and a failure is one Indonesian sentence
    /// instead of a stopped app (R2c, R7).
    pub fn start(&mut self, ctx: &egui::Context) {
        match tray::install(ctx) {
            Ok(tray) => {
                self.tray = Some(tray);
                self.tray_ready = true;
            }
            Err(message) => self.notice = Some(message),
        }
        self.read_autostart();
    }

    /// Reads "run at Windows sign-in" from the registry, for `start` and for the headless test.
    ///
    /// It is one read per startup, at `autostart_value`, and a failure stays one Indonesian sentence
    /// instead of a stopped app (R7, R-3).
    pub fn read_autostart(&mut self) {
        match autostart::is_enabled(&self.autostart_value) {
            Ok(enabled) => self.autostart = enabled,
            Err(message) => {
                if self.notice.is_none() {
                    self.notice = Some(message);
                }
            }
        }
    }

    /// Points the startup read and the click write at `name`; a test uses its own value (R-3).
    pub fn set_autostart_value(&mut self, name: &str) {
        self.autostart_value = name.to_string();
    }

    /// Records the checkbox's intent; the next `logic` pass writes it (R-3).
    pub fn request_autostart(&mut self, enabled: bool) {
        self.autostart_request = Some(enabled);
    }

    /// Whether the checkbox shows "run at Windows sign-in" (R7).
    pub fn is_autostart(&self) -> bool {
        self.autostart
    }

    /// How many recorded clicks were applied; only one that reached `logic` counts (R-3).
    pub fn autostart_writes(&self) -> u32 {
        self.autostart_writes
    }

    /// Marks the icon as installed for the headless test, which has no shell to install one in.
    pub fn set_tray_ready(&mut self, ready: bool) {
        self.tray_ready = ready;
    }

    /// True once the user asked to quit; the headless test reads it after a close pass.
    pub fn is_quitting(&self) -> bool {
        self.quitting
    }

    /// True while the window is hidden in the notification area.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// Records a press on "Keluar"; the next `logic` pass marks the app as leaving (R-6).
    ///
    /// It only stores the intent, so a frame never sends a window command (R5, R-6).
    pub fn request_quit(&mut self) {
        self.quit_requested = true;
    }

    /// Applies a recorded press on "Keluar": from here on a close request is not cancelled (R5).
    ///
    /// Only `logic` reaches here, and only after the press, so `Close` is never sent while drawing
    /// (R6) and the `quitting` guard covers the same pass as the press (R-6c).
    fn apply_quit_request(&mut self, ctx: &egui::Context) {
        if !self.quit_requested {
            return;
        }
        self.quit_requested = false;
        self.quitting = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Applies a recorded click: turns the registry value on or off once (R7, R-3).
    ///
    /// Only this method writes the registry, and only `logic` calls it, so no frame ever waits for
    /// one registry call and the checkbox keeps what the registry holds. A failed write leaves one
    /// Indonesian sentence and puts the checkbox back on the registry's real content.
    fn apply_autostart_request(&mut self) {
        let Some(enabled) = self.autostart_request.take() else {
            return;
        };
        let result = if enabled {
            match std::env::current_exe() {
                Ok(exe) => autostart::set_enabled(&self.autostart_value, &exe),
                Err(error) => Err(format!("lokasi aplikasi tidak diketahui: {error}")),
            }
        } else {
            autostart::disable(&self.autostart_value)
        };
        self.autostart_writes += 1;
        match result {
            Ok(()) => self.autostart = enabled,
            Err(message) => {
                self.notice = Some(message);
                // The checkbox goes back to what the registry actually holds, not to the click.
                self.autostart = autostart::is_enabled(&self.autostart_value).unwrap_or(false);
            }
        }
    }

    /// The window's own lifecycle: a tray click brings it back, a close hides it, a quit ends it.
    ///
    /// The wake flag is cleared here and nowhere else, so one click is one bring-back (R4). A close
    /// request is answered once: a stale request that survives into the next pass cannot hide the
    /// window that was just shown (R4b, A-CLOSE-STALE).
    fn handle_window(&mut self, ctx: &egui::Context) {
        // A pressed "Keluar" is applied first, so the same pass already sees `quitting` set and
        // never cancels the close it just asked for (R-6c).
        self.apply_quit_request(ctx);

        if tray::take_wake() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.hidden = false;
        }

        let close_requested = ctx.input(|input| input.viewport().close_requested());
        if !close_requested {
            self.close_handled = false;
            return;
        }
        if self.quitting || self.close_handled {
            return;
        }
        self.close_handled = true;
        // Without an icon there is no way back to a hidden window, so the close stands (R2c).
        if !self.tray_ready {
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        self.hidden = true;
    }

    /// The gap to the next repaint: one second while a duration timer runs.
    ///
    /// Outside a running timer the board is refreshed at [`REPAINT_AFTER`], because "telat" and
    /// E(t) still have to move.
    pub fn repaint_after(&self) -> Duration {
        let running = self
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.cards.iter().any(|card| card.timer_running))
            .unwrap_or(false);
        if running {
            TIMER_REPAINT_AFTER
        } else {
            REPAINT_AFTER
        }
    }

    /// Queues one action, exactly as a card control does when it is clicked.
    pub fn queue_action(&mut self, action: Action) {
        self.queue.push(action);
    }

    /// Applies what one draw pass collected: a click joins the queue, a sentence becomes the notice.
    ///
    /// `ui` hands the board's intents to this method; the headless test hands it the same
    /// `Intent::Message` the amount box produces, so the life of a sentence born while drawing is
    /// checked without a window (R-7).
    pub fn apply_intents(&mut self, intents: Vec<board::Intent>) {
        for intent in intents {
            match intent {
                board::Intent::Action(action) => self.queue.push(action),
                board::Intent::Message(message) => self.notice = Some(message),
            }
        }
    }

    /// Opens an empty form for a new task.
    pub fn begin_new_task(&mut self) {
        self.form = Some(TaskForm::new_task());
    }

    /// Opens the form on a stored template; false when the id is not in the list.
    pub fn begin_edit_task(&mut self, id: TaskId) -> bool {
        match self.templates.iter().find(|template| template.id == id) {
            Some(record) => {
                self.form = Some(TaskForm::from_record(record));
                true
            }
            None => false,
        }
    }

    /// Asks `logic` to validate and save the open form; false when no form is open.
    pub fn request_save(&mut self) -> bool {
        match self.form.as_mut() {
            Some(form) => {
                form.save_requested = true;
                true
            }
            None => false,
        }
    }

    /// One pass with an injected clock, for the headless tests. `logic` passes the real clock.
    pub fn pass_at(&mut self, now: NaiveDateTime, now_millis: u64) {
        self.refresh(now, now_millis);
    }

    /// One pass over the data: save an open form, open the file if needed, load the Hari when it
    /// changes, process queued clicks, then recompute the snapshot from the cached rows.
    ///
    /// `now` is the local wall clock used for the Hari, for new events, and for `snapshot`;
    /// `now_millis` is the same instant as Unix milliseconds, so a new id carries a real Unix
    /// timestamp.
    fn refresh(&mut self, now: NaiveDateTime, now_millis: u64) {
        // The id clock moves to this pass's instant before any id is made: a Hari materialised
        // after midnight carries the time it was written, not the time the window opened (R-4).
        // `notice` is deliberately left alone here: `draw` takes it after showing it once (R-7).
        self.ids.advance_to(now_millis);
        // A clicked checkbox is written here and nowhere else, before any store call, so the write
        // happens even while the database cannot be opened (R-3).
        self.apply_autostart_request();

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

        // A form save is the only write that is not an event. It runs before the day is read, so a
        // new task can show up in this same pass.
        let mut reload = apply_import(store, &mut self.import, &mut self.ids);
        let mut close_form = false;
        if let Some(active) = self.form.as_mut() {
            if active.save_requested {
                active.save_requested = false;
                match save_form(store, &mut self.ids, active) {
                    Ok(()) => {
                        reload = true;
                        close_form = true;
                    }
                    Err(message) => active.error = Some(message),
                }
            }
        }
        if close_form {
            self.form = None;
        }

        // The cached Hari is read (and materialised) when the Hari changes or after a write.
        let day_changed = self.data_day != Some(day);
        if day_changed || reload {
            match load_day(store, day, &mut self.ids) {
                Ok((data, templates)) => {
                    self.data = Some(data);
                    self.templates = templates;
                    self.data_day = Some(day);
                    self.day_loads += 1;
                }
                Err(message) => {
                    self.failure = Some(message);
                    return;
                }
            }
        }

        // Yesterday's momentum and every past Hari's score come from one history pass, run only
        // when the cached Hari changes: no past Hari can move while the same Hari stays cached, so
        // a write on this Hari does not need it again (R4). `history_day` moves only on success, so
        // a failed read leaves the old cache behind and the next pass tries again instead of
        // showing it as this Hari's (R-1).
        if self.history_day != Some(day) {
            match past_history(store, day, self.day_start_hour) {
                Ok(past) => {
                    self.prev_momentum = past.momentum;
                    self.past = past.days;
                    self.history_day = Some(day);
                    self.history_loads += 1;
                }
                Err(message) => {
                    self.failure = Some(message);
                    return;
                }
            }
        }

        // One queued click becomes one event, appended one after another. A refused action writes
        // nothing and leaves one Indonesian sentence on screen (R3).
        let mut wrote = false;
        if !self.queue.is_empty() {
            let queued = std::mem::take(&mut self.queue);
            if let Some(data) = self.data.as_mut() {
                for action in queued {
                    let id = self.ids.next_event();
                    match record_action(&data.tasks, &data.events, action, now, id) {
                        Ok(event) => match store.append_event(&event) {
                            Ok(()) => {
                                data.events.push(stored_event(event));
                                wrote = true;
                            }
                            Err(error) => {
                                self.notice = Some(format!("aksi tidak tersimpan: {error}"));
                            }
                        },
                        Err(error) => self.notice = Some(error.to_string()),
                    }
                }
            }
        }
        if wrote {
            // The cache is refreshed once, not once per click, and the snapshot below is computed
            // from it (R5).
            match store.day_data(day) {
                Ok(data) => {
                    self.data = Some(data);
                    self.day_loads += 1;
                }
                Err(error) => {
                    self.failure = Some(read_message(error));
                    return;
                }
            }
        }

        // Recomputed from the cached rows: no SQLite read per frame (R8). Yesterday's momentum is
        // the value the history pass cached, not a new read (R4).
        self.publish_board(day, now);
    }

    /// Recomputes the cached board for `day`; publishes nothing while the history is another Hari's.
    ///
    /// The cached rows always belong to `day` once a pass reaches here (every read error returns
    /// first), so this guard covers the other half: after a failed history read `history_day` is
    /// still an earlier Hari, and the board keeps its previous value with `failure` on screen until
    /// one read for `day` succeeds (PLAN M4.1 R-1).
    fn publish_board(&mut self, day: NaiveDate, now: NaiveDateTime) {
        if self.history_day != Some(day) {
            return;
        }
        let Some(data) = &self.data else {
            return;
        };
        let scored = snapshot(&data.tasks, &data.events, self.prev_momentum, now);
        // The running Hari's own numbers, from the same cached rows: one `day_score` and one
        // per-category sweep, counted here and never while drawing (R5). A Hari without tasks has
        // no day score, so it stays a dash in the window and its category block is skipped (R7).
        let today = if data.tasks.is_empty() {
            None
        } else {
            Some(day_score(day, &data.tasks, &data.events, now))
        };
        let mut recorded = self.past.clone();
        if let Some(today) = today {
            recorded.push(today);
        }
        let week = last_seven(day, &recorded);
        let categories = category_scores(&data.tasks, &data.events, now);
        let strip = stats::build(&categories, &week, today.as_ref(), &recorded);

        self.snapshot = Some(scored);
        self.stats = Some(strip);
        self.failure = None;
    }

    /// The window's own controls: the autostart checkbox and the quit button (R5, R7).
    ///
    /// They are drawn before the failure banner, so a pass without a board still leaves a way out.
    fn window_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let mut enabled = self.autostart;
            let checkbox = ui
                .checkbox(&mut enabled, "Jalankan saat Windows menyala")
                .on_hover_text(
                "Daftarkan aplikasi ini di HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
            );
            if checkbox.changed() {
                // Only the intent: the registry is written by the next `logic` pass (R-3).
                self.request_autostart(enabled);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button("Keluar")
                    .on_hover_text("Hentikan aplikasi dan lepas ikon tray")
                    .clicked()
                {
                    // Only the intent: `logic` marks the app as leaving and closes on the next
                    // pass, so no window command leaves this draw (R-6).
                    self.request_quit();
                }
            });
        });
    }

    fn draw(&mut self, ui: &mut egui::Ui) {
        self.window_bar(ui);
        if let Some(message) = &self.failure {
            let tint = ui.visuals().error_fg_color;
            ui.horizontal(|ui| {
                ui.add(Icon::Error.image(tint, crate::icons::INLINE_SIZE));
                ui.label(egui::RichText::new(message).color(tint));
            });
            return;
        }
        // Drawn once, then taken: a sentence born while drawing (the amount box) or by this pass's
        // `logic` gets one frame on screen instead of being cleared before it is ever seen (R-7).
        if let Some(message) = self.notice.take() {
            let tint = ui.visuals().warn_fg_color;
            ui.horizontal(|ui| {
                ui.add(Icon::Error.image(tint, crate::icons::INLINE_SIZE));
                ui.label(egui::RichText::new(message).color(tint));
            });
        }

        if let Some(command) = form::schedule_panel(ui, &self.templates) {
            match command {
                form::ScheduleCommand::NewTask => self.begin_new_task(),
                form::ScheduleCommand::EditTask(id) => {
                    self.begin_edit_task(id);
                }
            }
        }

        import_screen::panel(ui, &mut self.import);

        if self.form.is_some() {
            let mut cancel = false;
            if let Some(active) = self.form.as_mut() {
                match form::draw_form(ui, active) {
                    form::FormCommand::None => {}
                    form::FormCommand::Save => active.save_requested = true,
                    form::FormCommand::Cancel => cancel = true,
                }
            }
            if cancel {
                self.form = None;
            }
        }

        let mut intents = Vec::new();
        match &self.snapshot {
            Some(snapshot) => {
                // The strip sits directly above the board, so a Hari without tasks shows both
                // the meters and the empty board sentence (R7).
                hud::draw(ui, snapshot);
                board::draw(ui, snapshot, &mut self.amounts, &mut intents);
                // The statistics block sits under the board, so it stays visible when the board is
                // just the empty sentence (PLAN M4.2 R7).
                if let Some(strip) = &self.stats {
                    stats::draw(ui, strip);
                }
            }
            None => {
                let tint = ui.visuals().weak_text_color();
                ui.label(egui::RichText::new(board::EMPTY_BOARD).color(tint));
            }
        }
        self.apply_intents(intents);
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
    let Some(text) = store.get_setting("day_start_hour").map_err(read_message)? else {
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
fn load_day(
    store: &Store,
    day: NaiveDate,
    ids: &mut IdMaker,
) -> Result<(DayData, Vec<TemplateRecord>), String> {
    let templates = materialize_day(store, day, ids)?;
    let data = store.day_data(day).map_err(read_message)?;
    Ok((data, templates))
}

/// What one history pass yields: the momentum of the last past Hari that had tasks, and one score
/// per past Hari for the statistics block (PLAN M4.2 R4).
struct PastHistory {
    momentum: Option<f32>,
    days: Vec<DayScore>,
}

/// Scores every past Hari that recorded a task, oldest first, and returns them with the momentum of
/// the last one; `None` when no earlier Hari has a score.
///
/// Each past Hari is read once and scored once at its own end, and each momentum feeds the next Hari
/// (PLAN M4.1 R5, A-HISTORY): a Hari without day tasks never appears here, so it cannot change M.
/// The single `snapshot` of a Hari serves both the momentum chain and that Hari's `DayScore`, so no
/// Hari is read or scored twice (PLAN M4.2 R4). Everything is a read: the caller writes no row while
/// looking at the history (R8).
fn past_history(store: &Store, day: NaiveDate, day_start_hour: u32) -> Result<PastHistory, String> {
    let mut momentum: Option<f32> = None;
    let mut days: Vec<DayScore> = Vec::new();
    for past in store.days_with_tasks().map_err(read_message)? {
        if past >= day {
            continue;
        }
        let data = store.day_data(past).map_err(read_message)?;
        let end = day_end(past, day_start_hour);
        let scored = snapshot(&data.tasks, &data.events, momentum, end);
        momentum = Some(scored.momentum);
        days.push(DayScore {
            day: past,
            score: scored.score,
            focus_minutes: focus_minutes(&data.events, end),
        });
    }
    Ok(PastHistory { momentum, days })
}

/// The last representable instant of one Hari: the next Hari's start minus one second.
///
/// A past Hari is scored at its own end, so a timer that was left running back then counts only
/// its own minutes instead of growing until today (A-DAY-END).
fn day_end(day: NaiveDate, day_start_hour: u32) -> NaiveDateTime {
    let next = day.succ_opt().unwrap_or(day);
    let start = next.and_time(NaiveTime::MIN) + TimeDelta::hours(day_start_hour as i64);
    start - TimeDelta::seconds(1)
}

/// Writes one `task_harian` row per template that applies to `day`, then returns the templates.
fn materialize_day(
    store: &Store,
    day: NaiveDate,
    ids: &mut IdMaker,
) -> Result<Vec<TemplateRecord>, String> {
    let templates = store.templates().map_err(read_message)?;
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
        .map_err(write_message)?;
    Ok(templates)
}

/// Validates the open form and writes one `template`: an insert when it adds, an update when it
/// edits. A recorded Hari is never touched (R8, A-EDIT-FUTURE).
fn save_form(store: &Store, ids: &mut IdMaker, form: &mut TaskForm) -> Result<(), String> {
    let input = form::validate(form)?;
    let record = TemplateRecord {
        id: form.editing.unwrap_or_else(|| ids.next()),
        title: input.title,
        category: input.category,
        kind: input.kind,
        target: input.target,
        unit: input.unit,
        due_time: input.due_time,
        weight: input.weight,
        days: input.days.to_string(),
    };
    match form.editing {
        Some(_) => store.update_template(&record).map_err(write_message)?,
        None => store.insert_template(&record).map_err(write_message)?,
    }
    Ok(())
}

/// One import step for this pass: preview the requested file, or save the cached preview.
///
/// Every file read and every `store` call on the import path lives here, never in `draw` (R2).
/// Returns true when a `template` was written, so the caller reads the Hari again and a new card
/// appears without reopening the window (R7).
fn apply_import(store: &Store, state: &mut ImportState, ids: &mut IdMaker) -> bool {
    if state.take_cancel_request() {
        state.clear_preview();
    }

    // A dropped file is previewed at once; the optional path box asks for the same with a press.
    if let Some(path) = state.take_dropped() {
        show_preview(store, state, path);
    } else if state.take_preview_request() {
        let typed = state.typed_path();
        if typed.is_empty() {
            state.fail(import_screen::EMPTY_PATH);
        } else {
            show_preview(store, state, PathBuf::from(typed));
        }
    }

    if !state.take_save_request() {
        return false;
    }
    let Some(preview) = state.preview.as_ref() else {
        state.fail(import_screen::NO_PREVIEW);
        return false;
    };
    if preview.rows.is_empty() {
        // The first rejection keeps its physical line instead of a generic sentence (R-3).
        let message = match preview.errors.first() {
            Some(error) => error.to_string(),
            None => import_screen::NO_VALID_ROW.to_string(),
        };
        state.fail(message);
        return false;
    }
    let rows: Vec<ImportRow> = preview
        .rows
        .iter()
        .map(|stored| stored.row.clone())
        .collect();
    let errors = preview.errors.clone();
    let outcome = ImportOutcome { rows, errors };
    // One caller-made id per valid row, in file order; duplicates are decided by `store` (R4).
    let new_ids: Vec<TaskId> = (0..outcome.rows.len()).map(|_| ids.next()).collect();
    match store.import_templates(&outcome, &new_ids) {
        Ok(report) => {
            state.succeed(import_screen::save_sentence(&report));
            // The markers follow the file: a second save of the same text finds every row stored.
            if let Ok(preview) = store.preview_import(&outcome) {
                state.preview = Some(preview);
            }
            report.written > 0
        }
        Err(error) => {
            state.fail(write_message(error));
            false
        }
    }
}

/// Reads one file and caches its preview; a file with no valid row keeps its reasons on screen.
fn show_preview(store: &Store, state: &mut ImportState, path: PathBuf) {
    let preview = import_screen::read_csv(&path)
        .and_then(|outcome| store.preview_import(&outcome).map_err(read_message));
    match preview {
        Ok(preview) => {
            match import_screen::no_rows_sentence(&preview) {
                Some(sentence) => state.fail(sentence),
                None => {
                    state.error = None;
                    state.result = None;
                }
            }
            state.source = Some(path);
            state.preview = Some(preview);
        }
        Err(message) => {
            state.clear_preview();
            state.fail(message);
        }
    }
}

fn read_message(error: StoreError) -> String {
    format!("data tidak dapat dibaca: {error}")
}

fn write_message(error: StoreError) -> String {
    format!("data tidak tersimpan: {error}")
}

/// The event exactly as `Store::append_event` writes it: whole seconds, no fraction.
///
/// Keeping the cached copy identical to the stored row means the following actions in the same
/// pass read the same log the next pass would read back (P-TZ-A).
fn stored_event(mut event: Event) -> Event {
    event.at = event.at.with_nanosecond(0).unwrap_or(event.at);
    event
}

/// Local id source: the caller's millisecond clock plus a counter inside that millisecond.
///
/// `core` masks the counter to 12 bits, so an overflow advances the millisecond instead of reusing
/// a value. `TaskId` and `EventId` come from the same clock (PLAN R4).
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
        let (millis, counter) = self.take();
        TaskId::new(millis, counter)
    }

    fn next_event(&mut self) -> EventId {
        let (millis, counter) = self.take();
        EventId::new(millis, counter)
    }

    /// One unused `(millisecond, counter)` pair, advancing the millisecond when it is spent.
    fn take(&mut self) -> (u64, u128) {
        if self.counter >= IDS_PER_MILLIS {
            self.millis = self.millis.saturating_add(1);
            self.counter = 0;
        }
        let pair = (self.millis, self.counter);
        self.counter += 1;
        pair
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

    /// R-1: the board is published only while the cached momentum belongs to the same Hari. A pass
    /// whose history read failed leaves `history_day` on the earlier Hari, so the last board and the
    /// failure sentence stay instead of another Hari's momentum being shown. The read cannot be made
    /// to fail through `Store`'s API (no call writes a Hari that cannot be parsed), so the guard in
    /// `publish_board` is checked directly.
    #[test]
    fn a_stale_history_publishes_no_board() {
        let today = noon(2026, 12, 29).date();
        let yesterday = noon(2026, 12, 28).date();
        let mut app = TargetHarianApp {
            data: Some(DayData {
                tasks: Vec::new(),
                events: Vec::new(),
            }),
            data_day: Some(today),
            prev_momentum: Some(80.0),
            history_day: Some(yesterday),
            failure: Some("data tidak dapat dibaca: Hari lampau".to_string()),
            ..TargetHarianApp::default()
        };

        app.publish_board(today, noon(2026, 12, 29));
        assert!(
            app.snapshot.is_none(),
            "a board was published from another Hari's momentum"
        );
        assert_eq!(
            app.failure.as_deref(),
            Some("data tidak dapat dibaca: Hari lampau"),
            "the banner was dropped while the history read had not succeeded"
        );

        // The same pass with today's history publishes the board and lifts the banner.
        app.history_day = Some(today);
        app.publish_board(today, noon(2026, 12, 29));
        let published = app.snapshot.as_ref().expect("today's history is cached");
        assert_eq!(published.prev_momentum, Some(80.0));
        assert!(
            app.failure.is_none(),
            "the banner outlived a successful history read"
        );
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
