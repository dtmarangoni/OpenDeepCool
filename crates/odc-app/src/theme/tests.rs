use proptest::prelude::*;

use super::*;

/// A made-up Omarchy theme, every key present: the mockups' sample colours.
const COLORS: &str = r##"
mode = "dark"
accent = "#d9a35b"
selection = "#4a4235"
muted = "#9c9585"
background = "#1f2120"
dark_background = "#181a19"
lighter_background = "#2a2c2a"
foreground = "#e4dccb"
red = "#e07a6e"
yellow = "#d9b45b"
green = "#98bf7c"
cyan = "#7fb8b0"
"##;

const SHELL: &str = r##"
[controls]
normal-color        = "#e4dccb"
normal-fill-alpha   = 0.04
normal-border       = "#e4dccb"
normal-border-width = 1
normal-border-alpha = 0.4
hover-cursor-color        = "#e4dccb"
hover-cursor-fill-alpha   = 0.08
hover-cursor-border       = "#e4dccb"
hover-cursor-border-width = 1
hover-cursor-border-alpha = 0.25
focus-color        = "#e4dccb"
focus-fill-alpha   = 0.08
focus-border       = "rgba(d9a35bee) rgba(98bf7cee) 45deg"
focus-border-width = 1
focus-border-alpha = 0.5
selected-color        = "#e4dccb"
selected-fill-alpha   = 0.18
selected-border       = "#e4dccb"
selected-border-width = 0
selected-border-alpha = 1.0
pressed-fill-alpha   = 0.22
selection-fill-alpha = 0.35

[spacing]
scale = 1.0

[hyprland]
active-border            = "#d9a35b"
active-border-foreground = "rgba(e4dccbcc) rgba(98bf7ccc) 45deg"

[tooltip]
background       = "#2a2c2a"
background-alpha = 0.97
text             = "#f0e8d8"
border           = "hyprland.active-border-foreground"
border-alpha     = 0.5

[popups]
background       = "#262826"
background-alpha = 0.9
text             = "#ece4d3"
border           = "#c08040"
border-alpha     = 0.6

[image-picker]
text                    = "#e4dccb"
selected-border         = "#c86f4a"
selected-border-alpha   = 0.9
unselected-border       = "#e4dccb"
unselected-border-alpha = 0.28
"##;

const ROOT: &str = "\
:root {
  --bg: #1f2120;
  --surface: #2a2c2a;
  --ground: rgba(31, 33, 32, 1);
  --plate: rgba(42, 44, 42, 1);
  --fg: #e4dccb;
  --muted: #9c9585;
  --disabled: #74726a;
  --accent: #d9a35b;
  --red: #e07a6e;
  --yellow: #d9b45b;
  --green: #98bf7c;
  --selection: #4a4235;
  --ctl-normal-fill: rgba(228, 220, 203, 0.04);
  --ctl-normal-border: rgba(228, 220, 203, 0.4);
  --ctl-normal-border-width: 1px;
  --ctl-hover-fill: rgba(228, 220, 203, 0.08);
  --ctl-hover-border: rgba(228, 220, 203, 0.25);
  --ctl-focus-fill: rgba(228, 220, 203, 0.08);
  --ctl-focus-border: rgba(217, 163, 91, 0.467);
  --ctl-selected-fill: rgba(228, 220, 203, 0.18);
  --ctl-selected-border: rgba(228, 220, 203, 0);
  --pick-selected: rgba(200, 111, 74, 0.9);
  --pick-unselected: rgba(228, 220, 203, 0.28);
  --pick-ring: 2px;
  --ctl-pressed-fill: rgba(228, 220, 203, 0.22);
  --tip-bg: rgba(42, 44, 42, 0.97);
  --tip-fg: #f0e8d8;
  --tip-border: rgba(228, 220, 203, 0.4);
  --tip-border-width: 1px;
  --pop-bg: rgba(38, 40, 38, 0.9);
  --pop-fg: #ece4d3;
  --pop-border: rgba(192, 128, 64, 0.6);
  --pop-border-width: 1px;
  --radius: 0px;
  --radius-box: 0px;
  --radius-win: 0px;
  --radius-pill: 9px;
  --radius-bar: 3px;
  --radius-knob: 50%;
  --line: rgba(228, 220, 203, 0.12);
  --banner-error: rgba(62, 47, 44, 1);
  --banner-warn: rgba(57, 54, 40, 1);
  --ground-backdrop: rgba(31, 33, 32, 1);
  --plate-backdrop: rgba(42, 44, 42, 1);
  --banner-error-backdrop: rgba(62, 47, 44, 1);
  --banner-warn-backdrop: rgba(57, 54, 40, 1);
  --none: transparent;
}
";

#[test]
fn a_whole_omarchy_theme_gives_its_own_root_block() {
    let theme = theme(Some(COLORS), Some(SHELL));
    assert_eq!(theme.problems, Vec::<String>::new());
    assert!(theme.tokens.dark);
    assert_eq!(theme.tokens.root(), ROOT);
    assert!(theme.tokens.css().starts_with(ROOT));
}

/// A `colors.toml` key, its token, and the default dark value it falls back to.
type ColourKey = (&'static str, fn(&Tokens) -> Rgb, Rgb);

fn colour_keys() -> [ColourKey; 9] {
    [
        ("background", |t| t.bg, DARK.bg),
        ("lighter_background", |t| t.surface, DARK.surface),
        ("foreground", |t| t.fg, DARK.fg),
        ("muted", |t| t.muted, DARK.muted),
        ("accent", |t| t.accent, DARK.accent),
        ("red", |t| t.red, DARK.red),
        ("yellow", |t| t.yellow, DARK.yellow),
        ("green", |t| t.green, DARK.green),
        (
            "selection",
            |t| t.selection,
            blend(DARK.accent, DARK.bg, SELECTION_ALPHA),
        ),
    ]
}

fn without(text: &str, key: &str) -> String {
    text.lines()
        .filter(|line| line.split('=').next().map(str::trim) != Some(key))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `text` with `key = value`: in place of the key's line, or else right after
/// `[controls]`, or at the end.
fn with(text: &str, key: &str, value: &str) -> String {
    let line = format!("{key} = {value}");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if let Some(at) = lines
        .iter()
        .position(|l| l.split('=').next().map(str::trim) == Some(key))
    {
        lines[at] = line;
    } else if let Some(at) = lines.iter().position(|l| l == "[controls]") {
        lines.insert(at + 1, line);
    } else {
        lines.push(line);
    }
    lines.join("\n") + "\n"
}

#[test]
fn each_missing_colour_takes_the_default_s_and_names_its_key() {
    let whole = theme(Some(COLORS), Some(SHELL)).tokens;
    for (key, get, default) in colour_keys() {
        // A missing selection is the theme's own accent over its own background (Phase 11a
        // Task 11), not the default theme's, at Omarchy's own 0.35 (D66).
        let default = if key == "selection" {
            blend(whole.accent, whole.bg, 0.35)
        } else {
            default
        };
        let theme = theme(Some(&without(COLORS, key)), Some(SHELL));
        assert_eq!(get(&theme.tokens), default, "{key}");
        assert_eq!(
            theme.problems,
            [format!(
                "colors.toml: `{key}` is missing; the default theme's value is used"
            )]
        );
        // Every other token is the theme's own.
        for (other, get_other, _) in colour_keys() {
            if other != key {
                assert_eq!(
                    get_other(&theme.tokens),
                    get_other(&whole),
                    "{key}: {other}"
                );
            }
        }
    }
}

/// Each `[controls]` key.
const CONTROL_KEYS: [&str; 21] = [
    "selected-border-width",
    "hover-cursor-border-width",
    "focus-border-width",
    "normal-color",
    "normal-fill-alpha",
    "normal-border",
    "normal-border-width",
    "normal-border-alpha",
    "hover-cursor-color",
    "hover-cursor-fill-alpha",
    "hover-cursor-border",
    "hover-cursor-border-alpha",
    "focus-color",
    "focus-fill-alpha",
    "focus-border",
    "focus-border-alpha",
    "selected-color",
    "selected-fill-alpha",
    "selected-border",
    "selected-border-alpha",
    "pressed-fill-alpha",
];

/// What a missing or refused `[controls]` key takes, as its problem line names it (design, D73's
/// table; the widths as D70).
fn omarchy_fallback(key: &str) -> &'static str {
    match key {
        "normal-color" | "hover-cursor-color" | "selected-color" => "the theme's foreground",
        "normal-border" => "`normal-color`",
        "hover-cursor-border" | "focus-color" | "pressed-color" => "`hover-cursor-color`",
        "focus-border" => "`focus-color`",
        "selected-border" => "`selected-color`",
        "normal-fill-alpha" => "Omarchy's 0.04",
        "normal-border-alpha" => "Omarchy's 0.4",
        "hover-cursor-fill-alpha" => "Omarchy's 0.08",
        "hover-cursor-border-alpha" => "Omarchy's 0.25",
        "focus-fill-alpha" => "`hover-cursor-fill-alpha`",
        "focus-border-alpha" => "`hover-cursor-border-alpha`",
        "selected-fill-alpha" => "Omarchy's 0.18",
        "selected-border-alpha" => "Omarchy's 1.0",
        "pressed-fill-alpha" => "Omarchy's 0.22",
        "hover-cursor-border-width" => "`normal-border-width`",
        "focus-border-width" => "`hover-cursor-border-width`",
        "normal-border-width" | "selected-border-width" => "the default theme's value",
        _ => panic!("{key} isn't a [controls] key"),
    }
}

#[test]
fn each_missing_control_key_takes_omarchy_s_fallback_and_names_it() {
    let whole = theme(Some(COLORS), Some(SHELL)).tokens.controls;
    for key in CONTROL_KEYS {
        // Within [controls]: [image-picker] has keys of the same names.
        let got = theme(
            Some(COLORS),
            Some(&in_section(SHELL, "controls", key, None)),
        );
        assert_eq!(
            got.problems,
            [format!(
                "shell.toml: `{key}` is missing; {} is used",
                omarchy_fallback(key)
            )],
            "{key}"
        );
        let c = got.tokens.controls;
        let changed = [
            c.normal_fill != whole.normal_fill,
            c.normal_border != whole.normal_border,
            c.normal_border_width != whole.normal_border_width,
            c.hover_fill != whole.hover_fill,
            c.hover_border != whole.hover_border,
            c.focus_fill != whole.focus_fill,
            c.focus_border != whole.focus_border,
            c.selected_fill != whole.selected_fill,
            c.selected_border != whole.selected_border,
            c.pressed_fill != whole.pressed_fill,
        ];
        match key {
            // The fixture's colours are all the foreground, and most of its alphas Omarchy's
            // own; those that differ show the fallback.
            "focus-border" => {
                // The focus colour, at the focus border's alpha.
                assert_eq!(c.focus_border, rgba(FG.0, 0.5));
                assert!(changed[6]);
            }
            "focus-border-alpha" => {
                // The hover border's alpha as read, over the gradient's own alpha.
                assert!(same(
                    c.focus_border,
                    rgba([0xd9, 0xa3, 0x5b], 238.0 / 255.0 * 0.25)
                ));
                assert!(changed[6]);
            }
            _ => {}
        }
        // Nothing but the key's own token moves; the pressed fill takes the hover colour (D73).
        let own = match key {
            k if k.starts_with("normal-color") || k.starts_with("normal-fill") => [0].as_slice(),
            k if k.starts_with("normal-border-width") => &[2],
            k if k.starts_with("normal-border") => &[1],
            "hover-cursor-color" => &[3, 9],
            k if k.starts_with("hover-cursor-fill") => &[3],
            k if k.starts_with("hover-cursor-border") => &[4],
            k if k.starts_with("focus-color") || k.starts_with("focus-fill") => &[5],
            k if k.starts_with("focus-border") => &[6],
            k if k.starts_with("selected-color") || k.starts_with("selected-fill") => &[7],
            k if k.starts_with("selected-border") => &[8],
            _ => &[9],
        };
        for (i, moved) in changed.iter().enumerate() {
            assert!(!moved || own.contains(&i), "{key} moved token {i}");
        }
    }
}

#[test]
fn every_accepted_colour_shape_is_written_back() {
    let accepted = [
        ("#12abEF", [0x12, 0xab, 0xef], 1.0),
        ("#12abef80", [0x12, 0xab, 0xef], 128.0 / 255.0),
        ("rgb(12abef)", [0x12, 0xab, 0xef], 1.0),
        ("rgba(12abef80)", [0x12, 0xab, 0xef], 128.0 / 255.0),
        (
            "rgba(12abefff) rgba(000000ff) 45deg",
            [0x12, 0xab, 0xef],
            1.0,
        ),
        ("rgba(12abefff) rgba(000000ff)", [0x12, 0xab, 0xef], 1.0),
        ("rgb(12abef) #000000 -90deg", [0x12, 0xab, 0xef], 1.0),
        ("  #12abef  ", [0x12, 0xab, 0xef], 1.0),
    ];
    for (text, rgb, alpha) in accepted {
        let colour = parse_colour(text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(colour.rgb, Rgb(rgb), "{text}");
        assert!((colour.alpha - alpha).abs() < 1e-12, "{text}");
        let colors = with(COLORS, "accent", &format!("{text:?}"));
        let got = theme(Some(&colors), Some(SHELL));
        assert!(got.problems.is_empty(), "{text}: {:?}", got.problems);
        assert!(
            got.tokens.root().contains("  --accent: #12abef;\n"),
            "{text}"
        );
    }
}

#[test]
fn every_malformed_value_takes_the_default_and_never_reaches_the_css() {
    let colours = [
        "\"12abef\"",
        "\"red\"",
        "\"#12abe\"",
        "\"#12abef0\"",
        "\"#12abefgg\"",
        "\"#123456;} * { color: red\"",
        "\"#123456;}\"",
        "\"rgb(12abef80)\"",
        "\"rgba(12abef)\"",
        "\"rgba(12, 171, 239, 1)\"",
        "\"45deg\"",
        "\"\"",
        "42",
        "true",
        "[\"#12abef\"]",
    ];
    // Forms Omarchy's shell takes, which `shell.toml` takes since D71 and `colors.toml` doesn't
    // (`#RGB`, `0xAARRGGBB`, a gradient's first colour whatever follows it).
    let shell_forms = [
        "\"#abc\"",
        "\"0xff12abef\"",
        "\"#12abef 45deg extra\"",
        "\"#12abef deg\"",
    ];
    for value in colours.into_iter().chain(shell_forms) {
        let got = theme(Some(&with(COLORS, "accent", value)), Some(SHELL));
        assert_eq!(got.tokens.accent, DARK.accent, "{value}");
        assert_eq!(got.problems.len(), 1, "{value}");
        assert!(
            got.problems[0].starts_with("colors.toml: `accent` = "),
            "{value}"
        );
        assert_only_written_values(&got.tokens.css(), value);
    }
    for value in colours {
        let got = theme(Some(COLORS), Some(&with(SHELL, "normal-border", value)));
        assert_eq!(got.problems.len(), 1, "{value}");
        assert_eq!(
            got.tokens.controls.normal_border.rgb,
            Rgb([0xe4, 0xdc, 0xcb])
        );
        assert_only_written_values(&got.tokens.css(), value);
    }
    // An alpha that is no finite number (D77): one outside 0 to 1 is clamped, and one in quotes
    // read as a number, which `an_alpha_outside_0_to_1_is_clamped_and_named` and
    // `a_quoted_alpha_is_read_as_a_number` check.
    let alphas = [
        "\"x\"",
        "nan",
        "inf",
        "true",
        "\"1e999\"",
        "\"0.5;} * { color: red\"",
    ];
    for value in alphas {
        let got = theme(Some(COLORS), Some(&with(SHELL, "normal-fill-alpha", value)));
        // Omarchy's own 0.04 (D73).
        assert_eq!(got.tokens.controls.normal_fill.alpha, 0.04, "{value}");
        assert_eq!(got.problems.len(), 1, "{value}");
        assert!(
            got.problems[0].starts_with("shell.toml: `normal-fill-alpha` = "),
            "{value}"
        );
        assert_only_written_values(&got.tokens.css(), value);
    }
    let widths = [
        "-1",
        "17",
        "\"1 2 3 4 5\"",
        "\"1px\"",
        "\"\"",
        "\"x\"",
        "nan",
    ];
    for value in widths {
        let got = theme(
            Some(COLORS),
            Some(&with(SHELL, "normal-border-width", value)),
        );
        assert_eq!(
            got.tokens.controls.normal_border_width,
            Widths([1.0; 4]),
            "{value}"
        );
        assert_eq!(got.problems.len(), 1, "{value}");
    }
}

/// Every token's value in `css` is one this module writes: a hex colour, an `rgba()` of
/// numbers, px widths, or the two words `transparent` and `50%`; and nothing of `raw` got in.
fn assert_only_written_values(css: &str, raw: &str) {
    assert_root_written(css, raw);
    let raw = raw.trim_matches('"');
    if raw.len() > 3 {
        assert!(!css.contains(raw), "{raw} reached the CSS");
    }
}

/// Every token's value in `css` is one this module writes, the stylesheet after it as it is:
/// `raw`, the theme's text, names the case.
fn assert_root_written(css: &str, raw: &str) {
    let (root, rest) = css.split_once("}\n").expect("the :root block");
    for line in root.lines().skip(1) {
        let value = line
            .trim()
            .split_once(": ")
            .and_then(|(_, v)| v.strip_suffix(';'))
            .unwrap_or_else(|| panic!("{line}"));
        let ok = value == "transparent"
            || value == "50%"
            || (value.len() == 7
                && value.starts_with('#')
                && value[1..].chars().all(|c| c.is_ascii_hexdigit()))
            || value
                .strip_prefix("rgba(")
                .and_then(|v| v.strip_suffix(')'))
                .is_some_and(|v| v.split(", ").all(|n| n.parse::<f64>().is_ok()))
            || value.split(' ').all(|w| {
                w.strip_suffix("px")
                    .is_some_and(|n| n.parse::<f64>().is_ok())
            });
        assert!(ok, "{raw}: {line}");
    }
    assert_eq!(rest, STYLESHEET);
}

#[test]
fn border_widths_take_css_s_four_sides_and_the_per_side_keys() {
    let cases = [
        ("2", "2px", [2.0; 4]),
        ("1.5", "1.5px", [1.5; 4]),
        ("\"1 2\"", "1px 2px 1px 2px", [1.0, 2.0, 1.0, 2.0]),
        ("\"1 2 3\"", "1px 2px 3px 2px", [1.0, 2.0, 3.0, 2.0]),
        ("\"1 2 3 4\"", "1px 2px 3px 4px", [1.0, 2.0, 3.0, 4.0]),
    ];
    for (value, css, sides) in cases {
        let got = theme(
            Some(COLORS),
            Some(&with(SHELL, "normal-border-width", value)),
        );
        assert!(got.problems.is_empty(), "{value}");
        assert_eq!(got.tokens.controls.normal_border_width, Widths(sides));
        assert!(
            got.tokens
                .root()
                .contains(&format!("  --ctl-normal-border-width: {css};\n")),
            "{value}"
        );
    }
    let shell = with(SHELL, "normal-border-width", "\"1 2\"");
    let shell = with(&shell, "normal-border-width-left", "3");
    let shell = with(&shell, "normal-border-width-top", "99");
    let got = theme(Some(COLORS), Some(&shell));
    assert_eq!(
        got.tokens.controls.normal_border_width,
        Widths([1.0, 2.0, 1.0, 3.0])
    );
    assert_eq!(got.problems.len(), 1, "{:?}", got.problems);
    assert!(got.problems[0].starts_with("shell.toml: `normal-border-width-top` = 99"));
}

/// `text` with `key` of `[section]` set to `value` (in place, or at the section's end), or removed
/// when `value` is `None`.
fn in_section(text: &str, section: &str, key: &str, value: Option<&str>) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut done = value.is_none();
    let set = |out: &mut Vec<String>, done: &mut bool| {
        if let Some(value) = value
            && !*done
        {
            out.push(format!("{key} = {value}"));
            *done = true;
        }
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if current == section {
                set(&mut out, &mut done);
            }
            current = trimmed[1..trimmed.len() - 1].to_owned();
        } else if current == section && line.split('=').next().map(str::trim) == Some(key) {
            set(&mut out, &mut done);
            continue;
        }
        out.push(line.to_owned());
    }
    if current == section {
        set(&mut out, &mut done);
    }
    out.join("\n") + "\n"
}

