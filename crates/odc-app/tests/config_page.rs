//! The Configuration page in a headless weston (Phase 10 plan, Task 6; layer 3): every control
//! asks for its call with the right argument and shows the saved value until the service
//! confirms; the GPU row only with more than one GPU, Automatic first, naming the GPU it reads;
//! the dropdown's entries, its names and its notes. Against a fake client, through
//! `common::run`. Behind the `weston-tests` feature.

mod common;

use std::process::ExitCode;
use std::time::Duration;

use gtk::prelude::*;
use odc_app::theme::{Rgb, Tokens};
use odc_app::ui::dropdowns::Dropdown;
use odc_app::ui::window::Window;
use odc_app::ui::{Reason, Refused, Request};
use odc_ipc::{FallStop, Gpu, GpuKind, State, TemperatureUnit};

use common::{
    Check, Look, Picture, Renderer, base, close, distance, find_label, label_texts, near, nearest,
    run_for, save_png, shown, strongest,
};

fn main() -> ExitCode {
    common::run(&CHECKS)
}

const CHECKS: [(&str, Check); 19] = [
    ("the_rows_sit_left_with_their_controls_in_one_column", rows),
    ("every_control_asks_for_its_call", calls),
    (
        "the_unit_sits_after_rotation_and_changes_once_the_service_says_so",
        unit_toggles,
    ),
    ("the_gpu_row_with_one_gpu_and_several", gpu_row),
    ("a_refused_change_shows_the_saved_value_again", refused),
    (
        "the_sentences_the_owner_removed_stay_removed",
        removed_lines,
    ),
    (
        "the_theme_line_sits_under_use_system_theme_in_every_state",
        theme_line_place,
    ),
    ("the_cards_are_6_px_apart", card_gaps),
    (
        "the_default_theme_asks_for_its_calls_and_is_disabled_with_the_system_theme",
        default_theme,
    ),
    (
        "the_space_under_the_last_card_is_the_space_above_the_first",
        page_ends,
    ),
    ("the_scales_and_the_switches_share_one_knob", knob_colours),
    ("the_scales_draw_in_the_theme_s_tokens", scale_tokens),
    ("the_open_list_draws_in_the_theme_s_tokens", gpu_list),
    (
        "a_long_gpu_label_keeps_the_control_s_width_and_its_address",
        two_alike_gpus,
    ),
    (
        "a_title_lines_up_with_the_text_of_its_buttons_or_dropdown",
        titles_on_text,
    ),
    ("the_page_s_end_with_the_startup_card", configuration_end),
    ("keyboard_focus_shows_on_every_kind_of_control", focus_rings),
    (
        "omarchy_s_own_fallbacks_and_a_given_pressed_colour_and_state_widths",
        fallbacks_configuration,
    ),
    ("the_page_saved_as_a_picture", picture_file),
];

// The rows (Rows): each label block and its control side by side, 24 px apart, left-aligned;
// the controls of every card start at one x, with or without the GPU row; a long hint wraps at
// its 28 characters; the switches are 32 x 18 and the scales' knobs 16; the Startup card's label block shares the
// group's width on the page and has its own on the off screen.
fn rows(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(with(|_| {}));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(250));
    let page = window.config_page().cards().clone();
    let place = |widget: &gtk::Widget| {
        widget
            .compute_bounds(&page)
            .expect("the widget has a place")
    };
    let parent = |name: &str| {
        find::<gtk::Widget>(&window, name)
            .parent()
            .expect("a parent")
    };
    // Each row's control: the box around the toggles, the dropdown's box, the switch, the scale.
    let controls: Vec<(&str, gtk::Widget)> = vec![
        ("Rotation", parent("Rotation 0°")),
        ("Temperature unit", parent("Celsius")),
        ("GPU", parent("GPU")),
        ("Peak dots", find::<gtk::Widget>(&window, "Peak dots")),
        ("Bar fall", find::<gtk::Widget>(&window, "Bar fall")),
        ("Peak fall", find::<gtk::Widget>(&window, "Peak fall")),
        (
            "Start at boot",
            find::<gtk::Widget>(&window, "Start at boot"),
        ),
    ];
    let x_of = |name: &str| place(&controls.iter().find(|(n, _)| *n == name).expect(name).1).x();
    for (name, control) in &controls {
        let block = control.prev_sibling().expect(name);
        let (block_box, control_box) = (place(&block), place(control));
        let gap = control_box.x() - (block_box.x() + block_box.width());
        assert!(
            (gap - 24.0).abs() <= 1.0,
            "{name}: {gap} px between label and control"
        );
        assert!(!control.hexpands(), "{name} doesn't expand");
    }
    let x0 = x_of("Rotation");
    for (name, _) in &controls {
        assert!(
            (x_of(name) - x0).abs() <= 1.0,
            "{name} starts at {}, not at {x0}",
            x_of(name)
        );
    }
    // A hint wraps at 28 characters (Rows): the Peak dots', the one row with a hint under its
    // title now that the owner removed the others (2026-11-19). Its text fits a line at that
    // width, so the rule is checked on the label, not on a count of lines.
    let hint = find::<gtk::Widget>(&window, "Peak dots")
        .prev_sibling()
        .and_then(|block| block.last_child())
        .and_then(|w| w.downcast::<gtk::Label>().ok())
        .expect("the Peak dots' hint");
    assert_eq!(hint.text(), "A dot above each bar that falls slowly");
    assert!(hint.wraps());
    assert_eq!((hint.width_chars(), hint.max_width_chars()), (28, 28));
    // The scales' knobs are round and 16 px, and the bars keep their 4 px (The scales' knobs).
    for name in ["Bar fall", "Peak fall"] {
        let scale = find::<gtk::Scale>(&window, name);
        let (start, end) = scale.slider_range();
        assert_eq!(end - start, 16, "{name}: the knob");
        assert_eq!(scale.range_rect().height(), 4, "{name}: the bar");
    }
    // Each switch is level with the top of its label block (owner, 2026-11-22), the Peak dots' one
    // too, whose block is taller than the switch because of the hint under its title.
    for name in ["Use system theme", "Peak dots", "Start at boot"] {
        let switch = find::<gtk::Switch>(&window, name);
        let block = switch.prev_sibling().expect("a label block");
        let (switch_box, block_box) = (place(switch.upcast_ref()), place(&block));
        assert!(
            (switch_box.y() - block_box.y()).abs() <= 1.0,
            "{name}: the switch's top {} and the block's {}",
            switch_box.y(),
            block_box.y()
        );
    }
    let peaks = find::<gtk::Switch>(&window, "Peak dots");
    let block = peaks.prev_sibling().expect("the Peak dots' block");
    assert!(
        place(&block).height() > place(peaks.upcast_ref()).height() + 8.0,
        "the hint makes the block taller than the switch, so centring would show"
    );
    // The switches.
    for name in ["Peak dots", "Start at boot"] {
        let switch = find::<gtk::Switch>(&window, name);
        // The outside size, border included: `width()` is the content box, 2 px less.
        let bounds = place(switch.upcast_ref());
        assert_eq!((bounds.width(), bounds.height()), (32.0, 18.0), "{name}");
    }
    // The Startup card's block: the group's width here, its own on the off screen.
    let startup_block = |window: &Window| {
        window
            .startup()
            .switch()
            .parent()
            .and_then(|row| row.first_child())
            .expect("the Startup row's block")
    };
    let group_width = place(&controls[0].1.prev_sibling().expect("a block")).width();
    let on_page = startup_block(&window).width() as f32;
    assert!(
        (on_page - group_width).abs() <= 1.0,
        "{on_page} px on the page, the group {group_width}"
    );
    // The same columns without the GPU row.
    window.state(base());
    run_for(Duration::from_millis(250));
    assert!(
        window.config_page().gpu_row().is_none(),
        "one GPU: no GPU row"
    );
    for (name, control) in controls.iter().filter(|(n, _)| *n != "GPU") {
        let moved = place(control).x();
        assert!((moved - x0).abs() <= 1.0, "{name} moved to {moved}");
    }
    close(window);
}

