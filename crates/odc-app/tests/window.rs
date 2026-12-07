//! The window in a headless weston (Phase 10 plan, Task 4; layer 3): the preview's pixels for
//! the expected frames of modes 1, 10 and 13 in every rotation, no redraw for an unchanged frame,
//! the banners and states in the design's order and words, the off screen and the Start at boot
//! switch on both screens (Phase 11 plan, Task 3), the feedback label, the requests, and the
//! accessible names. Against a fake client: the test gives the window the service's state and
//! systemd's, and records what it asks.
//! It runs in a headless weston through `common::run`. Behind the `weston-tests` feature.

mod common;

use std::collections::BTreeSet;
use std::process::ExitCode;
use std::time::Duration;

use gtk::prelude::*;
use odc_app::boot::{Boot, Direction, Facts, Failure, Known, Run, UnitFile};
use odc_app::model::View;
use odc_app::theme::Tokens;
use odc_app::ui::window::Window;
use odc_app::ui::{Reason, Refused, Request, preview};
use odc_ipc::CoolerState;
use odc_protocol::Frame;
use odc_testkit::expected::load_mode;

use common::{
    Check, Renderer, base, close, dots_of, label_texts, near, run_for, run_until, save_png, shown,
    shown_saying,
};

fn main() -> ExitCode {
    common::run(&CHECKS)
}

const CHECKS: [(&str, Check); 21] = [
    ("the_preview_shows_every_expected_frame", preview_pixels),
    ("an_unchanged_frame_draws_nothing", no_redraw),
    ("banners_and_states_follow_the_design", banners_and_states),
    (
        "the_not_available_words_follow_the_session",
        not_available_words,
    ),
    ("the_start_at_boot_switch_on_both_screens", start_at_boot),
    ("sending_fails_shows_after_2_s", sending_fails),
    ("the_feedback_label", feedback),
    ("status_messages_are_announced_once", status_messages),
    ("a_long_refusal_gives_a_compact_notice", long_feedback),
    ("the_off_screens_in_both_own_themes", off_screens),
    ("the_not_available_message_alone", not_available_pictures),
    ("the_cooler_banners_take_their_tints", banner_pictures),
    ("the_header_with_the_gear_pressed", header_pictures),
    ("the_status_items_stand_36_px_under_the_caption", status_gap),
    (
        "each_page_s_content_starts_24_px_under_its_title",
        title_to_content,
    ),
    (
        "the_page_titles_are_centred_in_the_right_panel",
        titles_centred,
    ),
    (
        "the_caption_and_the_status_items_are_centred_in_the_column",
        column_centred,
    ),
    ("the_header_and_the_two_pages", header_and_pages),
    (
        "nothing_in_the_window_is_selectable_and_a_click_focuses_nothing",
        nothing_selectable,
    ),
    ("the_window_s_requests", requests),
    ("every_name_of_the_design_s_table", names),
];

// Each case of the expected frames of modes 1, 10 (scrolling) and 13 (silence), in all four
// rotations as the files give them: every dot's centre is lit or unlit exactly as the frame says.
fn preview_pixels(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(base());
    let tokens = Tokens::default_theme(true);
    let (lit, unlit) = (tokens.fg, tokens.unlit());
    let renderer = Renderer::new();
    let area = window.preview().widget().clone();
    assert_eq!(
        (area.width(), area.height()),
        (preview::SIDE, preview::SIDE)
    );
    for mode in [1, 10, 13] {
        let mut checked = 0;
        for case in load_mode(mode).cases {
            for picture in case.kind.pictures() {
                // Mode 13's spectrum pixels may be anything; in silence they're off.
                let Some(frame) = picture.in_silence().to_frame() else {
                    continue;
                };
                // A new frame draws at the next frame-clock tick; the same one draws nothing.
                if window.preview().frame() != Some(frame) {
                    let before = window.preview().draws();
                    window.frame(frame);
                    run_until("the preview draws", || window.preview().draws() > before);
                }
                assert_eq!(window.preview().frame(), Some(frame));
                let colours = dots_of(&renderer.0, &area, preview::PITCH);
                for row in 0..Frame::SIZE {
                    for col in 0..Frame::SIZE {
                        let [r, g, b, _] = colours[row * Frame::SIZE + col];
                        let colour = [r, g, b];
                        let want = if frame.get(row + 1, col + 1) {
                            lit
                        } else {
                            unlit
                        };
                        assert!(
                            near(colour, want),
                            "mode {mode}, {}: dot {row},{col} is {colour:?}, not {want:?}",
                            case.heading
                        );
                    }
                }
                checked += 1;
            }
        }
        assert!(checked > 0, "mode {mode} has frames");
        print!("mode {mode}: {checked} frames; ");
    }
    drop(renderer);
    close(window);
}

// The same frame again draws nothing; a new one draws once, and so does a theme change.
fn no_redraw(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(base());
    let mut one = Frame::blank();
    one.set(3, 4, true);
    window.frame(one);
    run_for(Duration::from_millis(150));
    let before = window.preview().draws();
    for _ in 0..5 {
        window.frame(one);
        run_for(Duration::from_millis(40));
    }
    assert_eq!(window.preview().draws(), before, "the same frame drew");
    let mut two = one;
    two.set(5, 6, true);
    window.frame(two);
    run_for(Duration::from_millis(150));
    assert_eq!(window.preview().draws(), before + 1, "a new frame");
    window.set_theme(&Tokens::default_theme(false));
    run_for(Duration::from_millis(150));
    assert_eq!(window.preview().draws(), before + 2, "a theme change");
    close(window);
}

/// The four facts, in a [`Boot`] read from systemd.
fn read(service_file: UnitFile, service: Run, sound_file: UnitFile, sound: bool) -> Boot {
    Boot {
        known: Known::Facts(Facts {
            service_file,
            service,
            sound_file,
            sound,
        }),
        ..Boot::default()
    }
}

fn new_install() -> Boot {
    read(UnitFile::Disabled, Run::Stopped, UnitFile::Disabled, false)
}

fn all_on() -> Boot {
    read(UnitFile::Enabled, Run::Running, UnitFile::Enabled, true)
}

fn assert_banners(window: &Window, cooler: Option<&str>, what: &str) {
    assert_eq!(
        window.banners().cooler_text().as_deref(),
        cooler,
        "{what}: the cooler banner"
    );
}

