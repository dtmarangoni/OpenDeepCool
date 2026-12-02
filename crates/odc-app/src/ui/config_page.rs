//! The Configuration page (`docs/design/settings-app.md`, Configuration page): its bar, with the
//! back icon and the title, then every other setting, in cards. Theme: whether to follow the
//! system's theme, and dark or light. Display: the rotation, the temperature unit and, with more
//! than one GPU, the GPU. Music: the peak dots and the bars' and peaks' fall. (Startup, the last
//! card, is `startup.rs`.)
//! Each control asks the service at once and shows the new value once the service confirms it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::accessible::Property;
use gtk::glib;
use gtk::prelude::*;
use odc_ipc::{FallStop, TemperatureUnit, WindowCorners, WindowOpacity};

use super::Request;
use super::dropdowns::{Dropdown, Entry};
use super::names::{Names, group};
use super::page::{icon_button, label, page, page_bar, scroller_of};
use crate::model;

/// The five fall stops, slowest first, as the scales hold them: 0 to 4.
pub const STOPS: [FallStop; 5] = [
    FallStop::Slower,
    FallStop::Slow,
    FallStop::Moderate,
    FallStop::Fast,
    FallStop::Faster,
];

/// A stop's name on the scale's marks and in its value text.
fn stop_name(stop: FallStop) -> &'static str {
    match stop {
        FallStop::Slower => "Slower",
        FallStop::Slow => "Slow",
        FallStop::Moderate => "Moderate",
        FallStop::Fast => "Fast",
        FallStop::Faster => "Faster",
    }
}

/// The stop a scale's value stands on: the nearest whole stop.
fn stop_of(value: f64) -> FallStop {
    let index = value.round().clamp(0.0, 4.0) as usize;
    STOPS[index]
}

/// A stop's value on the scale.
fn value_of(stop: FallStop) -> f64 {
    STOPS.iter().position(|s| *s == stop).unwrap_or(0) as f64
}

/// What the service confirmed, which each control goes back to until a change is confirmed.
#[derive(Default)]
struct Confirmed {
    /// The pressed Dark or Light button the card shows.
    dark: Option<bool>,
    rotation: u8,
    unit: Option<TemperatureUnit>,
    gpus: Vec<String>,
    bar_fall: Option<FallStop>,
    peak_fall: Option<FallStop>,
}

pub struct ConfigPage {
    /// The page: its bar over the scrolled cards.
    root: gtk::Box,
    /// The box the cards are in: the Startup card moves into it.
    cards: gtk::Box,
    /// Every row's label block, in one horizontal size group.
    labels: gtk::SizeGroup,
    use_system: gtk::Switch,
    dark: gtk::ToggleButton,
    light: gtk::ToggleButton,
    /// The Default Theme subcategory's heading and its three rows' titles, which take the class
    /// `disabled` together with its buttons while the system's theme is followed.
    default_theme_labels: Vec<gtk::Label>,
    /// Window Opacity's and Window Corners' buttons, in the order of [`OPACITIES`] and
    /// [`CORNERS`], and the index each was last confirmed at.
    opacity: Vec<gtk::ToggleButton>,
    corners: Vec<gtk::ToggleButton>,
    saved_opacity: Rc<Cell<usize>>,
    saved_corners: Rc<Cell<usize>>,
    theme_icon: gtk::Image,
    theme_line: gtk::Label,
    /// An empty box at the page's end, as tall as the Startup card, while the card is on the off
    /// screen: the page, and so the window, keeps its height (Size and scrolling).
    spacer: gtk::Box,
    back: gtk::Button,
    rotations: [gtk::ToggleButton; 4],
    celsius: gtk::ToggleButton,
    fahrenheit: gtk::ToggleButton,
    gpu_row: gtk::Box,
    gpu: Dropdown,
    gpu_in_use: gtk::Label,
    /// The group named "GPU in use" around it (decisions log D72).
    gpu_in_use_group: gtk::Box,
    gpu_hint: gtk::Label,
    peaks: gtk::Switch,
    bar_fall: gtk::Scale,
    peak_fall: gtk::Scale,
    confirmed: Rc<RefCell<Confirmed>>,
    /// The scales' last asked stops, so a drag asks once a stop.
    asked: Rc<[Cell<Option<FallStop>>; 2]>,
    applying: Rc<Cell<bool>>,
}

