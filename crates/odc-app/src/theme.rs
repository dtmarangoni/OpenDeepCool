//! The theme (`docs/design/settings-app.md`, Theme): the current Omarchy theme's `colors.toml`
//! and `shell.toml` (`[controls]`, and since D58 and D67 `[tooltip]`, `[popups]`,
//! `[image-picker]` and the `[hyprland]` colours they name), or OpenDeepCool's default theme, as
//! the design's tokens, and the CSS the app loads: a `:root` block of custom properties, then the
//! app's stylesheet, which uses only `var(--…)`.
//!
//! Every value is parsed before it reaches the CSS (owner, 2026-10-27; solution review P10-05,
//! widened for `shell.toml` by the design's D71 and D72 after the owner's answer of 2026-12-04).
//! `colors.toml` is TOML, and a colour there is only `#RRGGBB`, `#RRGGBBAA`, Hyprland's
//! `rgb(RRGGBB)` or `rgba(RRGGBBAA)`, or a Hyprland gradient of those (its first colour).
//! `shell.toml` is read line by line as Omarchy's shell reads it (D71), and a colour there is any
//! form Omarchy's shell takes: a role (`foreground`, `text`, `accent`, `urgent`, `muted`,
//! `background`, `transparent`), `#RGB`, `#RRGGBB`, `#RRGGBBAA`, `rgb(RRGGBB)`, `rgba(RRGGBBAA)`,
//! decimal `rgb(r,g,b)` and `rgba(r,g,b,a)`, `0xAARRGGBB`, a gradient's first part that isn't an
//! angle, or a reference to another key, followed to its colour for at most 16 references, a loop
//! refused (D72). A colour's own alpha is replaced by its key's alpha in a fill, a background and
//! the picture picker's frames, and multiplied by it in a border (D76). An alpha is read as
//! Omarchy's readers read it, a quoted one as JavaScript's `Number` reads a text, and one outside
//! 0 to 1 is clamped (D77, both after the owner's answer of 2026-12-15); one that is no finite
//! number is refused. The CSS holds only the values written back from what was parsed. A missing
//! or rejected key takes the fallback its section's reader gives it (`theme()`, `controls()`,
//! `flyout()`, `picker()`), and a problem names it: in `shell.toml`'s `[controls]`, read with
//! `[style]`, its old name, Omarchy's own fallbacks (D73, after the owner's answer of 2026-12-04).
//!
//! The user's own `~/.config/omarchy/shell.toml`, when the window follows the Omarchy theme, is
//! read the same way and merged over the theme's key by key, the user's keys winning, as Omarchy's
//! shell merges them (D78, after the owner's answer of 2026-12-15): references, `[style]` and the
//! fallbacks work over the merged keys, and a problem with one of its values is named under its
//! own label, never a path.

use std::collections::HashMap;
use std::fmt::Write as _;

use odc_ipc::{WindowCorners, WindowOpacity};

use crate::window_style;

/// The app's stylesheet, after the `:root` block.
const STYLESHEET: &str = include_str!("app.css");

/// The widest border a theme may give a control, in px; wider is rejected (decisions log D30).
const MAX_BORDER_WIDTH: f64 = 16.0;

/// A colour without alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub [u8; 3]);

/// A colour with an alpha from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub rgb: Rgb,
    pub alpha: f64,
}

/// A border's four widths in px, top, right, bottom, left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Widths(pub [f64; 4]);

/// The controls' fills and borders, from `shell.toml` `[controls]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Controls {
    pub normal_fill: Rgba,
    pub normal_border: Rgba,
    pub normal_border_width: Widths,
    pub hover_fill: Rgba,
    pub hover_border: Rgba,
    pub focus_fill: Rgba,
    pub focus_border: Rgba,
    pub selected_fill: Rgba,
    /// Read and kept like every other control colour; no token is written from it as it is. A
    /// chosen toggle's border under an Omarchy theme, `--ctl-selected-border`, is made from it and
    /// `selected-border-width` ([`Chosen::toggle_border`], D67); OpenDeepCool's own themes draw a
    /// chosen tile and toggle with `--accent` (design, Theme, Controls).
    pub selected_border: Rgba,
    pub pressed_fill: Rgba,
}

/// A part GTK draws on a surface of its own (design, D58): a tooltip, or the open list's card.
/// With an Omarchy theme, its `shell.toml` `[tooltip]` or `[popups]` as given; with OpenDeepCool's
/// own, the card's colour, opaque, its text and the hairline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub bg: Rgba,
    pub fg: Rgb,
    pub border: Rgba,
    pub border_width: Widths,
}

/// How a chosen item is marked under an Omarchy theme (design, D67): a chosen tile's 3 px frame
/// (its border and the `--pick-ring` inset ring, revised 2026-12-02) and the other tiles' border,
/// from `shell.toml` `[image-picker]`, Omarchy's picture picker; and a
/// chosen toggle's border, `[controls]` `selected-border`, none while `selected-border-width` is 0
/// on every side. With OpenDeepCool's own theme: the accent, the controls' border and the accent,
/// which no rule uses there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chosen {
    pub pick_selected: Rgba,
    pub pick_unselected: Rgba,
    pub toggle_border: Rgba,
}

/// The hairline's alpha: the foreground at 0.12 (`--line`).
const LINE_ALPHA: f64 = 0.12;

/// The design's tokens (Theme, Tokens and where they come from).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    /// Whether GTK's own parts take the dark scheme (`colors.toml` `mode`).
    pub dark: bool,
    pub bg: Rgb,
    pub surface: Rgb,
    pub fg: Rgb,
    pub muted: Rgb,
    pub accent: Rgb,
    pub red: Rgb,
    pub yellow: Rgb,
    pub green: Rgb,
    /// Selected text's background.
    pub selection: Rgb,
    pub controls: Controls,
    /// A tooltip, and the open list's card (design, D58).
    pub tooltip: Surface,
    pub popups: Surface,
    /// The chosen state under an Omarchy theme (design, D67).
    pub chosen: Chosen,
    /// Corner radius in px of a control: 0 with an Omarchy theme, 4 in OpenDeepCool's own.
    pub radius: u8,
    /// The same of what holds controls (cards, the preview's frame, popovers): 0, and 10.
    pub radius_box: u8,
    /// How see-through the window is (Phase 11a Tasks 45 and 51): with an Omarchy theme, Omarchy's
    /// own Window Opacity, read from its toggle files; with OpenDeepCool's own, the service's.
    pub opacity: WindowOpacity,
    /// OpenDeepCool's own theme's corners, sharp or rounded, which also give the window, the
    /// switches and the knobs their shapes; `None` with an Omarchy theme, whose corners the
    /// compositor and the theme's own zero radii keep (Window opacity and corners).
    pub corners: Option<WindowCorners>,
}

/// A theme and what was wrong with its files, one line each, for the journal.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub tokens: Tokens,
    pub problems: Vec<String>,
}

/// One default palette: the design's Default theme table.
struct Palette {
    bg: Rgb,
    surface: Rgb,
    fg: Rgb,
    muted: Rgb,
    accent: Rgb,
    red: Rgb,
    yellow: Rgb,
    green: Rgb,
    /// Normal fill, normal border, hover fill, hover border, selected fill, pressed fill.
    alphas: [f64; 6],
}

/// OpenDeepCool's own theme, dark, "Dusk": a winter forest at dusk, from the owner's colour scheme
/// (Folk & Fey's Cool Blue Forest, Winter Forest Collection): Charcoal, Slate shade, Snowlight,
/// Icy grey and Steel (`docs/design/settings-app.md`, OpenDeepCool's own theme, and
/// `docs/design/palette-winter.md`; Phase 11a Task 59, after Task 54's Meltwater and Task 44's
/// Coolant, both rejected).
const DARK: Palette = Palette {
    bg: Rgb([0x2d, 0x30, 0x39]),
    surface: Rgb([0x31, 0x3f, 0x51]),
    fg: Rgb([0xe5, 0xeb, 0xf2]),
    muted: Rgb([0xb3, 0xb6, 0xc2]),
    accent: Rgb([0x94, 0xb7, 0xd6]),
    red: Rgb([0xe5, 0x77, 0x6c]),
    yellow: Rgb([0xe0, 0xb6, 0x5c]),
    green: Rgb([0x79, 0xc8, 0x9a]),
    alphas: [0.05, 0.52, 0.09, 0.68, 0.16, 0.24],
};

/// The same forest in daylight, "Snowday": Hoarfrost, Powder snow, Charcoal, Ash and Deep slate
/// (`docs/design/palette-winter.md`; Phase 11a Task 62 toned the ground and the card down, and
/// Ash, Holly and Resin with them, after "the light theme is too bright now").
const LIGHT: Palette = Palette {
    bg: Rgb([0xc4, 0xd3, 0xe1]),
    surface: Rgb([0xe6, 0xeb, 0xf1]),
    fg: Rgb([0x2d, 0x30, 0x39]),
    muted: Rgb([0x4f, 0x52, 0x5b]),
    accent: Rgb([0x36, 0x56, 0x75]),
    red: Rgb([0xa9, 0x32, 0x2a]),
    yellow: Rgb([0x70, 0x4d, 0x00]),
    green: Rgb([0x2f, 0x77, 0x56]),
    alphas: [0.04, 0.62, 0.07, 0.78, 0.14, 0.20],
};

