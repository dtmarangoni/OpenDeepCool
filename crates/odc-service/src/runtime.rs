//! The threads around the engine (Phase 7 plan, Task 6; Recommendation, one thread per job). The
//! engine thread runs the 100 ms tick on absolute deadlines and never waits for I/O; the device
//! thread writes the newest frame to the cooler; the sensor thread reads the sensors once a
//! second and on request. They meet only through one-slot mailboxes, so a stalled USB write or a
//! slow driver delays only its own thread, and nothing queues up.

use std::collections::VecDeque;
use std::ffi::{OsStr, OsString};
use std::io;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::{SocketAddr, UnixDatagram};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use odc_device::{Connector, DisplayPort, Link, Lp360, RecordingHandle};
use odc_protocol::Frame;
use odc_render::COLUMNS;
use odc_sensors::{Binding, Clock, Gpu, Metric, PciAddr, Readings, Registry, Snapshot};

use crate::engine::{Apply, Choices, Engine, Published, Requests};
use crate::log::{Journal, Priority, Stderr};
use crate::pulse::Pulse;
use crate::sync::lock;

/// One frame per 100 ms tick (`docs/spec/protocol.md`, Timing).
pub const TICK: Duration = Duration::from_millis(100);

/// The sensors are read once a second (`docs/spec/sensors.md`).
const SNAPSHOT_EVERY: Duration = Duration::from_secs(1);

/// The watchdog is fed only while the device and sensor threads and the D-Bus side all progressed
/// this recently (Recommendation, Supervision; the D-Bus side since the owner's answer of
/// 2026-12-04, Phase 12 plan D14); the unit's `WatchdogSec=15` then restarts a stuck service.
pub const PROGRESS_WINDOW: Duration = Duration::from_secs(10);

/// The dev copy's durations (Phase 7 plan, Task 9; owner, 2026-11-04): each frame write's and
/// each snapshot's, in µs, the newest [`Durations::KEPT`] of each. A test session's start clears
/// them, and the dev interface's `Durations()` hands them over.
#[derive(Debug, Default)]
pub struct Durations {
    writes: Mutex<VecDeque<u64>>,
    snapshots: Mutex<VecDeque<u64>>,
}

impl Durations {
    /// About 2 h 45 min of writes at one per tick.
    pub const KEPT: usize = 100_000;

    pub fn write(&self, took: Duration) {
        keep(&self.writes, took);
    }

    pub fn snapshot(&self, took: Duration) {
        keep(&self.snapshots, took);
    }

    pub fn clear(&self) {
        lock(&self.writes).clear();
        lock(&self.snapshots).clear();
    }

    /// The writes' and the snapshots', oldest first.
    pub fn lists(&self) -> (Vec<u64>, Vec<u64>) {
        (
            lock(&self.writes).iter().copied().collect(),
            lock(&self.snapshots).iter().copied().collect(),
        )
    }
}

fn keep(list: &Mutex<VecDeque<u64>>, took: Duration) {
    let mut list = lock(list);
    if list.len() == Durations::KEPT {
        list.pop_front();
    }
    list.push_back(u64::try_from(took.as_micros()).unwrap_or(u64::MAX));
}

/// A one-slot mailbox: a post replaces what's there, so the reader only ever takes the newest.
pub struct Slot<T> {
    value: Mutex<Option<T>>,
    posted: Condvar,
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Slot {
            value: Mutex::new(None),
            posted: Condvar::new(),
        }
    }
}

impl<T> Slot<T> {
    pub fn post(&self, value: T) {
        *lock(&self.value) = Some(value);
        self.posted.notify_all();
    }

    /// Posts `value`, merged with what's there and not yet taken.
    pub fn merge(&self, value: T, merge: impl FnOnce(T, T) -> T) {
        let mut slot = lock(&self.value);
        *slot = Some(match slot.take() {
            Some(older) => merge(older, value),
            None => value,
        });
        self.posted.notify_all();
    }

    pub fn take(&self) -> Option<T> {
        lock(&self.value).take()
    }

    /// Takes the value once one is posted, waiting at most `timeout`.
    pub fn wait(&self, timeout: Duration) -> Option<T> {
        let slot = lock(&self.value);
        let (mut slot, _) = self
            .posted
            .wait_timeout_while(slot, timeout, |value| value.is_none())
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        slot.take()
    }
}

/// What the engine hands the D-Bus side's watchers each tick: the newest value replaces an older
/// one not yet taken, and the pulse wakes the D-Bus side, so a slow bus never holds up a tick.
pub struct Tap<T> {
    pub newest: Arc<Slot<T>>,
    pub pulse: Arc<Pulse>,
}

