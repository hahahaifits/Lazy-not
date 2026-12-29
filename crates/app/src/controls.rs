//! What one card offers as a click, decided without egui (PLAN M3.2 R6, R11).
//!
//! Every control here is one click, except the amount box of a count card: typing a number is not
//! a click, and the one "Tambah" click sends what was typed. The board draws these and nothing
//! else, so `cargo test -p app` can check the whole shape of the controls headlessly.

use core::{Action, Card, CardStatus, TaskId, TaskKind};

use crate::icons::Icon;

/// Text of the button that finishes a `Check` card.
pub const CHECK_LABEL: &str = "Selesai";
/// Text of the button that adds one page/unit to a count card.
pub const ADD_ONE_LABEL: &str = "+1";
/// Text of the button that adds five pages/units to a count card.
pub const ADD_FIVE_LABEL: &str = "+5";
/// Text of the button that adds the typed amount to a count card.
pub const ADD_AMOUNT_LABEL: &str = "Tambah";
/// Text of the button that opens a timer segment.
pub const START_LABEL: &str = "Mulai";
/// Text of the button that closes a timer segment.
pub const PAUSE_LABEL: &str = "Jeda";
/// Text of the button that cancels this card's last action.
pub const UNDO_LABEL: &str = "Undo";

/// One control of a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// Clicking this button queues the action; one click is the whole gesture.
    OneClick(Action),
    /// A number field plus one "Tambah" button; the typed amount becomes `Action::Add`.
    Amount(TaskId),
}

impl Control {
    /// The action a single click sends, or `None` for the amount box, which needs a typed number
    /// first.
    pub fn action(self) -> Option<Action> {
        match self {
            Control::OneClick(action) => Some(action),
            Control::Amount(_) => None,
        }
    }
}

/// The controls of one card, in drawing order.
///
/// A finished card shows no check, add, or start control; undo stays, because a recorded action is
/// still the last one (PLAN R6). A timer that is still open keeps its pause button even after the
/// card reached its target, otherwise the segment could never be closed.
pub fn card_controls(card: &Card) -> Vec<Control> {
    let mut controls = Vec::new();
    let done = card.status == CardStatus::Done;
    match card.kind {
        TaskKind::Check if !done => {
            controls.push(Control::OneClick(Action::Check(card.task_id)));
        }
        TaskKind::Count if !done => {
            controls.push(Control::OneClick(Action::Add(card.task_id, 1)));
            controls.push(Control::OneClick(Action::Add(card.task_id, 5)));
            controls.push(Control::Amount(card.task_id));
        }
        TaskKind::Duration if card.timer_running => {
            controls.push(Control::OneClick(Action::Pause(card.task_id)));
        }
        TaskKind::Duration if !done => {
            controls.push(Control::OneClick(Action::Start(card.task_id)));
        }
        _ => {}
    }
    controls.push(Control::OneClick(Action::Undo(card.task_id)));
    controls
}

/// The Indonesian label of one control.
pub fn control_label(control: Control) -> &'static str {
    match control {
        Control::OneClick(Action::Check(_)) => CHECK_LABEL,
        Control::OneClick(Action::Add(_, 1)) => ADD_ONE_LABEL,
        Control::OneClick(Action::Add(_, 5)) => ADD_FIVE_LABEL,
        Control::OneClick(Action::Add(_, _)) => ADD_AMOUNT_LABEL,
        Control::OneClick(Action::Start(_)) => START_LABEL,
        Control::OneClick(Action::Pause(_)) => PAUSE_LABEL,
        Control::OneClick(Action::Undo(_)) => UNDO_LABEL,
        Control::Amount(_) => ADD_AMOUNT_LABEL,
    }
}

/// The tooltip of one control, so an icon-only button would still say what it does.
pub fn control_tooltip(control: Control) -> &'static str {
    match control {
        Control::OneClick(Action::Check(_)) => "Tandai task ini selesai",
        Control::OneClick(Action::Add(_, 1)) => "Tambah 1",
        Control::OneClick(Action::Add(_, 5)) => "Tambah 5",
        Control::OneClick(Action::Add(_, _)) => "Tambah sebanyak angka yang diketik",
        Control::OneClick(Action::Start(_)) => "Mulai timer",
        Control::OneClick(Action::Pause(_)) => "Jeda timer",
        Control::OneClick(Action::Undo(_)) => "Batalkan aksi terakhir kartu ini",
        Control::Amount(_) => "Tambah sebanyak angka yang diketik",
    }
}

/// The Solar Linear icon of one control.
pub fn control_icon(control: Control) -> Icon {
    match control {
        Control::OneClick(Action::Check(_)) => Icon::Done,
        Control::OneClick(Action::Add(_, _)) | Control::Amount(_) => Icon::Add,
        Control::OneClick(Action::Start(_)) => Icon::Running,
        Control::OneClick(Action::Pause(_)) => Icon::Pause,
        Control::OneClick(Action::Undo(_)) => Icon::Undo,
    }
}

/// Turns the typed text of an amount box into `Action::Add`, or into a sentence for the window.
///
/// The message matches `core`'s own wording for zero, so a user sees one rule, not two.
pub fn add_amount_action(task_id: TaskId, text: &str) -> Result<Action, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("isi angka dulu".to_string());
    }
    let amount: u32 = text
        .parse()
        .map_err(|_| format!("jumlah bukan angka: `{text}`"))?;
    if amount == 0 {
        return Err("jumlah harus minimal 1".to_string());
    }
    Ok(Action::Add(task_id, amount))
}
