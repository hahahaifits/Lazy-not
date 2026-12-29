//! The CSV import section: a dropped file, a preview that writes nothing, then one save.
//!
//! Nothing here opens the database or reads a file while drawing: the panel only records the path
//! and the pressed buttons, and `TargetHarianApp::refresh` reads the file and writes templates
//! (PLAN M3.3 R2, R11). `store` appears only as two value types, never as a handle.

use std::path::{Path, PathBuf};

use core::{import_csv, Days, ImportOutcome, ImportRow, TaskKind};
use eframe::egui;
use store::{ImportPreview, ImportReport};

use crate::board;

/// Heading of the import section.
pub const SECTION_TITLE: &str = "Impor CSV";
/// One line about how a file gets in.
pub const DROP_HINT: &str = "Jatuhkan berkas .csv ke jendela ini, atau isi jalurnya.";
/// Hint inside the optional path box.
pub const PATH_HINT: &str = "jalur berkas .csv";
/// Label of the button that previews the typed path.
pub const PREVIEW_LABEL: &str = "Pratinjau";
/// Label of the button that stores the previewed rows.
pub const SAVE_LABEL: &str = "Simpan";
/// Label of the button that drops the preview without writing.
pub const CANCEL_LABEL: &str = "Batal";
/// Marker of a valid row that is not stored yet.
pub const NEW_MARKER: &str = "baru";
/// Marker of a valid row the file already holds.
pub const STORED_MARKER: &str = "sudah ada";
/// Shown when the preview button is pressed with an empty path box.
pub const EMPTY_PATH: &str = "isi jalur berkas dulu";
/// Shown when a save is waiting for a preview that does not exist.
pub const NO_PREVIEW: &str = "pratinjau dulu sebelum menyimpan";
/// Shown when the file parsed but held no valid row.
pub const NO_VALID_ROW: &str = "tidak ada baris sah di berkas";
/// The `days` column of a row that applies to every Hari.
const EVERY_DAY: &str = "setiap Hari";

/// What the import section shows and what it asked for on the last draw.
///
/// The preview is cached here: it is drawn from this state and never recomputed per frame (R11).
#[derive(Debug, Default)]
pub struct ImportState {
    /// The file the cached preview came from.
    pub source: Option<PathBuf>,
    /// The last preview; `None` until a file was read.
    pub preview: Option<ImportPreview>,
    /// The last save sentence.
    pub result: Option<String>,
    /// The last failure sentence: an unreadable file, a refused file, a failed write.
    pub error: Option<String>,
    /// The optional path box, for a window without drag and drop.
    pub path_text: String,
    /// Files the window received; `refresh` reads them.
    dropped: Vec<PathBuf>,
    /// The preview button was pressed for `path_text`.
    preview_requested: bool,
    /// The save button was pressed.
    save_requested: bool,
    /// The cancel button was pressed.
    cancel_requested: bool,
}

impl ImportState {
    /// Records one dropped file. The window calls this while drawing; reading it is a `logic` job.
    pub fn dropped_file(&mut self, path: PathBuf) {
        self.dropped.push(path);
    }

    /// The next dropped file, if any: a drop asks for a preview of that file at once.
    pub fn take_dropped(&mut self) -> Option<PathBuf> {
        self.dropped.drain(..).next()
    }

    /// True when the preview button asked for the path box to be read; clears the request.
    pub fn take_preview_request(&mut self) -> bool {
        std::mem::take(&mut self.preview_requested)
    }

    /// True when the save button was pressed; clears the request.
    pub fn take_save_request(&mut self) -> bool {
        std::mem::take(&mut self.save_requested)
    }

    /// True when the cancel button was pressed; clears the request.
    pub fn take_cancel_request(&mut self) -> bool {
        std::mem::take(&mut self.cancel_requested)
    }

    /// Sets the preview request, exactly as the Preview button does (the headless test uses it).
    pub fn request_preview(&mut self) {
        self.preview_requested = true;
    }

    /// Sets the save request, exactly as the Save button does (the headless test uses it).
    pub fn request_save(&mut self) {
        self.save_requested = true;
    }

    /// Records a failure sentence and drops any earlier success sentence (R-1).
    pub fn fail(&mut self, message: impl Into<String>) {
        self.error = Some(message.into());
        self.result = None;
    }

    /// Records a success sentence and drops any earlier failure sentence (R-1).
    pub fn succeed(&mut self, message: impl Into<String>) {
        self.result = Some(message.into());
        self.error = None;
    }

    /// The path typed into the box, trimmed.
    pub fn typed_path(&self) -> &str {
        self.path_text.trim()
    }

    /// Drops the cached preview and every sentence about it, writing nothing.
    pub fn clear_preview(&mut self) {
        self.source = None;
        self.preview = None;
        self.result = None;
        self.error = None;
    }
}

/// Reads one CSV file into an [`ImportOutcome`], or into one Indonesian sentence.
///
/// This is the seam the window and the headless test share (R6): the panel records a path and this
/// function reads it, so a test never needs a window. It writes nothing and reads no clock.
pub fn read_csv(path: &Path) -> Result<ImportOutcome, String> {
    let shown = path.display();
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("berkas {shown} tidak dapat dibuka: {error}"))?;
    if metadata.is_dir() {
        return Err(format!("{shown} adalah folder, bukan berkas CSV"));
    }
    let bytes = std::fs::read(path)
        .map_err(|error| format!("berkas {shown} tidak dapat dibaca: {error}"))?;
    if bytes.is_empty() {
        return Err(format!("berkas {shown} kosong"));
    }
    let text = String::from_utf8(bytes).map_err(|_| format!("berkas {shown} bukan teks UTF-8"))?;
    Ok(import_csv(&text))
}

