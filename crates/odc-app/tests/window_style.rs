//! The window's opacity and corners in a headless weston (Phase 11a Tasks 45 and 51; layer 3;
//! `docs/design/settings-app.md`, Window opacity and corners): the stylesheet of every style loads
//! with no CSS problem (`backdrop-filter` included), the window's ground has the alpha of its mode
//! and a card a denser one while the preview's frame stays solid, the window's corners follow
//! the own theme's choice, and the own light theme draws its tiles as cards and frames the chosen
//! one (Task 61), and the Default Theme section is drawn disabled, in the disabled colour, while
//! the system theme is followed (Task 63). Behind the `weston-tests` feature.

mod common;

use std::process::ExitCode;
use std::time::Duration;

use gtk::prelude::*;
use odc_app::theme::Tokens;
use odc_ipc::{State, WindowCorners, WindowOpacity};

use common::{
    Check, Look, Picture, Renderer, base, close, distance, find_label, near as colour_near,
    nearest, run_for, save_png, shown, strongest,
};
use odc_app::theme::{Rgb, Rgba};
use odc_app::ui::preview;
use odc_protocol::Frame;

fn main() -> ExitCode {
    common::run(&CHECKS)
}

const CHECKS: [(&str, Check); 12] = [
    (
        "no_style_gives_a_css_problem_and_the_glass_rule_is_accepted",
        css_clean,
    ),
    ("the_window_has_the_alpha_of_its_mode", alphas),
    ("the_corners_follow_the_own_theme_s_choice", corners),
    (
        "an_omarchy_theme_s_mode_changes_the_window_and_leaves_its_corners",
        omarchy,
    ),
    (
        "the_own_light_theme_draws_its_tiles_as_cards_and_frames_the_chosen_one",
        own_light_tiles,
    ),
    (
        "the_default_theme_is_drawn_disabled_while_the_system_theme_is_followed",
        default_theme_disabled,
    ),
    (
        "a_row_of_linked_toggles_rounds_only_its_outer_corners",
        linked_corners,
    ),
    ("an_inactive_window_takes_omarchy_s_own_alpha", backdrop),
    (
        "under_an_omarchy_theme_the_chosen_state_is_omarchy_s",
        omarchy_chosen,
    ),
    (
        "an_omarchy_theme_s_keys_and_alphas_are_shown_as_given",
        omarchy_values,
    ),
    (
        "a_theme_switch_leaves_no_old_colour_and_moves_nothing",
        theme_switch,
    ),
    (
        "without_the_picker_s_keys_omarchy_s_own_fallbacks_frame_the_tiles",
        omarchy_fallbacks,
    ),
];

const OPACITIES: [WindowOpacity; 3] = [
    WindowOpacity::Opaque,
    WindowOpacity::Transparent,
    WindowOpacity::Glassy,
];
const ALPHAS: [f64; 3] = [1.0, 0.985, 0.75];

/// The own theme as the service's settings make it, with no system theme to follow.
fn own(opacity: WindowOpacity, corners: WindowCorners) -> State {
    State {
        use_system_theme: Some(false),
        window_opacity: Some(opacity),
        window_corners: Some(corners),
        ..base()
    }
}

/// The alpha of a pixel as a fraction, and whether it's within `slack` of `want`.
fn near(got: u8, want: f64, slack: f64) -> bool {
    (f64::from(got) / 255.0 - want).abs() <= slack
}

// Every theme's stylesheet parses with no problem: the own theme's 12 settings and each mode of
// an Omarchy theme, with the glass rule (`backdrop-filter`) the window's class `glassy` uses.
fn css_clean(app: &gtk::Application) {
    let _ = app;
    let mut sheets = Vec::new();
    for dark in [true, false] {
        for opacity in OPACITIES {
            for corners in [WindowCorners::Sharp, WindowCorners::Rounded] {
                sheets.push((
                    format!("own dark {dark}, {opacity:?}, {corners:?}"),
                    Tokens::default_theme(dark)
                        .with_window(opacity, corners)
                        .css(),
                ));
            }
        }
    }
    for opacity in OPACITIES {
        let omarchy = Tokens {
            opacity,
            corners: None,
            radius: 0,
            radius_box: 0,
            ..Tokens::default_theme(true)
        };
        sheets.push((format!("Omarchy, {opacity:?}"), omarchy.css()));
    }
    for (what, css) in sheets {
        let provider = gtk::CssProvider::new();
        let problems = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = std::rc::Rc::clone(&problems);
        provider.connect_parsing_error(move |_, section, error| {
            seen.borrow_mut()
                .push(format!("{error} at {}", section.start_location().lines()));
        });
        provider.load_from_string(&css);
        assert!(
            problems.borrow().is_empty(),
            "{what}: {:?}",
            problems.borrow()
        );
    }
}

// The ground, a card and the preview's frame in each of the three modes, from the pixels GTK
// draws: the ground has the mode's alpha (the preview column paints none of its own), a card a
// denser alpha (its plate over the ground), and the preview's frame is solid in every mode.
fn alphas(app: &gtk::Application) {
    let (window, _) = shown(app);
    for (opacity, alpha) in OPACITIES.into_iter().zip(ALPHAS) {
        window.state(own(opacity, WindowCorners::Rounded));
        WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
        run_for(Duration::from_millis(300));
        let renderer = Renderer::new();
        let w = window.widget();
        let picture = Picture::of(&renderer.0, w);
        let place = |widget: &gtk::Widget| widget.compute_bounds(w).expect("a place");
        // The ground: the preview column's foot, outside the picture and the status items.
        let ground = picture.rgba(20, w.height() - 20);
        assert!(
            near(ground[3], alpha, 0.012),
            "{opacity:?}: the ground's alpha is {} of 255, want {alpha}",
            ground[3]
        );
        // A card, at its top-left corner inside its padding: the plate over the ground.
        let card = place(
            &window
                .names()
                .find("Theme settings")
                .expect("the Theme card"),
        );
        let on_card = picture.rgba(card.x() as i32 + 6, card.y() as i32 + 6);
        let want = 1.0 - (1.0 - alpha) * (1.0 - alpha);
        assert!(
            near(on_card[3], want, 0.012),
            "{opacity:?}: a card's alpha is {} of 255, want {want}",
            on_card[3]
        );
        // The preview's frame is solid in every mode.
        let frame = place(
            window
                .names()
                .find("Cooler display preview")
                .and_then(|p| p.parent())
                .expect("the frame")
                .upcast_ref(),
        );
        let in_frame = picture.rgba(frame.x() as i32 + 3, frame.y() as i32 + 3);
        assert_eq!(
            in_frame[3], 255,
            "{opacity:?}: the preview's frame is solid"
        );
        // The glass rule is the window's class, only in Glassy.
        assert_eq!(
            w.has_css_class("glassy"),
            opacity == WindowOpacity::Glassy,
            "{opacity:?}"
        );
        drop(renderer);
    }
    close(window);
}