/// `text` without its `[section]`, the header and every key under it.
fn without_section(text: &str, section: &str) -> String {
    let mut out = Vec::new();
    let mut skipping = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            skipping = trimmed == format!("[{section}]");
        }
        if !skipping {
            out.push(line);
        }
    }
    out.join("\n") + "\n"
}

/// The fixture's theme colours, as `COLORS` and `SHELL` give them.
const BG: Rgb = Rgb([0x1f, 0x21, 0x20]);
const FG: Rgb = Rgb([0xe4, 0xdc, 0xcb]);

fn rgba(rgb: [u8; 3], alpha: f64) -> Rgba {
    Rgba {
        rgb: Rgb(rgb),
        alpha,
    }
}

fn same(a: Rgba, b: Rgba) -> bool {
    a.rgb == b.rgb && (a.alpha - b.alpha).abs() < 1e-9
}

// A tooltip and the open list's card in OpenDeepCool's own themes (design, D58): the card's
// colour, opaque, the text, and the 1 px hairline.
#[test]
fn the_own_themes_draw_a_tooltip_and_the_open_list_as_a_card() {
    for dark in [true, false] {
        let t = Tokens::default_theme(dark);
        let p = Palette::of(dark);
        let own = Surface {
            bg: Rgba {
                rgb: p.surface,
                alpha: 1.0,
            },
            fg: p.fg,
            border: Rgba {
                rgb: p.fg,
                alpha: 0.12,
            },
            border_width: Widths([1.0; 4]),
        };
        assert_eq!((t.tooltip, t.popups), (own, own), "dark {dark}");
        let root = t.root();
        let [r, g, b] = p.surface.0;
        let [fr, fg, fb] = p.fg.0;
        for prefix in ["tip", "pop"] {
            for want in [
                format!("--{prefix}-bg: rgba({r}, {g}, {b}, 1);"),
                format!("--{prefix}-fg: {};", p.fg.css()),
                format!("--{prefix}-border: rgba({fr}, {fg}, {fb}, 0.12);"),
            ] {
                assert!(root.contains(&want), "dark {dark}: {want}\n{root}");
            }
        }
        assert!(root.contains("--pop-border-width: 1px;"));
        // D70 changes nothing in the own themes: the tooltip's width 1 px, the controls as the
        // palette gives them (the pressed fill in the foreground, the hover and focus borders).
        assert!(root.contains("--tip-border-width: 1px;"), "dark {dark}");
        assert_eq!(t.controls, default_controls(p.fg, p), "dark {dark}");
    }
}

// An Omarchy theme's [tooltip] and [popups] as given (design, D58, revised on 2026-12-01): each
// value, a border written `hyprland.<key>` read from [hyprland] (a gradient's first colour, its
// own alpha times the section's border-alpha), the list's border width read as [controls]' are,
// and no problem.
#[test]
fn an_omarchy_theme_s_tooltip_and_open_list_are_its_own() {
    let got = theme(Some(COLORS), Some(SHELL));
    assert!(got.problems.is_empty(), "{:?}", got.problems);
    let (tip, pop) = (got.tokens.tooltip, got.tokens.popups);
    assert!(same(tip.bg, rgba([0x2a, 0x2c, 0x2a], 0.97)));
    assert_eq!(tip.fg, Rgb([0xf0, 0xe8, 0xd8]));
    assert!(
        same(tip.border, rgba(FG.0, 204.0 / 255.0 * 0.5)),
        "{:?}",
        tip.border
    );
    assert_eq!(tip.border_width, Widths([1.0; 4]));
    assert!(same(pop.bg, rgba([0x26, 0x28, 0x26], 0.9)));
    assert_eq!(pop.fg, Rgb([0xec, 0xe4, 0xd3]));
    assert!(same(pop.border, rgba([0xc0, 0x80, 0x40], 0.6)));
    assert_eq!(pop.border_width, Widths([1.0; 4]));
    let shell = in_section(SHELL, "popups", "border-width", Some("\"2 1\""));
    let shell = in_section(&shell, "popups", "border-width-left", Some("3"));
    let got = theme(Some(COLORS), Some(&shell));
    assert!(got.problems.is_empty(), "{:?}", got.problems);
    assert_eq!(got.tokens.popups.border_width, Widths([2.0, 1.0, 2.0, 3.0]));
    assert!(
        got.tokens
            .root()
            .contains("  --pop-border-width: 2px 1px 2px 3px;\n")
    );
}

// Each missing key of [tooltip] and [popups] takes what Omarchy's shell falls back to, in this
// theme's own colours, and the journal names it (design, D58; D70): the theme's background and
// foreground, for the border the foreground (a tooltip) or the accent (the list), an alpha of
// 1.0.
#[test]
fn each_missing_tooltip_or_list_key_takes_the_template_s_value_and_names_it() {
    type Get = fn(&Tokens) -> Rgba;
    let tip_bg: Get = |t| t.tooltip.bg;
    let tip_fg: Get = |t| Rgba {
        rgb: t.tooltip.fg,
        alpha: 1.0,
    };
    let tip_border: Get = |t| t.tooltip.border;
    let pop_bg: Get = |t| t.popups.bg;
    let pop_fg: Get = |t| Rgba {
        rgb: t.popups.fg,
        alpha: 1.0,
    };
    let pop_border: Get = |t| t.popups.border;
    let gradient = 204.0 / 255.0;
    let cases = [
        (
            "tooltip",
            "background",
            tip_bg,
            rgba(BG.0, 0.97),
            "the theme's background",
        ),
        (
            "tooltip",
            "background-alpha",
            tip_bg,
            rgba([0x2a, 0x2c, 0x2a], 1.0),
            "1.0",
        ),
        (
            "tooltip",
            "text",
            tip_fg,
            rgba(FG.0, 1.0),
            "the theme's foreground",
        ),
        (
            "tooltip",
            "border",
            tip_border,
            rgba(FG.0, 0.5),
            "the theme's foreground",
        ),
        (
            "tooltip",
            "border-alpha",
            tip_border,
            rgba(FG.0, gradient),
            "1.0",
        ),
        (
            "popups",
            "background",
            pop_bg,
            rgba(BG.0, 0.9),
            "the theme's background",
        ),
        (
            "popups",
            "background-alpha",
            pop_bg,
            rgba([0x26, 0x28, 0x26], 1.0),
            "1.0",
        ),
        (
            "popups",
            "text",
            pop_fg,
            rgba(FG.0, 1.0),
            "the theme's foreground",
        ),
        (
            "popups",
            "border",
            pop_border,
            rgba([0xd9, 0xa3, 0x5b], 0.6),
            "the theme's accent",
        ),
        (
            "popups",
            "border-alpha",
            pop_border,
            rgba([0xc0, 0x80, 0x40], 1.0),
            "1.0",
        ),
    ];
    for (section, key, get, want, used) in cases {
        let got = theme(Some(COLORS), Some(&in_section(SHELL, section, key, None)));
        assert!(
            same(get(&got.tokens), want),
            "{section}.{key}: {:?}",
            get(&got.tokens)
        );
        assert_eq!(
            got.problems,
            [format!(
                "shell.toml: `{section}.{key}` is missing; {used} is used"
            )]
        );
    }
    // A reference to a key [hyprland] lacks, and a bad colour, fall back with a line.
    let shell = in_section(SHELL, "popups", "border", Some("\"hyprland.nope\""));
    let got = theme(Some(COLORS), Some(&shell));
    assert!(same(
        got.tokens.popups.border,
        rgba([0xd9, 0xa3, 0x5b], 0.6)
    ));
    assert_eq!(
        got.problems,
        [
            "shell.toml: `popups.border` = \"hyprland.nope\" isn't accepted; the theme's accent is used"
        ]
    );
    let shell = in_section(SHELL, "tooltip", "text", Some("\"white\""));
    let got = theme(Some(COLORS), Some(&shell));
    assert_eq!(got.tokens.tooltip.fg, FG);
    assert_eq!(
        got.problems,
        ["shell.toml: `tooltip.text` = \"white\" isn't accepted; the theme's foreground is used"]
    );
    // Without [hyprland], the tooltip's reference is rejected and its border is the foreground.
    let got = theme(Some(COLORS), Some(&without_section(SHELL, "hyprland")));
    assert!(same(got.tokens.tooltip.border, rgba(FG.0, 0.5)));
    assert_eq!(
        got.problems,
        [
            "shell.toml: `tooltip.border` = \"hyprland.active-border-foreground\" isn't accepted; \
          the theme's foreground is used"
        ]
    );
    // A missing section: one line, every key its fallback, the list's border the accent.
    for section in ["tooltip", "popups"] {
        let got = theme(Some(COLORS), Some(&without_section(SHELL, section)));
        assert_eq!(
            got.problems,
            [format!(
                "shell.toml: no [{section}]; its fallbacks are used"
            )]
        );
    }
    let got = theme(Some(COLORS), Some(&without_section(SHELL, "popups"))).tokens;
    assert!(same(got.popups.bg, rgba(BG.0, 1.0)));
    assert!(same(got.popups.border, rgba([0xd9, 0xa3, 0x5b], 1.0)));
    // Without shell.toml, its one line, and the template's values: no [hyprland], so the
    // tooltip's border is the foreground and the list's the accent.
    let got = theme(Some(COLORS), None);
    assert_eq!(got.problems.len(), 1);
    assert!(same(got.tokens.tooltip.border, rgba(FG.0, 1.0)));
    assert!(same(
        got.tokens.popups.border,
        rgba(got.tokens.accent.0, 1.0)
    ));
}

/// Each rule of `css` (comments removed): its selectors, then its body.
fn rules(css: &str) -> Vec<(Vec<String>, String)> {
    let css = strip_comments(css);
    css.split('}')
        .filter_map(|rule| {
            let (head, body) = rule.split_once('{')?;
            let selectors = head.split(',').map(|s| s.trim().to_owned()).collect();
            Some((selectors, body.to_owned()))
        })
        .collect()
}

/// The names of the custom properties `body` uses.
fn vars(body: &str) -> Vec<&str> {
    body.match_indices("var(--")
        .map(|(i, _)| {
            let name = &body[i + 6..];
            &name[..name.find(')').expect("var's end")]
        })
        .collect()
}

// A tooltip and the open list's card are drawn only from their own tokens and the boxes' radius
// (design, D58), so a theme change reaches them with nothing kept from GTK's built-in variant.
#[test]
fn a_tooltip_and_the_open_list_s_card_use_only_their_own_tokens() {
    let mut seen = 0;
    for (selectors, body) in rules(STYLESHEET) {
        let theirs = selectors.iter().any(|s| {
            matches!(
                s.as_str(),
                "tooltip" | "tooltip.background" | "popover > contents"
            )
        });
        if !theirs {
            continue;
        }
        seen += 1;
        for name in vars(&body) {
            assert!(
                name.starts_with("tip-") || name.starts_with("pop-") || name == "radius-box",
                "{selectors:?} uses --{name}"
            );
        }
        // The tooltip's border takes its own width (D70).
        if selectors.iter().any(|s| s == "tooltip") {
            assert!(
                body.contains("border-width: var(--tip-border-width)"),
                "{selectors:?}: {body}"
            );
        }
    }
    assert!(seen >= 3, "the tooltip's and the card's rules: {seen}");
}

// The pressed fill (design, D70 and D73): a given `pressed-color` at `pressed-fill-alpha`, the
// colour's own alpha replaced (D76); without one, the hover colour at the alpha, Omarchy's own
// fallback (D73, the owner's answer to Q-UIX-5; `normal-color` before, decisions log D32), never
// the normal colour, and no problem line, as Omarchy's template writes none (K1). A colour the
// reader refuses is named and leaves the hover colour (K2). Without a hover colour, both are the
// theme's foreground, under the hover's one line (K3).
#[test]
fn a_given_pressed_colour_fills_a_pressed_control() {
    // A hover colour other than the normal one, so the two can't be confused.
    let shell = in_section(SHELL, "controls", "hover-cursor-color", Some("\"#a0b0c0\""));
    let hover = [0xa0, 0xb0, 0xc0];
    let got = theme(Some(COLORS), Some(&shell));
    assert!(got.problems.is_empty(), "{:?}", got.problems);
    assert!(same(got.tokens.controls.pressed_fill, rgba(hover, 0.22)));
    for (value, want) in [
        ("\"#c05040\"", rgba([0xc0, 0x50, 0x40], 0.22)),
        ("\"rgba(c05040cc)\"", rgba([0xc0, 0x50, 0x40], 0.22)),
    ] {
        let shell = in_section(&shell, "controls", "pressed-color", Some(value));
        let got = theme(Some(COLORS), Some(&shell));
        assert!(got.problems.is_empty(), "{value}: {:?}", got.problems);
        assert!(
            same(got.tokens.controls.pressed_fill, want),
            "{value}: {:?}",
            got.tokens.controls.pressed_fill
        );
    }
    for value in ["\"white\"", "\"#12\""] {
        let refused = in_section(&shell, "controls", "pressed-color", Some(value));
        let got = theme(Some(COLORS), Some(&refused));
        assert!(same(got.tokens.controls.pressed_fill, rgba(hover, 0.22)));
        assert_eq!(
            got.problems,
            [format!(
                "shell.toml: `pressed-color` = {value} isn't accepted; `hover-cursor-color` is used"
            )]
        );
    }
    let got = theme(
        Some(COLORS),
        Some(&in_section(SHELL, "controls", "hover-cursor-color", None)),
    );
    let c = got.tokens.controls;
    assert_eq!(c.hover_fill, rgba(FG.0, 0.08));
    assert_eq!(c.pressed_fill, rgba(FG.0, 0.22));
    assert_eq!(
        got.problems,
        ["shell.toml: `hover-cursor-color` is missing; the theme's foreground is used"]
    );
}

