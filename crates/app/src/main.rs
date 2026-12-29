//! Binary entry point: it opens the window and nothing else.
//!
//! The SVG loaders are installed once here, before the first frame, so every icon in the binary can
//! be decoded.

use eframe::egui::ViewportBuilder;

use app::TargetHarianApp;

fn main() -> eframe::Result<()> {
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
            Ok(Box::new(TargetHarianApp::default()) as Box<dyn eframe::App>)
        }),
    )
}