// The window's top-left corner: round (transparent) while the own theme is Rounded, square
// (the ground's alpha) while it is Sharp; the class `own-corners` is on in both.
fn corners(app: &gtk::Application) {
    let (window, _) = shown(app);
    for corners in [WindowCorners::Rounded, WindowCorners::Sharp] {
        window.state(own(WindowOpacity::Opaque, corners));
        run_for(Duration::from_millis(300));
        let renderer = Renderer::new();
        let w = window.widget();
        assert!(w.has_css_class("own-corners"), "{corners:?}");
        let picture = Picture::of(&renderer.0, w);
        let corner = picture.rgba(0, 0);
        let inside = picture.rgba(w.width() / 2, w.height() / 2);
        assert_eq!(inside[3], 255);
        match corners {
            WindowCorners::Rounded => {
                assert!(corner[3] < 64, "rounded: the corner pixel is {corner:?}")
            }
            WindowCorners::Sharp => {
                assert_eq!(corner[3], 255, "sharp: the corner pixel is {corner:?}")
            }
        }
        drop(renderer);
    }
    close(window);
}

// With an Omarchy theme followed, the window takes Omarchy's mode in its tokens and leaves the
// corners alone: no `own-corners`, whatever the service's saved settings say, which are not
// applied either (opaque and rounded saved here, glassy in the theme).
fn omarchy(app: &gtk::Application) {
    let (window, _) = shown(app);
    let theme = |opacity| Tokens {
        opacity,
        corners: None,
        radius: 0,
        radius_box: 0,
        ..Tokens::default_theme(true)
    };
    window.omarchy_theme(Some(theme(WindowOpacity::Glassy)));
    window.state(State {
        use_system_theme: Some(true),
        window_opacity: Some(WindowOpacity::Opaque),
        window_corners: Some(WindowCorners::Sharp),
        ..base()
    });
    run_for(Duration::from_millis(300));
    let w = window.widget();
    assert!(w.has_css_class("glassy"), "the Omarchy mode is applied");
    assert!(
        !w.has_css_class("own-corners"),
        "the corners are the compositor's"
    );
    let renderer = Renderer::new();
    let picture = Picture::of(&renderer.0, w);
    let ground = picture.rgba(20, w.height() - 20);
    assert!(near(ground[3], 0.75, 0.012), "ground alpha {}", ground[3]);
    drop(renderer);
    // Its mode changes live, and the saved Sharp is still not applied.
    window.omarchy_theme(Some(theme(WindowOpacity::Opaque)));
    run_for(Duration::from_millis(300));
    assert!(!w.has_css_class("glassy"));
    assert!(!w.has_css_class("own-corners"));
    // Turned off, the own theme takes the saved settings: opaque and sharp.
    window.state(State {
        use_system_theme: Some(false),
        window_opacity: Some(WindowOpacity::Glassy),
        window_corners: Some(WindowCorners::Sharp),
        ..base()
    });
    run_for(Duration::from_millis(300));
    assert!(w.has_css_class("glassy") && w.has_css_class("own-corners"));
    close(window);
}

/// Snowday's card (`surface`) and accent, from the design's palette table.
const SNOWDAY_CARD: Rgb = Rgb([0xe6, 0xeb, 0xf1]);
const SNOWDAY_ACCENT: Rgb = Rgb([0x36, 0x56, 0x75]);