// Each cooler banner, the off screen and the not-available screen, each in the design's states
// and words; with the service gone, the off screen first, whatever the session.
fn banners_and_states(app: &gtk::Application) {
    let ((window, _), said) = shown_saying(app);
    // The window starts as the service down, until the client says otherwise; the off screen
    // waits for systemd's first read, so no heading flashes.
    window.down();
    assert_banners(&window, None, "service down");
    assert_eq!(window.screen(), ("main".to_owned(), "off".to_owned()));
    assert_eq!(window.off_heading(), None, "not read yet");
    assert!(!window.startup().card().is_visible());
    // The gear stays, insensitive and not pressed; the close icon always works (Window, The
    // header, by state). Refresh is on the Display page, which the off screen replaces.
    assert_eq!(window.header(), [(true, false), (true, true)]);
    assert!(!window.gear_pressed());
    assert_eq!(window.actions_enabled(), [false; 3]);
    assert_eq!(
        window.column_words(),
        ["No picture", "Cooler: unknown"],
        "no line under the caption"
    );
    assert_eq!(
        window
            .names()
            .description("Cooler display preview")
            .as_deref(),
        Some("No picture")
    );
    window.boot(new_install());
    assert_eq!(window.off_heading().as_deref(), Some("OpenDeepCool is off"));
    assert_eq!(window.column_words()[2], "Service off");
    assert_eq!(
        window.names().description("Service message").as_deref(),
        Some("OpenDeepCool is off. The cooler shows nothing until the display service runs.")
    );
    window.boot(read(
        UnitFile::Enabled,
        Run::Failed,
        UnitFile::Enabled,
        true,
    ));
    assert_eq!(
        window.off_heading().as_deref(),
        Some("OpenDeepCool isn't running")
    );
    assert_eq!(window.column_words()[2], "Service not running");
    assert_eq!(window.preview().frame(), None, "all unlit");
    window.boot(all_on());

    window.state(base());
    assert_banners(&window, None, "connected");
    assert_eq!(window.screen(), ("main".to_owned(), "display".to_owned()));
    assert_eq!(window.header(), [(true, true), (true, true)]);
    assert!(!window.gear_pressed());
    // Configuration and Refresh work; Back only on the Configuration page.
    assert_eq!(window.actions_enabled(), [true, false, true]);
    let refresh = window.display_page().refresh();
    assert!(refresh.is_visible() && refresh.is_sensitive());
    // The owner's words (2026-11-22); the accessible name is another text.
    assert_eq!(
        refresh.tooltip_text().as_deref(),
        Some("Refresh the display readings")
    );
    assert_eq!(
        window.column_words(),
        ["Load · CPU", "Cooler connected", "Service running"]
    );
    assert_eq!(
        window
            .names()
            .description("Cooler display preview")
            .as_deref(),
        Some("Load · CPU"),
        "the caption alone while the cooler has the picture"
    );
    for (cooler, banner, status, away) in [
        (
            Some(CoolerState::NotFound),
            "The cooler isn't connected. Changes are still saved, and the cooler shows them when it's back.",
            "Cooler not connected",
            "Not on the cooler: it isn't connected.",
        ),
        (
            Some(CoolerState::NoAccess),
            "The cooler is plugged in, but the service can't open it. The udev rule that gives the service access is missing or not applied yet. Restart the PC; if that doesn't help, reinstall OpenDeepCool. The journal says more.",
            "Cooler: no access",
            "Not on the cooler: the service can't open it.",
        ),
        (
            Some(CoolerState::Released),
            "The cooler isn't connected. Changes are still saved, and the cooler shows them when it's back.",
            "Cooler not connected",
            "Not on the cooler: it isn't connected.",
        ),
        (
            None,
            "The cooler isn't connected. Changes are still saved, and the cooler shows them when it's back.",
            "Cooler not connected",
            "Not on the cooler: it isn't connected.",
        ),
    ] {
        let mut state = base();
        state.cooler_state = cooler;
        window.state(state);
        assert_banners(&window, Some(banner), &format!("{cooler:?}"));
        let words = window.column_words();
        assert_eq!(words.len(), 3, "the column keeps its lines: {cooler:?}");
        assert_eq!(words[1], status, "{cooler:?}");
        assert_eq!(
            window
                .names()
                .description("Cooler display preview")
                .as_deref(),
            Some(format!("Load · CPU. {away}").as_str()),
            "{cooler:?}"
        );
        assert_eq!(
            window.header(),
            [(true, true), (true, true)],
            "nothing disabled"
        );
    }

    // A Music mode adds the sound.
    let mut state = base();
    state.mode = Some(13);
    window.state(state);
    assert_eq!(window.column_words()[3], "Sound connected");

    // The off screen's note was announced when it showed (Accessible names).
    assert_eq!(
        said.borrow().first().map(String::as_str),
        Some(
            "Not fully on: the display service failed. Turn it on to finish. The journal says why \
             the service failed."
        )
    );
    said.borrow_mut().clear();
    // Not available in this session: only the message, here in a session logind reports remote
    // (D75).
    window.boot(Boot {
        may_flip: false,
        ..all_on()
    });
    window.refused();
    assert_eq!(
        window.screen().0,
        "not-available",
        "only the not-available message"
    );
    // Only the title and the close icon (Window, The header, by state).
    assert_eq!(window.header(), [(false, false), (true, true)]);
    assert_banners(&window, None, "not available");
    assert_eq!(window.actions_enabled(), [false; 3]);
    assert!(window.not_available().is_visible());
    assert_eq!(
        window.shown(),
        Some(View::NotAvailable {
            heading: "OpenDeepCool can be used only from the session at the PC",
            text: "This session is remote or not the active one.",
        })
    );
    assert_eq!(
        window
            .names()
            .description("Not available in this session")
            .as_deref(),
        Some(REMOTE)
    );
    // Announced once on entering it, not again while it stays.
    window.refused();
    assert_eq!(*said.borrow(), [REMOTE]);

    // The service gone: the off screen, whatever the session was.
    window.down();
    assert_banners(&window, None, "down after a refusal");
    assert_eq!(window.screen(), ("main".to_owned(), "off".to_owned()));
    close(window);
}

/// The not-available message as screen readers get it, in a session logind reports remote or
/// not active, and in one it reports active and local, or can't tell about (design, D75).
const REMOTE: &str = "OpenDeepCool can be used only from the session at the PC. This session is \
                      remote or not the active one.";
const LOCAL: &str = "OpenDeepCool isn't allowed in this session. The service refused this \
                     session. The journal says why.";