/// Window Opacity's words: the button, its accessible name and the setting (Omarchy's own
/// words for its Window Opacity).
const OPACITIES: [(&str, &str, WindowOpacity); 3] = [
    ("Opaque", "Opaque window", WindowOpacity::Opaque),
    (
        "Transparent",
        "Transparent window",
        WindowOpacity::Transparent,
    ),
    ("Glassy", "Glassy window", WindowOpacity::Glassy),
];

/// Window Corners' words, the same.
const CORNERS: [(&str, &str, WindowCorners); 2] = [
    ("Sharp", "Sharp corners", WindowCorners::Sharp),
    ("Rounded", "Rounded corners", WindowCorners::Rounded),
];

/// One button of a [`toggle_group`]: its words, its accessible name and what it asks for.
type Word<T> = (&'static str, &'static str, T);

/// Rotation's four buttons.
const ROTATIONS: [Word<u8>; 4] = [
    ("0°", "Rotation 0°", 0),
    ("90°", "Rotation 90°", 1),
    ("180°", "Rotation 180°", 2),
    ("270°", "Rotation 270°", 3),
];

/// The temperature unit's two buttons.
const UNITS: [Word<TemperatureUnit>; 2] = [
    ("°C", "Celsius", TemperatureUnit::Celsius),
    ("°F", "Fahrenheit", TemperatureUnit::Fahrenheit),
];

/// The Default Theme's Appearance: Dark and Light.
const APPEARANCES: [Word<bool>; 2] = [
    ("Dark", "Dark theme", true),
    ("Light", "Light theme", false),
];

/// A row of linked toggle buttons, one word each, of which one is pressed (Rotation, the unit,
/// Appearance, Window Opacity, Window Corners). A press asks `ask(value)`, and the pressed button
/// goes back to the one last confirmed, `saved` (its index; the first when the service hasn't
/// said), until the service confirms the change, as every control of the page does. `group_name`
/// makes the box a named group for assistive technology.
fn toggle_group<T: Copy + 'static>(
    names: &Names,
    group_name: Option<&str>,
    words: &[Word<T>],
    send: &Rc<dyn Fn(Request)>,
    applying: &Rc<Cell<bool>>,
    saved: Rc<dyn Fn() -> Option<usize>>,
    ask: fn(T) -> Request,
) -> (gtk::Box, Vec<gtk::ToggleButton>) {
    // The role is set at construction: GTK refuses to change it later.
    let mut builder = gtk::Box::builder().css_classes(["linked"]);
    if group_name.is_some() {
        builder = builder.accessible_role(gtk::AccessibleRole::Group);
    }
    let box_ = builder.build();
    if let Some(name) = group_name {
        names.name(&box_, name);
    }
    let buttons: Rc<RefCell<Vec<gtk::ToggleButton>>> = Rc::new(RefCell::new(Vec::new()));
    for (i, (label, name, value)) in words.iter().enumerate() {
        let button = gtk::ToggleButton::builder().label(*label).build();
        if let Some(first) = buttons.borrow().first() {
            button.set_group(Some(first));
        }
        names.name(&button, name);
        box_.append(&button);
        let (send, applying, saved, others, value) = (
            Rc::clone(send),
            Rc::clone(applying),
            Rc::clone(&saved),
            Rc::clone(&buttons),
            *value,
        );
        button.connect_toggled(move |button| {
            let saved = saved();
            if applying.get() || !button.is_active() || saved == Some(i) {
                return;
            }
            send(ask(value));
            // Back to the saved button until the service confirms the change.
            applying.set(true);
            if let Some(back) = others.borrow().get(saved.unwrap_or(0)) {
                back.set_active(true);
            }
            applying.set(false);
        });
        buttons.borrow_mut().push(button);
    }
    let all = buttons.borrow().to_vec();
    (box_, all)
}