// The own light theme's tiles are cards with no outline at rest, and the chosen tile has a 2 px
// accent frame (its 1 px border and a 1 px inset ring); the window class `own-light` is set only
// for that theme, so the own dark theme and an Omarchy theme keep their outlined wells. The
// pictures of both pages in the light theme are saved for a person to look at
// (`target/tmp/window_style/`).
fn own_light_tiles(app: &gtk::Application) {
    let (window, _) = shown(app);
    let w = window.widget();
    let tile = |mode: u16| {
        window
            .display_page()
            .tiles()
            .iter()
            .find(|t| t.mode.number() == mode)
            .expect("a tile")
            .child
            .clone()
    };
    let place = |widget: &gtk::FlowBoxChild| widget.compute_bounds(w).expect("a place");
    window.state(State {
        dark_theme: Some(false),
        ..own(WindowOpacity::Opaque, WindowCorners::Rounded)
    });
    run_for(Duration::from_millis(300));
    assert!(w.has_css_class("own-light"), "the own light theme");
    let renderer = Renderer::new();
    let picture = Picture::of(&renderer.0, w);
    // A tile at rest (mode 2): the card's colour at its edge, outside any outline, and inside.
    let rest = place(&tile(2));
    let (left, middle) = (rest.x() as i32, (rest.y() + rest.height() / 2.0) as i32);
    assert!(
        colour_near(picture.at(left, middle), SNOWDAY_CARD),
        "a tile's edge is the card's colour, with no outline: {:?}",
        picture.at(left, middle)
    );
    assert!(colour_near(picture.at(left + 6, middle), SNOWDAY_CARD));
    // The chosen tile (mode 1): two accent pixels, then the card's colour inside.
    let chosen = place(&tile(1));
    let (left, middle) = (
        chosen.x() as i32,
        (chosen.y() + chosen.height() / 2.0) as i32,
    );
    for dx in [0, 1] {
        assert!(
            colour_near(picture.at(left + dx, middle), SNOWDAY_ACCENT),
            "the frame's pixel {dx} is the accent: {:?}",
            picture.at(left + dx, middle)
        );
    }
    assert!(
        colour_near(picture.at(left + 3, middle), SNOWDAY_CARD),
        "inside the frame is the card: {:?}",
        picture.at(left + 3, middle)
    );
    let display = save_png(&renderer.0, w, "light-display");
    WidgetExt::activate_action(w, "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(300));
    let configuration = save_png(&renderer.0, w, "light-configuration");
    println!(
        "pictures: {} {}",
        display.display(),
        configuration.display()
    );
    drop(renderer);
    // The own dark theme keeps its outlined wells: no class, and a tile's edge is its outline.
    WidgetExt::activate_action(w, "win.display", None).ok();
    window.state(State {
        dark_theme: Some(true),
        ..own(WindowOpacity::Opaque, WindowCorners::Rounded)
    });
    run_for(Duration::from_millis(300));
    assert!(!w.has_css_class("own-light"), "the own dark theme");
    // An Omarchy theme, light as well, has no class either: its corners are the compositor's.
    window.omarchy_theme(Some(Tokens {
        corners: None,
        radius: 0,
        radius_box: 0,
        ..Tokens::default_theme(false)
    }));
    window.state(State {
        use_system_theme: Some(true),
        ..base()
    });
    run_for(Duration::from_millis(300));
    assert!(!w.has_css_class("own-light"), "a light Omarchy theme");
    close(window);
}

/// `fg` at `alpha` over `bg`, as GTK blends a control's tint over what is under it.
fn over(fg: Rgba, bg: Rgb) -> Rgb {
    odc_app::theme::blend(fg.rgb, bg, fg.alpha)
}

/// The pixel at the middle of `b`'s top edge, `dy` px below it (or above, when negative).
fn top_middle(picture: &Picture, b: &gtk::graphene::Rect, dy: i32) -> [u8; 3] {
    picture.at((b.x() + b.width() / 2.0) as i32, b.y() as i32 + dy)
}

/// A mode tile's box in the window.
fn tile_box(window: &odc_app::ui::window::Window, mode: u16) -> gtk::graphene::Rect {
    window
        .display_page()
        .tiles()
        .iter()
        .find(|t| t.mode.number() == mode)
        .expect("a tile")
        .child
        .compute_bounds(window.widget())
        .expect("a place")
}

// The chosen state under an Omarchy theme, as Omarchy draws each kind (design, D67; the owner's
// answer to Q-UIX-4), in the two made-up Omarchy-like themes, whose picker frame is a colour other
// than the accent. The Display page, mode 9 chosen: an unchosen tile's border is the picker's
// unselected border over the tile's fill over the ground; the chosen tile has a 3 px frame in its
// selected border, the picker's own width (revised 2026-12-02), and the same fill as an unchosen
// one, in a box of the same size; with focus shown, the ring is the accent and the frame holds. The Configuration page: the chosen Rotation toggle is the selected fill to its edge,
// with no outline; the next one keeps the controls' border and fill; the group is as wide as in
// Dusk; the focus ring is the accent; the disabled Default Theme keeps D55's frame. Dusk and
// Snowday keep their accent frames, and only an Omarchy theme sets the class `omarchy`. S-11's
// pictures, which show these, are saved by `omarchy_values`.
fn omarchy_chosen(app: &gtk::Application) {
    let (window, _) = shown(app);
    let w = window.widget().clone();
    let mut rotation_width = None;
    for look in [Look::Dusk, Look::Snowday, Look::FaintDark, Look::FaintLight] {
        let t = look.tokens();
        let omarchy = matches!(look, Look::FaintDark | Look::FaintLight);
        look.show(
            &window,
            State {
                mode: Some(9),
                ..base()
            },
        );
        run_for(Duration::from_millis(300));
        assert_eq!(w.has_css_class("omarchy"), omarchy, "{look:?}: the class");
        if omarchy {
            assert!(!w.has_css_class("own-corners") && !w.has_css_class("own-light"));
        }
        let renderer = Renderer::new();
        let picture = Picture::of(&renderer.0, &w);
        let (chosen, other) = (tile_box(&window, 9), tile_box(&window, 7));
        if omarchy {
            // A 3 px frame, the picker's own width (D67, revised 2026-12-02): the border and the
            // two rows of the inset ring are the picker's colour, and the row under them the
            // tile's own fill over the ground.
            let frame = t.chosen.pick_selected;
            assert_eq!(frame.alpha, 1.0, "{look:?}: an opaque frame");
            for dy in [0, 1, 2] {
                let px = top_middle(&picture, &chosen, dy);
                assert!(
                    colour_near(px, frame.rgb),
                    "{look:?}: the chosen tile's frame, row {dy}, is {px:?}, not {:?}",
                    frame.rgb
                );
            }
            let inside = top_middle(&picture, &chosen, 3);
            let fill = over(t.controls.normal_fill, t.bg);
            assert!(
                colour_near(inside, fill),
                "{look:?}: 3 px inside the chosen tile's top is {inside:?}, not its fill {fill:?}"
            );
            // GTK paints a tile's own fill under its border: the border is over the fill.
            let edge = top_middle(&picture, &other, 0);
            let want = over(t.chosen.pick_unselected, over(t.controls.normal_fill, t.bg));
            assert!(
                colour_near(edge, want),
                "{look:?}: an unchosen tile's border is {edge:?}, not {want:?}"
            );
            // The fill, 3 px inside the frame, near the tiles' top-left corner, away from the
            // picture and the caption: the same in both tiles.
            let fill = |b: &gtk::graphene::Rect| picture.at(b.x() as i32 + 5, b.y() as i32 + 5);
            let (a, b) = (fill(&chosen), fill(&other));
            assert!(
                a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1),
                "{look:?}: the chosen tile's fill {a:?}, an unchosen one's {b:?} (±1)"
            );
            assert_eq!(
                (chosen.width(), chosen.height()),
                (other.width(), other.height()),
                "{look:?}: the boxes"
            );
        } else {
            // OpenDeepCool's own: the chosen tile framed in the accent, as before.
            let px = picture.at(
                chosen.x() as i32,
                (chosen.y() + chosen.height() / 2.0) as i32,
            );
            assert!(
                distance(px, t.accent) <= 6,
                "{look:?}: the chosen tile's border is {px:?}, not the accent"
            );
        }
        // Focus shown on the chosen tile: the app's ring, the accent, 2 px outside its box.
        w.set_focus_visible(true);
        let tile = window
            .display_page()
            .tiles()
            .iter()
            .find(|t| t.mode.number() == 9)
            .expect("the chosen tile")
            .child
            .clone();
        tile.grab_focus();
        run_for(Duration::from_millis(150));
        let picture = Picture::of(&renderer.0, &w);
        let ring = top_middle(&picture, &chosen, -3);
        assert!(
            colour_near(ring, t.accent),
            "{look:?}: the focus ring is {ring:?}, not the accent {:?}",
            t.accent
        );
        if omarchy {
            for dy in [0, 1, 2] {
                let px = top_middle(&picture, &chosen, dy);
                assert!(
                    colour_near(px, t.chosen.pick_selected.rgb),
                    "{look:?}: focused, the frame's row {dy} is {px:?}"
                );
            }
            let inside = top_middle(&picture, &chosen, 3);
            assert!(
                colour_near(inside, over(t.controls.normal_fill, t.bg)),
                "{look:?}: focused, 3 px inside the top is {inside:?}"
            );
        }
        w.set_focus_visible(false);
        // The Configuration page: Rotation, 0° chosen.
        WidgetExt::activate_action(&w, "win.configuration", None).expect("the page");
        run_for(Duration::from_millis(300));
        let picture = Picture::of(&renderer.0, &w);
        let find = |name: &str| window.names().find(name).expect(name);
        let place = |widget: &gtk::Widget| widget.compute_bounds(&w).expect("a place");
        let (zero, ninety) = (find("Rotation 0°"), find("Rotation 90°"));
        let (zero_at, ninety_at) = (place(&zero), place(&ninety));
        let card = t.surface;
        if omarchy {
            let label = zero.first_child().expect("the toggle's label");
            let label_at = place(&label);
            let between = picture.at(
                (zero_at.x() + zero_at.width() / 2.0) as i32,
                ((zero_at.y() + label_at.y()) / 2.0) as i32,
            );
            let edge = top_middle(&picture, &zero_at, 0);
            let fill = over(t.controls.selected_fill, card);
            for (what, px) in [("its fill", between), ("its edge", edge)] {
                assert!(
                    colour_near(px, fill),
                    "{look:?}: the chosen toggle's {what} is {px:?}, not the selected fill {fill:?}"
                );
            }
            let next_edge = top_middle(&picture, &ninety_at, 0);
            let border = over(t.controls.normal_border, over(t.controls.normal_fill, card));
            assert!(
                colour_near(next_edge, border),
                "{look:?}: the next toggle's border is {next_edge:?}, not {border:?}"
            );
            let next_label = place(&ninety.first_child().expect("its label"));
            let next_fill = picture.at(
                (ninety_at.x() + ninety_at.width() / 2.0) as i32,
                ((ninety_at.y() + next_label.y()) / 2.0) as i32,
            );
            let normal = over(t.controls.normal_fill, card);
            assert!(
                colour_near(next_fill, normal),
                "{look:?}: the next toggle's fill is {next_fill:?}, not {normal:?}"
            );
            assert_eq!(
                zero_at.height(),
                ninety_at.height(),
                "{look:?}: the heights"
            );
            let group = place(&zero.parent().expect("the group"));
            assert_eq!(
                Some(group.width()),
                rotation_width,
                "{look:?}: the group is as wide as in Dusk"
            );
            if matches!(look, Look::FaintDark) {
                // The disabled Default Theme: the saved Appearance keeps D55's frame.
                let saved = place(&find("Dark theme"));
                let frame = top_middle(&picture, &saved, 0);
                assert!(
                    colour_near(frame, t.disabled()),
                    "{look:?}: the saved Appearance's frame is {frame:?}, not the disabled colour"
                );
                let middle = picture.at(
                    (saved.x() + 4.0) as i32,
                    (saved.y() + saved.height() / 2.0) as i32,
                );
                assert!(
                    colour_near(middle, over(t.controls.normal_fill, card)),
                    "{look:?}: the saved Appearance's fill is {middle:?}"
                );
            }
        } else {
            let edge = top_middle(&picture, &zero_at, 0);
            assert!(
                distance(edge, t.accent) <= 6,
                "{look:?}: the chosen toggle's border is {edge:?}, not the accent"
            );
            if matches!(look, Look::Dusk) {
                rotation_width = Some(place(&zero.parent().expect("the group")).width());
            }
        }
        // Focus shown on the chosen toggle: the accent ring.
        w.set_focus_visible(true);
        zero.grab_focus();
        run_for(Duration::from_millis(150));
        let picture = Picture::of(&renderer.0, &w);
        let zero_at = place(&zero);
        let ring = top_middle(&picture, &zero_at, -3);
        assert!(
            colour_near(ring, t.accent),
            "{look:?}: the toggle's focus ring is {ring:?}, not the accent"
        );
        w.set_focus_visible(false);
        WidgetExt::activate_action(&w, "win.back", None).expect("back");
        drop(renderer);
    }
    close(window);
}

