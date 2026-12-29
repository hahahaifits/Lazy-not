//! The add/edit task form: validation first, egui second.
//!
//! Saving writes a `template` and never touches a recorded Hari (PLAN M3.2 R8). The rules are the
//! same ones the CSV import applies, so text accepted by one path is accepted by the other.

use core::{parse_days_text, Days, TaskId, TaskKind};
use eframe::egui;

use crate::board;
use store::TemplateRecord;

/// Hint under the `days` field.
pub const DAYS_HINT: &str = "kosong = setiap Hari, mis. mon;thu";
/// Hint under the `target` field: a Cek task needs no amount.
pub const TARGET_HINT: &str = "kosong untuk Cek";
/// Label of the button that saves the form.
pub const SAVE_LABEL: &str = "Simpan";
/// Label of the button that closes the form without writing.
pub const CANCEL_LABEL: &str = "Batal";
/// Label of the button that opens an empty form.
pub const NEW_TASK_LABEL: &str = "Tambah task";
/// Label of the button that opens a template in the form.
pub const EDIT_TASK_LABEL: &str = "Ubah";

/// What the schedule list asks the window to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleCommand {
    /// Open an empty form.
    NewTask,
    /// Open the form on this template.
    EditTask(TaskId),
}

/// What the form asks the window to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormCommand {
    /// Nothing was pressed.
    None,
    /// Validate and write on the next `logic` pass.
    Save,
    /// Close the form without writing.
    Cancel,
}

/// The fields of the form. All values are text: the user types them, [`validate`] reads them.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskForm {
    /// The template being edited; `None` when the form would add one.
    pub editing: Option<TaskId>,
    pub title: String,
    pub category: String,
    pub kind: TaskKind,
    pub target: String,
    pub unit: String,
    pub due_time: String,
    pub weight: String,
    pub days: String,
    /// Shown inside the form; set by [`validate`] or by a failed write.
    pub error: Option<String>,
    /// Set by the Save button; `logic` clears it after one attempt.
    pub save_requested: bool,
}

impl TaskForm {
    /// An empty form for a new task: a routine that shows up every Hari.
    pub fn new_task() -> Self {
        Self {
            editing: None,
            title: String::new(),
            category: String::new(),
            kind: TaskKind::Check,
            target: String::new(),
            unit: String::new(),
            due_time: String::new(),
            weight: "1".to_string(),
            days: String::new(),
            error: None,
            save_requested: false,
        }
    }

    /// The form filled with a stored template, ready to be edited.
    pub fn from_record(record: &TemplateRecord) -> Self {
        Self {
            editing: Some(record.id),
            title: record.title.clone(),
            category: record.category.clone(),
            kind: record.kind,
            target: if record.kind == TaskKind::Check && record.target == 0 {
                String::new()
            } else {
                record.target.to_string()
            },
            unit: record.unit.clone().unwrap_or_default(),
            due_time: record
                .due_time
                .map(|time| time.format("%H:%M").to_string())
                .unwrap_or_default(),
            weight: record.weight.to_string(),
            days: record.days.clone(),
            error: None,
            save_requested: false,
        }
    }
}

/// The typed values of the form, read and checked.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskInput {
    pub title: String,
    pub category: String,
    pub kind: TaskKind,
    pub target: u32,
    pub unit: Option<String>,
    pub due_time: Option<chrono::NaiveTime>,
    pub weight: u32,
    pub days: Days,
}

/// Reads the form into typed values, or into one Indonesian sentence.
///
/// The rules are the import's: a title is required, `weight` is at least 1 and defaults to 1,
/// `target` is at least 1 for Jumlah/Durasi, `days` must parse, and `due_time` is strict `HH:MM`.
///
/// A Cek task needs no target: an empty box there means 0, because the box is optional for that
/// kind. Text that is not a number is refused for every kind, exactly as the import refuses it, so
/// a typo never becomes a stored 0 without a sentence (R-6). A number typed into a Cek box is kept
/// as it is (R-2), so editing a stored Cek template never drops a `target` the user did not touch.
pub fn validate(form: &TaskForm) -> Result<TaskInput, String> {
    let title = form.title.trim();
    if title.is_empty() {
        return Err("`title` kosong".to_string());
    }

    let target = {
        let text = form.target.trim();
        if text.is_empty() {
            if form.kind != TaskKind::Check {
                return Err("`target` wajib diisi untuk Jumlah/Durasi".to_string());
            }
            0
        } else {
            text.parse::<u32>()
                .map_err(|_| format!("`target` bukan angka: `{text}`"))?
        }
    };
    if form.kind != TaskKind::Check && target < 1 {
        return Err("`target` minimal 1".to_string());
    }

    let weight = {
        let text = form.weight.trim();
        if text.is_empty() {
            1
        } else {
            let value: u32 = text
                .parse()
                .map_err(|_| format!("`weight` bukan angka: `{text}`"))?;
            if value < 1 {
                return Err("`weight` minimal 1".to_string());
            }
            value
        }
    };

    let days = parse_days_text(&form.days).map_err(|error| error.to_string())?;

    Ok(TaskInput {
        title: title.to_string(),
        category: form.category.trim().to_string(),
        kind: form.kind,
        target,
        unit: {
            let text = form.unit.trim();
            if text.is_empty() {
                None
            } else {
                Some(text.to_string())
            }
        },
        due_time: parse_clock(form.due_time.trim())?,
        weight,
        days,
    })
}

