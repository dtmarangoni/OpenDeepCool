//! The D-Bus side (Phase 7 plan, Task 7; `docs/spec/dbus.md`): the main interface, the dev
//! interface when the service starts with `--dev`, the watchers and their check each second, and
//! the journal lines for the calls it refuses, within a limit for each caller ([`Refusals`];
//! owner, 2026-12-04; Phase 12 plan D14). Every call is checked with polkit; arguments are only
//! compared with what the service found itself, and no file path is ever built from one (owner,
//! 2026-10-26; solution review OV-14). The D-Bus side keeps the saved settings and meets
//! the other threads only through the `Apply` mailbox, the device thread's control channel, the
//! status and the pulse, so a slow polkit check never delays a frame. Its own calls end at a time
//! limit ([`CALL_LIMIT`]), so a polkit that stops answering becomes a refused call, never a wait
//! for good, and its check each second feeds the watchdog, so a D-Bus side that stops ends in a
//! restart (owner, 2026-12-04; Phase 12 plan D14).

use std::collections::{HashMap, HashSet};
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::task::Poll;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use odc_device::{Link, Reason, RecordingHandle};
use odc_ipc::{
    BUS_NAME, CoolerState, DEV_PATH, Error, OBJECT_PATH, State, frame_pixels, levels_from,
};
use odc_protocol::Frame;
use odc_render::Mode;
use odc_sensors::{
    Binding, Clock, Exact, Metric, PciAddr, Reading, Snapshot, Unavailable, choose, has_gpu_rule,
};
use zbus::fdo::DBusProxy;
use zbus::message::{Header, Type};
use zbus::names::BusName;
use zbus::object_server::SignalEmitter;
use zbus::wire::{OwnedFd, OwnedVariant};
use zbus::{Connection, DBusError, MatchRule, MessageStream, connection};

use crate::audio::{Ended, PipeAudio};
use crate::engine::{Apply, Choices, Override, shown_mode, takes_sound};
use crate::log::{Journal, Priority};
use crate::polkit::{Action, Authorizer, BusCredentials, Credentials, Identity, PolkitAuthorizer};
use crate::pulse::Pulse;
use crate::refusals::{Caller, Refusals};
use crate::runtime::{
    DeviceControl, Durations, FrameTap, LevelTap, PROGRESS_WINDOW, Progress, SensorRequest, Slot,
};
use crate::settings::{
    Fall, Settings, SettingsStore, TemperatureUnit, WindowCorners, WindowOpacity,
};
use crate::sleep::{SleepWatch, next};
use crate::status::Status;
use crate::sync::{lock, read};
use crate::watchers::{Checked, Watch, Watchers};

/// Each watcher is checked again this often, on the D-Bus side's own timer.
const CHECK_EVERY: Duration = Duration::from_secs(1);

/// How long the start waits for the bus.
const START_TIMEOUT: Duration = Duration::from_secs(30);

/// How long the service waits for the answer to each D-Bus call of its own (zbus's
/// `method_timeout`, set on its connection): polkit's `CheckAuthorization`, and the bus's
/// `GetConnectionCredentials`, `NameHasOwner` and `GetNameOwner`, and at start its `AddMatch` and
/// `RequestName`. A polkit check with no answer by then is refused as any other is, with a
/// journal line (owner, 2026-12-04; Phase 12 plan D14). polkit answers in milliseconds (a whole
/// `pkcheck` run took about 5 ms on the development PC, 2026-12-04), so 5 s gives a slow one a
/// thousand times that; a check an administrator's own rule makes longer, up to polkit's limits of
/// 10 s for a helper and 15 s for a script (polkit(8)), is refused. D-Bus libraries wait 25 s by
/// default (sd-bus, `sd_bus_set_method_call_timeout(3)`), too long for the D-Bus side's check
/// each second, which feeds the watchdog: 5 s is half its progress window, so a check that waits
/// the whole limit still ends well within the window, and only a D-Bus side that stops misses it.
pub const CALL_LIMIT: Duration = Duration::from_secs(5);

// A check each second that waits the whole limit must still show progress within the window.
const _: () = assert!(2 * CALL_LIMIT.as_millis() <= PROGRESS_WINDOW.as_millis());

/// A string argument longer than this, in bytes, is refused before any lookup (owner, 2026-10-26;
/// solution review OV-14).
const STRING_LIMIT: usize = 64;

/// What `Busy` says.
const BUSY: &str = "a test is running on this dev copy";

/// The dev copy's part (`docs/spec/dbus.md`, Dev interface).
struct DevSide {
    /// The group whose members may use the dev interface: the service's own.
    group: u32,
    recording: RecordingHandle,
    /// The test session's holder, by unique bus name.
    session: Mutex<Option<String>>,
    /// Whether the session asked for the cooler, so its end gives it back.
    released: AtomicBool,
    /// Each frame write's and each snapshot's, cleared when a session begins.
    durations: Arc<Durations>,
}

impl DevSide {
    fn new(group: u32, recording: RecordingHandle, durations: Arc<Durations>) -> DevSide {
        DevSide {
            group,
            recording,
            session: Mutex::new(None),
            released: AtomicBool::new(false),
            durations,
        }
    }
}

/// What both interfaces share.
struct Shared {
    store: SettingsStore,
    /// The saved settings: the D-Bus side is the only writer.
    settings: Mutex<Settings>,
    status: Arc<RwLock<Status>>,
    apply: Arc<Slot<Apply>>,
    device: Sender<DeviceControl>,
    sensors: Sender<SensorRequest>,
    /// The last snapshot request's number: Refresh's, or another GPU's.
    asked: AtomicU64,
    authorizer: Box<dyn Authorizer>,
    credentials: Box<dyn Credentials>,
    dbus: DBusProxy<'static>,
    watchers: Mutex<Watchers>,
    pulse: Arc<Pulse>,
    /// The newest frame the engine drew (Phase 10), and the newest levels it analysed (Phase 11a
    /// Task 13), each with the pulse that says one came.
    frames: FrameTap,
    levels: LevelTap,
    journal: Arc<dyn Journal>,
    dev: Option<DevSide>,
    /// The last readings override's number.
    overrides: AtomicU64,
    /// The session's sound, and on the dev copy a test's (Phase 9).
    audio: Arc<PipeAudio>,
    /// The watchdog's record, which the check each second feeds as the D-Bus side's progress.
    progress: Arc<Progress>,
    /// The callers refused lately, for the limit on their journal lines.
    refusals: Mutex<Refusals>,
    /// The time those lines are counted by.
    clock: Arc<dyn Clock + Send + Sync>,
}

/// The caller's unique name. The bus sets it on every message; a message without one is refused.
fn sender(header: &Header<'_>) -> Result<String, Error> {
    header
        .sender()
        .map(|s| s.as_str().to_owned())
        .ok_or_else(|| Error::NotAuthorized("a call with no sender".into()))
}

fn invalid(text: impl Into<String>) -> Error {
    Error::InvalidArgument(text.into())
}

/// Refuses a string longer than `limit` bytes before any lookup.
fn within(what: &str, text: &str, limit: usize) -> Result<(), Error> {
    if text.len() > limit {
        return Err(invalid(format!(
            "{what} of {} bytes, more than {limit}",
            text.len()
        )));
    }
    Ok(())
}

