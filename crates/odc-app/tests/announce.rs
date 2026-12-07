//! The window's own announcements under GTK's test accessibility backend (code review CRV-11).
//! GTK falls back to that backend when no accessibility bus answers (no session bus, or its
//! launcher fails) or when `GTK_A11Y` names a backend this GTK doesn't have, and its context has
//! no `announce`, which GTK 4.24 calls all the same: the process dies (decisions log D49). The
//! harness runs the checks under that backend (`GTK_A11Y=test`) and with no session bus, as such
//! a session would; the window here keeps GTK's own announcer, where the other tests record what
//! is said. The check turns its own core dump off first, so a crash it finds leaves no core file
//! and raises no crash notification (owner, 2026-11-04): the test fails with the signal.

mod common;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use common::{base, close, run, run_for, run_until};
use gtk::prelude::*;
use odc_app::theme::Tokens;
use odc_app::ui::window::Window;
use odc_app::ui::{Reason, Refused, Request};

fn main() -> ExitCode {
    run(&[(
        "the_window_announces_without_an_accessibility_bus_and_lives",
        announces,
    )])
}

/// A shown window with GTK's own announcer confirms a Refresh and shows a refusal, each of which
/// screen readers hear: the notices show, and the process lives on.
fn announces(app: &gtk::Application) {
    rustix::process::set_dumpable_behavior(rustix::process::DumpableBehavior::NotDumpable)
        .expect("the core dump turned off");
    let window = Window::new(
        app,
        |_: Request| {},
        PathBuf::from("/nonexistent/pci.ids"),
        &Tokens::default_theme(true),
    );
    window.widget().present();
    run_until("the window maps", || window.widget().is_mapped());
    window.state(base());
    window.refreshed();
    run_for(Duration::from_millis(100));
    assert_eq!(window.feedback().as_deref(), Some("Refreshed"));
    window.refusal(Refused::Change, &Reason::NotAuthorized);
    run_for(Duration::from_millis(100));
    // As before logind answers: the service refused (D75).
    assert_eq!(
        window.feedback().as_deref(),
        Some("Not changed. The service refused it. The journal says why.")
    );
    close(window);
}
