//! The theme in the window, in a headless weston (Phase 10 plan, Task 7; layer 3): a sample
//! Omarchy theme's colours where the design puts them; a theme switch done as Omarchy does it,
//! taken within 1 s with the page and scroll position kept and the reload logged; no Omarchy
//! folder, the default dark theme, then a light theme with a key missing appearing later; and
//! the window opaque throughout. Since the design's D78 (2026-12-15), the user's own
//! `shell.toml` too: created, edited in place and by a rename, and removed, each taken within
//! 1 s; a change to `[font]` alone reloading nothing; kept over a theme switch; never read while
//! OpenDeepCool's own theme is chosen, and read at once, before any frame, when the system's
//! theme is followed again; its folder created later; and a link to a file elsewhere. Made-up
//! colours and folders only. On a 900 × 600 output, so the Display page scrolls. Through
//! `common::run_at`; behind the `weston-tests` feature.

mod common;

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use odc_app::theme::{Rgb, Tokens};
use odc_app::ui::omarchy::{LiveTheme, QUIET, theme_dir};
use odc_app::ui::window::Window;
use odc_app::ui::{Request, preview};
use odc_protocol::Frame;

use common::{Check, Log, Renderer, base, close, dots_of, near, run_for, run_until};

fn main() -> ExitCode {
    common::run_at(&CHECKS, (900, 600))
}

const CHECKS: [(&str, Check); 8] = [
    (
        "a_sample_omarchy_theme_s_colours_where_the_design_puts_them",
        sample,
    ),
    (
        "an_omarchy_switch_is_taken_within_1_s_keeping_page_and_scroll",
        switch,
    ),
    (
        "no_omarchy_folder_then_a_light_theme_missing_a_key",
        no_folder,
    ),
    (
        "the_user_s_shell_toml_created_edited_and_removed_within_1_s",
        user_file,
    ),
    ("a_theme_switch_keeps_the_user_s_keys", user_over_a_switch),
    (
        "the_user_s_file_is_read_only_while_the_system_s_theme_is_followed",
        user_followed,
    ),
    (
        "the_user_s_folder_created_later_is_found",
        user_folder_later,
    ),
    ("a_linked_user_s_file_is_followed", user_link),
];

/// A made-up dark theme: the mockups' sample colours.
const DARK: &str = r##"
mode = "dark"
accent = "#d9a35b"
selection = "#4a4235"
muted = "#9c9585"
background = "#1f2120"
lighter_background = "#2a2c2a"
foreground = "#e4dccb"
red = "#e07a6e"
yellow = "#d9b45b"
green = "#98bf7c"
"##;

/// A made-up light theme.
const LIGHT: &str = r##"
mode = "light"
accent = "#8a4b16"
selection = "#e6d6bf"
muted = "#6b6255"
background = "#f4efe6"
lighter_background = "#fffaf2"
foreground = "#2b2620"
red = "#a3302a"
yellow = "#7a5a00"
green = "#2f6b2a"
"##;

const SHELL: &str = r##"
[controls]
normal-color        = "#808080"
normal-fill-alpha   = 0.04
normal-border       = "#808080"
normal-border-width = 1
normal-border-alpha = 0.4
hover-cursor-color        = "#808080"
hover-cursor-fill-alpha   = 0.08
hover-cursor-border       = "#808080"
hover-cursor-border-width = 1
hover-cursor-border-alpha = 0.25
focus-color        = "#808080"
focus-fill-alpha   = 0.08
focus-border       = "#808080"
focus-border-width = 1
focus-border-alpha = 0.25
selected-color        = "#808080"
selected-fill-alpha   = 0.18
selected-border       = "#808080"
selected-border-width = 0
selected-border-alpha = 1.0
pressed-fill-alpha   = 0.22

[hyprland]
active-border            = "#808080"
active-border-foreground = "#808080"

[tooltip]
background       = "#808080"
background-alpha = 0.97
text             = "#808080"
border           = "hyprland.active-border-foreground"
border-alpha     = 1.0

[popups]
background       = "#808080"
background-alpha = 1.0
text             = "#808080"
border           = "hyprland.active-border"
border-alpha     = 1.0

[image-picker]
text                    = "#808080"
selected-border         = "#808080"
selected-border-alpha   = 1.0
unselected-border       = "#808080"
unselected-border-alpha = 0.28
"##;