impl Shared {
    /// Writes the refusal of `call` from `sender` to the journal at `priority`, with the caller's
    /// Unix user as the bus gives it and the reason, and returns it. Every refused call's line is
    /// written here, within the limit for each caller: its user, whatever its connection
    /// ([`Refusals`]; owner, 2026-12-04; Phase 12 plan D14, Q5).
    async fn refusal(&self, priority: Priority, call: &str, sender: &str, error: Error) -> Error {
        let user = self
            .credentials
            .of(sender)
            .await
            .ok()
            .and_then(|identity| identity.user);
        let why = error.description().unwrap_or("refused");
        let line = format!(
            "{call} from {sender} (user {}) refused: {why}",
            user.map_or_else(|| "unknown".to_owned(), |user| user.to_string())
        );
        let write =
            lock(&self.refusals).refused(Caller::of(user), priority, &line, self.clock.now());
        if write {
            self.journal.write(priority, &line);
        }
        error
    }

    /// The refusal of a call its caller may not make, or makes with an argument outside what the
    /// service allows, and the like: a notice.
    async fn refused(&self, call: &str, sender: &str, error: Error) -> Error {
        self.refusal(Priority::Notice, call, sender, error).await
    }

    async fn logged<T>(
        &self,
        call: &str,
        sender: &str,
        result: Result<T, Error>,
    ) -> Result<T, Error> {
        match result {
            Ok(value) => Ok(value),
            Err(error) => Err(self.refused(call, sender, error).await),
        }
    }

    /// Writes the lines that count the refusals left out, for each caller whose last line is a
    /// minute old ([`Refusals::due`]); on the check each second.
    fn left_out(&self) {
        let due = lock(&self.refusals).due(self.clock.now());
        for line in due {
            self.journal.write(line.priority, &line.to_string());
        }
    }

    /// polkit's answer for `action`, a refusal unless it allows the caller, each with a journal
    /// line: a notice when polkit says no; a warning when the check fails or gets no answer within
    /// [`CALL_LIMIT`], since then polkit is at fault, not the caller.
    async fn check(&self, sender: &str, action: Action, call: &str) -> Result<(), Error> {
        match self.authorizer.allowed(sender, action).await {
            Ok(true) => Ok(()),
            Ok(false) => Err(self
                .refused(
                    call,
                    sender,
                    Error::NotAuthorized(format!("polkit doesn't allow {}", action.id())),
                )
                .await),
            Err(why) => Err(self
                .refusal(
                    Priority::Warning,
                    call,
                    sender,
                    Error::NotAuthorized(format!("the polkit check failed: {why}")),
                )
                .await),
        }
    }

    /// A read's caller: polkit's `use`.
    async fn reader(&self, header: &Header<'_>, call: &str) -> Result<String, Error> {
        let sender = sender(header)?;
        self.check(&sender, Action::Use, call).await?;
        Ok(sender)
    }

    /// A change's caller: polkit's `change-settings`, then no test session held by someone else.
    async fn changer(&self, header: &Header<'_>, call: &str) -> Result<String, Error> {
        let sender = sender(header)?;
        self.check(&sender, Action::ChangeSettings, call).await?;
        let held_by_another = self.dev.as_ref().is_some_and(|dev| {
            lock(&dev.session)
                .as_ref()
                .is_some_and(|holder| *holder != sender)
        });
        if held_by_another {
            return Err(self.refused(call, &sender, Error::Busy(BUSY.into())).await);
        }
        Ok(sender)
    }

    /// A dev call's caller: in the service's group, as the bus reports it, a missing list meaning
    /// no; then polkit's `change-settings` (owner, 2026-10-26; solution review OV-13).
    async fn dev_caller(
        &self,
        header: &Header<'_>,
        call: &str,
    ) -> Result<(String, &DevSide), Error> {
        let dev = self
            .dev
            .as_ref()
            .ok_or_else(|| Error::NotAuthorized("not a dev copy".into()))?;
        let sender = sender(header)?;
        let in_group = matches!(
            self.credentials.of(&sender).await,
            Ok(Identity { groups: Some(groups), .. }) if groups.contains(&dev.group)
        );
        if !in_group {
            return Err(self
                .refused(
                    call,
                    &sender,
                    Error::NotAuthorized(
                        "only the service's group may use the dev interface".into(),
                    ),
                )
                .await);
        }
        self.check(&sender, Action::ChangeSettings, call).await?;
        Ok((sender, dev))
    }

    /// Whether `sender` holds the test session.
    fn holds(dev: &DevSide, sender: &str) -> Result<(), Error> {
        match lock(&dev.session).as_deref() {
            Some(holder) if holder == sender => Ok(()),
            Some(_) => Err(Error::Busy(BUSY.into())),
            None => Err(Error::NotAuthorized("call BeginTest() first".into())),
        }
    }

    /// A dev call that needs the test session: the checks of [`Shared::dev_caller`], then that the
    /// caller holds the session, a refusal logged.
    async fn session(&self, header: &Header<'_>, call: &str) -> Result<(String, &DevSide), Error> {
        let (sender, dev) = self.dev_caller(header, call).await?;
        self.logged(call, &sender, Shared::holds(dev, &sender))
            .await?;
        Ok((sender, dev))
    }

    /// A change: its caller checked as [`Shared::changer`] checks it, then `change` made, its
    /// refusal logged. Every setter of the main interface is one.
    async fn change(
        &self,
        header: &Header<'_>,
        call: &str,
        change: impl FnOnce() -> Result<(), Error>,
    ) -> Result<(), Error> {
        let sender = self.changer(header, call).await?;
        self.logged(call, &sender, change()).await
    }

    /// Saves the settings `change` makes, and tells the engine and the watchers. Choosing what's
    /// already set stores, sends and signals nothing (`docs/spec/display.md`).
    fn save(&self, change: impl FnOnce(&mut Settings)) -> Result<(), Error> {
        let mut saved = lock(&self.settings);
        let mut new = saved.clone();
        change(&mut new);
        if new == *saved {
            return Ok(());
        }
        if let Err(e) = self.store.store(&new) {
            self.journal.write(
                Priority::Error,
                &format!("the settings can't be saved: {e}"),
            );
            return Err(Error::Failed(format!("the settings can't be saved: {e}")));
        }
        // The sensor thread reads the new GPU from now on, and another GPU's reset
        // waits for a snapshot of it, asked for now: the choices go first, so the answer reads
        // the new GPU.
        let mut asked = None;
        if Choices::of(&saved) != Choices::of(&new) {
            self.to_sensors(SensorRequest::Choices(Choices::of(&new)));
            if saved.gpu_choice != new.gpu_choice {
                asked = Some(self.ask_snapshot());
            }
        }
        *saved = new.clone();
        // Sound only in the Music modes (owner, 2026-10-26): leaving them closes the pipe at once,
        // under the settings' lock, so no attach slips in between.
        if !takes_sound(shown_mode(&new)) {
            self.close_audio("the display left the Music modes");
        }
        drop(saved);
        self.apply.merge(
            Apply {
                settings: Some(new),
                asked,
                ..Apply::default()
            },
            Apply::then,
        );
        self.pulse.send();
        Ok(())
    }

    fn set_mode(&self, mode: u32) -> Result<(), Error> {
        let shown = u16::try_from(mode)
            .ok()
            .and_then(Mode::new)
            .ok_or_else(|| invalid(format!("mode {mode} isn't in the mode table")))?;
        if let Some(reason) = read(&self.status).availability.reasons.get(&mode) {
            return Err(Error::ModeUnavailable(reason.clone()));
        }
        self.save(|s| s.mode = shown.number())
    }