/// The most characters the Theme card's line asks room for.
const THEME_LINE_CHARS: i32 = 72;

/// The most characters a hint under a row's title asks room for: the label block, and so the
/// column of controls, stays about this wide (Rows).
const HINT_WIDTH_CHARS: i32 = 28;

/// A card's row (`docs/design/settings-app.md`, Rows): the label block, the setting's title with
/// its hint under it, then the control, 24 px apart and left-aligned, nothing expanding. Every
/// label block is in `labels`, so the controls of all the cards start at one x. The control's top
/// is the block's top, whatever the control (owner, 2026-11-22: the switches level with their
/// labels, which the Peak dots' hint made a half-hint lower when they were centred).
///
/// Beside a button group or the dropdown, `text` is the widget whose text the title lines up with
/// (owner, 2026-12-01; design, D68): the title doesn't wrap, as GTK's size groups ask, and shares a
/// vertical size group with it, so it is as tall as the control and its centred line (GTK's
/// `yalign`, 0.5) stands on the control's text, for any font and border width.
fn row(
    card: &gtk::Box,
    labels: &gtk::SizeGroup,
    title: &str,
    hint: Option<&str>,
    control: &impl IsA<gtk::Widget>,
    text: Option<&gtk::Widget>,
) -> (gtk::Box, gtk::Label) {
    let line = gtk::Box::builder().spacing(24).build();
    let block = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(2)
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Start)
        .build();
    let title = label(title, &["row-title"]);
    if let Some(text) = text {
        title.set_wrap(false);
        // Each widget keeps a reference to its group (GtkSizeGroup), so the group lives on.
        let heights = gtk::SizeGroup::new(gtk::SizeGroupMode::Vertical);
        heights.add_widget(&title);
        heights.add_widget(text);
    }
    block.append(&title);
    if let Some(hint) = hint {
        let hint = label(hint, &["muted", "small"]);
        hint.set_wrap_mode(gtk::pango::WrapMode::Word);
        hint.set_width_chars(HINT_WIDTH_CHARS);
        hint.set_max_width_chars(HINT_WIDTH_CHARS);
        block.append(&hint);
    }
    labels.add_widget(&block);
    control.set_halign(gtk::Align::Start);
    control.set_hexpand(false);
    control.set_valign(gtk::Align::Start);
    line.append(&block);
    line.append(control);
    card.append(&line);
    (line, title)
}

fn card(root: &gtk::Box, heading: &str, name: &str, names: &Names) -> gtk::Box {
    let card = gtk::Box::builder()
        .accessible_role(gtk::AccessibleRole::Group)
        .orientation(gtk::Orientation::Vertical)
        .spacing(14)
        .css_classes(["card"])
        .build();
    names.name(&card, name);
    card.append(&label(heading, &["card-heading"]));
    root.append(&card);
    card
}

/// The most characters a line under a control asks room for, so a long hint wraps instead of
/// widening its control.
const HINT_CHARS: i32 = 40;

/// A control made of several lines, `width` wide.
fn control_box(width: i32) -> gtk::Box {
    gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(6)
        .width_request(width)
        .build()
}

fn scale(names: &Names, name: &str) -> gtk::Scale {
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 4.0, 1.0);
    scale.set_round_digits(0);
    scale.set_digits(0);
    scale.set_draw_value(false);
    scale.set_width_request(320);
    for (i, stop) in STOPS.iter().enumerate() {
        scale.add_mark(i as f64, gtk::PositionType::Bottom, Some(stop_name(*stop)));
    }
    names.name(&scale, name);
    scale
}

