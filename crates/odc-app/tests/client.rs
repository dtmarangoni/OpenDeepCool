//! The settings app's client against the test kit's fake service and its fake systemd and logind,
//! on private buses, in a headless weston (code review CRV-03). zbus stops reading a connection
//! while one of its streams holds 64 messages nobody took, so the client keeps reading the
//! service's signals while it waits for a reply: frames that come ahead of a reply never stall
//! it. And a change that comes while it reads the state is kept after the state it read.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use common::{close, run, run_for};
use gtk::glib;
use gtk::prelude::*;
use odc_app::client::{Client, Places};
use odc_app::model::View;
use odc_app::theme::Tokens;
use odc_app::ui::Request;
use odc_app::ui::window::Window;
use odc_testkit::bus::PrivateBus;
use odc_testkit::fake_service::{self, FakeService};
use odc_testkit::fake_systemd::{self, FakeSystemd};

fn main() -> ExitCode {
    run(&[
        ("frames_ahead_of_a_reply_never_stall_the_client", flood),
        (
            "a_change_that_comes_while_the_state_is_read_is_kept",
            late_state,
        ),
    ])
}

/// The rest of the service's state: the cooler connected and modes 1 to 12 available.
const KEYS: &str = r#"
Rotation = 0
TemperatureUnit = "celsius"
CoolerConnected = true
CoolerState = "connected"
AvailableModes = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
"#;

/// One lit dot in the corner: the frame the fake sends.
fn frame() -> String {
    let mut dots = vec!['0'; odc_ipc::FRAME_PIXELS];
    dots[0] = '1';
    dots.into_iter().collect()
}

/// A check's buses and fakes, the fakes dropped before their buses.
struct Rig {
    dir: PathBuf,
    _fakes: (FakeService, FakeSystemd),
    buses: (PrivateBus, PrivateBus),
}

impl Rig {
    /// A system bus with the fake service and the fake systemd and logind, and the user's own
    /// bus with the fake systemd's user manager.
    fn start(name: &str) -> Rig {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("client")
            .join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the check's folder");
        let system = PrivateBus::start(&dir.join("system")).expect("the system bus");
        let user = PrivateBus::start(&dir.join("user")).expect("the user's bus");
        let service = FakeService::start(system.address(), &dir.join("service")).expect("the fake");
        let systemd = FakeSystemd::start(system.address(), user.address(), &dir.join("systemd"))
            .expect("the fake systemd");
        Rig {
            dir,
            _fakes: (service, systemd),
            buses: (system, user),
        }
    }

    /// The fake service's state file, its `[fake]` table with `knobs`, the service on the bus.
    fn service(&self, serial: u64, knobs: &str, mode: u32) {
        let dir = self.dir.join("service");
        let next = dir.join("state.toml.new");
        let text = format!(
            "[fake]\nserial = {serial}\non_bus = true\nreads = true\nframe = \"{}\"\n{knobs}\n\
             [state]\nMode = {mode}\n{KEYS}",
            frame()
        );
        fs::write(&next, text).expect("the state written");
        fs::rename(next, dir.join(fake_service::STATE_FILE)).expect("moved into place");
        self.logged(
            "service",
            fake_service::CALL_LOG,
            &format!("state {serial}"),
            1,
        );
    }

    /// The fake systemd's state file: both units on, and the app's session active or not.
    fn systemd(&self, serial: u64, active: bool) {
        let dir = self.dir.join("systemd");
        let next = dir.join("systemd.toml.new");
        let text = format!(
            "serial = {serial}\n\
             [service]\nfile = \"enabled\"\nactive = \"active\"\nsub = \"running\"\n\
             [sound]\nfile = \"enabled\"\nactive = \"active\"\njob = \"done\"\n\
             [session]\nactive = {active}\nremote = false\n"
        );
        fs::write(&next, text).expect("the state written");
        fs::rename(next, dir.join(fake_systemd::STATE_FILE)).expect("moved into place");
        self.logged("systemd", fake_systemd::LOG, &format!("state {serial}"), 1);
    }

    /// Runs GTK's main loop until `line` is in a fake's log `times` times, at most 5 s.
    fn logged(&self, fake: &str, log: &str, line: &str, times: usize) {
        let path = self.dir.join(fake).join(log);
        let count = || {
            fs::read_to_string(&path)
                .unwrap_or_default()
                .lines()
                .filter(|l| *l == line)
                .count()
        };
        wait(
            &format!("{line:?} {times} times in {fake}'s log"),
            Duration::from_secs(5),
            || count() >= times,
        );
    }