// While the window isn't the active one (design, D66; S-14): with the made-up dark Omarchy-like
// theme in Omarchy's Transparent the ground's alpha is 0.96, Omarchy's own for an inactive
// see-through window, and 0.985 once active again; with OpenDeepCool's own theme in Transparent,
// 0.985 in both. A headless weston has no seat, so no window there is ever focused: a second
// toplevel leaves both windows inactive and neither in GTK's backdrop state (measured, 2026-12-02).
// So the test sets the backdrop state on the window as GTK does when its toplevel loses focus
// (`ensure_state_flag_backdrop`, GTK 4.24.1's `gtkwindow.c`).
fn backdrop(app: &gtk::Application) {
    let (window, _) = shown(app);
    let w = window.widget().clone();
    let ground = |w: &gtk::ApplicationWindow| {
        let renderer = Renderer::new();
        let px = Picture::of(&renderer.0, w).rgba(20, w.height() - 20);
        f64::from(px[3]) / 255.0
    };
    for (what, omarchy, inactive) in [
        ("the Omarchy-like theme", true, 0.96),
        ("the own theme", false, 0.985),
    ] {
        if omarchy {
            window.omarchy_theme(Some(Tokens {
                opacity: WindowOpacity::Transparent,
                ..common::faint(true)
            }));
            window.state(State {
                use_system_theme: Some(true),
                ..base()
            });
        } else {
            window.state(own(WindowOpacity::Transparent, WindowCorners::Rounded));
        }
        run_for(Duration::from_millis(300));
        let alpha = ground(&w);
        assert!(
            (alpha - 0.985).abs() <= 0.004,
            "{what}, active: the ground's alpha is {alpha}"
        );
        w.set_state_flags(gtk::StateFlags::BACKDROP, false);
        run_for(Duration::from_millis(150));
        let alpha = ground(&w);
        assert!(
            (alpha - inactive).abs() <= 0.004,
            "{what}, inactive: the ground's alpha is {alpha}, want {inactive}"
        );
        if omarchy {
            let renderer = Renderer::new();
            print!(
                "{}; ",
                save_png(&renderer.0, &w, "backdrop-transparent-omarchy").display()
            );
        }
        w.unset_state_flags(gtk::StateFlags::BACKDROP);
        run_for(Duration::from_millis(150));
        let alpha = ground(&w);
        assert!(
            (alpha - 0.985).abs() <= 0.004,
            "{what}, active again: the ground's alpha is {alpha}"
        );
    }
    close(window);
}