    /// The GPU listed in `Gpus` at this PCI address, or empty for Automatic (owner, 2026-11-04).
    fn choose_gpu(&self, pci: &str) -> Result<(), Error> {
        within("a PCI address", pci, STRING_LIMIT)?;
        if pci.is_empty() {
            return self.save(|s| s.gpu_choice = None);
        }
        let listed = read(&self.status)
            .gpus
            .iter()
            .any(|gpu| gpu.pci.to_string() == pci);
        if !listed {
            return Err(invalid(format!("{pci:?} isn't listed in Gpus")));
        }
        self.save(|s| s.gpu_choice = Some(pci.to_owned()))
    }

    /// The whole state: the settings' keys from the saved settings, the rest from the status and
    /// the sound.
    fn state(&self) -> State {
        let settings = lock(&self.settings).clone();
        let connected = self.audio.holder().is_some();
        state_of(&settings, &read(&self.status), connected)
    }

    /// A temperature unit by its name, as the setter takes it.
    fn unit(name: &str) -> Result<TemperatureUnit, Error> {
        within("a unit", name, STRING_LIMIT)?;
        TemperatureUnit::from_name(name)
            .ok_or_else(|| invalid(format!("{name:?} isn't celsius or fahrenheit")))
    }

    /// A fall stop by its name, as the setters take it.
    fn fall(stop: &str) -> Result<Fall, Error> {
        within("a stop", stop, STRING_LIMIT)?;
        Fall::from_name(stop).ok_or_else(|| {
            invalid(format!(
                "{stop:?} isn't slower, slow, moderate, fast or faster"
            ))
        })
    }

    /// A window opacity by its name, as the setter takes it.
    fn window_opacity(name: &str) -> Result<WindowOpacity, Error> {
        within("an opacity", name, STRING_LIMIT)?;
        WindowOpacity::from_name(name)
            .ok_or_else(|| invalid(format!("{name:?} isn't opaque, transparent or glassy")))
    }

    /// Window corners by their name, as the setter takes it.
    fn window_corners(name: &str) -> Result<WindowCorners, Error> {
        within("corners", name, STRING_LIMIT)?;
        WindowCorners::from_name(name)
            .ok_or_else(|| invalid(format!("{name:?} isn't sharp or rounded")))
    }

    /// Whether the display takes sound under `settings`: only in a Music mode, 13–16 and 18–26
    /// (owner, 2026-10-26).
    fn wants_sound(&self, settings: &Settings) -> Result<(), Error> {
        let mode = shown_mode(settings);
        if takes_sound(mode) {
            Ok(())
        } else {
            Err(Error::AudioNotWanted(format!(
                "mode {} is shown; sound is taken only in the Music modes, 13 to 16 and 18 to 26",
                mode.number()
            )))
        }
    }

    /// A new pipe for `sender`, read from now on in place of any earlier one; returns its write
    /// end. Under the settings' lock, so the display can't leave Music meanwhile.
    fn attach(&self, sender: &str, identity: &Identity) -> Result<OwnedFd, Error> {
        let settings = lock(&self.settings);
        self.wants_sound(&settings)?;
        let failed = |what: &str, e: &dyn std::fmt::Display| {
            let why = format!("{what}: {e}");
            self.journal.write(
                Priority::Error,
                &format!("AttachAudio from {sender}: {why}"),
            );
            Error::Failed(why)
        };
        let (read_end, write_end) = rustix::pipe::pipe_with(rustix::pipe::PipeFlags::CLOEXEC)
            .map_err(|e| failed("a pipe can't be made", &e))?;
        let before = self.audio.holder();
        let (journal, pulse) = (Arc::clone(&self.journal), Arc::clone(&self.pulse));
        let ended = move |holder: &str, why: Ended| {
            journal.write(
                Priority::Notice,
                &format!("the sound from {holder} stopped, {why}: the spectrum hears silence"),
            );
            pulse.send();
        };
        self.audio
            .attach(read_end, sender, ended)
            .map_err(|e| failed("the sound can't be read", &e))?;
        drop(settings);
        let number = |n: Option<u32>| n.map_or_else(|| "unknown".to_owned(), |n| n.to_string());
        let replaced = before
            .map(|(_, holder)| format!(", in place of {holder}'s"))
            .unwrap_or_default();
        self.journal.write(
            Priority::Info,
            &format!(
                "sound attached from {sender} (user {}, PID {}){replaced}",
                number(identity.user),
                number(identity.pid)
            ),
        );
        self.pulse.send();
        Ok(OwnedFd::from(write_end))
    }

    /// Closes the attached pipe, if any, saying why.
    fn close_audio(&self, why: &str) {
        if let Some(holder) = self.audio.detach() {
            self.journal.write(
                Priority::Notice,
                &format!("the sound from {holder} is closed: {why}"),
            );
            self.pulse.send();
        }
    }

    /// polkit's answer for `name` in the check each second. However it ends, with an answer, an
    /// error or none within [`CALL_LIMIT`], the D-Bus side progressed: the watchdog then sees
    /// that it waits for polkit, not that it stopped (Phase 12 plan D14).
    async fn recheck(&self, name: &str, action: Action) -> Result<bool, String> {
        let answer = self.authorizer.allowed(name, action).await;
        self.progress.dbus(Instant::now());
        answer
    }

    /// The attached caller's check, every second on the D-Bus side's timer: one that no longer
    /// passes polkit's `feed-audio`, or whose check fails, has its pipe closed (Phase 9 plan,
    /// Task 3).
    async fn check_audio(&self) {
        let Some((id, holder)) = self.audio.holder() else {
            return;
        };
        let why = match self.recheck(&holder, Action::FeedAudio).await {
            Ok(true) => return,
            Ok(false) => format!("polkit no longer allows {}", Action::FeedAudio.id()),
            Err(e) => format!("the polkit check failed: {e}"),
        };
        if self.audio.detach_if(id) {
            self.journal.write(
                Priority::Notice,
                &format!("the sound from {holder} is closed: {why}"),
            );
            self.pulse.send();
        }
    }

    /// After a wake-up from standby: a new conversation with the cooler, and the readings
    /// averaged over the interval start over.
    fn woke(&self) {
        self.journal.write(
            Priority::Info,
            "back from standby: a new conversation with the cooler, and the readings start over",
        );
        // The device thread only ends with the service.
        let _ = self.device.send(DeviceControl::Wake);
        self.apply.merge(
            Apply {
                wake: true,
                ..Apply::default()
            },
            Apply::then,
        );
    }

    /// A name left the bus: its watcher goes, its sound's pipe closes, and a test session it held
    /// ends.
    fn gone(&self, name: &str) {
        lock(&self.watchers).remove(name);
        if let Some((id, holder)) = self.audio.holder()
            && holder == name
            && self.audio.detach_if(id)
        {
            self.journal.write(
                Priority::Notice,
                &format!("the sound from {name} is closed: it left the bus"),
            );
            self.pulse.send();
        }
        if let Some(dev) = &self.dev
            && lock(&dev.session).as_deref() == Some(name)
        {
            self.journal.write(
                Priority::Notice,
                &format!("the test session of {name} ended: it left the bus"),
            );
            self.end_session(dev);
        }
    }

