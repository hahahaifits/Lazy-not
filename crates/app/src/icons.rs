//! The vendored Solar Linear icons, in one place.
//!
//! Every path lives here so a new icon is one entry; `docs/ICONS.md` is the procedure. The icons
//! are monochrome (`currentColor`) and are always tinted with the text colour, never a hex value.

use core::{CardStatus, TaskKind};
use eframe::egui;

/// Inline icon size for a card line, per `docs/ICONS.md`.
pub const INLINE_SIZE: f32 = 16.0;
/// Card action buttons, per `docs/ICONS.md`.
pub const ACTION_SIZE: f32 = 20.0;
/// Column headers and section titles.
pub const HEADER_SIZE: f32 = 20.0;

/// One icon of the vendored set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    /// Column "Belum".
    Todo,
    /// Column "Jalan".
    Running,
    /// Column "Selesai".
    Done,
    /// A `Check` task.
    Check,
    /// A `Count` task.
    Count,
    /// A `Duration` task.
    Duration,
    /// The "telat" marker of a card.
    Late,
    /// A failure message.
    Error,
    /// A button that adds an amount.
    Add,
    /// A button that pauses a running timer.
    Pause,
    /// A button that cancels the last action.
    Undo,
    /// The CSV import section.
    Import,
}

impl Icon {
    /// Every icon this crate embeds, in the order of `assets/icons/solar/`.
    pub const ALL: [Icon; 12] = [
        Icon::Todo,
        Icon::Running,
        Icon::Done,
        Icon::Check,
        Icon::Count,
        Icon::Duration,
        Icon::Late,
        Icon::Error,
        Icon::Add,
        Icon::Pause,
        Icon::Undo,
        Icon::Import,
    ];

    /// The vendored file name, relative to `assets/icons/solar/`.
    pub fn file_name(self) -> &'static str {
        match self {
            Icon::Todo => "circle-dot-linear.svg",
            Icon::Running => "play-circle-linear.svg",
            Icon::Done => "check-circle-linear.svg",
            Icon::Check => "check-circle-linear.svg",
            Icon::Count => "checklist-linear.svg",
            Icon::Duration => "stopwatch-linear.svg",
            Icon::Late => "alarm-linear.svg",
            Icon::Error => "danger-circle-linear.svg",
            Icon::Add => "add-linear.svg",
            Icon::Pause => "pause-linear.svg",
            Icon::Undo => "undo-left-linear.svg",
            Icon::Import => "import-linear.svg",
        }
    }

    /// The embedded source. `include_image!` keeps the SVG bytes inside the binary, so no file is
    /// read at run time.
    pub fn source(self) -> egui::ImageSource<'static> {
        match self {
            Icon::Todo => egui::include_image!("../../../assets/icons/solar/circle-dot-linear.svg"),
            Icon::Running => {
                egui::include_image!("../../../assets/icons/solar/play-circle-linear.svg")
            }
            Icon::Done | Icon::Check => {
                egui::include_image!("../../../assets/icons/solar/check-circle-linear.svg")
            }
            Icon::Count => egui::include_image!("../../../assets/icons/solar/checklist-linear.svg"),
            Icon::Duration => {
                egui::include_image!("../../../assets/icons/solar/stopwatch-linear.svg")
            }
            Icon::Late => egui::include_image!("../../../assets/icons/solar/alarm-linear.svg"),
            Icon::Error => {
                egui::include_image!("../../../assets/icons/solar/danger-circle-linear.svg")
            }
            Icon::Add => egui::include_image!("../../../assets/icons/solar/add-linear.svg"),
            Icon::Pause => egui::include_image!("../../../assets/icons/solar/pause-linear.svg"),
            Icon::Undo => egui::include_image!("../../../assets/icons/solar/undo-left-linear.svg"),
            Icon::Import => egui::include_image!("../../../assets/icons/solar/import-linear.svg"),
        }
    }

    /// The icon as a drawable, tinted with `tint` and sized `size` pixels.
    pub fn image(self, tint: egui::Color32, size: f32) -> egui::Image<'static> {
        egui::Image::new(self.source())
            .tint(tint)
            .fit_to_exact_size(egui::vec2(size, size))
    }

    /// The icon of a board column.
    pub fn for_status(status: CardStatus) -> Self {
        match status {
            CardStatus::Todo => Icon::Todo,
            CardStatus::Running => Icon::Running,
            CardStatus::Done => Icon::Done,
        }
    }

    /// The icon of a task type.
    pub fn for_kind(kind: TaskKind) -> Self {
        match kind {
            TaskKind::Check => Icon::Check,
            TaskKind::Count => Icon::Count,
            TaskKind::Duration => Icon::Duration,
        }
    }
}