/// OpenDeepCool's own theme's selection: its accent over its background at 0.25, Omarchy's own
/// `selection-fill-alpha` default (decisions log D31) lowered from 0.35 with the own theme's
/// light-toned accent (Phase 11a Task 11), so text on it keeps its contrast.
const SELECTION_ALPHA: f64 = 0.25;

/// An Omarchy theme without a `selection` key: its own accent over its own background at Omarchy's
/// own `selection-fill-alpha`, 0.35 (its `shell.toml` template; design, D66).
const OMARCHY_SELECTION_ALPHA: f64 = 0.35;

impl Palette {
    fn of(dark: bool) -> &'static Palette {
        if dark { &DARK } else { &LIGHT }
    }
}

impl Tokens {
    /// OpenDeepCool's default theme, dark or light.
    pub fn default_theme(dark: bool) -> Tokens {
        let p = Palette::of(dark);
        let controls = default_controls(p.fg, p);
        let accent = Rgba {
            rgb: p.accent,
            alpha: 1.0,
        };
        Tokens {
            dark,
            bg: p.bg,
            surface: p.surface,
            fg: p.fg,
            muted: p.muted,
            accent: p.accent,
            red: p.red,
            yellow: p.yellow,
            green: p.green,
            selection: blend(p.accent, p.bg, SELECTION_ALPHA),
            controls,
            tooltip: Surface::own(p),
            popups: Surface::own(p),
            chosen: Chosen {
                pick_selected: accent,
                pick_unselected: controls.normal_border,
                toggle_border: accent,
            },
            radius: 4,
            radius_box: 10,
            opacity: WindowOpacity::Opaque,
            corners: Some(WindowCorners::Rounded),
        }
    }

    /// The own theme with the service's window opacity and corners (Phase 11a Task 51): sharp
    /// gives every box, control and the window radius 0, rounded the design's 4, 10 and 12 px.
    #[must_use]
    pub fn with_window(self, opacity: WindowOpacity, corners: WindowCorners) -> Tokens {
        let (radius, radius_box) = match corners {
            WindowCorners::Rounded => (4, 10),
            WindowCorners::Sharp => (0, 0),
        };
        Tokens {
            opacity,
            corners: Some(corners),
            radius,
            radius_box,
            ..self
        }
    }

    /// The window's own radius in px: 12 for the own theme rounded, else 0 (an Omarchy theme
    /// writes no rule for it).
    pub fn radius_win(&self) -> u8 {
        match self.corners {
            Some(WindowCorners::Rounded) => 12,
            _ => 0,
        }
    }

    /// The switch's trough and the scale's bar: round in every theme, square only while the
    /// own theme's corners are sharp.
    pub fn radius_pill(&self) -> u8 {
        if self.corners == Some(WindowCorners::Sharp) {
            0
        } else {
            9
        }
    }
}

impl Surface {
    /// OpenDeepCool's own: the card's colour, opaque, the text and a 1 px hairline (D58).
    fn own(p: &Palette) -> Surface {
        Surface {
            bg: Rgba {
                rgb: p.surface,
                alpha: 1.0,
            },
            fg: p.fg,
            border: Rgba {
                rgb: p.fg,
                alpha: LINE_ALPHA,
            },
            border_width: Widths([1.0; 4]),
        }
    }
}

/// The default theme's controls drawn in `colour`, as Omarchy's template writes them: one
/// colour for every state, borders 1 px, focus as hover, and the selected border opaque.
fn default_controls(colour: Rgb, p: &Palette) -> Controls {
    let [
        normal_fill,
        normal_border,
        hover_fill,
        hover_border,
        selected_fill,
        pressed_fill,
    ] = p.alphas;
    let at = |alpha| Rgba { rgb: colour, alpha };
    Controls {
        normal_fill: at(normal_fill),
        normal_border: at(normal_border),
        normal_border_width: Widths([1.0; 4]),
        hover_fill: at(hover_fill),
        hover_border: at(hover_border),
        focus_fill: at(hover_fill),
        focus_border: at(hover_border),
        selected_fill: at(selected_fill),
        selected_border: at(1.0),
        pressed_fill: at(pressed_fill),
    }
}

/// One of an Omarchy theme's files as it was read (design, D79): missing, refused with the reason,
/// or its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Contents {
    /// It doesn't exist, or a link in its place names nothing.
    Missing,
    /// It exists and wasn't read: why, on one line (`not a plain file`, `more than 1048576
    /// bytes`, `not UTF-8`, or the system's own words).
    Refused(String),
    /// Its text.
    Text(String),
}

/// The theme from the Omarchy theme's `colors.toml` and `shell.toml`, each `None` when it's
/// missing, with no user's file. Without `colors.toml`, the whole default theme, dark.
pub fn theme(colors: Option<&str>, shell: Option<&str>) -> Theme {
    let shell = shell.map_or(Contents::Missing, |text| Contents::Text(text.to_owned()));
    theme_of(colors, &shell, &Contents::Missing)
}

/// [`theme`], with the theme's `shell.toml` and the user's own as they were read: a theme's file
/// that was refused takes Omarchy's own defaults, as a missing one does, under a line that says why
/// (design, D79); the user's, [`Contents::Missing`] when it isn't read, is merged over the theme's
/// (D78), and one that was refused merges nothing, under its own line.
pub fn theme_of(colors: Option<&str>, shell: &Contents, user: &Contents) -> Theme {
    let mut problems = Vec::new();
    let Some(colors) = colors else {
        return Theme {
            tokens: Tokens::default_theme(true),
            problems,
        };
    };
    let colors: toml::Table = match colors.parse() {
        Ok(table) => table,
        Err(error) => {
            problems.push(format!(
                "colors.toml: not TOML ({}); the default theme is used",
                one_line(&error.to_string())
            ));
            return Theme {
                tokens: Tokens::default_theme(true),
                problems,
            };
        }
    };
    let dark = match colors.get("mode") {
        Some(toml::Value::String(mode)) if mode == "dark" => true,
        Some(toml::Value::String(mode)) if mode == "light" => false,
        other => {
            problems.push(missing_or_bad("colors.toml", "mode", other, "dark"));
            true
        }
    };
    let p = Palette::of(dark);
    let mut colour = |key: &str, default: Rgb| match colors.get(key) {
        Some(value) => match value.as_str().and_then(parse_colour) {
            // The window and its text stay opaque: a base colour's own alpha is dropped.
            Some(parsed) => parsed.rgb,
            None => {
                problems.push(rejected("colors.toml", key, value));
                default
            }
        },
        None => {
            problems.push(missing("colors.toml", key));
            default
        }
    };
    let bg = colour("background", p.bg);
    let surface = colour("lighter_background", p.surface);
    let fg = colour("foreground", p.fg);
    let muted = colour("muted", p.muted);
    let accent = colour("accent", p.accent);
    let red = colour("red", p.red);
    let yellow = colour("yellow", p.yellow);
    let green = colour("green", p.green);
    // A missing key takes this theme's own accent over its own background, at Omarchy's own
    // alpha, not the default theme's (D66).
    let selection = colour("selection", blend(accent, bg, OMARCHY_SELECTION_ALPHA));
    let own = OwnColours {
        bg,
        fg,
        accent,
        red,
        muted,
    };
    let shell = read_shell(shell, user, &mut problems);
    let read = controls(&shell, own, &mut problems);
    let controls = read.controls;
    let width = controls.normal_border_width;
    let tooltip = flyout(&shell, Flyout::Tooltip, own, width, &mut problems);
    let popups = flyout(&shell, Flyout::Popups, own, width, &mut problems);
    let (pick_selected, pick_unselected) = picker(&shell, own, &mut problems);
    let chosen = Chosen {
        pick_selected,
        pick_unselected,
        toggle_border: read.toggle_border,
    };
    Theme {
        tokens: Tokens {
            dark,
            bg,
            surface,
            fg,
            muted,
            accent,
            red,
            yellow,
            green,
            selection,
            controls,
            tooltip,
            popups,
            chosen,
            radius: 0,
            radius_box: 0,
            opacity: WindowOpacity::Opaque,
            corners: None,
        },
        problems,
    }
}

/// The theme's `shell.toml` read as Omarchy's shell reads it, and the user's own merged over it
/// (design, D71 and D78). Every text is read: a line the reader doesn't take leaves its key
/// missing. Without the theme's file, missing or refused (D79), its one problem line stands for
/// every key and section neither file gives, each of which takes its fallback quietly,
/// `[controls]` Omarchy's own defaults (D73); the user's values still apply. A user's file that
/// can't be read gives its own line and merges nothing; a missing or empty one, nothing.
fn read_shell<'a>(
    shell: &'a Contents,
    user: &'a Contents,
    problems: &mut Vec<String>,
) -> Shell<'a> {
    let theme = match shell {
        Contents::Text(text) => Shell::parse(text, File::Theme),
        Contents::Missing => {
            problems.push("shell.toml: missing; Omarchy's own defaults are used".to_owned());
            Shell::none()
        }
        Contents::Refused(why) => {
            problems.push(format!(
                "shell.toml: can't be read ({why}); Omarchy's own defaults are used"
            ));
            Shell::none()
        }
    };
    match user {
        Contents::Text(text) => theme.under(Shell::parse(text, File::User)),
        Contents::Missing => theme,
        Contents::Refused(why) => {
            problems.push(format!(
                "{}: can't be read ({why}); it isn't used",
                File::User.label()
            ));
            theme
        }
    }
}