impl<T> Tap<T> {
    pub fn post(&self, value: T) {
        self.newest.post(value);
        self.pulse.send();
    }
}

// By hand: derived, they would ask for `T: Clone` and `T: Default`, and `Frame` has no default.
impl<T> Clone for Tap<T> {
    fn clone(&self) -> Self {
        Tap {
            newest: Arc::clone(&self.newest),
            pulse: Arc::clone(&self.pulse),
        }
    }
}

impl<T> Default for Tap<T> {
    fn default() -> Self {
        Tap {
            newest: Arc::default(),
            pulse: Arc::default(),
        }
    }
}

/// The frames the engine draws, for the `Frame` watchers (Phase 10).
pub type FrameTap = Tap<Frame>;

/// The levels the engine analyses in a Music mode, for the `Levels` watchers (Phase 11a Task 13).
pub type LevelTap = Tap<[f64; COLUMNS]>;

/// When the device and sensor threads and the D-Bus side last made progress, on the monotonic
/// clock: a finished write attempt or wait, a finished snapshot, and the D-Bus side's check each
/// second, at its start and at the end of each polkit check in it.
pub struct Progress {
    device: Mutex<Instant>,
    sensors: Mutex<Instant>,
    dbus: Mutex<Instant>,
}

impl Progress {
    pub fn new(now: Instant) -> Progress {
        Progress {
            device: Mutex::new(now),
            sensors: Mutex::new(now),
            dbus: Mutex::new(now),
        }
    }

    pub fn device(&self, now: Instant) {
        *lock(&self.device) = now;
    }

    pub fn sensors(&self, now: Instant) {
        *lock(&self.sensors) = now;
    }

    /// The D-Bus side's check each second began, or one of its polkit checks ended: with an
    /// answer, an error, or no answer at the time limit on the service's own calls
    /// ([`crate::dbus::CALL_LIMIT`]). A D-Bus side that waits for a slow polkit within that limit
    /// still progresses; one that stops doesn't (Phase 12 plan D14).
    pub fn dbus(&self, now: Instant) {
        *lock(&self.dbus) = now;
    }

    /// When the D-Bus side last progressed.
    pub fn dbus_at(&self) -> Instant {
        *lock(&self.dbus)
    }

    /// Whether the device and sensor threads and the D-Bus side all progressed within the window
    /// before `now`.
    pub fn healthy(&self, now: Instant) -> bool {
        let fresh = |at: Instant| now.saturating_duration_since(at) <= PROGRESS_WINDOW;
        fresh(*lock(&self.device)) && fresh(*lock(&self.sensors)) && fresh(*lock(&self.dbus))
    }
}

/// The clock the engine's loop runs on: the system's monotonic clock, or a fake for the tests.
pub trait Ticker {
    fn now(&self) -> Instant;
    /// Returns at `deadline` or later.
    fn sleep_until(&self, deadline: Instant);
}

/// The system's monotonic clock (`Instant`, `CLOCK_MONOTONIC` on Linux), which a suspend doesn't
/// advance.
pub struct SystemTicker;

impl Ticker for SystemTicker {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn sleep_until(&self, deadline: Instant) {
        let now = Instant::now();
        if deadline > now {
            std::thread::sleep(deadline - now);
        }
    }
}

/// What the engine's loop sends out besides frames.
pub trait Outputs {
    /// The tick's frame, turned, for the device thread.
    fn frame(&mut self, tick: u64, frame: Frame);
    /// The tick's 14 spectrum levels, in a Music mode, for the D-Bus side's watchers; none by
    /// default.
    fn levels(&mut self, _levels: [f64; COLUMNS]) {}
    /// What the engine asks of the sensor thread.
    fn requests(&mut self, requests: Requests);
    /// The engine after its tick, for the status.
    fn status(&mut self, engine: &Engine);
    /// A line to systemd, `WATCHDOG=1`.
    fn notify(&mut self, message: &str);
    /// A deadline was missed by more than one tick; the frames between were skipped.
    fn skipped(&mut self, from: u64, to: u64);
}

/// When tick `n` is due: `n` × 100 ms after `start`. Counted in nanoseconds as a `u128`, which a
/// `u64` of ticks can't overflow, where `TICK * u32` stopped the service after 2³² ticks, 13.6
/// years without a restart (Phase 12 Rust review, RST-09).
pub fn due_at(start: Instant, n: u64) -> Instant {
    start + Duration::from_nanos_u128(u128::from(n) * TICK.as_nanos())
}