// The temperature unit is a row of the Display card after Rotation, with the same kind of
// control; a toggle asks for its unit and shows it once the service's state says so.
fn unit_toggles(app: &gtk::Application) {
    let (window, asked) = shown(app);
    window.state(with(|_| {}));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(100));
    let toggle = |name: &str| find::<gtk::ToggleButton>(&window, name);
    // Rotation first, then the unit, then the GPU, each below the one before.
    let card = find::<gtk::Box>(&window, "Display settings");
    let top = |widget: &gtk::Widget| {
        widget
            .compute_bounds(&card)
            .map(|b| b.y())
            .expect("the widget has a place")
    };
    let rotation = top(toggle("Rotation 0°").upcast_ref());
    let unit = top(toggle("Celsius").upcast_ref());
    let gpu = top(find::<gtk::Widget>(&window, "GPU").upcast_ref());
    assert!(rotation < unit && unit < gpu, "{rotation} {unit} {gpu}");

    asked.borrow_mut().clear();
    toggle("Fahrenheit").emit_clicked();
    run_for(Duration::from_millis(20));
    assert_eq!(
        *asked.borrow(),
        [Request::SetTemperatureUnit(TemperatureUnit::Fahrenheit)]
    );
    assert_eq!(window.config_page().unit_shown(), TemperatureUnit::Celsius);
    window.state(with(|s| {
        s.temperature_unit = Some(TemperatureUnit::Fahrenheit)
    }));
    assert_eq!(
        window.config_page().unit_shown(),
        TemperatureUnit::Fahrenheit
    );
    assert_eq!(
        asked.borrow().len(),
        1,
        "the service's own change asks for nothing"
    );
    toggle("Fahrenheit").emit_clicked();
    run_for(Duration::from_millis(20));
    assert_eq!(asked.borrow().len(), 1, "the unit already shown");
    close(window);
}

// Made-up GPUs (AGENTS.md rule 10), in the service's order.
/// The sentences the owner took off the Configuration page (2026-11-19: Tasks 19 to 24 of Phase
/// 11a) and the words each began with: none of them is on the page, in any card.
const REMOVED: [(&str, &str); 5] = [
    ("Dark or light", "the Appearance row's old title (Task 47)"),
    (
        "Turning on",
        "Start at boot's changing line (Task 33), which no state shows on this page",
    ),
    ("except Dancer", "the Music card's closing sentence"),
    ("Turns the picture clockwise", "the Rotation row's hint"),
    (
        "Used wherever the display shows",
        "the Temperature unit row's hint",
    ),
];

// The page holds none of the sentences the owner removed.
fn removed_lines(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(with(|_| {}));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(250));
    let mut texts = Vec::new();
    label_texts(window.config_page().widget().upcast_ref(), &mut texts);
    for (words, what) in REMOVED {
        assert!(
            texts.iter().all(|t| !t.contains(words)),
            "{what} is back: {texts:?}"
        );
    }
    close(window);
}

// The cards are 6 px apart, one under the other (owner, 2026-11-19: 18 before; 2026-11-22: 10
// before): the gap between a card and the next, and nothing else of the page's margins.
fn card_gaps(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(with(|_| {}));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(250));
    let page = window.config_page().cards().clone();
    let place = |name: &str| {
        find::<gtk::Widget>(&window, name)
            .compute_bounds(&page)
            .map(|b| (b.y(), b.y() + b.height()))
            .unwrap_or_else(|| panic!("{name} has a place"))
    };
    let names = [
        "Theme settings",
        "Display settings",
        "Music settings",
        "Startup settings",
    ];
    for pair in names.windows(2) {
        let (above, below) = (place(pair[0]), place(pair[1]));
        assert_eq!(
            below.0 - above.1,
            6.0,
            "{} to {}: {above:?}, {below:?}",
            pair[0],
            pair[1]
        );
    }
    close(window);
}

// The Theme card's Default Theme (owner, 2026-11-22; Phase 11a Task 50): Appearance, Window
// Opacity and Window Corners, with a heading, as a child of the Theme card. Each control asks for
// its call with the right argument and shows the service's saved value until it confirms; all of
// it, the heading included, is disabled while the system's theme is followed and enabled when it
// isn't.
fn default_theme(app: &gtk::Application) {
    use odc_ipc::{WindowCorners, WindowOpacity};
    let (window, asked) = shown(app);
    let own = |s: &mut State| {
        s.use_system_theme = Some(false);
        s.window_opacity = Some(WindowOpacity::Glassy);
        s.window_corners = Some(WindowCorners::Sharp);
    };
    window.state(with(own));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(250));
    // The saved values shown, the group enabled, its heading a child of the Theme card.
    assert_eq!(
        window.config_page().default_theme_shown(),
        (
            true,
            Some(WindowOpacity::Glassy),
            Some(WindowCorners::Sharp)
        )
    );
    let group = find::<gtk::Widget>(&window, "Default Theme");
    let theme = find::<gtk::Widget>(&window, "Theme settings");
    assert!(group.is_ancestor(&theme), "a child of the Theme card");
    let toggle = |name: &str| find::<gtk::ToggleButton>(&window, name);
    // Each press asks its call once, with its word; the saved button stays pressed.
    asked.borrow_mut().clear();
    toggle("Transparent window").emit_clicked();
    run_for(Duration::from_millis(20));
    assert_eq!(
        taken(&asked),
        [Request::SetWindowOpacity(WindowOpacity::Transparent)]
    );
    assert!(toggle("Glassy window").is_active(), "the saved one shown");
    toggle("Rounded corners").emit_clicked();
    run_for(Duration::from_millis(20));
    assert_eq!(
        taken(&asked),
        [Request::SetWindowCorners(WindowCorners::Rounded)]
    );
    assert!(toggle("Sharp corners").is_active());
    // The service's answer moves them, and asks nothing; the saved word again asks nothing.
    window.state(with(|s| {
        own(s);
        s.window_opacity = Some(WindowOpacity::Transparent);
        s.window_corners = Some(WindowCorners::Rounded);
    }));
    assert_eq!(
        window.config_page().default_theme_shown(),
        (
            true,
            Some(WindowOpacity::Transparent),
            Some(WindowCorners::Rounded)
        )
    );
    assert!(
        taken(&asked).is_empty(),
        "the service's own change asks nothing"
    );
    toggle("Transparent window").emit_clicked();
    toggle("Rounded corners").emit_clicked();
    run_for(Duration::from_millis(20));
    assert!(taken(&asked).is_empty(), "the saved words ask nothing");
    // The system's theme followed (an Omarchy theme found, "Use system theme" on): the heading
    // and the rows are disabled together, each button says why, and the saved words still show.
    window.omarchy_theme(Some(odc_app::theme::Tokens::default_theme(true)));
    window.state(with(|s| {
        s.use_system_theme = Some(true);
        s.window_opacity = Some(WindowOpacity::Glassy);
        s.window_corners = Some(WindowCorners::Sharp);
    }));
    run_for(Duration::from_millis(250));
    assert_eq!(
        window.config_page().default_theme_shown(),
        (
            false,
            Some(WindowOpacity::Glassy),
            Some(WindowCorners::Sharp)
        )
    );
    // The heading and the three titles are disabled (the disabled colour, never `muted`, the
    // hints'), with the buttons insensitive; each control, and not only the box (the design's
    // D70), and the group itself still takes no insensitivity.
    let disabled = |widget: &gtk::Widget| {
        assert!(!widget.has_css_class("muted"), "never the hints' colour");
        widget.has_css_class("disabled")
    };
    let heading = group.first_child().expect("the heading");
    assert!(disabled(&heading), "the heading is disabled");
    assert!(group.is_sensitive());
    for name in ["Appearance", "Window Opacity", "Window Corners"] {
        let title = find::<gtk::Widget>(&window, name)
            .parent()
            .and_then(|line| line.first_child())
            .and_then(|block| block.first_child())
            .expect("a title");
        assert!(disabled(&title), "{name}'s title is disabled");
    }
    for name in [
        "Dark theme",
        "Opaque window",
        "Transparent window",
        "Glassy window",
        "Sharp corners",
        "Rounded corners",
    ] {
        assert!(!toggle(name).is_sensitive(), "{name}");
        assert_eq!(
            window.names().description(name).as_deref(),
            Some("Set by the system theme."),
            "{name}"
        );
    }
    // Turned off, they are enabled again, and the heading is no longer disabled.
    window.state(with(|s| s.use_system_theme = Some(false)));
    run_for(Duration::from_millis(250));
    assert!(window.config_page().default_theme_shown().0);
    assert!(!disabled(&heading));
    close(window);
}