// A state's width as on or off (design, D70): 0 on every side writes that state's border at
// alpha 0; a missing focus width takes the hover width and a missing hover width the normal
// width, Omarchy's chain, each named; any other width changes nothing.
#[test]
fn a_hover_or_focus_width_of_0_drops_that_border() {
    let whole = theme(Some(COLORS), Some(SHELL)).tokens.controls;
    let gone = |c: Rgba| Rgba { alpha: 0.0, ..c };
    let shell = in_section(SHELL, "controls", "hover-cursor-border-width", Some("0"));
    let shell = in_section(&shell, "controls", "focus-border-width", None);
    let got = theme(Some(COLORS), Some(&shell));
    assert_eq!(
        got.problems,
        ["shell.toml: `focus-border-width` is missing; `hover-cursor-border-width` is used"]
    );
    let c = got.tokens.controls;
    assert!(same(c.hover_border, gone(whole.hover_border)), "{c:?}");
    assert!(same(c.focus_border, gone(whole.focus_border)), "{c:?}");
    let shell = in_section(SHELL, "controls", "focus-border-width", Some("0"));
    let got = theme(Some(COLORS), Some(&shell));
    assert!(got.problems.is_empty(), "{:?}", got.problems);
    let c = got.tokens.controls;
    assert!(same(c.hover_border, whole.hover_border));
    assert!(same(c.focus_border, gone(whole.focus_border)));
    for key in ["hover-cursor-border-width", "focus-border-width"] {
        let shell = in_section(SHELL, "controls", key, Some("\"0 1 0 0\""));
        let got = theme(Some(COLORS), Some(&shell));
        assert!(got.problems.is_empty(), "{key}: {:?}", got.problems);
        assert_eq!(got.tokens.controls, whole, "{key}");
    }
    let shell = in_section(SHELL, "controls", "normal-border-width", Some("0"));
    let shell = in_section(&shell, "controls", "hover-cursor-border-width", None);
    let got = theme(Some(COLORS), Some(&shell));
    assert_eq!(
        got.problems,
        ["shell.toml: `hover-cursor-border-width` is missing; `normal-border-width` is used"]
    );
    let c = got.tokens.controls;
    assert!(same(c.hover_border, gone(whole.hover_border)));
    assert!(same(c.focus_border, whole.focus_border));
}

// The tooltip's border width (design, D70): `[tooltip]` `border-width` as a number, CSS's four
// sides and a per-side key; without one, the normal width and at least 1 px on each side, as
// Omarchy's button tooltips; no problem either way, as Omarchy's template writes none.
#[test]
fn the_tooltip_s_width_is_the_theme_s_or_the_normal_one() {
    for (key, value, want) in [
        ("border-width", "3", "3px"),
        ("border-width", "\"2 1\"", "2px 1px 2px 1px"),
        ("border-width-left", "4", "1px 1px 1px 4px"),
    ] {
        let got = theme(
            Some(COLORS),
            Some(&in_section(SHELL, "tooltip", key, Some(value))),
        );
        assert!(got.problems.is_empty(), "{key}: {:?}", got.problems);
        assert_eq!(token(&got.tokens.root(), "tip-border-width"), want, "{key}");
    }
    for (normal, want) in [("1", "1px"), ("2", "2px"), ("0", "1px")] {
        let shell = in_section(SHELL, "controls", "normal-border-width", Some(normal));
        let got = theme(Some(COLORS), Some(&shell));
        assert!(got.problems.is_empty(), "{normal}: {:?}", got.problems);
        assert_eq!(
            token(&got.tokens.root(), "tip-border-width"),
            want,
            "{normal}"
        );
    }
}

// A list without `border-width` takes the normal width as read, its four sides, as Omarchy's
// dropdowns (design, D70); no problem.
#[test]
fn the_open_list_s_width_falls_back_to_the_normal_one() {
    for (normal, want) in [
        ("1", "1px"),
        ("2", "2px"),
        ("\"1 2 3 4\"", "1px 2px 3px 4px"),
    ] {
        let shell = in_section(SHELL, "controls", "normal-border-width", Some(normal));
        let got = theme(Some(COLORS), Some(&shell));
        assert!(got.problems.is_empty(), "{normal}: {:?}", got.problems);
        let root = got.tokens.root();
        assert_eq!(token(&root, "pop-border-width"), want, "{normal}");
        assert_eq!(
            token(&root, "pop-border-width"),
            token(&root, "ctl-normal-border-width"),
            "{normal}"
        );
    }
}

// Without a `border`, the list's is the theme's accent and the tooltip's its foreground, each at
// its `border-alpha`: Omarchy's shell's own defaults, even where [hyprland] has borders (design,
// D70). Omarchy's template writes both keys, so each missing one is named.
#[test]
fn a_missing_list_or_tooltip_border_is_the_accent_or_the_foreground() {
    // [hyprland] borders other than the accent and the foreground, so neither can stand in.
    let shell = in_section(SHELL, "hyprland", "active-border", Some("\"#123456\""));
    let shell = in_section(
        &shell,
        "hyprland",
        "active-border-foreground",
        Some("\"#654321\""),
    );
    let shell = in_section(&shell, "tooltip", "border", None);
    let shell = in_section(&shell, "popups", "border", None);
    let got = theme(Some(COLORS), Some(&shell));
    assert_eq!(
        got.problems,
        [
            "shell.toml: `tooltip.border` is missing; the theme's foreground is used",
            "shell.toml: `popups.border` is missing; the theme's accent is used"
        ]
    );
    assert!(same(
        got.tokens.popups.border,
        rgba(got.tokens.accent.0, 0.6)
    ));
    assert!(same(got.tokens.tooltip.border, rgba(FG.0, 0.5)));
}

// The chosen state under an Omarchy theme (design, D67): [image-picker]'s selected and
// unselected borders as given, and a chosen toggle's border, `selected-border` at alpha 0 while
// `selected-border-width` is 0 on every side, at its alpha when a side is wider.
#[test]
fn an_omarchy_theme_s_chosen_state_is_its_own() {
    let got = theme(Some(COLORS), Some(SHELL));
    assert!(got.problems.is_empty(), "{:?}", got.problems);
    let chosen = got.tokens.chosen;
    assert!(same(chosen.pick_selected, rgba([0xc8, 0x6f, 0x4a], 0.9)));
    assert!(same(chosen.pick_unselected, rgba(FG.0, 0.28)));
    assert!(same(chosen.toggle_border, rgba(FG.0, 0.0)));
    for width in ["1", "\"0 0 2 0\""] {
        let shell = in_section(SHELL, "controls", "selected-border-width", Some(width));
        let shell = in_section(&shell, "controls", "selected-border-alpha", Some("0.5"));
        let got = theme(Some(COLORS), Some(&shell));
        assert!(got.problems.is_empty(), "{width}: {:?}", got.problems);
        assert!(
            same(got.tokens.chosen.toggle_border, rgba(FG.0, 0.5)),
            "{width}: {:?}",
            got.tokens.chosen.toggle_border
        );
    }
}

// What the chosen state falls back to (design, D67, revised 2026-12-02): without [image-picker],
// one line, and Omarchy's picture picker's own defaults (its `Color.qml`): the other tiles'
// border the theme's foreground at 0.28 and the frame its accent at 1.0, never the controls'
// border; each missing key named, a given colour with no alpha at 0.28; a missing
// `selected-border-width` reads as 0 and is named. OpenDeepCool's own themes write the accent,
// the controls' border, a 2 px ring and the accent.
#[test]
fn the_chosen_state_falls_back_to_omarchy_s_own_picker_defaults() {
    let whole = theme(Some(COLORS), Some(SHELL)).tokens;
    // The controls' border another colour than the foreground, so the two fallbacks differ.
    let shell = in_section(SHELL, "controls", "normal-border", Some("\"#a0a0a0\""));
    let got = theme(Some(COLORS), Some(&without_section(&shell, "image-picker")));
    assert_eq!(
        got.problems,
        ["shell.toml: no [image-picker]; its fallbacks are used"]
    );
    let accent = rgba(whole.accent.0, 1.0);
    assert!(same(got.tokens.chosen.pick_selected, accent));
    assert!(
        same(got.tokens.chosen.pick_unselected, rgba(FG.0, 0.28)),
        "{:?}",
        got.tokens.chosen.pick_unselected
    );
    for (key, want, used) in [
        (
            "selected-border",
            rgba(whole.accent.0, 0.9),
            "the theme's accent",
        ),
        (
            "selected-border-alpha",
            rgba([0xc8, 0x6f, 0x4a], 1.0),
            "1.0",
        ),
    ] {
        let got = theme(
            Some(COLORS),
            Some(&in_section(SHELL, "image-picker", key, None)),
        );
        assert!(same(got.tokens.chosen.pick_selected, want), "{key}");
        assert_eq!(
            got.problems,
            [format!(
                "shell.toml: `image-picker.{key}` is missing; {used} is used"
            )]
        );
    }
    // A given colour keeps its own alpha 0.28 without the colour, and a given colour without an
    // alpha takes 0.28; the picker's own border is never the controls' (#a0a0a0 here).
    let picker = in_section(
        &shell,
        "image-picker",
        "unselected-border",
        Some("\"#b0a090\""),
    );
    for (key, want, used) in [
        (
            "unselected-border",
            rgba(FG.0, 0.28),
            "the theme's foreground",
        ),
        (
            "unselected-border-alpha",
            rgba([0xb0, 0xa0, 0x90], 0.28),
            "0.28",
        ),
    ] {
        let got = theme(
            Some(COLORS),
            Some(&in_section(&picker, "image-picker", key, None)),
        );
        assert!(
            same(got.tokens.chosen.pick_unselected, want),
            "{key}: {:?}",
            got.tokens.chosen.pick_unselected
        );
        assert_eq!(
            got.problems,
            [format!(
                "shell.toml: `image-picker.{key}` is missing; {used} is used"
            )]
        );
    }
    let got = theme(
        Some(COLORS),
        Some(&in_section(
            SHELL,
            "controls",
            "selected-border-width",
            None,
        )),
    );
    assert!(same(got.tokens.chosen.toggle_border, rgba(FG.0, 0.0)));
    assert_eq!(
        got.problems,
        ["shell.toml: `selected-border-width` is missing; the default theme's value is used"]
    );
    for dark in [true, false] {
        let t = Tokens::default_theme(dark);
        let accent = rgba(t.accent.0, 1.0);
        assert_eq!(
            (
                t.chosen.pick_selected,
                t.chosen.pick_unselected,
                t.chosen.toggle_border
            ),
            (accent, t.controls.normal_border, accent),
            "dark {dark}"
        );
        assert_eq!(token(&t.root(), "pick-ring"), "2px", "dark {dark}");
    }
}

/// The value of `name` in a `:root` block.
fn token<'a>(root: &'a str, name: &str) -> &'a str {
    let start = format!("  --{name}: ");
    root.lines()
        .find_map(|line| line.strip_prefix(start.as_str()))
        .and_then(|value| value.strip_suffix(';'))
        .unwrap_or_else(|| panic!("no --{name} in {root}"))
}

// The chosen tile's frame is 3 px, Omarchy's picture picker's own width (design, D67, revised
// 2026-12-02): its border at the normal width and an inset ring of `--pick-ring`, 3 px less the
// widest side of the normal width and at least 0.
#[test]
fn the_chosen_tile_s_ring_makes_its_frame_3_px() {
    for (width, ring) in [
        ("1", "2px"),
        ("2", "1px"),
        ("3", "0px"),
        ("\"1 3 1 1\"", "0px"),
    ] {
        let shell = in_section(SHELL, "controls", "normal-border-width", Some(width));
        let got = theme(Some(COLORS), Some(&shell));
        assert!(got.problems.is_empty(), "{width}: {:?}", got.problems);
        assert_eq!(token(&got.tokens.root(), "pick-ring"), ring, "{width}");
    }
}

// The chosen state's rules are the window class `omarchy`'s and draw from its tokens alone
// (design, D67).
#[test]
fn the_omarchy_class_draws_the_chosen_state_from_its_tokens() {
    let rules = rules(STYLESHEET);
    for (selector, tokens) in [
        ("window.omarchy flowboxchild.tile", &["pick-unselected"][..]),
        (
            "window.omarchy flowboxchild.tile.selected",
            &[
                "ctl-normal-fill",
                "pick-selected",
                "pick-ring",
                "pick-selected",
            ],
        ),
        ("window.omarchy button:checked", &["ctl-selected-border"]),
    ] {
        let (_, body) = rules
            .iter()
            .find(|(selectors, _)| selectors.iter().any(|s| s == selector))
            .unwrap_or_else(|| panic!("no rule for {selector}"));
        assert_eq!(vars(body), tokens, "{selector}");
    }
}

// While the window isn't the active one (design, D66): four rules on the window's own :backdrop
// state draw the ground, the cards and the two banners from the four backdrop tokens alone.
#[test]
fn the_inactive_window_draws_from_the_backdrop_tokens() {
    let rules = rules(STYLESHEET);
    for (selector, token) in [
        ("window:backdrop", "ground-backdrop"),
        ("window.background:backdrop", "ground-backdrop"),
        ("window:backdrop .card", "plate-backdrop"),
        ("window:backdrop .banner.error", "banner-error-backdrop"),
        ("window:backdrop .banner.warn", "banner-warn-backdrop"),
    ] {
        let (_, body) = rules
            .iter()
            .find(|(selectors, _)| selectors.iter().any(|s| s == selector))
            .unwrap_or_else(|| panic!("no rule for {selector}"));
        assert_eq!(vars(body), [token], "{selector}");
        assert!(body.contains("background-color:"), "{selector}");
    }
}

#[test]
fn a_light_theme_takes_the_light_defaults_and_gtk_s_light_scheme() {
    let colors = with(COLORS, "mode", "\"light\"");
    let whole = theme(Some(&colors), Some(SHELL));
    assert!(!whole.tokens.dark);
    assert!(whole.problems.is_empty());
    let got = theme(Some(&without(&colors, "accent")), Some(SHELL));
    assert_eq!(got.tokens.accent, LIGHT.accent);
    // A control's alpha is Omarchy's own in a light theme too: no palette in it (D73).
    let got = theme(Some(&colors), Some(&without(SHELL, "normal-border-alpha")));
    assert_eq!(got.tokens.controls.normal_border.alpha, 0.4);
}

#[test]
fn a_missing_or_strange_mode_reads_as_dark() {
    for (colors, problem) in [
        (
            without(COLORS, "mode"),
            "colors.toml: `mode` is missing; dark is used",
        ),
        (
            with(COLORS, "mode", "\"sepia\""),
            "colors.toml: `mode` = \"sepia\" isn't accepted; dark is used",
        ),
    ] {
        let got = theme(Some(&colors), Some(SHELL));
        assert!(got.tokens.dark);
        assert_eq!(got.problems, [problem]);
    }
}

#[test]
fn without_colors_toml_the_whole_default_dark_theme() {
    let got = theme(None, Some(SHELL));
    assert_eq!(got.tokens, Tokens::default_theme(true));
    assert!(got.problems.is_empty());
    assert_eq!((got.tokens.radius, got.tokens.radius_box), (4, 10));
    let got = theme(Some("mode = \"light\"\nnot toml ["), Some(SHELL));
    assert_eq!(got.tokens, Tokens::default_theme(true));
    assert_eq!(got.problems.len(), 1);
    assert!(got.problems[0].starts_with("colors.toml: not TOML ("));
}

