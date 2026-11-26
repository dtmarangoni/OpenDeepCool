//! A panic in the GPU-rank helper reaches the journal at critical priority, every line of it, so
//! the bug report's section of warnings and errors holds it (`docs/spec/report.md`; Phase 12 Rust
//! review, RST-11). The test runs itself again as a child, with `--panic-child`, which sets the
//! helper's hook and panics; the child unwinds, as a test build does, where the release build
//! aborts after the same hook.

use std::process::Command;

fn child() {
    odc_gpu_rank::log_panics();
    panic!("a ranking that panics");
}

fn main() {
    if std::env::args().any(|arg| arg == "--panic-child") {
        child();
        return;
    }
    let exe = std::env::current_exe().expect("the test's own program");
    let out = Command::new(exe)
        .arg("--panic-child")
        .output()
        .expect("the child runs");
    assert!(
        !out.status.success(),
        "the child ended with {:?}",
        out.status
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("a ranking that panics"), "{stderr}");
    // The standard library writes the panic's place and its message on two lines; journald logs
    // a line without a prefix at info, which `journalctl -p warning` leaves out.
    for line in stderr.lines() {
        assert!(
            line.starts_with("<2>"),
            "every line of the panic at critical priority, not {line:?}, in: {stderr}"
        );
    }
    println!("test a_panic_in_the_helper_reaches_the_journal_at_critical_priority ... ok");
}