/// Strict `HH:MM`, exactly as the CSV import reads a due time.
fn parse_clock(text: &str) -> Result<Option<chrono::NaiveTime>, String> {
    if text.is_empty() {
        return Ok(None);
    }
    let bytes = text.as_bytes();
    let shaped = bytes.len() == 5
        && bytes[2] == b':'
        && bytes[..2].iter().all(|byte| byte.is_ascii_digit())
        && bytes[3..].iter().all(|byte| byte.is_ascii_digit());
    if !shaped {
        return Err(format!("`due_time` harus HH:MM: `{text}`"));
    }
    chrono::NaiveTime::parse_from_str(text, "%H:%M")
        .map(Some)
        .map_err(|_| format!("`due_time` tidak valid: `{text}`"))
}

/// One line about a stored template: type, amount, and schedule.
pub fn template_line(template: &TemplateRecord) -> String {
    let mut parts = vec![board::kind_label(template.kind).to_string()];
    if template.kind != TaskKind::Check {
        let unit = template.unit.as_deref().unwrap_or("");
        parts.push(if unit.is_empty() {
            format!("target {}", template.target)
        } else {
            format!("{} {}", template.target, unit)
        });
    }
    parts.push(if template.days.trim().is_empty() {
        "setiap Hari".to_string()
    } else {
        template.days.clone()
    });
    parts.join(" · ")
}

/// Draws the template list and its buttons; returns what was pressed.
pub fn schedule_panel(ui: &mut egui::Ui, templates: &[TemplateRecord]) -> Option<ScheduleCommand> {
    let mut command = None;
    egui::CollapsingHeader::new("Daftar task")
        .default_open(false)
        .show(ui, |ui| {
            if ui.button(NEW_TASK_LABEL).clicked() {
                command = Some(ScheduleCommand::NewTask);
            }
            if templates.is_empty() {
                let tint = ui.visuals().weak_text_color();
                ui.label(egui::RichText::new("Belum ada task tersimpan.").color(tint));
            }
            for template in templates {
                ui.horizontal(|ui| {
                    ui.strong(&template.title);
                    ui.label(template_line(template));
                    if ui.button(EDIT_TASK_LABEL).clicked() {
                        command = Some(ScheduleCommand::EditTask(template.id));
                    }
                });
            }
        });
    command
}

/// Draws the open form; returns what was pressed.
pub fn draw_form(ui: &mut egui::Ui, form: &mut TaskForm) -> FormCommand {
    let mut command = FormCommand::None;
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.heading(if form.editing.is_some() {
            "Ubah task"
        } else {
            "Tambah task"
        });
        egui::Grid::new("task-form")
            .num_columns(2)
            .spacing([8.0, 4.0])
            .show(ui, |ui| {
                ui.label("Judul");
                ui.add(egui::TextEdit::singleline(&mut form.title).desired_width(240.0));
                ui.end_row();

                ui.label("Kategori");
                ui.add(egui::TextEdit::singleline(&mut form.category).desired_width(240.0));
                ui.end_row();

                ui.label("Jenis");
                egui::ComboBox::from_id_salt("task-kind")
                    .selected_text(board::kind_label(form.kind))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut form.kind, TaskKind::Check, "Cek");
                        ui.selectable_value(&mut form.kind, TaskKind::Count, "Jumlah");
                        ui.selectable_value(&mut form.kind, TaskKind::Duration, "Durasi");
                    });
                ui.end_row();

                ui.label("Target");
                ui.add(
                    egui::TextEdit::singleline(&mut form.target)
                        .hint_text(TARGET_HINT)
                        .desired_width(80.0),
                );
                ui.end_row();

                ui.label("Satuan");
                ui.add(egui::TextEdit::singleline(&mut form.unit).desired_width(120.0));
                ui.end_row();

                ui.label("Tenggat");
                ui.add(
                    egui::TextEdit::singleline(&mut form.due_time)
                        .hint_text("HH:MM")
                        .desired_width(80.0),
                );
                ui.end_row();

                ui.label("Bobot");
                ui.add(egui::TextEdit::singleline(&mut form.weight).desired_width(80.0));
                ui.end_row();

                ui.label("Hari");
                ui.add(
                    egui::TextEdit::singleline(&mut form.days)
                        .hint_text(DAYS_HINT)
                        .desired_width(240.0),
                );
                ui.end_row();
            });

        if let Some(error) = &form.error {
            ui.label(egui::RichText::new(error).color(ui.visuals().error_fg_color));
        }
        ui.horizontal(|ui| {
            if ui.button(SAVE_LABEL).clicked() {
                command = FormCommand::Save;
            }
            if ui.button(CANCEL_LABEL).clicked() {
                command = FormCommand::Cancel;
            }
        });
    });
    command
}