/// One value of `shell.toml`, of the kind its line gives it, as the file writes it (design, D71):
/// so an alpha written in quotes is read as JavaScript reads a text (D77), and a problem line shows
/// the value as given.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Value<'a> {
    /// `key = "…"` or `key = '…'`: the text between the quotes.
    Quoted(&'a str),
    /// `key = 0.4`: a number, `-?\d+(\.\d+)?`.
    Number(&'a str),
    /// `key = 1 2`: two to four such numbers, separated by white space.
    List(&'a str),
    /// `key = accent`: a word, a letter then letters, digits, `_` or `-`.
    Word(&'a str),
}

impl Value<'_> {
    /// The value as a problem line shows it: as the file gives it, a quoted one in double
    /// quotes, on one line, cut to 40 characters (design, D71).
    fn shown(self) -> String {
        let text = match self {
            Value::Quoted(text) => format!("\"{text}\""),
            Value::Number(text) | Value::List(text) | Value::Word(text) => text.to_owned(),
        };
        one_line(&text).chars().take(40).collect()
    }

    /// A number the file gives bare, when it is finite (one of hundreds of digits isn't).
    fn number(self) -> Option<f64> {
        let Value::Number(text) = self else {
            return None;
        };
        text.parse::<f64>().ok().filter(|n| n.is_finite())
    }
}

/// Whether `value` is a quoted text of white space alone, which a colour or a width reads as
/// missing (design, D71).
fn blank(value: Value<'_>) -> bool {
    matches!(value, Value::Quoted(text) if text.chars().all(js_space))
}

/// What an alpha key's value gives (design, D77).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Alpha {
    /// A number from 0 to 1, as it is.
    Used(f64),
    /// A number outside 0 to 1, clamped to 0 or 1, which a problem line names.
    Clamped(f64),
    /// No number, or none that is finite: the key takes its fallback, which a problem line names.
    Refused,
}

impl Alpha {
    /// An alpha key's value as Omarchy's readers take it (design, D77; its shell's `pickAlpha`,
    /// `styleRawNum` and `Border.qml`'s `alpha`): a bare number as it is; a quoted text as
    /// JavaScript's `Number` reads it ([`js_number`]); a word or a list as no number. A number that
    /// isn't finite is refused, where their `isFinite` checks give the key's default, and one
    /// outside 0 to 1 is clamped, as their `clamp` does. −0 is 0, written `0`.
    fn of(value: Value<'_>) -> Alpha {
        let number = match value {
            Value::Number(text) => text.parse::<f64>().ok(),
            Value::Quoted(text) => js_number(text),
            Value::List(_) | Value::Word(_) => None,
        };
        match number.filter(|n| n.is_finite()) {
            None => Alpha::Refused,
            Some(n) if n > 1.0 => Alpha::Clamped(1.0),
            Some(n) if n < 0.0 => Alpha::Clamped(0.0),
            // From −0 to 1: `abs` makes −0 0 and leaves the rest.
            Some(n) => Alpha::Used(n.abs()),
        }
    }
}

/// A quoted alpha's text as JavaScript's `Number` reads a text (design, D77; ECMA-262,
/// StringToNumber): trimmed of white space as `\s` counts it ([`js_space`]), nothing left being 0;
/// then `0x`, `0o` or `0b`, in either case, and an integer's digits, with no sign
/// ([`js_integer`]); or a decimal number: an optional sign, digits with an optional `.` and more
/// digits or a `.` and digits, and an optional exponent, `e` or `E`, a sign and digits. `None` for
/// anything else, `Infinity` included, which no alpha takes. Rust's `f64` parser takes the same
/// decimal shapes, and `inf`, `infinity` and `nan` besides, so only ASCII digits, signs, `.`, `e`
/// and `E` reach it; it rounds to the nearest number, ties to even.
fn js_number(text: &str) -> Option<f64> {
    let text = text.trim_matches(js_space);
    if text.is_empty() {
        return Some(0.0);
    }
    let radix = match text.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => 10,
    };
    if radix != 10 {
        return js_integer(&text[2..], radix);
    }
    let decimal = text
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E'));
    if decimal { text.parse().ok() } else { None }
}

/// The digits of a `0x`, `0o` or `0b` integer as a JavaScript number (ECMA-262, the Number value
/// for x): `None` when there is no digit, a digit isn't one of the radix's ASCII digits, or the
/// integer is too big to be finite, that is at least 2^1024 less 2^970, halfway between the largest
/// finite number and 2^1024, which rounds to Infinity. Exact to the nearest number, ties to even,
/// up to 64 significant bits; past them, the first 64 so rounded and then doubled for each further
/// bit, which differs from JavaScript only in a rare last-place tie, and an alpha only clamps it.
fn js_integer(digits: &str, radix: u32) -> Option<f64> {
    if digits.is_empty() {
        return None;
    }
    let width = radix.trailing_zeros();
    // The significant bits: how many, the first 64 of them, and whether the first 54 are all 1.
    let (mut bits, mut first, mut ones) = (0_u32, 0_u64, true);
    for c in digits.chars() {
        let digit = c.to_digit(radix)?;
        for shift in (0..width).rev() {
            let bit = (digit >> shift) & 1 == 1;
            if bits == 0 && !bit {
                continue;
            }
            bits += 1;
            if bits <= 54 {
                ones &= bit;
            }
            if bits <= 64 {
                first = (first << 1) | u64::from(bit);
            }
        }
        if bits > 1024 {
            return None;
        }
    }
    if bits == 1024 && ones {
        return None;
    }
    let mut n = first as f64;
    for _ in 64..bits {
        n *= 2.0;
    }
    Some(n)
}

/// Which `shell.toml` a value comes from (design, D78): the theme's, or the user's own, whose
/// problem lines carry a label of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum File {
    Theme,
    User,
}

impl File {
    /// What a problem line about one of this file's values starts with: never a path, so no line
    /// holds one under `--omarchy-config` either.
    fn label(self) -> &'static str {
        match self {
            File::Theme => "shell.toml",
            File::User => "~/.config/omarchy/shell.toml",
        }
    }
}

/// One key of `shell.toml`: its section and key as written, its value, and the file that gives
/// it.
#[derive(Clone, Copy, Debug)]
struct Entry<'a> {
    section: &'a str,
    key: &'a str,
    value: Value<'a>,
    file: File,
}

/// `shell.toml` read line by line as Omarchy's shell reads it (design, D71; its `Color.qml`,
/// `parseShell`), not as TOML: each `section.key`, its section and key as written, with the value
/// of its last line, in the order in which it first appears; the user's own merged over the
/// theme's (D78).
struct Shell<'a> {
    entries: Vec<Entry<'a>>,
    /// Where each section and key is in `entries`.
    index: HashMap<(&'a str, &'a str), usize>,
    /// Whether a key or section neither file gives is named: only when the theme's file was read.
    judged: bool,
}

impl<'a> Shell<'a> {
    /// Each line of `file`'s `text` trimmed of white space as JavaScript's `\s` counts it; an
    /// empty line or a `#` comment skipped; `[name]` a section; `key = value` a key of the section
    /// before it, the value of one of [`Value`]'s kinds, a `# comment` after either allowed. Any
    /// other line is skipped, so a key with a value of another shape is missing; and a key before
    /// the first section is too. A section line that isn't taken leaves the keys after it in the
    /// section before it, as in Omarchy's shell.
    fn parse(text: &'a str, file: File) -> Shell<'a> {
        let mut shell = Shell {
            entries: Vec::new(),
            index: HashMap::new(),
            judged: true,
        };
        let mut section = None;
        for line in text.split('\n') {
            let line = line.trim_matches(js_space);
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = section_line(line) {
                section = Some(name);
            } else if let (Some(section), Some((key, value))) = (section, key_line(line)) {
                shell.put(Entry {
                    section,
                    key,
                    value,
                    file,
                });
            }
        }
        shell
    }

    /// No theme's file, missing or refused: no key, and none named when missing (D79).
    fn none() -> Shell<'a> {
        Shell {
            entries: Vec::new(),
            index: HashMap::new(),
            judged: false,
        }
    }

    /// `entry` in its key's place, or after the others when the key is new.
    fn put(&mut self, entry: Entry<'a>) {
        match self.index.get(&(entry.section, entry.key)) {
            Some(&at) => self.entries[at] = entry,
            None => {
                self.index
                    .insert((entry.section, entry.key), self.entries.len());
                self.entries.push(entry);
            }
        }
    }