impl ConfigPage {
    pub fn new(names: &Names, send: Rc<dyn Fn(Request)>) -> ConfigPage {
        // Under the page bar the cards start 6 px down (Window, Page bar), which with the bar's
        // 12 above, 32 and 18 below makes 68 px from the panel's top to the first card; the same
        // 68 px stand under the last card (owner, 2026-11-22).
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(6)
            .margin_top(6)
            .margin_bottom(68)
            .margin_start(18)
            .margin_end(18)
            .build();
        // Every row's label block, so the controls of all the cards start at one x (Rows).
        let labels = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        let confirmed = Rc::new(RefCell::new(Confirmed::default()));
        let applying = Rc::new(Cell::new(false));
        let asked: Rc<[Cell<Option<FallStop>>; 2]> = Rc::new([Cell::new(None), Cell::new(None)]);

        // Theme: whether to follow the system's, dark or light, and the line saying which is used.
        let theme = card(&root, "Theme", "Theme settings", names);
        let use_system = gtk::Switch::builder().build();
        names.name(&use_system, "Use system theme");
        let (s, a) = (Rc::clone(&send), Rc::clone(&applying));
        // The handle moves at the press and the trough shows the saved state until the service
        // confirms, as the Peak dots switch does.
        use_system.connect_state_set(move |_, on| {
            if !a.get() {
                s(Request::SetUseSystemTheme(on));
            }
            glib::Propagation::Stop
        });
        // The row and its line under it are one box, 2 px apart as a hint is from its title in a
        // label block (owner, 2026-11-22: "the same you used in Peak dots"), not the card's 14 px.
        let use_system_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .build();
        row(
            &use_system_box,
            &labels,
            "Use system theme",
            None,
            &use_system,
            None,
        );
        theme.append(&use_system_box);
        // The line under Use system theme (owner, 2026-11-19; it was at the card's foot): one line
        // in every state, so the card keeps its height.
        let theme_icon = gtk::Image::builder()
            .icon_name("dialog-warning-symbolic")
            .css_classes(["warn-text"])
            .valign(gtk::Align::Start)
            .visible(false)
            .build();
        let theme_line = label("", &["hint", "small", "muted"]);
        theme_line.set_max_width_chars(THEME_LINE_CHARS);
        let theme_status = group().spacing(6).build();
        names.name(&theme_status, "Theme status");
        theme_status.append(&theme_icon);
        theme_status.append(&theme_line);
        use_system_box.append(&theme_status);
        let dark_saved = Rc::clone(&confirmed);
        let (dark_or_light, appearance) = toggle_group(
            names,
            Some("Appearance"),
            &APPEARANCES,
            &send,
            &applying,
            Rc::new(move || dark_saved.borrow().dark.map(|dark| usize::from(!dark))),
            Request::SetDarkTheme,
        );
        let [dark, light]: [gtk::ToggleButton; 2] = appearance.try_into().expect("Dark and Light");
        dark.set_active(true);
        // The Default Theme, a child of the Theme card as Use system theme is: its heading and
        // three rows, insensitive together while the system's theme is followed.
        // 14 px between its rows and 10 more above it, so it stands 24 px under the line above.
        let default_theme = gtk::Box::builder()
            .accessible_role(gtk::AccessibleRole::Group)
            .orientation(gtk::Orientation::Vertical)
            .spacing(14)
            .margin_top(10)
            .css_classes(["subcategory"])
            .build();
        names.name(&default_theme, "Default Theme");
        let heading = label("Default Theme", &["sub-heading"]);
        default_theme.append(&heading);
        let mut default_theme_labels = vec![heading];
        default_theme_labels.push(
            row(
                &default_theme,
                &labels,
                "Appearance",
                None,
                &dark_or_light,
                Some(dark_or_light.upcast_ref()),
            )
            .1,
        );
        let saved_opacity = Rc::new(Cell::new(0));
        let saved_corners = Rc::new(Cell::new(0));
        let (opacity_box, opacity) = toggle_group(
            names,
            Some("Window Opacity"),
            &OPACITIES,
            &send,
            &applying,
            {
                let saved = Rc::clone(&saved_opacity);
                Rc::new(move || Some(saved.get()))
            },
            Request::SetWindowOpacity,
        );
        default_theme_labels.push(
            row(
                &default_theme,
                &labels,
                "Window Opacity",
                None,
                &opacity_box,
                Some(opacity_box.upcast_ref()),
            )
            .1,
        );
        let (corners_box, corners) = toggle_group(
            names,
            Some("Window Corners"),
            &CORNERS,
            &send,
            &applying,
            {
                let saved = Rc::clone(&saved_corners);
                Rc::new(move || Some(saved.get()))
            },
            Request::SetWindowCorners,
        );
        default_theme_labels.push(
            row(
                &default_theme,
                &labels,
                "Window Corners",
                None,
                &corners_box,
                Some(corners_box.upcast_ref()),
            )
            .1,
        );
        theme.append(&default_theme);
        // Display: the rotation, then the GPU.
        let display = card(&root, "Display", "Display settings", names);
        let rotation_saved = Rc::clone(&confirmed);
        let (toggles, rotation_buttons) = toggle_group(
            names,
            Some("Rotation"),
            &ROTATIONS,
            &send,
            &applying,
            Rc::new(move || Some(usize::from(rotation_saved.borrow().rotation))),
            Request::SetRotation,
        );
        let rotations: [gtk::ToggleButton; 4] =
            rotation_buttons.try_into().expect("four rotations");
        rotations[0].set_active(true);
        row(
            &display,
            &labels,
            "Rotation",
            None,
            &toggles,
            Some(toggles.upcast_ref()),
        );

        // The temperature unit, after Rotation: the same kind of control.
        let unit_saved = Rc::clone(&confirmed);
        let (unit_toggles, unit_buttons) = toggle_group(
            names,
            Some("Temperature unit"),
            &UNITS,
            &send,
            &applying,
            Rc::new(move || {
                unit_saved.borrow().unit.map(|unit| match unit {
                    TemperatureUnit::Celsius => 0,
                    TemperatureUnit::Fahrenheit => 1,
                })
            }),
            Request::SetTemperatureUnit,
        );
        let [celsius, fahrenheit]: [gtk::ToggleButton; 2] =
            unit_buttons.try_into().expect("Celsius and Fahrenheit");
        celsius.set_active(true);
        row(
            &display,
            &labels,
            "Temperature unit",
            None,
            &unit_toggles,
            Some(unit_toggles.upcast_ref()),
        );

        let gpu = Dropdown::new();
        names.name(gpu.widget(), "GPU");
        let gpu_in_use = label("", &["muted", "small"]);
        let gpu_in_use_group = group().visible(false).build();
        names.name(&gpu_in_use_group, "GPU in use");
        gpu_in_use_group.append(&gpu_in_use);
        let gpu_hint = label("", &["muted", "small"]);
        for line in [&gpu_in_use, &gpu_hint] {
            line.set_max_width_chars(HINT_CHARS);
        }
        let gpu_box = control_box(320);
        gpu_box.append(gpu.widget());
        gpu_box.append(&gpu_in_use_group);
        gpu_box.append(&gpu_hint);
        let (gpu_row, _) = row(
            &display,
            &labels,
            "GPU",
            Some("Where the display's GPU values come from"),
            &gpu_box,
            // The dropdown itself, not its box, which holds the lines under it (D68).
            Some(gpu.widget().upcast_ref()),
        );
        let (s, c) = (Rc::clone(&send), Rc::clone(&confirmed));
        gpu.connect_picked(move |position| {
            if let Some(pci) = c.borrow().gpus.get(position as usize) {
                s(Request::ChooseGpu(pci.clone()));
            }
        });

        // Music: the peak dots and the two falls.
        let music = card(&root, "Music", "Music settings", names);
        let peaks = gtk::Switch::builder().build();
        names.name(&peaks, "Peak dots");
        let (s, a) = (Rc::clone(&send), Rc::clone(&applying));
        // The switch keeps its state until the service confirms the change (GtkSwitch's
        // delayed state: the handler returns Stop).
        peaks.connect_state_set(move |_, on| {
            if !a.get() {
                s(Request::SetMusicPeaks(on));
            }
            glib::Propagation::Stop
        });
        row(
            &music,
            &labels,
            "Peak dots",
            Some("A dot above each bar that falls slowly"),
            &peaks,
            None,
        );
        let bar_fall = scale(names, "Bar fall");
        let peak_fall = scale(names, "Peak fall");
        for (index, scale) in [&bar_fall, &peak_fall].into_iter().enumerate() {
            let (s, c, a, asked) = (
                Rc::clone(&send),
                Rc::clone(&confirmed),
                Rc::clone(&applying),
                Rc::clone(&asked),
            );
            scale.connect_value_changed(move |scale| {
                let stop = stop_of(scale.value());
                scale.update_property(&[Property::ValueText(stop_name(stop))]);
                if a.get() {
                    return;
                }
                let saved = if index == 0 {
                    c.borrow().bar_fall
                } else {
                    c.borrow().peak_fall
                };
                if Some(stop) == saved || Some(stop) == asked[index].get() {
                    return;
                }
                asked[index].set(Some(stop));
                s(if index == 0 {
                    Request::SetMusicBarFall(stop)
                } else {
                    Request::SetMusicPeakFall(stop)
                });
            });
        }
        row(&music, &labels, "Bar fall", None, &bar_fall, None);
        row(&music, &labels, "Peak fall", None, &peak_fall, None);

        // The page bar: the back icon, then the title (Window, Page bar).
        let back = gtk::Button::builder().action_name("win.back").build();
        icon_button(
            &back,
            names,
            "go-previous-symbolic",
            "Back",
            "Back to Display",
        );
        // Where the Startup card is while the service is down: as tall as the card, so the page
        // doesn't get shorter (the window's height is the tallest page's).
        let spacer = gtk::Box::builder().build();
        root.append(&spacer);
        let page = page(&page_bar(Some(&back), "Configuration", None), &root);
        ConfigPage {
            root: page,
            cards: root,
            labels,
            use_system,
            dark,
            light,
            default_theme_labels,
            opacity,
            corners,
            saved_opacity,
            saved_corners,
            theme_icon,
            theme_line,
            spacer,
            back,
            rotations,
            celsius,
            fahrenheit,
            gpu_row,
            gpu,
            gpu_in_use,
            gpu_in_use_group,
            gpu_hint,
            peaks,
            bar_fall,
            peak_fall,
            confirmed,
            asked,
            applying,
        }
    }