/// Omarchy's own `[controls]`, as its shell draws a theme that gives none (design, D73): the
/// theme's foreground at Omarchy's alphas, the focus as the hover, 1 px, the selected border
/// opaque.
fn omarchy_controls(fg: Rgb) -> Controls {
    let at = |alpha| Rgba { rgb: fg, alpha };
    Controls {
        normal_fill: at(0.04),
        normal_border: at(0.4),
        normal_border_width: Widths([1.0; 4]),
        hover_fill: at(0.08),
        hover_border: at(0.25),
        focus_fill: at(0.08),
        focus_border: at(0.25),
        selected_fill: at(0.18),
        selected_border: at(1.0),
        pressed_fill: at(0.22),
    }
}

// D73, K12 and K13: without `[controls]` and `[style]`, or without `shell.toml`, Omarchy's own
// defaults in the theme's foreground, in a dark theme and a light one alike, under one line, and
// a chosen toggle without a border; without the file, the tooltip, the list and the picker take
// their fallbacks too.
#[test]
fn without_shell_toml_or_its_controls_omarchy_s_own_defaults() {
    for (shell, problems) in [
        (
            None,
            &["shell.toml: missing; Omarchy's own defaults are used"][..],
        ),
        (
            Some("[spacing]\nscale = 1.0\n"),
            &[
                "shell.toml: no [controls]; Omarchy's own defaults are used",
                "shell.toml: no [tooltip]; its fallbacks are used",
                "shell.toml: no [popups]; its fallbacks are used",
                "shell.toml: no [image-picker]; its fallbacks are used",
            ][..],
        ),
    ] {
        for colors in [COLORS.to_owned(), with(COLORS, "mode", "\"light\"")] {
            let got = theme(Some(&colors), shell);
            assert_eq!(got.tokens.controls, omarchy_controls(FG));
            assert_eq!(got.tokens.chosen.toggle_border, rgba(FG.0, 0.0));
            assert_eq!(got.problems, problems);
            assert_eq!(got.tokens.radius, 0);
        }
    }
    let got = theme(Some(COLORS), Some(&without_section(SHELL, "controls")));
    assert_eq!(got.tokens.controls, omarchy_controls(FG));
    assert_eq!(
        got.problems,
        ["shell.toml: no [controls]; Omarchy's own defaults are used"]
    );
    // A line the reader doesn't take, `[controls` without its bracket, is skipped (D71): no
    // "not TOML" line, and the file has no [controls].
    let got = theme(Some(COLORS), Some("[controls"));
    assert_eq!(got.tokens.controls, omarchy_controls(FG));
    assert_eq!(
        got.problems[0],
        "shell.toml: no [controls]; Omarchy's own defaults are used"
    );
    let t = theme(Some(COLORS), None).tokens;
    let opaque = |rgb: Rgb| rgba(rgb.0, 1.0);
    let card = |border| Surface {
        bg: opaque(BG),
        fg: FG,
        border,
        border_width: Widths([1.0; 4]),
    };
    assert_eq!(t.tooltip, card(opaque(FG)));
    assert_eq!(t.popups, card(opaque(ACCENT)));
    assert_eq!(t.chosen.pick_selected, opaque(ACCENT));
    assert_eq!(t.chosen.pick_unselected, rgba(FG.0, 0.28));
}

// The CSS has no opacity, no transition but `none`, no animation, no colour literal or
// GTK colour reference outside `:root`, and every `var()` it uses is defined there.
#[test]
fn the_stylesheet_uses_only_the_tokens_and_never_moves() {
    let css = Tokens::default_theme(true).css();
    let (root, rest) = css.split_once("}\n").expect("the :root block");
    let rest = strip_comments(rest);
    assert!(!rest.contains("opacity"), "opacity");
    for (i, _) in rest.match_indices("transition") {
        assert!(
            rest[i..].starts_with("transition: none;"),
            "{}",
            &rest[i..i + 30]
        );
    }
    for (i, _) in rest.match_indices("animation") {
        assert!(rest[i..].starts_with("animation: none;"));
    }
    for literal in [
        "#",
        "rgb",
        "hsl",
        "hwb",
        "oklab",
        "oklch",
        "color(",
        "color-mix",
        "@",
    ] {
        assert!(!rest.contains(literal), "{literal} outside :root");
    }
    for word in rest.split(|c: char| !c.is_ascii_alphabetic() && c != '-') {
        assert!(
            !NAMED_COLOURS.contains(&word),
            "the named colour {word} outside :root"
        );
    }
    for function in ["alpha(", "shade(", "mix(", "lighter(", "darker("] {
        assert!(!rest.contains(function), "{function}");
    }
    let defined: Vec<&str> = root
        .lines()
        .filter_map(|l| l.trim().strip_prefix("--")?.split(':').next())
        .collect();
    for (i, _) in rest.match_indices("var(--") {
        let name = &rest[i + 6..];
        let name = &name[..name.find(')').expect("var's end")];
        assert!(defined.contains(&name), "var(--{name}) isn't defined");
    }
    assert!(rest.contains("transition: none;"));
}

const NAMED_COLOURS: [&str; 16] = [
    "white",
    "black",
    "red",
    "green",
    "blue",
    "yellow",
    "gray",
    "grey",
    "orange",
    "purple",
    "pink",
    "cyan",
    "magenta",
    "silver",
    "transparent",
    "currentcolor",
];

fn strip_comments(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        let end = rest[start..].find("*/").expect("a comment's end");
        rest = &rest[start + end + 2..];
    }
    out + rest
}

/// A colour as 0–1 channels, unrounded, as the design's table computes it.
type Exact = [f64; 3];

