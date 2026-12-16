use super::*;

/// Every method of the main interface, called by `caller` with arguments of its signature that
/// the service would take from a caller polkit allows, and each one's result without its value.
async fn each_method(caller: &Client) -> Vec<(&'static str, Result<(), Error>)> {
    let main = &caller.main;
    vec![
        ("SetMode", main.set_mode(3).await),
        ("RotateScreen", main.rotate_screen().await),
        ("SetRotation", main.set_rotation(2).await),
        (
            "SetTemperatureUnit",
            main.set_temperature_unit("fahrenheit").await,
        ),
        ("ChooseGpu", main.choose_gpu("0000:00:02.0").await),
        ("Refresh", main.refresh().await),
        ("AttachAudio", main.attach_audio().await.map(drop)),
        ("SetMusicPeaks", main.set_music_peaks(false).await),
        ("SetMusicBarFall", main.set_music_bar_fall("fast").await),
        ("SetMusicPeakFall", main.set_music_peak_fall("fast").await),
        ("SetUseSystemTheme", main.set_use_system_theme(false).await),
        ("SetDarkTheme", main.set_dark_theme(false).await),
        ("SetWindowOpacity", main.set_window_opacity("glassy").await),
        ("SetWindowCorners", main.set_window_corners("sharp").await),
        ("GetState", main.get_state().await.map(drop)),
        ("Watch", main.watch().await),
        ("Unwatch", main.unwatch().await),
        ("WatchFrames", main.watch_frames().await),
        ("UnwatchFrames", main.unwatch_frames().await),
        ("Diagnostics", main.diagnostics().await.map(drop)),
    ]
}

