//! Binary entry point: it takes the single-instance lock, then opens the window.
//!
//! The lock is taken before anything else, so a second launch prints one sentence and exits without
//! a window, an icon, or a database read (PLAN M5.1 R6). The SVG loaders are installed once here,
//! before the first frame, so every icon in the binary can be decoded.

use eframe::egui::ViewportBuilder;

use app::instance::{self, InstanceError};
use app::TargetHarianApp;

fn main() -> eframe::Result<()> {
    let lock = instance::lock_path(&app::app::database_path());
    match instance::acquire(&lock) {
        Ok(held) => run(held),
        Err(InstanceError::AlreadyRunning) => {
            println!("Target Harian sudah berjalan.");
            Ok(())
        }
        Err(error) => {
            println!("Target Harian tidak dapat memulai: {error}");
            Ok(())
        }
    }
}

/// Opens the window; `_held` keeps the lock alive for as long as the app runs.
fn run(_held: instance::Instance) -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([980.0, 720.0])
            .with_min_inner_size([640.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Target Harian",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            let mut app = TargetHarianApp::default();
            app.start(&cc.egui_ctx);
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    )
}
