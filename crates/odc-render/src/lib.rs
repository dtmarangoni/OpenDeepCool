//! What the LP360's display shows, as pure code (Phase 7 plan, Task 2): the glyphs, the value
//! rules, one or two values as a strip, the movement, and the mode table, all from
//! `docs/spec/display.md` and `docs/spec/music.md`; and Music's spectrum, emoji loops and Dancer
//! (Phase 9 plan, Task 2). No clock and no I/O: the service's engine turns each frame last, and
//! the settings app (Phase 10) draws its tiles with the same code.

mod dancer;
mod emoji;
mod glyph;
mod marquee;
mod mode;
mod music;
mod picture;
mod spectrum;
mod value;

pub use dancer::{Dancer, Pose};
pub use emoji::{EmojiLoop, REST_AFTER, is_sound};
pub use glyph::{CELSIUS, DASH, DIGITS, FAHRENHEIT, Glyph, PERCENT, WATT};
pub use marquee::Marquee;
pub use mode::{Content, Kind, Mode, ModeInfo, mode_info};
pub use music::{compose, spectrum_height, with_spectrum};
pub use picture::{Band, Picture, layout};
pub use spectrum::{COLUMNS, Column, Columns, MusicSettings, Spectrum, Stop, WINDOW, analyse};
pub use value::{CAP, Shown, fahrenheit, number};

use odc_metrics::{Exact, Metric, Reading, Snapshot};

/// The temperature unit, for the modes that show a temperature (`docs/spec/settings.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unit {
    #[default]
    Celsius,
    Fahrenheit,
}

/// Every metric's value for one picture: its exact reading, or `None` when it can't be read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Values {
    readings: [Option<Exact>; Metric::ALL.len()],
}

impl Values {
    /// Every metric without a value.
    pub fn new() -> Values {
        Values::default()
    }

    /// The same values, with `metric` at `value`.
    #[must_use]
    pub fn with(mut self, metric: Metric, value: Exact) -> Values {
        self.set(metric, Some(value));
        self
    }

    pub fn set(&mut self, metric: Metric, value: Option<Exact>) {
        self.readings[metric.index()] = value;
    }

    pub fn get(&self, metric: Metric) -> Option<Exact> {
        self.readings[metric.index()]
    }

    /// A snapshot's values: each reading's value, `None` where it has a reason instead.
    pub fn of(snapshot: &Snapshot) -> Values {
        let mut values = Values::new();
        for metric in Metric::ALL {
            if let Reading::Value(value) = snapshot.get(metric) {
                values.set(metric, Some(*value));
            }
        }
        values
    }
}

/// The picture of `mode` for `values`: its strip, its home and whether it must scroll. The
/// movement ([`Marquee`]) and the rotation (`Frame::rotated`) come after. Each value the mode
/// shows, top first, is its own metric's, drawn by that metric's rule ([`Band::of`]); only a
/// temperature reads `unit`. Modes 1–12 lay their one or two values out on the whole grid, and
/// modes 18–22 their one value in rows 2–6. `None` for a Music mode that shows no value (13 to 16
/// and 23 to 26: the spectrum, the emoji and the Dancer are drawn by their own state machines).
pub fn picture(mode: Mode, values: &Values, unit: Unit) -> Option<Picture> {
    let info = mode_info(mode);
    let bands: Vec<Band> = info
        .metrics
        .iter()
        .map(|&metric| Band::of(metric, values.get(metric), unit))
        .collect();
    match info.kind {
        Kind::Load | Kind::Temperature | Kind::Power => Some(layout(&bands)),
        Kind::Music => (!bands.is_empty()).then(|| music::value_area(&bands)),
    }
}