// A row of linked toggles rounds only its two outer corners (design, D59), in OpenDeepCool's own
// dark theme with Appearance's Dark chosen (its border the accent): rounded, Dark's top-left
// corner pixel, the group's outer corner, shows the card, and its top-right one, where Light
// joins it, is its border's colour; sharp, both are its border's.
fn linked_corners(app: &gtk::Application) {
    let (window, _) = shown(app);
    let w = window.widget();
    let tokens = Tokens::default_theme(true);
    for corners in [WindowCorners::Rounded, WindowCorners::Sharp] {
        window.state(own(WindowOpacity::Opaque, corners));
        WidgetExt::activate_action(w, "win.configuration", None).expect("the page");
        run_for(Duration::from_millis(300));
        let renderer = Renderer::new();
        let picture = Picture::of(&renderer.0, w);
        let dark = window.names().find("Dark theme").expect("Dark");
        let b = dark.compute_bounds(w).expect("a place");
        let (left, top, right) = (b.x() as i32, b.y() as i32, (b.x() + b.width()) as i32 - 1);
        let (outer, inner) = (picture.at(left, top), picture.at(right, top));
        let (border, card) = (tokens.accent, tokens.surface);
        assert!(
            distance(inner, border) <= 6,
            "{corners:?}: the inner corner is {inner:?}, not the border {border:?}"
        );
        match corners {
            WindowCorners::Rounded => assert!(
                distance(outer, card) < distance(outer, border),
                "rounded: the outer corner is {outer:?}, not the card's"
            ),
            WindowCorners::Sharp => assert!(
                distance(outer, border) <= 6,
                "sharp: the outer corner is {outer:?}, not the border {border:?}"
            ),
        }
        drop(renderer);
    }
    close(window);
}

// While the system theme is followed, the Default Theme section is drawn disabled (design, D55,
// Task 63): its heading, titles and button text are in the disabled colour (never the hints'
// muted, never the foreground), an unpressed button has only a hairline border, the saved value
// has a 1 px frame in the disabled colour, and no accent is drawn anywhere in the section. With
// the system theme off the same widgets are live: the foreground, and the accent on the pressed
// ones. Both own themes' colours, as an Omarchy theme's.
fn default_theme_disabled(app: &gtk::Application) {
    for dark in [true, false] {
        let tokens = Tokens {
            corners: None,
            radius: 0,
            radius_box: 0,
            ..Tokens::default_theme(dark)
        };
        let (card, disabled, accent) = (tokens.surface, tokens.disabled(), tokens.accent);
        let texts = [
            ("fg", tokens.fg),
            ("muted", tokens.muted),
            ("disabled", disabled),
        ];
        let (window, _) = shown(app);
        let w = window.widget();
        for followed in [true, false] {
            window.omarchy_theme(Some(tokens));
            window.state(State {
                use_system_theme: Some(followed),
                dark_theme: Some(dark),
                ..base()
            });
            WidgetExt::activate_action(w, "win.configuration", None).expect("the page");
            run_for(Duration::from_millis(400));
            let renderer = Renderer::new();
            let picture = Picture::of(&renderer.0, w);
            let what = format!("dark {dark}, followed {followed}");
            let find = |name: &str| window.names().find(name).expect(name);
            // The heading and the three titles.
            let appearance = find("Appearance");
            let line = appearance.parent().expect("the row");
            let section = line.parent().expect("the section");
            let mut labels = vec![section.first_child().expect("the heading")];
            for name in ["Appearance", "Window Opacity", "Window Corners"] {
                let row = find(name).parent().expect("a row");
                labels.push(
                    row.first_child()
                        .and_then(|b| b.first_child())
                        .expect("a title"),
                );
            }
            for label in &labels {
                let px = strongest(&picture, label, w.upcast_ref(), 0, card);
                let want = if followed { "disabled" } else { "fg" };
                assert_eq!(nearest(px, &texts), want, "{what}: a title is {px:?}");
            }
            // The buttons: Appearance takes the theme's scheme, Opaque and Rounded are the saved
            // words, so those three are the pressed ones.
            let top = |button: &gtk::Widget| {
                let b = button.compute_bounds(w).expect("a place");
                picture.at((b.x() + b.width() / 2.0) as i32, b.y() as i32)
            };
            let (now, other) = if dark {
                ("Dark theme", "Light theme")
            } else {
                ("Light theme", "Dark theme")
            };
            let pressed = [now, "Opaque window", "Rounded corners"];
            let unpressed = [other, "Transparent window", "Sharp corners"];
            for name in pressed {
                let button = find(name);
                let (frame, text) = (
                    top(&button),
                    strongest(&picture, &button, w.upcast_ref(), 3, card),
                );
                if followed {
                    assert!(
                        distance(frame, disabled) <= 6,
                        "{what}: {name}'s frame is {frame:?}"
                    );
                    assert_eq!(
                        nearest(text, &texts),
                        "disabled",
                        "{what}: {name}'s text {text:?}"
                    );
                } else {
                    assert!(
                        distance(frame, accent) <= 6,
                        "{what}: {name}'s border is {frame:?}"
                    );
                }
            }
            for name in unpressed {
                let edge = top(&find(name));
                if followed {
                    // A hairline: weaker than the saved value's frame, and not the accent.
                    assert!(
                        distance(edge, card) < distance(disabled.0, card),
                        "{what}: {name}'s border is {edge:?}"
                    );
                    assert!(distance(edge, accent) > 30, "{what}: {name} has the accent");
                } else {
                    assert!(
                        distance(edge, card) >= distance(disabled.0, card) / 2,
                        "{what}: {name}'s live border is {edge:?}"
                    );
                }
            }
            // No accent anywhere in the section while it is disabled.
            if followed {
                let b = section.compute_bounds(w).expect("a place");
                for y in (b.y() as i32)..((b.y() + b.height()) as i32) {
                    for x in (b.x() as i32)..((b.x() + b.width()) as i32) {
                        assert!(
                            distance(picture.at(x, y), accent) > 12,
                            "{what}: the accent at {x},{y}"
                        );
                    }
                }
            }
            if followed {
                save_png(
                    &renderer.0,
                    w,
                    if dark {
                        "disabled-dark"
                    } else {
                        "disabled-light"
                    },
                );
            }
            drop(renderer);
        }
        close(window);
    }
}