// The page has as much room under its last card as from its top to its first card (owner,
// 2026-11-22): the page bar's 12, 32 and 18, and the content's 6, 68 px, under the Startup card
// too.
fn page_ends(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(with(|_| {}));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(300));
    let page = window.config_page().widget().clone();
    let scroller = window.config_page().scroller();
    let place = |widget: &gtk::Widget| widget.compute_bounds(&page).expect("a place in the page");
    // Above: from the page's top to the first card, with the page scrolled to its top.
    scroller.vadjustment().set_value(0.0);
    run_for(Duration::from_millis(50));
    let above = place(&find::<gtk::Widget>(&window, "Theme settings")).y();
    // Below: from the last card's foot to the scroller's foot, with the page scrolled to its end
    // (the test's window may be shorter than the page, which scrolls).
    let adjustment = scroller.vadjustment();
    adjustment.set_value(adjustment.upper() - adjustment.page_size());
    run_for(Duration::from_millis(50));
    let last = place(&find::<gtk::Widget>(&window, "Startup settings"));
    let foot = place(scroller.upcast_ref());
    let below = (foot.y() + foot.height()) - (last.y() + last.height());
    assert!(
        (above - 68.0).abs() <= 1.0 && (below - 68.0).abs() <= 1.0,
        "{above} px above the first card, {below} under the last"
    );
    close(window);
}

// The line that says which theme is used sits directly under the Use system theme row and above
// Appearance, in every state of the card (owner, 2026-11-19; it was at the card's foot).
fn theme_line_place(app: &gtk::Application) {
    let (window, _) = shown(app);
    // The page opens once the service has answered.
    window.state(with(|_| {}));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    for (what, state) in [
        ("the system's theme, followed", with(|_| {})),
        (
            "OpenDeepCool's own dark theme",
            with(|s| s.use_system_theme = Some(false)),
        ),
        (
            "OpenDeepCool's own light theme",
            with(|s| {
                s.use_system_theme = Some(false);
                s.dark_theme = Some(false);
            }),
        ),
    ] {
        window.state(state);
        run_for(Duration::from_millis(250));
        let page = window.config_page().cards().clone();
        let place = |name: &str| {
            find::<gtk::Widget>(&window, name)
                .compute_bounds(&page)
                .map(|b| (b.y(), b.y() + b.height()))
                .unwrap_or_else(|| panic!("{name} has a place"))
        };
        let (switch, line, dark) = (
            place("Use system theme"),
            place("Theme status"),
            place("Dark theme"),
        );
        assert!(
            switch.1 <= line.0 + 1.0 && line.1 <= dark.0 + 1.0,
            "{what}: the switch {switch:?}, the line {line:?}, the toggles {dark:?}"
        );
        // The line is as far under its title as a hint is under its title (owner, 2026-11-22):
        // the label block's 2 px, here and in the Peak dots' row.
        let gap_under_title = |control: &str, under: &str| {
            let title = find::<gtk::Widget>(&window, control)
                .prev_sibling()
                .and_then(|block| block.first_child())
                .expect("the row's title");
            let (title_at, under_at) = (
                title.compute_bounds(&page).expect("a place"),
                find::<gtk::Widget>(&window, under)
                    .compute_bounds(&page)
                    .expect("a place"),
            );
            under_at.y() - (title_at.y() + title_at.height())
        };
        let theme_gap = gap_under_title("Use system theme", "Theme status");
        let hint_gap = {
            let peaks = find::<gtk::Widget>(&window, "Peak dots");
            let block = peaks.prev_sibling().expect("the block");
            let (title, hint) = (
                block.first_child().expect("the title"),
                block.last_child().expect("the hint"),
            );
            let (t, h) = (
                title.compute_bounds(&page).expect("a place"),
                hint.compute_bounds(&page).expect("a place"),
            );
            h.y() - (t.y() + t.height())
        };
        assert!(
            (theme_gap - hint_gap).abs() <= 0.5 && (theme_gap - 2.0).abs() <= 0.5,
            "{what}: {theme_gap} px under the Use system theme title, {hint_gap} under Peak dots'"
        );
    }
    close(window);
}

fn gpus() -> Vec<Gpu> {
    let gpu = |pci: &str, kind, has_rule| Gpu {
        pci: pci.to_owned(),
        driver: "contosogpu".to_owned(),
        kind,
        vendor: 0x0a0a,
        device: 0x0001,
        has_rule,
    };
    vec![
        gpu("0000:0a:00.0", GpuKind::Dedicated, true),
        gpu("0000:00:02.0", GpuKind::Integrated, true),
        gpu("0000:07:00.0", GpuKind::Unknown, false),
    ]
}

fn with(change: impl FnOnce(&mut State)) -> State {
    let mut state = base();
    state.gpus = Some(gpus());
    state.gpu_in_use = Some("0000:0a:00.0".to_owned());
    change(&mut state);
    state
}

fn find<T: IsA<gtk::Widget>>(window: &Window, name: &str) -> T {
    window
        .names()
        .find(name)
        .and_then(|w| w.downcast::<T>().ok())
        .unwrap_or_else(|| panic!("{name}"))
}

/// What the window asked since the last call.
fn taken(asked: &common::Log<Request>) -> Vec<Request> {
    asked.borrow_mut().drain(..).collect()
}

/// Picks `position` as a user would, and lets GTK settle.
fn pick(dropdown: &Dropdown, position: u32) {
    dropdown.widget().set_selected(position);
    run_for(Duration::from_millis(30));
}

