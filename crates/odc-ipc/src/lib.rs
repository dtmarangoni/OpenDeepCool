//! OpenDeepCool's D-Bus contract (Phase 7 plan, Task 4; `docs/spec/dbus.md`): the names, the
//! state the service tells its clients, the methods, the errors, and the client proxies the
//! tests and the settings app (Phase 10) use. Nothing is broadcast: the interface has no
//! properties, and `StateChanged` is addressed to each watcher alone (owner, 2026-10-26).

mod frame;
mod levels;
mod state;

pub use frame::{FRAME_PIXELS, frame_from_pixels, frame_pixels};
pub use levels::{LEVELS, levels_from};

pub use state::{
    CoolerState, FallStop, Gpu, GpuKind, STATE_KEYS, State, StateError, TemperatureUnit,
    WindowCorners, WindowOpacity,
};

use std::collections::HashMap;

use zbus::wire::{Fd, OwnedFd, OwnedVariant};

/// The service's well-known bus name, and its main interface's name. The `1` is the interface's
/// major version (owner, 2026-10-24): an incompatible change would add `…OpenDeepCool2`.
pub const BUS_NAME: &str = "io.github.dtmarangoni.OpenDeepCool1";
pub const INTERFACE: &str = BUS_NAME;
pub const OBJECT_PATH: &str = "/io/github/dtmarangoni/OpenDeepCool1";

/// The dev interface, registered only when the service starts with `--dev`, at its own path
/// (owner, 2026-10-26; solution review OV-13).
pub const DEV_INTERFACE: &str = "io.github.dtmarangoni.OpenDeepCool1.Dev";
pub const DEV_PATH: &str = "/io/github/dtmarangoni/OpenDeepCool1/Dev";

/// The polkit actions: `use` for every read, `change-settings` for every change, `Refresh()`
/// included; both for the active local session only (owner, 2026-10-26).
pub const USE_ACTION: &str = "io.github.dtmarangoni.OpenDeepCool1.use";
pub const CHANGE_SETTINGS_ACTION: &str = "io.github.dtmarangoni.OpenDeepCool1.change-settings";

/// The polkit action for `AttachAudio()`: the session's helper hands the service its sound, for
/// the active local session only (Phase 9 plan, Task 3).
pub const FEED_AUDIO_ACTION: &str = "io.github.dtmarangoni.OpenDeepCool1.feed-audio";

/// The prefix of the service's error names.
pub const ERROR_PREFIX: &str = "io.github.dtmarangoni.OpenDeepCool1.Error";

/// The errors the service replies with, named `<ERROR_PREFIX>.<variant>`; each carries a
/// one-line text a person can read. `ZBus` is never sent by the service: it holds what zbus
/// reports to a client, such as a lost connection.
#[derive(zbus::DBusError, Debug)]
#[zbus(prefix = "io.github.dtmarangoni.OpenDeepCool1.Error")]
pub enum Error {
    #[zbus(error)]
    ZBus(zbus::Error),
    /// polkit refused the caller, which isn't the active local session, its check failed, or it
    /// gave no answer within 5 s; or the bus didn't give the user of a caller of `Watch()` or
    /// `WatchFrames()`, or the call had no sender; or, on the dev interface, the caller isn't in
    /// the service's group, or makes a call that needs the test session while nobody holds it
    /// (`docs/spec/dbus.md`, Errors).
    NotAuthorized(String),
    /// The mode's metrics can't be read on this PC; the text says why.
    ModeUnavailable(String),
    /// A mode this version of the service doesn't draw yet. Every mode is drawn since Phase 9, so
    /// the service never gives it now; the name stays in the contract for a client that talks to
    /// another version (`docs/spec/dbus.md`, Errors).
    NotYetAvailable(String),
    /// An argument outside what the service found or allows.
    InvalidArgument(String),
    /// The caller's user, or everyone together, already watches as often as allowed.
    TooManyWatchers(String),
    /// The dev copy only: a test session holds the service.
    Busy(String),
    /// `AttachAudio()` while the display shows no Music mode: sound is taken only in modes 13–16
    /// and 18–26 (owner, 2026-10-26).
    AudioNotWanted(String),
    /// A failure inside the service, such as a settings file it can't write; the text says what
    /// failed (owner, 2026-11-04).
    Failed(String),
}

