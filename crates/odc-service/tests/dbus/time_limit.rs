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
            "SetMode(2) from {} refused: the polkit check failed: polkit didn't answer within 2 s",
            held.name()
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