// Omarchy's own fallbacks and a wider normal border (design, D64, S-15; D67 revised), in the third
// made-up Omarchy-like theme, whose `shell.toml` has no `[image-picker]` and a 2 px normal border.
// The Display page in S-1's state: (1) an unchosen tile's border is the theme's foreground at
// 0.28, the picker's own fallback, over the tile's fill over the ground; (2) the chosen tile's
// frame is 3 px over its 2 px border: the rows 0, 1 and 2 inside its top edge are the accent, the
// picker's own fallback, and the row 3 inside the tile's fill. Saved for a person to look at.
fn omarchy_fallbacks(app: &gtk::Application) {
    let (window, _) = shown(app);
    let w = window.widget().clone();
    let look = Look::Fallbacks;
    let t = look.tokens();
    let (fg, accent) = (
        given(common::FAINT_DARK_COLORS, "foreground"),
        given(common::FAINT_DARK_COLORS, "accent"),
    );
    let mut state = base();
    common::gpu_gone_in(&mut state);
    look.show(&window, state);
    run_for(Duration::from_millis(400));
    assert!(w.has_css_class("omarchy"), "an Omarchy theme is followed");
    let renderer = Renderer::new();
    let picture = Picture::of(&renderer.0, &w);
    let fill = over(t.controls.normal_fill, t.bg);
    let other = tile_box(&window, 7);
    let border = over(
        Rgba {
            rgb: fg,
            alpha: 0.28,
        },
        fill,
    );
    for dy in [0, 1] {
        let px = top_middle(&picture, &other, dy);
        assert!(
            colour_near(px, border),
            "(1): an unchosen tile's border, row {dy}, is {px:?}, not the foreground at 0.28 \
             over its fill, {border:?}"
        );
    }
    let chosen = tile_box(&window, 9);
    for dy in [0, 1, 2] {
        let px = top_middle(&picture, &chosen, dy);
        assert!(
            colour_near(px, accent),
            "(2): the chosen tile's frame, row {dy}, is {px:?}, not the accent {accent:?}"
        );
    }
    let inside = top_middle(&picture, &chosen, 3);
    assert!(
        colour_near(inside, fill),
        "(2): 3 px inside the chosen tile's top is {inside:?}, not its fill {fill:?}"
    );
    print!(
        "{}; ",
        save_png(&renderer.0, &w, "omarchy-fallbacks-display").display()
    );
    drop(renderer);
    close(window);
}

/// A made-up theme's colour as its `colors.toml` text gives it.
fn given(colors: &str, key: &str) -> Rgb {
    let line = colors
        .lines()
        .find(|line| line.starts_with(&format!("{key} = ")))
        .expect(key);
    let hex = line
        .split('"')
        .nth(1)
        .and_then(|h| h.strip_prefix('#'))
        .expect("a colour");
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex");
    Rgb([byte(0), byte(2), byte(4)])
}

/// Whether a text's strongest pixel is `want`, ±3 per channel (design, D64, S-11).
fn text_is(px: [u8; 3], want: Rgb) -> bool {
    px.iter()
        .zip(want.0)
        .all(|(g, w)| (i16::from(*g) - i16::from(w)).abs() <= 3)
}

/// The first mapped widget under `widget`, itself included, whose CSS name or one of whose
/// classes is `name`.
fn shown_named(widget: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
    if widget.is_mapped() && (widget.css_name().as_str() == name || widget.has_css_class(name)) {
        return Some(widget.clone());
    }
    let mut child = widget.first_child();
    while let Some(c) = child {
        if let Some(found) = shown_named(&c, name) {
            return Some(found);
        }
        child = c.next_sibling();
    }
    None
}

/// The card `widget` sits in.
fn card_of(widget: &gtk::Widget) -> gtk::Widget {
    let mut at = widget.parent();
    while let Some(w) = at {
        if w.has_css_class("card") {
            return w;
        }
        at = w.parent();
    }
    panic!("{} isn't in a card", widget.type_().name());
}

/// Scrolls the Configuration page to its end, where the Music card is.
fn to_page_end(window: &odc_app::ui::window::Window) {
    let adjustment = window.config_page().scroller().vadjustment();
    adjustment.set_value(adjustment.upper() - adjustment.page_size());
    run_for(Duration::from_millis(150));
}