/// The main interface, for clients: the settings app (Phase 10), the tests, and `busctl`.
#[zbus::proxy(
    interface = "io.github.dtmarangoni.OpenDeepCool1",
    default_service = "io.github.dtmarangoni.OpenDeepCool1",
    default_path = "/io/github/dtmarangoni/OpenDeepCool1"
)]
pub trait OpenDeepCool {
    /// Switches to `mode`.
    async fn set_mode(&self, mode: u32) -> Result<(), Error>;
    /// One press of Rotate Screen: a quarter turn clockwise, 3 wrapping to 0.
    async fn rotate_screen(&self) -> Result<(), Error>;
    async fn set_rotation(&self, rotation: u8) -> Result<(), Error>;
    /// `celsius` or `fahrenheit`.
    async fn set_temperature_unit(&self, unit: &str) -> Result<(), Error>;
    /// A PCI address listed in `Gpus`.
    async fn choose_gpu(&self, pci: &str) -> Result<(), Error>;
    /// Fresh readings at once, and the picture from home.
    async fn refresh(&self) -> Result<(), Error>;
    /// The write end of a pipe the service reads the session's sound from: raw `f32` stereo
    /// frames at 48 000 per second. Only in a Music mode.
    async fn attach_audio(&self) -> Result<OwnedFd, Error>;
    /// The Music settings (`docs/spec/music.md` point 7): the peak dots on or off, and the bars'
    /// and the peaks' fall, each one of the five stops by its name.
    async fn set_music_peaks(&self, peaks: bool) -> Result<(), Error>;
    async fn set_music_bar_fall(&self, stop: &str) -> Result<(), Error>;
    async fn set_music_peak_fall(&self, stop: &str) -> Result<(), Error>;
    /// Whether the app follows the system's theme, and whether OpenDeepCool's own theme is the
    /// dark one: two settings of the whole PC, only stored (Phase 11a).
    async fn set_use_system_theme(&self, system: bool) -> Result<(), Error>;
    async fn set_dark_theme(&self, dark: bool) -> Result<(), Error>;
    /// OpenDeepCool's own theme's window opacity (`opaque`, `transparent` or `glassy`) and corners
    /// (`sharp` or `rounded`): two more settings of the whole PC, only stored (Phase 11a Task 49).
    async fn set_window_opacity(&self, opacity: &str) -> Result<(), Error>;
    async fn set_window_corners(&self, corners: &str) -> Result<(), Error>;
    /// The whole state, as `a{sv}`; [`State::from_dict`] reads it.
    async fn get_state(&self) -> Result<HashMap<String, OwnedVariant>, Error>;
    /// Sends this caller `StateChanged` while it watches.
    async fn watch(&self) -> Result<(), Error>;
    async fn unwatch(&self) -> Result<(), Error>;
    /// Sends this caller `Frame` while it watches frames: the cooler's picture at each change
    /// (Phase 10).
    async fn watch_frames(&self) -> Result<(), Error>;
    async fn unwatch_frames(&self) -> Result<(), Error>;
    /// Each metric, its bound source, and its state.
    async fn diagnostics(&self) -> Result<Vec<(String, String, String)>, Error>;
    /// The keys that changed, or the whole state after a watcher passes its check again.
    #[zbus(signal)]
    fn state_changed(&self, changes: HashMap<String, OwnedVariant>) -> zbus::Result<()>;
    /// The frame the engine drew, rotation included: 196 bytes, each 0 or 1, row by row from the
    /// top left, whether or not the cooler got it.
    #[zbus(signal)]
    fn frame(&self, pixels: Vec<u8>) -> zbus::Result<()>;
    /// The 14 column levels, each 0 to 1, that the engine analysed for the same tick's frame,
    /// while a Music mode is shown and sound is attached (Phase 11a Task 13).
    #[zbus(signal)]
    fn levels(&self, levels: Vec<f64>) -> zbus::Result<()>;
}

/// The dev interface (only with `--dev`): the readings and sound overrides and the test session.
#[zbus::proxy(
    interface = "io.github.dtmarangoni.OpenDeepCool1.Dev",
    default_service = "io.github.dtmarangoni.OpenDeepCool1",
    default_path = "/io/github/dtmarangoni/OpenDeepCool1/Dev"
)]
pub trait Dev {
    /// Exact values (metric → numerator and denominator) and unavailable metrics with their
    /// reasons, from the next tick on; returns that tick's number. Needs the test session.
    async fn override_readings(
        &self,
        values: HashMap<String, (i64, u64)>,
        unavailable: HashMap<String, String>,
    ) -> Result<u64, Error>;
    /// Raw `f32` stereo frames at 48 000 per second from this pipe's read end replace the
    /// session's sound, from the next tick on. Needs the test session.
    async fn override_audio(&self, pipe: Fd<'_>) -> Result<(), Error>;
    /// Ends both overrides, the readings' and the sound's.
    async fn clear_override(&self) -> Result<(), Error>;
    /// Holds the test session: other callers' changes get `Busy`, and the frame recording runs.
    async fn begin_test(&self) -> Result<(), Error>;
    async fn end_test(&self) -> Result<(), Error>;
    /// Hands the cooler over until the session ends (owner, 2026-10-29).
    async fn release_cooler(&self) -> Result<(), Error>;
    /// Each frame write's and each snapshot's duration in µs since the session began, the
    /// newest 100 000 of each (owner, 2026-11-04). Needs the test session.
    async fn durations(&self) -> Result<(Vec<u64>, Vec<u64>), Error>;
}