    /// The page: its bar over the scrolled cards.
    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// The page's scrolled window, for the tests.
    pub fn scroller(&self) -> gtk::ScrolledWindow {
        scroller_of(&self.root)
    }

    /// The box the cards are in.
    pub fn cards(&self) -> &gtk::Box {
        &self.cards
    }

    /// The empty box that holds the Startup card's room on the page while the card is away.
    pub fn spacer(&self) -> &gtk::Box {
        &self.spacer
    }

    /// The room the spacer holds: the card's height on this page.
    pub fn reserve(&self, height: i32) {
        self.spacer.set_height_request(height);
        // GTK keeps the size it last measured of a hidden widget: ask for it again, or the room
        // the spacer holds stays the one measured before.
        self.spacer.queue_resize();
    }

    /// The size group of the rows' label blocks, which the Startup card joins on this page.
    pub fn label_group(&self) -> &gtk::SizeGroup {
        &self.labels
    }

    /// The back icon, which takes the focus when the page opens.
    pub fn back(&self) -> &gtk::Button {
        &self.back
    }

    /// Shows the service's confirmed settings.
    pub fn show(&self, names: &Names, page: &model::ConfigPage) {
        // The confirmed values first: the controls' handlers read them while they're set.
        let rotation = page.rotation.min(3);
        {
            let mut confirmed = self.confirmed.borrow_mut();
            confirmed.rotation = rotation;
            confirmed.unit = Some(page.unit);
            confirmed.gpus = page
                .gpu
                .iter()
                .flat_map(|gpu| gpu.entries.iter().map(|e| e.pci.clone()))
                .collect();
            confirmed.bar_fall = Some(page.bar_fall);
            confirmed.peak_fall = Some(page.peak_fall);
        }
        self.applying.set(true);
        self.rotations[usize::from(rotation)].set_active(true);
        self.show_theme(names, &page.theme);
        match page.unit {
            TemperatureUnit::Celsius => self.celsius.set_active(true),
            TemperatureUnit::Fahrenheit => self.fahrenheit.set_active(true),
        }

        match &page.gpu {
            Some(gpu) => {
                self.gpu_row.set_visible(true);
                let entries = gpu
                    .entries
                    .iter()
                    .map(|e| Entry {
                        label: e.label.clone(),
                        note: e.note.unwrap_or("").to_owned(),
                    })
                    .collect();
                let button = gpu
                    .entries
                    .get(gpu.chosen)
                    .map(|e| e.label.clone())
                    .unwrap_or_default();
                self.gpu
                    .show(entries, u32::try_from(gpu.chosen).ok(), &button);
                self.gpu_in_use
                    .set_text(gpu.in_use.as_deref().unwrap_or(""));
                self.gpu_in_use_group.set_visible(gpu.in_use.is_some());
                self.gpu_hint.set_text(gpu.hint.unwrap_or(""));
                self.gpu_hint.set_visible(gpu.hint.is_some());
                names.describe(
                    self.gpu.widget(),
                    (!gpu.description.is_empty()).then_some(gpu.description.as_str()),
                );
            }
            None => self.gpu_row.set_visible(false),
        }

        self.peaks.set_active(page.peaks);
        self.peaks.set_state(page.peaks);
        for (index, (scale, stop)) in [
            (&self.bar_fall, page.bar_fall),
            (&self.peak_fall, page.peak_fall),
        ]
        .into_iter()
        .enumerate()
        {
            self.asked[index].set(None);
            scale.set_value(value_of(stop));
            scale.update_property(&[Property::ValueText(stop_name(stop))]);
        }
        self.applying.set(false);
    }

