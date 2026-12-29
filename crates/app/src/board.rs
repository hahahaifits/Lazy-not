//! The three-column board: the grouping and the card text first, the pixels second.
//!
//! Column grouping, the text of one card, and the "telat" marker are pure functions here, so they
//! can be tested without opening a window (PLAN M3.1 R10). Since M3.2 a card also carries its
//! controls; a click only queues an [`Intent`], it never writes (PLAN M3.2 R2).

use std::collections::HashMap;

use core::{Action, Card, CardStatus, Snapshot, TaskId, TaskKind};
use eframe::egui;

use crate::controls::{self, Control};
use crate::icons::{self, Icon};

/// Heading of the column for tasks that have not started.
pub const TODO_TITLE: &str = "Belum";
/// Heading of the column for tasks in progress.
pub const RUNNING_TITLE: &str = "Jalan";
/// Heading of the column for finished tasks.
pub const DONE_TITLE: &str = "Selesai";
/// Shown instead of the columns when the Hari has no task at all.
pub const EMPTY_BOARD: &str = "Belum ada task untuk hari ini.";
/// The label of a card that is past its due time and still unfinished.
pub const LATE_LABEL: &str = "telat";

/// What one click on the board asks the window to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    /// Queue this action for the next `logic` pass.
    Action(Action),
    /// Show this Indonesian sentence instead of writing anything.
    Message(String),
}

/// The text a user typed into each amount box, kept by card id.
pub type Amounts = HashMap<TaskId, String>;

/// One column: its heading and the cards that belong to it, in `Snapshot` order.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub title: &'static str,
    pub status: CardStatus,
    pub cards: Vec<Card>,
}

/// Everything a card shows as text, computed without egui.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardText {
    pub title: String,
    pub category: String,
    /// Indonesian type label: "Cek", "Jumlah", "Durasi".
    pub kind: &'static str,
    /// `achieved/target` for Jumlah and Durasi; `None` for Cek, which has no number.
    pub amount: Option<String>,
    /// True only for an unfinished card whose due time has passed.
    pub late: bool,
}

/// The three columns, always in the order "Belum", "Jalan", "Selesai".
pub fn columns(snapshot: &Snapshot) -> Vec<Column> {
    let mut columns = vec![
        Column {
            title: TODO_TITLE,
            status: CardStatus::Todo,
            cards: Vec::new(),
        },
        Column {
            title: RUNNING_TITLE,
            status: CardStatus::Running,
            cards: Vec::new(),
        },
        Column {
            title: DONE_TITLE,
            status: CardStatus::Done,
            cards: Vec::new(),
        },
    ];
    for card in &snapshot.cards {
        // `columns` is built from the three `CardStatus` values above, so the index always exists.
        if let Some(column) = columns
            .iter_mut()
            .find(|column| column.status == card.status)
        {
            column.cards.push(card.clone());
        }
    }
    columns
}

/// The Indonesian label of a task type, as the Blueprint writes it.
pub fn kind_label(kind: TaskKind) -> &'static str {
    match kind {
        TaskKind::Check => "Cek",
        TaskKind::Count => "Jumlah",
        TaskKind::Duration => "Durasi",
    }
}

/// The text of one card.
pub fn card_text(card: &Card) -> CardText {
    CardText {
        title: card.title.clone(),
        category: card.category.clone(),
        kind: kind_label(card.kind),
        amount: match card.kind {
            TaskKind::Check => None,
            TaskKind::Count | TaskKind::Duration => {
                Some(format!("{}/{}", card.achieved, card.target))
            }
        },
        late: card.late,
    }
}

/// The second line of a card: category, Indonesian type label, and the amount when the type has
/// one. `Akademik · Jumlah · 5/10` for a count task, `Rumah · Cek` for a check task (PLAN R-1).
pub fn detail_line(text: &CardText) -> String {
    let mut parts: Vec<&str> = Vec::with_capacity(2);
    let category = text.category.trim();
    if !category.is_empty() {
        parts.push(category);
    }
    parts.push(text.kind);
    let line = parts.join(" · ");
    match &text.amount {
        Some(amount) => format!("{line} · {amount}"),
        None => line,
    }
}