    /// This file's keys with `user`'s over them, as Omarchy's shell merges the two (design, D78;
    /// its `Color.qml`, `mergeShell`): a key the user gives takes the user's value in this key's
    /// place, a key only the user gives comes after them, in the user's order. Each file was read
    /// on its own first, and a value is merged whatever it holds.
    fn under(mut self, user: Shell<'a>) -> Shell<'a> {
        for entry in user.entries {
            self.put(entry);
        }
        self
    }

    /// `key` of `[section]`, as written. A quoted text of white space alone is missing, as
    /// Omarchy's `[controls]` reader takes it (design, D71).
    fn get(&self, section: &str, key: &str) -> Option<Entry<'a>> {
        self.raw(section, key).filter(|entry| !blank(entry.value))
    }

    /// `key` of `[section]`, as written, a quoted text of white space alone included: an alpha
    /// reads one as 0, as JavaScript's `Number` reads it (design, D77).
    fn raw(&self, section: &str, key: &str) -> Option<Entry<'a>> {
        let &at = self.index.get(&(section, key))?;
        Some(self.entries[at])
    }

    /// Whether the merged keys give `[section]` at least one key.
    fn has(&self, section: &str) -> bool {
        self.entries.iter().any(|entry| entry.section == section)
    }

    /// `key` of `[controls]` or of `[style]`, `[controls]`' old name, which Omarchy's shell reads
    /// as one (design, D73; its `Style.qml`, `applyShellValues`): where both give it, the one
    /// whose `section.key` first appears later in the merged keys (D78), with its own last value.
    /// With the section it is read from, where a chain of references starts. A quoted text of
    /// white space alone is missing, as [`Shell::get`] reads it.
    fn control(&self, key: &str) -> Option<Entry<'a>> {
        self.control_raw(key).filter(|entry| !blank(entry.value))
    }

    /// [`Shell::control`], a quoted text of white space alone included, for an alpha (D77).
    fn control_raw(&self, key: &str) -> Option<Entry<'a>> {
        let at = ["controls", "style"]
            .into_iter()
            .filter_map(|section| self.index.get(&(section, key)).copied())
            .max()?;
        Some(self.entries[at])
    }

    /// The colour a colour key's `value` gives (design, D71 and D72): its first part that isn't
    /// an angle; that part, lowercased, as a `section.key` of the merged keys, of either file
    /// (D78), whose value is read again the same way; else a role, lowercased, in the theme's own
    /// colours; else one of D71's literal forms. A number or a list is no colour. The chain must
    /// end: a reference to a key it has already followed, starting with `start`, the key being
    /// read, is a loop, and a 17th reference is refused. The colour keeps its own alpha: the
    /// reading key's alpha, never a followed key's, then replaces it in a fill, a background and
    /// the picture picker's frames, and multiplies it in a border (D76).
    fn colour(
        &self,
        start: (&str, &str),
        value: Value<'a>,
        own: OwnColours,
    ) -> Result<Rgba, Refusal> {
        let mut followed = vec![start];
        let mut value = value;
        loop {
            let (Value::Quoted(text) | Value::Word(text)) = value else {
                return Err(Refusal::Malformed);
            };
            let part = first_part(text).ok_or(Refusal::Malformed)?;
            let name = part.to_lowercase();
            let Some((key, next)) = self.reference(&name) else {
                return own
                    .role(&name)
                    .or_else(|| literal(part))
                    .ok_or(Refusal::Malformed);
            };
            if followed.contains(&key) {
                return Err(Refusal::Loop);
            }
            if followed.len() > MAX_REFERENCES {
                return Err(Refusal::TooLong);
            }
            followed.push(key);
            value = next;
        }
    }

    /// The key a lowercased `section.key` names, as the file writes it, and its value. A name
    /// written otherwise names no key: `Palette.Card` is `palette.card`, never `[Palette]`'s
    /// `Card`.
    fn reference(&self, name: &str) -> Option<((&'a str, &'a str), Value<'a>)> {
        let (section, key) = name.split_once('.')?;
        let entry = self.raw(section, key)?;
        Some(((entry.section, entry.key), entry.value))
    }
}

/// The most references a colour follows (design, D72): a 17th is refused.
const MAX_REFERENCES: usize = 16;

/// Why a `shell.toml` value gives nothing (design, D71 and D72).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Refusal {
    /// It isn't of its key's kind: no colour of D71's, no finite number (D77), no widths; or a
    /// reference to a key the file lacks, or to a value that is no colour.
    Malformed,
    /// A reference names a key the chain has already followed.
    Loop,
    /// The chain would follow a 17th reference.
    TooLong,
}

/// White space as JavaScript's `\s` counts it, which Omarchy's shell trims and splits with: its
/// white space and line terminators, that is Unicode's White_Space but U+0085, and U+FEFF, so a
/// byte-order mark goes too (design, D71; MDN, Lexical grammar).
fn js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// What a section's or a key's name is made of: an ASCII letter or digit, `_` or `-`.
fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// Whether `rest` ends a line: white space, then nothing or a `#` comment, which runs to the end
/// with no line terminator in it (JavaScript's `.`).
fn line_end(rest: &str) -> bool {
    let rest = rest.trim_start_matches(js_space);
    rest.is_empty() || (rest.starts_with('#') && !rest.contains(['\r', '\u{2028}', '\u{2029}']))
}

/// `[name]`'s name, a comment after it allowed.
fn section_line(line: &str) -> Option<&str> {
    let (name, rest) = line.strip_prefix('[')?.split_once(']')?;
    (!name.is_empty() && name.chars().all(name_char) && line_end(rest)).then_some(name)
}

/// `key = value`: the key, and the value of one of [`Value`]'s kinds, a comment after it allowed.
/// A quoted value is one or more characters, neither `"` nor `'` among them, and either quote
/// opens or closes it, as in Omarchy's shell.
fn key_line(line: &str) -> Option<(&str, Value<'_>)> {
    let split = line.find(|c| !name_char(c)).unwrap_or(line.len());
    let (key, rest) = line.split_at(split);
    let rest = rest
        .trim_start_matches(js_space)
        .strip_prefix('=')?
        .trim_start_matches(js_space);
    let first = rest.chars().next()?;
    let (value, after) = if first == '"' || first == '\'' {
        let body = &rest[1..];
        let end = body.find(['"', '\''])?;
        if end == 0 {
            return None;
        }
        (Value::Quoted(&body[..end]), &body[end + 1..])
    } else if first == '-' || first.is_ascii_digit() {
        let mut end = number_len(rest)?;
        let mut count = 1;
        while count < 4 {
            let after = &rest[end..];
            let gap = after.len() - after.trim_start_matches(js_space).len();
            match number_len(&after[gap..]) {
                Some(len) if gap > 0 => {
                    end += gap + len;
                    count += 1;
                }
                _ => break,
            }
        }
        let text = &rest[..end];
        let value = if count == 1 {
            Value::Number(text)
        } else {
            Value::List(text)
        };
        (value, &rest[end..])
    } else if first.is_ascii_alphabetic() {
        let end = rest.find(|c| !name_char(c)).unwrap_or(rest.len());
        (Value::Word(&rest[..end]), &rest[end..])
    } else {
        return None;
    };
    (!key.is_empty() && line_end(after)).then_some((key, value))
}

/// The length of the number `-?\d+(\.\d+)?` that `text` starts with, ASCII digits only.
fn number_len(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let digits = |from: usize| {
        bytes.get(from..).map_or(0, |rest| {
            rest.iter().take_while(|b| b.is_ascii_digit()).count()
        })
    };
    let sign = usize::from(bytes.first() == Some(&b'-'));
    let whole = digits(sign);
    if whole == 0 {
        return None;
    }
    let mut len = sign + whole;
    if bytes.get(len) == Some(&b'.') {
        let fraction = digits(len + 1);
        if fraction > 0 {
            len += 1 + fraction;
        }
    }
    Some(len)
}

/// A gradient's or a colour's first part, between runs of white space, that isn't an angle,
/// `-?\d+(\.\d+)?deg`, wherever the angle stands (Omarchy's `firstColorToken`); `None` when every
/// part is one, or there is none.
fn first_part(text: &str) -> Option<&str> {
    text.split(js_space)
        .filter(|part| !part.is_empty())
        .find(|part| {
            !part
                .strip_suffix("deg")
                .is_some_and(|n| number_len(n) == Some(n.len()))
        })
}

