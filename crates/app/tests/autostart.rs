//! The autostart value round-trips through the registry and is always removed (PLAN M5.1 R9c).
//!
//! The test never touches the production value name: it writes `TargetHarianSelfTest-<pid>` and a
//! guard removes it even when an assertion fails, so the owner's `Run` key is left as it was.

use std::path::Path;

use app::autostart;

/// Removes the test value when it drops, including while an assertion unwinds.
struct Cleanup(String);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = autostart::disable(&self.0);
    }
}

#[test]
fn the_autostart_value_round_trips_and_is_removed() {
    let name = format!("TargetHarianSelfTest-{}", std::process::id());
    let exe = Path::new(r"C:\Program Files\Target Harian\app.exe");

    {
        let _cleanup = Cleanup(name.clone());
        assert!(
            !autostart::is_enabled(&name).expect("read the test value"),
            "the test value starts absent"
        );
        autostart::set_enabled(&name, exe).expect("write the test value");
        assert!(
            autostart::is_enabled(&name).expect("read the test value"),
            "the value was written"
        );
        assert_eq!(
            autostart::value(&name).expect("read the test data"),
            Some("\"C:\\Program Files\\Target Harian\\app.exe\"".to_string()),
            "the value holds the quoted executable path as REG_SZ"
        );
        autostart::disable(&name).expect("delete the test value");
        assert!(
            !autostart::is_enabled(&name).expect("read the test value"),
            "the value was removed"
        );
        assert_eq!(
            autostart::value(&name).expect("read the test data"),
            None,
            "the removed value leaves no data behind"
        );
        autostart::set_enabled(&name, exe).expect("write the test value again");
        assert!(
            autostart::is_enabled(&name).expect("read the test value"),
            "the value was written again"
        );
    }

    assert!(
        !autostart::is_enabled(&name).expect("read the test value"),
        "the guard left the test value behind"
    );
}