fn luminance(c: Exact) -> f64 {
    let f = |v: f64| {
        if v <= 0.039_28 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

fn ratio(a: impl Into<Exact>, b: impl Into<Exact>) -> f64 {
    let (la, lb) = (luminance(a.into()), luminance(b.into()));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

impl From<Rgb> for Exact {
    fn from(c: Rgb) -> Exact {
        c.unit()
    }
}

/// `fg` at `alpha` over `bg`, unrounded.
fn over(fg: Rgb, bg: Rgb, alpha: f64) -> Exact {
    let (fg, bg) = (fg.unit(), bg.unit());
    std::array::from_fn(|i| alpha * fg[i] + (1.0 - alpha) * bg[i])
}

// The window's style, as the design's table of Window opacity and corners gives it
// (Phase 11a Tasks 45 and 51): the alpha of the ground and the plate by opacity, the blur
// class's condition, and the radii by corners, for every combination of the own theme and for
// an Omarchy theme.
#[test]
fn the_window_style_follows_the_design_s_tables() {
    use odc_ipc::{WindowCorners as C, WindowOpacity as O};
    for dark in [true, false] {
        for (opacity, alpha) in [
            (O::Opaque, "1"),
            (O::Transparent, "0.985"),
            (O::Glassy, "0.75"),
        ] {
            for (corners, radii) in [
                (C::Rounded, ("4px", "10px", "12px", "9px", "3px", "50%")),
                (C::Sharp, ("0px", "0px", "0px", "0px", "0px", "0px")),
            ] {
                let t = Tokens::default_theme(dark).with_window(opacity, corners);
                let root = t.root();
                let has = |token: &str| root.contains(token);
                let p = Palette::of(dark);
                // The own theme's inactive window keeps the active alpha (D66).
                for (name, rgb) in [
                    ("ground", p.bg),
                    ("plate", p.surface),
                    ("ground-backdrop", p.bg),
                    ("plate-backdrop", p.surface),
                ] {
                    let [r, g, b] = rgb.0;
                    assert!(
                        has(&format!("--{name}: rgba({r}, {g}, {b}, {alpha});")),
                        "{dark} {opacity:?} {corners:?}: {name}\n{root}"
                    );
                }
                for (name, value) in [
                    ("radius", radii.0),
                    ("radius-box", radii.1),
                    ("radius-win", radii.2),
                    ("radius-pill", radii.3),
                    ("radius-bar", radii.4),
                    ("radius-knob", radii.5),
                ] {
                    assert!(
                        has(&format!("--{name}: {value};")),
                        "{dark} {opacity:?} {corners:?}: {name}\n{root}"
                    );
                }
                assert!(has("--none: transparent;"));
                assert_eq!(t.corners, Some(corners));
            }
        }
    }
    // The own theme as it is by default: opaque and rounded.
    let default = Tokens::default_theme(true);
    assert_eq!(
        (default.opacity, default.corners),
        (O::Opaque, Some(C::Rounded))
    );
    // An Omarchy theme: no corners of the app's own, controls and boxes square, the switches
    // and knobs round as before, and the window's alpha only from its mode.
    let omarchy = theme(Some(COLORS), Some(SHELL)).tokens;
    assert_eq!(omarchy.corners, None);
    let root = omarchy.root();
    for want in [
        "--radius: 0px;",
        "--radius-box: 0px;",
        "--radius-win: 0px;",
        "--radius-pill: 9px;",
        "--radius-knob: 50%;",
    ] {
        assert!(root.contains(want), "{want}\n{root}");
    }
    // Its inactive window takes Omarchy's own alpha: 0.96 in Transparent, one value in the other
    // two modes (D66).
    for (opacity, alpha, inactive) in [
        (O::Opaque, "1", "1"),
        (O::Transparent, "0.985", "0.96"),
        (O::Glassy, "0.75", "0.75"),
    ] {
        let root = Tokens { opacity, ..omarchy }.root();
        for want in [
            format!("--ground: rgba(31, 33, 32, {alpha});"),
            format!("--ground-backdrop: rgba(31, 33, 32, {inactive});"),
            format!("--plate-backdrop: rgba(42, 44, 42, {inactive});"),
            format!("--banner-error-backdrop: rgba(62, 47, 44, {inactive});"),
            format!("--banner-warn-backdrop: rgba(57, 54, 40, {inactive});"),
        ] {
            assert!(root.contains(&want), "{opacity:?}: {want}\n{root}");
        }
    }
    // The blur is a class of the window: the rule is in the stylesheet, applied by the class.
    assert!(STYLESHEET.contains("window.glassy {\n  backdrop-filter: blur(20px);\n}"));
}

// The disabled colour (design, D55, Task 63): the foreground over the card, opaque, by 0.40
// in a dark theme and 0.55 in a light one; the same derivation gives an Omarchy theme its
// own, from its foreground and card. In OpenDeepCool's own themes, which this test checks, it
// is weaker than muted and still text; an Omarchy theme's muted is its own (design, D65).
#[test]
fn the_disabled_colour_is_the_foreground_over_the_card() {
    for (dark, want) in [(true, [0x79, 0x84, 0x91]), (false, [0x80, 0x84, 0x8c])] {
        let t = Tokens::default_theme(dark);
        assert_eq!(t.disabled(), Rgb(want), "dark {dark}");
        let on_card = ratio(t.disabled(), t.surface);
        assert!(
            (2.5..=3.5).contains(&on_card),
            "dark {dark}: {on_card:.3} on the card"
        );
        assert!(
            on_card < ratio(t.muted, t.surface),
            "dark {dark}: below muted"
        );
        assert!(
            t.root()
                .contains(&format!("--disabled: {};", t.disabled().css()))
        );
    }
}

// The app's default palettes have the contrast of the design's table (Default theme), to
// one decimal, and keep text at 4.5:1 and borders at 3:1.
#[test]
fn the_default_theme_has_the_contrast_the_design_states() {
    let table: [(bool, [f64; 15]); 2] = [
        (
            true,
            [
                11.0, 8.9, 6.5, 5.3, 6.3, 5.1, 6.9, 5.6, 4.5, 6.6, 5.8, 4.2, 7.8, 4.0, 6.6,
            ],
        ),
        (
            false,
            [
                8.6, 11.0, 5.1, 6.5, 5.0, 6.4, 5.0, 6.4, 4.3, 3.5, 8.6, 3.4, 7.1, 4.0, 6.2,
            ],
        ),
    ];
    for (dark, want) in table {
        let t = Tokens::default_theme(dark);
        let c = t.controls;
        let selected = over(t.fg, t.surface, c.selected_fill.alpha);
        let got = [
            (4.5, ratio(t.fg, t.bg)),
            (4.5, ratio(t.fg, t.surface)),
            (4.5, ratio(t.muted, t.bg)),
            (4.5, ratio(t.muted, t.surface)),
            (4.5, ratio(t.accent, t.bg)),
            (4.5, ratio(t.accent, t.surface)),
            (4.5, ratio(t.yellow, t.bg)),
            (4.5, ratio(t.yellow, t.surface)),
            (3.0, ratio(t.red, t.bg)),
            (3.0, ratio(t.green, t.bg)),
            (4.5, ratio(t.fg, selected)),
            (3.0, ratio(over(t.fg, t.bg, c.normal_border.alpha), t.bg)),
            (3.0, ratio(t.fg, over(t.fg, t.bg, UNLIT_ALPHA))),
            // The pressed gear and back icon: the accent on the selected fill over the
            // background; and the text on the selection.
            (
                3.0,
                ratio(t.accent, over(t.fg, t.bg, c.selected_fill.alpha)),
            ),
            (4.5, ratio(t.fg, t.selection)),
        ];
        for (i, ((need, value), want)) in got.iter().zip(want).enumerate() {
            assert!(value >= need, "dark {dark}, check {i}: {value:.2} < {need}");
            assert!(
                ((value * 10.0).round() / 10.0 - want).abs() < 1e-9,
                "dark {dark}, check {i}: {value:.2}, the design says {want}"
            );
        }
        // The default selection keeps text readable (decisions log D31).
        assert!(ratio(t.fg, t.selection) >= 4.5, "dark {dark}: selection");
        // The banners' tints keep their text readable.
        assert!(ratio(t.fg, blend(t.red, t.bg, 0.16)) >= 4.5);
        assert!(ratio(t.fg, blend(t.yellow, t.bg, 0.14)) >= 4.5);
    }
}

// D71 and D72 (design, Answers decided on 2026-12-07): `shell.toml`'s colour forms, its lines
// and its references. Every value is made up.

/// The fixture's accent, muted and red, as `COLORS` gives them.
const ACCENT: Rgb = Rgb([0xd9, 0xa3, 0x5b]);
const MUTED: Rgb = Rgb([0x9c, 0x95, 0x85]);
const RED: Rgb = Rgb([0xe0, 0x7a, 0x6e]);

/// The theme with `value` as `[controls]` `normal-border` at `normal-border-alpha = 1.0`, and with
/// it as `[popups]` `border` at `border-alpha = 1.0`: the tokens `--ctl-normal-border` and
/// `--pop-border` are then the colour as read, with its own alpha, which a border multiplies by
/// its key's (D76).
fn in_both(value: &str) -> (Theme, Theme) {
    let controls = in_section(SHELL, "controls", "normal-border", Some(value));
    let controls = in_section(&controls, "controls", "normal-border-alpha", Some("1.0"));
    let popups = in_section(SHELL, "popups", "border", Some(value));
    let popups = in_section(&popups, "popups", "border-alpha", Some("1.0"));
    (
        theme(Some(COLORS), Some(&controls)),
        theme(Some(COLORS), Some(&popups)),
    )
}

/// The theme with `value` as `[controls]` `normal-color` at `normal-fill-alpha = 1.0`, and with it
/// as `[popups]` `background` at `background-alpha = 1.0`: the tokens `--ctl-normal-fill` and
/// `--pop-bg` are then the colour as read at alpha 1.0, a fill's alpha replacing the colour's own
/// (D76).
fn in_fills(value: &str) -> (Theme, Theme) {
    let controls = in_section(SHELL, "controls", "normal-color", Some(value));
    let controls = in_section(&controls, "controls", "normal-fill-alpha", Some("1.0"));
    let popups = in_section(SHELL, "popups", "background", Some(value));
    let popups = in_section(&popups, "popups", "background-alpha", Some("1.0"));
    (
        theme(Some(COLORS), Some(&controls)),
        theme(Some(COLORS), Some(&popups)),
    )
}

// D71: every form Omarchy's shell takes, in `[controls]` and in `[popups]`, gives its colour with
// its own alpha in a border, no problem line, and only numbers in the `:root`; in a fill, the
// same colour at the fill's alpha alone (D76).
#[test]
fn every_form_omarchy_s_shell_takes_is_read() {
    let hex = rgba([0x12, 0x34, 0x56], 1.0);
    let half = 128.0 / 255.0;
    let cases = [
        // F1 to F5: the hex forms.
        ("\"#1a2\"", rgba([0x11, 0xaa, 0x22], 1.0)),
        ("\"#1A2\"", rgba([0x11, 0xaa, 0x22], 1.0)),
        ("\"#123456\"", hex),
        ("\"#12345680\"", rgba([0x12, 0x34, 0x56], half)),
        ("\"rgb(123456)\"", hex),
        ("\"RGB(123456)\"", hex),
        ("\"rgba(12345680)\"", rgba([0x12, 0x34, 0x56], half)),
        ("\"Rgba(12345680)\"", rgba([0x12, 0x34, 0x56], half)),
        // F6 and F7: decimal, each channel 255 when it is more, the alpha 1 when it is more.
        ("\"rgb(18,52,86)\"", hex),
        ("\"rgb(018,052,086)\"", hex),
        ("\"rgb(300,0,0)\"", rgba([0xff, 0, 0], 1.0)),
        (
            "\"rgb(123456789012345678901234567890,0,0)\"",
            rgba([0xff, 0, 0], 1.0),
        ),
        ("\"rgba(18,52,86,0.5)\"", rgba([0x12, 0x34, 0x56], 0.5)),
        ("\"rgba(18,52,86,2)\"", hex),
        ("\"rgba(18,52,86,.5)\"", rgba([0x12, 0x34, 0x56], 0.5)),
        ("\"rgba(18,52,86,1.)\"", hex),
        // F8: 0xAARRGGBB.
        ("\"0x80123456\"", rgba([0x12, 0x34, 0x56], half)),
        ("\"0x80ABCDEF\"", rgba([0xab, 0xcd, 0xef], half)),
        // F9: the roles, in the theme's own colours, quoted or bare, any case, trimmed.
        ("\"foreground\"", rgba(FG.0, 1.0)),
        ("\"text\"", rgba(FG.0, 1.0)),
        ("\"accent\"", rgba(ACCENT.0, 1.0)),
        ("\"urgent\"", rgba(RED.0, 1.0)),
        ("\"muted\"", rgba(MUTED.0, 1.0)),
        ("\"background\"", rgba(BG.0, 1.0)),
        ("\"Accent\"", rgba(ACCENT.0, 1.0)),
        ("\" accent \"", rgba(ACCENT.0, 1.0)),
        ("accent", rgba(ACCENT.0, 1.0)),
        // F10: transparent.
        ("\"transparent\"", rgba([0, 0, 0], 0.0)),
        ("\"TRANSPARENT\"", rgba([0, 0, 0], 0.0)),
        // F11: a gradient's first part that isn't an angle, wherever the angle stands.
        (
            "\"rgba(33ccffee) rgba(00ff99ee) 45deg\"",
            rgba([0x33, 0xcc, 0xff], 238.0 / 255.0),
        ),
        ("\"45deg #123456\"", hex),
        ("\"-22.5deg accent\"", rgba(ACCENT.0, 1.0)),
        ("\"#123456 banana\"", hex),
        ("\"  #123456   45deg \"", hex),
    ];
    for (value, want) in cases {
        let (controls, popups) = in_both(value);
        assert_eq!(controls.problems, Vec::<String>::new(), "{value}");
        assert_eq!(controls.tokens.controls.normal_border, want, "{value}");
        assert_eq!(popups.problems, Vec::<String>::new(), "{value}");
        assert_eq!(popups.tokens.popups.border, want, "{value}");
        assert_root_written(&controls.tokens.css(), value);
        assert_root_written(&popups.tokens.css(), value);
        let filled = Rgba { alpha: 1.0, ..want };
        let (controls, popups) = in_fills(value);
        assert_eq!(controls.problems, Vec::<String>::new(), "{value}");
        assert_eq!(controls.tokens.controls.normal_fill, filled, "{value}");
        assert_eq!(popups.problems, Vec::<String>::new(), "{value}");
        assert_eq!(popups.tokens.popups.bg, filled, "{value}");
    }
}

// D71: what no form gives is refused, with its line and the key's fallback, in `[controls]` and in
// `[popups]`; P10-05's injected text among them never reaches the CSS.
#[test]
fn what_no_form_gives_is_refused_and_named() {
    let refused = [
        // R1: `#` with another number of digits, or a digit that isn't one.
        "\"#12\"",
        "\"#1234\"",
        "\"#12345\"",
        "\"#1234567\"",
        "\"#123456789\"",
        "\"#12345g\"",
        // R2: Hyprland's forms with another number of digits.
        "\"rgb(12345)\"",
        "\"rgb(1234567)\"",
        "\"rgba(123456)\"",
        "\"rgba(1234567890)\"",
        // R3: decimal forms that aren't D71's.
        "\"rgb(18, 52, 86)\"",
        "\"rgb(18,52)\"",
        "\"rgb(18,52,86,1)\"",
        "\"rgba(18,52,86)\"",
        "\"rgb(-1,0,0)\"",
        "\"rgb(1.5,0,0)\"",
        "\"rgba(18,52,86,x)\"",
        "\"rgba(18,52,86,0.5.5)\"",
        "\"rgba(18,52,86,.)\"",
        // R4: 0x in capitals, or with another number of digits.
        "\"0X80123456\"",
        "\"0x123456\"",
        "\"0x8012345\"",
        // R5: names that are no role, other functions, angles alone, a number.
        "\"red\"",
        "\"white\"",
        "\"hsl(0,0%,0%)\"",
        "\"banana\"",
        "\"45deg 90deg\"",
        "5",
        // R6: text written to break out of the CSS (P10-05).
        "\"#123456;}\"",
        "\"accent; color: red\"",
        "\"rgb(1,2,3);\"",
    ];
    for value in refused {
        let (controls, popups) = in_fills(value);
        assert_eq!(
            controls.tokens.controls.normal_fill,
            rgba(FG.0, 1.0),
            "{value}"
        );
        assert_eq!(
            controls.problems,
            [format!(
                "shell.toml: `normal-color` = {value} isn't accepted; the theme's foreground is \
                 used"
            )]
        );
        assert_eq!(popups.tokens.popups.bg, rgba(BG.0, 1.0), "{value}");
        assert_eq!(
            popups.problems,
            [format!(
                "shell.toml: `popups.background` = {value} isn't accepted; the theme's \
                 background is used"
            )]
        );
        assert_only_written_values(&controls.tokens.css(), value);
        assert_only_written_values(&popups.tokens.css(), value);
    }
}

/// `SHELL`'s `[controls]` with `key`'s line as `line`, in place of the fixture's.
fn controls_line(key: &str, line: &str) -> String {
    SHELL
        .lines()
        .map(|l| {
            if l.split('=').next().map(str::trim) == Some(key) {
                line
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

// D71, the lines: S1 an unquoted `#` value is no line, so its key is missing and the rest is read;
// S2 a file TOML refuses (a bare word, a bare list) is read; S3 an empty or blank quoted value is
// missing; S4 a key before the first section is ignored.
#[test]
fn the_file_is_read_line_by_line_as_omarchy_s_shell_reads_it() {
    let whole = theme(Some(COLORS), Some(SHELL)).tokens.controls;
    let missing = "shell.toml: `normal-color` is missing; the theme's foreground is used";
    for line in [
        "normal-color = #123456",
        "normal-color = \"\"",
        "normal-color = \"   \"",
    ] {
        let got = theme(Some(COLORS), Some(&controls_line("normal-color", line)));
        assert_eq!(got.problems, [missing], "{line}");
        assert_eq!(
            got.tokens.controls.normal_border, whole.normal_border,
            "{line}"
        );
    }
    let shell = controls_line("normal-color", "normal-color = accent");
    let shell = shell.replace("normal-border-width = 1", "normal-border-width = 1 2");
    let got = theme(Some(COLORS), Some(&shell));
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.controls.normal_fill, rgba(ACCENT.0, 0.04));
    assert_eq!(
        got.tokens.controls.normal_border_width,
        Widths([1.0, 2.0, 1.0, 2.0])
    );
    let before = format!(
        "normal-color = \"#123456\"\n{}",
        controls_line("normal-color", "")
    );
    let got = theme(Some(COLORS), Some(&before));
    assert_eq!(got.problems, [missing]);
    assert_eq!(got.tokens.controls.normal_fill, rgba(FG.0, 0.04));
}

// D71, the lines: S5 a key given twice takes its later line, and a section given twice adds to
// the first; S6 a `# comment` after a section, a quoted value, a number, a word and a list is
// ignored; S7 either quote opens or closes a value.
#[test]
fn later_lines_comments_and_quotes_read_as_in_omarchy_s_shell() {
    let shell = format!(
        "{}\n[controls]\nnormal-color = \"#123456\"\npressed-color = \"#654321\"\n",
        in_section(SHELL, "controls", "normal-color", Some("\"#abcdef\""))
    );
    let got = theme(Some(COLORS), Some(&shell));
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(
        got.tokens.controls.normal_fill,
        rgba([0x12, 0x34, 0x56], 0.04)
    );
    assert_eq!(
        got.tokens.controls.pressed_fill,
        rgba([0x65, 0x43, 0x21], 0.22)
    );
    let commented = SHELL
        .replace("[controls]", "[controls] # the controls")
        .replace(
            "normal-color        = \"#e4dccb\"",
            "normal-color = \"#123456\" # a colour",
        )
        .replace(
            "normal-fill-alpha   = 0.04",
            "normal-fill-alpha = 0.5 # an alpha",
        )
        .replace(
            "selected-color        = \"#e4dccb\"",
            "selected-color = accent# a role",
        )
        .replace(
            "normal-border-width = 1",
            "normal-border-width = 2 1 # two widths",
        );
    let got = theme(Some(COLORS), Some(&commented));
    assert_eq!(got.problems, Vec::<String>::new());
    let c = got.tokens.controls;
    assert_eq!(c.normal_fill, rgba([0x12, 0x34, 0x56], 0.5));
    assert_eq!(c.selected_fill, rgba(ACCENT.0, 0.18));
    assert_eq!(c.normal_border_width, Widths([2.0, 1.0, 2.0, 1.0]));
    for line in [
        "normal-color = '#123456'",
        "normal-color = \"#123456'",
        "normal-color = '#123456\"",
    ] {
        let shell = controls_line("normal-color", line);
        let got = theme(Some(COLORS), Some(&shell));
        assert_eq!(got.problems, Vec::<String>::new(), "{line}");
        assert_eq!(
            got.tokens.controls.normal_fill,
            rgba([0x12, 0x34, 0x56], 0.04),
            "{line}"
        );
    }
}

// D71, the lines: S8 a list of four numbers is four widths, and five is no line; S9 an alpha in
// quotes is read as a number, with no line (D77, in place of P10-05's refusal); S15 `.5`, `+0.5`
// and `1e-1` are no line, so the alpha is missing.
#[test]
fn numbers_and_lists_take_omarchy_s_shapes() {
    let got = theme(
        Some(COLORS),
        Some(&controls_line(
            "normal-border-width",
            "normal-border-width = 1 2 3 4",
        )),
    );
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(
        got.tokens.controls.normal_border_width,
        Widths([1.0, 2.0, 3.0, 4.0])
    );
    let got = theme(
        Some(COLORS),
        Some(&controls_line(
            "normal-border-width",
            "normal-border-width = 1 2 3 4 5",
        )),
    );
    assert_eq!(
        got.problems,
        ["shell.toml: `normal-border-width` is missing; the default theme's value is used"]
    );
    let got = theme(
        Some(COLORS),
        Some(&controls_line(
            "normal-fill-alpha",
            "normal-fill-alpha = \"0.5\"",
        )),
    );
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.controls.normal_fill.alpha, 0.5);
    for value in [".5", "+0.5", "1e-1"] {
        let line = format!("normal-fill-alpha = {value}");
        let got = theme(
            Some(COLORS),
            Some(&controls_line("normal-fill-alpha", &line)),
        );
        assert_eq!(
            got.problems,
            ["shell.toml: `normal-fill-alpha` is missing; Omarchy's 0.04 is used"],
            "{value}"
        );
        assert_eq!(got.tokens.controls.normal_fill.alpha, 0.04, "{value}");
    }
}

// D71, the lines: S10 a section's name is as written, so `[Controls]` isn't `[controls]`; S12 a
// byte-order mark before the first line is trimmed; S13 `[a.b]` and `[[a]]` are no section line,
// so the keys after them stay in the section before; S14 `\r\n` line ends are read.
#[test]
fn sections_marks_and_line_ends_read_as_in_omarchy_s_shell() {
    let got = theme(
        Some(COLORS),
        Some(&SHELL.replace("[controls]", "[Controls]")),
    );
    assert_eq!(
        got.problems,
        ["shell.toml: no [controls]; Omarchy's own defaults are used"]
    );
    let whole = theme(Some(COLORS), Some(SHELL));
    for (name, shell) in [
        (
            "a byte-order mark",
            format!("\u{feff}{}", SHELL.trim_start()),
        ),
        ("\\r\\n", SHELL.replace('\n', "\r\n")),
    ] {
        let got = theme(Some(COLORS), Some(&shell));
        assert_eq!(got, whole, "{name}");
    }
    let shell = format!(
        "[controls]\nnormal-color = \"#123456\"\n[a.b]\nnormal-fill-alpha = 0.5\n[[a]]\n\
         normal-border-alpha = 0.3\n{}",
        without_section(SHELL, "controls")
    );
    let got = theme(Some(COLORS), Some(&shell));
    let c = got.tokens.controls;
    assert_eq!(c.normal_fill, rgba([0x12, 0x34, 0x56], 0.5));
    // Without `normal-border`, the normal colour (D73).
    assert_eq!(c.normal_border, rgba([0x12, 0x34, 0x56], 0.3));
}

/// `SHELL` with `[popups]` `border = value`, then `more`, sections of its own.
fn popups_border(value: &str, more: &str) -> Theme {
    let shell = in_section(SHELL, "popups", "border", Some(value));
    theme(Some(COLORS), Some(&format!("{shell}\n{more}")))
}

// D72: a reference is a `section.key` of the whole file, lowercased, followed through each key
// it names to a colour (C1); in `[controls]` too (C2); the file's names as written (C3); after a
// gradient's angle (C8); and the colour at the reading key's alpha, never the named key's (C10).
#[test]
fn a_reference_is_followed_to_its_colour() {
    let hex = rgba([0x12, 0x34, 0x56], 0.6);
    let got = popups_border("\"a.b\"", "[a]\nb = \"a.c\"\nc = \"#123456\"\n");
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.popups.border, hex);
    let got = popups_border("\"a.b\"", "[a]\nb = \"a.c\"\nc = \"accent\"\n");
    assert_eq!(got.tokens.popups.border, rgba(ACCENT.0, 0.6));
    let shell = in_section(
        SHELL,
        "hyprland",
        "active-border",
        Some("\"rgba(33ccffee) rgba(00ff99ee) 45deg\""),
    );
    let shell = in_section(
        &shell,
        "controls",
        "normal-color",
        Some("\"hyprland.active-border\""),
    );
    let got = theme(Some(COLORS), Some(&shell));
    assert_eq!(got.problems, Vec::<String>::new());
    // A fill: the gradient's first colour at the fill's alpha alone (D76).
    assert!(
        same(
            got.tokens.controls.normal_fill,
            rgba([0x33, 0xcc, 0xff], 0.04)
        ),
        "{:?}",
        got.tokens.controls.normal_fill
    );
    let got = popups_border("\"Palette.Card\"", "[palette]\ncard = \"#123456\"\n");
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.popups.border, hex);
    let got = popups_border("\"Palette.Card\"", "[Palette]\nCard = \"#123456\"\n");
    assert_eq!(got.tokens.popups.border, rgba(ACCENT.0, 0.6));
    assert_eq!(
        got.problems,
        [
            "shell.toml: `popups.border` = \"Palette.Card\" isn't accepted; the theme's accent is \
             used"
        ]
    );
    let got = popups_border("\"45deg a.b\"", "[a]\nb = \"#123456\"\n");
    assert_eq!(got.tokens.popups.border, hex);
    let got = popups_border("\"a.b\"", "[a]\nb = \"-90deg #123456 #000000\"\n");
    assert_eq!(got.tokens.popups.border, hex);
    let shell = in_section(SHELL, "popups", "border-alpha", Some("0.5"));
    let shell = in_section(&shell, "popups", "border", Some("\"a.b\""));
    let got = theme(
        Some(COLORS),
        Some(&format!("{shell}\n[a]\nb = \"#123456\"\nb-alpha = 0.1\n")),
    );
    assert_eq!(got.tokens.popups.border, rgba([0x12, 0x34, 0x56], 0.5));
}

// D72: how a chain ends. A loop (C4, C5), a 17th reference (C6), a key the file lacks (C7) or a
// value that is no colour (C9) refuses it, with its line and the key's fallback.
#[test]
fn a_chain_of_references_ends() {
    let accent = rgba(ACCENT.0, 0.6);
    let line = |value: &str, why: &str| {
        format!(
            "shell.toml: `popups.border` = {value} isn't accepted{why}; the theme's accent is used"
        )
    };
    let got = popups_border("\"a.b\"", "[a]\nb = \"a.c\"\nc = \"a.b\"\n");
    assert_eq!(got.tokens.popups.border, accent);
    assert_eq!(got.problems, [line("\"a.b\"", ": its references loop")]);
    let got = popups_border("\"popups.border\"", "");
    assert_eq!(got.tokens.popups.border, accent);
    assert_eq!(
        got.problems,
        [line("\"popups.border\"", ": its references loop")]
    );
    // Sixteen references, `c.k1` to `c.k16`, are followed; a seventeenth isn't.
    let chain = |last: usize| {
        let mut keys: String = (1..last)
            .map(|k| format!("k{k} = \"c.k{}\"\n", k + 1))
            .collect();
        keys.push_str(&format!("k{last} = \"#123456\"\n"));
        format!("[c]\n{keys}")
    };
    let got = popups_border("\"c.k1\"", &chain(16));
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.popups.border, rgba([0x12, 0x34, 0x56], 0.6));
    let got = popups_border("\"c.k1\"", &chain(17));
    assert_eq!(got.tokens.popups.border, accent);
    assert_eq!(
        got.problems,
        [line("\"c.k1\"", ": more than 16 references")]
    );
    let got = popups_border("\"a.zzz\"", "[a]\nb = \"#123456\"\n");
    assert_eq!(got.tokens.popups.border, accent);
    assert_eq!(got.problems, [line("\"a.zzz\"", "")]);
    let got = popups_border("\"controls.normal-fill-alpha\"", "");
    assert_eq!(got.tokens.popups.border, accent);
    assert_eq!(got.problems, [line("\"controls.normal-fill-alpha\"", "")]);
}

// D72: only colour keys follow references. An alpha or a width written as one is refused (C11),
// and a reference without quotes is no line, so its key is missing (C12).
#[test]
fn only_colours_follow_references() {
    let more = "[a]\nb = 0.5\nc = 2\n";
    let shell = in_section(SHELL, "popups", "border-alpha", Some("\"a.b\""));
    let got = theme(Some(COLORS), Some(&format!("{shell}\n{more}")));
    assert_eq!(got.tokens.popups.border, rgba([0xc0, 0x80, 0x40], 1.0));
    assert_eq!(
        got.problems,
        ["shell.toml: `popups.border-alpha` = \"a.b\" isn't accepted; 1.0 is used"]
    );
    let shell = controls_line("normal-border-width", "normal-border-width = \"a.c\"");
    let got = theme(Some(COLORS), Some(&format!("{shell}\n{more}")));
    assert_eq!(got.tokens.controls.normal_border_width, Widths([1.0; 4]));
    assert_eq!(
        got.problems,
        [
            "shell.toml: `normal-border-width` = \"a.c\" isn't accepted; the default theme's \
             value is used"
        ]
    );
    let got = popups_border("hyprland.active-border", "");
    assert_eq!(got.tokens.popups.border, rgba(ACCENT.0, 0.6));
    assert_eq!(
        got.problems,
        ["shell.toml: `popups.border` is missing; the theme's accent is used"]
    );
}

/// Whether `line` is one of the problem lines the reader writes for `shell.toml`: no section, or
/// a key missing, not accepted (the reason after it, if any, one of D72's) or clamped to 0 or 1
/// (D77), with what is used, on one line, the value shown in 40 characters at most. A value of the
/// user's own file is named under its own label, and only a value (D78): a missing key or section
/// is the merged keys', under `shell.toml:`.
fn known_form(line: &str) -> bool {
    let (rest, user) = match line.strip_prefix("shell.toml: ") {
        Some(rest) => (rest, false),
        None => match line.strip_prefix("~/.config/omarchy/shell.toml: ") {
            Some(rest) => (rest, true),
            None => return false,
        },
    };
    if line.chars().any(char::is_control) {
        return false;
    }
    if rest == "no [controls]; Omarchy's own defaults are used"
        || ["tooltip", "popups", "image-picker"]
            .iter()
            .any(|s| rest == format!("no [{s}]; its fallbacks are used"))
    {
        return !user;
    }
    let Some((key, after)) = rest.strip_prefix('`').and_then(|r| r.split_once('`')) else {
        return false;
    };
    let key_ok = !key.is_empty()
        && key.matches('.').count() <= 1
        && key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '-' || c == '.');
    if !key_ok || !after.ends_with(" is used") {
        return false;
    }
    if after.starts_with(" is missing; ") {
        return !user;
    }
    let Some(shown) = after.strip_prefix(" = ") else {
        return false;
    };
    for clamped in [
        " is outside 0 to 1; 1 is used",
        " is outside 0 to 1; 0 is used",
    ] {
        if let Some(value) = shown.strip_suffix(clamped) {
            return value.chars().count() <= 40;
        }
    }
    let Some(at) = shown.rfind(" isn't accepted") else {
        return false;
    };
    let reason = &shown[at + " isn't accepted".len()..];
    shown[..at].chars().count() <= 40
        && [
            "; ",
            ": its references loop; ",
            ": more than 16 references; ",
        ]
        .iter()
        .any(|why| reason.starts_with(why))
}

/// A `shell.toml` line, of the shapes the reader takes and of others: sections, keys the app reads
/// and others, values of every kind, references among the keys, comments, and any text.
fn shell_line() -> impl Strategy<Value = String> {
    let sections = prop::sample::select(vec![
        "controls",
        "style",
        "tooltip",
        "popups",
        "image-picker",
        "hyprland",
        "a",
        "Controls",
    ]);
    let keys = prop::sample::select(vec![
        "normal-color",
        "normal-border",
        "normal-fill-alpha",
        "normal-border-width",
        "normal-border-width-left",
        "hover-cursor-color",
        "focus-color",
        "pressed-color",
        "selected-border-width",
        "background",
        "background-alpha",
        "text",
        "border",
        "border-alpha",
        "border-width",
        "selected-border",
        "selected-border-alpha",
        "unselected-border",
        "unselected-border-alpha",
        "active-border",
        "b",
    ]);
    let value = prop_oneof![
        any::<String>().prop_map(|s| format!("\"{s}\"")),
        "[#0-9a-fA-FxXrgbRGBA(),. -]{0,14}".prop_map(|s| format!("\"{s}\"")),
        // A quoted number as JavaScript's `Number` may read it (D77).
        "[ +-]{0,2}[0-9.eEoOxXbB]{0,9}[ ]?".prop_map(|s| format!("\"{s}\"")),
        (sections.clone(), keys.clone()).prop_map(|(s, k)| format!("\"{s}.{k}\"")),
        "-?[0-9]{1,3}(\\.[0-9]{1,3})?( -?[0-9]{1,2}){0,4}",
        "[a-zA-Z][a-z-]{0,9}",
        any::<String>(),
    ];
    prop_oneof![
        sections.prop_map(|s| format!("[{s}]")),
        (keys, "[ \t]{0,2}", value, "( #.*)?")
            .prop_map(|(k, space, v, comment)| format!("{k}{space}={space}{v}{comment}")),
        any::<String>(),
    ]
}

proptest! {
    // D71, S11: any text, any lines, reads without a panic; every problem line has one of the
    // known forms; and the `:root` holds only numbers.
    #[test]
    fn any_text_reads_and_names_its_problems_in_the_known_forms(
        lines in prop::collection::vec(shell_line(), 0..40),
        crlf: bool,
    ) {
        let text = lines.join(if crlf { "\r\n" } else { "\n" });
        let got = theme(Some(COLORS), Some(&text));
        for line in &got.problems {
            prop_assert!(known_form(line), "{line:?}");
        }
        assert_root_written(&got.tokens.css(), &text);
    }
}

// D73 (design, Answers decided on 2026-12-07): the `[controls]` keys a theme's own `shell.toml`
// leaves out or gives badly fall back as Omarchy's shell does, and `[style]`, `[controls]`' old
// name, is read with it. Every value is made up.

/// Four state colours, distinct from one another and from the theme's foreground.
const NORMAL: [u8; 3] = [0x10, 0x20, 0x30];
const HOVER: [u8; 3] = [0x40, 0x50, 0x60];
const FOCUS: [u8; 3] = [0x70, 0x80, 0x90];
const SELECTED: [u8; 3] = [0xa0, 0xb0, 0xc0];

/// A `[controls]` colour token, as a test reads it from the tokens.
type ColourToken = fn(&Controls) -> Rgba;

/// A `[controls]` token's alpha, as a test reads it from the tokens.
type AlphaToken = fn(&Controls) -> f64;

/// The theme with `SHELL`'s four state colours made distinct, then each of `edits` in
/// `[controls]`: a key set to its value, or left out.
fn states(edits: &[(&str, Option<&str>)]) -> Theme {
    let mut shell = SHELL.to_owned();
    for (key, [r, g, b]) in [
        ("normal-color", NORMAL),
        ("hover-cursor-color", HOVER),
        ("focus-color", FOCUS),
        ("selected-color", SELECTED),
    ] {
        let value = format!("\"#{r:02x}{g:02x}{b:02x}\"");
        shell = in_section(&shell, "controls", key, Some(&value));
    }
    for (key, value) in edits {
        shell = in_section(&shell, "controls", key, *value);
    }
    theme(Some(COLORS), Some(&shell))
}

// D73, K11: a missing normal, hover or selected colour is the theme's foreground, named.
#[test]
fn a_missing_state_colour_is_the_theme_s_foreground() {
    let cases: [(&str, ColourToken, Rgba); 3] = [
        ("normal-color", |c| c.normal_fill, rgba(FG.0, 0.04)),
        ("hover-cursor-color", |c| c.hover_fill, rgba(FG.0, 0.08)),
        ("selected-color", |c| c.selected_fill, rgba(FG.0, 0.18)),
    ];
    for (key, token, want) in cases {
        let got = states(&[(key, None)]);
        assert_eq!(token(&got.tokens.controls), want, "{key}");
        assert_eq!(
            got.problems,
            [format!(
                "shell.toml: `{key}` is missing; the theme's foreground is used"
            )]
        );
    }
}

// D73, K4 and K5: a missing focus colour is the hover colour, named; and its words `hover`,
// `hover-cursor` and `inherit`, quoted or bare, trimmed, in any letter case, are the hover colour
// too, with no line.
#[test]
fn a_missing_focus_colour_or_its_words_are_the_hover_colour() {
    let got = states(&[("focus-color", None)]);
    assert_eq!(got.tokens.controls.focus_fill, rgba(HOVER, 0.08));
    assert_eq!(
        got.problems,
        ["shell.toml: `focus-color` is missing; `hover-cursor-color` is used"]
    );
    for word in [
        "\"hover\"",
        "\"Hover-Cursor\"",
        "\" inherit \"",
        "hover",
        "INHERIT",
    ] {
        let got = states(&[("focus-color", Some(word))]);
        assert_eq!(got.problems, Vec::<String>::new(), "{word}");
        assert_eq!(got.tokens.controls.focus_fill, rgba(HOVER, 0.08), "{word}");
    }
    // Any other word is no colour: refused, the hover colour standing in.
    let got = states(&[("focus-color", Some("\"hovering\""))]);
    assert_eq!(got.tokens.controls.focus_fill, rgba(HOVER, 0.08));
    assert_eq!(
        got.problems,
        ["shell.toml: `focus-color` = \"hovering\" isn't accepted; `hover-cursor-color` is used"]
    );
}

// D73, K6 and K7: a missing or refused border colour is its state's colour, at the border's own
// alpha, named.
#[test]
fn a_missing_or_refused_border_is_its_state_s_colour() {
    let cases: [(&str, &str, ColourToken, Rgba); 4] = [
        (
            "normal-border",
            "`normal-color`",
            |c| c.normal_border,
            rgba(NORMAL, 0.4),
        ),
        (
            "hover-cursor-border",
            "`hover-cursor-color`",
            |c| c.hover_border,
            rgba(HOVER, 0.25),
        ),
        (
            "focus-border",
            "`focus-color`",
            |c| c.focus_border,
            rgba(FOCUS, 0.5),
        ),
        (
            "selected-border",
            "`selected-color`",
            |c| c.selected_border,
            rgba(SELECTED, 1.0),
        ),
    ];
    for (key, used, token, want) in cases {
        let got = states(&[(key, None)]);
        assert_eq!(token(&got.tokens.controls), want, "{key}");
        assert_eq!(
            got.problems,
            [format!("shell.toml: `{key}` is missing; {used} is used")]
        );
        let got = states(&[(key, Some("\"#12\""))]);
        assert_eq!(token(&got.tokens.controls), want, "{key}");
        assert_eq!(
            got.problems,
            [format!(
                "shell.toml: `{key}` = \"#12\" isn't accepted; {used} is used"
            )]
        );
    }
}

// D73, K8 and K10: a missing or refused alpha is Omarchy's own default, named, in a dark theme
// and a light one alike: no palette in it. Since D77 one outside 0 to 1 is clamped, with its own
// line, and one in quotes is read as a number.
#[test]
fn a_missing_or_refused_alpha_is_omarchy_s_own_default() {
    let cases: [(&str, f64, &str, AlphaToken); 7] = [
        ("normal-fill-alpha", 0.04, "Omarchy's 0.04", |c| {
            c.normal_fill.alpha
        }),
        ("normal-border-alpha", 0.4, "Omarchy's 0.4", |c| {
            c.normal_border.alpha
        }),
        ("hover-cursor-fill-alpha", 0.08, "Omarchy's 0.08", |c| {
            c.hover_fill.alpha
        }),
        ("hover-cursor-border-alpha", 0.25, "Omarchy's 0.25", |c| {
            c.hover_border.alpha
        }),
        ("selected-fill-alpha", 0.18, "Omarchy's 0.18", |c| {
            c.selected_fill.alpha
        }),
        ("selected-border-alpha", 1.0, "Omarchy's 1.0", |c| {
            c.selected_border.alpha
        }),
        ("pressed-fill-alpha", 0.22, "Omarchy's 0.22", |c| {
            c.pressed_fill.alpha
        }),
    ];
    let light = with(COLORS, "mode", "\"light\"");
    for (key, default, used, token) in cases {
        for colors in [COLORS, light.as_str()] {
            let got = theme(
                Some(colors),
                Some(&in_section(SHELL, "controls", key, None)),
            );
            assert_eq!(token(&got.tokens.controls), default, "{key}");
            assert_eq!(
                got.problems,
                [format!("shell.toml: `{key}` is missing; {used} is used")]
            );
            for value in ["\"abc\"", "Infinity"] {
                let got = theme(
                    Some(colors),
                    Some(&in_section(SHELL, "controls", key, Some(value))),
                );
                assert_eq!(token(&got.tokens.controls), default, "{key} = {value}");
                assert_eq!(
                    got.problems,
                    [format!(
                        "shell.toml: `{key}` = {value} isn't accepted; {used} is used"
                    )]
                );
            }
            let got = theme(
                Some(colors),
                Some(&in_section(SHELL, "controls", key, Some("1.5"))),
            );
            assert_eq!(token(&got.tokens.controls), 1.0, "{key} = 1.5");
            assert_eq!(
                got.problems,
                [format!(
                    "shell.toml: `{key}` = 1.5 is outside 0 to 1; 1 is used"
                )]
            );
            let got = theme(
                Some(colors),
                Some(&in_section(SHELL, "controls", key, Some("\"0.5\""))),
            );
            assert_eq!(token(&got.tokens.controls), 0.5, "{key} = \"0.5\"");
            assert_eq!(got.problems, Vec::<String>::new(), "{key} = \"0.5\"");
        }
    }
}

// D73, K9: a missing focus alpha is the hover one as read, named; and when that is missing too,
// the hover one's own default.
#[test]
fn a_missing_focus_alpha_is_the_hover_one() {
    // The gradient `SHELL` gives `focus-border`: its first colour, at its own alpha.
    let gradient = |alpha: f64| rgba([0xd9, 0xa3, 0x5b], 238.0 / 255.0 * alpha);
    let shell = in_section(SHELL, "controls", "hover-cursor-fill-alpha", Some("0.3"));
    let shell = in_section(&shell, "controls", "hover-cursor-border-alpha", Some("0.6"));
    let shell = in_section(&shell, "controls", "focus-fill-alpha", None);
    let shell = in_section(&shell, "controls", "focus-border-alpha", None);
    let got = theme(Some(COLORS), Some(&shell));
    let c = got.tokens.controls;
    assert_eq!(c.focus_fill, rgba(FG.0, 0.3));
    assert!(same(c.focus_border, gradient(0.6)), "{c:?}");
    assert_eq!(
        got.problems,
        [
            "shell.toml: `focus-fill-alpha` is missing; `hover-cursor-fill-alpha` is used",
            "shell.toml: `focus-border-alpha` is missing; `hover-cursor-border-alpha` is used",
        ]
    );
    let shell = in_section(&shell, "controls", "hover-cursor-fill-alpha", None);
    let shell = in_section(&shell, "controls", "hover-cursor-border-alpha", None);
    let got = theme(Some(COLORS), Some(&shell));
    let c = got.tokens.controls;
    assert_eq!(c.focus_fill, rgba(FG.0, 0.08));
    assert!(same(c.focus_border, gradient(0.25)), "{c:?}");
    assert_eq!(
        got.problems,
        [
            "shell.toml: `hover-cursor-fill-alpha` is missing; Omarchy's 0.08 is used",
            "shell.toml: `hover-cursor-border-alpha` is missing; Omarchy's 0.25 is used",
            "shell.toml: `focus-fill-alpha` is missing; `hover-cursor-fill-alpha` is used",
            "shell.toml: `focus-border-alpha` is missing; `hover-cursor-border-alpha` is used",
        ]
    );
}

// D73, K14: `[style]`, `[controls]`' old name, is read with it: alone, with no "no [controls]"
// line; where both give a key, the one whose `section.key` first appears later in the file, with
// its own last value; and a chain of references starts at the key it is read from.
#[test]
fn style_is_read_with_controls() {
    let whole = theme(Some(COLORS), Some(SHELL));
    let got = theme(Some(COLORS), Some(&SHELL.replace("[controls]", "[style]")));
    assert_eq!(got, whole);
    let normal_fill = |shell: &str| {
        let got = theme(Some(COLORS), Some(shell));
        assert_eq!(got.problems, Vec::<String>::new(), "{shell}");
        got.tokens.controls.normal_fill
    };
    let style = "[style]\nnormal-color = \"#123456\"\n";
    assert_eq!(
        normal_fill(&format!("{SHELL}\n{style}")),
        rgba([0x12, 0x34, 0x56], 0.04)
    );
    assert_eq!(normal_fill(&format!("{style}{SHELL}")), rgba(FG.0, 0.04));
    // `[controls]` `k = a`, `[style]` `k = b`, `[controls]` again with `k = c` (SHELL's): `b`.
    let three = format!(
        "[controls]\nnormal-color = \"#aaaaaa\"\n[style]\nnormal-color = \"#bbbbbb\"\n{SHELL}"
    );
    assert_eq!(normal_fill(&three), rgba([0xbb; 3], 0.04));
    // `[style]`'s key names `[controls]`' own, which is no loop.
    let named = format!("{SHELL}\n[style]\nnormal-color = \"controls.normal-color\"\n");
    assert_eq!(normal_fill(&named), rgba(FG.0, 0.04));
}

// D76 and D77 (design, Answers decided on 2026-12-15): a colour's own alpha, kind by kind, and an
// alpha as Omarchy's readers take it. Every value is made up.

/// The made-up colour `#123456`.
const HEX: [u8; 3] = [0x12, 0x34, 0x56];

/// The own alpha of `#12345680`, `rgba(12345680)` and `0x80123456`.
const OWN: f64 = 128.0 / 255.0;

/// `SHELL` with each `(section, key, value)` of `edits` set, or left out when its value is `None`.
fn edited(edits: &[(&str, &str, Option<&str>)]) -> String {
    edits
        .iter()
        .fold(SHELL.to_owned(), |shell, (section, key, value)| {
            in_section(&shell, section, key, *value)
        })
}

// D76, A1: a control's fill is its colour at its fill alpha alone, in each state: the colour's
// own alpha is replaced, as Omarchy's `Util.alpha` replaces it.
#[test]
fn a_control_s_fill_takes_its_fill_alpha_in_place_of_the_colour_s_own() {
    let own = Some("\"#12345680\"");
    let got = theme(
        Some(COLORS),
        Some(&edited(&[
            ("controls", "normal-color", own),
            ("controls", "hover-cursor-color", own),
            ("controls", "focus-color", own),
            ("controls", "selected-color", own),
            ("controls", "pressed-color", own),
        ])),
    );
    assert_eq!(got.problems, Vec::<String>::new());
    let c = got.tokens.controls;
    assert_eq!(
        [
            c.normal_fill,
            c.hover_fill,
            c.focus_fill,
            c.selected_fill,
            c.pressed_fill
        ],
        [
            rgba(HEX, 0.04),
            rgba(HEX, 0.08),
            rgba(HEX, 0.08),
            rgba(HEX, 0.18),
            rgba(HEX, 0.22)
        ]
    );
    assert_eq!(
        token(&got.tokens.root(), "ctl-normal-fill"),
        "rgba(18, 52, 86, 0.04)"
    );
}

// D76, A2 to A4: a list's and a tooltip's background and the picture picker's two frames are their
// colour at their key's alpha alone; a missing alpha is its fallback, named.
#[test]
fn a_background_and_the_picker_s_frames_take_their_key_s_alpha() {
    let edits = [
        ("popups", "background", Some("\"rgba(12345680)\"")),
        ("tooltip", "background", Some("\"0x80123456\"")),
        ("tooltip", "background-alpha", Some("0.5")),
        ("image-picker", "selected-border", Some("\"#12345680\"")),
        ("image-picker", "selected-border-alpha", Some("1.0")),
        (
            "image-picker",
            "unselected-border",
            Some("\"rgba(18,52,86,0.5)\""),
        ),
    ];
    let got = theme(Some(COLORS), Some(&edited(&edits)));
    assert_eq!(got.problems, Vec::<String>::new());
    let t = got.tokens;
    assert_eq!(t.popups.bg, rgba(HEX, 0.9));
    assert_eq!(t.tooltip.bg, rgba(HEX, 0.5));
    assert_eq!(t.chosen.pick_selected, rgba(HEX, 1.0));
    assert_eq!(t.chosen.pick_unselected, rgba(HEX, 0.28));
    let mut more = edits.to_vec();
    more.push(("tooltip", "background-alpha", None));
    more.push(("image-picker", "unselected-border-alpha", None));
    let got = theme(Some(COLORS), Some(&edited(&more)));
    assert_eq!(
        got.problems,
        [
            "shell.toml: `tooltip.background-alpha` is missing; 1.0 is used",
            "shell.toml: `image-picker.unselected-border-alpha` is missing; 0.28 is used",
        ]
    );
    assert_eq!(got.tokens.tooltip.bg, rgba(HEX, 1.0));
    assert_eq!(got.tokens.chosen.pick_unselected, rgba(HEX, 0.28));
}

// D76, A5: a border is its colour's own alpha times its key's, as before (decisions log D39):
// a control's, the chosen toggle's, the list's and the tooltip's, and the state's colour that
// stands in for a missing control border, while that colour fills at the fill alpha alone.
#[test]
fn a_border_takes_its_colour_s_own_alpha_times_its_key_s() {
    let own = Some("\"#12345680\"");
    let got = theme(
        Some(COLORS),
        Some(&edited(&[
            ("controls", "normal-border", own),
            ("controls", "selected-border", own),
            ("controls", "selected-border-width", Some("1")),
            ("controls", "selected-border-alpha", Some("0.5")),
            ("popups", "border", Some("\"rgba(12345680)\"")),
            ("popups", "border-alpha", Some("0.5")),
            ("tooltip", "border", Some("\"0x80123456\"")),
        ])),
    );
    assert_eq!(got.problems, Vec::<String>::new());
    let t = got.tokens;
    for (name, got, want) in [
        ("normal border", t.controls.normal_border, OWN * 0.4),
        ("chosen toggle", t.chosen.toggle_border, OWN * 0.5),
        ("list", t.popups.border, OWN * 0.5),
        ("tooltip", t.tooltip.border, OWN * 0.5),
    ] {
        assert!(same(got, rgba(HEX, want)), "{name}: {got:?}");
    }
    let got = theme(
        Some(COLORS),
        Some(&edited(&[
            ("controls", "normal-color", own),
            ("controls", "normal-border", None),
        ])),
    );
    assert_eq!(
        got.problems,
        ["shell.toml: `normal-border` is missing; `normal-color` is used"]
    );
    let c = got.tokens.controls;
    assert_eq!(c.normal_fill, rgba(HEX, 0.04));
    assert!(same(c.normal_border, rgba(HEX, OWN * 0.4)), "{c:?}");
}

// D76, A6: the key that reads a colour decides, whatever key a reference names: the same gradient
// fills at the fill alpha alone and borders the list at its own alpha times the list's.
#[test]
fn the_reading_key_decides_whether_an_alpha_is_replaced_or_multiplied() {
    let got = theme(
        Some(COLORS),
        Some(&edited(&[
            (
                "hyprland",
                "active-border",
                Some("\"rgba(33ccffee) rgba(00ff99ee) 45deg\""),
            ),
            (
                "controls",
                "normal-color",
                Some("\"hyprland.active-border\""),
            ),
            ("popups", "border", Some("\"hyprland.active-border\"")),
        ])),
    );
    assert_eq!(got.problems, Vec::<String>::new());
    let blue = [0x33, 0xcc, 0xff];
    assert_eq!(got.tokens.controls.normal_fill, rgba(blue, 0.04));
    assert!(
        same(got.tokens.popups.border, rgba(blue, 238.0 / 255.0 * 0.6)),
        "{:?}",
        got.tokens.popups.border
    );
}

// D76, A7: `transparent`, black at alpha 0, is black at the key's alpha where it is replaced, and
// stays invisible in a border.
#[test]
fn transparent_fills_black_at_the_key_s_alpha_and_draws_no_border() {
    let got = theme(
        Some(COLORS),
        Some(&edited(&[
            ("controls", "normal-color", Some("\"transparent\"")),
            ("image-picker", "selected-border", Some("\"transparent\"")),
            ("image-picker", "selected-border-alpha", Some("1.0")),
            ("popups", "border", Some("\"transparent\"")),
        ])),
    );
    assert_eq!(got.problems, Vec::<String>::new());
    let t = got.tokens;
    assert_eq!(t.controls.normal_fill, rgba([0, 0, 0], 0.04));
    assert_eq!(token(&t.root(), "ctl-normal-fill"), "rgba(0, 0, 0, 0.04)");
    assert_eq!(t.chosen.pick_selected, rgba([0, 0, 0], 1.0));
    assert_eq!(t.popups.border.alpha, 0.0);
}

// D76, A8 and A9: a colour with no alpha of its own draws as before, so the made-up whole theme
// gives the same `:root` (`ROOT`); a text colour still drops its own alpha.
#[test]
fn a_colour_without_an_alpha_of_its_own_and_a_text_draw_as_before() {
    for value in ["\"#123456\"", "\"rgba(18,52,86,1)\""] {
        let got = theme(
            Some(COLORS),
            Some(&edited(&[("controls", "normal-color", Some(value))])),
        );
        assert_eq!(got.problems, Vec::<String>::new(), "{value}");
        assert_eq!(got.tokens.controls.normal_fill, rgba(HEX, 0.04), "{value}");
    }
    assert_eq!(theme(Some(COLORS), Some(SHELL)).tokens.root(), ROOT);
    let got = theme(
        Some(COLORS),
        Some(&edited(&[("tooltip", "text", Some("\"#12345680\""))])),
    );
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.tooltip.fg, Rgb(HEX));
}

