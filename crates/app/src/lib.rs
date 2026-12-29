//! Board and window of Target Harian.
//!
//! The board, its card text, and the icon list are separate from the window so `cargo test -p app`
//! can check them without opening one.

pub mod app;
pub mod autostart;
pub mod board;
pub mod controls;
pub mod form;
pub mod hud;
pub mod icons;
pub mod import_screen;
pub mod instance;
pub mod stats;
pub mod tray;

/// The window itself, re-exported so the binary only names one type.
pub use app::TargetHarianApp;
