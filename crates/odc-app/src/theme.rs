//! The theme (`docs/design/settings-app.md`, Theme): the current Omarchy theme's `colors.toml`
//! and `shell.toml` (`[controls]`, and since D58 and D67 `[tooltip]`, `[popups]`,
//! `[image-picker]` and the `[hyprland]` colours they name), or OpenDeepCool's default theme, as
//! the design's tokens, and the CSS the app loads: a `:root` block of custom properties, then the
//! app's stylesheet, which uses only `var(--…)`.
//!
//! Every value is parsed before it reaches the CSS (owner, 2026-10-27; solution review P10-05):
//! a colour only as `#RRGGBB`, `#RRGGBBAA`, Hyprland's `rgb(RRGGBB)` or `rgba(RRGGBBAA)`, or a
//! Hyprland gradient of those (its first colour), and outside `[controls]` also as
//! `hyprland.<key>`, that key's colour; an alpha only as a number from 0 to 1. The CSS holds only
//! the values written back from what was parsed. A missing or rejected key takes the fallback its
//! section's reader gives it (`theme()`, `controls()`, `flyout()`, `picker()`), and a problem
//! names it.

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

/// The theme from the Omarchy theme's `colors.toml` and `shell.toml`, each `None` when it's
/// missing or unreadable. Without `colors.toml`, the whole default theme, dark.
pub fn theme(colors: Option<&str>, shell: Option<&str>) -> Theme {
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
    let shell = shell_table(shell, &mut problems);
    let read = controls(shell.as_ref(), fg, p, &mut problems);
    let controls = read.controls;
    let own = OwnColours { bg, fg, accent };
    let width = controls.normal_border_width;
    let tooltip = flyout(shell.as_ref(), Flyout::Tooltip, own, width, &mut problems);
    let popups = flyout(shell.as_ref(), Flyout::Popups, own, width, &mut problems);
    let (pick_selected, pick_unselected) = picker(shell.as_ref(), own, &mut problems);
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

/// `shell.toml` as a table: `None`, with its one problem line, when it is missing or isn't TOML.
/// Every section then takes its fallbacks under that one line.
fn shell_table(shell: Option<&str>, problems: &mut Vec<String>) -> Option<toml::Table> {
    match shell.map(str::parse::<toml::Table>) {
        None => {
            problems.push("shell.toml: missing; the default controls are used".to_owned());
            None
        }
        Some(Err(error)) => {
            problems.push(format!(
                "shell.toml: not TOML ({}); the default controls are used",
                one_line(&error.to_string())
            ));
            None
        }
        Some(Ok(table)) => Some(table),
    }
}

/// `shell.toml` `[controls]`. A missing or rejected colour key takes the theme's own foreground,
/// as Omarchy's template writes it, and an alpha or width the default theme's (decisions log
/// D32).
fn controls(
    shell: Option<&toml::Table>,
    fg: Rgb,
    p: &Palette,
    problems: &mut Vec<String>,
) -> ReadControls {
    let defaults = default_controls(fg, p);
    let Some(table) = shell else {
        return ReadControls {
            controls: defaults,
            // Omarchy's template's width, 0: no border.
            toggle_border: Rgba {
                alpha: 0.0,
                ..defaults.selected_border
            },
        };
    };
    let empty = toml::Table::new();
    let section = match table.get("controls") {
        Some(toml::Value::Table(section)) => section,
        _ => {
            problems.push("shell.toml: no [controls]; the default controls are used".to_owned());
            &empty
        }
    };
    let mut read = Reader {
        section,
        problems,
        quiet: section.is_empty(),
    };
    let normal = read.colour("normal-color", fg);
    let normal_border = read.colour("normal-border", fg);
    let hover = read.colour("hover-cursor-color", fg);
    let hover_border = read.colour("hover-cursor-border", fg);
    let focus = read.colour("focus-color", fg);
    let focus_border = read.colour("focus-border", fg);
    let selected = read.colour("selected-color", fg);
    let selected_border = read.colour("selected-border", fg);
    // The pressed fill (D70): a given `pressed-color`; without one, `normal-color`, as decisions
    // log D32 chose, until the owner answers Q-UIX-5. Omarchy's template writes none, so a
    // missing one is no problem.
    let pressed = read.optional_colour("pressed-color").unwrap_or(normal);
    let d = defaults;
    let normal_width = read.widths("normal-border-width", d.normal_border_width);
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
    let normal_border_alpha = read.alpha("normal-border-alpha", d.normal_border.alpha);
    let selected_border =
        selected_border.times(read.alpha("selected-border-alpha", d.selected_border.alpha));
    // The chosen state's own width (D67): 0 in Omarchy's template, no border. Any other is drawn
    // at the normal width, so nothing moves.
    let selected_width = read.widths("selected-border-width", Widths([0.0; 4]));
    let controls = Controls {
        normal_fill: normal.times(read.alpha("normal-fill-alpha", d.normal_fill.alpha)),
        normal_border: normal_border.times(normal_border_alpha),
        normal_border_width: normal_width,
        hover_fill: hover.times(read.alpha("hover-cursor-fill-alpha", d.hover_fill.alpha)),
        hover_border: unless_off(
            hover_border.times(read.alpha("hover-cursor-border-alpha", d.hover_border.alpha)),
            hover_width,
        ),
        focus_fill: focus.times(read.alpha("focus-fill-alpha", d.focus_fill.alpha)),
        focus_border: unless_off(
            focus_border.times(read.alpha("focus-border-alpha", d.focus_border.alpha)),
            focus_width,
        ),
        selected_fill: selected.times(read.alpha("selected-fill-alpha", d.selected_fill.alpha)),
        selected_border,
        pressed_fill: pressed.times(read.alpha("pressed-fill-alpha", d.pressed_fill.alpha)),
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
/// others.
fn picker(
    shell: Option<&toml::Table>,
    own: OwnColours,
    problems: &mut Vec<String>,
) -> (Rgba, Rgba) {
    let mut read = Section::new(shell, "image-picker", problems);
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
    (
        selected.times(selected_alpha),
        unselected.times(unselected_alpha),
    )
}

/// Reads `[controls]` keys, noting each one missing or rejected.
struct Reader<'a> {
    section: &'a toml::Table,
    problems: &'a mut Vec<String>,
    /// No `[controls]` at all: one problem said so already.
    quiet: bool,
}

impl Reader<'_> {
    fn note_missing(&mut self, key: &str) {
        if !self.quiet {
            self.problems.push(missing("shell.toml", key));
        }
    }

    /// A colour key, with its own alpha (from `#RRGGBBAA` or `rgba(…)`).
    fn colour(&mut self, key: &str, default: Rgb) -> Rgba {
        let fallback = Rgba {
            rgb: default,
            alpha: 1.0,
        };
        match self.section.get(key) {
            None => {
                self.note_missing(key);
                fallback
            }
            Some(value) => value.as_str().and_then(parse_colour).unwrap_or_else(|| {
                self.problems.push(rejected("shell.toml", key, value));
                fallback
            }),
        }
    }

    /// A colour key Omarchy's template doesn't write (D70): `None`, and no problem, when it is
    /// missing; `None` with its problem line, `normal-color` standing in, when it isn't a colour.
    fn optional_colour(&mut self, key: &str) -> Option<Rgba> {
        let value = self.section.get(key)?;
        let parsed = value.as_str().and_then(parse_colour);
        if parsed.is_none() {
            self.problems.push(missing_or_bad(
                "shell.toml",
                key,
                Some(value),
                "`normal-color`",
            ));
        }
        parsed
    }

    fn alpha(&mut self, key: &str, default: f64) -> f64 {
        match self.section.get(key) {
            None => {
                self.note_missing(key);
                default
            }
            Some(value) => number(value)
                .filter(|a| (0.0..=1.0).contains(a))
                .unwrap_or_else(|| {
                    self.problems.push(rejected("shell.toml", key, value));
                    default
                }),
        }
    }

    /// A border width, the default theme's when it is missing or rejected.
    fn widths(&mut self, key: &str, default: Widths) -> Widths {
        self.widths_or(key, default, "the default theme's value")
    }

    /// A border width: one to four widths, CSS's four sides (`N`, `"Y X"`, `"T X B"`,
    /// `"T R B L"`), then the per-side keys `<key>-top` and so on over them, as `shell.toml`'s
    /// own comment describes; `fallback`, named `used` in the problem line, when it is missing or
    /// rejected.
    fn widths_or(&mut self, key: &str, fallback: Widths, used: &str) -> Widths {
        let mut widths = match self.section.get(key) {
            None => {
                if !self.quiet {
                    self.problems
                        .push(missing_or_bad("shell.toml", key, None, used));
                }
                fallback
            }
            Some(value) => four_sides(value).unwrap_or_else(|| {
                self.problems
                    .push(missing_or_bad("shell.toml", key, Some(value), used));
                fallback
            }),
        };
        for (side, name) in ["top", "right", "bottom", "left"].into_iter().enumerate() {
            let side_key = format!("{key}-{name}");
            if let Some(value) = self.section.get(&side_key) {
                match number(value).filter(|w| width_ok(*w)) {
                    Some(width) => widths.0[side] = width,
                    None => self.problems.push(missing_or_bad(
                        "shell.toml",
                        &side_key,
                        Some(value),
                        used,
                    )),
                }
            }
        }
        widths
    }
}

/// A theme's own colours, which the fallbacks of Omarchy's template are written in.
#[derive(Clone, Copy)]
struct OwnColours {
    bg: Rgb,
    fg: Rgb,
    accent: Rgb,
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
/// its foreground (a tooltip) or its accent (the list); an alpha is 1.0 (the own theme's,
/// decisions log D32). A value `hyprland.<key>` the theme gives is still read from `[hyprland]`.
/// The widths, which Omarchy's template doesn't write, are no problem when missing: a tooltip's
/// is the normal width and at least 1 px on each side, as Omarchy's button tooltips, and the
/// list's the normal width, as its dropdowns.
fn flyout(
    shell: Option<&toml::Table>,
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
    let mut read = Section::new(shell, name, problems);
    let bg = read.colour("background", opaque(own.bg), "the theme's background");
    let bg_alpha = read.alpha("background-alpha");
    let fg = read.colour("text", opaque(own.fg), "the theme's foreground");
    let border = read.colour("border", opaque(border_else), border_else_name);
    let border_alpha = read.alpha("border-alpha");
    let border_width = read.widths("border-width", width_else, width_else_name);
    Surface {
        bg: bg.times(bg_alpha),
        // Text stays opaque: its own alpha is dropped, as a `colors.toml` colour's is.
        fg: fg.rgb,
        border: border.times(border_alpha),
        border_width,
    }
}

/// `key`'s table in `shell`, when it is one.
fn sub_table<'a>(shell: Option<&'a toml::Table>, key: &str) -> Option<&'a toml::Table> {
    match shell?.get(key)? {
        toml::Value::Table(table) => Some(table),
        _ => None,
    }
}