/// The main interface's methods as `docs/spec/dbus.md` lists them, sorted.
fn documented_methods() -> Vec<String> {
    let mut names: Vec<String> = members(&dbus_md(), INTERFACE)
        .iter()
        .filter_map(|member| member.strip_prefix("method "))
        .filter_map(|rest| rest.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    names.sort();
    names
}

// AGENTS.md rule 5 and `docs/spec/dbus.md`, Who may call: every method asks polkit before
// anything else, so a caller polkit refuses gets `NotAuthorized` from each one, whether a Music
// mode is shown or not, learns nothing of the state, changes nothing and is registered for
// nothing. Until Phase 12 (security review, SEC-03), `AttachAudio()` outside the Music modes
// answered such a caller `AudioNotWanted`, with the mode shown, before asking polkit.
#[test]
fn every_method_refuses_a_caller_polkit_refuses_and_tells_it_nothing() {
    let documented = documented_methods();
    for (name, settings) in [
        ("refused-load", Settings::default()),
        ("refused-music", music(13)),
    ] {
        let h = Harness::start(name, settings, music_status(), false);
        zbus::block_on(async {
            let (refused, changer) = (h.client().await, h.client().await);
            h.polkit.refuse(&refused.name());
            let mut changes = refused
                .main
                .receive_state_changed()
                .await
                .expect("a stream");
            let mut frames = refused.main.receive_frame().await.expect("a stream");
            let before = h.saved();
            let results = each_method(&refused).await;
            let mut called: Vec<String> = results.iter().map(|(m, _)| (*m).to_owned()).collect();
            called.sort();
            assert_eq!(called, documented, "{name}: every method, once each");
            for (method, result) in &results {
                assert!(
                    matches!(result, Err(Error::NotAuthorized(_))),
                    "{name}: {method}: {result:?}"
                );
            }
            assert_eq!(
                h.polkit.asked(&refused.name()).len(),
                documented.len(),
                "{name}: polkit asked once for each method, before anything else answered"
            );
            h.nothing_stored_or_applied(&before);
            assert_eq!(h.audio.holder(), None, "{name}: no pipe");
            // Registered for nothing: once polkit would let it read, a change and a frame still
            // send it nothing.
            h.polkit.allow(&refused.name());
            changer.main.set_mode(4).await.expect("mode 4");
            h.frame(lit(3));
            assert!(
                within(QUIET, next(&mut changes)).await.is_none(),
                "{name}: no StateChanged"
            );
            assert!(
                within(QUIET, next(&mut frames)).await.is_none(),
                "{name}: no Frame"
            );
        });
    }
}

/// How many calls the held caller sends.
const HELD_CALLS: usize = 50;

// The availability side of the architecture review's ARC-03 (Phase 12 security review, SEC-14):
// zbus runs each method call in a task of its own (zbus 6.2's object server, `spawn` on by
// default), so a caller whose polkit checks never come back keeps only its own calls waiting.
// The user at the PC still reads, changes and gets their signal and their frames as usual, however
// many such calls another caller sends without waiting for their replies.
#[test]
fn checks_that_never_answer_keep_only_their_own_calls_waiting() {
    let h = Harness::start(
        "held-checks",
        Settings::default(),
        status(readings(value(51))),
        false,
    );
    zbus::block_on(async {
        let (held, user, watcher, framer) = (
            h.client().await,
            h.client().await,
            h.client().await,
            h.client().await,
        );
        watcher.main.watch().await.expect("watches");
        framer.main.watch_frames().await.expect("watches frames");
        let mut changes = watcher
            .main
            .receive_state_changed()
            .await
            .expect("a stream");
        let mut frames = framer.main.receive_frame().await.expect("a stream");
        h.polkit.refuse(&held.name());
        h.polkit.hold(&held.name());
        for _ in 0..HELD_CALLS {
            let call = zbus::Message::method_call(OBJECT_PATH, "SetMode")
                .destination(BUS_NAME)
                .interface(INTERFACE)
                .with_flags(zbus::message::Flags::NO_REPLY_EXPECTED)
                .build(&(2_u32,))
                .expect("a call");
            held.conn.send(&call).await.expect("sent");
        }
        assert!(
            soon(|| h.polkit.asked(&held.name()).len() == HELD_CALLS).await,
            "every held call waits on polkit"
        );
        let state = within(WAIT, user.main.get_state())
            .await
            .expect("GetState answered in time")
            .expect("the state");
        assert_eq!(state_of(&state).mode, Some(1));
        within(WAIT, user.main.set_mode(3))
            .await
            .expect("SetMode answered in time")
            .expect("mode 3");
        let (keys, state) = next_changes(&mut changes, WAIT)
            .await
            .expect("StateChanged");
        assert_eq!(keys, ["Mode"]);
        assert_eq!(state.mode, Some(3));
        h.frame(lit(7));
        assert_eq!(next_frame(&mut frames, WAIT).await, Some(lit(7)));
        // Once polkit answers, each held call is refused and changes nothing. Their caller's
        // first refusal has a line of its own and the others are counted, in a line a minute
        // later (Phase 12 plan D14, Q5): the refusals' clock moves on a minute at each look, so
        // the check each second writes the count of those refused by then.
        h.polkit.answer();
        let line = format!("SetMode(2) from {} (user {USER}) refused", held.name());
        let count = format!("user {USER}: ");
        let refused = || -> usize {
            h.journal
                .lines()
                .iter()
                .map(|(_, text)| {
                    if text.starts_with(&line) {
                        1
                    } else {
                        text.strip_prefix(&count)
                            .and_then(|rest| rest.split(' ').next())
                            .and_then(|n| n.parse().ok())
                            .unwrap_or(0)
                    }
                })
                .sum()
        };
        assert!(
            soon(|| {
                h.clock.advance(MINUTE);
                refused() == HELD_CALLS
            })
            .await,
            "every held call refused: {:#?}",
            h.journal.lines()
        );
        assert_eq!(h.saved_settings().mode, 3);
    });
}

/// How many connections the refused account opens, with one call on each.
const CONNECTIONS: usize = 12;

/// The refused calls' lines in the journal, and the lines that count those left out.
fn refusal_lines(h: &Harness) -> Vec<(Priority, String)> {
    h.journal
        .lines()
        .into_iter()
        .filter(|(_, line)| line.contains(" refused"))
        .collect()
}

// Phase 12 plan D14, Q5 (owner, 2026-12-04; security review SEC-08): the journal gets the first
// refused call of each caller, then at most one line a minute for that caller, with the count of
// the refusals it left out and the last one's line. A caller is its Unix user, not its connection,
// so an account that opens a new connection for each call gets one line, not one for each;
// another user gets its own first line, and the callers whose user the bus doesn't give count as
// one. The count's line comes once the caller's minute is over, by the D-Bus side's clock, which
// the test moves.
#[test]
fn a_refused_user_gets_one_line_however_many_connections_it_opens() {
    let h = Harness::start(
        "refusal-lines",
        Settings::default(),
        status(readings(value(51))),
        false,
    );
    zbus::block_on(async {
        let mut names = Vec::new();
        for _ in 0..CONNECTIONS {
            let caller = h.client().await;
            h.polkit.refuse(&caller.name());
            assert!(matches!(
                caller.main.set_mode(3).await,
                Err(Error::NotAuthorized(_))
            ));
            names.push(caller.name());
        }
        let set_mode = |name: &String| {
            format!(
                "SetMode(3) from {name} (user {USER}) refused: polkit doesn't allow \
                 {CHANGE_SETTINGS_ACTION}"
            )
        };
        let get_state = |name: String| {
            format!(
                "GetState from {name} (user unknown) refused: polkit doesn't allow {USE_ACTION}"
            )
        };
        let lines = refusal_lines(&h);
        assert_eq!(
            lines.len(),
            1,
            "one line for user {USER}'s {CONNECTIONS} connections: {lines:#?}"
        );
        let other = h.client().await;
        h.polkit.refuse(&other.name());
        h.credentials.give(
            &other.name(),
            Identity {
                user: Some(USER + 1),
                groups: Some(Vec::new()),
                pid: Some(PID),
            },
        );
        assert!(matches!(
            other.main.refresh().await,
            Err(Error::NotAuthorized(_))
        ));
        let unknown = [h.client().await, h.client().await];
        for caller in &unknown {
            h.polkit.refuse(&caller.name());
            h.credentials.give(&caller.name(), Identity::default());
            assert!(matches!(
                caller.main.get_state().await,
                Err(Error::NotAuthorized(_))
            ));
        }
        let firsts = vec![
            (Priority::Notice, set_mode(&names[0])),
            (
                Priority::Notice,
                format!(
                    "Refresh from {} (user {}) refused: polkit doesn't allow \
                     {CHANGE_SETTINGS_ACTION}",
                    other.name(),
                    USER + 1
                ),
            ),
            (Priority::Notice, get_state(unknown[0].name())),
        ];
        assert_eq!(refusal_lines(&h), firsts, "the first of each caller");
        h.after_checks(MINUTE - Duration::from_secs(1)).await;
        assert_eq!(
            refusal_lines(&h),
            firsts,
            "no count before the minute is over"
        );
        h.clock.advance(Duration::from_secs(1));
        let mut all = firsts.clone();
        all.extend([
            (
                Priority::Notice,
                format!(
                    "user {USER}: {} more calls refused in the last minute, not written one by \
                     one; the last: {}",
                    CONNECTIONS - 1,
                    set_mode(&names[CONNECTIONS - 1])
                ),
            ),
            (
                Priority::Notice,
                format!(
                    "callers whose user is unknown: 1 more call refused in the last minute, not \
                     written one by one; the last: {}",
                    get_state(unknown[1].name())
                ),
            ),
        ]);
        assert!(
            soon(|| refusal_lines(&h) == all).await,
            "one count for each caller with refusals left out: {:#?}",
            refusal_lines(&h)
        );
    });
}

// Every refusal the D-Bus side writes counts against its caller's one line a minute, whatever
// refused it: polkit, or an argument the service doesn't take once polkit allows the call (Phase
// 12 plan D14, Q5). The refusal at polkit's time limit counts too (`time_limit.rs`).
#[test]
fn every_kind_of_refusal_counts_against_its_caller_s_line_a_minute() {
    let h = Harness::start(
        "refusal-kinds",
        Settings::default(),
        status(readings(value(51))),
        false,
    );
    zbus::block_on(async {
        let caller = h.client().await;
        h.polkit.refuse(&caller.name());
        for _ in 0..3 {
            assert!(matches!(
                caller.main.set_rotation(4).await,
                Err(Error::NotAuthorized(_))
            ));
        }
        // polkit allows it now, and its argument is refused: still the same caller.
        h.polkit.allow(&caller.name());
        assert!(matches!(
            caller.main.set_rotation(4).await,
            Err(Error::InvalidArgument(_))
        ));
        let lines = refusal_lines(&h);
        assert_eq!(lines.len(), 1, "{lines:#?}");
        h.clock.advance(MINUTE);
        let count = (
            Priority::Notice,
            format!(
                "user {USER}: 3 more calls refused in the last minute, not written one by one; \
                 the last: SetRotation(4) from {} (user {USER}) refused: rotation 4 isn't 0 to 3",
                caller.name()
            ),
        );
        assert!(
            soon(|| refusal_lines(&h).contains(&count)).await,
            "{:#?}",
            refusal_lines(&h)
        );
    });
}

// A call that fails inside the service changes nothing and writes its own line, as a refused
// call's, within its caller's line a minute; the failure's own error line comes each time, outside
// that limit (`docs/spec/dbus.md`, Errors). Until Phase 12 (security review, SEC-16),
// `RotateScreen()` was the one setter that didn't go through `Shared::change`, so a rotation that
// couldn't be saved wrote only the error line, naming neither the call nor its caller.
#[test]
fn a_rotation_that_cant_be_saved_writes_its_call_s_line_within_the_limit() {
    let h = Harness::start(
        "rotation-unsaved",
        Settings::default(),
        status(readings(value(51))),
        false,
    );
    // A plain file where the state directory was fails every write, even root's.
    fs::remove_dir_all(&h.state).expect("the state directory goes");
    fs::write(&h.state, "").expect("a plain file in its place");
    zbus::block_on(async {
        let caller = h.client().await;
        let mut why = String::new();
        for _ in 0..2 {
            match caller.main.rotate_screen().await {
                Err(Error::Failed(text)) => why = text,
                other => panic!("{other:?}"),
            }
        }
        assert!(why.starts_with("the settings can't be saved: "), "{why}");
        assert_eq!(h.apply.take(), None, "nothing applied");
        let errors = h
            .journal
            .lines()
            .into_iter()
            .filter(|(priority, text)| *priority == Priority::Error && *text == why)
            .count();
        assert_eq!(errors, 2, "the failure's own line, each time");
        let line = format!(
            "RotateScreen from {} (user {USER}) refused: {why}",
            caller.name()
        );
        assert_eq!(
            refusal_lines(&h),
            [(Priority::Notice, line.clone())],
            "the call's line, once in its minute"
        );
        h.clock.advance(MINUTE);
        let count = (
            Priority::Notice,
            format!(
                "user {USER}: 1 more call refused in the last minute, not written one by one; \
                 the last: {line}"
            ),
        );
        assert!(
            soon(|| refusal_lines(&h).contains(&count)).await,
            "{:#?}",
            refusal_lines(&h)
        );
    });
}

// The watchers are counted by their Unix user, at most 8 each and 32 in all, so `Watch()` and
// `WatchFrames()` refuse a caller polkit allows when the bus doesn't give its user: `NotAuthorized`,
// and no watcher (`docs/spec/dbus.md`, Errors; Phase 12 security, Sub-phase 9). Such callers count
// as one in the journal's refusal lines.
#[test]
fn a_watcher_whose_user_the_bus_does_not_give_is_refused() {
    let h = Harness::start(
        "unknown-watcher",
        Settings::default(),
        status(readings(value(51))),
        false,
    );
    zbus::block_on(async {
        let caller = h.client().await;
        h.credentials.give(&caller.name(), Identity::default());
        let watch = caller.main.watch().await;
        assert!(matches!(watch, Err(Error::NotAuthorized(_))), "{watch:?}");
        let frames = caller.main.watch_frames().await;
        assert!(matches!(frames, Err(Error::NotAuthorized(_))), "{frames:?}");
        let line = |call: &str| {
            format!(
                "{call} from {} (user unknown) refused: the bus doesn't say whose the caller is",
                caller.name()
            )
        };
        assert_eq!(
            refusal_lines(&h),
            [(Priority::Notice, line("Watch"))],
            "the first refusal alone"
        );
        h.clock.advance(MINUTE);
        let count = (
            Priority::Notice,
            format!(
                "callers whose user is unknown: 1 more call refused in the last minute, not \
                 written one by one; the last: {}",
                line("WatchFrames")
            ),
        );
        assert!(
            soon(|| refusal_lines(&h).contains(&count)).await,
            "{:#?}",
            refusal_lines(&h)
        );
    });
}