/// A colour in one of D71's literal forms (Omarchy's `canonicalColor`), or `None`: `#RGB`,
/// `#RRGGBB`, `#RRGGBBAA`; `rgb(RRGGBB)` and `rgba(RRGGBBAA)`, decimal `rgb(r,g,b)` and
/// `rgba(r,g,b,a)`, `rgb` and `rgba` in any case; `0xAARRGGBB`, its `x` lowercase. Hex digits are
/// `0`–`9`, `a`–`f` and `A`–`F`, and decimal ones `0`–`9`, never another script's.
fn literal(part: &str) -> Option<Rgba> {
    let opaque = |[r, g, b]: [u8; 3]| Rgba {
        rgb: Rgb([r, g, b]),
        alpha: 1.0,
    };
    let with_alpha = |[r, g, b, a]: [u8; 4]| Rgba {
        rgb: Rgb([r, g, b]),
        alpha: f64::from(a) / 255.0,
    };
    if let Some(hex) = part.strip_prefix('#') {
        return match hex.len() {
            3 => {
                // Each digit doubled: `#1a2` is `#11aa22`.
                let digit = |i: usize| {
                    let d = hex.get(i..=i)?;
                    if d.bytes().all(|b| b.is_ascii_hexdigit()) {
                        u8::from_str_radix(d, 16).ok().map(|n| n * 17)
                    } else {
                        None
                    }
                };
                Some(opaque([digit(0)?, digit(1)?, digit(2)?]))
            }
            6 => hex_bytes(hex).map(opaque),
            8 => hex_bytes(hex).map(with_alpha),
            _ => None,
        };
    }
    if let Some(hex) = part.strip_prefix("0x") {
        let [a, r, g, b] = hex_bytes(hex)?;
        return Some(with_alpha([r, g, b, a]));
    }
    let (name, inner) = part.strip_suffix(')')?.split_once('(')?;
    if name.eq_ignore_ascii_case("rgb") {
        hex_bytes(inner)
            .map(opaque)
            .or_else(|| decimal_colour(inner, false))
    } else if name.eq_ignore_ascii_case("rgba") {
        hex_bytes(inner)
            .map(with_alpha)
            .or_else(|| decimal_colour(inner, true))
    } else {
        None
    }
}

/// `N` bytes of two hex digits each, when `hex` is exactly that.
fn hex_bytes<const N: usize>(hex: &str) -> Option<[u8; N]> {
    if hex.len() != 2 * N || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = [0; N];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(bytes)
}

/// Decimal `r,g,b`, or `r,g,b,a` when `alpha` (design, D71): no spaces; each channel decimal
/// digits, 255 when it is more, however many digits; the alpha a decimal number (`0.5`, `.5`,
/// `1.`, `1`), 1 when it is more.
fn decimal_colour(inner: &str, alpha: bool) -> Option<Rgba> {
    let mut parts = inner.split(',');
    let mut channel = || {
        let digits = parts.next()?;
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let significant = digits.trim_start_matches('0');
        Some(if significant.len() > 3 {
            u8::MAX
        } else {
            significant
                .parse::<u16>()
                .map_or(0, |n| u8::try_from(n).unwrap_or(u8::MAX))
        })
    };
    let rgb = Rgb([channel()?, channel()?, channel()?]);
    let alpha = if alpha {
        let text = parts.next()?;
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
        if whole.len() + fraction.len() == 0 || !digits(whole) || !digits(fraction) {
            return None;
        }
        // Digits with at most one `.`, which `f64`'s parser takes; one too long is infinite,
        // and more than 1.
        text.parse::<f64>().ok()?.min(1.0)
    } else {
        1.0
    };
    parts.next().is_none().then_some(Rgba { rgb, alpha })
}

/// A `shell.toml` key's problem line (design, D71 to D73): missing, judged on the merged keys and
/// so under `shell.toml:` (D78); or its value as its file gives it and why it isn't accepted,
/// under that file's label, a chain of references under the label of the value it starts from;
/// then what is used in its place.
fn shell_problem(key: &str, refused: Option<(Entry<'_>, Refusal)>, used: &str) -> String {
    match refused {
        None => format!("shell.toml: `{key}` is missing; {used} is used"),
        Some((entry, why)) => {
            let why = match why {
                Refusal::Malformed => "",
                Refusal::Loop => ": its references loop",
                Refusal::TooLong => ": more than 16 references",
            };
            format!(
                "{}: `{key}` = {} isn't accepted{why}; {used} is used",
                entry.file.label(),
                entry.value.shown()
            )
        }
    }
}

/// An alpha key's value as [`Alpha::of`] reads it (design, D77): the alpha, its line in
/// `problems`, under its file's label, when it is clamped, or `fallback`, named `used` in the
/// line, when it is refused.
fn alpha_of(
    key: &str,
    entry: Entry<'_>,
    fallback: f64,
    used: &str,
    problems: &mut Vec<String>,
) -> f64 {
    match Alpha::of(entry.value) {
        Alpha::Used(alpha) => alpha,
        Alpha::Clamped(alpha) => {
            problems.push(format!(
                "{}: `{key}` = {} is outside 0 to 1; {} is used",
                entry.file.label(),
                entry.value.shown(),
                decimal(alpha)
            ));
            alpha
        }
        Alpha::Refused => {
            problems.push(shell_problem(key, Some((entry, Refusal::Malformed)), used));
            fallback
        }
    }
}

/// `shell.toml` `[controls]`, read with `[style]`, its old name (design, D73). A missing or
/// refused key falls back as Omarchy's shell does (its `Style.qml` and `Border.qml`; D73, the
/// owner's answer to Q-UIX-5, in place of decisions log D32): a state's colour the theme's own
/// foreground, the pressed and focus colours the hover colour, a state's border its state's
/// colour, an alpha Omarchy's own default (the focus alphas the hover ones as read), and the
/// widths Omarchy's chain (D70). Without the theme's file or the section, all of them, under one
/// line, but for what the user's own file gives (D78).
fn controls(shell: &Shell<'_>, own: OwnColours, problems: &mut Vec<String>) -> ReadControls {
    let present = shell.has("controls") || shell.has("style");
    if shell.judged && !present {
        problems.push("shell.toml: no [controls]; Omarchy's own defaults are used".to_owned());
    }
    let mut read = Reader {
        shell,
        own,
        problems,
        quiet: !(shell.judged && present),
    };
    let fg = Rgba {
        rgb: own.fg,
        alpha: 1.0,
    };
    let foreground = "the theme's foreground";
    let normal = read.colour("normal-color", fg, foreground);
    let normal_border = read.colour("normal-border", normal, "`normal-color`");
    let hover = read.colour("hover-cursor-color", fg, foreground);
    let hover_border = read.colour("hover-cursor-border", hover, "`hover-cursor-color`");
    let focus = read.focus_colour(hover);
    let focus_border = read.colour("focus-border", focus, "`focus-color`");
    let selected = read.colour("selected-color", fg, foreground);
    let selected_border = read.colour("selected-border", selected, "`selected-color`");
    // The pressed fill (D70): a given `pressed-color`; without one, the hover colour (D73).
    // Omarchy's template writes none, so a missing one is no problem.
    let pressed = read
        .optional_colour("pressed-color", "`hover-cursor-color`")
        .unwrap_or(hover);
    // Omarchy's own normal width, 1 px.
    let normal_width = read.widths("normal-border-width", Widths([1.0; 4]));
    // A state's width, followed as on or off (D70): 0 on every side drops that state's border,
    // written at alpha 0 and drawn at the normal width, so nothing moves; any other width is the
    // normal width too. Missing, hover takes the normal width and focus the hover width, Omarchy's
    // chain (its shell's `Style.qml`).
    let hover_width = read.widths_or(
        "hover-cursor-border-width",
        normal_width,
        "`normal-border-width`",
    );
    let focus_width = read.widths_or(
        "focus-border-width",
        hover_width,
        "`hover-cursor-border-width`",
    );
    let unless_off = |border: Rgba, width: Widths| {
        if width.0.iter().all(|w| *w == 0.0) {
            Rgba {
                alpha: 0.0,
                ..border
            }
        } else {
            border
        }
    };
    // The chosen state's own width (D67): 0 in Omarchy's template, no border. Any other is drawn
    // at the normal width, so nothing moves.
    let selected_width = read.widths("selected-border-width", Widths([0.0; 4]));
    // Omarchy's own alphas (D73); the focus ones the hover ones as read.
    let normal_fill_alpha = read.omarchy_alpha("normal-fill-alpha", 0.04);
    let normal_border_alpha = read.omarchy_alpha("normal-border-alpha", 0.4);
    let hover_fill_alpha = read.omarchy_alpha("hover-cursor-fill-alpha", 0.08);
    let hover_border_alpha = read.omarchy_alpha("hover-cursor-border-alpha", 0.25);
    let focus_fill_alpha = read.alpha(
        "focus-fill-alpha",
        hover_fill_alpha,
        "`hover-cursor-fill-alpha`",
    );
    let focus_border_alpha = read.alpha(
        "focus-border-alpha",
        hover_border_alpha,
        "`hover-cursor-border-alpha`",
    );
    let selected_fill_alpha = read.omarchy_alpha("selected-fill-alpha", 0.18);
    let selected_border_alpha = read.omarchy_alpha("selected-border-alpha", 1.0);
    let pressed_fill_alpha = read.omarchy_alpha("pressed-fill-alpha", 0.22);
    // A fill takes its alpha in place of the colour's own, and a border multiplies the two (D76).
    let selected_border = selected_border.times(selected_border_alpha);
    let controls = Controls {
        normal_fill: normal.at(normal_fill_alpha),
        normal_border: normal_border.times(normal_border_alpha),
        normal_border_width: normal_width,
        hover_fill: hover.at(hover_fill_alpha),
        hover_border: unless_off(hover_border.times(hover_border_alpha), hover_width),
        focus_fill: focus.at(focus_fill_alpha),
        focus_border: unless_off(focus_border.times(focus_border_alpha), focus_width),
        selected_fill: selected.at(selected_fill_alpha),
        selected_border,
        pressed_fill: pressed.at(pressed_fill_alpha),
    };
    ReadControls {
        controls,
        toggle_border: if selected_width.0.iter().any(|w| *w > 0.0) {
            selected_border
        } else {
            Rgba {
                alpha: 0.0,
                ..selected_border
            }
        },
    }
}

/// `[controls]` as read: its tokens, and what the chosen state takes from it (design, D67).
struct ReadControls {
    controls: Controls,
    /// A chosen toggle's border: `selected-border` at its alpha, or at alpha 0 while
    /// `selected-border-width` is 0 on every side.
    toggle_border: Rgba,
}

/// The alpha of a tile's border that Omarchy's picture picker gives when its theme doesn't: its
/// shell's own default (`Color.qml`, `imagePicker`; design, D67, revised 2026-12-02).
const PICKER_UNSELECTED_ALPHA: f64 = 0.28;

/// The width in px of the frame Omarchy's picture picker strokes around a chosen picture
/// (`ImagePicker.qml`, `strokeWidth: item.selected ? 3 : 1`; design, D67, revised 2026-12-02).
const PICKER_FRAME: f64 = 3.0;

/// `shell.toml` `[image-picker]`, Omarchy's picture picker (design, D67): a chosen tile's frame,
/// `selected-border` at its alpha, and the other tiles' border, `unselected-border` at its alpha,
/// read as `[tooltip]` is. A missing key takes Omarchy's own default, each on its own (revised
/// 2026-12-02): the theme's accent at 1.0 for the chosen tile, its foreground at 0.28 for the
/// others. Each frame is its colour at its alpha alone, the colour's own alpha replaced, as
/// Omarchy's `composed` gives it (D76).
fn picker(shell: &Shell<'_>, own: OwnColours, problems: &mut Vec<String>) -> (Rgba, Rgba) {
    let mut read = Section::new(shell, "image-picker", own, problems);
    let opaque = |rgb| Rgba { rgb, alpha: 1.0 };
    let selected = read.colour("selected-border", opaque(own.accent), "the theme's accent");
    let selected_alpha = read.alpha("selected-border-alpha");
    let unselected = read.colour(
        "unselected-border",
        opaque(own.fg),
        "the theme's foreground",
    );
    let unselected_alpha =
        read.alpha_or("unselected-border-alpha", PICKER_UNSELECTED_ALPHA, "0.28");
    (selected.at(selected_alpha), unselected.at(unselected_alpha))
}

/// Reads `[controls]` keys, `[style]`'s with them, noting each one missing or rejected.
struct Reader<'a> {
    shell: &'a Shell<'a>,
    /// The roles a colour may name.
    own: OwnColours,
    problems: &'a mut Vec<String>,
    /// No `[controls]` or `[style]` at all, or no theme's file: one problem said so already.
    quiet: bool,
}