// The not-available message's words follow logind's view of the session (design, D75): the local
// words until logind answers, the remote ones when it reports the session remote or not active;
// the labels and the group's description are the words shown, which are announced once when the
// message shows, again only when they change, and not at a render that leaves them.
fn not_available_words(app: &gtk::Application) {
    let ((window, _), said) = shown_saying(app);
    let words = || {
        let mut out = Vec::new();
        label_texts(window.not_available().upcast_ref(), &mut out);
        out
    };
    let described = || window.names().description("Not available in this session");
    // `Boot`'s default: logind hasn't answered yet.
    window.refused();
    assert_eq!(
        words(),
        [
            "OpenDeepCool isn't allowed in this session",
            "The service refused this session. The journal says why."
        ]
    );
    assert_eq!(described().as_deref(), Some(LOCAL));
    assert_eq!(*said.borrow(), [LOCAL]);
    // logind's answer: remote. The new words, announced once.
    let remote = Boot {
        may_flip: false,
        ..all_on()
    };
    window.boot(remote.clone());
    assert_eq!(
        words(),
        [
            "OpenDeepCool can be used only from the session at the PC",
            "This session is remote or not the active one."
        ]
    );
    assert_eq!(described().as_deref(), Some(REMOTE));
    assert_eq!(*said.borrow(), [LOCAL, REMOTE]);
    // A render that changes nothing says nothing.
    window.refused();
    window.boot(remote);
    assert_eq!(*said.borrow(), [LOCAL, REMOTE]);
    // Active and local again: the local words, once.
    window.boot(all_on());
    assert_eq!(described().as_deref(), Some(LOCAL));
    assert_eq!(*said.borrow(), [LOCAL, REMOTE, LOCAL]);
    // Left and entered again: announced again.
    window.state(base());
    said.borrow_mut().clear();
    window.refused();
    assert_eq!(*said.borrow(), [LOCAL]);
    close(window);
}

/// The app has no terminal commands, lead-in or Copy button anywhere (owner, 2026-11-19): they
/// are in the README.
fn assert_no_terminal(window: &Window) {
    for name in ["Terminal commands", "Copy terminal commands"] {
        assert!(window.names().find(name).is_none(), "{name}");
    }
    let mut texts = Vec::new();
    label_texts(window.widget().upcast_ref(), &mut texts);
    for text in texts {
        let lower = text.to_lowercase();
        assert!(
            !lower.contains("systemctl") && !lower.contains("terminal"),
            "a terminal command in the app: {text:?}"
        );
    }
}

// The Start at boot switch (Start at boot): on the off screen without its heading, on the
// Configuration page as the last card; one switch, moved between them, and no terminal commands
// anywhere (owner, 2026-11-19: they are in the README). A flip asks the client, keeps the trough at systemd's state,
// and at its end screen readers hear the switch's state and the switch has the focus again.
fn start_at_boot(app: &gtk::Application) {
    let ((window, asked), said) = shown_saying(app);
    let startup = window.startup();
    let switch = startup.switch().clone();
    window.down();
    window.boot(new_install());
    // The off screen: the card, no heading, and no terminal commands.
    assert!(window.startup_on_off_screen());
    assert!(startup.card().is_visible());
    assert!(!startup.heading_shown());
    assert_no_terminal(&window);
    // The row is its title and the switch: no subtitle under the title (owner, 2026-11-19).
    let mut texts = Vec::new();
    label_texts(startup.card().upcast_ref(), &mut texts);
    assert!(texts.iter().all(|t| !t.contains("whole PC")), "{texts:?}");
    // And no hint at the card's foot (owner, 2026-11-19).
    assert!(
        texts.iter().all(|t| !t.starts_with("When it's on")),
        "{texts:?}"
    );
    assert_eq!(startup.note(), None, "a new install has no note");
    assert!(!switch.is_active() && !switch.state() && switch.is_sensitive());
    run_until("the switch takes the first focus", || switch.is_focus());
    let renderer = Renderer::new();
    run_for(Duration::from_millis(100));
    print!(
        "{}; ",
        save_png(&renderer.0, window.widget(), "off-screen").display()
    );

    // A flip: the client is asked, the trough stays off.
    asked.borrow_mut().clear();
    switch.set_active(true);
    run_for(Duration::from_millis(20));
    assert_eq!(*asked.borrow(), [Request::StartAtBoot(true)]);
    assert!(!switch.state(), "the trough keeps systemd's state");
    // The client's flip runs: the handle on, the trough off, insensitive, no line (owner,
    // 2026-11-22).
    let mut flipping = new_install();
    flipping.begin(Direction::On).expect("a flip");
    window.boot(flipping.clone());
    assert!(switch.is_active() && !switch.state() && !switch.is_sensitive());
    assert_eq!(startup.note(), None);
    assert_eq!(window.names().description("Start at boot"), None);
    // Closed dialog: back at off, sensitive, with no note (it changed nothing, and the switch
    // shows the state; owner, 2026-11-19); announced as the switch's state, focus back.
    said.borrow_mut().clear();
    flipping.end(Some(Failure::Dismissed(Direction::On)), false);
    window.boot(flipping);
    assert!(!switch.is_active() && !switch.state() && switch.is_sensitive());
    assert_eq!(startup.note(), None, "no note for a closed dialog");
    assert_eq!(*said.borrow(), ["Start at boot is off."]);
    run_until("the focus comes back", || switch.is_focus());

    // A remote or inactive session: the heading, no card, and no commands.
    window.boot(Boot {
        may_flip: false,
        ..new_install()
    });
    assert!(!startup.card().is_visible());
    assert_no_terminal(&window);
    assert_eq!(window.off_heading().as_deref(), Some("OpenDeepCool is off"));

    // The service runs: the card moves to the Configuration page, last, with its heading.
    window.boot(read(
        UnitFile::Disabled,
        Run::Running,
        UnitFile::Disabled,
        false,
    ));
    window.state(base());
    assert!(!window.startup_on_off_screen());
    assert!(startup.card().is_visible() && startup.heading_shown());
    let cards = window.config_page().cards().clone();
    assert_eq!(
        cards.last_child().as_ref(),
        Some(startup.card().upcast_ref()),
        "the last card"
    );
    assert_eq!(
        startup.note().as_deref(),
        Some(
            "Not fully on: the display service runs now, but doesn't start at boot, and the sound \
             for Music is off. Turn it on to finish."
        )
    );
    assert_no_terminal(&window);
    // A failed read: its note alone, and the switch can't be used.
    window.boot(Boot {
        known: Known::Failed,
        ..Boot::default()
    });
    assert_eq!(
        startup.note().as_deref(),
        Some("Can't tell whether OpenDeepCool is on: reading it from systemd failed.")
    );
    assert_no_terminal(&window);
    assert!(!switch.is_sensitive());
    // On: everything holds, no note.
    window.boot(all_on());
    assert!(switch.is_active() && switch.state() && switch.is_sensitive());
    assert_eq!(startup.note(), None);
    // A failed off: its note, and no commands.
    let mut off = all_on();
    off.begin(Direction::Off).expect("a flip");
    window.boot(off.clone());
    assert!(!switch.is_active() && switch.state() && !switch.is_sensitive());
    off.end(Some(Failure::NotAuthorized(Direction::Off)), true);
    window.boot(off);
    assert_eq!(
        startup.note().as_deref(),
        Some(
            "Not changed: the password wasn't accepted, or no password dialog could open in this \
             session."
        )
    );
    assert_no_terminal(&window);
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(100));
    // Scrolled to its end, so the picture shows the Startup card it is named after (D64).
    let adjustment = window.config_page().scroller().vadjustment();
    adjustment.set_value(adjustment.upper() - adjustment.page_size());
    run_for(Duration::from_millis(150));
    let card = startup
        .card()
        .compute_bounds(window.config_page().widget())
        .expect("the card's place");
    assert!(
        card.y() >= 0.0
            && card.y() + card.height() <= window.config_page().widget().height() as f32,
        "the Startup card is in the picture: {card:?}"
    );
    let page = save_png(
        &renderer.0,
        window.config_page().widget(),
        "configuration-startup",
    );
    print!("{}; ", page.display());
    drop(renderer);
    // The app setting the switch itself asks nothing.
    asked.borrow_mut().clear();
    window.boot(new_install());
    window.boot(all_on());
    run_for(Duration::from_millis(20));
    assert!(
        !asked
            .borrow()
            .iter()
            .any(|r| matches!(r, Request::StartAtBoot(_))),
        "{:?}",
        asked.borrow()
    );
    close(window);
}

