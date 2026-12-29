//! The close/bring-back cycle and the quit path, without a window (PLAN M5.1 R9a, R9b).
//!
//! A close request is injected the way the backend injects it, as `ViewportEvent::Close` in
//! `RawInput.viewports`, and the answer is read from the pass's `FullOutput`, so the commands the
//! window would receive are checked instead of a claim about them.
//!
//! `TARGET_HARIAN_DB` is process-wide, so the phases run in a single test instead of racing each
//! other: a second test could otherwise read this one's database or unset the variable under it
//! (R-4).

use std::path::{Path, PathBuf};

use app::app::DB_ENV;
use app::{tray, TargetHarianApp};
use eframe::egui;

fn temp_db(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-lifecycle-{pid}-{name}.sqlite",
        pid = std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    path
}

fn remove_db(path: &Path) {
    for _ in 0..10 {
        if std::fs::remove_file(path).is_ok() || !path.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// One eframe pass: `logic` then `ui`, with `close` as the window's close request.
fn pass(
    app: &mut TargetHarianApp,
    ctx: &egui::Context,
    frame: &mut eframe::Frame,
    close: bool,
) -> egui::FullOutput {
    let mut input = egui::RawInput::default();
    let mut info = egui::ViewportInfo::default();
    if close {
        info.events = vec![egui::ViewportEvent::Close];
    }
    input.viewports.insert(egui::ViewportId::ROOT, info);
    let inner = ctx.clone();
    let mut output = ctx.run_ui(input, |ui| {
        eframe::App::logic(app, &inner, frame);
        eframe::App::ui(app, ui, frame);
    });
    // Nothing here uploads to a GPU, so the queued deltas are cleared instead of applied.
    output.textures_delta.clear();
    output
}

/// The commands the pass sent to the root window.
fn commands(output: &egui::FullOutput) -> Vec<egui::ViewportCommand> {
    output
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .map(|viewport| viewport.commands.clone())
        .unwrap_or_default()
}

fn sent(commands: &[egui::ViewportCommand], wanted: egui::ViewportCommand) -> bool {
    commands.contains(&wanted)
}

fn harness() -> (egui::Context, eframe::Frame, TargetHarianApp) {
    let ctx = egui::Context::default();
    egui_extras::install_image_loaders(&ctx);
    (
        ctx,
        eframe::Frame::_new_kittest(),
        TargetHarianApp::default(),
    )
}

#[test]
fn the_window_lifecycle_runs_without_a_window() {
    let path = temp_db("lifecycle");
    std::env::set_var(DB_ENV, &path);

    // Phase 1 (R9a). The X button hides the window and a tray click brings it back.
    {
        let (ctx, mut frame, mut app) = harness();
        app.set_tray_ready(true);

        // The X button: the close is cancelled and the window is hidden, the app keeps running.
        let output = pass(&mut app, &ctx, &mut frame, true);
        let sent_commands = commands(&output);
        assert!(
            sent(&sent_commands, egui::ViewportCommand::CancelClose),
            "the close was cancelled: {sent_commands:?}"
        );
        assert!(
            sent(&sent_commands, egui::ViewportCommand::Visible(false)),
            "the window was hidden: {sent_commands:?}"
        );
        // Only a quit may ask to close. A `window_bar` that sent `Close` from `ui` would land here
        // on every pass, so this catches a draw path that closes on its own (R-7a, Celah 100).
        assert!(
            !sent(&sent_commands, egui::ViewportCommand::Close),
            "only a quit may ask to close: {sent_commands:?}"
        );
        assert!(!app.is_quitting(), "the app must keep running");
        assert!(app.is_hidden(), "the app knows the window is hidden");

        // A tray click while the same close request is still in the input: the window comes back
        // and is not hidden again in this pass (R4b, A-CLOSE-STALE).
        tray::request_wake();
        let output = pass(&mut app, &ctx, &mut frame, true);
        let sent_commands = commands(&output);
        assert!(
            sent(&sent_commands, egui::ViewportCommand::Visible(true)),
            "the window was shown: {sent_commands:?}"
        );
        assert!(
            sent(&sent_commands, egui::ViewportCommand::Focus),
            "the window was focused: {sent_commands:?}"
        );
        assert!(
            !sent(&sent_commands, egui::ViewportCommand::Visible(false)),
            "a handled close hid the window again: {sent_commands:?}"
        );
        assert!(!app.is_hidden(), "the app knows the window is visible");

        // A quiet pass ends the handled request.
        let output = pass(&mut app, &ctx, &mut frame, false);
        let sent_commands = commands(&output);
        assert!(
            !sent(&sent_commands, egui::ViewportCommand::Visible(false)),
            "a pass without a close hid the window"
        );
        assert!(
            !sent(&sent_commands, egui::ViewportCommand::Close),
            "only a quit may ask to close: {sent_commands:?}"
        );

        // A genuinely new close hides it again.
        let output = pass(&mut app, &ctx, &mut frame, true);
        assert!(
            sent(&commands(&output), egui::ViewportCommand::Visible(false)),
            "a new close did not hide the window"
        );
    }

    // Phase 2 (R9b, R-6). The quit button only records an intent; `logic` closes.
    //
    // The press goes through `request_quit`, the method `window_bar` calls. It takes no `Context`,
    // so by its signature it cannot send a window command, and a version that also wrote
    // `quitting` fails the first assertion (proven red in R-6). This pass carries no pointer
    // event, so the click branch itself is not exercised here: that the button is wired to
    // `request_quit` is checked by reading `window_bar` and by R10 step 7 (Celah 100, Celah 104).
    {
        let (ctx, mut frame, mut app) = harness();
        app.set_tray_ready(true);

        app.request_quit();
        assert!(
            !app.is_quitting(),
            "the quit left the draw path: a frame must only record the intent"
        );

        // The pass that follows applies it before the close request is examined, so one pass with
        // both the press and the close must neither cancel nor hide (R-6c).
        let output = pass(&mut app, &ctx, &mut frame, true);
        let sent_commands = commands(&output);
        assert!(
            app.is_quitting(),
            "the quit button marks the app as leaving"
        );
        assert!(
            sent(&sent_commands, egui::ViewportCommand::Close),
            "the quit did not close the window: {sent_commands:?}"
        );
        assert!(
            !sent(&sent_commands, egui::ViewportCommand::CancelClose),
            "the quit was cancelled: {sent_commands:?}"
        );
        assert!(
            !sent(&sent_commands, egui::ViewportCommand::Visible(false)),
            "the window was hidden instead of closing: {sent_commands:?}"
        );
    }

    // Phase 3 (R2c). Without an icon there is no way back, so a close is not cancelled.
    {
        let (ctx, mut frame, mut app) = harness();
        let output = pass(&mut app, &ctx, &mut frame, true);
        let sent_commands = commands(&output);
        assert!(
            !sent(&sent_commands, egui::ViewportCommand::CancelClose),
            "a close was cancelled with no way to bring the window back: {sent_commands:?}"
        );
        assert!(
            !sent(&sent_commands, egui::ViewportCommand::Visible(false)),
            "the window was hidden with no way back: {sent_commands:?}"
        );
        assert!(
            !sent(&sent_commands, egui::ViewportCommand::Close),
            "only a quit may ask to close: {sent_commands:?}"
        );
    }

    std::env::remove_var(DB_ENV);
    remove_db(&path);
}