/// The engine's loop: tick `n` is due at `start + n × 100 ms`. A late tick doesn't shift the ones
/// after it; deadlines missed by more than one tick are skipped, never bunched up (S22). Once a
/// second it feeds the watchdog while the device and sensor threads and the D-Bus side progress.
/// It returns when `stop` is set, or after `limit` ticks.
#[expect(
    clippy::too_many_arguments,
    reason = "the loop's seams, each one a test's: the clock, the two mailboxes, the progress, the \
              outputs, the stop and the limit"
)]
pub fn run_engine(
    mut engine: Engine,
    ticker: &dyn Ticker,
    apply: &Slot<Apply>,
    published: &Slot<Published>,
    progress: &Progress,
    outputs: &mut dyn Outputs,
    stop: &AtomicBool,
    limit: Option<u64>,
) -> Engine {
    let start = ticker.now();
    let mut next: u64 = 0;
    while !stop.load(Ordering::Relaxed) && limit.is_none_or(|limit| next < limit) {
        ticker.sleep_until(due_at(start, next));
        let now = ticker.now();
        let due = u64::try_from(now.saturating_duration_since(start).as_nanos() / TICK.as_nanos())
            .expect("ticks within u64");
        if due > next {
            outputs.skipped(next, due - 1);
            while next < due {
                engine.tick(None, None, true);
                next += 1;
            }
        }
        let out = engine.tick(apply.take(), published.take(), false);
        if let Some(frame) = out.frame {
            outputs.frame(out.number, frame);
        }
        if let Some(levels) = out.levels {
            outputs.levels(levels);
        }
        if out.requests != Requests::default() {
            outputs.requests(out.requests);
        }
        outputs.status(&engine);
        if out.number.is_multiple_of(10) && progress.healthy(now) {
            outputs.notify("WATCHDOG=1");
        }
        next += 1;
    }
    engine
}

/// The device thread's work: it owns the cooler and writes each frame it's given.
pub struct Device<C: Connector> {
    lp360: Lp360<C>,
    /// The dev copy's recording, told each frame's tick.
    recording: Option<RecordingHandle>,
    /// A test holds the cooler: nothing is written (owner, 2026-10-29).
    released: bool,
    /// The dev copy's: each frame write's duration.
    durations: Option<Arc<Durations>>,
}

impl<C: Connector> Device<C> {
    pub fn new(lp360: Lp360<C>) -> Self {
        Device {
            lp360,
            recording: None,
            released: false,
            durations: None,
        }
    }

    /// The dev copy's: `lp360` writes through a recording, which this handle tells each frame's
    /// tick, and flushes once a second.
    pub fn recorded(lp360: Lp360<C>, recording: RecordingHandle) -> Self {
        Device {
            recording: Some(recording),
            ..Device::new(lp360)
        }
    }

    /// Times each frame write into `durations`.
    #[must_use]
    pub fn timed(self, durations: Arc<Durations>) -> Self {
        Device {
            durations: Some(durations),
            ..self
        }
    }

    /// Writes `frame`, tick `tick`'s; returns the link, and whether it changed since the last
    /// write. Nothing is written while a test holds the cooler.
    pub fn write(&mut self, tick: u64, frame: &Frame) -> Option<(Link, bool)> {
        if self.released {
            return None;
        }
        if let Some(recording) = &self.recording {
            recording.set_tick(tick);
        }
        let start = Instant::now();
        let link = self.lp360.show(frame);
        if let Some(durations) = &self.durations {
            durations.write(start.elapsed());
        }
        Some((link, self.lp360.state_changed()))
    }

    /// After a wake-up from standby: a new conversation, `03 08` first, even when the device
    /// node survived (owner, 2026-10-26).
    pub fn wake(&mut self) {
        self.lp360.reset_connection();
    }

    /// Hands the cooler to a test: the connection closes, and nothing is written until
    /// [`Device::resume`], whose next frame starts a new conversation, `03 08` first (owner,
    /// 2026-10-29).
    pub fn release(&mut self) {
        self.lp360.reset_connection();
        self.released = true;
    }

    pub fn resume(&mut self) {
        self.released = false;
    }

    pub fn released(&self) -> bool {
        self.released
    }

    /// Flushes the recording once a second.
    pub fn flush_if_due(&self) {
        if let Some(recording) = &self.recording {
            recording.flush_if_due();
        }
    }

    pub fn lp360(&self) -> &Lp360<C> {
        &self.lp360
    }
}