    /// Ends the test session: the override goes, the recording stops, and a released cooler is
    /// taken back, `03 08` first. Then the recording keeps that `03 08` and the frame after it,
    /// so a test sees the service take the cooler back (owner, 2026-11-04).
    fn end_session(&self, dev: &DevSide) {
        *lock(&dev.session) = None;
        self.post_override(None);
        self.audio.clear_override();
        if dev.released.swap(false, Ordering::Relaxed) {
            dev.recording.end_session_keeping_return();
            let _ = self.device.send(DeviceControl::Resume);
        } else {
            dev.recording.end_session();
        }
    }

    fn to_sensors(&self, request: SensorRequest) {
        // The sensor thread only ends with the service.
        let _ = self.sensors.send(request);
    }

    /// Asks the sensor thread for a snapshot at once, for Refresh or another GPU, so it's
    /// normally there by the next tick and their reset lands on the next frame (`display.md`
    /// S25, S26; owner, 2026-11-06); returns the request's number. The numbers are taken in
    /// order with what was sent before, so an answer to the newest request also follows the
    /// choices sent before any other.
    fn ask_snapshot(&self) -> u64 {
        let id = self.asked.fetch_add(1, Ordering::AcqRel) + 1;
        self.to_sensors(SensorRequest::Snapshot(id));
        id
    }

    /// Posts a readings override, or its end; returns its number.
    fn post_override(&self, readings: Option<Snapshot>) -> u64 {
        let id = self.overrides.fetch_add(1, Ordering::Relaxed) + 1;
        self.apply.merge(
            Apply {
                readings: Some(Override { id, readings }),
                ..Apply::default()
            },
            Apply::then,
        );
        id
    }

    /// Waits until the engine took override `id`, or a newer one; returns that tick.
    async fn adopted(&self, id: u64) -> u64 {
        let mut seen = self.pulse.count();
        loop {
            if let Some((taken, tick)) = read(&self.status).adopted
                && taken >= id
            {
                return tick;
            }
            seen = self.pulse.after(seen).await;
        }
    }

    /// `Watch()` or `WatchFrames()`: registers the caller for `what`, within the caps.
    async fn add_watch(&self, header: &Header<'_>, call: &str, what: Watch) -> Result<(), Error> {
        let sender = self.reader(header, call).await?;
        let user = match self.credentials.of(&sender).await {
            Ok(Identity {
                user: Some(user), ..
            }) => user,
            _ => {
                return Err(self
                    .refused(
                        call,
                        &sender,
                        Error::NotAuthorized("the bus doesn't say whose the caller is".into()),
                    )
                    .await);
            }
        };
        let added = lock(&self.watchers)
            .add(&sender, user, what)
            .map_err(Error::TooManyWatchers);
        self.logged(call, &sender, added).await?;
        // A caller that left the bus before it was added would stay: its NameOwnerChanged came
        // first.
        if let Ok(name) = BusName::try_from(sender.as_str())
            && let Ok(false) = self.dbus.name_has_owner(name).await
        {
            lock(&self.watchers).remove(&sender);
        }
        if matches!(what, Watch::Frames) {
            // A new frame watcher gets the whole `Readings` in the next `StateChanged`.
            self.pulse.send();
        }
        Ok(())
    }

    /// Checks each watcher for `use` again; returns those that pass again after failing, which
    /// get the whole state.
    async fn check_watchers(&self) -> Vec<String> {
        let names = lock(&self.watchers).names();
        let mut again = Vec::new();
        for name in names {
            let allowed = matches!(self.recheck(&name, Action::Use).await, Ok(true));
            match lock(&self.watchers).checked(&name, allowed) {
                Checked::Again => {
                    self.journal.write(
                        Priority::Info,
                        &format!("watcher {name} passes polkit's check again"),
                    );
                    again.push(name);
                }
                Checked::Failed => self.journal.write(
                    Priority::Notice,
                    &format!(
                        "watcher {name} no longer passes polkit's check: skipped until it does"
                    ),
                ),
                Checked::Same => {}
            }
        }
        again
    }
}

/// The state the service tells its clients (`docs/spec/dbus.md`, State); `audio_connected` while a
/// helper's pipe is attached.
fn state_of(settings: &Settings, status: &Status, audio_connected: bool) -> State {
    let (connected, cooler) = cooler_state(status);
    let mode = shown_mode(settings);
    State {
        mode: Some(u32::from(mode.number())),
        rotation: Some(settings.rotation),
        temperature_unit: Some(settings.temperature_unit.into()),
        cooler_connected: Some(connected),
        cooler_state: Some(cooler),
        available_modes: Some(status.availability.modes.clone()),
        unavailable_reasons: Some(
            status
                .availability
                .reasons
                .iter()
                .map(|(mode, why)| (*mode, why.clone()))
                .collect(),
        ),
        gpus: Some(
            status
                .gpus
                .iter()
                .map(|gpu| odc_ipc::Gpu {
                    pci: gpu.pci.to_string(),
                    driver: gpu.driver.clone(),
                    vendor: gpu.vendor.unwrap_or(0),
                    device: gpu.device.unwrap_or(0),
                    has_rule: has_gpu_rule(&gpu.driver),
                    kind: match &gpu.kind {
                        odc_sensors::GpuKind::Dedicated => odc_ipc::GpuKind::Dedicated,
                        odc_sensors::GpuKind::Integrated => odc_ipc::GpuKind::Integrated,
                        odc_sensors::GpuKind::Unknown(odc_sensors::Unknown::QueryFailed {
                            ..
                        }) => odc_ipc::GpuKind::QueryFailed,
                        odc_sensors::GpuKind::Unknown(_) => odc_ipc::GpuKind::Unknown,
                    },
                })
                .collect(),
        ),
        chosen_gpu: Some(settings.gpu_choice.clone().unwrap_or_default()),
        gpu_in_use: Some(
            choose(
                &status.gpus,
                settings
                    .gpu_choice
                    .as_deref()
                    .and_then(|pci| pci.parse::<PciAddr>().ok()),
            )
            .map(|gpu| gpu.pci.to_string())
            .unwrap_or_default(),
        ),
        music_peaks: Some(settings.music_peaks),
        music_bar_fall: Some(settings.music_bar_fall.into()),
        music_peak_fall: Some(settings.music_peak_fall.into()),
        readings: Some(status.readings()),
        use_system_theme: Some(settings.use_system_theme),
        dark_theme: Some(settings.dark_theme),
        window_opacity: Some(settings.window_opacity.into()),
        window_corners: Some(settings.window_corners.into()),
        audio_connected: Some(audio_connected),
        audio_wanted: Some(takes_sound(mode)),
    }
}

/// `CoolerConnected` and `CoolerState`, from the last write (owner, 2026-10-27; solution review
/// P5-02), or the release.
fn cooler_state(status: &Status) -> (bool, CoolerState) {
    if status.released {
        return (false, CoolerState::Released);
    }
    match &status.link {
        Some(Link::Connected) => (true, CoolerState::Connected),
        Some(Link::Disconnected(Reason::NotFound)) | None => (false, CoolerState::NotFound),
        Some(Link::Disconnected(Reason::NoAccess { .. })) => (false, CoolerState::NoAccess),
        Some(Link::Disconnected(Reason::WriteFailed { .. })) => (false, CoolerState::WriteFailed),
    }
}