// Each rotation, each GPU entry and Automatic, the switch and each scale's stops: the right call with the right argument, once, and the saved value shown until
// the service says otherwise.
fn calls(app: &gtk::Application) {
    let (window, asked) = shown(app);
    window.state(with(|s| s.chosen_gpu = Some("0000:00:02.0".to_owned())));
    taken(&asked);
    let page = window.config_page();

    for (r, name) in [
        (1, "Rotation 90°"),
        (2, "Rotation 180°"),
        (3, "Rotation 270°"),
    ] {
        find::<gtk::ToggleButton>(&window, name).set_active(true);
        run_for(Duration::from_millis(10));
        assert_eq!(taken(&asked), [Request::SetRotation(r)], "{name}");
        assert_eq!(page.shown().0, 0, "the saved rotation still shows");
    }

    // The GPU list: Automatic, then the GPUs, the one without a rule last.
    let pcis = ["", "0000:0a:00.0", "0000:00:02.0", "0000:07:00.0"];
    assert_eq!(page.gpu().chosen(), Some(2));
    for (position, pci) in pcis.iter().enumerate() {
        pick(page.gpu(), position as u32);
        let want: Vec<Request> = if position == 2 {
            Vec::new()
        } else {
            vec![Request::ChooseGpu((*pci).to_owned())]
        };
        assert_eq!(taken(&asked), want, "GPU entry {position}");
        assert_eq!(
            page.gpu().widget().selected(),
            2,
            "the saved GPU still shows"
        );
    }

    // The peak dots: the call, and the switch's state kept until confirmed.
    let peaks = find::<gtk::Switch>(&window, "Peak dots");
    peaks.set_active(false);
    run_for(Duration::from_millis(10));
    assert_eq!(taken(&asked), [Request::SetMusicPeaks(false)]);
    assert!(peaks.state(), "the saved state");

    // The falls: each new stop once, the saved one never.
    let bar = find::<gtk::Scale>(&window, "Bar fall");
    for (value, want) in [
        (4.0, vec![Request::SetMusicBarFall(FallStop::Faster)]),
        (4.0, vec![]),
        (2.0, vec![]),
        (0.0, vec![Request::SetMusicBarFall(FallStop::Slower)]),
        (3.0, vec![Request::SetMusicBarFall(FallStop::Fast)]),
    ] {
        bar.set_value(value);
        assert_eq!(taken(&asked), want, "bar fall at {value}");
    }
    let peak = find::<gtk::Scale>(&window, "Peak fall");
    peak.set_value(2.0);
    assert_eq!(
        taken(&asked),
        [Request::SetMusicPeakFall(FallStop::Moderate)]
    );

    // The service confirms: every control shows the new values, asking for nothing.
    window.state(with(|s| {
        s.chosen_gpu = Some("0000:07:00.0".to_owned());
        s.rotation = Some(2);
        s.music_peaks = Some(false);
        s.music_bar_fall = Some(FallStop::Fast);
        s.music_peak_fall = Some(FallStop::Moderate);
    }));
    run_for(Duration::from_millis(30));
    assert_eq!(page.shown(), (2, false, 3.0, 2.0));
    assert_eq!(page.gpu().chosen(), Some(3));
    assert!(!peaks.state());
    assert_eq!(
        taken(&asked),
        [],
        "showing the service's state asks for nothing"
    );
    close(window);
}

// One GPU: no GPU row. Several: Automatic first and chosen, the line naming the GPU it reads;
// a GPU without a reading rule in use: the hint and its note.
fn gpu_row(app: &gtk::Application) {
    let (window, _) = shown(app);
    let page = window.config_page();
    window.state(with(|s| s.gpus = Some(gpus()[..1].to_vec())));
    assert_eq!(page.gpu_row(), None);
    window.state(with(|_| {}));
    assert_eq!(
        page.gpu_row(),
        Some((
            Some("Using Dedicated · contosogpu · 0000:0a:00.0.".to_owned()),
            None
        ))
    );
    let labels: Vec<String> = page.gpu().entries().into_iter().map(|e| e.label).collect();
    assert_eq!(
        labels,
        [
            "Automatic",
            "Dedicated · contosogpu · 0000:0a:00.0",
            "Integrated · contosogpu · 0000:00:02.0",
            "Unknown type · contosogpu · 0000:07:00.0"
        ]
    );
    assert_eq!(page.gpu().button_text(), "Automatic");
    assert_eq!(
        window.names().description("GPU").as_deref(),
        Some("Using Dedicated · contosogpu · 0000:0a:00.0")
    );
    window.state(with(|s| s.gpu_in_use = Some("0000:07:00.0".to_owned())));
    assert_eq!(
        page.gpu_row(),
        Some((
            Some("Using Unknown type · contosogpu · 0000:07:00.0.".to_owned()),
            Some("No reading for this GPU's driver: the GPU options are unavailable.".to_owned())
        ))
    );
    assert_eq!(page.gpu().entries()[3].note, "no readings");
    close(window);
}

// A refused change: the scale, the rotation and the dropdown show the saved values again.
fn refused(app: &gtk::Application) {
    let (window, asked) = shown(app);
    window.state(with(|_| {}));
    taken(&asked);
    let page = window.config_page();
    find::<gtk::Scale>(&window, "Bar fall").set_value(4.0);
    assert_eq!(taken(&asked), [Request::SetMusicBarFall(FallStop::Faster)]);
    assert_eq!(page.shown().2, 4.0, "the scale follows the drag");
    window.refusal(Refused::Change, &Reason::NotAuthorized);
    run_for(Duration::from_millis(30));
    assert_eq!(page.shown().2, 2.0, "back to Moderate");
    // Asking for the same stop again, after the refusal, asks again.
    find::<gtk::Scale>(&window, "Bar fall").set_value(4.0);
    assert_eq!(taken(&asked), [Request::SetMusicBarFall(FallStop::Faster)]);
    close(window);
}

// The knob of a scale is the colour of a switch's knob, on and off (owner, 2026-11-22): the
// theme's foreground, read from the pixels GTK draws, since a stock gradient or border would
// show nowhere else. The test theme's tokens are `Tokens::default_theme(true)`.
fn knob_colours(app: &gtk::Application) {
    let tokens = odc_app::theme::Tokens::default_theme(true);
    let (window, _) = shown(app);
    window.state(with(|s| s.music_peaks = Some(true)));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(300));
    // The page is taller than the test's window: scroll to its end, where the Music card is, so
    // the controls are in the picture.
    let adjustment = window.config_page().scroller().vadjustment();
    adjustment.set_value(adjustment.upper() - adjustment.page_size());
    run_for(Duration::from_millis(100));
    let root = window.widget().clone();
    let renderer = Renderer::new();
    let bounds = |widget: &gtk::Widget| widget.compute_bounds(&root).expect("a place");
    // A switch is 32 x 18 with a 14 px knob: at the right end when on, the left when off.
    let peaks = find::<gtk::Switch>(&window, "Peak dots");
    let place = bounds(peaks.upcast_ref());
    let picture = Picture::of(&renderer.0, &root);
    let on = picture.at((place.x() + 24.0) as i32, (place.y() + 9.0) as i32);
    assert!(near(on, tokens.fg), "the on switch's knob is {on:?}");
    window.state(with(|s| s.music_peaks = Some(false)));
    run_for(Duration::from_millis(300));
    let picture = Picture::of(&renderer.0, &root);
    let off = picture.at((place.x() + 8.0) as i32, (place.y() + 9.0) as i32);
    assert!(near(off, tokens.fg), "the off switch's knob is {off:?}");
    // A scale's knob is a disc of about 200 px in the theme's foreground: that many pixels of the
    // scale's area have its colour (the bar is the accent, the marks and the ring are not).
    for name in ["Bar fall", "Peak fall"] {
        let scale = find::<gtk::Scale>(&window, name);
        let place = bounds(scale.upcast_ref());
        let (left, top) = (place.x() as i32, place.y() as i32);
        let mut count = 0;
        for y in 0..place.height() as i32 {
            for x in 0..place.width() as i32 {
                if near(picture.at(left + x, top + y), tokens.fg) {
                    count += 1;
                }
            }
        }
        assert!(
            (120..=260).contains(&count),
            "{name}: {count} px of the foreground colour, a 16 px knob has about 200"
        );
    }
    drop(renderer);
    close(window);
}