/// Draws the board from a snapshot that was already computed.
///
/// Clicks are collected in `intents`; nothing here opens the database or reads a clock.
pub fn draw(
    ui: &mut egui::Ui,
    snapshot: &Snapshot,
    amounts: &mut Amounts,
    intents: &mut Vec<Intent>,
) {
    if snapshot.cards.is_empty() {
        let tint = ui.visuals().weak_text_color();
        ui.label(egui::RichText::new(EMPTY_BOARD).color(tint));
        return;
    }
    let board = columns(snapshot);
    ui.columns(board.len(), |areas| {
        for (area, column) in areas.iter_mut().zip(board.iter()) {
            draw_column(area, column, amounts, intents);
        }
    });
}

fn draw_column(
    ui: &mut egui::Ui,
    column: &Column,
    amounts: &mut Amounts,
    intents: &mut Vec<Intent>,
) {
    let tint = ui.visuals().text_color();
    ui.horizontal(|ui| {
        ui.add(Icon::for_status(column.status).image(tint, icons::HEADER_SIZE));
        ui.heading(column.title);
    });
    ui.add_space(4.0);
    for card in &column.cards {
        draw_card(ui, card, amounts, intents);
    }
}

fn draw_card(ui: &mut egui::Ui, card: &Card, amounts: &mut Amounts, intents: &mut Vec<Intent>) {
    let text = card_text(card);
    let tint = ui.visuals().text_color();
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.add(Icon::for_kind(card.kind).image(tint, icons::INLINE_SIZE))
                .on_hover_text(format!("Tipe: {}", text.kind));
            ui.strong(&text.title);
        });
        // Category, type label, and amount are drawn as text, so the card says what it is even
        // without hovering the icon (PLAN R-1).
        ui.label(detail_line(&text));
        if text.late {
            ui.horizontal(|ui| {
                ui.add(Icon::Late.image(tint, icons::INLINE_SIZE));
                ui.label(LATE_LABEL);
            });
        }
        draw_controls(ui, card, tint, amounts, intents);
    });
    ui.add_space(4.0);
}

/// Draws one card's controls: one click per action, plus the amount box of a count card.
fn draw_controls(
    ui: &mut egui::Ui,
    card: &Card,
    tint: egui::Color32,
    amounts: &mut Amounts,
    intents: &mut Vec<Intent>,
) {
    ui.horizontal_wrapped(|ui| {
        for control in controls::card_controls(card) {
            match control {
                Control::OneClick(action) => {
                    let button = egui::Button::image_and_text(
                        controls::control_icon(control).image(tint, icons::ACTION_SIZE),
                        controls::control_label(control),
                    );
                    if ui
                        .add(button)
                        .on_hover_text(controls::control_tooltip(control))
                        .clicked()
                    {
                        intents.push(Intent::Action(action));
                    }
                }
                Control::Amount(task_id) => {
                    let text = amounts.entry(task_id).or_default();
                    ui.add(
                        egui::TextEdit::singleline(text)
                            .hint_text("angka")
                            .desired_width(56.0),
                    );
                    let button = egui::Button::image_and_text(
                        Icon::Add.image(tint, icons::ACTION_SIZE),
                        controls::ADD_AMOUNT_LABEL,
                    );
                    if ui
                        .add(button)
                        .on_hover_text(controls::control_tooltip(control))
                        .clicked()
                    {
                        match controls::add_amount_action(task_id, text.as_str()) {
                            Ok(action) => intents.push(Intent::Action(action)),
                            Err(message) => intents.push(Intent::Message(message)),
                        }
                    }
                }
            }
        }
    });
}