    pub fn gpu(&self) -> &Dropdown {
        &self.gpu
    }

    /// Whether the GPU row shows, and its line and hint while they show.
    pub fn gpu_row(&self) -> Option<(Option<String>, Option<String>)> {
        let shown = |l: &gtk::Label| l.is_visible().then(|| l.text().to_string());
        let in_use = self
            .gpu_in_use_group
            .is_visible()
            .then(|| self.gpu_in_use.text().to_string());
        self.gpu_row
            .is_visible()
            .then(|| (in_use, shown(&self.gpu_hint)))
    }

    /// The Theme card: the switch, the pressed button and which controls can be used, and the
    /// line. Called with the page's controls held (`applying`).
    fn show_theme(&self, names: &Names, card: &model::ThemeCard) {
        self.confirmed.borrow_mut().dark = Some(card.dark);
        self.use_system.set_active(card.use_system);
        self.use_system.set_state(card.use_system);
        self.use_system.set_sensitive(card.use_system_sensitive);
        // A dimmed switch says why: the warning under it (Accessible names; D61).
        names.describe(
            &self.use_system,
            (!card.use_system_sensitive).then(|| card.line.text()),
        );
        if card.dark {
            self.dark.set_active(true);
        } else {
            self.light.set_active(true);
        }
        // The Default Theme is disabled together while the system's theme is followed (design,
        // D55, Task 63): the heading and the three titles take the class `disabled` (the disabled
        // colour, never `muted`, the hints'), and each button is insensitive and says why (each
        // control, never only its box).
        for label in &self.default_theme_labels {
            if card.toggles_sensitive {
                label.remove_css_class("disabled");
            } else {
                label.add_css_class("disabled");
            }
        }
        let opacity = OPACITIES
            .iter()
            .position(|(_, _, o)| *o == card.opacity)
            .unwrap_or(0);
        let corners = CORNERS
            .iter()
            .position(|(_, _, c)| *c == card.corners)
            .unwrap_or(0);
        self.saved_opacity.set(opacity);
        self.saved_corners.set(corners);
        self.opacity[opacity].set_active(true);
        self.corners[corners].set_active(true);
        for button in [&self.dark, &self.light]
            .into_iter()
            .chain(&self.opacity)
            .chain(&self.corners)
        {
            button.set_sensitive(card.toggles_sensitive);
            names.describe(
                button,
                (!card.toggles_sensitive).then_some("Set by the system theme."),
            );
        }
        self.theme_line.set_text(card.line.text());
        let warning = card.line.is_warning();
        self.theme_icon.set_visible(warning);
        self.theme_line.set_css_classes(if warning {
            &["hint", "small", "warn-text"]
        } else {
            &["hint", "small", "muted"]
        });
    }