fn rgb(hex: &str) -> Rgb {
    let byte = |i: usize| u8::from_str_radix(&hex[1 + 2 * i..3 + 2 * i], 16).expect("hex");
    Rgb([byte(0), byte(1), byte(2)])
}

/// A clean state folder for a check.
fn state(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("theme")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("a folder");
    dir.join("omarchy")
}

/// Writes a theme folder at `dir`.
fn write_theme(dir: &Path, colors: &str) {
    fs::create_dir_all(dir).expect("the theme folder");
    fs::write(dir.join("colors.toml"), colors).expect("colors.toml");
    fs::write(dir.join("shell.toml"), SHELL).expect("shell.toml");
}

/// A window following the theme in `state`, and what the theme logged, with no user's folder.
fn themed(app: &gtk::Application, state: &Path) -> (Window, LiveTheme, Log<String>) {
    themed_with(app, state, None)
}

/// A window following the theme in `state` and the user's folder `config`, both handed to the
/// theme as the app hands them, and what the theme logged.
fn themed_with(
    app: &gtk::Application,
    state: &Path,
    config: Option<&Path>,
) -> (Window, LiveTheme, Log<String>) {
    let logged: Log<String> = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&logged);
    let log = move |line: &str| sink.borrow_mut().push(line.to_owned());
    let omarchy = LiveTheme::first(Some(state), config, &log).map(|theme| theme.tokens);
    let window = Window::new(
        app,
        |_: Request| {},
        PathBuf::from("/nonexistent/pci.ids"),
        &omarchy.unwrap_or_else(|| Tokens::default_theme(true)),
    );
    window.omarchy_theme(omarchy);
    window.announce_with(|_| {});
    let live = LiveTheme::follow(
        &window,
        Some(state.to_path_buf()),
        config.map(Path::to_path_buf),
        omarchy,
        log,
    )
    .expect("a state folder");
    window.widget().present();
    run_until("the window maps", || {
        window.preview().widget().is_mapped() && window.preview().widget().width() > 0
    });
    let mut state = base();
    state.mode = Some(9);
    window.state(state);
    let mut frame = Frame::blank();
    frame.set(1, 1, true);
    window.frame(frame);
    run_for(Duration::from_millis(200));
    (window, live, logged)
}

/// The colour at `(x, y)` of `widget` as GTK last drew it.
fn pixel(renderer: &Renderer, widget: &impl IsA<gtk::Widget>, x: i32, y: i32) -> [u8; 3] {
    let widget = widget.as_ref();
    let paintable = gtk::WidgetPaintable::new(Some(widget));
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(
        &snapshot,
        f64::from(widget.width()),
        f64::from(widget.height()),
    );
    let node = snapshot.to_node().expect("the widget draws");
    let texture = renderer.0.render_texture(&node, None);
    let mut downloader = gtk::gdk::TextureDownloader::new(&texture);
    downloader.set_format(gtk::gdk::MemoryFormat::R8g8b8a8);
    let (bytes, stride) = downloader.download_bytes();
    let at = y as usize * stride + x as usize * 4;
    [bytes[at], bytes[at + 1], bytes[at + 2]]
}

/// The window's background, the selected tile's border and the lit preview dot are `tokens`'.
fn check_colours(window: &Window, tokens: &Tokens, what: &str) {
    let renderer = Renderer::new();
    let w = window.widget();
    // Inside the 12 px rounded corner the own theme gives the window (Task 51), so 20 px in.
    let corner = pixel(&renderer, w, 20, w.height() - 20);
    assert!(
        near(corner, tokens.bg),
        "{what}: the background is {corner:?}"
    );
    let tile = &window.display_page().tiles()[8];
    let border = pixel(&renderer, &tile.child, 0, tile.child.height() / 2);
    // The theme's own chosen colour: the accent in OpenDeepCool's own theme, an Omarchy theme's
    // [image-picker] selected border (design, D67). A rounded border is an antialiased path: a
    // few levels off on its straight edge too.
    let off = border
        .iter()
        .zip(tokens.chosen.pick_selected.rgb.0)
        .map(|(g, w)| (i16::from(*g) - i16::from(w)).abs())
        .max()
        .unwrap_or(0);
    assert!(off <= 6, "{what}: the selected tile's border is {border:?}");
    let [r, g, b, _] = dots_of(&renderer.0, window.preview().widget(), preview::PITCH)[0];
    assert!(
        near([r, g, b], tokens.fg),
        "{what}: the lit dot is {r},{g},{b}"
    );
    assert_eq!(w.opacity(), 1.0, "{what}: the window is opaque");
}