/// What reads an alpha from the tokens.
type TokenAlpha = fn(&Tokens) -> f64;

/// An alpha key D77's checks write: its section and key, what reads its alpha from the tokens,
/// and its fallback, as a number and as the problem line names it.
type AlphaKey = (&'static str, &'static str, TokenAlpha, f64, &'static str);

/// Three of the fifteen alpha keys, one of each reader: `[controls]`', `[tooltip]`'s, and
/// `[image-picker]`'s, whose fallbacks differ (Omarchy's 0.04, 1.0 and 0.28).
fn alpha_keys() -> [AlphaKey; 3] {
    [
        (
            "controls",
            "normal-fill-alpha",
            |t| t.controls.normal_fill.alpha,
            0.04,
            "Omarchy's 0.04",
        ),
        (
            "tooltip",
            "background-alpha",
            |t| t.tooltip.bg.alpha,
            1.0,
            "1.0",
        ),
        (
            "image-picker",
            "unselected-border-alpha",
            |t| t.chosen.pick_unselected.alpha,
            0.28,
            "0.28",
        ),
    ]
}

/// A key's name as its problem line gives it: `[controls]`' bare, another section's after it.
fn line_key(section: &str, key: &str) -> String {
    if section == "controls" {
        key.to_owned()
    } else {
        format!("{section}.{key}")
    }
}

// D77, B1 and B2: an alpha outside 0 to 1 is clamped to 1 or 0, with a line that shows the value
// as given, bare or quoted, in each reader.
#[test]
fn an_alpha_outside_0_to_1_is_clamped_and_named() {
    let fixed: [(&str, &str, &str, TokenAlpha, &str); 5] = [
        (
            "controls",
            "normal-fill-alpha",
            "1.5",
            |t| t.controls.normal_fill.alpha,
            "1",
        ),
        (
            "popups",
            "border-alpha",
            "2",
            |t| t.popups.border.alpha,
            "1",
        ),
        (
            "tooltip",
            "background-alpha",
            "\"1.5\"",
            |t| t.tooltip.bg.alpha,
            "1",
        ),
        (
            "controls",
            "normal-border-alpha",
            "-0.2",
            |t| t.controls.normal_border.alpha,
            "0",
        ),
        (
            "image-picker",
            "unselected-border-alpha",
            "-1",
            |t| t.chosen.pick_unselected.alpha,
            "0",
        ),
    ];
    for (section, key, value, get, to) in fixed {
        let got = theme(Some(COLORS), Some(&edited(&[(section, key, Some(value))])));
        assert_eq!(
            got.problems,
            [format!(
                "shell.toml: `{}` = {value} is outside 0 to 1; {to} is used",
                line_key(section, key)
            )]
        );
        let want = if to == "1" { 1.0 } else { 0.0 };
        assert_eq!(get(&got.tokens), want, "{section}.{key} = {value}");
    }
    // The table's other rows, in each reader.
    let rows = [
        ("1.5", 1.0),
        ("2", 1.0),
        ("\"1.5\"", 1.0),
        ("\"5.\"", 1.0),
        ("\"1e1\"", 1.0),
        ("\"0x2\"", 1.0),
        ("-0.2", 0.0),
        ("-1", 0.0),
        ("\"-0.2\"", 0.0),
        ("\"-1e-1\"", 0.0),
    ];
    for (value, want) in rows {
        for (section, key, get, _, _) in alpha_keys() {
            let got = theme(Some(COLORS), Some(&edited(&[(section, key, Some(value))])));
            assert_eq!(
                got.problems,
                [format!(
                    "shell.toml: `{}` = {value} is outside 0 to 1; {} is used",
                    line_key(section, key),
                    decimal(want)
                )]
            );
            assert_eq!(get(&got.tokens), want, "{section}.{key} = {value}");
        }
    }
}

// D77, B3: a quoted alpha is read as JavaScript's `Number` reads a text, with no line, in each
// reader; `"-0"` is 0, written `0`, never `-0`.
#[test]
fn a_quoted_alpha_is_read_as_a_number() {
    let rows = [
        ("0.4", 0.4),
        ("\"0.4\"", 0.4),
        ("\"0.5\"", 0.5),
        ("\" 0.5 \"", 0.5),
        ("'0.5'", 0.5),
        ("\"+0.5\"", 0.5),
        ("\".5\"", 0.5),
        ("\"5e-1\"", 0.5),
        ("\"5E-1\"", 0.5),
        ("\"1.\"", 1.0),
        ("\"1e0\"", 1.0),
        ("\"0x1\"", 1.0),
        ("\"0b1\"", 1.0),
        ("\"0o1\"", 1.0),
        ("\"   \"", 0.0),
        ("\"0X0\"", 0.0),
        ("\"-0\"", 0.0),
        ("\"0e5\"", 0.0),
    ];
    for (value, want) in rows {
        for (section, key, get, _, _) in alpha_keys() {
            let got = theme(Some(COLORS), Some(&edited(&[(section, key, Some(value))])));
            assert_eq!(
                got.problems,
                Vec::<String>::new(),
                "{section}.{key} = {value}"
            );
            assert_eq!(get(&got.tokens), want, "{section}.{key} = {value}");
            assert_root_written(&got.tokens.css(), value);
        }
    }
    let got = theme(
        Some(COLORS),
        Some(&edited(&[(
            "controls",
            "normal-fill-alpha",
            Some("\"-0\""),
        )])),
    );
    assert!(got.tokens.controls.normal_fill.alpha.is_sign_positive());
    assert_eq!(
        token(&got.tokens.root(), "ctl-normal-fill"),
        "rgba(228, 220, 203, 0)"
    );
}

// D77, B4: a value that is no number, or no finite one, is still refused, with the key's fallback
// and its line in each reader, and none of its text reaches the CSS. A bare `.5`, `+0.5` or `1e-1`
// is still no line, so the key is missing (D71's S15, in `numbers_and_lists_take_omarchy_s_shapes`).
#[test]
fn an_alpha_that_is_no_finite_number_is_refused() {
    let too_long = format!("1{}", "0".repeat(400));
    let refused = [
        "\"abc\"",
        "\"0.5.5\"",
        "\"1 2\"",
        "\"- 0.5\"",
        "\"-0x1\"",
        "\"+0x1\"",
        "\"0x\"",
        "\"1e\"",
        "\".\"",
        "\"+\"",
        "\"1_0\"",
        "\"0.5;} * { color: red\"",
        "\"Infinity\"",
        "\"-Infinity\"",
        "\"1e999\"",
        "\"NaN\"",
        "\"inf\"",
        "\"infinity\"",
        &too_long,
        "Infinity",
        "NaN",
        "accent",
        "0.5 0.5",
        "\"hyprland.active-border\"",
    ];
    for value in refused {
        for (section, key, get, fallback, used) in alpha_keys() {
            let got = theme(Some(COLORS), Some(&edited(&[(section, key, Some(value))])));
            let shown: String = value.chars().take(40).collect();
            assert_eq!(
                got.problems,
                [format!(
                    "shell.toml: `{}` = {shown} isn't accepted; {used} is used",
                    line_key(section, key)
                )]
            );
            assert_eq!(get(&got.tokens), fallback, "{section}.{key} = {value}");
            if value.starts_with('"') {
                assert_only_written_values(&got.tokens.css(), value);
            } else {
                assert_root_written(&got.tokens.css(), value);
            }
        }
    }
}

// D77: JavaScript's `Number`, as an alpha reads a quoted text: a `0x`, `0o` or `0b` integer is
// exact to 64 bits, and too big to be finite only from 2^1024 less 2^970, where the nearest
// number is Infinity (ECMA-262, the Number value for x).
#[test]
fn a_non_decimal_integer_is_finite_up_to_javascript_s_bound() {
    assert_eq!(js_number("0xff"), Some(255.0));
    assert_eq!(js_number("0o17"), Some(15.0));
    assert_eq!(js_number("0B101"), Some(5.0));
    assert_eq!(js_number("0x000001"), Some(1.0));
    assert_eq!(js_number("0x1fffffffffffff"), Some(9_007_199_254_740_991.0));
    // 2^53 + 1 is halfway between two numbers, and takes the even one, 2^53.
    assert_eq!(js_number("0x20000000000001"), Some(9_007_199_254_740_992.0));
    // 1024 bits whose first 54 are 53 ones and a 0: f64::MAX, finite. The first 54 all ones:
    // 2^1024 less 2^970, halfway to 2^1024, which is Infinity. 1025 bits: Infinity.
    let below = format!("0x{}8{}", "f".repeat(13), "0".repeat(242));
    assert_eq!(js_number(&below), Some(f64::MAX));
    let above = format!("0x{}c{}", "f".repeat(13), "0".repeat(242));
    assert_eq!(js_number(&above), None);
    assert_eq!(js_number(&format!("0x1{}", "0".repeat(256))), None);
    for no in ["0x", "0xg", "0o8", "0b2", "0x1.5", "-0x1", "0x٣"] {
        assert_eq!(js_number(no), None, "{no}");
    }
}

// D79 (design, 2026-12-15): a `shell.toml` that can't be read gives Omarchy's own defaults, as a
// missing one does, under one line that says why; a text is read as before.
#[test]
fn a_shell_toml_that_can_t_be_read_takes_omarchy_s_defaults_and_says_why() {
    let missing = theme(Some(COLORS), None);
    assert_eq!(
        missing.problems,
        ["shell.toml: missing; Omarchy's own defaults are used"]
    );
    let no_user = &Contents::Missing;
    let refused = theme_of(
        Some(COLORS),
        &Contents::Refused("not UTF-8".to_owned()),
        no_user,
    );
    assert_eq!(refused.tokens, missing.tokens);
    assert_eq!(
        refused.problems,
        ["shell.toml: can't be read (not UTF-8); Omarchy's own defaults are used"]
    );
    assert_eq!(
        theme_of(Some(COLORS), &Contents::Missing, no_user),
        theme(Some(COLORS), None)
    );
    assert_eq!(
        theme_of(Some(COLORS), &Contents::Text(SHELL.to_owned()), no_user),
        theme(Some(COLORS), Some(SHELL))
    );
}

// D78 (design, Answers decided on 2026-12-15): the user's own `shell.toml`, merged over the
// theme's as Omarchy's shell merges them (its `Color.qml`, `mergeShell`). Every value is made up.

/// The label of the user's file in a problem line.
const USER: &str = "~/.config/omarchy/shell.toml";

/// The theme from `COLORS`, the theme's `shell.toml` `shell` (`None`: missing) and the user's own
/// `user`.
fn with_user(shell: Option<&str>, user: &str) -> Theme {
    let shell = shell.map_or(Contents::Missing, |text| Contents::Text(text.to_owned()));
    theme_of(Some(COLORS), &shell, &Contents::Text(user.to_owned()))
}

// U1: a key the user gives takes the user's value in the theme key's place.
#[test]
fn a_user_s_key_takes_the_theme_s_place() {
    let got = with_user(Some(SHELL), "[controls]\nnormal-fill-alpha = 0.1\n");
    assert_eq!(got.problems, Vec::<String>::new());
    let mut want = theme(Some(COLORS), Some(SHELL)).tokens;
    want.controls.normal_fill.alpha = 0.1;
    assert_eq!(got.tokens, want);
}

// U2: a key only the user gives is read, and no line says it is missing.
#[test]
fn a_user_s_key_the_theme_lacks_is_read() {
    let shell = edited(&[("tooltip", "border-alpha", None)]);
    let alone = theme(Some(COLORS), Some(&shell));
    assert_eq!(
        alone.problems,
        ["shell.toml: `tooltip.border-alpha` is missing; 1.0 is used"]
    );
    let got = with_user(Some(&shell), "[tooltip]\nborder-alpha = 0.5\n");
    assert_eq!(got.problems, Vec::<String>::new());
    let mut want = alone.tokens;
    want.tooltip.border = alone.tokens.tooltip.border.times(0.5);
    assert_eq!(got.tokens, want);
}

// U3: a key the user doesn't give keeps the theme's value.
#[test]
fn a_theme_s_key_the_user_lacks_keeps_its_value() {
    let got = with_user(Some(SHELL), "[popups]\nbackground-alpha = 0.8\n");
    assert_eq!(got.problems, Vec::<String>::new());
    let mut want = theme(Some(COLORS), Some(SHELL)).tokens;
    want.popups.bg.alpha = 0.8;
    assert_eq!(got.tokens, want);
}

// U4: one user's key in each section the app reads, and in `[hyprland]` reached by a reference
// of the theme's, moves its own token and no other.
#[test]
fn each_section_takes_the_user_s_keys() {
    let shell = edited(&[("popups", "border", Some("\"hyprland.active-border\""))]);
    let alone = theme(Some(COLORS), Some(&shell));
    assert_eq!(alone.problems, Vec::<String>::new());
    type Change = fn(&mut Tokens);
    let cases: [(&str, Change); 6] = [
        ("[controls]\nhover-cursor-fill-alpha = 0.3\n", |t| {
            t.controls.hover_fill.alpha = 0.3;
        }),
        ("[style]\nselected-fill-alpha = 0.3\n", |t| {
            t.controls.selected_fill.alpha = 0.3;
        }),
        ("[tooltip]\ntext = \"#123456\"\n", |t| {
            t.tooltip.fg = Rgb(HEX)
        }),
        ("[popups]\nbackground = \"#123456\"\n", |t| {
            t.popups.bg.rgb = Rgb(HEX);
        }),
        ("[image-picker]\nselected-border = \"#123456\"\n", |t| {
            t.chosen.pick_selected.rgb = Rgb(HEX);
        }),
        ("[hyprland]\nactive-border = \"#123456\"\n", |t| {
            t.popups.border.rgb = Rgb(HEX);
        }),
    ];
    for (user, change) in cases {
        let got = with_user(Some(&shell), user);
        assert_eq!(got.problems, Vec::<String>::new(), "{user}");
        let mut want = alone.tokens;
        change(&mut want);
        assert_ne!(want, alone.tokens, "{user}: the case moves a token");
        assert_eq!(got.tokens, want, "{user}");
    }
}

// U5: a reference of either file reaches a key of either, and a loop across the two is refused,
// named under the label of the file its chain starts in.
#[test]
fn references_reach_across_the_two_files() {
    let palette = format!("{SHELL}\n[palette]\nedge = \"#123456\"\n");
    let got = with_user(Some(&palette), "[popups]\nborder = \"palette.edge\"\n");
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.popups.border, rgba(HEX, 0.6));

    let shell = edited(&[("popups", "border", Some("\"hyprland.active-border\""))]);
    let got = with_user(Some(&shell), "[hyprland]\nactive-border = \"#654321\"\n");
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.popups.border, rgba([0x65, 0x43, 0x21], 0.6));

    let looped = format!("{SHELL}\n[c]\nd = \"a.b\"\n");
    let got = with_user(
        Some(&looped),
        "[popups]\nborder = \"a.b\"\n\n[a]\nb = \"c.d\"\n",
    );
    assert_eq!(
        got.problems,
        [format!(
            "{USER}: `popups.border` = \"a.b\" isn't accepted: its references loop; the theme's \
             accent is used"
        )]
    );
    assert_eq!(got.tokens.popups.border, rgba([0xd9, 0xa3, 0x5b], 0.6));
}