// Every value of an Omarchy theme as the theme gives it (design, D64, S-11; D65), in the two
// made-up Omarchy-like themes, whose `muted`, `yellow` and `accent` are as faint on the card as
// some stock themes': the window's colours are the file's own, none moved toward a contrast floor.
// The Display page in S-1's state, focus shown on the chosen tile: the preview's reason line is the
// theme's `yellow`. The Configuration page, focus shown on the chosen Rotation toggle: the Default
// Theme section's heading is `foreground` over `lighter_background` at 40 per cent (dark) or 55
// (light); at the page's end the Peak dots' hint and a scale's "Moderate" mark are `muted`. A text
// is read at its strongest pixel, ±3 per channel. On the chosen tile and the chosen toggle the
// focus ring is the theme's accent, and no box that holds them has one (D69). The chosen toggle's
// fill and a control's border are `omarchy_chosen`'s checks, in the same themes. Saved for a person
// to look at, with focus shown.
fn omarchy_values(app: &gtk::Application) {
    let (window, _) = shown(app);
    let w = window.widget().clone();
    for (look, colors, share, name) in [
        (
            Look::FaintDark,
            common::FAINT_DARK_COLORS,
            0.40,
            "omarchy-faint-dark",
        ),
        (
            Look::FaintLight,
            common::FAINT_LIGHT_COLORS,
            0.55,
            "omarchy-faint-light",
        ),
    ] {
        let t = look.tokens();
        let key = |k: &str| given(colors, k);
        assert_eq!(
            (t.bg, t.surface, t.fg, t.muted, t.accent, t.yellow),
            (
                key("background"),
                key("lighter_background"),
                key("foreground"),
                key("muted"),
                key("accent"),
                key("yellow")
            ),
            "{look:?}: the window's colours are the theme's keys"
        );
        let mut state = base();
        common::gpu_gone_in(&mut state);
        look.show(&window, state);
        run_for(Duration::from_millis(400));
        // Focus on the chosen tile, drawn hidden and then shown: its ring alone (D69).
        let chosen = window
            .display_page()
            .tiles()
            .iter()
            .find(|tile| tile.mode.number() == 9)
            .expect("the chosen tile")
            .child
            .clone();
        common::ring_alone(
            &window,
            chosen.upcast_ref(),
            t.accent,
            &format!("{look:?}, the chosen tile"),
        );
        let renderer = Renderer::new();
        let picture = Picture::of(&renderer.0, &w);
        let reason = find_label(
            w.upcast_ref(),
            "GPU temperature: no device found. The cooler shows dashes until it's back.",
        )
        .expect("the preview's reason line");
        let px = strongest(
            &picture,
            reason.upcast_ref(),
            w.upcast_ref(),
            0,
            key("background"),
        );
        assert!(
            text_is(px, key("yellow")),
            "{look:?}: the reason line's strongest pixel is {px:?}, not the theme's yellow {:?}",
            key("yellow")
        );
        print!(
            "{}; ",
            save_png(&renderer.0, &w, &format!("{name}-display")).display()
        );
        // The Configuration page at its top (the last look left it at its end), focus shown on
        // the chosen Rotation toggle: its ring alone (D69).
        drop(renderer);
        WidgetExt::activate_action(&w, "win.configuration", None).expect("the page");
        window.config_page().scroller().vadjustment().set_value(0.0);
        run_for(Duration::from_millis(300));
        let zero = window.names().find("Rotation 0°").expect("the toggle");
        common::ring_alone(
            &window,
            &zero,
            t.accent,
            &format!("{look:?}, the chosen Rotation toggle"),
        );
        let renderer = Renderer::new();
        let picture = Picture::of(&renderer.0, &w);
        let heading = window
            .names()
            .find("Appearance")
            .and_then(|group| group.parent())
            .and_then(|row| row.parent())
            .and_then(|section| section.first_child())
            .expect("the Default Theme heading");
        let disabled = odc_app::theme::blend(key("foreground"), key("lighter_background"), share);
        let px = strongest(
            &picture,
            &heading,
            w.upcast_ref(),
            0,
            key("lighter_background"),
        );
        assert!(
            text_is(px, disabled),
            "{look:?}: the Default Theme heading's strongest pixel is {px:?}, not {disabled:?}"
        );
        print!(
            "{}; ",
            save_png(&renderer.0, &w, &format!("{name}-configuration")).display()
        );
        w.set_focus_visible(false);
        // At the page's end: a hint and a scale's mark.
        to_page_end(&window);
        let picture = Picture::of(&renderer.0, &w);
        let hint = find_label(w.upcast_ref(), "A dot above each bar that falls slowly")
            .expect("the Peak dots' hint");
        let scale = window.names().find("Bar fall").expect("a scale");
        let mark = find_label(&scale, "Moderate").expect("its Moderate mark");
        for (what, label) in [("the Peak dots' hint", hint), ("the Moderate mark", mark)] {
            let px = strongest(
                &picture,
                label.upcast_ref(),
                w.upcast_ref(),
                0,
                key("lighter_background"),
            );
            assert!(
                text_is(px, key("muted")),
                "{look:?}: {what}'s strongest pixel is {px:?}, not the theme's muted {:?}",
                key("muted")
            );
        }
        WidgetExt::activate_action(&w, "win.back", None).expect("back");
        drop(renderer);
    }
    close(window);
}

