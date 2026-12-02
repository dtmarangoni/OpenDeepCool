//! The layer 3 tests' harness (Phase 10 plan, Tasks 4–7). GTK runs on the main thread, so each
//! test has a harness of its own: it starts weston, then runs itself again inside it, with an
//! environment that reaches nothing of the user's session (decisions log D52): weston's socket,
//! the Cairo renderer, GTK's test accessibility backend (or its AT-SPI backend on a private
//! accessibility bus, [`run_with_accessibility`]), no session bus, and settings and
//! configuration of its own. And the helpers the checks share: the main loop, a window shown
//! against a fake client, a made-up state, and the dots a drawing shows.

#![allow(dead_code, reason = "each test program uses only some of the helpers")]

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::rc::Rc;
use std::thread;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{gdk, gio, glib, gsk};
use odc_app::theme::{Rgb, Tokens};
use odc_app::ui::Request;
use odc_app::ui::dots;
use odc_app::ui::window::Window;
use odc_ipc::{CoolerState, FallStop, State, TemperatureUnit};
use odc_protocol::Frame;
use odc_testkit::weston::Weston;

pub const IN_WESTON: &str = "--in-weston";

/// Runs `checks` in a headless weston: the test's `main`.
pub fn run(checks: &[(&str, Check)]) -> ExitCode {
    run_at(checks, odc_testkit::weston::SIZE)
}

/// The same, on an output of `size` px.
pub fn run_at(checks: &[(&str, Check)], size: (u32, u32)) -> ExitCode {
    run_with(checks, size, None, false)
}

/// The same, with GTK's AT-SPI backend in place of its test backend, as a desktop session has
/// it (code review CRV-11): a private accessibility bus with at-spi2-core's registry on it, as
/// the end-to-end run gives the real app, whose address the checks read in
/// `AT_SPI_BUS_ADDRESS`. Nothing reaches the user's own accessibility bus.
pub fn run_with_accessibility(checks: &[(&str, Check)]) -> ExitCode {
    run_with(checks, odc_testkit::weston::SIZE, None, true)
}

/// The same, with the XDG desktop portal's fake on a private session bus, preferring `scheme`
/// (0 no preference, 1 dark, 2 light), as GDK needs it to fill the system's preference
/// (Phase 11a Task 1): the bus lists the portal's name and the fake owns it before GTK starts.
/// The checks change the preference live with [`flip_portal`]. Without a scheme there is no
/// session bus, and GTK's preference reads `Unsupported`.
pub fn run_with_portal(
    checks: &[(&str, Check)],
    size: (u32, u32),
    scheme: Option<u32>,
) -> ExitCode {
    run_with(checks, size, scheme, false)
}

/// Changes the fake portal's preference from a check, so GTK's property changes live.
pub fn flip_portal(scheme: u32) {
    let address = std::env::var("DBUS_SESSION_BUS_ADDRESS").expect("a portal bus");
    odc_testkit::portal::set_over(&address, scheme).expect("the portal answers");
}