/// `Diagnostics()`: each metric, in the spec's order, with its source and its state (owner,
/// 2026-10-29).
fn diagnostics(status: &Status) -> Vec<(String, String, String)> {
    Metric::ALL
        .into_iter()
        .map(|metric| {
            let source = status
                .bindings
                .iter()
                .find(|(m, _)| *m == metric)
                .and_then(|(_, binding)| match binding {
                    Binding::Bound(source) => Some(source.clone()),
                    Binding::Unbound(_) => None,
                })
                .unwrap_or_default();
            let state = match status.snapshot.as_ref().map(|s| s.get(metric)) {
                Some(Reading::Value(_)) => "ok".to_owned(),
                Some(Reading::Unavailable(reason)) => reason.to_string(),
                None => Unavailable::NotYet.to_string(),
            };
            (metric.spec_name().to_owned(), source, state)
        })
        .collect()
}

/// `OverrideReadings`' arguments as readings: all seven metrics, each in exactly one map, by the
/// spec's names (owner, 2026-10-29).
fn overridden(
    values: &HashMap<String, (i64, u64)>,
    unavailable: &HashMap<String, String>,
) -> Result<Snapshot, Error> {
    let mut readings: HashMap<Metric, Reading> = HashMap::new();
    let metric = |name: &str| {
        within("a metric name", name, STRING_LIMIT)?;
        Metric::from_spec_name(name).ok_or_else(|| invalid(format!("no metric is called {name:?}")))
    };
    for (name, &(num, den)) in values {
        let exact =
            Exact::new(num, den).ok_or_else(|| invalid(format!("{name}: denominator 0")))?;
        readings.insert(metric(name)?, Reading::Value(exact));
    }
    for (name, kind) in unavailable {
        within("a reason", kind, STRING_LIMIT)?;
        let reason = Unavailable::from_kind(kind)
            .ok_or_else(|| invalid(format!("{name}: no reason kind {kind:?}")))?;
        if readings
            .insert(metric(name)?, Reading::Unavailable(reason))
            .is_some()
        {
            return Err(invalid(format!("{name} is given twice")));
        }
    }
    if let Some(missing) = Metric::ALL.iter().find(|m| !readings.contains_key(m)) {
        return Err(invalid(format!("{} is missing", missing.spec_name())));
    }
    Ok(Snapshot::new(|metric| {
        readings.remove(&metric).expect("every metric")
    }))
}

/// The main interface (`docs/spec/dbus.md`, Main interface). It has no properties: the state is
/// read with `GetState()`, and changes go to each watcher alone.
pub struct Main {
    shared: Arc<Shared>,
}

#[zbus::interface(
    name = "io.github.dtmarangoni.OpenDeepCool1",
    introspection_docs = false
)]
impl Main {
    async fn set_mode(&self, #[zbus(header)] header: Header<'_>, mode: u32) -> Result<(), Error> {
        let shared = &self.shared;
        let call = format!("SetMode({mode})");
        shared
            .change(&header, &call, || shared.set_mode(mode))
            .await
    }

    async fn rotate_screen(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        let shared = &self.shared;
        shared
            .change(&header, "RotateScreen", || {
                shared.save(|s| s.rotation = (s.rotation + 1) % 4)
            })
            .await
    }

    async fn set_rotation(
        &self,
        #[zbus(header)] header: Header<'_>,
        rotation: u8,
    ) -> Result<(), Error> {
        let shared = &self.shared;
        let call = format!("SetRotation({rotation})");
        shared
            .change(&header, &call, || {
                if rotation > 3 {
                    Err(invalid(format!("rotation {rotation} isn't 0 to 3")))
                } else {
                    shared.save(|s| s.rotation = rotation)
                }
            })
            .await
    }

    async fn set_temperature_unit(
        &self,
        #[zbus(header)] header: Header<'_>,
        unit: &str,
    ) -> Result<(), Error> {
        let shared = &self.shared;
        shared
            .change(&header, "SetTemperatureUnit", || {
                Shared::unit(unit).and_then(|unit| shared.save(|s| s.temperature_unit = unit))
            })
            .await
    }

    async fn choose_gpu(&self, #[zbus(header)] header: Header<'_>, pci: &str) -> Result<(), Error> {
        let shared = &self.shared;
        shared
            .change(&header, "ChooseGpu", || shared.choose_gpu(pci))
            .await
    }

    /// Fresh readings at once, and the picture from home; nothing is saved.
    async fn refresh(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        self.shared.changer(&header, "Refresh").await?;
        let asked = self.shared.ask_snapshot();
        self.shared.apply.merge(
            Apply {
                refresh: true,
                asked: Some(asked),
                ..Apply::default()
            },
            Apply::then,
        );
        Ok(())
    }

    /// The write end of a new pipe the service reads the session's sound from, only while a Music
    /// mode is shown; polkit's `feed-audio`. It isn't a change: a test session doesn't refuse it.
    /// polkit comes first, as for every call, so a caller it refuses isn't told whether a Music
    /// mode is shown, nor which mode is (`docs/spec/dbus.md`, Who may call).
    #[zbus(out_args("pipe"))]
    async fn attach_audio(&self, #[zbus(header)] header: Header<'_>) -> Result<OwnedFd, Error> {
        let call = "AttachAudio";
        let sender = sender(&header)?;
        self.shared.check(&sender, Action::FeedAudio, call).await?;
        let wanted = self
            .shared
            .wants_sound(&lock(&self.shared.settings).clone());
        self.shared.logged(call, &sender, wanted).await?;
        let identity = self
            .shared
            .credentials
            .of(&sender)
            .await
            .unwrap_or_default();
        let attached = self.shared.attach(&sender, &identity);
        self.shared.logged(call, &sender, attached).await
    }

    async fn set_music_peaks(
        &self,
        #[zbus(header)] header: Header<'_>,
        peaks: bool,
    ) -> Result<(), Error> {
        let shared = &self.shared;
        let call = format!("SetMusicPeaks({peaks})");
        shared
            .change(&header, &call, || shared.save(|s| s.music_peaks = peaks))
            .await
    }

    async fn set_music_bar_fall(
        &self,
        #[zbus(header)] header: Header<'_>,
        stop: &str,
    ) -> Result<(), Error> {
        let shared = &self.shared;
        shared
            .change(&header, "SetMusicBarFall", || {
                Shared::fall(stop).and_then(|fall| shared.save(|s| s.music_bar_fall = fall))
            })
            .await
    }

    async fn set_music_peak_fall(
        &self,
        #[zbus(header)] header: Header<'_>,
        stop: &str,
    ) -> Result<(), Error> {
        let shared = &self.shared;
        shared
            .change(&header, "SetMusicPeakFall", || {
                Shared::fall(stop).and_then(|fall| shared.save(|s| s.music_peak_fall = fall))
            })
            .await
    }

    async fn set_use_system_theme(
        &self,
        #[zbus(header)] header: Header<'_>,
        system: bool,
    ) -> Result<(), Error> {
        let shared = &self.shared;
        let call = format!("SetUseSystemTheme({system})");
        shared
            .change(&header, &call, || {
                shared.save(|s| s.use_system_theme = system)
            })
            .await
    }

    async fn set_dark_theme(
        &self,
        #[zbus(header)] header: Header<'_>,
        dark: bool,
    ) -> Result<(), Error> {
        let shared = &self.shared;
        let call = format!("SetDarkTheme({dark})");
        shared
            .change(&header, &call, || shared.save(|s| s.dark_theme = dark))
            .await
    }