/// What the device thread is told besides frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceControl {
    Wake,
    /// The dev copy only: a test session takes the cooler, and gives it back (owner, 2026-10-29).
    Release,
    Resume,
}

/// What the device thread reports.
#[derive(Debug, PartialEq, Eq)]
pub enum DeviceEvent<'a> {
    /// Tick `tick`'s frame was written, or tried: the link, and whether it changed.
    Written {
        tick: u64,
        link: &'a Link,
        changed: bool,
    },
    /// The cooler was handed to a test, `true`, or taken back.
    Released(bool),
}

/// The device thread: the newest frame from `frames`, written as it comes; a frame posted during
/// a slow write replaces the unsent one. `on_event` gets each written frame and each release.
pub fn run_device<C: Connector>(
    device: &mut Device<C>,
    frames: &Slot<(u64, Frame)>,
    control: &Receiver<DeviceControl>,
    progress: &Progress,
    on_event: &mut dyn FnMut(DeviceEvent<'_>),
    stop: &AtomicBool,
) {
    while !stop.load(Ordering::Relaxed) {
        while let Ok(order) = control.try_recv() {
            match order {
                DeviceControl::Wake => device.wake(),
                DeviceControl::Release => {
                    device.release();
                    on_event(DeviceEvent::Released(true));
                }
                DeviceControl::Resume => {
                    device.resume();
                    on_event(DeviceEvent::Released(false));
                }
            }
        }
        if let Some((tick, frame)) = frames.wait(TICK)
            && let Some((link, changed)) = device.write(tick, &frame)
        {
            on_event(DeviceEvent::Written {
                tick,
                link: &link,
                changed,
            });
        }
        device.flush_if_due();
        progress.device(Instant::now());
    }
}

/// The sensors the sensor thread reads, the registry or a fake: the readings port the display
/// logic depends on (PRD, Sensor architecture), with what the service adds to it, the GPU choice
/// and the bindings for the journal. A method the readings port gains is one every service fake
/// must give, or it fails to compile.
pub trait Sensors: Readings + Send {
    /// The GPU to read from now on.
    fn choose(&mut self, choices: &Choices);
    fn bindings(&self) -> Vec<(Metric, Binding)>;
}

/// The registry over the built-in rules, with the GPUs found at start.
pub struct RegistrySensors<C: Clock> {
    pub registry: Registry<C>,
    pub gpus: Vec<Gpu>,
}

impl<C: Clock> Readings for RegistrySensors<C> {
    fn snapshot(&mut self) -> Snapshot {
        self.registry.snapshot()
    }

    fn restart_intervals(&mut self) {
        self.registry.restart_intervals();
    }
}

impl<C: Clock + Send> Sensors for RegistrySensors<C> {
    fn choose(&mut self, choices: &Choices) {
        let saved = choices
            .gpu
            .as_deref()
            .and_then(|pci| PciAddr::from_str(pci).ok());
        self.registry
            .choose_gpu(odc_sensors::choose(&self.gpus, saved));
    }

    fn bindings(&self) -> Vec<(Metric, Binding)> {
        self.registry.bindings()
    }
}

/// What the sensor thread is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SensorRequest {
    /// A snapshot at once, answering this request.
    Snapshot(u64),
    Choices(Choices),
    /// After a wake-up: start every reading averaged over the interval again.
    Restart,
}

impl SensorRequest {
    /// The engine's requests, one message each.
    pub fn of(requests: Requests) -> Vec<SensorRequest> {
        let mut out = Vec::new();
        if requests.restart {
            out.push(SensorRequest::Restart);
        }
        out
    }
}

/// The sensor thread's work.
pub struct SensorLoop<S: Sensors> {
    pub sensors: S,
    answers: u64,
    /// The dev copy's: each snapshot's duration.
    durations: Option<Arc<Durations>>,
}

impl<S: Sensors> SensorLoop<S> {
    pub fn new(sensors: S) -> Self {
        SensorLoop {
            sensors,
            answers: 0,
            durations: None,
        }
    }

    /// Times each snapshot into `durations`.
    #[must_use]
    pub fn timed(self, durations: Arc<Durations>) -> Self {
        SensorLoop {
            durations: Some(durations),
            ..self
        }
    }

    /// Takes one request; `true` when it asks for a snapshot at once.
    pub fn handle(&mut self, request: SensorRequest) -> bool {
        match request {
            SensorRequest::Snapshot(id) => {
                self.answers = self.answers.max(id);
                true
            }
            SensorRequest::Choices(choices) => {
                self.sensors.choose(&choices);
                false
            }
            SensorRequest::Restart => {
                self.sensors.restart_intervals();
                false
            }
        }
    }