fn run_with(
    checks: &[(&str, Check)],
    size: (u32, u32),
    portal: Option<u32>,
    accessibility: bool,
) -> ExitCode {
    if std::env::args().any(|a| a == IN_WESTON) {
        return in_weston(checks);
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(env!("CARGO_CRATE_NAME"));
    let weston = Weston::headless_at(&dir.join("weston"), size).expect("weston starts");
    // The portal's bus and fake live in this process, until the checks end.
    let portal = portal.map(|scheme| {
        let bus = odc_testkit::bus::PrivateBus::start_with_portal(&dir.join("portal-bus"))
            .expect("a bus that lists the portal");
        let fake =
            odc_testkit::portal::FakePortal::start(bus.address(), scheme).expect("the portal");
        (bus, fake)
    });
    let own = |name: &str| {
        let path = dir.join(name);
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&path)
            .expect("a folder of the test's own");
        path
    };
    let runtime = own("runtime");
    // The accessibility bus and its registry live in this process, until the checks end.
    let a11y = accessibility.then(|| {
        odc_testkit::bus::PrivateBus::accessibility(&dir.join("a11y"), &runtime)
            .expect("an accessibility bus with the registry")
    });
    let mut child = Command::new(std::env::current_exe().expect("this test"));
    match &a11y {
        // No `GTK_A11Y`, as in a desktop session: GTK takes AT-SPI, at the bus named here.
        Some(bus) => child
            .env_remove("GTK_A11Y")
            .env("AT_SPI_BUS_ADDRESS", bus.address()),
        None => child
            .env("GTK_A11Y", "test")
            .env_remove("AT_SPI_BUS_ADDRESS"),
    };
    let status = child
        .arg(IN_WESTON)
        .args(std::env::args().skip(1))
        .env("WAYLAND_DISPLAY", weston.display())
        .env("GDK_BACKEND", "wayland")
        .env("GSK_RENDERER", "cairo")
        .env("GSETTINGS_BACKEND", "memory")
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("XDG_CONFIG_HOME", own("config"))
        .env("XDG_CACHE_HOME", own("cache"))
        .env("XDG_STATE_HOME", own("state"))
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .envs(
            portal
                .iter()
                .map(|(bus, _)| ("DBUS_SESSION_BUS_ADDRESS", bus.address().to_owned())),
        )
        .env_remove("GTK_THEME")
        .env_remove("GTK_MODULES")
        .env_remove("GDK_SCALE")
        .env_remove("GDK_DPI_SCALE")
        .status()
        .expect("the checks start");
    if status.success() {
        ExitCode::SUCCESS
    } else {
        eprintln!("the checks ended: {status}");
        ExitCode::FAILURE
    }
}

pub type Check = fn(&gtk::Application);

fn in_weston(checks: &[(&str, Check)]) -> ExitCode {
    gtk::init().expect("GTK starts in weston");
    let app = gtk::Application::builder()
        .application_id("io.github.dtmarangoni.OpenDeepCool.Tests")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(None::<&gio::Cancellable>)
        .expect("the test application registers");
    let filter: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .collect();
    let mut ran = 0;
    for &(name, check) in checks {
        if !filter.is_empty() && !filter.iter().any(|f| name.contains(f.as_str())) {
            continue;
        }
        let start = Instant::now();
        print!("test {name} ... ");
        let _ = std::io::Write::flush(&mut std::io::stdout());
        check(&app);
        println!("ok ({:.1} s)", start.elapsed().as_secs_f64());
        ran += 1;
    }
    println!("\ntest result: ok. {ran} passed; 0 failed");
    ExitCode::SUCCESS
}

/// Runs GTK's main loop for `duration`.
pub fn run_for(duration: Duration) {
    let context = glib::MainContext::default();
    let until = Instant::now() + duration;
    while Instant::now() < until {
        while context.pending() {
            context.iteration(false);
        }
        thread::sleep(Duration::from_millis(2));
    }
}

/// Runs GTK's main loop until `done`, at most 5 s.
pub fn run_until(what: &str, done: impl Fn() -> bool) {
    let context = glib::MainContext::default();
    let until = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < until, "{what}: not within 5 s");
        while context.pending() {
            context.iteration(false);
        }
        thread::sleep(Duration::from_millis(2));
    }
}

pub type Log<T> = Rc<RefCell<Vec<T>>>;

/// A window shown in weston, and what it asked.
pub fn shown(app: &gtk::Application) -> (Window, Log<Request>) {
    shown_saying(app).0
}

/// The same, and what it announced: GTK's test accessibility backend has no announcements
/// (decisions log D49), so they're recorded here.
pub fn shown_saying(app: &gtk::Application) -> ((Window, Log<Request>), Log<String>) {
    shown_naming(app, PathBuf::from("/nonexistent/pci.ids"))
}

/// The same, the GPUs named from the PCI ID list at `pci_ids`.
pub fn shown_naming(
    app: &gtk::Application,
    pci_ids: PathBuf,
) -> ((Window, Log<Request>), Log<String>) {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&asked);
    let window = Window::new(
        app,
        move |request| log.borrow_mut().push(request),
        pci_ids,
        &Tokens::default_theme(true),
    );
    let said = Rc::new(RefCell::new(Vec::new()));
    let say = Rc::clone(&said);
    window.announce_with(move |text| say.borrow_mut().push(text.to_owned()));
    window.widget().present();
    run_until("the window maps", || {
        window.preview().widget().is_mapped() && window.preview().widget().width() > 0
    });
    ((window, asked), said)
}

pub fn close(window: Window) {
    window.widget().destroy();
    run_for(Duration::from_millis(20));
}

