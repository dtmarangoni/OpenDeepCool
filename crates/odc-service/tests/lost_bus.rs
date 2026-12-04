//! A lost bus connection ends the service with an error line and a failure exit, which systemd
//! restarts as it restarts a crash, never with a panic, an abort and a core dump (owner,
//! 2026-12-04; Phase 12 plan D14; architecture review ARC-05). The test starts a private bus,
//! runs itself again as a child with `--lost-bus-child` and the bus's address, whose service
//! serves on that bus with the fake cooler and fixed readings, then stops the bus and watches the
//! child end. The child turns its own core dump off first, as the panic test's does (owner,
//! 2026-11-04), so the abort it ended with before leaves no core file.

use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use odc_device::Lp360;
use odc_device::fake::{FakeConnector, Presence};
use odc_sensors::{Binding, Exact, Metric, Reading, Readings, Snapshot};
use odc_service::dbus::{Bus, Checks};
use odc_service::engine::Choices;
use odc_service::log::Stderr;
use odc_service::polkit::{Action, Answer, Authorizer, Credentials, Identity};
use odc_service::runtime::{Sensors, abort_on_panic};
use odc_service::service::{Config, Running};
use odc_service::settings::{Settings, SettingsStore};
use odc_testkit::bus::PrivateBus;

/// What the child prints once its service serves on the bus.
const SERVING: &str = "serving";

/// How long the child may take to serve, and then to end once its bus stops. Each took at most
/// 3.2 ms and 10 ms on the development PC (2026-12-04); this is far over the sixty times the
/// owner asks for (2026-11-17), since a slow PC may take long to start a program at all.
const WAIT: Duration = Duration::from_secs(30);

/// polkit and the bus, faked: nothing here calls the service, so every caller may.
struct Anyone;

impl Authorizer for Anyone {
    fn allowed<'a>(&'a self, _: &'a str, _: Action) -> Answer<'a, bool> {
        Box::pin(async { Ok(true) })
    }
}

impl Credentials for Anyone {
    fn of<'a>(&'a self, _: &'a str) -> Answer<'a, Identity> {
        Box::pin(async { Ok(Identity::default()) })
    }
}

/// Every metric at 42, from no source.
struct Fixed;

impl Readings for Fixed {
    fn snapshot(&mut self) -> Snapshot {
        Snapshot::new(|_| Reading::Value(Exact::whole(42)))
    }
    fn restart_intervals(&mut self) {}
}

impl Sensors for Fixed {
    fn choose(&mut self, _: &Choices) {}
    fn bindings(&self) -> Vec<(Metric, Binding)> {
        Vec::new()
    }
}

/// The child: the whole service on the bus at `address`, its journal on standard error, as the
/// service's is; then it waits, as `opendeepcoold`'s main thread waits for a signal.
fn child(address: &str) {
    rustix::process::set_dumpable_behavior(rustix::process::DumpableBehavior::NotDumpable)
        .expect("the child's core dump turned off");
    abort_on_panic();
    let state = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("lost-bus")
        .join("state");
    fs::create_dir_all(&state).expect("a state directory");
    let _running = Running::start(Config {
        settings: Settings::default(),
        store: SettingsStore::new(&state),
        lp360: Lp360::new(FakeConnector::new([Presence::Present])),
        sensors: Fixed,
        gpus: Vec::new(),
        bus: Bus::Address(address.to_owned()),
        checks: Checks::Given {
            authorizer: Box::new(Anyone),
            credentials: Box::new(Anyone),
        },
        journal: Arc::new(Stderr),
        dev: None,
    })
    .expect("the service starts");
    println!("{SERVING}");
    loop {
        thread::park();
    }
}

/// Kills the child that didn't do what it should, and fails with what it wrote.
fn fail(mut child: Child, why: &str) -> ! {
    let _ = child.kill();
    let _ = child.wait();
    let mut errors = String::new();
    if let Some(mut stderr) = child.stderr.take() {
        let _ = stderr.read_to_string(&mut errors);
    }
    panic!("{why}; it wrote:\n{errors}");
}

/// The child's exit, once it comes within [`WAIT`], with how long it took.
fn ended(child: &mut Child) -> Option<(ExitStatus, Duration)> {
    let start = Instant::now();
    while start.elapsed() < WAIT {
        if let Some(status) = child.try_wait().expect("the child's status") {
            return Some((status, start.elapsed()));
        }
        thread::sleep(Duration::from_millis(10));
    }
    None
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(at) = args.iter().position(|arg| arg == "--lost-bus-child") {
        child(args.get(at + 1).expect("the bus's address"));
        return;
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("lost-bus");
    let _ = fs::remove_dir_all(&dir);
    let bus = PrivateBus::start(&dir.join("bus")).expect("a private bus");
    let exe = std::env::current_exe().expect("the test's own program");
    let mut child = Command::new(exe)
        .args(["--lost-bus-child", bus.address()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the child runs");
    let stdout = child.stdout.take().expect("its output");
    let (said, heard) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(stdout).read_line(&mut line);
        let _ = said.send(line);
    });
    let started = Instant::now();
    match heard.recv_timeout(WAIT) {
        Ok(line) if line.trim() == SERVING => {}
        Ok(line) => fail(child, &format!("the child said {line:?}, not {SERVING:?}")),
        Err(_) => fail(child, "the child's service didn't serve in time"),
    }
    let serving = started.elapsed();
    drop(bus);
    let Some((status, took)) = ended(&mut child) else {
        fail(child, "the child didn't end once its bus stopped");
    };
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .expect("its errors")
        .read_to_string(&mut stderr)
        .expect("its errors read");
    println!("served after {serving:?}; ended {took:?} after its bus stopped");
    assert_eq!(
        status.signal(),
        None,
        "an exit, not a signal such as an abort's SIGABRT: {status:?}, in:\n{stderr}"
    );
    assert_eq!(status.code(), Some(1), "a failure exit, in:\n{stderr}");
    assert!(
        stderr
            .lines()
            .any(|line| line.starts_with("<3>the bus connection ended")),
        "an error line that says why, in:\n{stderr}"
    );
    assert!(
        !stderr.lines().any(|line| line.starts_with("<2>")),
        "no panic, whose lines are critical, in:\n{stderr}"
    );
    println!("test a_lost_bus_ends_the_service_with_an_error_line_and_a_failure_exit ... ok");
}