/// The bounds in `root` of `widget`'s first descendant whose CSS node is `name` (a scale's
/// `trough` or `slider`, GTK's own children).
fn part(widget: &gtk::Widget, name: &str, root: &impl IsA<gtk::Widget>) -> gtk::graphene::Rect {
    fn find_node(widget: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
        let mut child = widget.first_child();
        while let Some(next) = child {
            if next.css_name() == name {
                return Some(next);
            }
            if let Some(found) = find_node(&next, name) {
                return Some(found);
            }
            child = next.next_sibling();
        }
        None
    }
    find_node(widget, name)
        .unwrap_or_else(|| panic!("no {name}"))
        .compute_bounds(root)
        .expect("a place")
}

/// The Configuration page shown in `look`, scrolled to its end, where the Music card's scales are.
fn at_page_end(window: &Window, look: Look) {
    look.show(window, with(|_| {}));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(300));
    let adjustment = window.config_page().scroller().vadjustment();
    adjustment.set_value(adjustment.upper() - adjustment.page_size());
    run_for(Duration::from_millis(150));
}

// The scales in the theme's tokens (design, D57), in Dusk, Snowday and the two made-up
// Omarchy-like themes: the middle of each scale's filled bar is the accent, not GTK's selection
// colour; the "Moderate" mark is the theme's muted, not GTK's 55 per cent of the text, which is the
// disabled colour in a light theme; and a focused scale has the app's ring around its box and no
// second one, GTK's own on the trough, 10 px out.
fn scale_tokens(app: &gtk::Application) {
    let (window, _) = shown(app);
    let root = window.widget().clone();
    for look in Look::ALL {
        at_page_end(&window, look);
        let t = look.tokens();
        let renderer = Renderer::new();
        let picture = Picture::of(&renderer.0, &root);
        scales_drawn(&window, look, &picture);
        drop(renderer);
        // A focused scale, focus shown as after a key: the app's 2 px ring, 2 px outside the box,
        // and nothing above the trough but the card where GTK's own ring would be.
        root.set_focus_visible(true);
        for name in ["Bar fall", "Peak fall"] {
            let scale = find::<gtk::Scale>(&window, name);
            scale.grab_focus();
            run_for(Duration::from_millis(150));
            let renderer = Renderer::new();
            let picture = Picture::of(&renderer.0, &root);
            one_ring(
                &picture,
                scale.upcast_ref(),
                &root,
                t,
                &format!("{look:?}, {name}"),
            );
            drop(renderer);
        }
        root.set_focus_visible(false);
        WidgetExt::activate_action(window.widget(), "win.back", None).expect("back");
    }
    close(window);
}

/// A focused scale has the app's ring, the accent 2 px outside its box half way along its top, and
/// nothing above its trough but the card where GTK's own ring would stand, 10 px out from the
/// trough inside the scale's 12 px padding (D57).
fn one_ring(
    picture: &Picture,
    scale: &gtk::Widget,
    root: &gtk::ApplicationWindow,
    t: Tokens,
    what: &str,
) {
    let place = scale.compute_bounds(root).expect("a place");
    let (left, top) = (place.x() as i32, place.y() as i32);
    let ring = picture.at(left + place.width() as i32 / 2, top - 3);
    assert!(
        near(ring, t.accent),
        "{what}: the ring 2 px outside the box is {ring:?}, not the accent"
    );
    let trough_top = part(scale, "trough", root).y() as i32;
    let free = left + place.width() as i32 * 3 / 4;
    for y in (trough_top - 14)..(trough_top - 4) {
        if (top - 4..top).contains(&y) {
            // The app's ring and the 2 px between it and the box.
            continue;
        }
        let px = picture.at(free, y);
        assert!(
            distance(px, t.surface) <= 6,
            "{what}: {px:?} at {free},{y}, above the trough, isn't the card: a second ring"
        );
    }
}

/// The scales of the page in `look`'s tokens (D57): every row of each filled bar is the accent,
/// half way between the trough's left end and the knob; the "Moderate" mark is the theme's muted.
fn scales_drawn(window: &Window, look: Look, picture: &Picture) {
    let t = look.tokens();
    let root = window.widget().clone();
    for name in ["Bar fall", "Peak fall"] {
        let scale = find::<gtk::Scale>(window, name);
        let (trough, knob) = (
            part(scale.upcast_ref(), "trough", &root),
            part(scale.upcast_ref(), "slider", &root),
        );
        // Half way between the trough's left end and the knob, every row of the bar: GTK's
        // highlight has a 1 px border of its own colour at the top and the bottom.
        let knob_x = knob.x() + knob.width() / 2.0;
        let bar_x = ((trough.x() + knob_x) / 2.0) as i32;
        for bar_y in (trough.y() as i32)..((trough.y() + trough.height()) as i32) {
            let bar = picture.at(bar_x, bar_y);
            assert!(
                near(bar, t.accent),
                "{look:?}, {name}: the bar at {bar_x},{bar_y} is {bar:?}, not the accent {:?} \
                 (trough {trough:?}, knob {knob:?})",
                t.accent
            );
        }
        let moderate = find_label(scale.upcast_ref(), "Moderate").expect("the Moderate mark");
        let mark = strongest(
            picture,
            moderate.upcast_ref(),
            root.upcast_ref(),
            0,
            t.surface,
        );
        let texts = [("fg", t.fg), ("muted", t.muted), ("disabled", t.disabled())];
        assert_eq!(
            nearest(mark, &texts),
            "muted",
            "{look:?}, {name}: the Moderate mark's strongest pixel is {mark:?}"
        );
    }
}

// The page's end (design, D64, S-3), in Dusk and Snowday: the Music card's scales drawn in the
// theme's tokens (D57) and the Startup card with its "Not fully on" note. Saved for a person to
// look at.
fn configuration_end(app: &gtk::Application) {
    use odc_app::boot::{Boot, Facts, Known, Run, UnitFile};
    let (window, _) = shown(app);
    for (look, name) in [
        (Look::Dusk, "configuration-end-dusk"),
        (Look::Snowday, "configuration-end-snowday"),
    ] {
        window.boot(Boot {
            known: Known::Facts(Facts {
                service_file: UnitFile::Disabled,
                service: Run::Running,
                sound_file: UnitFile::Disabled,
                sound: false,
            }),
            ..Boot::default()
        });
        at_page_end(&window, look);
        assert_eq!(
            window.startup().note().as_deref(),
            Some(
                "Not fully on: the display service runs now, but doesn't start at boot, and the \
                 sound for Music is off. Turn it on to finish."
            )
        );
        let renderer = Renderer::new();
        let picture = Picture::of(&renderer.0, window.widget());
        scales_drawn(&window, look, &picture);
        print!(
            "{}; ",
            save_png(&renderer.0, window.widget(), name).display()
        );
        drop(renderer);
        WidgetExt::activate_action(window.widget(), "win.back", None).expect("back");
    }
    close(window);
}

