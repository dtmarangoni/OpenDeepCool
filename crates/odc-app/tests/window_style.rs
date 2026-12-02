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
    Check, Picture, Renderer, base, close, distance, near as colour_near, nearest, run_for,
    save_png, shown, strongest,
};
use odc_app::theme::Rgb;

fn main() -> ExitCode {
    common::run(&CHECKS)
}

const CHECKS: [(&str, Check); 8] = [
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