/// The text of every label under `widget`.
pub fn label_texts(widget: &gtk::Widget, out: &mut Vec<String>) {
    if let Some(label) = widget.downcast_ref::<gtk::Label>() {
        out.push(label.text().to_string());
    }
    let mut child = widget.first_child();
    while let Some(next) = child {
        label_texts(&next, out);
        child = next.next_sibling();
    }
}

/// The design's sample values as the service's `Readings` would give them.
/// The sample readings without the GPU's load and temperature, and the modes that leaves
/// unavailable, each with the service's reason (design, D64, S-1).
pub fn gpu_gone() -> (HashMap<String, (i64, u64)>, HashMap<u32, String>) {
    let mut readings = sample_readings();
    readings.remove("Gpu usage");
    readings.remove("Gpu temperature");
    let reasons = [
        (2, "Gpu usage"),
        (4, "Gpu usage"),
        (6, "Gpu usage"),
        (21, "Gpu usage"),
        (8, "Gpu temperature"),
        (9, "Gpu temperature"),
        (19, "Gpu temperature"),
    ]
    .into_iter()
    .map(|(m, metric)| (m, format!("{metric}: no device found")))
    .collect();
    (readings, reasons)
}

/// Puts `state` in S-1's state (design, D64, S-1 and S-11): [`gpu_gone`]'s readings, the modes
/// they leave unavailable listed with their reasons, every other mode available, mode 9 saved.
pub fn gpu_gone_in(state: &mut State) {
    let (readings, reasons) = gpu_gone();
    state.mode = Some(9);
    state.readings = Some(readings);
    state.available_modes = Some(
        odc_render::Mode::all()
            .map(|m| u32::from(m.number()))
            .filter(|m| !reasons.contains_key(m))
            .collect(),
    );
    state.unavailable_reasons = Some(reasons);
}

pub fn sample_readings() -> HashMap<String, (i64, u64)> {
    let values = odc_app::live::sample_values();
    odc_metrics::Metric::ALL
        .into_iter()
        .filter_map(|metric| {
            let value = values.get(metric)?;
            Some((metric.spec_name().to_owned(), (value.num(), value.den())))
        })
        .collect()
}

/// GTK's animations switched on or off for the checks that follow, in this process: off, the
/// tiles stand at rest (design: Live tiles, Reduced motion), so their pictures don't depend on
/// the time. A window follows it from its construction on; the checks that need motion switch it
/// back on.
pub fn animations(on: bool) {
    gtk::Settings::default()
        .expect("GTK's settings")
        .set_gtk_enable_animations(on);
}

/// A made-up state: Load · CPU, everything there.
pub fn base() -> State {
    State {
        mode: Some(1),
        rotation: Some(0),
        temperature_unit: Some(TemperatureUnit::Celsius),
        cooler_connected: Some(true),
        cooler_state: Some(CoolerState::Connected),
        available_modes: Some((1..=23).collect()),
        unavailable_reasons: Some(HashMap::new()),
        gpus: Some(Vec::new()),
        chosen_gpu: Some(String::new()),
        gpu_in_use: Some(String::new()),
        music_peaks: Some(true),
        music_bar_fall: Some(FallStop::Moderate),
        music_peak_fall: Some(FallStop::Slow),
        readings: Some(sample_readings()),
        use_system_theme: Some(true),
        dark_theme: Some(true),
        window_opacity: Some(odc_ipc::WindowOpacity::Opaque),
        window_corners: Some(odc_ipc::WindowCorners::Rounded),
        audio_connected: Some(true),
        audio_wanted: Some(false),
    }
}

/// A realized Cairo renderer, unrealized when dropped, as GSK asks.
pub struct Renderer(pub gsk::CairoRenderer);

impl Renderer {
    pub fn new() -> Renderer {
        let renderer = gsk::CairoRenderer::new();
        renderer
            .realize_for_display(&gdk::Display::default().expect("weston's display"))
            .expect("the Cairo renderer");
        Renderer(renderer)
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.0.unrealize();
    }
}

