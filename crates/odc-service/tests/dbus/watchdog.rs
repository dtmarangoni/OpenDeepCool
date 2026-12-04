use super::*;

/// How long a D-Bus side that stopped is watched for progress that must not come: over two of its
/// checks each second, each of which a D-Bus side that runs marks.
const STOPPED: Duration = Duration::from_millis(2500);

// Phase 12 plan D14 (owner, 2026-12-04; architecture review ARC-03): the D-Bus side's check each
// second is its progress, which the watchdog needs as it needs the device and sensor threads'.
// One that runs progresses each second; one that stops doesn't, here a check that never ends:
// the fake polkit answers in process, so no time limit on a D-Bus call ends its wait.
#[test]
fn the_check_each_second_is_the_d_bus_side_s_progress_until_it_stops() {
    let h = Harness::start(
        "progress",
        Settings::default(),
        status(readings(value(51))),
        false,
    );
    zbus::block_on(async {
        let begun = Instant::now();
        let first = h
            .progress_after(begun, PROGRESS_WINDOW)
            .await
            .expect("progress while it runs");
        h.progress_after(first, PROGRESS_WINDOW)
            .await
            .expect("progress again, at the next check");
        let watcher = h.client().await;
        watcher.main.watch().await.expect("watches");
        h.polkit.hold(&watcher.name());
        let rechecked = || h.polkit.asked(&watcher.name()).len() == 2;
        assert!(
            soon_within(PROGRESS_WINDOW, rechecked).await,
            "the check of the watcher each second waits"
        );
        let stopped = h.progress.dbus_at();
        sleep(STOPPED).await;
        assert_eq!(
            h.progress.dbus_at(),
            stopped,
            "no progress while the D-Bus side waits for good"
        );
        h.polkit.answer();
        h.progress_after(stopped, PROGRESS_WINDOW)
            .await
            .expect("progress again once the check ends");
    });
}