    /// Where the client connects: the two buses, and a `pkexec` it never runs.
    fn places(&self) -> Places {
        Places {
            system: Some(self.buses.0.address().to_owned()),
            user: Some(self.buses.1.address().to_owned()),
            pkexec: PathBuf::from("/nonexistent/pkexec"),
        }
    }
}

/// Runs GTK's main loop until `done`, at most `limit`.
fn wait(what: &str, limit: Duration, done: impl Fn() -> bool) {
    let context = glib::MainContext::default();
    let until = Instant::now() + limit;
    while !done() {
        assert!(Instant::now() < until, "{what}: not within {limit:?}");
        while context.pending() {
            context.iteration(false);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// The mode whose tile is chosen, once the window shows its normal screens.
fn chosen(window: &Window) -> Option<u16> {
    match window.shown()? {
        View::Normal(normal) => normal
            .display
            .groups
            .iter()
            .flat_map(|group| &group.tiles)
            .find(|tile| tile.selected)
            .map(|tile| tile.mode),
        _ => None,
    }
}

/// The real client and its window, connected to `rig`'s fake service: mode 4 shown, and the
/// frames watched.
fn connected(app: &gtk::Application, rig: &Rig) -> (Window, std::rc::Rc<Client>) {
    let client = Client::new();
    let window = Window::new(
        app,
        client.sink(),
        PathBuf::from("/nonexistent/pci.ids"),
        &Tokens::default_theme(true),
    );
    // GTK's test accessibility backend has no announcements (decisions log D49).
    window.announce_with(|_| {});
    client.start(window.clone(), rig.places());
    window.widget().present();
    wait("the client shows mode 4", Duration::from_secs(5), || {
        chosen(&window) == Some(4)
    });
    rig.logged("service", fake_service::CALL_LOG, "WatchFrames()", 1);
    (window, client)
}

/// The session turns active again while the window watches the frames, so the client reads the
/// service again (Talking to the service); the service sends 200 frames ahead of its answer to
/// `Watch()`, more than the 64 a stream holds. The client reads them all and gets its answer,
/// so a change after them shows: before CRV-03 it waited for that answer without taking the
/// frames, zbus stopped reading at the 65th, and the answer never came.
fn flood(app: &gtk::Application) {
    let rig = Rig::start("flood");
    rig.systemd(1, false);
    rig.service(1, "", 4);
    let (window, _client) = connected(app, &rig);
    rig.service(2, "burst = 200", 4);
    rig.systemd(2, true);
    rig.logged("service", fake_service::CALL_LOG, "Watch()", 2);
    rig.service(3, "", 5);
    wait(
        "a change after 200 frames ahead of an answer shows",
        Duration::from_secs(10),
        || chosen(&window) == Some(5),
    );
    tear_down(rig, window);
}

/// The fakes and buses go first, so the client's loop ends with its bus while the window lives;
/// then the window.
fn tear_down(rig: Rig, window: Window) {
    drop(rig);
    run_for(Duration::from_millis(300));
    close(window);
}

/// The window becomes active, so the client reads the state again; the service takes its state
/// when the call comes and answers 1.5 s later, and meanwhile the mode changes, which it sends at
/// once. The client keeps that change after the older state it then reads: before CRV-03 it took
/// the change first and the older state over it, and showed mode 4 again for good.
fn late_state(app: &gtk::Application) {
    let rig = Rig::start("late-state");
    rig.systemd(1, true);
    rig.service(1, "", 4);
    let (window, client) = connected(app, &rig);
    rig.service(2, "delay_ms = 1500", 4);
    (client.sink())(Request::Reconnect);
    rig.logged("service", fake_service::CALL_LOG, "GetState()", 2);
    rig.service(3, "delay_ms = 1500", 7);
    // The state read again is in once the frames are watched again, after it.
    rig.logged("service", fake_service::CALL_LOG, "WatchFrames()", 2);
    wait(
        "the change that came while the state was read stays",
        Duration::from_secs(5),
        || chosen(&window) == Some(7),
    );
    // And it stays: nothing older replaces it.
    run_for(Duration::from_millis(300));
    assert_eq!(chosen(&window), Some(7), "mode 7 kept");
    tear_down(rig, window);
}