/// Reads a section of `shell.toml` other than `[controls]`, naming each key `<section>.<key>` in
/// its problem lines. A colour written `hyprland.<key>`, the one reference Omarchy's template
/// writes, is that key of `[hyprland]`, read once and parsed like any `shell.toml` colour; a key
/// `[hyprland]` lacks is rejected like a bad colour.
struct Section<'a> {
    name: &'static str,
    table: Option<&'a toml::Table>,
    hyprland: Option<&'a toml::Table>,
    problems: &'a mut Vec<String>,
}

impl<'a> Section<'a> {
    /// The section `name` of `shell`. Without `shell.toml`, its one line was said; without the
    /// section, one line says so, and its keys take their fallbacks quietly.
    fn new(
        shell: Option<&'a toml::Table>,
        name: &'static str,
        problems: &'a mut Vec<String>,
    ) -> Section<'a> {
        let table = sub_table(shell, name);
        if shell.is_some() && table.is_none() {
            problems.push(format!("shell.toml: no [{name}]; its fallbacks are used"));
        }
        Section {
            name,
            table,
            hyprland: sub_table(shell, "hyprland"),
            problems,
        }
    }

    fn value(&self, key: &str) -> Option<&'a toml::Value> {
        self.table?.get(key)
    }

    fn missing(&mut self, key: &str, used: &str) {
        if self.table.is_some() {
            let key = format!("{}.{key}", self.name);
            self.problems
                .push(missing_or_bad("shell.toml", &key, None, used));
        }
    }

    fn rejected(&mut self, key: &str, value: &toml::Value, used: &str) {
        let key = format!("{}.{key}", self.name);
        self.problems
            .push(missing_or_bad("shell.toml", &key, Some(value), used));
    }

    /// `[hyprland]`'s colour `key`, when it has one that parses.
    fn hyprland_colour(&self, key: &str) -> Option<Rgba> {
        self.hyprland?.get(key)?.as_str().and_then(parse_colour)
    }

    /// A colour as `shell.toml` writes one, or the `[hyprland]` key it names.
    fn resolve(&self, text: &str) -> Option<Rgba> {
        match text.trim().strip_prefix("hyprland.") {
            Some(key) => self.hyprland_colour(key),
            None => parse_colour(text),
        }
    }

    /// A colour key, with its own alpha (from `#RRGGBBAA` or `rgba(…)`).
    fn colour(&mut self, key: &str, fallback: Rgba, used: &str) -> Rgba {
        match self.value(key) {
            None => {
                self.missing(key, used);
                fallback
            }
            Some(value) => match value.as_str().and_then(|text| self.resolve(text)) {
                Some(colour) => colour,
                None => {
                    self.rejected(key, value, used);
                    fallback
                }
            },
        }
    }

    /// An alpha, 1.0 when it is missing or rejected (decisions log D32).
    fn alpha(&mut self, key: &str) -> f64 {
        self.alpha_or(key, 1.0, "1.0")
    }

    /// An alpha, `fallback` (`used` in the line) when it is missing or rejected.
    fn alpha_or(&mut self, key: &str, fallback: f64, used: &str) -> f64 {
        match self.value(key) {
            None => {
                self.missing(key, used);
                fallback
            }
            Some(value) => number(value)
                .filter(|a| (0.0..=1.0).contains(a))
                .unwrap_or_else(|| {
                    self.rejected(key, value, used);
                    fallback
                }),
        }
    }

    /// A border width as `[controls]` reads one, CSS's four sides and the per-side keys over them
    /// (decisions log D30); `fallback`, and no problem, when the key is missing, and `fallback`,
    /// named `used`, when it is rejected (D70).
    fn widths(&mut self, key: &str, fallback: Widths, used: &str) -> Widths {
        let mut widths = match self.value(key) {
            None => fallback,
            Some(value) => four_sides(value).unwrap_or_else(|| {
                self.rejected(key, value, used);
                fallback
            }),
        };
        for (side, name) in ["top", "right", "bottom", "left"].into_iter().enumerate() {
            let side_key = format!("{key}-{name}");
            if let Some(value) = self.value(&side_key) {
                match number(value).filter(|w| width_ok(*w)) {
                    Some(width) => widths.0[side] = width,
                    None => {
                        let used = format!("`{}.{key}`", self.name);
                        self.rejected(&side_key, value, &used);
                    }
                }
            }
        }
        widths
    }
}

impl Rgba {
    /// The same colour, its alpha times `alpha`.
    fn times(self, alpha: f64) -> Rgba {
        Rgba {
            rgb: self.rgb,
            alpha: self.alpha * alpha,
        }
    }
}

/// A TOML number, integer or float, when finite.
fn number(value: &toml::Value) -> Option<f64> {
    let n = match value {
        toml::Value::Integer(n) => *n as f64,
        toml::Value::Float(n) => *n,
        _ => return None,
    };
    n.is_finite().then_some(n)
}

fn width_ok(width: f64) -> bool {
    (0.0..=MAX_BORDER_WIDTH).contains(&width)
}

/// A number, or a string of one to four numbers separated by spaces, as four sides.
fn four_sides(value: &toml::Value) -> Option<Widths> {
    let list: Vec<f64> = match value {
        toml::Value::String(text) => text
            .split_whitespace()
            .map(|part| {
                let n: f64 = part.parse().ok()?;
                n.is_finite().then_some(n)
            })
            .collect::<Option<_>>()?,
        other => vec![number(other)?],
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

/// A colour in one of the accepted shapes (P10-05), or `None`.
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

fn one_line(text: &str) -> String {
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