// `write-failed` shows as connected for 2 s, then its banner; any other state ends the wait.
fn sending_fails(app: &gtk::Application) {
    let (window, _) = shown(app);
    let mut state = base();
    state.cooler_state = Some(CoolerState::WriteFailed);
    window.state(state.clone());
    assert_banners(&window, None, "under 2 s");
    run_for(Duration::from_millis(1700));
    assert_banners(&window, None, "still under 2 s");
    run_until("the 2 s pass", || window.banners().cooler_text().is_some());
    assert_eq!(
        window.banners().cooler_text().as_deref(),
        Some(
            "The cooler is connected, but sending it the picture fails. The service keeps trying by itself, and changes are still saved. The journal says more."
        )
    );
    assert_eq!(window.column_words()[1], "Cooler: sending fails");
    // Connected again: the banner goes; failing again waits 2 s again.
    window.state(base());
    assert_banners(&window, None, "connected again");
    window.state(state);
    run_for(Duration::from_millis(500));
    assert_banners(&window, None, "a new wait");
    close(window);
}

// The status items stand 36 px under the caption (owner, 2026-11-19 and 2026-11-22: more room
// than the column's 10 px between its other children; 24 px before), with no reason line
// between them.
fn status_gap(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(base());
    run_for(Duration::from_millis(200));
    let preview = window
        .names()
        .find("Cooler display preview")
        .expect("the preview");
    let frame = preview.parent().expect("its frame");
    let caption = frame.next_sibling().expect("the caption");
    let column = frame.parent().expect("the column");
    let status = window.names().find("Cooler status").expect("the status");
    let place = |widget: &gtk::Widget| {
        widget
            .compute_bounds(&column)
            .expect("a place in the column")
    };
    let (caption_at, status_at) = (place(&caption), place(&status));
    assert_eq!(
        status_at.y() - (caption_at.y() + caption_at.height()),
        36.0,
        "the caption {caption_at:?}, the first status item {status_at:?}"
    );
    close(window);
}

// The caption's text and each status item are centred in the column (owner, 2026-11-19), each
// item on its own, so a row that changes its words moves only itself.
fn column_centred(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(base());
    run_for(Duration::from_millis(200));
    let preview = window
        .names()
        .find("Cooler display preview")
        .expect("the preview");
    let frame = preview.parent().expect("its frame");
    let column = frame.parent().expect("the column");
    let caption = frame
        .next_sibling()
        .and_then(|w| w.downcast::<gtk::Label>().ok())
        .expect("the caption");
    assert_eq!(caption.xalign(), 0.5, "the caption's text");
    assert_eq!(caption.justify(), gtk::Justification::Center);
    let middle = |widget: &gtk::Widget| {
        let b = widget
            .compute_bounds(&column)
            .expect("a place in the column");
        b.x() + b.width() / 2.0
    };
    let axis = middle(caption.upcast_ref());
    for name in ["Cooler status", "Service status"] {
        let row = window.names().find(name).expect(name);
        assert!(
            (middle(&row) - axis).abs() <= 1.0,
            "{name} is at {}, the caption's middle at {axis}",
            middle(&row)
        );
    }
    close(window);
}

// Each page's content starts 24 px under its page bar (owner, 2026-11-19 and 2026-11-22: more room
// between the title and what follows; 6 px, then 14): the bar's 18 px below and the page's own 6.
fn title_to_content(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(base());
    run_for(Duration::from_millis(200));
    // The Display page, then the Configuration page: the first content of each, its bar above.
    let display_first = window
        .names()
        .find("Load options")
        .and_then(|flow| flow.parent())
        .expect("the Load group");
    let gap_under_bar = |content: &gtk::Widget, window: &Window| {
        let scroller = content
            .ancestor(gtk::ScrolledWindow::static_type())
            .expect("the page's scroller");
        let bar = scroller
            .parent()
            .and_then(|page| page.first_child())
            .expect("the page bar");
        let place = |w: &gtk::Widget| w.compute_bounds(window.widget()).expect("a place");
        let (bar_at, content_at) = (place(&bar), place(content));
        content_at.y() - (bar_at.y() + bar_at.height())
    };
    assert_eq!(gap_under_bar(&display_first, &window), 24.0, "Display");
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(250));
    let config_first = window
        .names()
        .find("Theme settings")
        .expect("the Theme card");
    assert_eq!(gap_under_bar(&config_first, &window), 24.0, "Configuration");
    close(window);
}