    /// What the Theme card shows, for the tests: the switch and its sensitivity, the pressed
    /// button (true for Dark), whether the buttons can be used, and the line.
    pub fn theme_shown(&self) -> (bool, bool, bool, bool, String) {
        (
            self.use_system.is_active(),
            self.use_system.is_sensitive(),
            self.dark.is_active(),
            self.dark.is_sensitive() && self.light.is_sensitive(),
            self.theme_line.text().to_string(),
        )
    }

    /// The Default Theme as shown, for the tests: whether its buttons can be used, and the
    /// pressed Window Opacity and Window Corners buttons.
    pub fn default_theme_shown(&self) -> (bool, Option<WindowOpacity>, Option<WindowCorners>) {
        (
            [&self.dark, &self.light]
                .into_iter()
                .chain(&self.opacity)
                .chain(&self.corners)
                .all(|b| b.is_sensitive()),
            OPACITIES
                .iter()
                .zip(&self.opacity)
                .find(|(_, b)| b.is_active())
                .map(|((_, _, o), _)| *o),
            CORNERS
                .iter()
                .zip(&self.corners)
                .find(|(_, b)| b.is_active())
                .map(|((_, _, c), _)| *c),
        )
    }

    /// Whether the line's warning icon shows, for the tests.
    pub fn theme_warning(&self) -> bool {
        self.theme_icon.is_visible()
    }