// Keyboard focus shows (design, D64, S-9), in Dusk and Snowday, as after a key: a tile, a Rotation
// toggle that isn't the group's first, the Peak dots switch and a scale each have the app's ring,
// the accent 2 px outside the box, and no box that holds the control has one (D69); the scale has
// no second ring (D57). Saved for a person to look at, the tile focused and then the scale.
fn focus_rings(app: &gtk::Application) {
    let (window, _) = shown(app);
    let root = window.widget().clone();
    for look in [Look::Dusk, Look::Snowday] {
        let t = look.tokens();
        let suffix = if matches!(look, Look::Dusk) {
            "dusk"
        } else {
            "snowday"
        };
        look.show(&window, with(|_| {}));
        run_for(Duration::from_millis(300));
        // Each control focused in turn, the window drawn with focus hidden and shown: its own
        // ring, and none on a box that holds it (D69).
        let ring_alone = |widget: &gtk::Widget, what: &str| {
            common::ring_alone(&window, widget, t.accent, &format!("{look:?}, {what}"));
        };
        let tile = find::<gtk::Widget>(&window, "Load: GPU");
        ring_alone(&tile, "a tile");
        let renderer = Renderer::new();
        print!(
            "{}; ",
            save_png(&renderer.0, &root, &format!("focus-display-{suffix}")).display()
        );
        drop(renderer);
        WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
        run_for(Duration::from_millis(300));
        for name in ["Rotation 90°", "Peak dots"] {
            ring_alone(&find::<gtk::Widget>(&window, name), name);
        }
        let scale = find::<gtk::Widget>(&window, "Bar fall");
        ring_alone(&scale, "Bar fall");
        let renderer = Renderer::new();
        let picture = Picture::of(&renderer.0, &root);
        one_ring(&picture, &scale, &root, t, &format!("{look:?}, Bar fall"));
        print!(
            "{}; ",
            save_png(&renderer.0, &root, &format!("focus-configuration-{suffix}")).display()
        );
        drop(renderer);
        root.set_focus_visible(false);
        WidgetExt::activate_action(window.widget(), "win.back", None).expect("back");
    }
    close(window);
}

/// The first descendant of `widget` of type `T`.
fn descendant<T: IsA<gtk::Widget>>(widget: &gtk::Widget) -> Option<T> {
    let mut child = widget.first_child();
    while let Some(next) = child {
        if let Ok(found) = next.clone().downcast::<T>() {
            return Some(found);
        }
        if let Some(found) = descendant::<T>(&next) {
            return Some(found);
        }
        child = next.next_sibling();
    }
    None
}

/// `fg` at `alpha` over `bg`, as the renderer blends it.
fn over(fg: Rgb, bg: Rgb, alpha: f64) -> Rgb {
    odc_app::theme::blend(fg, bg, alpha)
}

// What Omarchy's shell reads in `shell.toml` and how it falls back (design, D64, S-15; D70), in the
// third made-up Omarchy-like theme, on the Configuration page with two GPUs, each ±2 per channel:
// (3) an unchosen Rotation toggle in GTK's pressed state is filled with the theme's
// `pressed-color` at `pressed-fill-alpha` over the card, half way between its label and its top;
// (4) one in the hover state has no outline, its border's pixels the hover fill over the card,
// and with keyboard focus shown on it none either, its border's pixels the focus fill over the
// card, with D69's ring 2 px outside; (5) the open list's card has a 2 px border in the accent,
// the list's own fallback at the normal width, and its background 2 px inside. Saved for a person
// to look at: the page, and the open list, which GTK draws on a surface of its own.
fn fallbacks_configuration(app: &gtk::Application) {
    let (window, _) = shown(app);
    let root = window.widget().clone();
    let look = Look::Fallbacks;
    let t = look.tokens();
    let (shell, colours) = (common::FALLBACK_SHELL, common::FAINT_DARK_COLORS);
    let card = common::given(colours, "lighter_background");
    look.show(&window, two_gpus());
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    window.config_page().scroller().vadjustment().set_value(0.0);
    run_for(Duration::from_millis(300));
    let place = |widget: &gtk::Widget| widget.compute_bounds(&root).expect("a place");
    let between = |picture: &Picture, toggle: &gtk::Widget| {
        let (box_at, label) = (
            place(toggle),
            place(&toggle.first_child().expect("its label")),
        );
        picture.at(
            (box_at.x() + box_at.width() / 2.0) as i32,
            ((box_at.y() + label.y()) / 2.0) as i32,
        )
    };
    let border_rows = |picture: &Picture, toggle: &gtk::Widget| {
        let b = place(toggle);
        [0, 1].map(|dy| picture.at((b.x() + b.width() / 2.0) as i32, b.y() as i32 + dy))
    };
    let draw = || {
        run_for(Duration::from_millis(150));
        let renderer = Renderer::new();
        Picture::of(&renderer.0, &root)
    };
    // (3) Pressed.
    let pressed = find::<gtk::Widget>(&window, "Rotation 90°");
    pressed.set_state_flags(gtk::StateFlags::ACTIVE, false);
    let want = over(
        common::given(shell, "pressed-color"),
        card,
        common::given_alpha(shell, "pressed-fill-alpha"),
    );
    let px = between(&draw(), &pressed);
    assert!(
        near(px, want),
        "(3): the pressed toggle is {px:?}, not `pressed-color` at its alpha over the card, {want:?}"
    );
    pressed.unset_state_flags(gtk::StateFlags::ACTIVE);
    // (4) Hovered, then focused with focus shown.
    let other = find::<gtk::Widget>(&window, "Rotation 180°");
    other.set_state_flags(gtk::StateFlags::PRELIGHT, false);
    let hover = over(
        common::given(shell, "hover-cursor-color"),
        card,
        common::given_alpha(shell, "hover-cursor-fill-alpha"),
    );
    for (row, px) in border_rows(&draw(), &other).into_iter().enumerate() {
        assert!(
            near(px, hover),
            "(4): the hovered toggle's border, row {row}, is {px:?}, not its fill {hover:?}"
        );
    }
    other.unset_state_flags(gtk::StateFlags::PRELIGHT);
    common::ring_alone(&window, &other, t.accent, "(4): the focused toggle");
    let focus = over(
        common::given(shell, "focus-color"),
        card,
        common::given_alpha(shell, "focus-fill-alpha"),
    );
    let renderer = Renderer::new();
    let picture = Picture::of(&renderer.0, &root);
    for (row, px) in border_rows(&picture, &other).into_iter().enumerate() {
        assert!(
            near(px, focus),
            "(4): the focused toggle's border, row {row}, is {px:?}, not its fill {focus:?}"
        );
    }
    print!(
        "{}; ",
        save_png(&renderer.0, &root, "omarchy-fallbacks-configuration").display()
    );
    drop(renderer);
    root.set_focus_visible(false);
    // (5) The open list.
    let dropdown = window.config_page().gpu().widget().clone();
    dropdown.emit_by_name::<()>("activate", &[]);
    run_for(Duration::from_millis(400));
    let popover = descendant::<gtk::Popover>(dropdown.upcast_ref()).expect("a popover");
    assert!(popover.is_mapped(), "the list opened");
    let renderer = Renderer::new();
    let picture = Picture::of(&renderer.0, &popover);
    let contents = part(popover.upcast_ref(), "contents", &popover);
    let x = (contents.x() + contents.width() / 2.0) as i32;
    let accent = common::given(colours, "accent");
    for dy in [0, 1] {
        let px = picture.at(x, contents.y() as i32 + dy);
        assert!(
            near(px, accent),
            "(5): the list's border, row {dy}, is {px:?}, not the accent {accent:?}"
        );
    }
    let inside = picture.at(x, contents.y() as i32 + 2);
    let background = given_popups_background();
    assert!(
        near(inside, background),
        "(5): 2 px inside the list's top is {inside:?}, not its background {background:?}"
    );
    print!(
        "{}; ",
        save_png(&renderer.0, &popover, "omarchy-fallbacks-gpu-list").display()
    );
    popover.popdown();
    run_for(Duration::from_millis(200));
    drop(renderer);
    close(window);
}

