//! The client (Phase 10 plan, Task 4; `docs/design/settings-app.md`, Talking to the service): the
//! app's side of `odc-ipc`, on the D-Bus system bus, or on the bus `--service-address` names for
//! the tests. zbus 6's default runtime runs a connection built outside `zbus::block_on`, as the
//! app's are, on a helper thread of its own (zbus 6.2 README, Compatibility with async runtimes),
//! so the app awaits its replies and signals on GLib's main loop, where the window lives, with no
//! thread or channel of the app's own (decisions log D45, whose "two threads" the zbus 6 README
//! no longer says).
//!
//! It watches the state (`Watch()`), then reads all of it (`GetState()`), merges each
//! `StateChanged` in the order they arrive, and does both again whenever the service's name gets
//! a new owner, the window becomes active, or the app's logind session turns active, one at a
//! time and never polling. Frames are watched while the window is mapped. The Start at boot
//! switch reads systemd at the same moments ([`crate::startup`]), on the same system bus and on
//! the user's own manager's.
//!
//! The loop that takes the service's signals never waits for a reply (code review CRV-03): zbus
//! stops reading a connection while one of its streams holds the most messages it keeps (64) and
//! nobody takes them, so a loop that waited for `GetState()` while frames came ahead of the answer
//! would wait for good. The reads run beside it, and a `StateChanged` that comes during one is
//! kept and merged after the state it reads, in its order, so a change newer than that state is
//! never lost under it.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::future::poll_fn;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::Poll;

use futures_core::Stream;
use gtk::glib;
use odc_ipc::{
    BUS_NAME, Error, INTERFACE, OBJECT_PATH, OpenDeepCoolProxy, State, StateError,
    frame_from_pixels, levels_from,
};
use zbus::fdo::DBusProxy;
use zbus::message::Type;
use zbus::names::BusName;
use zbus::wire::{OwnedObjectPath, OwnedVariant};
use zbus::{Connection, MatchRule, Message, MessageStream};

use crate::boot::{Boot, Known};
use crate::model::reason_text;
use crate::startup::{self, Startup};
use crate::ui::window::Window;
use crate::ui::{Reason, Refused, Request};

const BUS_DRIVER: &str = "org.freedesktop.DBus";
const LOGIND: &str = "org.freedesktop.login1";

/// Where the client connects: the system bus, or `--service-address`; the user's own manager's
/// bus, the session bus, or `--user-bus-address`; and `pkexec`, or `--pkexec` (the tests).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Places {
    pub system: Option<String>,
    pub user: Option<String>,
    pub pkexec: PathBuf,
}

/// The service's proxy, which holds the connection.
struct Bus {
    service: OpenDeepCoolProxy<'static>,
}

/// The client; the window's requests reach it through [`Client::sink`].
#[derive(Default)]
pub struct Client {
    window: OnceCell<Window>,
    bus: OnceCell<Bus>,
    /// The service's unique name, while it's on the bus: only its signals count.
    owner: RefCell<Option<String>>,
    /// The state, merged from `GetState()` and every `StateChanged` since.
    state: RefCell<Option<State>>,
    /// The window is mapped: frames are wanted.
    frames: Cell<bool>,
    /// A connect runs; another was asked meanwhile.
    connecting: Cell<bool>,
    again: Cell<bool>,
    /// What `StateChanged` brought while a connect ran, merged after the state it reads.
    waiting: RefCell<Waiting>,
    /// `--frame-log`: each frame the service sends is added to it (decisions log D84).
    frame_log: RefCell<Option<File>>,
    /// The Start at boot switch's side.
    startup: OnceCell<Rc<Startup>>,
}

/// How a state dictionary is read: as `odc-ipc` reads it, except that a `CoolerState` the app
/// doesn't know is left out, and the window shows that as `not-found` (decisions log D33).
fn read_state(mut dict: HashMap<String, OwnedVariant>) -> Result<(State, bool), StateError> {
    match State::from_dict(&dict) {
        Err(StateError::BadValue("CoolerState", _)) => {
            dict.remove("CoolerState");
            State::from_dict(&dict).map(|state| (state, true))
        }
        other => other.map(|state| (state, false)),
    }
}

/// The keys of the `StateChanged` signals that came while a connect ran, each later one over the
/// earlier (CRV-03). Merging them into the state the connect read gives what merging each in its
/// order would, and it keeps one state's worth however long the connect waits.
#[derive(Default)]
struct Waiting {
    changes: State,
    /// The last `CoolerState` among them was one this app doesn't know (decisions log D33).
    unknown_cooler: bool,
}

