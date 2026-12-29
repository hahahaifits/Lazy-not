//! The autostart checkbox reads once at startup and writes once, from `logic` (PLAN M5.1 R7, R-3).
//!
//! Both the startup read and the click write go through one value name, and the test points it at
//! its own value, so the production `TargetHarian` is never touched (A-SCOPE-PROOF). A guard removes
//! every value the test writes, even while an assertion unwinds.
//!
//! `TARGET_HARIAN_DB` is process-wide, so this binary holds one test: nothing else can change the
//! database path while it runs.

use std::path::{Path, PathBuf};

use app::app::DB_ENV;
use app::{autostart, TargetHarianApp};

/// Removes the test value when it drops, including while an assertion unwinds.
struct Cleanup(String);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = autostart::disable(&self.0);
    }
}

fn test_name() -> String {
    format!("TargetHarianUiTest-{}", std::process::id())
}

fn temp_db() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-autostart-{pid}.sqlite",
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

/// Noon of a fixed date: one pass needs an instant, not the real clock.
fn noon() -> chrono::NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(2026, 12, 29)
        .and_then(|date| date.and_hms_opt(12, 0, 0))
        .expect("a fixed midday")
}

fn exe() -> &'static Path {
    Path::new(r"C:\Program Files\Target Harian\app.exe")
}

#[test]
fn the_autostart_checkbox_reads_once_and_writes_once() {
    let name = test_name();
    let _cleanup = Cleanup(name.clone());
    let path = temp_db();
    std::env::set_var(DB_ENV, &path);

    let mut app = TargetHarianApp::default();
    app.set_autostart_value(&name);

    // (i) The startup read follows the registry, both ways, without a window.
    autostart::disable(&name).expect("the test value starts absent");
    app.read_autostart();
    assert!(!app.is_autostart(), "an absent value reads as off");

    autostart::set_enabled(&name, exe()).expect("write the test value");
    app.read_autostart();
    assert!(app.is_autostart(), "a stored value reads as on");

    autostart::disable(&name).expect("remove the test value");
    app.read_autostart();
    assert!(!app.is_autostart(), "a removed value reads as off");

    // (ii) A click only records the intent: no pass has reached the registry yet.
    app.request_autostart(true);
    assert_eq!(app.autostart_writes(), 0, "the intent wrote without a pass");
    assert!(
        !autostart::is_enabled(&name).expect("read the test value"),
        "the click reached the registry before a pass"
    );

    // One pass applies it exactly once, and the checkbox follows the write.
    app.pass_at(noon(), 1_000_000);
    assert_eq!(app.autostart_writes(), 1, "one click is one write");
    assert!(
        autostart::is_enabled(&name).expect("read the test value"),
        "the pass did not write the value"
    );
    assert!(app.is_autostart(), "the checkbox did not follow the write");

    // A quiet pass writes nothing more: the intent was taken.
    app.pass_at(noon(), 2_000_000);
    assert_eq!(app.autostart_writes(), 1, "an idle pass wrote again");

    // Turning it off travels the same way.
    app.request_autostart(false);
    assert!(
        autostart::is_enabled(&name).expect("read the test value"),
        "the off click wrote before a pass"
    );
    app.pass_at(noon(), 3_000_000);
    assert_eq!(
        app.autostart_writes(),
        2,
        "the off click was not applied once"
    );
    assert!(
        !autostart::is_enabled(&name).expect("read the test value"),
        "the off click did not remove the value"
    );
    assert!(!app.is_autostart(), "the checkbox kept the removed value");

    std::env::remove_var(DB_ENV);
    drop(app);
    remove_db(&path);
    assert!(
        !autostart::is_enabled(&name).expect("read the test value"),
        "the test value was left behind"
    );
}