/// The third made-up theme's `[popups]` `background`, given in its section (the first
/// `background` of the file is the tooltip's, alike in that theme).
fn given_popups_background() -> Rgb {
    let section = common::FALLBACK_SHELL
        .split("[popups]")
        .nth(1)
        .expect("a [popups] section");
    common::given(section, "background")
}

// GTK's own parts in the theme's tokens (design, D58). The open GPU list, its popover drawn on its
// own, in Dusk, Snowday and the made-up dark Omarchy-like theme: its card is the theme's
// (`--surface` in the own themes; the made-up theme's [popups] background, and its border the
// [hyprland] border the list names), an unchosen row shows the card, and the chosen row is the
// selected fill over it. The pictures are saved for a person to look at. Then the Configuration
// page's scrollbar, with GTK's classic scrollbars: its slider is the controls' border colour over
// the ground.
fn gpu_list(app: &gtk::Application) {
    let (window, _) = shown(app);
    for (look, name) in [
        (Look::Dusk, "gpu-list-dusk"),
        (Look::Snowday, "gpu-list-snowday"),
        (Look::FaintDark, "gpu-list-omarchy-dark"),
    ] {
        let t = look.tokens();
        look.show(&window, with(|_| {}));
        WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
        run_for(Duration::from_millis(300));
        let dropdown = window.config_page().gpu().widget().clone();
        dropdown.emit_by_name::<()>("activate", &[]);
        run_for(Duration::from_millis(400));
        let popover = descendant::<gtk::Popover>(dropdown.upcast_ref()).expect("a popover");
        assert!(popover.is_mapped(), "{look:?}: the list opened");
        let renderer = Renderer::new();
        let picture = Picture::of(&renderer.0, &popover);
        let (width, height) = (popover.width(), popover.height());
        let card = t.popups.bg;
        assert_eq!(card.alpha, 1.0, "{look:?}: an opaque card");
        // The card, inside its left border, half way down.
        let px = picture.at(4, height / 2);
        assert!(
            near(px, card.rgb),
            "{look:?}: the card is {px:?}, not {:?}",
            card.rgb
        );
        let rows = descendant::<gtk::ListView>(popover.upcast_ref()).expect("the list");
        let row = |index: usize| {
            let row = std::iter::successors(rows.first_child(), |w| w.next_sibling())
                .nth(index)
                .expect("a row");
            row.compute_bounds(&popover).expect("a place")
        };
        // Near each row's right end, away from its words: Automatic is chosen.
        let at_end = |b: gtk::graphene::Rect| {
            picture.at(
                (b.x() + b.width()) as i32 - 6,
                (b.y() + b.height() / 2.0) as i32,
            )
        };
        let chosen = at_end(row(0));
        let fill = t.controls.selected_fill;
        let want = over(fill.rgb, card.rgb, fill.alpha);
        assert!(
            near(chosen, want),
            "{look:?}: the chosen row is {chosen:?}, not {want:?}"
        );
        let unchosen = at_end(row(1));
        assert!(
            near(unchosen, card.rgb),
            "{look:?}: an unchosen row is {unchosen:?}, not the card"
        );
        // The card's border, at its left edge, half way down, compared premultiplied: a faint
        // pixel's straight colour is a few levels off.
        let border = picture.rgba(0, height / 2);
        let want = t.popups.border;
        let alpha = f64::from(border[3]) / 255.0;
        let premultiplied = (0..3).all(|i| {
            (f64::from(border[i]) * alpha - f64::from(want.rgb.0[i]) * want.alpha).abs() <= 2.0
        });
        assert!(
            premultiplied && (alpha - want.alpha).abs() < 0.02,
            "{look:?}: the border is {border:?}, not {want:?}"
        );
        print!("{}; ", save_png(&renderer.0, &popover, name).display());
        assert!(width > 300, "{look:?}: the list is {width} px wide");
        popover.popdown();
        run_for(Duration::from_millis(200));
        drop(renderer);
        WidgetExt::activate_action(window.widget(), "win.back", None).expect("back");
    }
    close(window);
    // GTK's classic scrollbars, so the slider is drawn without a pointer over it.
    let settings = gtk::Settings::default().expect("GTK's settings");
    settings.set_gtk_overlay_scrolling(false);
    let (window, _) = shown(app);
    for look in [Look::Dusk, Look::Snowday] {
        let t = look.tokens();
        look.show(&window, with(|_| {}));
        WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
        run_for(Duration::from_millis(400));
        let scroller = window.config_page().scroller();
        assert!(
            scroller.vadjustment().upper() > scroller.vadjustment().page_size(),
            "{look:?}: the page scrolls"
        );
        let renderer = Renderer::new();
        let root = window.widget().clone();
        let picture = Picture::of(&renderer.0, &root);
        let slider = part(scroller.vscrollbar().upcast_ref(), "slider", &root);
        let (x, y) = (
            (slider.x() + slider.width() / 2.0) as i32,
            (slider.y() + slider.height() / 2.0) as i32,
        );
        let px = picture.at(x, y);
        let border = t.controls.normal_border;
        let want = over(border.rgb, t.bg, border.alpha);
        assert!(
            distance(px, want) <= 9,
            "{look:?}: the slider's middle is {px:?}, not {want:?} (slider {slider:?})"
        );
        drop(renderer);
        WidgetExt::activate_action(window.widget(), "win.back", None).expect("back");
    }
    close(window);
    settings.set_gtk_overlay_scrolling(true);
}

/// Two of the made-up GPUs, Automatic chosen.
fn two_gpus() -> State {
    with(|s| s.gpus = Some(gpus()[..2].to_vec()))
}

/// The six rows whose title stands on its control's text (design, D68): each row's name and the
/// name of its control, the toggles' group or the dropdown itself.
const TEXT_ROWS: [&str; 6] = [
    "Appearance",
    "Window Opacity",
    "Window Corners",
    "Rotation",
    "Temperature unit",
    "GPU",
];

/// A row's control, its row and its title label.
fn row_parts(window: &Window, name: &str) -> (gtk::Widget, gtk::Widget, gtk::Widget) {
    let control = window.names().find(name).expect(name);
    // The dropdown stands in its own box with the lines under it; the toggles' group is the
    // row's own child.
    let row = if control.is::<gtk::DropDown>() {
        control.parent().and_then(|b| b.parent())
    } else {
        control.parent()
    }
    .expect("the row");
    let title = row
        .first_child()
        .and_then(|block| block.first_child())
        .expect("the title");
    (control, row, title)
}

/// The lowest pixel row of `widget`'s box that has ink: a pixel further than 60 from the box's
/// top-left pixel, its ground.
fn lowest_ink(picture: &Picture, widget: &gtk::Widget, root: &gtk::Widget) -> i32 {
    let b = widget.compute_bounds(root).expect("a place");
    let (x0, y0) = (b.x() as i32, b.y() as i32);
    let (x1, y1) = ((b.x() + b.width()) as i32, (b.y() + b.height()) as i32);
    let ground = Rgb(picture.at(x0, y0));
    (y0..y1)
        .rev()
        .find(|y| (x0..x1).any(|x| distance(picture.at(x, *y), ground) > 60))
        .unwrap_or_else(|| panic!("no ink in {b:?}"))
}