impl Waiting {
    /// One more signal's keys, after those kept.
    fn add(&mut self, changes: State, unknown_cooler: bool) {
        if unknown_cooler {
            self.changes.cooler_state = None;
            self.unknown_cooler = true;
        } else if changes.cooler_state.is_some() {
            self.unknown_cooler = false;
        }
        self.changes.merge(changes);
    }

    fn is_empty(&self) -> bool {
        self.changes.is_empty() && !self.unknown_cooler
    }
}

/// Merges a `StateChanged`'s keys into `state`, a `CoolerState` this app doesn't know left out
/// (D33).
fn merge_into(state: &mut State, changes: State, unknown_cooler: bool) {
    state.merge(changes);
    if unknown_cooler {
        state.cooler_state = None;
    }
}

/// Why the service refused, as the window says it.
fn reason(error: &Error) -> Reason {
    match error {
        Error::NotAuthorized(_) => Reason::NotAuthorized,
        Error::ModeUnavailable(text) => Reason::Message(reason_text(text)),
        Error::NotYetAvailable(text)
        | Error::InvalidArgument(text)
        | Error::TooManyWatchers(text)
        | Error::Busy(text)
        | Error::AudioNotWanted(text)
        | Error::Failed(text) => Reason::Message(text.clone()),
        Error::ZBus(error) => Reason::Message(error.to_string()),
    }
}

/// Whether `error` says nobody owns the service's name.
fn no_service(error: &Error) -> bool {
    match error {
        Error::ZBus(zbus::Error::MethodError(name, _, _)) => {
            matches!(
                name.as_str(),
                "org.freedesktop.DBus.Error.ServiceUnknown"
                    | "org.freedesktop.DBus.Error.NameHasNoOwner"
            )
        }
        _ => false,
    }
}

/// The next message `stream` brings, skipping any that couldn't be read; none once it ends.
pub(crate) async fn next(stream: &mut MessageStream) -> Option<Message> {
    loop {
        match poll_fn(|cx| Pin::new(&mut *stream).poll_next(cx)).await {
            Some(Ok(message)) => return Some(message),
            // A message that couldn't be read is skipped.
            Some(Err(_)) => continue,
            None => return None,
        }
    }
}

fn signal(
    sender: &'static str,
    path: &'static str,
    interface: &'static str,
    member: &'static str,
) -> zbus::match_rule::Builder<'static> {
    MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(sender)
        .path(path)
        .interface(interface)
        .member(member)
}

/// What a stream brought.
enum Event {
    State(Message),
    Frame(Message),
    Levels(Message),
    Owner(Message),
    Session(Message),
    Closed,
}

impl Client {
    pub fn new() -> Rc<Client> {
        Rc::new(Client::default())
    }