// A page's title is centred over the whole right panel, not between its icon and the edge (owner,
// 2026-11-22): the title's centre is the page's centre, with the Refresh icon at the end of
// Display's bar and the back icon at the start of Configuration's.
fn titles_centred(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(base());
    run_for(Duration::from_millis(200));
    let place = |w: &gtk::Widget| w.compute_bounds(window.widget()).expect("a place");
    let middle = |w: &gtk::Widget| {
        let b = place(w);
        b.x() + b.width() / 2.0
    };
    let page = window.display_page().widget().clone();
    let bar = page
        .first_child()
        .and_downcast::<gtk::CenterBox>()
        .expect("a centred bar");
    let title = bar.center_widget().expect("the title");
    assert_eq!(
        title.downcast_ref::<gtk::Label>().map(|l| l.text()),
        Some("Display".into())
    );
    let (title_middle, panel_middle) = (middle(&title), middle(page.upcast_ref()));
    assert!(
        (title_middle - panel_middle).abs() <= 1.0,
        "Display: the title is at {title_middle}, the panel's middle at {panel_middle}"
    );
    let refresh = window.display_page().refresh().clone();
    assert!(
        place(refresh.upcast_ref()).x() > place(&title).x() + place(&title).width(),
        "Refresh stays at the end, right of the title"
    );
    // The Configuration page: its title in the middle, the back icon at the start.
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    run_for(Duration::from_millis(250));
    let page = window.config_page().widget().clone();
    let bar = page
        .first_child()
        .and_downcast::<gtk::CenterBox>()
        .expect("a centred bar");
    let title = bar.center_widget().expect("the title");
    assert_eq!(
        title.downcast_ref::<gtk::Label>().map(|l| l.text()),
        Some("Configuration".into())
    );
    let (title_middle, panel_middle) = (middle(&title), middle(page.upcast_ref()));
    assert!(
        (title_middle - panel_middle).abs() <= 1.0,
        "Configuration: the title is at {title_middle}, the panel's middle at {panel_middle}"
    );
    let back = window.config_page().back().clone();
    assert!(
        place(back.upcast_ref()).x() + place(back.upcast_ref()).width() < place(&title).x(),
        "Back stays at the start, left of the title"
    );
    close(window);
}

// "Refreshed" for 1.5 s; a refusal's words.
fn feedback(app: &gtk::Application) {
    let ((window, _), said) = shown_saying(app);
    window.state(base());
    assert_eq!(window.feedback(), None);
    window.refreshed();
    assert_eq!(window.feedback().as_deref(), Some("Refreshed"));
    run_for(Duration::from_millis(1300));
    assert_eq!(window.feedback().as_deref(), Some("Refreshed"));
    run_until("the label goes", || window.feedback().is_none());
    // `Boot`'s default, as before logind answers: the service refused (D75).
    window.refusal(Refused::Change, &Reason::NotAuthorized);
    assert_eq!(
        window.feedback().as_deref(),
        Some("Not changed. The service refused it. The journal says why.")
    );
    // The label is centred over the right panel (the pages), 64 px above its foot (owner,
    // 2026-11-22: 16 px, then 48), not over the whole window (owner, 2026-11-19).
    run_for(Duration::from_millis(100));
    let label = window.names().find("Change feedback").expect("the label");
    let panel = label.parent().expect("the pages' overlay");
    let place = |widget: &gtk::Widget| {
        widget
            .compute_bounds(window.widget())
            .expect("a place in the window")
    };
    let (label_at, panel_at) = (place(&label), place(&panel));
    let middle = |b: &gtk::graphene::Rect| b.x() + b.width() / 2.0;
    assert!(
        (middle(&label_at) - middle(&panel_at)).abs() <= 1.0,
        "the label {label_at:?} is not centred over the panel {panel_at:?}"
    );
    let window_at = place(window.widget().upcast_ref());
    assert!(
        panel_at.x() > window_at.x() + 100.0
            && (middle(&label_at) - middle(&window_at)).abs() > 20.0,
        "the panel {panel_at:?} sits right of the column, so its middle is not the window's"
    );
    assert_eq!(
        (panel_at.y() + panel_at.height()) - (label_at.y() + label_at.height()),
        64.0,
        "the label stands 64 px above the panel's foot"
    );
    window.refusal(
        Refused::Refresh,
        &Reason::Message("the service failed".to_owned()),
    );
    assert_eq!(
        window.feedback().as_deref(),
        Some("Not refreshed. the service failed")
    );
    // A session logind reports remote or not active: the words as before (D75).
    window.boot(Boot {
        may_flip: false,
        ..Boot::default()
    });
    window.refusal(Refused::Refresh, &Reason::NotAuthorized);
    assert_eq!(
        window.feedback().as_deref(),
        Some("Not refreshed. This session may not change settings.")
    );
    assert_eq!(
        *said.borrow(),
        [
            "Refreshed",
            "Not changed. The service refused it. The journal says why.",
            "Not refreshed. the service failed",
            "Not refreshed. This session may not change settings."
        ],
        "screen readers get the same words (D60: Refreshed too)"
    );
    close(window);
}

/// The classes of the dot of the status item named `name`.
fn dot_classes(window: &Window, name: &str) -> Vec<String> {
    window
        .names()
        .find(name)
        .and_then(|row| row.first_child())
        .expect("the dot")
        .css_classes()
        .iter()
        .map(|c| c.to_string())
        .collect()
}

// The off screen in both own themes (design, D64, S-4): "is off" in Snowday, its service dot
// hollow; "isn't running" in Dusk, with the failed note, its service dot red. Saved for a person
// to look at.
fn off_screens(app: &gtk::Application) {
    let (window, _) = shown(app);
    let renderer = Renderer::new();
    for (look, boot, heading, dot, name) in [
        (
            common::Look::Snowday,
            new_install(),
            "OpenDeepCool is off",
            "off",
            "off-screen-snowday",
        ),
        (
            common::Look::Dusk,
            read(UnitFile::Enabled, Run::Failed, UnitFile::Enabled, true),
            "OpenDeepCool isn't running",
            "bad",
            "off-screen-not-running-dusk",
        ),
    ] {
        look.show(&window, base());
        window.down();
        window.boot(boot);
        run_for(Duration::from_millis(200));
        assert_eq!(window.off_heading().as_deref(), Some(heading), "{look:?}");
        let classes = dot_classes(&window, "Service status");
        assert!(classes.iter().any(|c| c == dot), "{look:?}: {classes:?}");
        if dot == "bad" {
            assert!(
                window
                    .startup()
                    .note()
                    .is_some_and(|n| n.starts_with("Not fully on: the display service failed.")),
                "{look:?}: the failed note {:?}",
                window.startup().note()
            );
        }
        print!(
            "{}; ",
            save_png(&renderer.0, window.widget(), name).display()
        );
        window.boot(all_on());
    }
    drop(renderer);
    close(window);
}

