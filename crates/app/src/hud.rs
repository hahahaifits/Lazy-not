//! The meter strip above the board: Progres, Pace, Momentum, and Grade as text.
//!
//! Every text is a pure function of the cached [`Snapshot`], so the strip is checked without a
//! window and nothing here reads the store or a clock (PLAN M4.1 R6). Yesterday's momentum is not
//! computed here either: `Snapshot::prev_momentum` carries the value the pass was given
//! (A-PREV-FIELD). `draw` paints what these functions return and nothing else.

use core::{next_grade, Grade, Snapshot};
use eframe::egui;

/// The Indonesian letter of a grade, as the Blueprint writes it.
pub fn grade_label(grade: Grade) -> &'static str {
    match grade {
        Grade::S => "S",
        Grade::A => "A",
        Grade::B => "B",
        Grade::C => "C",
        Grade::D => "D",
    }
}

/// A meter value as the Blueprint prints it: a whole number, never a fraction and never `-0`.
///
/// `f32::round` sends `-0.4` to `-0.0`, which casts to `0`, so a tiny deficit prints as `0`.
fn whole(value: f32) -> i64 {
    value.round() as i64
}

/// `Progres hari ini · 58%`.
pub fn progress_text(snapshot: &Snapshot) -> String {
    format!("Progres hari ini · {}%", whole(snapshot.score))
}

/// `Pace · +10 di depan`, `Pace · 7 di belakang`, or `Pace · tepat di garis`.
pub fn pace_text(snapshot: &Snapshot) -> String {
    let pace = whole(snapshot.pace());
    if pace > 0 {
        format!("Pace · +{pace} di depan")
    } else if pace < 0 {
        format!("Pace · {} di belakang", -pace)
    } else {
        "Pace · tepat di garis".to_string()
    }
}

/// `Momentum · 76 (kemarin 80)`, or `Momentum · 58` when no earlier Hari has a score.
pub fn momentum_text(snapshot: &Snapshot) -> String {
    match snapshot.prev_momentum {
        Some(previous) => format!(
            "Momentum · {} (kemarin {})",
            whole(snapshot.momentum),
            whole(previous)
        ),
        None => format!("Momentum · {}", whole(snapshot.momentum)),
    }
}

/// `Grade sementara · C · B mulai dari 70`, or `Grade sementara · S` at the top band.
pub fn grade_text(snapshot: &Snapshot) -> String {
    let here = grade_label(snapshot.grade);
    match next_grade(snapshot.score) {
        Some((next, threshold)) => format!(
            "Grade sementara · {here} · {} mulai dari {}",
            grade_label(next),
            whole(threshold)
        ),
        None => format!("Grade sementara · {here}"),
    }
}

/// Draws the four meters as one strip. Called directly above the board, so both stay visible on a
/// Hari without tasks (R7).
pub fn draw(ui: &mut egui::Ui, snapshot: &Snapshot) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let texts = [
                progress_text(snapshot),
                pace_text(snapshot),
                momentum_text(snapshot),
                grade_text(snapshot),
            ];
            for (index, text) in texts.into_iter().enumerate() {
                if index > 0 {
                    ui.separator();
                }
                ui.label(text);
            }
        });
    });
    ui.add_space(4.0);
}