    pub fn snapshot(&mut self) -> Published {
        let start = Instant::now();
        let snapshot = self.sensors.snapshot();
        if let Some(durations) = &self.durations {
            durations.snapshot(start.elapsed());
        }
        Published {
            snapshot,
            answers: self.answers,
        }
    }
}

/// The sensor thread: a snapshot once a second on its own monotonic timer, and at once when
/// asked; each one published, the newest replacing an older one the engine hasn't taken. After
/// each, `on_read` gets the bindings.
pub fn run_sensors<S: Sensors>(
    work: &mut SensorLoop<S>,
    requests: &Receiver<SensorRequest>,
    published: &Slot<Published>,
    progress: &Progress,
    on_read: &mut dyn FnMut(Vec<(Metric, Binding)>),
    stop: &AtomicBool,
) {
    let mut due = Instant::now() + SNAPSHOT_EVERY;
    while !stop.load(Ordering::Relaxed) {
        let mut now_please = false;
        match requests.recv_timeout(due.saturating_duration_since(Instant::now())) {
            Ok(request) => {
                now_please |= work.handle(request);
                while let Ok(request) = requests.try_recv() {
                    now_please |= work.handle(request);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let now = Instant::now();
        if now_please || now >= due {
            published.post(work.snapshot());
            on_read(work.sensors.bindings());
            progress.sensors(Instant::now());
            due = Instant::now() + SNAPSHOT_EVERY;
        }
    }
}

/// The socket systemd reads `sd_notify` messages from: `$NOTIFY_SOCKET`, which systemd sets for a
/// `Type=notify` service; `None` outside systemd (sd_notify(3)).
pub fn notify_socket() -> Option<OsString> {
    std::env::var_os("NOTIFY_SOCKET")
}

/// Sends `message` to systemd over the `sd_notify` protocol: one datagram to `socket`, a path, or
/// a name in the abstract namespace when it starts with `@` (sd_notify(3)). Its bytes are taken as
/// they are, so a path that isn't UTF-8 is reached too.
///
/// # Errors
///
/// When the address isn't one, or the datagram can't be sent: no one reads that socket.
pub fn sd_notify_to(socket: &OsStr, message: &str) -> io::Result<()> {
    let address = match socket.as_bytes().strip_prefix(b"@") {
        Some(name) => SocketAddr::from_abstract_name(name)?,
        None => SocketAddr::from_pathname(socket)?,
    };
    let sender = UnixDatagram::unbound()?;
    sender.send_to_addr(message.as_bytes(), &address)?;
    Ok(())
}

/// [`sd_notify_to`] the socket systemd named; nothing outside systemd.
///
/// # Errors
///
/// When systemd named a socket and the message can't reach it.
pub fn sd_notify(message: &str) -> io::Result<()> {
    match notify_socket() {
        Some(socket) => sd_notify_to(&socket, message),
        None => Ok(()),
    }
}

/// Tells systemd the service has started (`READY=1`). Outside systemd, `socket` is `None` and
/// there's no one to tell. Under it, a message that doesn't arrive leaves the start waiting until
/// `TimeoutStartSec=` counts it failed and stops the service (systemd.service(5)), so the journal
/// says why (architecture review ARC-11).
pub fn notify_ready(socket: Option<&OsStr>, journal: &dyn Journal) {
    let Some(socket) = socket else {
        return;
    };
    if let Err(e) = sd_notify_to(socket, "READY=1") {
        journal.write(
            Priority::Error,
            &format!(
                "systemd can't be told the service is ready ({}): {e}",
                socket.to_string_lossy()
            ),
        );
    }
}

/// Makes any panic end the whole service, so systemd restarts it, instead of leaving a live
/// process with a dead tick (owner, 2026-10-26; solution review OV-03): the message goes to the
/// journal at priority 2 (critical, `sd-daemon(3)`), then the process aborts. The release profile
/// sets `panic = "abort"` too. The standard library writes a panic as two lines, its place and
/// its message, so each line gets the prefix, as every journal line does ([`Stderr`]).
pub fn abort_on_panic() {
    std::panic::set_hook(Box::new(|info| {
        Stderr.write(Priority::Critical, &info.to_string());
        std::process::abort();
    }));
}

/// Forwards the engine's requests to the sensor thread.
pub fn forward(requests: Requests, to: &Sender<SensorRequest>) {
    for request in SensorRequest::of(requests) {
        // The sensor thread only ends with the service.
        let _ = to.send(request);
    }
}