/// The colour, with its alpha, at the centre of each dot of `area`, `pitch` px per dot, as GTK
/// last drew it: a widget's paintable serves the render node of its last draw.
pub fn dots_of(renderer: &gsk::CairoRenderer, area: &gtk::DrawingArea, pitch: f64) -> Vec<[u8; 4]> {
    let (width, height) = (f64::from(area.width()), f64::from(area.height()));
    let paintable = gtk::WidgetPaintable::new(Some(area));
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(&snapshot, width, height);
    let node = snapshot.to_node().expect("the drawing draws something");
    let texture = renderer.render_texture(&node, None);
    let mut downloader = gdk::TextureDownloader::new(&texture);
    downloader.set_format(gdk::MemoryFormat::R8g8b8a8);
    let (bytes, stride) = downloader.download_bytes();
    let mut colours = Vec::with_capacity(Frame::SIZE * Frame::SIZE);
    for row in 0..Frame::SIZE {
        for col in 0..Frame::SIZE {
            let (x, y) = dots::centre(row, col, pitch);
            let at = y as usize * stride + x as usize * 4;
            colours.push([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        }
    }
    colours
}

/// `widget` as GTK last drew it, to read colours from.
pub struct Picture {
    bytes: gtk::glib::Bytes,
    stride: usize,
}

impl Picture {
    pub fn of(renderer: &gsk::CairoRenderer, widget: &impl IsA<gtk::Widget>) -> Picture {
        let widget = widget.as_ref();
        let paintable = gtk::WidgetPaintable::new(Some(widget));
        let snapshot = gtk::Snapshot::new();
        paintable.snapshot(
            &snapshot,
            f64::from(widget.width()),
            f64::from(widget.height()),
        );
        let node = snapshot.to_node().expect("the widget draws something");
        let texture = renderer.render_texture(&node, None);
        let mut downloader = gdk::TextureDownloader::new(&texture);
        downloader.set_format(gdk::MemoryFormat::R8g8b8a8);
        let (bytes, stride) = downloader.download_bytes();
        Picture { bytes, stride }
    }

    /// The colour at `(x, y)`.
    pub fn at(&self, x: i32, y: i32) -> [u8; 3] {
        let [r, g, b, _] = self.rgba(x, y);
        [r, g, b]
    }

    /// The colour at `(x, y)` with its alpha, straight (not premultiplied).
    pub fn rgba(&self, x: i32, y: i32) -> [u8; 4] {
        let at = y as usize * self.stride + x as usize * 4;
        [
            self.bytes[at],
            self.bytes[at + 1],
            self.bytes[at + 2],
            self.bytes[at + 3],
        ]
    }
}

pub fn near(got: [u8; 3], want: Rgb) -> bool {
    got.iter()
        .zip(want.0)
        .all(|(g, w)| (i16::from(*g) - i16::from(w)).abs() <= 2)
}

/// The sum of the channel differences between a pixel and a colour.
pub fn distance(px: [u8; 3], to: Rgb) -> i32 {
    px.iter()
        .zip(to.0)
        .map(|(a, b)| (i32::from(*a) - i32::from(b)).abs())
        .sum()
}

/// The pixel of `widget`'s box, inset by `inset` on every side, that is furthest from `ground`:
/// the strongest pixel of a text, which anti-aliasing can only weaken, never strengthen.
pub fn strongest(
    picture: &Picture,
    widget: &gtk::Widget,
    root: &gtk::Widget,
    inset: i32,
    ground: Rgb,
) -> [u8; 3] {
    let b = widget.compute_bounds(root).expect("a place");
    let (x0, y0) = (b.x() as i32 + inset, b.y() as i32 + inset);
    let (x1, y1) = (
        (b.x() + b.width()) as i32 - inset,
        (b.y() + b.height()) as i32 - inset,
    );
    let mut best = (picture.at(x0, y0), 0);
    for y in y0..y1 {
        for x in x0..x1 {
            let px = picture.at(x, y);
            let d = distance(px, ground);
            if d > best.1 {
                best = (px, d);
            }
        }
    }
    best.0
}

/// The focus ring on the focused control alone (design, D69). Gives `control` the focus and draws
/// the window twice, focus hidden and then shown, leaving it shown, so a picture saved next is the
/// second drawing. (1) The pixel 2 px outside the control's box, half way along its top, is
/// `accent` (±2 per channel) when shown and isn't when hidden. (2) For each box that holds the
/// control, from its parent up to the page's scrolled area, the pixel 3 px outside the box at the
/// middle of each side is the same in both drawings (±2 per channel); a point within 4 px of the
/// control's box, or outside the window, is skipped. A ring 2 px wide at a 2 px offset covers the
/// band 2 to 4 px outside a box, so a ring on any of them fails (2), which names each such box.
pub fn ring_alone(window: &Window, control: &gtk::Widget, accent: Rgb, what: &str) {
    let root = window.widget().clone();
    root.set_focus_visible(false);
    control.grab_focus();
    let draw = |shown: bool| {
        root.set_focus_visible(shown);
        run_for(Duration::from_millis(150));
        let renderer = Renderer::new();
        Picture::of(&renderer.0, &root)
    };
    let (hidden, shown) = (draw(false), draw(true));
    let place = |widget: &gtk::Widget| widget.compute_bounds(&root).expect("a place");
    let c = place(control);
    let (x, y) = ((c.x() + c.width() / 2.0) as i32, c.y() as i32 - 3);
    assert!(
        near(shown.at(x, y), accent) && !near(hidden.at(x, y), accent),
        "{what}: 2 px outside the control, {:?} with focus shown and {:?} hidden, the accent {accent:?}",
        shown.at(x, y),
        hidden.at(x, y)
    );
    let (width, height) = (root.width(), root.height());
    let (left, top) = (c.x() as i32, c.y() as i32);
    let (right, bottom) = ((c.x() + c.width()) as i32, (c.y() + c.height()) as i32);
    let by_control =
        |x: i32, y: i32| x >= left - 4 && x < right + 4 && y >= top - 4 && y < bottom + 4;
    let mut ringed = Vec::new();
    let mut reached = false;
    let mut at = control.parent();
    while let Some(widget) = at {
        let b = place(&widget);
        let (l, t) = (b.x() as i32, b.y() as i32);
        let (r, u) = ((b.x() + b.width()) as i32, (b.y() + b.height()) as i32);
        for (side, x, y) in [
            ("top", (l + r) / 2, t - 3),
            ("bottom", (l + r) / 2, u + 2),
            ("left", l - 3, (t + u) / 2),
            ("right", r + 2, (t + u) / 2),
        ] {
            if x < 0 || y < 0 || x >= width || y >= height || by_control(x, y) {
                continue;
            }
            let (before, after) = (hidden.at(x, y), shown.at(x, y));
            if !near(after, Rgb(before)) {
                ringed.push(format!(
                    "{} {:?} at {side} {x},{y}: {before:?} hidden, {after:?} shown",
                    widget.type_().name(),
                    widget.css_classes()
                ));
            }
        }
        if widget.is::<gtk::ScrolledWindow>() {
            reached = true;
            break;
        }
        at = widget.parent();
    }
    assert!(reached, "{what}: no scrolled area holds the control");
    assert!(
        ringed.is_empty(),
        "{what}: a box that holds the focused control changed when focus was shown: {}",
        ringed.join("; ")
    );
}

/// Which of `options` a pixel is nearest to.
pub fn nearest<'a>(px: [u8; 3], options: &[(&'a str, Rgb)]) -> &'a str {
    options
        .iter()
        .min_by_key(|(_, rgb)| distance(px, *rgb))
        .map(|(name, _)| *name)
        .expect("an option")
}