/// The text of one valid import row: title, type, amount, and schedule.
pub fn row_text(row: &ImportRow) -> String {
    let mut parts = vec![row.title.clone(), board::kind_label(row.kind).to_string()];
    if let Some(amount) = amount_text(row) {
        parts.push(amount);
    }
    parts.push(schedule_text(row.days.as_ref()));
    parts.join(" · ")
}

/// The marker of one row: whether the file already holds it.
pub fn row_marker(already_stored: bool) -> &'static str {
    if already_stored {
        STORED_MARKER
    } else {
        NEW_MARKER
    }
}

/// One line above the preview list: how many rows are valid and how many were rejected.
pub fn preview_summary(preview: &ImportPreview) -> String {
    let mut sentence = format!("{} baris sah", preview.rows.len());
    if !preview.errors.is_empty() {
        sentence.push_str(&format!(", {} baris ditolak", preview.errors.len()));
    }
    sentence
}

/// The sentence of a save: rows written now and rows the file already held.
pub fn save_sentence(report: &ImportReport) -> String {
    format!(
        "{} task tersimpan, {} sudah ada",
        report.written, report.skipped
    )
}

/// The rejected-row lines the panel draws for the cached preview.
///
/// Every rejection stays visible, except that the first one is left out when no row is valid and
/// `state.error` already states it: one fact occupies one line (R-2).
pub fn rejection_lines(state: &ImportState) -> Vec<String> {
    let Some(preview) = state.preview.as_ref() else {
        return Vec::new();
    };
    let all: Vec<String> = preview.errors.iter().map(ToString::to_string).collect();
    let first_repeated = preview.rows.is_empty()
        && match (&state.error, all.first()) {
            (Some(sentence), Some(first)) => sentence.contains(first),
            _ => false,
        };
    if first_repeated {
        all.into_iter().skip(1).collect()
    } else {
        all
    }
}

/// The sentence for a file that parsed but holds no valid row: its first reason, if any.
///
/// `None` when the file has at least one valid row, so a preview that can be saved is never
/// dressed up as a failure.
pub fn no_rows_sentence(preview: &ImportPreview) -> Option<String> {
    if !preview.rows.is_empty() {
        return None;
    }
    Some(match preview.errors.first() {
        Some(error) => format!("{NO_VALID_ROW}: {error}"),
        None => NO_VALID_ROW.to_string(),
    })
}

/// The amount of a row; a Cek row has none.
fn amount_text(row: &ImportRow) -> Option<String> {
    if row.kind == TaskKind::Check {
        return None;
    }
    Some(match row.unit.as_deref() {
        Some(unit) if !unit.is_empty() => format!("{} {}", row.target, unit),
        _ => format!("target {}", row.target),
    })
}

/// The schedule of a row, with the empty schedule spelled out as "setiap Hari".
fn schedule_text(days: Option<&Days>) -> String {
    match days.map(|days| days.to_string()) {
        Some(text) if !text.is_empty() => text,
        _ => EVERY_DAY.to_string(),
    }
}

/// Draws the import section; presses and drops become requests that `logic` answers next pass.
pub fn panel(ui: &mut egui::Ui, state: &mut ImportState) {
    // A file dropped anywhere on the window is an input of this frame; the panel only keeps the
    // path, so the read and the writes happen in `logic` (R2).
    for file in ui.ctx().input(|input| input.raw.dropped_files.clone()) {
        state.dropped_file(file.path().to_path_buf());
    }

    egui::Frame::group(ui.style()).show(ui, |ui| {
        let tint = ui.visuals().text_color();
        ui.horizontal(|ui| {
            ui.add(crate::icons::Icon::Import.image(tint, crate::icons::HEADER_SIZE));
            ui.heading(SECTION_TITLE);
        });
        let weak = ui.visuals().weak_text_color();
        ui.label(egui::RichText::new(DROP_HINT).color(weak));
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.path_text)
                    .hint_text(PATH_HINT)
                    .desired_width(320.0),
            );
            if ui.button(PREVIEW_LABEL).clicked() {
                state.preview_requested = true;
            }
        });
        if let Some(source) = &state.source {
            ui.label(format!("Berkas: {}", source.display()));
        }
        if let Some(error) = &state.error {
            ui.label(egui::RichText::new(error).color(ui.visuals().error_fg_color));
        } else if let Some(result) = &state.result {
            ui.label(egui::RichText::new(result).color(ui.visuals().text_color()));
        }
        let Some(preview) = &state.preview else {
            return;
        };
        ui.label(preview_summary(preview));
        for stored in &preview.rows {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(row_marker(stored.already_stored)).color(weak));
                ui.label(row_text(&stored.row));
            });
        }
        let rejections = rejection_lines(state);
        for error in rejections {
            ui.label(egui::RichText::new(error).color(ui.visuals().error_fg_color));
        }
        ui.horizontal(|ui| {
            if ui.button(SAVE_LABEL).clicked() {
                state.save_requested = true;
            }
            if ui.button(CANCEL_LABEL).clicked() {
                state.cancel_requested = true;
            }
        });
    });
}