    async fn set_window_opacity(
        &self,
        #[zbus(header)] header: Header<'_>,
        opacity: &str,
    ) -> Result<(), Error> {
        let shared = &self.shared;
        shared
            .change(&header, "SetWindowOpacity", || {
                Shared::window_opacity(opacity)
                    .and_then(|opacity| shared.save(|s| s.window_opacity = opacity))
            })
            .await
    }

    async fn set_window_corners(
        &self,
        #[zbus(header)] header: Header<'_>,
        corners: &str,
    ) -> Result<(), Error> {
        let shared = &self.shared;
        shared
            .change(&header, "SetWindowCorners", || {
                Shared::window_corners(corners)
                    .and_then(|corners| shared.save(|s| s.window_corners = corners))
            })
            .await
    }

    #[zbus(out_args("state"))]
    async fn get_state(
        &self,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<HashMap<String, OwnedVariant>, Error> {
        self.shared.reader(&header, "GetState").await?;
        Ok(self.shared.state().to_dict())
    }

    async fn watch(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        self.shared.add_watch(&header, "Watch", Watch::State).await
    }

    async fn unwatch(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        let sender = self.shared.reader(&header, "Unwatch").await?;
        lock(&self.shared.watchers).end(&sender, Watch::State);
        Ok(())
    }

    /// `Frame` for this caller from the next frame drawn (Phase 10); a second call changes
    /// nothing.
    async fn watch_frames(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        self.shared
            .add_watch(&header, "WatchFrames", Watch::Frames)
            .await
    }

    async fn unwatch_frames(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        let sender = self.shared.reader(&header, "UnwatchFrames").await?;
        lock(&self.shared.watchers).end(&sender, Watch::Frames);
        Ok(())
    }

    #[zbus(out_args("metrics"))]
    async fn diagnostics(
        &self,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<Vec<(String, String, String)>, Error> {
        self.shared.reader(&header, "Diagnostics").await?;
        Ok(diagnostics(&read(&self.shared.status)))
    }

    #[zbus(signal)]
    pub async fn state_changed(
        emitter: &SignalEmitter<'_>,
        changes: HashMap<String, OwnedVariant>,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    pub async fn frame(emitter: &SignalEmitter<'_>, pixels: Vec<u8>) -> zbus::Result<()>;

    #[zbus(signal)]
    pub async fn levels(emitter: &SignalEmitter<'_>, levels: Vec<f64>) -> zbus::Result<()>;
}

/// The dev interface (`docs/spec/dbus.md`, Dev interface), registered only with `--dev`.
pub struct Dev {
    shared: Arc<Shared>,
}

#[zbus::interface(
    name = "io.github.dtmarangoni.OpenDeepCool1.Dev",
    introspection_docs = false
)]
impl Dev {
    #[zbus(out_args("tick"))]
    async fn override_readings(
        &self,
        #[zbus(header)] header: Header<'_>,
        values: HashMap<String, (i64, u64)>,
        unavailable: HashMap<String, String>,
    ) -> Result<u64, Error> {
        let call = "OverrideReadings";
        let (sender, _) = self.shared.session(&header, call).await?;
        let readings = self
            .shared
            .logged(call, &sender, overridden(&values, &unavailable))
            .await?;
        let id = self.shared.post_override(Some(readings));
        Ok(self.shared.adopted(id).await)
    }

    /// Samples from this pipe replace the session's sound until `ClearOverride()` or the end of
    /// the session (Phase 9 plan, Task 3).
    async fn override_audio(
        &self,
        #[zbus(header)] header: Header<'_>,
        pipe: OwnedFd,
    ) -> Result<(), Error> {
        let call = "OverrideAudio";
        let (sender, _) = self.shared.session(&header, call).await?;
        let result = self
            .shared
            .audio
            .override_with(pipe.into())
            .map_err(|e| Error::Failed(format!("the sound can't be read: {e}")));
        self.shared.logged(call, &sender, result).await?;
        self.shared.journal.write(
            Priority::Notice,
            &format!("the sound is overridden by the test session of {sender}"),
        );
        Ok(())
    }

    /// Ends both overrides, the readings' and the sound's.
    async fn clear_override(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        self.shared.session(&header, "ClearOverride").await?;
        self.shared.audio.clear_override();
        let id = self.shared.post_override(None);
        self.shared.adopted(id).await;
        Ok(())
    }

    async fn begin_test(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        let call = "BeginTest";
        let (sender, dev) = self.shared.dev_caller(&header, call).await?;
        // The session's lock is let go before the refusal's line, which asks the bus.
        let began = {
            let mut session = lock(&dev.session);
            match session.as_deref() {
                Some(holder) if holder == sender => return Ok(()),
                Some(_) => false,
                None => {
                    *session = Some(sender.clone());
                    true
                }
            }
        };
        if !began {
            return Err(self
                .shared
                .refused(call, &sender, Error::Busy(BUSY.into()))
                .await);
        }
        dev.durations.clear();
        dev.recording.begin_session();
        self.shared.journal.write(
            Priority::Notice,
            &format!("a test session began, held by {sender}"),
        );
        Ok(())
    }

    async fn end_test(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        let (sender, dev) = self.shared.session(&header, "EndTest").await?;
        self.shared.end_session(dev);
        self.shared.journal.write(
            Priority::Notice,
            &format!("the test session of {sender} ended"),
        );
        Ok(())
    }

    /// Each frame write's and each snapshot's duration in µs since the session began, the newest
    /// 100 000 of each (owner, 2026-11-04). It needs the test session.
    #[zbus(out_args("writes", "snapshots"))]
    async fn durations(
        &self,
        #[zbus(header)] header: Header<'_>,
    ) -> Result<(Vec<u64>, Vec<u64>), Error> {
        let (_, dev) = self.shared.session(&header, "Durations").await?;
        Ok(dev.durations.lists())
    }

    /// Closes the cooler until the session ends (owner, 2026-10-29); returns once the device
    /// thread let it go.
    async fn release_cooler(&self, #[zbus(header)] header: Header<'_>) -> Result<(), Error> {
        let (_, dev) = self.shared.session(&header, "ReleaseCooler").await?;
        dev.released.store(true, Ordering::Relaxed);
        let _ = self.shared.device.send(DeviceControl::Release);
        let mut seen = self.shared.pulse.count();
        while !read(&self.shared.status).released {
            seen = self.shared.pulse.after(seen).await;
        }
        Ok(())
    }
}

/// Which bus the service serves on.
pub enum Bus {
    System,
    /// A private bus, for the tests.
    Address(String),
}

/// Who answers the checks.
pub enum Checks {
    /// polkit, and the bus's own credentials.
    Polkit,
    /// Given ones: the tests' fakes.
    Given {
        authorizer: Box<dyn Authorizer>,
        credentials: Box<dyn Credentials>,
    },
}

/// What the D-Bus side starts with.
pub struct Parts {
    pub bus: Bus,
    /// How long each D-Bus call of the service's own may wait for its answer: [`CALL_LIMIT`], or a
    /// shorter limit in a test.
    pub call_limit: Duration,
    pub checks: Checks,
    pub store: SettingsStore,
    /// The saved settings, as loaded.
    pub settings: Settings,
    pub status: Arc<RwLock<Status>>,
    pub apply: Arc<Slot<Apply>>,
    pub device: Sender<DeviceControl>,
    /// The sensor thread's requests: the GPU chosen, and the snapshots Refresh and another GPU ask
    /// for.
    pub sensors: Sender<SensorRequest>,
    pub pulse: Arc<Pulse>,
    /// The frames the engine draws, for the `Frame` watchers (Phase 10).
    pub frames: FrameTap,
    /// The levels the engine analysed in a Music mode, for the `Levels` watchers.
    pub levels: LevelTap,
    pub journal: Arc<dyn Journal>,
    /// With `--dev`: the service's group, the recording, and the threads' durations.
    pub dev: Option<(u32, RecordingHandle, Arc<Durations>)>,
    /// The sound the engine hears, which `AttachAudio()` and `OverrideAudio()` feed.
    pub audio: Arc<PipeAudio>,
    /// The watchdog's record of progress, which the D-Bus side's check each second feeds.
    pub progress: Arc<Progress>,
    /// The time the refused calls' lines are counted by, a minute for each caller: the system's
    /// clock, or a test's fake one.
    pub clock: Arc<dyn Clock + Send + Sync>,
}

/// The running D-Bus side: its thread, inside one `zbus::block_on` call, and its timer.
pub struct Side {
    stop: Arc<AtomicBool>,
    pulse: Arc<Pulse>,
    threads: Vec<JoinHandle<()>>,
}

impl Side {
    /// Starts the D-Bus side; returns once the bus name is owned, so `READY=1` can follow.
    ///
    /// # Errors
    ///
    /// When the bus can't be reached, or the name is taken.
    pub fn start(parts: Parts) -> Result<Side, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let pulse = Arc::clone(&parts.pulse);
        let (ready, started) = mpsc::channel();
        let serving = {
            let stop = Arc::clone(&stop);
            thread::Builder::new()
                .name("dbus".into())
                .spawn(move || zbus::block_on(serve(parts, &ready, &stop)))
                .map_err(|e| e.to_string())?
        };
        let timer = {
            let (stop, pulse) = (Arc::clone(&stop), Arc::clone(&pulse));
            thread::Builder::new()
                .name("dbus-timer".into())
                .spawn(move || {
                    while !stop.load(Ordering::Relaxed) {
                        thread::sleep(CHECK_EVERY);
                        pulse.send();
                    }
                })
                .map_err(|e| e.to_string())?
        };
        let side = Side {
            stop,
            pulse,
            threads: vec![serving, timer],
        };
        match started.recv_timeout(START_TIMEOUT) {
            Ok(Ok(())) => Ok(side),
            Ok(Err(why)) => Err(why),
            Err(_) => Err("the bus didn't answer in time".into()),
        }
    }

    /// Stops serving: the name and the connection go. Dropping the side does the same.
    pub fn stop(self) {}
}

impl Drop for Side {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.pulse.send();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// The D-Bus side's one `block_on` future: the connection, the interfaces, the subscriptions,
/// the name, then the watchers' signals, the names that leave the bus and the wake-ups, until the
/// service stops, or the bus connection ends, which ends the service ([`lost`]).
async fn serve(parts: Parts, ready: &Sender<Result<(), String>>, stop: &AtomicBool) {
    let (conn, shared, names, sleep) = match set_up(parts).await {
        Ok(set) => set,
        Err(e) => {
            let _ = ready.send(Err(e.to_string()));
            return;
        }
    };
    let _ = ready.send(Ok(()));
    let tasks: Vec<Pin<Box<dyn Future<Output = ()> + Send + '_>>> = vec![
        Box::pin(tell_watchers(&shared, &conn, stop)),
        Box::pin(tell_frame_watchers(&shared, &conn, stop)),
        Box::pin(tell_level_watchers(&shared, &conn, stop)),
        Box::pin(names.run(|name| shared.gone(name))),
        Box::pin(sleep.run(|| shared.woke())),
    ];
    first_of(tasks).await;
    if !stop.load(Ordering::Relaxed) {
        lost(&shared);
    }
    // The interfaces hold users of the connection; without them, it closes.
    let server = conn.object_server();
    let _ = server.remove::<Main, _>(OBJECT_PATH).await;
    let _ = server.remove::<Dev, _>(DEV_PATH).await;
}

/// The bus connection ended while the service wasn't stopping: an outside event, not a bug, so
/// the service ends with an error line and a failure exit, which systemd restarts as it restarts
/// a crash (`Restart=on-failure`), with no core dump; a panic stays for a bug (owner, 2026-12-04;
/// Phase 12 plan D14; architecture review ARC-05). It ends from this thread: the main thread
/// waits for a signal that won't come. Nothing is left to save, since the settings are stored at
/// each change, but the dev copy's recording, which is flushed first.
fn lost(shared: &Shared) -> ! {
    if let Some(dev) = &shared.dev {
        dev.recording.flush();
    }
    shared.journal.write(
        Priority::Error,
        "the bus connection ended: the service ends with a failure, so that systemd starts it again",
    );
    // `ExitCode::FAILURE`, as `main` returns for its other failures. The standard library lets
    // one thread at a time exit (its `process::exit`, "Safe interop with C code").
    std::process::exit(1)
}

async fn set_up(parts: Parts) -> zbus::Result<(Connection, Arc<Shared>, NameWatch, SleepWatch)> {
    let conn = match parts.bus {
        Bus::System => connection::Builder::system(),
        Bus::Address(address) => connection::Builder::address(address.as_str()),
    }
    .method_timeout(parts.call_limit)
    .build()
    .await?;
    let (authorizer, credentials): (Box<dyn Authorizer>, Box<dyn Credentials>) = match parts.checks
    {
        Checks::Polkit => (
            Box::new(PolkitAuthorizer::new(&conn).await?),
            Box::new(BusCredentials::new(&conn).await?),
        ),
        Checks::Given {
            authorizer,
            credentials,
        } => (authorizer, credentials),
    };
    let shared = Arc::new(Shared {
        store: parts.store,
        settings: Mutex::new(parts.settings),
        status: parts.status,
        apply: parts.apply,
        device: parts.device,
        sensors: parts.sensors,
        asked: AtomicU64::new(0),
        authorizer,
        credentials,
        dbus: DBusProxy::new(&conn).await?,
        watchers: Mutex::new(Watchers::default()),
        pulse: parts.pulse,
        frames: parts.frames,
        levels: parts.levels,
        journal: parts.journal,
        dev: parts
            .dev
            .map(|(group, recording, durations)| DevSide::new(group, recording, durations)),
        overrides: AtomicU64::new(0),
        audio: parts.audio,
        progress: parts.progress,
        refusals: Mutex::new(Refusals::default()),
        clock: parts.clock,
    });
    let server = conn.object_server();
    server
        .at(
            OBJECT_PATH,
            Main {
                shared: Arc::clone(&shared),
            },
        )
        .await?;
    if shared.dev.is_some() {
        server
            .at(
                DEV_PATH,
                Dev {
                    shared: Arc::clone(&shared),
                },
            )
            .await?;
    }
    // Subscribed before the name is taken, so nothing is missed.
    let names = NameWatch::subscribe(&conn).await?;
    let sleep = SleepWatch::subscribe(&conn).await?;
    conn.request_name(BUS_NAME).await?;
    Ok((conn, shared, names, sleep))
}

/// Polls every task until the first one ends: the D-Bus side runs its tasks side by side with no
/// async library of its own.
async fn first_of(mut tasks: Vec<Pin<Box<dyn Future<Output = ()> + Send + '_>>>) {
    poll_fn(|cx| {
        for task in &mut tasks {
            if task.as_mut().poll(cx).is_ready() {
                return Poll::Ready(());
            }
        }
        Poll::Pending
    })
    .await;
}

/// Sends each watcher the keys that changed, at every pulse: the status changed, a setting was
/// saved, or a second passed, when every watcher is checked again and the lines that count the
/// refusals left out are written. A watcher that passes again gets the whole state; one that
/// fails gets nothing (owner, 2026-10-26). The check each second is the D-Bus side's progress for
/// the watchdog, from its start and at the end of each polkit check in it, so a D-Bus side that
/// stops, here or anywhere on its thread, ends in a restart (owner, 2026-12-04; Phase 12 plan
/// D14).
async fn tell_watchers(shared: &Shared, conn: &Connection, stop: &AtomicBool) {
    let mut sent = shared.state();
    // The frame watchers that already have the current `Readings`.
    let mut with_readings: HashSet<String> = HashSet::new();
    let mut seen = shared.pulse.count();
    let mut check_at = Instant::now() + CHECK_EVERY;
    shared.progress.dbus(Instant::now());
    loop {
        seen = shared.pulse.after(seen).await;
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let again = if Instant::now() >= check_at {
            check_at = Instant::now() + CHECK_EVERY;
            shared.progress.dbus(Instant::now());
            shared.left_out();
            shared.check_audio().await;
            shared.check_watchers().await
        } else {
            Vec::new()
        };
        let state = shared.state();
        let changes = state.changed_since(&sent);
        let (watchers, frame_watchers) = {
            let list = lock(&shared.watchers);
            (list.allowed(Watch::State), list.allowed(Watch::Frames))
        };
        // A frame watcher that left, or failed its check, is sent the whole `Readings` again when
        // it is back.
        with_readings.retain(|name| frame_watchers.contains(name));
        for name in watchers {
            let mut send = if again.contains(&name) {
                state.clone()
            } else {
                changes.clone()
            };
            // The readings change every second: only a watcher of frames, such as the settings
            // app, is sent them (`docs/spec/dbus.md`, State, `Readings`), the whole of them the
            // first time, whatever changed. The watcher counts as having them only once a signal
            // that carries them has gone out.
            if frame_watchers.contains(&name) {
                if !with_readings.contains(&name) {
                    send.readings.clone_from(&state.readings);
                }
            } else {
                send.readings = None;
            }
            if send.is_empty() {
                continue;
            }
            let has_readings = send.readings.is_some();
            if signal(conn, &name, send.to_dict()).await && has_readings {
                with_readings.insert(name);
            }
        }
        sent = state;
    }
}

/// Sends each frame watcher the frame the engine drew whenever it differs from the last that
/// watcher got: a new watcher gets the next frame drawn, within a tick, and then only changes
/// (`docs/spec/dbus.md`, `Frame`). One that fails its check gets nothing until it passes again,
/// and then the next frame.
async fn tell_frame_watchers(shared: &Shared, conn: &Connection, stop: &AtomicBool) {
    let mut sent: HashMap<String, Frame> = HashMap::new();
    let mut seen = shared.frames.pulse.count();
    loop {
        seen = shared.frames.pulse.after(seen).await;
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let Some(frame) = shared.frames.newest.take() else {
            continue;
        };
        let watchers = lock(&shared.watchers).allowed(Watch::Frames);
        sent.retain(|name, _| watchers.contains(name));
        for name in watchers {
            if sent.get(&name) == Some(&frame) {
                continue;
            }
            sent.insert(name.clone(), frame);
            signal_frame(conn, &name, frame_pixels(&frame)).await;
        }
    }
}

/// Sends each frame watcher the levels the engine analysed, once per tick in a Music mode, while a
/// helper's sound is attached and the watcher passes its one-second check (`docs/spec/dbus.md`,
/// `Levels`; Phase 11a Task 13). A watcher that fails its check gets nothing until it passes
/// again; none is sent outside a Music mode (the engine posts none), or with no sound attached.
async fn tell_level_watchers(shared: &Shared, conn: &Connection, stop: &AtomicBool) {
    let mut seen = shared.levels.pulse.count();
    loop {
        seen = shared.levels.pulse.after(seen).await;
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let Some(levels) = shared.levels.newest.take() else {
            continue;
        };
        // The analysis keeps every level finite and within 0 to 1; the contract's own check is
        // the last before the bus.
        if shared.audio.holder().is_none() || levels_from(&levels).is_none() {
            continue;
        }
        let watchers = lock(&shared.watchers).allowed(Watch::Frames);
        for name in watchers {
            signal_levels(conn, &name, levels.to_vec()).await;
        }
    }
}

/// An emitter of the main interface's signals addressed to the watcher `to` alone: the bus
/// delivers such a signal to that connection only (D-Bus specification, Message Bus Message
/// Routing). `None` when `to` isn't a bus name. A watcher that just left misses nothing it could
/// read, so the signals' own errors are dropped.
fn emitter_to<'a>(conn: &Connection, to: &'a str) -> Option<SignalEmitter<'a>> {
    let destination = BusName::try_from(to).ok()?;
    let emitter = SignalEmitter::new(conn, OBJECT_PATH).ok()?;
    Some(emitter.set_destination(destination))
}

