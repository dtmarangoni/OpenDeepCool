//! The GTK window (Phase 10 plan, Tasks 4–7): it shows the view model's [`crate::model::View`]
//! and sends the service what the user asks, through a [`Request`] sink, the client or a test's
//! fake.

pub mod banners;
pub mod config_page;
pub mod display_page;
pub mod dots;
pub mod dropdowns;
pub mod names;
pub mod omarchy;
pub mod page;
pub mod pointer;
pub mod preview;
pub mod size;
pub mod startup;
pub mod tiles;
pub mod window;

use odc_ipc::{FallStop, TemperatureUnit};

/// What the window asks of the service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// `SetMode(u)`: a tile was activated.
    SetMode(u32),
    /// `SetTemperatureUnit(s)`.
    SetTemperatureUnit(TemperatureUnit),
    /// `SetRotation(y)`, 0–3.
    SetRotation(u8),
    /// `ChooseGpu(s)`: a GPU's address, or empty for Automatic.
    ChooseGpu(String),
    /// `SetUseSystemTheme(b)` and `SetDarkTheme(b)`: the Theme card's two settings, which the
    /// service keeps for the whole PC (Phase 11a Task 10).
    SetUseSystemTheme(bool),
    SetDarkTheme(bool),
    /// `SetWindowOpacity(s)` and `SetWindowCorners(s)`: the Default Theme's other two settings,
    /// which the service keeps for the whole PC (Phase 11a Task 49).
    SetWindowOpacity(odc_ipc::WindowOpacity),
    SetWindowCorners(odc_ipc::WindowCorners),
    /// `SetMusicPeaks(b)`, `SetMusicBarFall(s)`, `SetMusicPeakFall(s)`.
    SetMusicPeaks(bool),
    SetMusicBarFall(FallStop),
    SetMusicPeakFall(FallStop),
    /// `Refresh()`.
    Refresh,
    /// `WatchFrames()` or `UnwatchFrames()`: while the window is mapped.
    WatchFrames(bool),
    /// `Watch()` and `GetState()` again, and systemd read again: the window became active
    /// (Talking to the service; Start at boot).
    Reconnect,
    /// The Start at boot switch's handle flipped to on or off: not the service's, the client's
    /// own flip through systemd and `pkexec` (Start at boot).
    StartAtBoot(bool),
}

/// What the service refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Change,
    Refresh,
}

/// Why it refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// `NotAuthorized`: the app's own words, by logind's view of the session (D75).
    NotAuthorized,
    /// The service's message, a lost reading's metric named as the display does.
    Message(String),
}

/// The words the feedback label shows for a refusal (Refused changes). `may_flip` is logind's
/// view of the session ([`crate::boot::Boot::may_flip`]): a `NotAuthorized` in a session it
/// reports remote or not active says the session may not change settings, as before; in one it
/// reports active and local, or can't tell about, the service refused, and its journal says why
/// (D75).
pub fn refusal_text(what: Refused, why: &Reason, may_flip: bool) -> String {
    let head = match what {
        Refused::Change => "Not changed.",
        Refused::Refresh => "Not refreshed.",
    };
    let reason = match why {
        Reason::NotAuthorized if may_flip => "The service refused it. The journal says why.",
        Reason::NotAuthorized => "This session may not change settings.",
        Reason::Message(message) => message.as_str(),
    };
    format!("{head} {reason}")
}

/// How long the feedback label shows "Refreshed", and a refusal.
pub const REFRESHED_FOR: std::time::Duration = std::time::Duration::from_millis(1500);
pub const REFUSED_FOR: std::time::Duration = std::time::Duration::from_secs(5);

#[cfg(test)]
mod tests {
    use super::*;

    // A refusal's words by logind's view of the session (design, D75): as before in a session
    // logind reports remote or not active; the service's refusal, and the journal, in one it
    // reports active and local, or can't tell about; a message of the service's in either.
    #[test]
    fn refusals_read_as_the_design_writes_them() {
        let local = [
            (
                refusal_text(Refused::Change, &Reason::NotAuthorized, true),
                "Not changed. The service refused it. The journal says why.",
            ),
            (
                refusal_text(Refused::Refresh, &Reason::NotAuthorized, true),
                "Not refreshed. The service refused it. The journal says why.",
            ),
        ];
        for (got, want) in &local {
            assert_eq!(got, want);
            // D62's room.
            assert!(got.chars().count() <= 60, "{got}");
        }
        assert_eq!(
            refusal_text(Refused::Change, &Reason::NotAuthorized, false),
            "Not changed. This session may not change settings."
        );
        assert_eq!(
            refusal_text(Refused::Refresh, &Reason::NotAuthorized, false),
            "Not refreshed. This session may not change settings."
        );
        for may_flip in [false, true] {
            assert_eq!(
                refusal_text(
                    Refused::Change,
                    &Reason::Message("GPU load: no device found".to_owned()),
                    may_flip
                ),
                "Not changed. GPU load: no device found"
            );
        }
    }
}
