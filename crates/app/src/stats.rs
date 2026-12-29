//! The statistics block below the board: the running Hari's categories, the last seven Haris,
//! active days, focus minutes, and the personal record.
//!
//! Every line is a pure function of the cached numbers, so the block is checked without a window;
//! `draw` paints only what `logic` built and nothing here reads the store or a clock (PLAN M4.2 R5,
//! R6, R7).

use chrono::{Datelike, NaiveDate, Weekday};
use core::{active_days, records, CategoryScore, DayScore, Records, WeekEntry};
use eframe::egui;

/// Heading of the per-category summary of the running Hari.
pub const CATEGORY_TITLE: &str = "Kategori hari ini";
/// Heading of the seven-day window.
pub const WEEK_TITLE: &str = "7 hari terakhir";
/// Label of the group whose tasks carry no category.
pub const NO_CATEGORY: &str = "Tanpa kategori";
/// Shown while no Hari has a recorded task.
pub const NO_RECORD: &str = "Rekor · belum ada";
/// Marker of a Hari of the window that has no recorded task.
pub const NO_SCORE: &str = "—";

/// Everything the statistics block draws, built once per `logic` pass (R5).
#[derive(Debug, Clone, PartialEq)]
pub struct StatsStrip {
    /// `Fisik · 100%` lines, highest score first; empty when the Hari has no task.
    pub categories: Vec<String>,
    /// The seven `Rab 23 · 80%` / `Rab 23 · —` lines, oldest first.
    pub week: Vec<String>,
    /// `Hari aktif · 2 dari 7`.
    pub active: String,
    /// `Menit fokus hari ini · 20`.
    pub focus: String,
    /// `Rekor · skor 80 · fokus 360 menit`.
    pub record: String,
}

/// Builds the block from the cached numbers: the running Hari's categories and focus minutes, the
/// seven-day window, and the record over every recorded Hari.
pub fn build(
    categories: &[CategoryScore],
    week: &[WeekEntry],
    today: Option<&DayScore>,
    recorded: &[DayScore],
) -> StatsStrip {
    StatsStrip {
        categories: categories.iter().map(category_line).collect(),
        week: week.iter().map(week_line).collect(),
        active: active_line(week),
        focus: focus_line(today),
        record: record_line(&records(recorded)),
    }
}

/// A value as the Blueprint prints it: a whole number, and never `-0` (the HUD's rule, A-BULAT).
///
/// `hud::whole` is the same rule; it stays private to the strip it belongs to.
fn whole(value: f32) -> i64 {
    value.round() as i64
}

/// `Fisik · 100%`, or `Tanpa kategori · 0%` when the group's tasks carry no category.
pub fn category_line(score: &CategoryScore) -> String {
    let name = score.category.trim();
    let label = if name.is_empty() { NO_CATEGORY } else { name };
    format!("{label} · {}%", whole(score.score))
}

/// `Sen`, `Sel`, ... of one Hari of the window (A-LABEL).
pub fn weekday_short(day: NaiveDate) -> &'static str {
    match day.weekday() {
        Weekday::Mon => "Sen",
        Weekday::Tue => "Sel",
        Weekday::Wed => "Rab",
        Weekday::Thu => "Kam",
        Weekday::Fri => "Jum",
        Weekday::Sat => "Sab",
        Weekday::Sun => "Min",
    }
}

/// `Rab 23 · 80%`, or `Rab 23 · —` when the Hari has no recorded task.
pub fn week_line(entry: &WeekEntry) -> String {
    let name = weekday_short(entry.day);
    let date = entry.day.day();
    match entry.score {
        Some(score) => format!("{name} {date} · {}%", whole(score)),
        None => format!("{name} {date} · {NO_SCORE}"),
    }
}

/// `Hari aktif · 2 dari 7` (A-AKTIF).
pub fn active_line(week: &[WeekEntry]) -> String {
    format!("Hari aktif · {} dari 7", active_days(week))
}

/// `Menit fokus hari ini · 20`; a Hari without tasks has no timer segment to count (A-FOKUS).
pub fn focus_line(today: Option<&DayScore>) -> String {
    let minutes = today.map_or(0.0, |scored| scored.focus_minutes);
    format!("Menit fokus hari ini · {}", whole(minutes))
}

/// `Rekor · skor 80 · fokus 360 menit`, or `Rekor · belum ada` before the first recorded Hari.
pub fn record_line(best: &Records) -> String {
    match (best.score, best.focus_minutes) {
        (Some(score), Some(focus)) => {
            format!(
                "Rekor · skor {} · fokus {} menit",
                whole(score),
                whole(focus)
            )
        }
        _ => NO_RECORD.to_string(),
    }
}

/// Draws the block under the board: the category summary (skipped when there is no task), then the
/// seven-day window, active days, focus minutes, and the record (R7).
pub fn draw(ui: &mut egui::Ui, strip: &StatsStrip) {
    if !strip.categories.is_empty() {
        ui.add_space(6.0);
        ui.heading(CATEGORY_TITLE);
        for line in &strip.categories {
            ui.label(line.as_str());
        }
    }
    ui.add_space(6.0);
    ui.heading(WEEK_TITLE);
    for line in &strip.week {
        ui.label(line.as_str());
    }
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(strip.active.as_str());
        ui.separator();
        ui.label(strip.focus.as_str());
        ui.separator();
        ui.label(strip.record.as_str());
    });
}