// U6: `[controls]` and `[style]` are read over the merged keys: where both give a key, the one
// that comes later in the merged order wins, a user's key in the theme key's place.
#[test]
fn controls_and_style_are_read_across_the_two_files() {
    let got = with_user(Some(SHELL), "[style]\nnormal-fill-alpha = 0.1\n");
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.controls.normal_fill.alpha, 0.1);

    let shell = format!(
        "{}\n[style]\nnormal-color = \"#bbbbbb\"\n",
        edited(&[("controls", "normal-color", Some("\"#aaaaaa\""))])
    );
    let got = with_user(Some(&shell), "[controls]\nnormal-color = \"#cccccc\"\n");
    assert_eq!(got.problems, Vec::<String>::new());
    assert_eq!(got.tokens.controls.normal_fill.rgb, Rgb([0xbb; 3]));
}

// U7: `[font]`, which Omarchy writes in the user's file, and every other section the app doesn't
// read from the theme's file change nothing.
#[test]
fn the_user_s_font_and_spacing_change_nothing() {
    let shell = edited(&[("tooltip", "border-alpha", None)]);
    let alone = theme(Some(COLORS), Some(&shell));
    for user in [
        "[font]\nbase-size = 14\n",
        "[spacing]\nscale = 2.0\n",
        "[font]\nbase-size = 14\n\n[spacing]\nscale = 2.0\n",
    ] {
        assert_eq!(with_user(Some(&shell), user), alone, "{user}");
    }
}