impl<'a> Reader<'a> {
    fn value(&self, key: &str) -> Option<Entry<'a>> {
        self.shell.control(key)
    }

    fn missing(&mut self, key: &str, used: &str) {
        if !self.quiet {
            self.problems.push(shell_problem(key, None, used));
        }
    }

    /// A colour key, any form D71 gives, a reference followed from its own section (D72), with
    /// its own alpha; `fallback`, named `used` in the problem line, when it is missing or refused.
    fn colour(&mut self, key: &str, fallback: Rgba, used: &str) -> Rgba {
        match self.value(key) {
            None => {
                self.missing(key, used);
                fallback
            }
            Some(entry) => self
                .shell
                .colour((entry.section, key), entry.value, self.own)
                .unwrap_or_else(|why| {
                    self.problems
                        .push(shell_problem(key, Some((entry, why)), used));
                    fallback
                }),
        }
    }

    /// A colour key Omarchy's template doesn't write (D70): `None`, and no problem, when it is
    /// missing; `None` with its problem line, `used` standing in, when it isn't a colour.
    fn optional_colour(&mut self, key: &str, used: &str) -> Option<Rgba> {
        let entry = self.value(key)?;
        self.shell
            .colour((entry.section, key), entry.value, self.own)
            .map_err(|why| {
                self.problems
                    .push(shell_problem(key, Some((entry, why)), used));
            })
            .ok()
    }

    /// `focus-color`: its words `hover`, `hover-cursor` and `inherit`, trimmed and in any letter
    /// case, name the hover colour with no problem line, as in Omarchy's shell; any other value is
    /// a colour, the hover colour standing in when it is missing or refused (design, D73).
    fn focus_colour(&mut self, hover: Rgba) -> Rgba {
        let word = match self.value("focus-color").map(|entry| entry.value) {
            Some(Value::Quoted(text) | Value::Word(text)) => {
                text.trim_matches(js_space).to_lowercase()
            }
            _ => String::new(),
        };
        if ["hover", "hover-cursor", "inherit"].contains(&word.as_str()) {
            hover
        } else {
            self.colour("focus-color", hover, "`hover-cursor-color`")
        }
    }

    /// An alpha, read as Omarchy's readers read it ([`alpha_of`], D77): bare or in quotes, one
    /// outside 0 to 1 clamped with its line; `fallback`, named `used` in the problem line, when it
    /// is missing or refused.
    fn alpha(&mut self, key: &str, fallback: f64, used: &str) -> f64 {
        match self.shell.control_raw(key) {
            None => {
                self.missing(key, used);
                fallback
            }
            Some(entry) => alpha_of(key, entry, fallback, used, self.problems),
        }
    }

    /// An alpha whose fallback is Omarchy's own `default` (its shell's `Style.qml`; design, D73),
    /// named so in the problem line.
    fn omarchy_alpha(&mut self, key: &str, default: f64) -> f64 {
        self.alpha(key, default, &format!("Omarchy's {default:?}"))
    }

    /// A border width, `fallback` when it is missing or rejected: the same as the default theme's
    /// for the widths read so (D70).
    fn widths(&mut self, key: &str, fallback: Widths) -> Widths {
        self.widths_or(key, fallback, "the default theme's value")
    }

    /// A border width: one to four widths, CSS's four sides (`N`, `"Y X"`, `"T X B"`,
    /// `"T R B L"`), then the per-side keys `<key>-top` and so on over them, as `shell.toml`'s
    /// own comment describes; `fallback`, named `used` in the problem line, when it is missing or
    /// rejected.
    fn widths_or(&mut self, key: &str, fallback: Widths, used: &str) -> Widths {
        let mut widths = match self.value(key) {
            None => {
                self.missing(key, used);
                fallback
            }
            Some(entry) => four_sides(entry.value).unwrap_or_else(|| {
                self.problems
                    .push(shell_problem(key, Some((entry, Refusal::Malformed)), used));
                fallback
            }),
        };
        for (side, name) in ["top", "right", "bottom", "left"].into_iter().enumerate() {
            let side_key = format!("{key}-{name}");
            if let Some(entry) = self.value(&side_key) {
                match entry.value.number().filter(|w| width_ok(*w)) {
                    Some(width) => widths.0[side] = width,
                    None => self.problems.push(shell_problem(
                        &side_key,
                        Some((entry, Refusal::Malformed)),
                        used,
                    )),
                }
            }
        }
        widths
    }
}

/// A theme's own colours: the roles a `shell.toml` colour may name (design, D71), and the colours
/// the fallbacks of Omarchy's template are written in.
#[derive(Clone, Copy)]
struct OwnColours {
    bg: Rgb,
    fg: Rgb,
    accent: Rgb,
    /// The role `urgent`, Omarchy's name for the theme's red.
    red: Rgb,
    muted: Rgb,
}

impl OwnColours {
    /// The colour of a role, its name lowercased (design, D71): `foreground` and `text` the
    /// theme's foreground, `accent`, `urgent` its red, `muted` and `background`, each opaque; and
    /// `transparent`, black at alpha 0.
    fn role(self, name: &str) -> Option<Rgba> {
        let rgb = match name {
            "foreground" | "text" => self.fg,
            "accent" => self.accent,
            "urgent" => self.red,
            "muted" => self.muted,
            "background" => self.bg,
            "transparent" => {
                return Some(Rgba {
                    rgb: Rgb([0, 0, 0]),
                    alpha: 0.0,
                });
            }
            _ => return None,
        };
        Some(Rgba { rgb, alpha: 1.0 })
    }
}

/// The two sections of `shell.toml` that GTK draws on surfaces of their own (design, D58).
#[derive(Clone, Copy)]
enum Flyout {
    /// `[tooltip]`: hover tooltips.
    Tooltip,
    /// `[popups]`: every flyout of Omarchy's bar, its dropdowns included; here, the open list.
    Popups,
}