    /// Where the window sends its requests.
    pub fn sink(self: &Rc<Self>) -> impl Fn(Request) + 'static {
        let weak = Rc::downgrade(self);
        move |request| {
            if let Some(client) = weak.upgrade() {
                client.request(request);
            }
        }
    }

    /// Adds each frame the service sends to `path`, one line each: the time it came, in
    /// nanoseconds of `CLOCK_MONOTONIC` as the dev recording's, and its 196 dots as `0` and `1`,
    /// row by row (`--frame-log`, for the end-to-end run's comparison; decisions log D84).
    ///
    /// # Errors
    ///
    /// When the file can't be opened.
    pub fn log_frames(&self, path: &Path) -> io::Result<()> {
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        *self.frame_log.borrow_mut() = Some(file);
        Ok(())
    }

    /// Connects where `places` says, and serves `window` from then on.
    pub fn start(self: &Rc<Self>, window: Window, places: Places) {
        if self.window.set(window).is_err() {
            return;
        }
        let client = Rc::clone(self);
        glib::spawn_future_local(async move {
            if let Err(error) = client.run(places).await {
                eprintln!("opendeepcool: the bus: {error}");
                // Without the bus, systemd can't be read either.
                client.window().boot(Boot {
                    known: Known::Failed,
                    ..Boot::default()
                });
                client.window().down();
            }
        });
    }

    fn window(&self) -> &Window {
        self.window.get().expect("a window")
    }

    fn request(self: &Rc<Self>, request: Request) {
        match request {
            Request::WatchFrames(on) => {
                self.frames.set(on);
                let client = Rc::clone(self);
                glib::spawn_future_local(async move { client.watch_frames().await });
            }
            Request::Reconnect => {
                self.spawn_connect();
                if let Some(startup) = self.startup.get() {
                    startup.spawn_read();
                }
            }
            Request::StartAtBoot(on) => {
                if let Some(startup) = self.startup.get() {
                    startup.flip(on);
                }
            }
            Request::SetMode(mode) => {
                self.change(move |service| async move { service.set_mode(mode).await })
            }
            Request::SetTemperatureUnit(unit) => self.change(move |service| async move {
                service.set_temperature_unit(unit.as_str()).await
            }),
            Request::SetRotation(rotation) => {
                self.change(move |service| async move { service.set_rotation(rotation).await })
            }
            Request::ChooseGpu(pci) => {
                self.change(move |service| async move { service.choose_gpu(&pci).await })
            }
            Request::SetUseSystemTheme(on) => {
                self.change(move |service| async move { service.set_use_system_theme(on).await })
            }
            Request::SetDarkTheme(on) => {
                self.change(move |service| async move { service.set_dark_theme(on).await })
            }
            Request::SetWindowOpacity(opacity) => self.change(move |service| async move {
                service.set_window_opacity(opacity.as_str()).await
            }),
            Request::SetWindowCorners(corners) => self.change(move |service| async move {
                service.set_window_corners(corners.as_str()).await
            }),
            Request::SetMusicPeaks(on) => {
                self.change(move |service| async move { service.set_music_peaks(on).await })
            }
            Request::SetMusicBarFall(stop) => self.change(move |service| async move {
                service.set_music_bar_fall(stop.as_str()).await
            }),
            Request::SetMusicPeakFall(stop) => self.change(move |service| async move {
                service.set_music_peak_fall(stop.as_str()).await
            }),
            Request::Refresh => {
                let client = Rc::clone(self);
                glib::spawn_future_local(async move {
                    let Some(bus) = client.bus.get() else {
                        return;
                    };
                    match bus.service.refresh().await {
                        Ok(()) => client.window().refreshed(),
                        Err(error) => client.window().refusal(Refused::Refresh, &reason(&error)),
                    }
                });
            }
        }
    }

    /// A change: the service's call, and the refusal shown if it refuses. The control shows the
    /// new value once `StateChanged` confirms it (Refused changes).
    fn change<F, Fut>(self: &Rc<Self>, call: F)
    where
        F: FnOnce(OpenDeepCoolProxy<'static>) -> Fut + 'static,
        Fut: std::future::Future<Output = Result<(), Error>>,
    {
        let client = Rc::clone(self);
        glib::spawn_future_local(async move {
            let Some(bus) = client.bus.get() else {
                return;
            };
            if let Err(error) = call(bus.service.clone()).await {
                client.window().refusal(Refused::Change, &reason(&error));
            }
        });
    }

    async fn run(self: &Rc<Self>, places: Places) -> zbus::Result<()> {
        let conn = match places.system {
            Some(address) => {
                zbus::connection::Builder::address(address.as_str())
                    .build()
                    .await?
            }
            None => Connection::system().await?,
        };
        // Subscribed first, so no change is missed.
        let mut states = MessageStream::for_match_rule(
            signal(BUS_NAME, OBJECT_PATH, INTERFACE, "StateChanged").build()?,
            &conn,
            None,
        )
        .await?;
        let mut frames = MessageStream::for_match_rule(
            signal(BUS_NAME, OBJECT_PATH, INTERFACE, "Frame").build()?,
            &conn,
            None,
        )
        .await?;
        let mut levels = MessageStream::for_match_rule(
            signal(BUS_NAME, OBJECT_PATH, INTERFACE, "Levels").build()?,
            &conn,
            None,
        )
        .await?;
        let mut owners = MessageStream::for_match_rule(
            signal(
                BUS_DRIVER,
                "/org/freedesktop/DBus",
                BUS_DRIVER,
                "NameOwnerChanged",
            )
            .arg(0, BUS_NAME)
            .build()?,
            &conn,
            None,
        )
        .await?;
        let session_path = startup::session_path(&conn).await;
        let mut session = match &session_path {
            Some(path) => self.session_stream(&conn, path).await,
            None => None,
        };
        let user = match places.user {
            Some(address) => {
                zbus::connection::Builder::address(address.as_str())
                    .build()
                    .await
            }
            None => Connection::session().await,
        };
        let user = user
            .map_err(|e| eprintln!("opendeepcool: the session bus: {e}"))
            .ok();
        let dbus = DBusProxy::new(&conn).await?;
        let owner = match BusName::try_from(BUS_NAME) {
            Ok(name) => dbus.get_name_owner(name).await.ok().map(|o| o.to_string()),
            Err(_) => None,
        };
        let service = OpenDeepCoolProxy::new(&conn).await?;
        let _ = self.bus.set(Bus { service });
        let owned = owner.is_some();
        *self.owner.borrow_mut() = owner;
        let startup = Startup::new(
            self.window().clone(),
            conn.clone(),
            user,
            session_path,
            places.pkexec,
        );
        // The first read of systemd, together with the first connection (Where its state comes
        // from).
        startup.owner(owned);
        let _ = self.startup.set(startup);
        // Beside the loop, which takes every signal meanwhile (CRV-03).
        self.spawn_connect();
        loop {
            let event = {
                let (mut state, mut frame, mut level, mut owner) = (
                    pin!(next(&mut states)),
                    pin!(next(&mut frames)),
                    pin!(next(&mut levels)),
                    pin!(next(&mut owners)),
                );
                let mut seat = session.as_mut().map(|s| Box::pin(next(s)));
                poll_fn(|cx| {
                    for (future, wrap) in [
                        (state.as_mut(), Event::State as fn(Message) -> Event),
                        (frame.as_mut(), Event::Frame),
                        (level.as_mut(), Event::Levels),
                        (owner.as_mut(), Event::Owner),
                    ] {
                        if let Poll::Ready(message) = future.poll(cx) {
                            return Poll::Ready(message.map_or(Event::Closed, wrap));
                        }
                    }
                    if let Some(seat) = seat.as_mut()
                        && let Poll::Ready(message) = seat.as_mut().poll(cx)
                    {
                        return Poll::Ready(message.map_or(Event::Closed, Event::Session));
                    }
                    Poll::Pending
                })
                .await
            };
            // No event waits for the service: a reply could come only behind messages that the
            // loop alone takes (CRV-03).
            match event {
                Event::State(message) => self.state_changed(&message),
                Event::Frame(message) => self.frame(&message),
                Event::Levels(message) => self.levels(&message),
                Event::Owner(message) => self.owner_changed(&message),
                Event::Session(message) => self.session_changed(&message),
                Event::Closed => return Err(zbus::Error::Failure("the bus closed".into())),
            }
        }
    }

    /// logind's PropertiesChanged on this app's session, `path`, on the system bus only.
    async fn session_stream(
        &self,
        conn: &Connection,
        path: &OwnedObjectPath,
    ) -> Option<MessageStream> {
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(LOGIND)
            .path(path.as_str())
            .interface("org.freedesktop.DBus.Properties")
            .member("PropertiesChanged")
            .build()
            .ok()?
            .to_owned();
        MessageStream::for_match_rule(rule, conn, None).await.ok()
    }

    fn sent_by_owner(&self, message: &Message) -> bool {
        let header = message.header();
        header.sender().map(|s| s.as_str()) == self.owner.borrow().as_deref()
    }

    /// Runs [`Client::connect`] on GLib's main loop beside the loop that takes the signals, which
    /// never waits for it (CRV-03).
    fn spawn_connect(self: &Rc<Self>) {
        let client = Rc::clone(self);
        glib::spawn_future_local(async move { client.connect().await });
    }

    /// `Watch()`, then `GetState()`, then the frames when wanted; one at a time. A `StateChanged`
    /// that comes meanwhile waits, and is merged after the state read, in its order: one the
    /// service sent after reading that state is newer than it, and one sent before holds, for
    /// every key no later signal changed, what that state holds (CRV-03).
    async fn connect(self: &Rc<Self>) {
        if self.connecting.replace(true) {
            self.again.set(true);
            return;
        }
        loop {
            self.again.set(false);
            self.connect_once().await;
            if !self.again.get() {
                break;
            }
        }
        self.connecting.set(false);
        let waiting = std::mem::take(&mut *self.waiting.borrow_mut());
        if !waiting.is_empty() {
            self.apply(waiting.changes, waiting.unknown_cooler);
        }
    }

    async fn connect_once(self: &Rc<Self>) {
        let Some(bus) = self.bus.get() else {
            return;
        };
        if self.owner.borrow().is_none() {
            *self.state.borrow_mut() = None;
            self.window().down();
            return;
        }
        let result = match bus.service.watch().await {
            Ok(()) => bus.service.get_state().await,
            Err(error) => Err(error),
        };
        match result {
            Ok(dict) => match read_state(dict) {
                Ok((state, _)) => {
                    *self.state.borrow_mut() = Some(state.clone());
                    self.window().state(state);
                    if self.frames.get() {
                        self.watch_frames().await;
                    }
                }
                Err(error) => {
                    // A state this app can't read: shown as no service (decisions log D46).
                    eprintln!("opendeepcool: the service's state can't be read: {error}");
                    *self.state.borrow_mut() = None;
                    self.window().down();
                }
            },
            Err(Error::NotAuthorized(_)) => {
                *self.state.borrow_mut() = None;
                self.window().refused();
            }
            Err(error) => {
                if !no_service(&error) {
                    eprintln!("opendeepcool: the service: {error}");
                }
                *self.state.borrow_mut() = None;
                self.window().down();
            }
        }
    }

    async fn watch_frames(&self) {
        let Some(bus) = self.bus.get() else {
            return;
        };
        if self.state.borrow().is_none() {
            return;
        }
        let result = if self.frames.get() {
            bus.service.watch_frames().await
        } else {
            bus.service.unwatch_frames().await
        };
        if let Err(error) = result {
            eprintln!("opendeepcool: the preview's frames: {error}");
        }
    }

    /// A `StateChanged` from the service, merged in the order they arrive; while a connect runs,
    /// kept until the state it reads is in (CRV-03).
    fn state_changed(&self, message: &Message) {
        if !self.sent_by_owner(message) {
            return;
        }
        let Ok((changes,)) = message
            .body()
            .deserialize::<(HashMap<String, OwnedVariant>,)>()
        else {
            return;
        };
        let (changes, unknown_cooler) = match read_state(changes) {
            Ok(read) => read,
            Err(error) => {
                eprintln!("opendeepcool: a state change can't be read: {error}");
                return;
            }
        };
        if self.connecting.get() {
            self.waiting.borrow_mut().add(changes, unknown_cooler);
        } else {
            self.apply(changes, unknown_cooler);
        }
    }

    /// Merges a `StateChanged`'s keys into the state and shows it; nothing before a state is read.
    fn apply(&self, changes: State, unknown_cooler: bool) {
        let shown = {
            let mut state = self.state.borrow_mut();
            let Some(state) = state.as_mut() else {
                return;
            };
            merge_into(state, changes, unknown_cooler);
            state.clone()
        };
        self.window().state(shown);
    }

    fn frame(&self, message: &Message) {
        if !self.sent_by_owner(message) {
            return;
        }
        if let Ok((pixels,)) = message.body().deserialize::<(Vec<u8>,)>()
            && let Some(frame) = frame_from_pixels(&pixels)
        {
            if let Some(log) = self.frame_log.borrow_mut().as_mut() {
                let dots: String = pixels.iter().map(|&p| char::from(b'0' + p)).collect();
                if let Err(e) = writeln!(log, "{} {dots}", monotonic_ns()) {
                    eprintln!("opendeepcool: the frame log: {e}");
                }
            }
            self.window().frame(frame);
        }
    }

    /// A `Levels` from the service: the spectrum's 14 levels of one tick, for the live Music tiles
    /// (Phase 11a Task 14). One that isn't 14 values, each finite and within 0 to 1, is ignored,
    /// as is one from any other connection.
    fn levels(&self, message: &Message) {
        if !self.sent_by_owner(message) {
            return;
        }
        if let Ok((levels,)) = message.body().deserialize::<(Vec<f64>,)>()
            && let Some(levels) = levels_from(&levels)
        {
            self.window().levels(&levels);
        }
    }

    /// The service's name changed owner: connect to the new one, or show it's gone. What the old
    /// owner said during a connect is dropped: the next connect reads the new one's state.
    fn owner_changed(self: &Rc<Self>, message: &Message) {
        let header = message.header();
        if header.sender().map(|s| s.as_str()) != Some(BUS_DRIVER) {
            return;
        }
        let Ok((name, _, new_owner)) = message.body().deserialize::<(String, String, String)>()
        else {
            return;
        };
        if name != BUS_NAME {
            return;
        }
        let owned = !new_owner.is_empty();
        *self.owner.borrow_mut() = owned.then_some(new_owner);
        *self.waiting.borrow_mut() = Waiting::default();
        if let Some(startup) = self.startup.get() {
            startup.owner(owned);
        }
        self.spawn_connect();
    }

    /// The session's `Active` turned true: connect again. A change of `Active` or `Remote` reads
    /// systemd and the session again, for the off screen's switch (Who may flip it).
    fn session_changed(self: &Rc<Self>, message: &Message) {
        let Ok((interface, changed, _)) =
            message
                .body()
                .deserialize::<(String, HashMap<String, OwnedVariant>, Vec<String>)>()
        else {
            return;
        };
        if interface != "org.freedesktop.login1.Session" {
            return;
        }
        let active = changed
            .get("Active")
            .and_then(|v| v.try_clone().ok())
            .and_then(|v| bool::try_from(v).ok());
        if (active.is_some() || changed.contains_key("Remote"))
            && let Some(startup) = self.startup.get()
        {
            startup.spawn_read();
        }
        if active == Some(true) {
            self.spawn_connect();
        }
    }
}