// A theme switch repaints everything and moves nothing (design, D64, S-10): Dusk, Snowday, the
// made-up dark Omarchy-like theme and Dusk again. After each switch, on the Display page: the
// ground, the page title's strongest pixel, a tile's fill, the preview's frame and a lit and an
// unlit dot; on the Configuration page, at its end: a card, the Peak dots trough, a scale's bar and
// the page title. Each is the new theme's value, which differs from the last theme's, so nothing
// keeps an old colour. In the Omarchy-like theme each is its key as given, or `[controls]`' alpha
// over what is under it: the ground its `background`, the bar its `accent`, a tile's fill its
// `foreground` at `normal-fill-alpha` over the ground, and the tile's border, drawn as Omarchy's
// picture picker draws an unchosen picture (D67), its `[image-picker]` unselected border over that
// fill. The page titles, a tile, the preview, the switch and the scale keep their places. Saved for
// a person to look at: the Display page after each switch.
fn theme_switch(app: &gtk::Application) {
    let (window, _) = shown(app);
    let w = window.widget().clone();
    // A frame in the preview, so it has lit and unlit dots.
    window.state(base());
    run_for(Duration::from_millis(300));
    let frame = window.display_page().tiles()[0].frame();
    window.frame(frame);
    run_for(Duration::from_millis(200));
    let all = Frame::SIZE * Frame::SIZE;
    let is_lit = |i: usize| frame.get(i / Frame::SIZE + 1, i % Frame::SIZE + 1);
    let lit = (0..all).find(|i| is_lit(*i)).expect("a lit dot");
    let unlit = (0..all).find(|i| !is_lit(*i)).expect("an unlit dot");
    let mut first: Option<Vec<gtk::graphene::Rect>> = None;
    let mut last: Option<Vec<(&str, Rgb)>> = None;
    for (step, look) in [Look::Dusk, Look::Snowday, Look::FaintDark, Look::Dusk]
        .into_iter()
        .enumerate()
    {
        let t = look.tokens();
        look.show(&window, base());
        run_for(Duration::from_millis(400));
        assert_eq!(window.preview().frame(), Some(frame), "{look:?}: the frame");
        let place = |widget: &gtk::Widget| widget.compute_bounds(&w).expect("a place");
        let middle = |b: &gtk::graphene::Rect| (b.y() + b.height() / 2.0) as i32;
        // The Display page.
        let renderer = Renderer::new();
        let picture = Picture::of(&renderer.0, &w);
        let title = shown_named(w.upcast_ref(), "page-title").expect("the Display page's title");
        let title_at = place(&title);
        let tile = tile_box(&window, 7);
        let preview = window.preview().widget().parent().expect("the frame");
        assert!(preview.has_css_class("preview"), "the preview's frame");
        let preview_at = place(&preview);
        let tile_fill = if matches!(look, Look::Snowday) {
            // OpenDeepCool's light theme draws its tiles as cards (Task 61).
            t.surface
        } else {
            over(t.controls.normal_fill, t.bg)
        };
        let dots = common::dots_of(&renderer.0, window.preview().widget(), preview::PITCH);
        let dot = |i: usize| {
            let [r, g, b, _] = dots[i];
            [r, g, b]
        };
        // (what, the pixel, the theme's value, whether it is a text's strongest pixel)
        let mut seen = vec![
            (
                "the ground",
                picture.at(title_at.x() as i32 - 20, middle(&title_at)),
                t.bg,
                false,
            ),
            (
                "the Display title",
                strongest(&picture, &title, w.upcast_ref(), 0, t.bg),
                t.fg,
                true,
            ),
            (
                "a tile's fill",
                picture.at(tile.x() as i32 + 5, tile.y() as i32 + 5),
                tile_fill,
                false,
            ),
            (
                "the preview's frame",
                picture.at(preview_at.x() as i32 + 3, middle(&preview_at)),
                t.surface,
                false,
            ),
            ("a lit dot", dot(lit), t.fg, false),
            ("an unlit dot", dot(unlit), t.unlit(), false),
        ];
        if matches!(look, Look::FaintDark) {
            seen.push((
                "a tile's border",
                top_middle(&picture, &tile, 0),
                over(t.chosen.pick_unselected, tile_fill),
                false,
            ));
        }
        print!(
            "{}; ",
            save_png(&renderer.0, &w, &format!("theme-switch-{}", step + 1)).display()
        );
        // The Configuration page, at its end.
        WidgetExt::activate_action(&w, "win.configuration", None).expect("the page");
        run_for(Duration::from_millis(300));
        to_page_end(&window);
        let picture = Picture::of(&renderer.0, &w);
        let config_title =
            shown_named(w.upcast_ref(), "page-title").expect("the Configuration page's title");
        let switch = window
            .names()
            .find("Peak dots")
            .expect("the Peak dots switch");
        assert_eq!(switch.css_name().as_str(), "switch");
        let switch_at = place(&switch);
        let card_at = place(&card_of(&switch));
        let scale = window.names().find("Bar fall").expect("a scale");
        let trough = shown_named(&scale, "trough").expect("its trough");
        let knob = shown_named(&trough, "slider").expect("its knob");
        let (trough_at, knob_at) = (place(&trough), place(&knob));
        let bar_x = ((trough_at.x() + knob_at.x() + knob_at.width() / 2.0) / 2.0) as i32;
        let peaks_on = switch
            .downcast_ref::<gtk::Switch>()
            .expect("a switch")
            .is_active();
        assert!(peaks_on, "base() has the peak dots on");
        seen.extend([
            (
                "the Configuration title",
                strongest(&picture, &config_title, w.upcast_ref(), 0, t.bg),
                t.fg,
                true,
            ),
            (
                "a card",
                picture.at(card_at.x() as i32 + 4, middle(&card_at)),
                t.surface,
                false,
            ),
            (
                "the Peak dots trough",
                picture.at(switch_at.x() as i32 + 7, middle(&switch_at)),
                t.accent,
                false,
            ),
            (
                "a scale's bar",
                picture.at(bar_x, middle(&trough_at)),
                t.accent,
                false,
            ),
        ]);
        for (what, px, want, text) in &seen {
            let shown = if *text {
                text_is(*px, *want)
            } else {
                colour_near(*px, *want)
            };
            assert!(
                shown,
                "{look:?}, after switch {step}: {what} is {px:?}, not {want:?}"
            );
            if let Some(before) = &last
                && let Some((_, old)) = before.iter().find(|(name, _)| name == what)
            {
                assert!(
                    distance(old.0, *want) > 6,
                    "{look:?}: {what} is {want:?}, too near the last theme's {old:?} to tell"
                );
            }
        }
        last = Some(
            seen.iter()
                .map(|(what, _, want, _)| (*what, *want))
                .collect(),
        );
        let places = vec![
            title_at,
            tile,
            preview_at,
            place(&config_title),
            switch_at,
            place(&scale),
        ];
        match &first {
            None => first = Some(places),
            Some(at_first) => assert_eq!(&places, at_first, "{look:?}: the places"),
        }
        WidgetExt::activate_action(&w, "win.back", None).expect("back");
        drop(renderer);
    }
    close(window);
}