/// `Levels`, addressed to one frame watcher.
async fn signal_levels(conn: &Connection, to: &str, levels: Vec<f64>) {
    if let Some(emitter) = emitter_to(conn, to) {
        let _ = Main::levels(&emitter, levels).await;
    }
}

/// `Frame`, addressed to one frame watcher.
async fn signal_frame(conn: &Connection, to: &str, pixels: Vec<u8>) {
    if let Some(emitter) = emitter_to(conn, to) {
        let _ = Main::frame(&emitter, pixels).await;
    }
}

/// `StateChanged`, addressed to one watcher; whether it went out.
async fn signal(conn: &Connection, to: &str, changes: HashMap<String, OwnedVariant>) -> bool {
    match emitter_to(conn, to) {
        Some(emitter) => Main::state_changed(&emitter, changes).await.is_ok(),
        None => false,
    }
}

/// The bus's `NameOwnerChanged`: a watcher, or a test session's holder, whose connection closed.
struct NameWatch {
    stream: MessageStream,
}

/// The bus itself, which alone sends `NameOwnerChanged`.
const BUS_DRIVER: &str = "org.freedesktop.DBus";

impl NameWatch {
    async fn subscribe(conn: &Connection) -> zbus::Result<NameWatch> {
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(BUS_DRIVER)
            .interface(BUS_DRIVER)
            .member("NameOwnerChanged")
            .build()?;
        Ok(NameWatch {
            stream: MessageStream::for_match_rule(rule, conn, None).await?,
        })
    }

    /// Calls `gone` for each unique name that leaves the bus. A look-alike addressed to the
    /// service from another connection is ignored: only the bus sends the real one.
    async fn run(mut self, gone: impl Fn(&str)) {
        while let Some(message) = next(&mut self.stream).await {
            let Ok(message) = message else {
                continue;
            };
            if message.header().sender().map(|s| s.as_str()) != Some(BUS_DRIVER) {
                continue;
            }
            let Ok((name, _, new_owner)) = message.body().deserialize::<(String, String, String)>()
            else {
                continue;
            };
            if name.starts_with(':') && new_owner.is_empty() {
                gone(&name);
            }
        }
    }
}