// U8: a value of the user's file the app refuses still replaces the theme's, as Omarchy's merge
// checks no value: the key takes its fallback, named under the user's label; one clamped too.
#[test]
fn a_user_s_refused_value_is_named_under_its_own_label() {
    let shell = edited(&[("controls", "normal-color", Some("\"#123456\""))]);
    let got = with_user(Some(&shell), "[controls]\nnormal-color = \"banana\"\n");
    assert_eq!(
        got.problems,
        [format!(
            "{USER}: `normal-color` = \"banana\" isn't accepted; the theme's foreground is used"
        )]
    );
    assert_eq!(got.tokens.controls.normal_fill.rgb, Rgb([0xe4, 0xdc, 0xcb]));
    let got = with_user(Some(SHELL), "[controls]\nnormal-fill-alpha = 1.5\n");
    assert_eq!(
        got.problems,
        [format!(
            "{USER}: `normal-fill-alpha` = 1.5 is outside 0 to 1; 1 is used"
        )]
    );
    assert_eq!(got.tokens.controls.normal_fill.alpha, 1.0);
}

// U9: an empty user's file, or one of comments, merges nothing.
#[test]
fn an_empty_user_s_file_merges_nothing() {
    let shell = edited(&[("tooltip", "border-alpha", None)]);
    let alone = theme(Some(COLORS), Some(&shell));
    for user in ["", "\n\n", "# a comment\n  # another\n"] {
        assert_eq!(with_user(Some(&shell), user), alone, "{user:?}");
    }
}

// U10: a missing key or section is judged on the merged keys, under `shell.toml:`.
#[test]
fn missing_keys_and_sections_are_judged_on_the_merged_keys() {
    let shell = without_section(SHELL, "image-picker");
    let alone = theme(Some(COLORS), Some(&shell));
    assert_eq!(
        alone.problems,
        ["shell.toml: no [image-picker]; its fallbacks are used"]
    );
    let got = with_user(
        Some(&shell),
        "[image-picker]\nselected-border = \"#123456\"\n",
    );
    assert_eq!(
        got.problems,
        [
            "shell.toml: `image-picker.selected-border-alpha` is missing; 1.0 is used",
            "shell.toml: `image-picker.unselected-border` is missing; the theme's foreground is \
             used",
            "shell.toml: `image-picker.unselected-border-alpha` is missing; 0.28 is used",
        ]
    );
    assert_eq!(got.tokens.chosen.pick_selected, rgba(HEX, 1.0));
}

// U11: without the theme's `shell.toml`, missing or refused, its one line stands for every key
// and section; the user's values apply over Omarchy's defaults, a refused or clamped one named.
#[test]
fn without_the_theme_s_file_the_user_s_values_apply_over_omarchy_s_defaults() {
    let user = "[controls]\nnormal-fill-alpha = 0.1\n";
    let mut want = theme(Some(COLORS), None).tokens;
    want.controls.normal_fill.alpha = 0.1;
    let got = with_user(None, user);
    assert_eq!(
        got.problems,
        ["shell.toml: missing; Omarchy's own defaults are used"]
    );
    assert_eq!(got.tokens, want);
    let refused = Contents::Refused("not UTF-8".to_owned());
    let got = theme_of(Some(COLORS), &refused, &Contents::Text(user.to_owned()));
    assert_eq!(
        got.problems,
        ["shell.toml: can't be read (not UTF-8); Omarchy's own defaults are used"]
    );
    assert_eq!(got.tokens, want);
    let got = with_user(
        None,
        "[controls]\nnormal-fill-alpha = 1.5\nnormal-color = 7\n",
    );
    assert_eq!(
        got.problems,
        [
            "shell.toml: missing; Omarchy's own defaults are used".to_owned(),
            format!("{USER}: `normal-color` = 7 isn't accepted; the theme's foreground is used"),
            format!("{USER}: `normal-fill-alpha` = 1.5 is outside 0 to 1; 1 is used"),
        ]
    );
}

// D79 for the user's file, at `theme_of`: one that can't be read merges nothing, under its own
// line; a missing one merges nothing, with no line.
#[test]
fn a_user_s_file_that_can_t_be_read_merges_nothing() {
    let alone = theme(Some(COLORS), Some(SHELL));
    let shell = Contents::Text(SHELL.to_owned());
    let got = theme_of(
        Some(COLORS),
        &shell,
        &Contents::Refused("not a plain file".to_owned()),
    );
    assert_eq!(
        got.problems,
        [format!(
            "{USER}: can't be read (not a plain file); it isn't used"
        )]
    );
    assert_eq!(got.tokens, alone.tokens);
    assert_eq!(theme_of(Some(COLORS), &shell, &Contents::Missing), alone);
}

proptest! {
    // B7 and D78: any text in the theme's file and the user's reads without a panic; every
    // problem line has one of the known forms, the user's under its own label; and the `:root`
    // holds only numbers.
    #[test]
    fn any_text_in_both_files_reads_and_names_its_problems_in_the_known_forms(
        lines in prop::collection::vec(shell_line(), 0..30),
        user_lines in prop::collection::vec(shell_line(), 0..30),
    ) {
        let text = lines.join("\n");
        let user = user_lines.join("\n");
        let got = theme_of(
            Some(COLORS),
            &Contents::Text(text.clone()),
            &Contents::Text(user.clone()),
        );
        for line in &got.problems {
            prop_assert!(known_form(line), "{line:?}");
        }
        assert_root_written(&got.tokens.css(), &format!("{text}\n{user}"));
    }
}