/// `shell.toml` `[tooltip]` or `[popups]` as the theme gives it (design, D58, revised on
/// 2026-12-01, and D70). A missing or rejected key takes what Omarchy's shell falls back to, in
/// this theme's own colours (its `Color.qml`): its background, its foreground, and for the border
/// its foreground (a tooltip) or its accent (the list); an alpha is 1.0, as since D58 (D73's
/// Omarchy alphas are `[controls]`' alone). A reference the theme gives, such as the template's
/// `hyprland.active-border`, is followed to its colour (D72). The background is its colour at
/// `background-alpha` alone, and the border its colour's own alpha times `border-alpha`, as in
/// Omarchy's shell (D76). The widths, which Omarchy's template doesn't write, are no problem when
/// missing: a tooltip's is the normal width and at least 1 px on each side, as Omarchy's button
/// tooltips, and the list's the normal width, as its dropdowns.
fn flyout(
    shell: &Shell<'_>,
    which: Flyout,
    own: OwnColours,
    normal_width: Widths,
    problems: &mut Vec<String>,
) -> Surface {
    let (name, border_else, border_else_name, width_else, width_else_name) = match which {
        Flyout::Tooltip => (
            "tooltip",
            own.fg,
            "the theme's foreground",
            Widths(normal_width.0.map(|w| w.max(1.0))),
            "the normal width, at least 1 px",
        ),
        Flyout::Popups => (
            "popups",
            own.accent,
            "the theme's accent",
            normal_width,
            "the normal width",
        ),
    };
    let opaque = |rgb| Rgba { rgb, alpha: 1.0 };
    let mut read = Section::new(shell, name, own, problems);
    let bg = read.colour("background", opaque(own.bg), "the theme's background");
    let bg_alpha = read.alpha("background-alpha");
    let fg = read.colour("text", opaque(own.fg), "the theme's foreground");
    let border = read.colour("border", opaque(border_else), border_else_name);
    let border_alpha = read.alpha("border-alpha");
    let border_width = read.widths("border-width", width_else, width_else_name);
    Surface {
        bg: bg.at(bg_alpha),
        // Text stays opaque: its own alpha is dropped, as a `colors.toml` colour's is.
        fg: fg.rgb,
        border: border.times(border_alpha),
        border_width,
    }
}

/// Reads a section of `shell.toml` other than `[controls]`, naming each key `<section>.<key>` in
/// its problem lines.
struct Section<'a> {
    name: &'static str,
    shell: &'a Shell<'a>,
    /// Whether a key it lacks is named: the theme's file was read, and the merged keys give the
    /// section at least one key.
    named: bool,
    /// The roles a colour may name.
    own: OwnColours,
    problems: &'a mut Vec<String>,
}

impl<'a> Section<'a> {
    /// The section `name` of `shell`. Without the theme's `shell.toml`, its one line was said;
    /// without the section in either file, one line says so; either way its keys take their
    /// fallbacks quietly.
    fn new(
        shell: &'a Shell<'a>,
        name: &'static str,
        own: OwnColours,
        problems: &'a mut Vec<String>,
    ) -> Section<'a> {
        let present = shell.has(name);
        if shell.judged && !present {
            problems.push(format!("shell.toml: no [{name}]; its fallbacks are used"));
        }
        Section {
            name,
            shell,
            named: shell.judged && present,
            own,
            problems,
        }
    }

    fn value(&self, key: &str) -> Option<Entry<'a>> {
        self.shell.get(self.name, key)
    }

    fn missing(&mut self, key: &str, used: &str) {
        if self.named {
            let key = format!("{}.{key}", self.name);
            self.problems.push(shell_problem(&key, None, used));
        }
    }

    fn rejected(&mut self, key: &str, entry: Entry<'_>, why: Refusal, used: &str) {
        let key = format!("{}.{key}", self.name);
        self.problems
            .push(shell_problem(&key, Some((entry, why)), used));
    }

    /// A colour key, any form D71 gives, a reference followed (D72), with its own alpha.
    fn colour(&mut self, key: &str, fallback: Rgba, used: &str) -> Rgba {
        let Some(entry) = self.value(key) else {
            self.missing(key, used);
            return fallback;
        };
        match self.shell.colour((self.name, key), entry.value, self.own) {
            Ok(colour) => colour,
            Err(why) => {
                self.rejected(key, entry, why, used);
                fallback
            }
        }
    }

    /// An alpha, 1.0 when it is missing or rejected: a tooltip's and the list's, as since D58, and
    /// the picker's chosen frame, Omarchy's own (D67). `[controls]`' alphas take Omarchy's own
    /// defaults instead (D73).
    fn alpha(&mut self, key: &str) -> f64 {
        self.alpha_or(key, 1.0, "1.0")
    }

    /// An alpha, read as Omarchy's readers read it ([`alpha_of`], D77); `fallback` (`used` in the
    /// line) when it is missing or rejected.
    fn alpha_or(&mut self, key: &str, fallback: f64, used: &str) -> f64 {
        match self.shell.raw(self.name, key) {
            None => {
                self.missing(key, used);
                fallback
            }
            Some(entry) => {
                let key = format!("{}.{key}", self.name);
                alpha_of(&key, entry, fallback, used, self.problems)
            }
        }
    }

    /// A border width as `[controls]` reads one, CSS's four sides and the per-side keys over them
    /// (decisions log D30); `fallback`, and no problem, when the key is missing, and `fallback`,
    /// named `used`, when it is rejected (D70).
    fn widths(&mut self, key: &str, fallback: Widths, used: &str) -> Widths {
        let mut widths = match self.value(key) {
            None => fallback,
            Some(entry) => four_sides(entry.value).unwrap_or_else(|| {
                self.rejected(key, entry, Refusal::Malformed, used);
                fallback
            }),
        };
        for (side, name) in ["top", "right", "bottom", "left"].into_iter().enumerate() {
            let side_key = format!("{key}-{name}");
            if let Some(entry) = self.value(&side_key) {
                match entry.value.number().filter(|w| width_ok(*w)) {
                    Some(width) => widths.0[side] = width,
                    None => {
                        let used = format!("`{}.{key}`", self.name);
                        self.rejected(&side_key, entry, Refusal::Malformed, &used);
                    }
                }
            }
        }
        widths
    }
}

impl Rgba {
    /// The same colour at `alpha`, its own alpha replaced: a fill's, a background's and the
    /// picture picker's frames' (design, D76; Omarchy's `Util.alpha`).
    #[must_use]
    fn at(self, alpha: f64) -> Rgba {
        Rgba {
            rgb: self.rgb,
            alpha,
        }
    }

    /// The same colour, its alpha times `alpha`: a border's (design, D76; decisions log D39;
    /// Omarchy's `canonicalColor`).
    #[must_use]
    fn times(self, alpha: f64) -> Rgba {
        Rgba {
            rgb: self.rgb,
            alpha: self.alpha * alpha,
        }
    }
}

fn width_ok(width: f64) -> bool {
    (0.0..=MAX_BORDER_WIDTH).contains(&width)
}

/// A number, a list of two to four numbers, or a quoted text of one to four numbers separated by
/// spaces, as four sides; a word is none.
fn four_sides(value: Value<'_>) -> Option<Widths> {
    let finite = |part: &str| {
        let n: f64 = part.parse().ok()?;
        n.is_finite().then_some(n)
    };
    let list: Vec<f64> = match value {
        Value::Number(_) => vec![value.number()?],
        Value::List(text) => text
            .split(js_space)
            .filter(|part| !part.is_empty())
            .map(finite)
            .collect::<Option<_>>()?,
        Value::Quoted(text) => text.split_whitespace().map(finite).collect::<Option<_>>()?,
        Value::Word(_) => return None,
    };
    if !list.iter().all(|w| width_ok(*w)) {
        return None;
    }
    let sides = match *list.as_slice() {
        [all] => [all; 4],
        [vertical, horizontal] => [vertical, horizontal, vertical, horizontal],
        [top, horizontal, bottom] => [top, horizontal, bottom, horizontal],
        [top, right, bottom, left] => [top, right, bottom, left],
        _ => return None,
    };
    Some(Widths(sides))
}

/// A `colors.toml` colour in one of P10-05's shapes, or `None`. `shell.toml` takes D71's forms
/// ([`Shell::colour`]).
fn parse_colour(text: &str) -> Option<Rgba> {
    let mut parts: Vec<&str> = text.split_whitespace().collect();
    // A gradient's trailing angle, such as `45deg`.
    if parts.len() > 1
        && let Some(angle) = parts.last().and_then(|p| p.strip_suffix("deg"))
        && !angle.is_empty()
        && angle
            .strip_prefix('-')
            .unwrap_or(angle)
            .chars()
            .all(|c| c.is_ascii_digit())
    {
        parts.pop();
    }
    let colours: Vec<Rgba> = parts.iter().map(|p| one_colour(p)).collect::<Option<_>>()?;
    colours.first().copied()
}