// The sample theme's background, card surface, accent and foreground where the design puts
// them, and GTK's dark scheme.
fn sample(app: &gtk::Application) {
    let state = state("sample");
    write_theme(&theme_dir(&state), DARK);
    let (window, live, logged) = themed(app, &state);
    assert_eq!(*logged.borrow(), ["theme: the Omarchy theme"]);
    let tokens = live.tokens().expect("an Omarchy theme");
    assert_eq!(
        (tokens.bg, tokens.surface, tokens.fg, tokens.accent),
        (
            rgb("#1f2120"),
            rgb("#2a2c2a"),
            rgb("#e4dccb"),
            rgb("#d9a35b")
        )
    );
    check_colours(&window, &tokens, "the sample theme");
    assert!(window.prefers_dark());
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(200));
    let card = window.names().find("Display settings").expect("a card");
    let renderer = Renderer::new();
    let surface = pixel(&renderer, &card, 10, 10);
    assert!(near(surface, tokens.surface), "the card is {surface:?}");
    drop(renderer);
    close(window);
}

// Omarchy's switch: the new theme staged in `current/next-theme`, the old folder removed and the
// staged one moved in. The window takes it within 1 s, on the same page at the same scroll.
fn switch(app: &gtk::Application) {
    let state = state("switch");
    write_theme(&theme_dir(&state), DARK);
    let (window, live, logged) = themed(app, &state);
    // The page is its bar over the scrolled tiles.
    let scroller = window
        .display_page()
        .widget()
        .last_child()
        .and_then(|w| w.downcast::<gtk::ScrolledWindow>().ok())
        .expect("the page scrolls");
    let adjustment = scroller.vadjustment();
    assert!(
        adjustment.upper() - adjustment.page_size() > 60.0,
        "the page is taller than the window"
    );
    adjustment.set_value(60.0);
    run_for(Duration::from_millis(100));
    let next = state.join("current").join("next-theme");
    write_theme(&next, LIGHT);
    fs::remove_dir_all(theme_dir(&state)).expect("the old theme removed");
    fs::rename(&next, theme_dir(&state)).expect("the new one moved in");
    let started = std::time::Instant::now();
    run_until("the reload", || {
        logged
            .borrow()
            .iter()
            .any(|l| l == "theme: reloaded, the Omarchy theme")
    });
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "taken in {:?}",
        started.elapsed()
    );
    run_for(Duration::from_millis(200));
    let tokens = live.tokens().expect("an Omarchy theme");
    assert_eq!((tokens.bg, tokens.accent), (rgb("#f4efe6"), rgb("#8a4b16")));
    check_colours(&window, &tokens, "after the switch");
    assert!(!window.prefers_dark(), "GTK's light scheme");
    assert_eq!(window.screen().1, "display", "the same page");
    assert_eq!(adjustment.value(), 60.0, "the same scroll position");
    close(window);
}

// No Omarchy folder: the default dark theme. A light theme missing its accent appearing later is
// found, the light default's accent fills it, and both are logged.
fn no_folder(app: &gtk::Application) {
    let state = state("none");
    let (window, live, logged) = themed(app, &state);
    assert_eq!(*logged.borrow(), ["theme: no Omarchy theme"]);
    assert_eq!(live.tokens(), None, "no Omarchy theme");
    check_colours(&window, &Tokens::default_theme(true), "the default theme");
    let without_accent: String = LIGHT
        .lines()
        .filter(|l| !l.starts_with("accent"))
        .map(|l| format!("{l}\n"))
        .collect();
    write_theme(&theme_dir(&state), &without_accent);
    run_until("the theme appearing", || {
        logged
            .borrow()
            .iter()
            .any(|l| l == "theme: reloaded, the Omarchy theme")
    });
    assert!(
        logged
            .borrow()
            .iter()
            .any(|l| l
                == "theme: colors.toml: `accent` is missing; the default theme's value is used")
    );
    let tokens = live.tokens().expect("an Omarchy theme");
    assert_eq!(tokens.accent, Tokens::default_theme(false).accent);
    assert_eq!(tokens.bg, rgb("#f4efe6"));
    run_for(Duration::from_millis(200));
    check_colours(&window, &tokens, "the light theme");
    assert!(!window.prefers_dark());
    close(window);
}