    /// Which unit toggle is on.
    pub fn unit_shown(&self) -> TemperatureUnit {
        if self.fahrenheit.is_active() {
            TemperatureUnit::Fahrenheit
        } else {
            TemperatureUnit::Celsius
        }
    }

    pub fn shown(&self) -> (usize, bool, f64, f64) {
        (
            self.rotations
                .iter()
                .position(|t| t.is_active())
                .unwrap_or(0),
            self.peaks.is_active(),
            self.bar_fall.value(),
            self.peak_fall.value(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The five stops map to the scale's five values and back, named as the marks show them.
    #[test]
    fn the_scale_stops_map_to_the_five_names_both_ways() {
        let names = ["Slower", "Slow", "Moderate", "Fast", "Faster"];
        for (i, stop) in STOPS.iter().enumerate() {
            assert_eq!(value_of(*stop), i as f64);
            assert_eq!(stop_of(i as f64), *stop);
            assert_eq!(stop_name(*stop), names[i]);
        }
        // A value between stops stands on the nearest; one outside, on the nearest end.
        assert_eq!(stop_of(1.4), FallStop::Slow);
        assert_eq!(stop_of(1.6), FallStop::Moderate);
        assert_eq!(stop_of(-1.0), FallStop::Slower);
        assert_eq!(stop_of(9.0), FallStop::Faster);
        assert_eq!(
            STOPS.map(FallStop::as_str),
            ["slower", "slow", "moderate", "fast", "faster"]
        );
    }
}
