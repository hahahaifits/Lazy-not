//! One running copy per lock file (PLAN M5.1 R9d).

use std::path::PathBuf;

use app::instance::{self, InstanceError};

fn temp_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "target-harian-lock-{pid}-{name}.lock",
        pid = std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    path
}

#[test]
fn a_second_acquire_is_refused_until_the_first_is_dropped() {
    let first_path = temp_path("one");
    let other_path = temp_path("two");

    let first = instance::acquire(&first_path).expect("the first lock is taken");
    assert!(
        matches!(
            instance::acquire(&first_path),
            Err(InstanceError::AlreadyRunning)
        ),
        "a second handle on the same file must be refused"
    );
    let other = instance::acquire(&other_path).expect("another file locks independently");

    drop(first);
    let again = instance::acquire(&first_path).expect("the lock is free after the first drops");

    drop(again);
    drop(other);
    let _ = std::fs::remove_file(&first_path);
    let _ = std::fs::remove_file(&other_path);
}