/// The first label under `widget` that reads `text`.
pub fn find_label(widget: &gtk::Widget, text: &str) -> Option<gtk::Label> {
    if let Some(label) = widget.downcast_ref::<gtk::Label>()
        && label.text() == text
    {
        return Some(label.clone());
    }
    let mut child = widget.first_child();
    while let Some(next) = child {
        if let Some(found) = find_label(&next, text) {
            return Some(found);
        }
        child = next.next_sibling();
    }
    None
}

/// The two made-up Omarchy-like themes of the design's screenshot list (D64, S-11), every value
/// made up (AGENTS.md rule 10) and fed to the window as a theme is, never read from Omarchy's
/// files: a dark and a light `colors.toml` with every key the app reads and keys as faint as some
/// stock themes' (a `muted` about 1.5:1 on the card, a `yellow` about 2.5:1 and an `accent` under
/// 3:1), with `muted`, the disabled blend and `foreground` at least 24 levels apart in a channel;
/// and a `shell.toml` with `[controls]` at the template's alphas, `[hyprland]`, `[tooltip]`,
/// `[popups]` without a border width, and `[image-picker]`, whose chosen frame is a colour other
/// than the accent.
pub const FAINT_DARK_COLORS: &str = r##"
mode = "dark"
accent = "#4f6a8f"
selection = "#34384a"
muted = "#44475a"
background = "#1b1d24"
lighter_background = "#262833"
foreground = "#d8dbe4"
red = "#c4584e"
yellow = "#7a6428"
green = "#6fae70"
"##;

