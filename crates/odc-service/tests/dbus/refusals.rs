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
        // Once polkit answers, each held call is refused and changes nothing.
        h.polkit.answer();
        let refused = format!("SetMode(2) from {} refused", held.name());
        assert!(
            soon(|| {
                h.journal
                    .lines()
                    .iter()
                    .filter(|(_, line)| line.starts_with(&refused))
                    .count()
                    == HELD_CALLS
            })
            .await,
            "every held call refused"
        );
        assert_eq!(h.saved_settings().mode, 3);
    });
}