// D78 (design, 2026-12-15): the user's own `shell.toml`, beside the made-up state folder. Each
// change is seen through the selected tile's border, the theme's chosen frame (D67).

/// A made-up user's `shell.toml` that gives the chosen frame `colour`.
fn user_shell(colour: &str) -> String {
    format!("[image-picker]\nselected-border = \"{colour}\"\n")
}

/// The chosen frame of the theme the window was given last.
fn picked(live: &LiveTheme) -> Option<Rgb> {
    live.tokens().map(|tokens| tokens.chosen.pick_selected.rgb)
}

/// Waits until the window was given the chosen frame `want`, within 1 s of `started`.
fn taken(live: &LiveTheme, started: Instant, want: &str, what: &str) {
    run_until(what, || picked(live) == Some(rgb(want)));
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "{what}: taken in {:?}",
        started.elapsed()
    );
}

/// How many times the theme was reloaded.
fn reloads(logged: &Log<String>) -> usize {
    logged
        .borrow()
        .iter()
        .filter(|line| *line == "theme: reloaded, the Omarchy theme")
        .count()
}

/// The selected tile's border and the window's colours are those the window was given last.
fn shows(window: &Window, live: &LiveTheme, what: &str) {
    run_for(Duration::from_millis(200));
    check_colours(window, &live.tokens().expect("an Omarchy theme"), what);
}

// W1, W2, W3 and W5: the user's file created, edited in place (truncated and written again, as
// Omarchy's own text size command writes it) and by a rename into place (as an editor saves),
// and removed, each taken within 1 s with the page and scroll position kept; a change to
// `[font]` alone reloads nothing.
fn user_file(app: &gtk::Application) {
    let state = state("user-file");
    write_theme(&theme_dir(&state), DARK);
    let config = state.with_file_name("config");
    fs::create_dir_all(&config).expect("the user's folder");
    let (window, live, logged) = themed_with(app, &state, Some(&config));
    assert_eq!(*logged.borrow(), ["theme: the Omarchy theme"]);
    assert_eq!(picked(&live), Some(rgb("#808080")));
    let scroller = window
        .display_page()
        .widget()
        .last_child()
        .and_then(|w| w.downcast::<gtk::ScrolledWindow>().ok())
        .expect("the page scrolls");
    let adjustment = scroller.vadjustment();
    adjustment.set_value(60.0);
    run_for(Duration::from_millis(100));
    let file = config.join("shell.toml");

    let started = Instant::now();
    fs::write(&file, user_shell("#123456")).expect("created");
    taken(&live, started, "#123456", "the file created");
    shows(&window, &live, "the file created");
    assert_eq!(window.screen().1, "display", "the same page");
    assert_eq!(adjustment.value(), 60.0, "the same scroll position");

    let started = Instant::now();
    fs::write(&file, user_shell("#654321")).expect("written in place");
    taken(&live, started, "#654321", "the file written in place");
    shows(&window, &live, "the file written in place");

    let started = Instant::now();
    let new = config.join("shell.toml.new");
    fs::write(&new, user_shell("#123456")).expect("a new file");
    fs::rename(&new, &file).expect("moved into place");
    taken(&live, started, "#123456", "the file moved into place");
    shows(&window, &live, "the file moved into place");

    run_for(QUIET * 2);
    let before = reloads(&logged);
    let tokens = live.tokens();
    let font = format!("{}\n[font]\nbase-size = 14\n", user_shell("#123456"));
    fs::write(&file, font).expect("[font] added");
    run_for(QUIET * 4);
    assert_eq!(reloads(&logged), before, "[font] alone reloads nothing");
    assert_eq!(live.tokens(), tokens);
    shows(&window, &live, "after [font]");

    let started = Instant::now();
    fs::remove_file(&file).expect("removed");
    taken(&live, started, "#808080", "the file removed");
    shows(&window, &live, "the file removed");
    assert_eq!(adjustment.value(), 60.0, "the same scroll position");
    close(window);
}