/// See [`FAINT_DARK_COLORS`].
pub const FAINT_LIGHT_COLORS: &str = r##"
mode = "light"
accent = "#7a9ab8"
selection = "#d6d0c4"
muted = "#c4c0b8"
background = "#e8e4dc"
lighter_background = "#f4f1ea"
foreground = "#2a2622"
red = "#b8473d"
yellow = "#bc9530"
green = "#4f8a4a"
"##;

/// The third made-up Omarchy-like theme's `shell.toml` (design, D64, S-15; D67 revised and D70),
/// with [`FAINT_DARK_COLORS`]: as Omarchy's template lays it out, but `[controls]` gives a 2 px
/// normal border, a hover colour other than the foreground, a pressed colour other than both, and
/// hover and focus widths of 0; `[hyprland]` gives borders other than the accent and the
/// foreground; `[tooltip]` has no `border` and a width of 3; `[popups]` has neither `border` nor
/// `border-width`; and there is no `[image-picker]`. Every value is made up (rule 10).
pub const FALLBACK_SHELL: &str = r##"[controls]
normal-color        = "#d8dbe4"
normal-fill-alpha   = 0.04
normal-border       = "#d8dbe4"
normal-border-width = 2
normal-border-alpha = 0.4
hover-cursor-color        = "#e06a6a"
hover-cursor-fill-alpha   = 0.08
hover-cursor-border       = "#d8dbe4"
hover-cursor-border-width = 0
hover-cursor-border-alpha = 0.25
focus-color        = "#d8dbe4"
focus-fill-alpha   = 0.08
focus-border       = "#d8dbe4"
focus-border-width = 0
focus-border-alpha = 0.25
selected-color        = "#d8dbe4"
selected-fill-alpha   = 0.18
selected-border       = "#d8dbe4"
selected-border-width = 0
selected-border-alpha = 1.0
pressed-color        = "#e0b050"
pressed-fill-alpha   = 0.22
selection-fill-alpha = 0.35

[hyprland]
active-border            = "#c08a3a"
active-border-foreground = "#7ac0b0"

[tooltip]
background       = "#1b1d24"
background-alpha = 0.9
text             = "#d8dbe4"
border-alpha     = 1.0
border-width     = 3

[popups]
background       = "#1b1d24"
background-alpha = 1.0
text             = "#d8dbe4"
border-alpha     = 1.0
"##;

/// A made-up theme's `shell.toml`, as Omarchy's template lays it out, in its colours.
pub fn faint_shell(dark: bool) -> String {
    let (fg, bg, border, border_fg, picked) = if dark {
        (
            "#d8dbe4",
            "#1b1d24",
            "#7f8fd0",
            "rgba(8fb0d9ee) rgba(c39ad1ee) 45deg",
            "#d08a5c",
        )
    } else {
        (
            "#2a2622",
            "#e8e4dc",
            "#5b6f8c",
            "rgba(5b6f8cee) rgba(8c5b7aee) 45deg",
            "#b0603a",
        )
    };
    format!(
        r#"[controls]
normal-color        = "{fg}"
normal-fill-alpha   = 0.04
normal-border       = "{fg}"
normal-border-width = 1
normal-border-alpha = 0.4
hover-cursor-color        = "{fg}"
hover-cursor-fill-alpha   = 0.08
hover-cursor-border       = "{fg}"
hover-cursor-border-width = 1
hover-cursor-border-alpha = 0.25
focus-color        = "{fg}"
focus-fill-alpha   = 0.08
focus-border       = "{fg}"
focus-border-width = 1
focus-border-alpha = 0.25
selected-color        = "{fg}"
selected-fill-alpha   = 0.18
selected-border       = "{fg}"
selected-border-width = 0
selected-border-alpha = 1.0
pressed-fill-alpha   = 0.22
selection-fill-alpha = 0.35

[hyprland]
active-border            = "{border}"
active-border-foreground = "{border_fg}"

[tooltip]
background       = "{bg}"
background-alpha = 0.9
text             = "{fg}"
border           = "hyprland.active-border-foreground"
border-alpha     = 1.0

[popups]
background       = "{bg}"
background-alpha = 1.0
text             = "{fg}"
border           = "hyprland.active-border"
border-alpha     = 1.0

[image-picker]
text                    = "{fg}"
selected-border         = "{picked}"
selected-border-alpha   = 1.0
unselected-border       = "{fg}"
unselected-border-alpha = 0.28
"#
    )
}