// Not available in this session (design, D64, S-5), in both own themes, in a session logind
// reports remote (D75); and S-16, in Dusk, in a session it reports active and local, which the
// service refused all the same (D75). Only the message shows, with the title and the close icon.
// Saved for a person to look at.
fn not_available_pictures(app: &gtk::Application) {
    let (window, _) = shown(app);
    let renderer = Renderer::new();
    let remote = Boot {
        may_flip: false,
        ..all_on()
    };
    let (far, here) = (
        "OpenDeepCool can be used only from the session at the PC",
        "OpenDeepCool isn't allowed in this session",
    );
    for (look, boot, name, heading) in [
        (
            common::Look::Dusk,
            remote.clone(),
            "not-available-dusk",
            far,
        ),
        (common::Look::Snowday, remote, "not-available-snowday", far),
        (
            common::Look::Dusk,
            all_on(),
            "not-available-local-dusk",
            here,
        ),
    ] {
        look.show(&window, base());
        window.boot(boot);
        window.refused();
        run_for(Duration::from_millis(200));
        assert_eq!(window.screen().0, "not-available", "{look:?}");
        assert!(window.not_available().is_visible());
        assert_eq!(window.header(), [(false, false), (true, true)], "{look:?}");
        let mut words = Vec::new();
        label_texts(window.not_available().upcast_ref(), &mut words);
        assert_eq!(words.first().map(String::as_str), Some(heading), "{name}");
        print!(
            "{}; ",
            save_png(&renderer.0, window.widget(), name).display()
        );
    }
    drop(renderer);
    close(window);
}

// The cooler banners in both own themes (design, D64, S-6): the not-connected banner's tint is the
// warning tint (--banner-warn), the no-access one's the error tint (--banner-error), read near the
// banner's top-right corner, away from its icon and words. Saved for a person to look at.
fn banner_pictures(app: &gtk::Application) {
    let (window, _) = shown(app);
    let renderer = Renderer::new();
    for look in [common::Look::Dusk, common::Look::Snowday] {
        let t = look.tokens();
        let suffix = if matches!(look, common::Look::Dusk) {
            "dusk"
        } else {
            "snowday"
        };
        for (cooler, tint, kind) in [
            (
                CoolerState::NotFound,
                odc_app::theme::blend(t.yellow, t.bg, 0.14),
                "not-connected",
            ),
            (
                CoolerState::NoAccess,
                odc_app::theme::blend(t.red, t.bg, 0.16),
                "no-access",
            ),
        ] {
            let mut state = base();
            state.cooler_state = Some(cooler);
            look.show(&window, state);
            run_for(Duration::from_millis(200));
            let banner = window.names().find("Cooler banner").expect("the banner");
            let b = banner.compute_bounds(window.widget()).expect("a place");
            print!(
                "{}; ",
                save_png(
                    &renderer.0,
                    window.widget(),
                    &format!("banner-{kind}-{suffix}")
                )
                .display()
            );
            // In the banner's 10 px bottom padding, above its 1 px line: at its left end, inside
            // the 14 px side padding, and half way along, clear of the window's rounded corners,
            // the icon and the words.
            let picture = common::Picture::of(&renderer.0, window.widget());
            let low = (b.y() + b.height()) as i32 - 4;
            for x in [b.x() as i32 + 6, (b.x() + b.width() / 2.0) as i32] {
                let px = picture.at(x, low);
                assert!(
                    near(px, tint),
                    "{look:?}, {kind}: the banner's tint at {x},{low} is {px:?}, not {tint:?} \
                     (the banner {b:?})"
                );
            }
        }
    }
    drop(renderer);
    close(window);
}

// The header bar with the gear pressed (design, D64, S-7), in both own themes: the Configuration
// page shown. The design asks for the bar alone where GTK maps it in the headless session, and
// otherwise for a record that it isn't drawn there and a check of the gear's state. These checks'
// weston has the kiosk shell, which fullscreens every window, and GTK hides a fullscreen window's
// header bar (`odc_testkit::weston`; GTK 4.24.1's `update_csd_visibility`), so here the record and
// the gear's state are what run.
fn header_pictures(app: &gtk::Application) {
    let (window, _) = shown(app);
    let renderer = Renderer::new();
    for (look, name) in [
        (common::Look::Dusk, "header-dusk"),
        (common::Look::Snowday, "header-snowday"),
    ] {
        look.show(&window, base());
        WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
        run_for(Duration::from_millis(200));
        // The gear: shown, usable and pressed, with the close icon beside it.
        assert!(window.gear_pressed(), "{look:?}: the gear is pressed");
        assert_eq!(window.header(), [(true, true), (true, true)], "{look:?}");
        assert_eq!(window.screen().1, "config", "{look:?}");
        let bar = window
            .gear()
            .ancestor(gtk::HeaderBar::static_type())
            .expect("the header bar");
        if bar.is_mapped() && bar.width() > 0 && bar.height() > 0 {
            print!("{}; ", save_png(&renderer.0, &bar, name).display());
        } else {
            assert!(
                window.widget().is_fullscreen() && !bar.is_child_visible(),
                "{look:?}: the header bar isn't drawn, and not because the window is fullscreen"
            );
            print!(
                "{name}: not drawn here, the kiosk shell fullscreens the window and GTK hides its \
                 header bar; the gear's state checked instead; "
            );
        }
        WidgetExt::activate_action(window.widget(), "win.back", None).expect("back");
        run_for(Duration::from_millis(100));
        assert!(!window.gear_pressed(), "{look:?}: the gear is up again");
    }
    drop(renderer);
    close(window);
}

// Text never widens a control (design, D62): a refusal with a made-up reason of 200 characters
// gives a notice that wraps, no wider than the right panel less 36 px. Saved for a person to look
// at.
fn long_feedback(app: &gtk::Application) {
    let (window, _) = shown(app);
    common::Look::Dusk.show(&window, base());
    run_for(Duration::from_millis(200));
    let reason: String = "The service couldn't save the setting: its folder refused the write, \
                          and it keeps the setting it had until the next change. "
        .chars()
        .cycle()
        .take(200)
        .collect();
    window.refusal(Refused::Change, &Reason::Message(reason));
    run_for(Duration::from_millis(150));
    let notice = window.names().find("Change feedback").expect("the notice");
    let panel = notice.parent().expect("the pages' overlay");
    let place = |w: &gtk::Widget| w.compute_bounds(window.widget()).expect("a place");
    let (notice_at, panel_at) = (place(&notice), place(&panel));
    assert!(
        notice_at.width() <= panel_at.width() - 36.0,
        "the notice is {} px wide in a {} px panel",
        notice_at.width(),
        panel_at.width()
    );
    let renderer = Renderer::new();
    print!(
        "{}; ",
        save_png(&renderer.0, window.widget(), "feedback-long-dusk").display()
    );
    drop(renderer);
    close(window);
}