// W4: Omarchy's theme switch keeps the user's keys over the new theme.
fn user_over_a_switch(app: &gtk::Application) {
    let state = state("user-switch");
    write_theme(&theme_dir(&state), DARK);
    let config = state.with_file_name("config");
    fs::create_dir_all(&config).expect("the user's folder");
    fs::write(config.join("shell.toml"), user_shell("#123456")).expect("the user's file");
    let (window, live, _) = themed_with(app, &state, Some(&config));
    assert_eq!(picked(&live), Some(rgb("#123456")), "read at the start");
    let next = state.join("current").join("next-theme");
    write_theme(&next, LIGHT);
    fs::remove_dir_all(theme_dir(&state)).expect("the old theme removed");
    fs::rename(&next, theme_dir(&state)).expect("the new one moved in");
    run_until("the new theme", || {
        live.tokens().is_some_and(|t| t.bg == rgb("#f4efe6"))
    });
    assert_eq!(picked(&live), Some(rgb("#123456")), "the user's key kept");
    shows(&window, &live, "the user's key over the new theme");
    close(window);
}

// W6: while OpenDeepCool's own theme is chosen, the user's file written meanwhile is never read,
// a reload of the theme's own files included; when the system's theme is followed again, it is
// read at once, and the window holds the theme with the user's key before any frame is drawn.
fn user_followed(app: &gtk::Application) {
    let state = state("user-followed");
    write_theme(&theme_dir(&state), DARK);
    let config = state.with_file_name("config");
    fs::create_dir_all(&config).expect("the user's folder");
    let (window, live, logged) = themed_with(app, &state, Some(&config));
    let theme = live.tokens();
    let mut own = base();
    own.mode = Some(9);
    own.use_system_theme = Some(false);
    window.state(own);
    run_for(Duration::from_millis(200));
    assert_ne!(window.shown_tokens(), theme, "OpenDeepCool's own theme");
    let before = reloads(&logged);
    fs::write(config.join("shell.toml"), user_shell("#123456")).expect("the user's file");
    run_for(QUIET * 4);
    assert_eq!(reloads(&logged), before, "its folder isn't watched");
    // A change to the theme's own files is read again, without the user's file.
    fs::write(theme_dir(&state).join("shell.toml"), SHELL).expect("rewritten");
    run_for(QUIET * 4);
    assert_eq!(live.tokens(), theme, "the user's file isn't read");

    let mut followed = base();
    followed.mode = Some(9);
    followed.use_system_theme = Some(true);
    window.state(followed);
    // At once, before the main loop runs and so before any frame.
    let shown = window.shown_tokens().expect("a theme");
    assert_eq!(shown.chosen.pick_selected.rgb, rgb("#123456"));
    assert_eq!(Some(shown), live.tokens());
    assert_eq!(reloads(&logged), before + 1);
    shows(&window, &live, "the system's theme followed again");
    close(window);
}

// W7: the user's folder missing at the start, then created with the file: found within 1 s.
fn user_folder_later(app: &gtk::Application) {
    let state = state("user-later");
    write_theme(&theme_dir(&state), DARK);
    let config = state.with_file_name("home").join(".config").join("omarchy");
    let (window, live, _) = themed_with(app, &state, Some(&config));
    assert_eq!(picked(&live), Some(rgb("#808080")));
    let started = Instant::now();
    fs::create_dir_all(&config).expect("the user's folder");
    fs::write(config.join("shell.toml"), user_shell("#123456")).expect("the user's file");
    taken(
        &live,
        started,
        "#123456",
        "the folder created with the file",
    );
    shows(&window, &live, "the folder created with the file");
    close(window);
}

// W8: the user's `shell.toml` a link to a file in another folder: an edit of that file is
// taken within 1 s.
fn user_link(app: &gtk::Application) {
    let state = state("user-link");
    write_theme(&theme_dir(&state), DARK);
    let config = state.with_file_name("config");
    fs::create_dir_all(&config).expect("the user's folder");
    let dotfiles = state.with_file_name("dotfiles");
    fs::create_dir_all(&dotfiles).expect("another folder");
    fs::write(dotfiles.join("shell.toml"), user_shell("#123456")).expect("the linked file");
    std::os::unix::fs::symlink(dotfiles.join("shell.toml"), config.join("shell.toml"))
        .expect("a link");
    let (window, live, _) = themed_with(app, &state, Some(&config));
    assert_eq!(picked(&live), Some(rgb("#123456")), "read through the link");
    let started = Instant::now();
    fs::write(dotfiles.join("shell.toml"), user_shell("#654321")).expect("edited");
    taken(&live, started, "#654321", "the linked file edited");
    shows(&window, &live, "the linked file edited");
    close(window);
}
