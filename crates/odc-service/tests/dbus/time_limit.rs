use super::*;

/// The D-Bus side's limit on its own calls in these tests: shorter than the service's
/// [`CALL_LIMIT`], so that they run quickly, and still over four hundred times the 4.3 ms at most
/// that the other caller's two calls took on the development PC (2026-12-04).
const LIMIT: Duration = Duration::from_secs(2);

/// How much later than [`LIMIT`] a refusal may come: over a thousand times the 0.7 ms at most
/// that it came after the limit on the development PC (2026-12-04), so that a slower PC passes
/// too (owner, 2026-11-17).
const LATE: Duration = Duration::from_secs(1);

// Phase 12 plan D14 (owner, 2026-12-04; architecture review ARC-03): the D-Bus side's own calls
// have a time limit, so a polkit that never answers a check gets the call refused at that limit,
// with `NotAuthorized`, as the contract refuses a call, and a warning in the journal that says
// why. Calls whose checks polkit answers are served meanwhile, as SEC-14's test shows for checks
// that wait without a limit.
#[test]
fn a_polkit_that_never_answers_gets_the_call_refused_at_the_time_limit_and_holds_up_no_one() {
    let h = Harness::start_with(
        "silent-polkit",
        Settings::default(),
        status(readings(value(51))),
        false,
        Asks::Bus,
        LIMIT,
    );
    zbus::block_on(async {
        let authority = HeldAuthority::default();
        let _polkit = authority.serve(&h.bus).await;
        let (held, user) = (h.client().await, h.client().await);
        authority.hold(&held.name());
        let start = Instant::now();
        let ((result, waited), (state, served)) = both(
            async {
                let result = within(LIMIT + LATE, held.main.set_mode(2)).await;
                (result, start.elapsed())
            },
            async {
                let state = user.main.get_state().await.expect("the state");
                user.main.set_mode(3).await.expect("mode 3");
                (state, start.elapsed())
            },
        )
        .await;
        let result = result.expect("refused at the limit, not later");
        assert!(
            matches!(&result, Err(Error::NotAuthorized(_))),
            "refused as the contract refuses a call: {result:?}"
        );
        assert!(
            waited >= LIMIT,
            "it waited for polkit until the limit: {waited:?}"
        );
        assert!(
            served < LIMIT,
            "the other caller was served while the check waited: {served:?}"
        );
        assert_eq!(state_of(&state).mode, Some(1));
        assert_eq!(authority.asked(&held.name()), 1, "polkit asked once");
        assert_eq!(
            h.saved_settings().mode,
            3,
            "the refused call changed nothing"
        );
        let why = format!(
            "SetMode(2) from {} (user {}) refused: the polkit check failed: polkit didn't answer \
             within 2 s",
            held.name(),
            rustix::process::getuid().as_raw()
        );
        assert!(
            h.journal
                .lines()
                .contains(&(Priority::Warning, why.clone())),
            "{why:?} in {:?}",
            h.journal.lines()
        );
        authority.answer();
    });
}

// Phase 12 plan D14, Q5: the refusal at polkit's time limit, a warning, counts against its
// caller's one line a minute as every refusal does, and the line that counts the refusals left out
// takes the most severe of their priorities, so a reader who looks only at warnings still sees
// that polkit didn't answer. The caller is its user, from the bus's own credentials here.
#[test]
fn a_refusal_at_the_time_limit_counts_with_its_caller_s_others_and_raises_the_count_s_priority() {
    let h = Harness::start_with(
        "silent-polkit-count",
        Settings::default(),
        status(readings(value(51))),
        false,
        Asks::Bus,
        LIMIT,
    );
    zbus::block_on(async {
        let authority = HeldAuthority::default();
        let _polkit = authority.serve(&h.bus).await;
        let caller = h.client().await;
        assert!(matches!(
            caller.main.set_rotation(4).await,
            Err(Error::InvalidArgument(_))
        ));
        authority.hold(&caller.name());
        let held = within(LIMIT + LATE, caller.main.set_mode(2))
            .await
            .expect("refused at the limit");
        assert!(matches!(held, Err(Error::NotAuthorized(_))), "{held:?}");
        authority.answer();
        assert!(matches!(
            caller.main.set_rotation(5).await,
            Err(Error::InvalidArgument(_))
        ));
        let user = rustix::process::getuid().as_raw();
        let first = (
            Priority::Notice,
            format!(
                "SetRotation(4) from {} (user {user}) refused: rotation 4 isn't 0 to 3",
                caller.name()
            ),
        );
        let refusals = || {
            h.journal
                .lines()
                .into_iter()
                .filter(|(_, line)| line.contains(" refused"))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            refusals(),
            std::slice::from_ref(&first),
            "the caller's first line alone"
        );
        h.clock.advance(MINUTE);
        let count = (
            Priority::Warning,
            format!(
                "user {user}: 2 more calls refused in the last minute, not written one by one; \
                 the last: SetRotation(5) from {} (user {user}) refused: rotation 5 isn't 0 to 3",
                caller.name()
            ),
        );
        assert!(
            soon(|| refusals() == [first.clone(), count.clone()]).await,
            "{:#?}",
            refusals()
        );
    });
}

// Phase 12 plan D14: the watchers' checks each second end at the limit too, each as the D-Bus
// side's progress for the watchdog, so a D-Bus side that waits for a silent polkit within the
// limit keeps progressing, however many watchers it checks in turn; the watcher is skipped, as
// for any failed check. Two watchers whose checks polkit never answers: the progress comes at
// the end of the first one's check, not only at the next round, two limits later.
#[test]
fn each_check_each_second_that_polkit_never_answers_ends_at_the_limit_as_progress() {
    let h = Harness::start_with(
        "silent-recheck",
        Settings::default(),
        status(readings(value(51))),
        false,
        Asks::Bus,
        LIMIT,
    );
    zbus::block_on(async {
        let authority = HeldAuthority::default();
        let _polkit = authority.serve(&h.bus).await;
        let (first, second) = (h.client().await, h.client().await);
        first.main.watch().await.expect("watches");
        second.main.watch().await.expect("watches");
        let asked = || authority.asked(&first.name()) + authority.asked(&second.name());
        authority.hold(&first.name());
        authority.hold(&second.name());
        let before = asked();
        assert!(
            soon_within(PROGRESS_WINDOW, || asked() > before).await,
            "the check each second waits for polkit"
        );
        let waiting = h.progress.dbus_at();
        let ended = h
            .progress_after(waiting, LIMIT + LATE)
            .await
            .expect("progress when the first check ends at the limit");
        assert!(
            ended - waiting >= LIMIT,
            "it waited the whole limit: {:?}",
            ended - waiting
        );
        h.progress_after(ended, LIMIT + LATE)
            .await
            .expect("progress when the second check ends at the limit");
        assert!(
            [&first, &second]
                .into_iter()
                .any(|watcher| h.journal_has(&format!(
                    "watcher {} no longer passes polkit's check",
                    watcher.name()
                ))),
            "{:?}",
            h.journal.lines()
        );
        authority.answer();
    });
}