// Status messages reach screen readers (design, D60; WCAG 2.2, 4.1.3): a cooler banner's words
// once when it appears or changes kind, nothing when it goes or stays; the saved mode's lost
// reading once when it appears; and each again after the service went and came back.
fn status_messages(app: &gtk::Application) {
    let ((window, _), said) = shown_saying(app);
    window.state(base());
    said.borrow_mut().clear();
    let taken = || said.borrow_mut().drain(..).collect::<Vec<String>>();
    let with_cooler = |cooler| {
        let mut state = base();
        state.cooler_state = Some(cooler);
        state
    };
    let not_connected = "The cooler isn't connected. Changes are still saved, and the cooler \
                         shows them when it's back.";
    window.state(with_cooler(CoolerState::NotFound));
    assert_eq!(taken(), [not_connected], "not found");
    window.state(with_cooler(CoolerState::NotFound));
    assert_eq!(taken(), Vec::<String>::new(), "the same state again");
    window.state(with_cooler(CoolerState::Released));
    assert_eq!(
        taken(),
        Vec::<String>::new(),
        "the same banner, another state"
    );
    window.state(with_cooler(CoolerState::NoAccess));
    assert_eq!(
        taken(),
        [
            "The cooler is plugged in, but the service can't open it. The udev rule that gives \
             the service access is missing or not applied yet. Restart the PC; if that doesn't \
             help, reinstall OpenDeepCool. The journal says more."
        ],
        "no access"
    );
    window.state(base());
    assert_eq!(
        taken(),
        Vec::<String>::new(),
        "connected: the banner goes in silence"
    );
    // The saved mode, Temperature · CPU + GPU, loses the GPU's temperature.
    let mut lost = base();
    lost.mode = Some(9);
    lost.unavailable_reasons = Some(
        [(9, "Gpu temperature: no device found".to_owned())]
            .into_iter()
            .collect(),
    );
    window.state(lost.clone());
    let line = "GPU temperature: no device found. The cooler shows dashes until it's back.";
    assert_eq!(window.column_words()[1], line);
    assert_eq!(taken(), [line], "the lost reading");
    window.state(lost.clone());
    assert_eq!(taken(), Vec::<String>::new(), "still lost");
    // The service goes and comes back with the cooler away: the banner is new again.
    window.down();
    assert_eq!(taken(), Vec::<String>::new(), "nothing for the off screen");
    window.state(with_cooler(CoolerState::NotFound));
    assert_eq!(taken(), [not_connected], "the banner again");
    close(window);
}

// The header and the two pages (Window): the title stays in the middle with the gear and the
// close icon at the end; the gear is pressed on Configuration and goes back when pressed again;
// Back, Escape's action and the gear leave it; the page's title is announced and the focus moves
// when the user changes the page, not when the window returns to it after the service did.
fn header_and_pages(app: &gtk::Application) {
    let ((window, asked), said) = shown_saying(app);
    window.state(base());
    run_for(Duration::from_millis(150));
    let offset = window.title_offset().expect("the title has a place");
    assert!(
        offset.abs() <= 1.0,
        "the title is {offset} px off the middle"
    );

    // The gear opens Configuration: pressed, the title announced, the focus on Back.
    let gear = window.gear().clone();
    gear.emit_clicked();
    assert_eq!(window.screen().1, "config");
    assert!(window.gear_pressed());
    assert!(window.config_page().back().is_focus(), "focus on Back");
    assert_eq!(*said.borrow(), ["Configuration"]);
    // Pressed again, it goes back, and the focus lands on the gear.
    gear.emit_clicked();
    assert_eq!(window.screen().1, "display");
    assert!(!window.gear_pressed());
    assert!(gear.is_focus(), "focus on the gear");
    assert_eq!(*said.borrow(), ["Configuration", "Display"]);
    // The back icon is a button with the Back action: it closes the page too.
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    window.config_page().back().emit_clicked();
    assert_eq!(window.screen().1, "display");
    assert!(gear.is_focus());
    said.borrow_mut().clear();

    // The service goes down while Configuration shows: the off screen, the gear insensitive and
    // not pressed; back again, the window returns to Configuration with the gear pressed, and
    // says nothing.
    WidgetExt::activate_action(window.widget(), "win.configuration", None).expect("the page");
    said.borrow_mut().clear();
    window.down();
    assert_eq!(window.screen().1, "off");
    assert_eq!(window.header()[0], (true, false));
    assert!(!window.gear_pressed());
    window.state(base());
    assert_eq!(window.screen().1, "config");
    assert!(window.gear_pressed());
    assert!(
        said.borrow().is_empty(),
        "no announcement: {:?}",
        said.borrow()
    );
    assert!(
        !asked.borrow().contains(&Request::Refresh),
        "changing the page asks the service nothing"
    );
    close(window);
}

// Frames are watched once mapped; Refresh and the pages through their actions, and only where
// they can be used.
// Nothing in the window can be selected or take a click's focus (Task 56; owner, 2026-11-23):
// every label is not selectable and not focusable, and every control (button, switch, scale,
// dropdown, tile) takes no focus from a click, whichever page it is on. The keyboard still
// reaches the controls: they stay focusable.
fn nothing_selectable(app: &gtk::Application) {
    let (window, _) = shown(app);
    window.state(base());
    run_for(Duration::from_millis(200));
    fn walk(widget: &gtk::Widget, seen: &mut (usize, usize), problems: &mut Vec<String>) {
        if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            seen.0 += 1;
            if label.is_selectable() || label.is_focusable() {
                problems.push(format!(
                    "the label {:?} can be selected or focused",
                    label.text()
                ));
            }
        } else if widget.is::<gtk::Button>()
            || widget.is::<gtk::Switch>()
            || widget.is::<gtk::Scale>()
            || widget.is::<gtk::DropDown>()
            || widget.is::<gtk::FlowBoxChild>()
        {
            seen.1 += 1;
            if widget.gets_focus_on_click() {
                problems.push(format!(
                    "{} takes focus from a click",
                    widget.type_().name()
                ));
            }
        }
        let mut child = widget.first_child();
        while let Some(next) = child {
            walk(&next, seen, problems);
            child = next.next_sibling();
        }
    }
    let (mut seen, mut problems) = ((0, 0), Vec::new());
    walk(window.widget().upcast_ref(), &mut seen, &mut problems);
    assert!(problems.is_empty(), "{problems:#?}");
    // Both pages were looked at: the labels and the controls of the whole window.
    assert!(
        seen.0 > 30 && seen.1 > 30,
        "labels and controls seen: {seen:?}"
    );
    close(window);
}