/// A made-up Omarchy-like theme's tokens, read as the app reads a theme, with no problem.
/// The value a made-up theme's file text gives `key`, the first time the key appears (in a
/// `shell.toml`, `[controls]` comes first), its quotes removed.
fn given_text<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name.trim() == key).then(|| value.trim().trim_matches('"'))
        })
        .unwrap_or_else(|| panic!("no {key}"))
}

/// A made-up theme's colour as its file text gives it.
pub fn given(text: &str, key: &str) -> Rgb {
    let hex = given_text(text, key).strip_prefix('#').expect("a colour");
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex");
    Rgb([byte(0), byte(2), byte(4)])
}

/// A made-up theme's alpha as its file text gives it.
pub fn given_alpha(text: &str, key: &str) -> f64 {
    given_text(text, key).parse().expect("a number")
}

pub fn faint(dark: bool) -> Tokens {
    let colors = if dark {
        FAINT_DARK_COLORS
    } else {
        FAINT_LIGHT_COLORS
    };
    let theme = odc_app::theme::theme(Some(colors), Some(&faint_shell(dark)));
    assert_eq!(theme.problems, Vec::<String>::new(), "dark {dark}");
    theme.tokens
}

/// What a test shows the window in: OpenDeepCool's own Dusk or Snowday with the system theme off,
/// or a made-up Omarchy-like theme followed.
#[derive(Clone, Copy, Debug)]
pub enum Look {
    Dusk,
    Snowday,
    FaintDark,
    FaintLight,
    /// The third made-up Omarchy-like theme, S-15's ([`FALLBACK_SHELL`]); not in [`Look::ALL`].
    Fallbacks,
}

impl Look {
    pub const ALL: [Look; 4] = [Look::Dusk, Look::Snowday, Look::FaintDark, Look::FaintLight];

    /// The tokens the window draws with.
    pub fn tokens(self) -> Tokens {
        match self {
            Look::Dusk => Tokens::default_theme(true),
            Look::Snowday => Tokens::default_theme(false),
            Look::FaintDark => faint(true),
            Look::FaintLight => faint(false),
            Look::Fallbacks => {
                odc_app::theme::theme(Some(FAINT_DARK_COLORS), Some(FALLBACK_SHELL)).tokens
            }
        }
    }

    /// Shows `state` in this look: the own theme chosen with the system theme off, or the
    /// made-up theme given as the Omarchy theme and followed.
    pub fn show(self, window: &Window, state: State) {
        match self {
            Look::Dusk | Look::Snowday => window.state(State {
                use_system_theme: Some(false),
                dark_theme: Some(matches!(self, Look::Dusk)),
                ..state
            }),
            Look::FaintDark | Look::FaintLight | Look::Fallbacks => {
                window.omarchy_theme(Some(self.tokens()));
                window.state(State {
                    use_system_theme: Some(true),
                    ..state
                });
            }
        }
    }
}

/// Saves `widget` as GTK last drew it to `<target>/tmp/<test>/<name>.png`, for a person to look
/// at; returns the path.
pub fn save_png(
    renderer: &gsk::CairoRenderer,
    widget: &impl IsA<gtk::Widget>,
    name: &str,
) -> PathBuf {
    let widget = widget.as_ref();
    let paintable = gtk::WidgetPaintable::new(Some(widget));
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(
        &snapshot,
        f64::from(widget.width()),
        f64::from(widget.height()),
    );
    let node = snapshot.to_node().expect("the widget draws something");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(env!("CARGO_CRATE_NAME"))
        .join(format!("{name}.png"));
    renderer
        .render_texture(&node, None)
        .save_to_png(&path)
        .expect("the picture is saved");
    path
}