fn one_colour(text: &str) -> Option<Rgba> {
    // The hex digits, and how many each shape takes.
    let (hex, lengths): (&str, &[usize]) = if let Some(hex) = text.strip_prefix('#') {
        (hex, &[6, 8])
    } else if let Some(hex) = text.strip_prefix("rgba(").and_then(|t| t.strip_suffix(')')) {
        (hex, &[8])
    } else {
        (text.strip_prefix("rgb(")?.strip_suffix(')')?, &[6])
    };
    if !lengths.contains(&hex.len()) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok();
    let rgb = Rgb([byte(0)?, byte(1)?, byte(2)?]);
    let alpha = if hex.len() == 8 {
        f64::from(byte(3)?) / 255.0
    } else {
        1.0
    };
    Some(Rgba { rgb, alpha })
}

fn missing(file: &str, key: &str) -> String {
    format!("{file}: `{key}` is missing; the default theme's value is used")
}

fn rejected(file: &str, key: &str, value: &toml::Value) -> String {
    let shown: String = one_line(&value.to_string()).chars().take(40).collect();
    format!("{file}: `{key}` = {shown} isn't accepted; the default theme's value is used")
}

fn missing_or_bad(file: &str, key: &str, value: Option<&toml::Value>, used: &str) -> String {
    match value {
        None => format!("{file}: `{key}` is missing; {used} is used"),
        Some(value) => {
            let shown: String = one_line(&value.to_string()).chars().take(40).collect();
            format!("{file}: `{key}` = {shown} isn't accepted; {used} is used")
        }
    }
}

/// `text` on one line: each control character, a line end included, a space.
pub(crate) fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// `fg` at `alpha` over `bg`, opaque.
pub fn blend(fg: Rgb, bg: Rgb, alpha: f64) -> Rgb {
    Rgb(std::array::from_fn(|i| {
        let mixed = alpha * f64::from(fg.0[i]) + (1.0 - alpha) * f64::from(bg.0[i]);
        mixed.round().clamp(0.0, 255.0) as u8
    }))
}

impl Rgb {
    /// `#rrggbb`.
    pub fn css(self) -> String {
        let [r, g, b] = self.0;
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    /// Each channel from 0 to 1, for cairo.
    pub fn unit(self) -> [f64; 3] {
        self.0.map(|c| f64::from(c) / 255.0)
    }
}

impl Rgba {
    /// `rgba(r, g, b, a)`, the alpha to three decimals.
    pub fn css(self) -> String {
        let [r, g, b] = self.rgb.0;
        format!("rgba({r}, {g}, {b}, {})", decimal(self.alpha))
    }
}

impl Widths {
    /// One width when the four sides are alike, else the four, as CSS writes them.
    pub fn css(self) -> String {
        let widths = self.0.map(|w| format!("{}px", decimal(w)));
        if widths.iter().all(|w| *w == widths[0]) {
            widths[0].clone()
        } else {
            widths.join(" ")
        }
    }
}

/// `n` to three decimals, without trailing zeros.
fn decimal(n: f64) -> String {
    let text = format!("{:.3}", n);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-0" {
        "0".to_owned()
    } else {
        text.to_owned()
    }
}

/// The unlit preview dot's alpha over the background (Preview column).
pub const UNLIT_ALPHA: f64 = 0.12;

/// The share of the foreground in the disabled colour, over the card: 0.40 in a dark theme and
/// 0.55 in a light one, which puts it at about the middle of the theme's own lightness range, so
/// it is weaker than the live text and still text, and in OpenDeepCool's own themes weaker than
/// `muted` too; an Omarchy theme's `muted` is its own and may be fainter
/// (`docs/design/settings-app.md`, Answers decided on 2026-11-24, Task 63, D55; D65).
const DISABLED_ALPHA_DARK: f64 = 0.40;
/// See [`DISABLED_ALPHA_DARK`].
const DISABLED_ALPHA_LIGHT: f64 = 0.55;

impl Tokens {
    /// The `:root` block.
    pub fn root(&self) -> String {
        let c = &self.controls;
        let fg_at = |alpha| {
            Rgba {
                rgb: self.fg,
                alpha,
            }
            .css()
        };
        let (tip, pop) = (&self.tooltip, &self.popups);
        // The window's ground and the cards' plate, and the banners' tints, with the window's
        // alpha (Tasks 45 and 51): solid unless the window is see-through. What must stay solid
        // (the preview's frame, the open list, the notice) uses `surface`.
        let alpha = window_style::alpha(self.opacity);
        // While the window isn't the active one: Omarchy's own alpha with an Omarchy theme, the
        // active one with OpenDeepCool's own (D66).
        let inactive = if self.corners.is_none() {
            window_style::inactive_alpha(self.opacity)
        } else {
            alpha
        };
        let at = |rgb, alpha| Rgba { rgb, alpha }.css();
        let (banner_error, banner_warn) = (
            blend(self.red, self.bg, 0.16),
            blend(self.yellow, self.bg, 0.14),
        );
        let sharp = self.corners == Some(WindowCorners::Sharp);
        // The chosen tile's inset ring under an Omarchy theme (D67, revised 2026-12-02): with its
        // border at the normal width, a 3 px frame, the picture picker's own width.
        let widest = c.normal_border_width.0.into_iter().fold(0.0, f64::max);
        let ring = (PICKER_FRAME - widest).max(0.0);
        let tokens: [(&str, String); 47] = [
            ("bg", self.bg.css()),
            ("surface", self.surface.css()),
            ("ground", at(self.bg, alpha)),
            ("plate", at(self.surface, alpha)),
            ("fg", self.fg.css()),
            ("muted", self.muted.css()),
            ("disabled", self.disabled().css()),
            ("accent", self.accent.css()),
            ("red", self.red.css()),
            ("yellow", self.yellow.css()),
            ("green", self.green.css()),
            ("selection", self.selection.css()),
            ("ctl-normal-fill", c.normal_fill.css()),
            ("ctl-normal-border", c.normal_border.css()),
            ("ctl-normal-border-width", c.normal_border_width.css()),
            ("ctl-hover-fill", c.hover_fill.css()),
            ("ctl-hover-border", c.hover_border.css()),
            ("ctl-focus-fill", c.focus_fill.css()),
            ("ctl-focus-border", c.focus_border.css()),
            ("ctl-selected-fill", c.selected_fill.css()),
            // The chosen state under an Omarchy theme (D67).
            ("ctl-selected-border", self.chosen.toggle_border.css()),
            ("pick-selected", self.chosen.pick_selected.css()),
            ("pick-unselected", self.chosen.pick_unselected.css()),
            ("pick-ring", format!("{}px", decimal(ring))),
            ("ctl-pressed-fill", c.pressed_fill.css()),
            // A tooltip and the open list's card (D58).
            ("tip-bg", tip.bg.css()),
            ("tip-fg", tip.fg.css()),
            ("tip-border", tip.border.css()),
            ("tip-border-width", tip.border_width.css()),
            ("pop-bg", pop.bg.css()),
            ("pop-fg", pop.fg.css()),
            ("pop-border", pop.border.css()),
            ("pop-border-width", pop.border_width.css()),
            ("radius", format!("{}px", self.radius)),
            ("radius-box", format!("{}px", self.radius_box)),
            ("radius-win", format!("{}px", self.radius_win())),
            ("radius-pill", format!("{}px", self.radius_pill())),
            // A scale's bar: a third of the pill's radius.
            ("radius-bar", format!("{}px", self.radius_pill() / 3)),
            ("radius-knob", if sharp { "0px" } else { "50%" }.to_owned()),
            // Fixed alphas of the design's mockups (`app.css`), computed here so the
            // stylesheet needs no colour functions.
            ("line", fg_at(LINE_ALPHA)),
            ("banner-error", at(banner_error, alpha)),
            ("banner-warn", at(banner_warn, alpha)),
            // The same surfaces while the window isn't the active one (D66).
            ("ground-backdrop", at(self.bg, inactive)),
            ("plate-backdrop", at(self.surface, inactive)),
            ("banner-error-backdrop", at(banner_error, inactive)),
            ("banner-warn-backdrop", at(banner_warn, inactive)),
            // The one literal the stylesheet needs, written once: the frameless icon buttons'
            // fill at rest, which a see-through window's ground shows through.
            ("none", "transparent".to_owned()),
        ];
        let mut root = String::from(":root {\n");
        for (name, value) in tokens {
            let _ = writeln!(root, "  --{name}: {value};");
        }
        root.push_str("}\n");
        root
    }

    /// The whole CSS: the `:root` block, then the stylesheet.
    pub fn css(&self) -> String {
        self.root() + STYLESHEET
    }

    /// The unlit preview dot, opaque over the preview frame's surface.
    pub fn unlit(&self) -> Rgb {
        blend(self.fg, self.surface, UNLIT_ALPHA)
    }

    /// The disabled colour: the foreground over the card, opaque. A disabled control's text, icon,
    /// knob and lit dots, and the frame of a chosen one. An Omarchy theme has no key for it, so
    /// it is derived from its own foreground and card, and never read or logged.
    pub fn disabled(&self) -> Rgb {
        let alpha = if self.dark {
            DISABLED_ALPHA_DARK
        } else {
            DISABLED_ALPHA_LIGHT
        };
        blend(self.fg, self.surface, alpha)
    }
}

#[cfg(test)]
mod tests;