fn requests(app: &gtk::Application) {
    let (window, asked) = shown(app);
    assert!(asked.borrow().contains(&Request::WatchFrames(true)));
    window.down();
    asked.borrow_mut().clear();
    WidgetExt::activate_action(window.widget(), "win.refresh", None).ok();
    run_for(Duration::from_millis(20));
    assert!(
        !asked.borrow().contains(&Request::Refresh),
        "no Refresh without the service"
    );
    window.state(base());
    WidgetExt::activate_action(window.widget(), "win.refresh", None).expect("the refresh action");
    run_for(Duration::from_millis(20));
    assert_eq!(*asked.borrow(), [Request::Refresh]);
    // Configuration opens the page, Back closes it, and Back works only there.
    WidgetExt::activate_action(window.widget(), "win.back", None).ok();
    assert_eq!(window.screen().1, "display", "Back does nothing on Display");
    WidgetExt::activate_action(window.widget(), "win.configuration", None)
        .expect("the page action");
    assert_eq!(window.screen().1, "config");
    assert_eq!(window.actions_enabled(), [true, true, true]);
    WidgetExt::activate_action(window.widget(), "win.back", None).expect("the back action");
    assert_eq!(window.screen().1, "display");
    // The service gone: neither page action works, and the page asked for stays shown nowhere.
    window.down();
    WidgetExt::activate_action(window.widget(), "win.configuration", None).ok();
    assert_eq!(window.screen().1, "off");
    window.state(base());
    // The keys of each action (Keyboard, Shortcuts): AT-SPI can't type on Wayland, so the
    // end-to-end run reaches the actions and this check their keys (decisions log D71).
    for (action, keys) in [
        ("win.configuration", &["<Control>comma"][..]),
        ("win.back", &["Escape", "<Alt>Left"]),
        ("win.refresh", &["F5", "<Control>r"]),
        ("win.close", &["<Control>w", "<Control>q"]),
    ] {
        assert_eq!(app.accels_for_action(action), keys, "{action}");
    }
    // The off screen has no commands and no Copy button.
    window.down();
    window.boot(new_install());
    assert_no_terminal(&window);
    close(window);
}

/// The design's tile names (Accessible names), typed here apart from the app's.
const TILE_NAMES: [&str; 25] = [
    "Load: CPU",
    "Load: GPU",
    "Load: RAM",
    "Load: CPU + GPU",
    "Load: CPU + RAM",
    "Load: GPU + RAM",
    "Temperature: CPU",
    "Temperature: GPU",
    "Temperature: CPU + GPU",
    "Power: CPU",
    "Power: GPU",
    "Power: CPU + GPU",
    "Music: Spectrum",
    "Music: Lub-dub + Spectrum",
    "Music: Coffee break + Spectrum",
    "Music: Cat tail + Spectrum",
    "Music: CPU temperature",
    "Music: GPU temperature",
    "Music: CPU load",
    "Music: GPU load",
    "Music: RAM load",
    "Music: Dancer",
    "Music: Lub-dub",
    "Music: Coffee break",
    "Music: Cat tail",
];

// Every name of the design's table built so far, typed here apart from the window's: each set
// on its widget, with the widget's role. A label's fixed name is on a group around it (decisions
// log D72).
fn names(app: &gtk::Application) {
    use gtk::AccessibleRole as R;
    let (window, _) = shown(app);
    let mut want: Vec<(&str, R)> = vec![
        ("Configuration", R::ToggleButton),
        ("Close", R::Button),
        ("Back", R::Button),
        ("Refresh display", R::Button),
        ("Change feedback", R::Group),
        ("Not available in this session", R::Group),
        ("Cooler banner", R::Group),
        ("Cooler display preview", R::Img),
        ("Unavailable reading", R::Group),
        ("Cooler status", R::Group),
        ("Service status", R::Group),
        ("Music sound status", R::Group),
        // The Display page (Task 5).
        ("Load options", R::Grid),
        ("Temperature options", R::Grid),
        ("Power options", R::Grid),
        ("Music options", R::Grid),
        ("Load unavailable reasons", R::Group),
        ("Temperature unavailable reasons", R::Group),
        ("Power unavailable reasons", R::Group),
        ("Music unavailable reasons", R::Group),
        // The Configuration page (Task 6) and its Theme card (Phase 11a Task 11).
        ("Theme settings", R::Group),
        ("Use system theme", R::Switch),
        ("Dark theme", R::ToggleButton),
        ("Light theme", R::ToggleButton),
        // The Default Theme subcategory (Phase 11a Task 50).
        ("Default Theme", R::Group),
        ("Appearance", R::Group),
        ("Window Opacity", R::Group),
        ("Window Corners", R::Group),
        ("Opaque window", R::ToggleButton),
        ("Transparent window", R::ToggleButton),
        ("Glassy window", R::ToggleButton),
        ("Sharp corners", R::ToggleButton),
        ("Rounded corners", R::ToggleButton),
        ("Theme status", R::Group),
        ("Display settings", R::Group),
        ("Music settings", R::Group),
        // The Rotation and unit toggles' groups (D61).
        ("Rotation", R::Group),
        ("Temperature unit", R::Group),
        ("Rotation 0°", R::ToggleButton),
        ("Rotation 90°", R::ToggleButton),
        ("Rotation 180°", R::ToggleButton),
        ("Rotation 270°", R::ToggleButton),
        ("Celsius", R::ToggleButton),
        ("Fahrenheit", R::ToggleButton),
        ("GPU", R::ComboBox),
        ("GPU in use", R::Group),
        ("Peak dots", R::Switch),
        ("Bar fall", R::Slider),
        ("Peak fall", R::Slider),
        // The Start at boot switch (Phase 11, Task 3) and the off screen.
        ("Service message", R::Group),
        ("Startup settings", R::Group),
        ("Start at boot", R::Switch),
        ("Start at boot status", R::Group),
    ];
    want.extend(TILE_NAMES.iter().map(|name| (*name, R::GridCell)));
    let labels: BTreeSet<String> = window.names().labels().into_iter().collect();
    let typed: BTreeSet<String> = want.iter().map(|(n, _)| (*n).to_owned()).collect();
    assert_eq!(labels, typed);
    assert_eq!(labels.len(), want.len(), "each name once");
    for (name, role) in want {
        let widget = window.names().find(name).expect(name);
        assert!(
            gtk::test_accessible_has_property(&widget, gtk::AccessibleProperty::Label),
            "{name}: no label"
        );
        assert_eq!(widget.accessible_role(), role, "{name}");
    }
    window.state(base());
    assert_eq!(
        window
            .names()
            .description("Cooler display preview")
            .as_deref(),
        Some("Load · CPU")
    );
    // No Omarchy theme and no portal here: no system theme is found, and the dimmed Use system
    // theme switch says why (D61).
    let switch = window.names().find("Use system theme").expect("the switch");
    assert!(!switch.is_sensitive());
    assert_eq!(
        window.names().description("Use system theme").as_deref(),
        Some("OpenDeepCool can't find the system's theme and is using its own.")
    );
    close(window);
}