// A row's title lines up with the text of the button group or dropdown beside it (design, D68;
// the owner's answer to Q-UIX-2), in Dusk and Snowday with two GPUs: each of the six titles is as
// tall as its control and starts where it starts, in its row; the ink of "Rotation" and of "0°",
// and of "GPU" and "Automatic", ends on the same pixel row (the baselines meet); the switch and
// scale rows keep the title's top on the control's (D28). Under a made-up Omarchy-like theme with
// 3 px borders, Rotation's title follows the taller toggles.
fn titles_on_text(app: &gtk::Application) {
    let (window, _) = shown(app);
    let root = window.widget().clone();
    let three = odc_app::theme::theme(
        Some(common::FAINT_DARK_COLORS),
        Some(
            &common::faint_shell(true)
                .replace("normal-border-width = 1", "normal-border-width = 3"),
        ),
    )
    .tokens;
    for look in [Look::Dusk, Look::Snowday, Look::FaintDark] {
        let rows: &[&str] = if matches!(look, Look::FaintDark) {
            window.omarchy_theme(Some(three));
            window.state(State {
                use_system_theme: Some(true),
                ..two_gpus()
            });
            &["Rotation"]
        } else {
            look.show(&window, two_gpus());
            &TEXT_ROWS
        };
        WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
        run_for(Duration::from_millis(300));
        let page = window.config_page().cards().clone();
        println!(
            "{look:?}: the page is {} x {} px",
            page.width(),
            page.height()
        );
        for name in rows {
            let (control, row, title) = row_parts(&window, name);
            let (c, t) = (
                control.compute_bounds(&row).expect("a place"),
                title.compute_bounds(&row).expect("a place"),
            );
            assert_eq!(
                (t.y(), t.height()),
                (c.y(), c.height()),
                "{look:?}, {name}: the title {t:?}, the control {c:?}"
            );
        }
        if !matches!(look, Look::FaintDark) {
            let renderer = Renderer::new();
            let picture = Picture::of(&renderer.0, &root);
            let (_, _, rotation) = row_parts(&window, "Rotation");
            let zero = find::<gtk::Widget>(&window, "Rotation 0°")
                .first_child()
                .expect("its label");
            let (_, _, gpu_title) = row_parts(&window, "GPU");
            let dropdown = window.config_page().gpu().widget().clone();
            let automatic = find_label(dropdown.upcast_ref(), "Automatic").expect("Automatic");
            for (title, text, what) in [
                (&rotation, &zero, "Rotation and 0°"),
                (
                    &gpu_title,
                    automatic.upcast_ref::<gtk::Widget>(),
                    "GPU and Automatic",
                ),
            ] {
                let (a, b) = (
                    lowest_ink(&picture, title, root.upcast_ref()),
                    lowest_ink(&picture, text, root.upcast_ref()),
                );
                assert!(
                    (a - b).abs() <= 1,
                    "{look:?}, {what}: their ink ends at {a} and {b}"
                );
            }
            // The page's top (design, D64, S-2): the GPU row with its "Using …" line, the chosen
            // toggle framed in the accent, as OpenDeepCool's own themes draw it (D67), and no
            // class `omarchy`. Saved for a person to look at.
            assert_eq!(
                window.config_page().gpu_row(),
                Some((
                    Some("Using Dedicated · contosogpu · 0000:0a:00.0.".to_owned()),
                    None
                ))
            );
            let zero = find::<gtk::Widget>(&window, "Rotation 0°")
                .compute_bounds(&root)
                .expect("a place");
            let edge = picture.at((zero.x() + zero.width() / 2.0) as i32, zero.y() as i32);
            let t = look.tokens();
            assert!(
                distance(edge, t.accent) <= 6,
                "{look:?}: the chosen toggle's border is {edge:?}, not the accent"
            );
            assert!(!root.has_css_class("omarchy"), "{look:?}: no class omarchy");
            let name = match look {
                Look::Dusk => "configuration-top-dusk",
                _ => "configuration-top-snowday",
            };
            print!("{}; ", save_png(&renderer.0, &root, name).display());
            drop(renderer);
        }
        // The switch and scale rows keep D28: the title's top on the control's.
        for name in ["Peak dots", "Bar fall"] {
            let (control, row, title) = row_parts(&window, name);
            let (c, t) = (
                control.compute_bounds(&row).expect("a place"),
                title.compute_bounds(&row).expect("a place"),
            );
            assert_eq!(t.y(), c.y(), "{look:?}, {name}: D28");
        }
        WidgetExt::activate_action(window.widget(), "win.back", None).expect("back");
    }
    close(window);
}

// Text never widens a control (design, D62): two alike GPUs with a long made-up product name, one
// chosen by hand, so the button shows its long label. The GPU box keeps the scales' 320 px, and the
// button's label is ellipsized in the middle, its whole text kept for the name. Saved for a person
// to look at.
fn two_alike_gpus(app: &gtk::Application) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(env!("CARGO_CRATE_NAME"));
    std::fs::create_dir_all(&dir).expect("the test's folder");
    let list = dir.join("pci.ids");
    std::fs::write(
        &list,
        "0a0a  Contoso Ltd.\n\
         \t0002  Contoso Chip 99 [Contoso Graphics R9900 Ultra Professional Workstation Edition]\n",
    )
    .expect("a made-up PCI ID list");
    let ((window, _), _) = common::shown_naming(app, list);
    let gpu = |pci: &str| Gpu {
        pci: pci.to_owned(),
        driver: "contosogpu".to_owned(),
        kind: GpuKind::Dedicated,
        vendor: 0x0a0a,
        device: 0x0002,
        has_rule: true,
    };
    Look::Dusk.show(
        &window,
        with(|s| {
            s.gpus = Some(vec![gpu("0000:0a:00.0"), gpu("0000:0b:00.0")]);
            s.chosen_gpu = Some("0000:0b:00.0".to_owned());
            s.gpu_in_use = Some("0000:0b:00.0".to_owned());
        }),
    );
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(300));
    let dropdown = window.config_page().gpu().widget().clone();
    let whole = "Dedicated · Contoso Graphics R9900 Ultra Professional Workstation Edition · \
                 0000:0b:00.0";
    assert_eq!(window.config_page().gpu().button_text(), whole);
    let gpu_box = dropdown.parent().expect("the GPU box");
    assert!(
        (gpu_box.width() - 320).abs() <= 1,
        "the GPU box is {} px wide",
        gpu_box.width()
    );
    // The button's own label (GTK's button also holds a hidden "(None)" label of its own).
    let button = descendant::<gtk::Button>(dropdown.upcast_ref()).expect("the button");
    let label = find_label(button.upcast_ref(), whole).expect("the button's label");
    assert!(label.is_mapped(), "the label shows");
    assert!(label.layout().is_ellipsized(), "the label is ellipsized");
    assert_eq!(label.ellipsize(), gtk::pango::EllipsizeMode::Middle);
    let renderer = Renderer::new();
    print!(
        "{}; ",
        save_png(&renderer.0, window.widget(), "configuration-two-gpus-dusk").display()
    );
    drop(renderer);
    close(window);
}

// The whole window on the Configuration page, saved for a person to look at: several GPUs on
// Automatic.
fn picture_file(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(with(|_| {}));
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(300));
    let renderer = Renderer::new();
    let path = save_png(&renderer.0, window.widget(), "configuration-page");
    assert!(path.exists());
    print!("{}; ", path.display());
    drop(renderer);
    close(window);
}