/// Now, in nanoseconds of `CLOCK_MONOTONIC`, the dev recording's clock (`odc_device`).
fn monotonic_ns() -> u64 {
    let now = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
    let secs = u64::try_from(now.tv_sec).unwrap_or(0);
    let nanos = u64::try_from(now.tv_nsec).unwrap_or(0);
    secs * 1_000_000_000 + nanos
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::wire::Variant;

    fn variant<'a>(value: impl Into<Variant<'a>>) -> OwnedVariant {
        OwnedVariant::try_from(value.into()).expect("no file descriptor")
    }

    // A `CoolerState` a later service might send is left out and flagged, so the window shows
    // `not-found`; the rest of the state still reads (D33). Any other unknown value refuses it.
    #[test]
    fn an_unknown_cooler_state_is_left_out_and_the_rest_reads() {
        let dict = HashMap::from([
            ("Mode".to_owned(), variant(4_u32)),
            ("CoolerState".to_owned(), variant("on fire")),
        ]);
        let (state, unknown) = read_state(dict).expect("read");
        assert!(unknown);
        assert_eq!((state.mode, state.cooler_state), (Some(4), None));
        let dict = HashMap::from([("CoolerState".to_owned(), variant("no-access"))]);
        let (state, unknown) = read_state(dict).expect("read");
        assert!(!unknown);
        assert_eq!(state.cooler_state, Some(odc_ipc::CoolerState::NoAccess));
        let dict = HashMap::from([("TemperatureUnit".to_owned(), variant("kelvin"))]);
        assert!(read_state(dict).is_err());
    }

    // What waited during a connect (code review CRV-03), merged at once, gives what merging each
    // signal in its order gives, a `CoolerState` this app doesn't know included (D33), after any
    // number of signals.
    #[test]
    fn what_waited_merges_as_each_signal_would_in_its_order() {
        use odc_ipc::CoolerState;
        let base = State {
            mode: Some(1),
            rotation: Some(0),
            cooler_state: Some(CoolerState::Connected),
            ..State::default()
        };
        let signals = [
            (
                State {
                    mode: Some(2),
                    ..State::default()
                },
                false,
            ),
            (
                State {
                    rotation: Some(1),
                    ..State::default()
                },
                true,
            ),
            (
                State {
                    mode: Some(3),
                    ..State::default()
                },
                false,
            ),
            (
                State {
                    cooler_state: Some(CoolerState::NoAccess),
                    ..State::default()
                },
                false,
            ),
            (
                State {
                    rotation: Some(2),
                    ..State::default()
                },
                true,
            ),
        ];
        for count in 0..=signals.len() {
            let mut each = base.clone();
            let mut waiting = Waiting::default();
            for (changes, unknown) in signals[..count].iter().cloned() {
                merge_into(&mut each, changes.clone(), unknown);
                waiting.add(changes, unknown);
            }
            let mut at_once = base.clone();
            if !waiting.is_empty() {
                merge_into(&mut at_once, waiting.changes, waiting.unknown_cooler);
            }
            assert_eq!(at_once, each, "after {count} signals");
        }
    }

    #[test]
    fn refusals_name_their_reason_as_the_window_says_it() {
        assert_eq!(
            reason(&Error::NotAuthorized("polkit said no".to_owned())),
            Reason::NotAuthorized
        );
        assert_eq!(
            reason(&Error::ModeUnavailable(
                "Gpu usage: no device found".to_owned()
            )),
            Reason::Message("GPU load: no device found".to_owned())
        );
        assert_eq!(
            reason(&Error::Failed(
                "the settings file can't be written".to_owned()
            )),
            Reason::Message("the settings file can't be written".to_owned())
        );
        assert!(!no_service(&Error::Failed("x".to_owned())));
    }
}
