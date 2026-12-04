# Phase 12, Sub-phase 2: the software architecture review

**Specialist:** Subagent 1, software architecture and system design
**Reviewed:** 2026-11-25, on branch `phase-12-deep-review`, from `113ad8f` (the baseline's code, `a27d4fa`, unchanged) to `41ad70d`
**Follow-up (Sub-phase 9, 2026-12-04):** the owner's answers to Q1 and Q2 (plan D14), built from `d719760` to `20dcf9e` by a new architecture specialist, since the first one's session had ended; each addition below is marked "(Sub-phase 9, 2026-12-04)"
**Prefix of the findings:** ARC
**Inputs:** the [guideline](../final-deep-review-guideline.md), the [plan](../plans/phase-12-deep-review.plan.md), its [solution review](../solution-reviews/phase-12-deep-review.review.md), the [tracking file](deep_review_tracking.md), `AGENTS.md`, `CLAUDE.md`, the PRD (phase table, Technical Approach, Testing Strategy, Phase 12, Decisions Log), [`project-overview.review.md`](../solution-reviews/project-overview.review.md), the spec (`docs/spec/`), the Phase 7 plan and review on supervision, the Phase 11a report's "After the housekeeping", and the code of every crate. No specialist report existed before this one.

## 1. Executive summary

The architecture is sound. The crates split by concern, every dependency points towards the pure crates (`odc-protocol`, `odc-metrics`, `odc-render`), there is no cycle among the crates that ship, and the D-Bus contract is the only seam between the service and its clients. The service's threads meet only through one-slot mailboxes, a status lock with one writer per field, and a pulse; a slow USB write or sensor read can't delay a frame. The measured cost (Phase 11a's sign-off: 0.17 % of one core, 5.9 MiB) leaves no bottleneck to chase.

I found no Critical or High issue. I found three Medium ones and ten Low ones:

- **Fixed:** the rule that test code never ships was enforced only by the PKGBUILD's build list (ARC-01); the commit guard skipped its checks for three documents the tests read (ARC-02); the app's end-to-end scenarios ran against a fake service nobody compared with the contract (ARC-04); and five documents and one code comment described the system as it was before Phase 11a, or before zbus 6 (ARC-07 to ARC-10).
- **For the owner:** the D-Bus side is outside the watchdog, and the service's own D-Bus calls can wait forever (ARC-03); a lost bus ends the service through the crash path (ARC-05); and the entry-points table, the reference AGENTS.md rule 5 names for refusal tests, has stale rows (ARC-06).
- **Left as notes:** a missed `READY=1` leaves no journal line (ARC-11), the service's sensor port repeats the readings port (ARC-12), and each shipped program writes its own journal lines (ARC-13).

Seven commits of changes, each through the guard, and this report's. Every password-free check passes as at the baseline, with two tests more (753), and the package still builds, installs and uninstalls with them.

**(Sub-phase 9, 2026-12-04)** The owner answered Q1 and Q2 as recommended (plan D14), and both are built. The service's own D-Bus calls end at 5 s, so a polkit that doesn't answer gets the call refused with `NotAuthorized` and a warning; the D-Bus side's check each second is its progress for the watchdog, so a D-Bus side that stops ends in a restart (ARC-03). A lost bus ends the service with an error line and exit status 1, which systemd restarts as before, with no panic and no core dump (ARC-05). A test of a frame watcher that raced its first `Readings` failed once in a workspace run and is fixed (ARC-14). Four commits, each through the guard, and this addition's; 794 workspace tests pass (791 before), with the new lost-bus program beside them.

## 2. Review scope

- **Decomposition and dependencies:** each crate's job against AGENTS.md's layout and the PRD's Technical Approach; the dependency graph from `cargo metadata` and `cargo tree`; what the five shipped programs link; the dev-only crates.
- **Boundaries:** pure code against code that does I/O; `odc-protocol` against `odc-device`; the D-Bus contract as the one seam; the three helpers' boundaries.
- **The service at run time:** its threads, who owns which state, what happens when a thread blocks or fails, start-up and shut-down, the settings file, the journal.
- **The app:** the pure view model against the GTK code, its D-Bus client, the theme it follows, the live tiles' cost.
- **The test architecture:** the four layers, the fakes, the end-to-end probes, the guard, CI.
- **Coherence:** the PRD's Technical Approach, the spec, AGENTS.md, the README and the overview review's entry-points table, against the code.
- **Bottlenecks**, against the product's needs.

Out of scope, and left to the specialists after me: security hardening (Sub-phase 3), idiom and lints (4), the PKGBUILD, units and Arch practice (5), code structure within modules (6), the app's look (7). Where a finding touches their area, it says so.

The leads of Phase 11a's "After the housekeeping" were read first. None is proposed again: no new evidence came up for gating the fakes behind features, the app's readings-only fast path, typed errors, moving the `--dev` interface out of the service, or splitting the large files.

## 3. Current implementation assessment

### Decomposition and dependencies

Twenty-one workspace members: eleven crates make the five shipped programs, and ten are dev-only. The internal graph (`cargo metadata`, normal dependencies):

| Crate | Depends on (workspace) | Ships in |
|---|---|---|
| `odc-protocol` | none | all but `odc-boot` and `odc-gpu-rank` |
| `odc-metrics` | none | the service, the app, the GPU helper |
| `odc-device` | protocol | the service |
| `odc-sensors` | metrics | the service, the GPU helper |
| `odc-render` | protocol, metrics | the service, the app |
| `odc-ipc` | protocol | the service, the app, the sound helper |
| `odc-boot` | none (`std` only) | `opendeepcool-boot`; the app reads its names |
| `odc-gpu-rank` | sensors | `odc-gpu-rank` |
| `odc-audio` | ipc | `opendeepcool-audio` |
| `odc-service` | device, ipc, protocol, render, sensors | `opendeepcoold` |
| `odc-app` | boot, ipc, metrics, protocol, render | `opendeepcool` |

- The direction is right: the pure crates depend on nothing of the workspace, and each format has one owner that its writer depends on (the GPU ranking is `odc-sensors`', which the helper writes; the contract is `odc-ipc`'s, which every client links).
- No cycle among normal dependencies. `odc-testkit` closes cycles through dev-dependencies (protocol, device and sensors are its dependencies and dev-depend on it). Cargo allows that: dev-dependencies are built for tests alone and aren't propagated ([Cargo Book](#12-official-documentation-and-technical-references)). No unit test inside a `src/` uses the testkit, so no type appears twice.
- Two packages are locked at two versions, both decided by the owner: `syn` 2 and 3 (Phase 7), and `zbus` 5 for `atspi` in `odc-ui-e2e` beside zbus 6 everywhere else (Phase 10).
- `cargo tree -e normal` per shipped crate confirms that no dev-only crate is linked into a shipped program. Before this review, nothing tested it (ARC-01).
- The oracle shares no code with the program by design (P3-01, OV-07); its own test checks that.

### Boundaries

- **Pure code is pure.** `odc-protocol`, `odc-metrics`, `odc-render` and `odc-ipc` use no file, clock, thread or process; the app's `model`, `live`, `theme`, `theme_choice` and `boot` modules take no GTK, no D-Bus and no clock. Their I/O sides (`ui/`, `client`, `startup`) are separate files.
- **Protocol against device.** Only `odc-protocol` can build a `Report` (`compile_fail` tests), and `odc-device`'s `Transport` takes nothing else, so rule 9 holds by construction. The service drives the concrete `Lp360<C>` rather than the `DisplayPort` trait, because it also needs `reset_connection` and `state_changed`; the fakes sit at the `Connector` level, which is where they're needed.
- **Sensors.** One registry binds one source per metric from built-in rules (PRD, Sensor architecture). The service's `Sensors` port wraps the registry with the GPU choice and the bindings (ARC-12).
- **The D-Bus contract is the one seam.** The app reads nothing of the service's state directory (0700 for the service's account); the sound's pipe travels as a file descriptor through `AttachAudio()`; the Start at boot switch talks to systemd and `pkexec`, not to the service. The only other channels are for tests: the dev recording and the start's journal line, whose writer and reader are in one module (`odc-service`'s `status.rs`).
- **The helpers.** `odc-gpu-rank` runs only while no ranking exists (`ConditionPathExists=!`), writes one file atomically and exits, and holds the workspace's only `unsafe`. `odc-boot` is `std` only and takes exactly `on` or `off`. `odc-audio` is a user unit that follows events, hands the service a pipe and never analyses the sound.

### The service at run time

- **Threads:** `engine` (the 100 ms tick on absolute deadlines), `device` (writes the newest frame), `sensors` (a snapshot each second and on request), `dbus` (zbus 6 driven by `zbus::block_on`, every D-Bus task on it), `dbus-timer` (a pulse each second), and one `audio` reader per attached pipe. The Phase 11a baseline measured them at 0.072, 0.037, 0.033 and 0.030 % of one core (sensors, device, engine, dbus).
- **Who owns what:** once the service has started, the D-Bus side alone writes the saved settings and the watchers (before that, only the start clears a GPU choice that's gone); the engine owns the drawing state and the settings in force, adopted from the `Apply` mailbox; the device thread owns the cooler; the sensor thread owns the registry. `Status` is one lock whose fields each have one writer (the link and the release: device; the availability, the snapshot and the override: engine; the bindings: sensors; the GPUs: set at start). The GPU list is copied twice at start (status and sensors), both read-only afterwards. No state is owned twice.
- **Failure:** a panic in any thread aborts the process (`panic = "abort"`, and a hook that logs at priority 2); systemd restarts it with back-off and no limit. The engine sends `WATCHDOG=1` each second while the device and sensor threads progressed within 10 s; `WatchdogSec=15` (`runtime.rs:33`, `:185`, `:274`; `packaging/systemd/opendeepcool.service:16`). systemd documents the watchdog as active once start-up completes, and kills with `SIGABRT` when a ping is late ([systemd.service](#12-official-documentation-and-technical-references)); its advice to ping at half the interval is met. The D-Bus side isn't watched (ARC-03). The cooler reconnects by itself: each `show` looks for it again while it's away.
- **Start-up:** the signal handlers first, the settings, the GPUs and their ranking, the first snapshot, the threads, then the D-Bus side, and `READY=1` once the bus name is owned. **Shut-down:** `STOPPING=1`, the D-Bus side first so no call arrives meanwhile, then the threads, then the dev recording's flush, exit 0 (a clean stop, which `Restart=on-failure` doesn't restart).
- **Settings:** one TOML file, written after start-up by the D-Bus side alone, atomically (a new file, synced, renamed, the folder synced); unknown fields kept.
- **Journal:** stderr lines with `sd-daemon` priority prefixes, no logging crate.

### The app

- One `Client` on GLib's main loop: zbus 6 runs the app's connections on its runtime's helper thread, and the app awaits replies and signals with `glib::spawn_future_local`, touching widgets only from the main thread, as GTK requires ([gtk4-rs](#12-official-documentation-and-technical-references)). Until this review, its module comment described zbus 5's threads (ARC-10).
- The view model is a pure function of what the app knows; the window renders its result.
- The theme is followed through `GFileMonitor`s on Omarchy's `current/` and `current/theme/`, with 150 ms of quiet before a reload.
- The live tiles step on the widget's frame clock (`add_tick_callback`), which GTK calls only while the window is repainted ([GTK](#12-official-documentation-and-technical-references)), so a hidden window costs nothing. Their cost, measured again here: 6.30 % of one core steady and 12.30 % busy, against ceilings of 100 % (Phase 11a: 6.30 and 12.80). The owner accepted it, and the fast path for it was left out on purpose.

### The test architecture

Four layers, as the PRD's Testing Strategy describes: unit and property tests against the oracle's frames; local differential tests against DeepCreative's captures; integration tests on fakes (fake trees, a fake cooler, a fake clock, private `dbus-daemon`s, a fake polkit, a fake service, a fake systemd); and `odc-e2e`, which probes the PC and runs real where a device is present. CI runs layers 1 and 3, the app's weston tests and its AT-SPI run against the fakes; layers 2 and 4 need the captures and the hardware, so they're local. Three gaps: what ships was untested (ARC-01), the guard's triggers lagged behind what the tests read (ARC-02), and the app's fake service was unchecked against the contract (ARC-04).

### Bottlenecks

None at the architecture level. The service's whole cost is under 0.2 % of one core. Two small costs, kept as notes: the `dbus` thread wakes ten times a second for each frame even with no frame watcher (part of its 0.030 %), and the app reads the PCI ID list (about 43,000 lines) on its main thread when it first gets the state, and again only when the GPUs change.

## 4. Identified issues and weaknesses

1. Nothing tested that the shipped programs link only the product's crates (ARC-01).
2. The guard's list of paths whose change runs the checks missed three documents the tests read (ARC-02).
3. The D-Bus side can hang without a restart: it isn't in the watchdog, and its calls to polkit and the bus have no time limit (ARC-03).
4. The app's layer 4 rested on a fake service that no test compared with the contract (ARC-04).
5. A lost bus connection is handled as a crash (ARC-05).
6. Rule 5's reference table of entry points has stale rows (ARC-06).
7. Documents and comments that predate Phase 11a or zbus 6 (ARC-07 to ARC-10).
8. Smaller points: an unlogged `READY=1` failure (ARC-11), a repeated port (ARC-12), three journal writers (ARC-13).

## 5. Findings by severity

### Critical

None.

### High

None.

### Medium

#### ARC-01: Only the PKGBUILD's build list kept test code out of the shipped programs

- **Evidence:** the package builds `-p odc-app -p odc-service -p odc-audio -p odc-gpu-rank -p odc-boot` (`packaging/arch/PKGBUILD`, `build()`), and `crates/odc-service/tests/packaging/pkgbuild.rs:26` checks that list. Nothing checked what those five crates link: a normal dependency of any of them on `odc-testkit`, `odc-manifest`, `odc-e2e`, `odc-ui-e2e`, `odc-pkg-test` or a tool would have built and shipped test code, and every test would have passed. AGENTS.md said the testkit was "only ever a dev-dependency", but `odc-e2e` and `odc-dev` depend on it normally (`cargo metadata`).
- **Effect:** the rule that dev-only code never reaches a user's PC rested on review alone.
- **Recommendation:** a packaging test that follows every workspace dependency of the shipped crates and requires exactly the product's eleven.
- **Done:** fixed in `406ed67`. The test (`pkgbuild.rs:88`, with `workspace_manifests` at `main.rs:274`) reads the workspace's members and follows `[dependencies]` and `[build-dependencies]`, per target too, and inherited workspace paths. A planted `odc-manifest` dependency of `odc-boot` made it fail, naming the crate; the plant was undone before the commit. AGENTS.md's layout and the testkit's description now say "never in a shipped program", and mark `odc-manifest` dev-only.

#### ARC-02: The guard skipped its checks for three documents the tests read

- **Evidence:** at `113ad8f`, `tools/guard/src/checks.rs:164` ran the Rust checks for `crates/`, `tools/`, `packaging/`, the frames, the design, the hooks, CI, `Cargo.*` and `docs/spec/dbus.md`, the paths the tests read when solution review P5-08 set the rule ("the tests read `docs/spec/frames/` and `docs/spec/dbus.md` … so those trigger the Rust checks as well"). Since then the tests have come to read three more: the oracle compiles the Dancer's pictures from `docs/spec/music.md` (`tools/oracle/src/dancer.rs:12`), `odc-testkit` checks every row of `docs/spec/parity-checklist.md` (`crates/odc-testkit/tests/parity_checklist.rs:16`), and two packaging tests compare `README.md` with `FILES.md` and the install message (`crates/odc-service/tests/packaging/files_md.rs:10`, `:47`). The guard's own test required that `README.md` trigger nothing (`checks.rs:272` at `113ad8f`). In the history, 52 commits touched one of these files and no trigger path.
- **Effect:** a commit that changed one of them could break `cargo test --workspace` and still pass the guard, which AGENTS.md rule 4 relies on ("Never commit failing tests"); CI or the next code commit would find it.
- **Recommendation:** apply P5-08's rule to the three: what the tests read triggers them.
- **Done:** fixed in `140e94d`. The three trigger the checks (exact names, like `dbus.md`); the guard's test asserts it, and asserts that other documents (`AGENTS.md`, the plans, `display.md`) still don't. AGENTS.md, the PRD's Testing Strategy and the README say so. A cost the owner should know: a README-only commit now runs the checks too (about two and a half minutes). One gap stays: the checklist test also checks that each spec file a `replaced:` row links to exists, so renaming another spec file could still fail it without the guard noticing; that's rare, and widening the list to all of `docs/spec/` would slow every spec edit.

#### ARC-03: The D-Bus side can hang without a restart

- **Evidence:**
  - The watchdog is fed while the device and sensor threads progress (`crates/odc-service/src/runtime.rs:185`), and the engine feeds it (`:274`). Nothing records the D-Bus side's progress.
  - Every D-Bus task runs on the one `dbus` thread (`dbus.rs:1163`, inside `zbus::block_on`; zbus 6 keeps "one runtime per thread that runs `block_on`, driven by that thread", its `src/runtime/mod.rs`). Its once-a-second loop awaits polkit for the attached sound helper and for every watcher (`dbus.rs:1332`, `:1333`), and each method awaits polkit first (`dbus.rs:165`).
  - The service's connection is built without a method timeout (`dbus.rs:1237`), and zbus 6.2.0 sets none by default (`method_timeout: None`, its `src/connection/builder.rs:709`; the builder's `method_timeout` exists for this, Context7 and the crate's source, read 2026-11-25).
  - The documents disagree on the watchdog's scope: OV-03's outcome says "a watchdog fed only while every thread progresses" (`project-overview.review.md:287`); P7-01's outcome, the same day, says "the device and sensor threads" (`phase-7-service-settings-load-mode.review.md:183`), which is what was built; the PRD says it restarts the service "when the tick or a worker thread stops making progress" (`opendeepcool-lp360.prd.md:215`).
- **Effect:** if polkit accepted a call and never answered, or the D-Bus side blocked for any other reason, the cooler would keep drawing while the settings app and the sound helper wait forever: no `StateChanged`, no attach, no restart. The app's calls have no timeout either, so its reconnect waits too. How likely a silent polkit is, is **unverified**; the gap is between "a hang must end in a restart" (the PRD's Decisions Log, Service threads and supervision, `opendeepcool-lp360.prd.md:677`) and what the watchdog sees.
- **Recommendation:** a question for the owner (below), because it changes when the service restarts. My recommendation: give the service's own connection a method timeout, so a polkit check that never answers becomes a refusal with a journal line, and count the D-Bus side's once-a-second check as progress in `Progress::healthy`, so a D-Bus side that stops ends in a restart like the other threads. Then make the PRD's wording match.
- **Done:** question for the owner (Q1).
- **Done (Sub-phase 9, 2026-12-04):** fixed in `a3b489a` and `135f579`, as the owner answered on 2026-12-04 ("all as recommended", plan D14, Q1).
  - **The time limit** (`a3b489a`): the service's connection has zbus's `method_timeout` of `CALL_LIMIT`, 5 s (`dbus.rs`, `set_up`). It covers every D-Bus call the service makes, since each goes through `Connection::call_method`, which applies it: polkit's `CheckAuthorization`, the bus's `GetConnectionCredentials`, `NameHasOwner` and `GetNameOwner`, and at start `AddMatch` and `RequestName`. The service calls no method of logind's: it only receives `PrepareForSleep` and asks the bus who owns logind's name, which the limit covers. A timed-out call fails with `zbus::Error::InputOutput` of kind `TimedOut`; `PolkitAuthorizer` names it ("polkit didn't answer within 5 s"), and `Shared::check` refuses the call with `NotAuthorized`, as the contract refuses any call, now written in `docs/spec/dbus.md` (Who may call, Errors). Every refused call's journal line is written in one function, `Shared::refusal`, a failed check's included, at warning, since then polkit is at fault, not the caller; the security specialist's limit on refusal lines (Q5) goes there.
  - **Why 5 s:** polkit answers in milliseconds (a whole `pkcheck` run took 4.9 to 6.6 ms here), and 5 s is half the watchdog's 10 s progress window, which a compile-time assertion keeps, so a check each second that waits the whole limit still shows progress well within the window. D-Bus libraries' usual 25 s (sd-bus) would not fit in it. The price: a check that an administrator's own polkit rule makes longer than 5 s, up to polkit's own limits of 10 s for a helper and 15 s for a script, is refused.
  - **The watchdog** (`135f579`): `Progress` has a third part, the D-Bus side, and `healthy` needs all three within the window. The D-Bus side marks it when its loop starts, when each check each second begins, and when each polkit check in it ends (`Shared::recheck`): with an answer, an error or none within the limit. So a D-Bus side that waits for a silent polkit progresses at least every 5 s, however many watchers it checks in turn, and one that stops, in the loop or anywhere on its thread, is restarted within about 25 s (the 10 s window, then `WatchdogSec=15`). The PRD's service model and its Decisions Log row "Service threads and supervision" name the D-Bus side among the watched parts; OV-03's and P7-01's outcomes are history and stay.

### Low

#### ARC-04: The app's fake service wasn't checked against the contract

- **Evidence:** the service's introspection is compared with `docs/spec/dbus.md` (`crates/odc-service/tests/dbus/state.rs:71`), but the testkit's fake service, which the app's 30 AT-SPI scenarios run against, had no such test (`crates/odc-testkit/tests/fake_service.rs` at `113ad8f`).
- **Effect:** a fake that drifted from the contract would prove the app against an interface the service doesn't have; only `app_real`, which needs the dev interface, would notice, and only for what it drives.
- **Recommendation:** compare the fake's introspection with the document as the service's is.
- **Done:** fixed in `b4841f2` (`fake_service.rs:151`). The XML reader moved from the service's tests into `odc_testkit::contract`, so both checks use one parser. A planted renamed argument made the new test fail; the plant was undone.

#### ARC-05: A lost bus ends the service through the crash path

- **Evidence:** when the D-Bus connection ends while the service isn't stopping, `serve` panics (`dbus.rs:1227`); the panic hook logs at priority 2 and aborts (`runtime.rs:602`), so the system keeps a core dump of the service, as for a bug (the PRD's System Footprint counts such dumps among what outlasts an uninstall). `Restart=on-failure` restarts an exit with a failure status the same way as a signal ([systemd.service, Restart=](#12-official-documentation-and-technical-references)).
- **Effect:** an outside event looks like a crash in the journal and in `coredumpctl`; the dump holds the service's memory, in a Music mode its latest sound window among it. A bus that goes away while the system runs is rare (**unverified** how often on Arch).
- **Recommendation:** a question for the owner, since the owner chose that a panic ends the process: end with an error line and a failure exit instead, which restarts the same way, without a dump.
- **Done:** question for the owner (Q2).
- **Done (Sub-phase 9, 2026-12-04):** fixed in `20dcf9e`, as the owner answered (plan D14, Q2): when the connection ends while the service isn't stopping, `dbus::lost` flushes the dev copy's recording, writes "the bus connection ended: the service ends with a failure, so that systemd starts it again" at priority 3, and exits with status 1, `ExitCode::FAILURE`, from the D-Bus side's thread, since the main thread waits for a signal that won't come. `Restart=on-failure` restarts an unclean exit code as it restarted the abort. Panics stay for bugs, and core dumps stay on. Nothing else needs saving: the settings are stored at each change. The standard library recommends returning from `main` when destructors must run; none must here, and its `exit` lets one thread exit at a time.

#### ARC-06: Rule 5's table of entry points has stale rows

- **Evidence:** AGENTS.md rule 5 names "Entry points after the cross-check" (`project-overview.review.md`) as the reference for refusal tests. Its "Package scripts and pacman hooks" row (line 352) still lists the dev manifest's removal at `post_install` and the reach into each user's session through `loginctl`, both superseded on 2026-11-10 (`packaging/arch/opendeepcool.install` does neither); the "Dev scripts" row (line 355) names the shell scripts that `odc-dev` replaced (a note below says so); the settings app's row (line 353) lists five flags and not `--report`, a user's own entry point (`crates/odc-app/src/flags.rs`); the settings file's row (line 348) still mentions device paths, which left with the fan inputs.
- **Effect:** the specialists and agents who take refusal tests from it get an outdated list.
- **Recommendation:** a dated "Phase 12 update" under the table, as its "Phase 11a update" did, rather than rewriting the rows: that section says the table changes with the owner's OK. The security specialist (Sub-phase 3) is the natural author.
- **Done:** question for the owner (Q3); not edited.

#### ARC-07: The Music modes were 13–23 in the contract, AGENTS.md and the README

- **Evidence:** `docs/spec/dbus.md:117` said `Levels` goes out "while a Music mode, 13 to 23, is shown"; Task 13 wrote it, and Task 57 later added modes 24 to 26 (`git log -S`). The engine analyses the sound in every Music mode (`engine.rs`, `takes_sound`), and the D-Bus side sends what it posts, which the app's emoji tiles need to move. AGENTS.md:106 and README.md:229 gave the same old range.
- **Done:** fixed in `265f257`: 13–16 and 18–26, mode 17 being no mode (`music.md`).

#### ARC-08: The PRD's Technical Approach described choices the plans made long ago

- **Evidence:** it said the sensors read "the cooler's two speeds", which left on 2026-11-18; that the device would use `hidapi` or direct writes "(chosen in the plan)"; that "the plan decides" where the FFT runs; and that the crates' names were "finalised in the plans".
- **Done:** fixed in `26a77f9`, with the owner's dates kept.

#### ARC-09: The README said the app had three flags, all for the tests

- **Evidence:** README.md:239 against `crates/odc-app/src/flags.rs`: six flags, `--report` a user's own and five for the tests.
- **Done:** fixed in `436eb51`.

#### ARC-10: The app's client described zbus 5's threads

- **Evidence:** `crates/odc-app/src/client.rs:3` said zbus "runs a connection's I/O on two threads of its own", which is zbus 5.19's README; zbus 6's says a connection built outside `zbus::block_on` "is simply run by that backend's own helper thread" (6.1.0 and 6.2.0 READMEs; `src/runtime/mod.rs`). The design (await on GLib's main loop, touch widgets on the main thread) is right either way. The Phase 10 decisions log, D45, repeats the old words; it's history and stays.
- **Done:** fixed in `41ad70d`.

#### ARC-11: A failed `READY=1` leaves no journal line

- **Evidence:** `crates/odc-service/src/main.rs:112` ignores the result of `sd_notify("READY=1")`; the function already returns `Ok` without `$NOTIFY_SOCKET` (`runtime.rs:584`), so an error means systemd is there and didn't get it. sd_notify(3)'s own implementation without libsystemd reports a failed `READY=1` and exits with a failure. The service would instead run until systemd's start timeout kills it, and the journal would say "timed out" without the cause.
- **Recommendation:** at least an error line when `READY=1` can't be sent; whether to exit too is the owner's call, with ARC-05. Not done: no defect is proven, and a test would need to change `$NOTIFY_SOCKET`, which Rust 2024 makes `unsafe` and the workspace forbids; `sd_notify` would first need to take the socket as an argument.
- **Done:** deferred, a recommendation.
- **Done (Sub-phase 9, 2026-12-04):** the error line came with the Rust review's RST-02 (`a4204aa`), which gave `sd_notify` its socket as an argument. The exit the owner declined (plan D14, Q2): a failed `READY=1` keeps its error line, the service runs on, and systemd's start timeout still turns it into a failed start and a restart. Nothing changed here.

#### ARC-12: The service's sensor port repeats the readings port

- **Evidence:** `odc_sensors::Readings` declares `snapshot` and `restart_intervals` (`crates/odc-sensors/src/model.rs:12`, `:18`); the service's `Sensors` declares both again with `choose` and `bindings` (`crates/odc-service/src/runtime.rs:432` to `:434`), and its registry adapter forwards them.
- **Effect:** two definitions of one port; small, and each fake implements one trait only.
- **Recommendation:** `Sensors: Readings` with only what the service adds, if the clean-code review (Sub-phase 6) finds it worth the fakes' extra `impl`. Not done here.

#### ARC-13: Each shipped program writes its own journal lines

- **Evidence:** `odc-service`'s `log.rs` (`Priority`, `Journal`, `Stderr`), `odc-audio`'s own (`crates/odc-audio/src/lib.rs:118` to `:131`), and `odc-gpu-rank`'s `<N>` prefixes by hand (`crates/odc-gpu-rank/src/main.rs:90`, `:94`).
- **Effect:** three copies of about twenty lines. Sharing them would need a crate that all three could depend on, which is a new crate and the owner's call; it isn't worth one.
- **Done:** a note only.

#### ARC-14: A frame watcher's refusal test raced its first `Readings` (Sub-phase 9, 2026-12-04)

- **Evidence:** in a workspace run on 2026-12-04, `frames::a_frame_watcher_that_stops_passing_gets_the_whole_state_with_the_readings_again` failed at its "skipped" check (`crates/odc-service/tests/dbus/frames.rs:286` at `d719760`); the D-Bus program alone then passed 6 times of 6. A new frame watcher is sent the whole `Readings` at once (`WatchFrames()` sends a pulse, and the D-Bus side's loop answers it). The test opened its `StateChanged` stream only after `WatchFrames()`, so when that first signal reached the client after the stream existed, the stream kept it, and the check that a refused watcher gets nothing read it. A 200 ms delay planted in the D-Bus side's loop made the old test fail at that line every time.
- **Effect:** a failure with no defect behind it, which could stop a commit at the guard or a package build in its `check()`. The test is older than this phase (Phase 11a Task 13).
- **Done:** fixed in `8fb1f69`: the stream opens first, and the test reads that first `Readings` (it must come, whole) before polkit refuses the watcher. With the planted delay the new test passes.

## 6. Evidence

- **Dependency graph:** `cargo metadata --format-version 1 --offline` (edges in section 3); `cargo tree -p <crate> -e normal` for each shipped crate, counting the crate itself: the service links 69 packages, the GPU helper 23, the boot switch 1, the sound helper 35, the app 88, none of them a dev-only crate. `Cargo.lock`: 216 packages, two of them at two versions (`syn`, `zbus`).
- **Purity:** no `std::fs`, `std::env`, `std::time`, `std::thread`, `std::process` or `Instant` in `odc-render`, `odc-protocol`, `odc-metrics` or `odc-ipc`; no GTK, D-Bus or clock in the app's `model`, `live`, `theme`, `theme_choice` and `boot`.
- **`unsafe`:** only in `odc-gpu-rank`'s `bindings.rs` and `ffi.rs` (the other mentions are comments).
- **Threads:** names from `thread::Builder` in `service.rs`, `dbus.rs` and `audio.rs`; per-thread CPU from the Phase 11a report's baseline.
- **Lock order** (no deadlock found): the D-Bus side takes the settings lock, then the sound's; the engine takes the sound's override, attachment and ring locks in that order; the audio reader takes only its ring, and lets it go before it reports an end.
- **The new tests fail on the faults they're for:** `the_programs_that_ship_are_made_of_the_product_s_crates_alone` with a planted `odc-manifest` dependency of `odc-boot` (it listed `odc-manifest` among the linked crates); `its_interface_is_the_contract_s` with the fake's `SetMode` argument renamed (`[in number u]` against `[in mode u]`). Both plants were undone with the files' saved copies, and `git status` showed only the intended files.
- **The guard's gap:** at `113ad8f`, `runs_rust_checks("README.md")` was false by its own test, while two packaging tests read the README; 52 commits in the history touched `README.md`, `music.md` or the checklist and no trigger path.
- **(Sub-phase 9, 2026-12-04) Each new test failed on the fault it is for**, the fixed file saved, a plant of the old behaviour run, and the fixed file put back (`git status` showed only the intended files after each):
  - `a_polkit_that_never_answers_gets_the_call_refused_at_the_time_limit_and_holds_up_no_one`, with the connection's `method_timeout` planted out: "refused at the limit, not later" (no answer within the 2 s limit and 1 s more). With the limit but the old check-failure line, written outside the refusal function: the line "SetMode(2) from :1.2: the polkit check failed: polkit didn't answer within 2 s" instead of "… refused: …".
  - `the_watchdog_is_fed_only_while_every_watched_part_progresses`, with `healthy` planted back to the device and sensor threads alone: "the D-Bus side: stopped 10 s after the stall".
  - `each_check_each_second_that_polkit_never_answers_ends_at_the_limit_as_progress`, with the mark at the end of each check planted out: "progress when the first check ends at the limit".
  - `the_check_each_second_is_the_d_bus_side_s_progress_until_it_stops`, with every D-Bus mark planted out: "progress while it runs".
  - `a_lost_bus_ends_the_service_with_an_error_line_and_a_failure_exit`, with the old `panic!` planted back: the child ended by signal 6, SIGABRT, its standard error holding the two `<2>` lines of the panic, and the test failed. The child's core dump was off, so the abort left none.
  - ARC-14's test, the old version against a planted 200 ms delay in the D-Bus side's loop: the "skipped" failure of the workspace run; the new version passes against it.
- **(Sub-phase 9, 2026-12-04) Timings on the development PC**, for the tests' margins (owner, 2026-11-17): a whole `pkcheck` of the service's `use` action took 4.9 to 6.6 ms (5 runs); a call refused at a 2 s limit came 0.5 to 0.7 ms after it, and the other caller's two calls were answered in 3.6 to 4.3 ms (the D-Bus program run 4 times); the lost-bus child served within 3.2 ms and ended within 10 ms of its bus stopping, the poll's step (3 runs).

## 7. Proposed improvements and their justification

| Improvement | Why | Status |
|---|---|---|
| Test the shipped programs' dependency closure | The brief's own invariant (dev-only crates out of what ships) had no check; Cargo keeps dev-dependencies out, but a normal dependency would slip in silently | Done, `406ed67` |
| Run the guard's checks for every document the tests read | P5-08's rule; rule 4's "never commit failing tests" | Done, `140e94d` |
| Check the fake service against the contract | Layer 4 of the app runs on it; a fake must match what it fakes | Done, `b4841f2` |
| Correct the stale documents and comments | Documents that misdescribe the architecture mislead the next change | Done, `265f257`, `26a77f9`, `436eb51`, `41ad70d` |
| Bound the service's own D-Bus calls, and watch the D-Bus side | "A hang must end in a restart" (PRD Decisions Log) | Question Q1; done (Sub-phase 9, 2026-12-04), `a3b489a` and `135f579` |
| End on a lost bus with an error, not a panic | An outside event isn't a bug; no core dump | Question Q2; done (Sub-phase 9, 2026-12-04), `20dcf9e` |
| A dated update of the entry-points table | Rule 5's reference should list today's entry points | Question Q3; the security specialist's, last in Sub-phase 9 |
| Log a failed `READY=1` | sd_notify(3)'s reference reports it | Recommendation (ARC-11); done by RST-02 (`a4204aa`), no exit (the owner, plan D14) |
| A test that can't race its first `Readings` (Sub-phase 9, 2026-12-04) | A failure with no defect behind it stops a commit or a package build | Done, `8fb1f69` (ARC-14) |
| `Sensors: Readings` | One definition of one port | For Sub-phase 6 (ARC-12) |

## 8. Changes actually implemented

1. **A packaging test of what ships** (`406ed67`): `crates/odc-service/tests/packaging/pkgbuild.rs` and `main.rs`; AGENTS.md's layout (the testkit "never in a shipped program", `odc-manifest` dev-only, the test named); the testkit's package description.
2. **The fake service against the contract** (`b4841f2`): `crates/odc-testkit/src/contract.rs` (new: the document, an introspection, the members), `lib.rs`; the new test in `crates/odc-testkit/tests/fake_service.rs`; the service's D-Bus tests use the shared reader (`crates/odc-service/tests/dbus/main.rs`).
3. **The guard's triggers** (`140e94d`): `tools/guard/src/checks.rs` (the three documents, the test), `main.rs` (its usage and message); AGENTS.md (Commands), the PRD (Testing Strategy, When they run), the README (Development).
4. **The Music modes' range** (`265f257`): `docs/spec/dbus.md` (`Levels`), AGENTS.md (Verified facts), the README.
5. **The PRD's Technical Approach** (`26a77f9`).
6. **The README's app flags** (`436eb51`).
7. **The app's client comment** (`41ad70d`).

No product behaviour changed: no frame, D-Bus name, method, error or state key, settings key, polkit action, installed path or pixel. The only change in how a tool behaves is the guard running its checks for three more documents.

**(Sub-phase 9, 2026-12-04)**, the owner's answers to Q1 and Q2 (plan D14) and one test fix:

8. **A test that can't race its first `Readings`** (`8fb1f69`, ARC-14): `crates/odc-service/tests/dbus/frames.rs`.
9. **The time limit on the service's own D-Bus calls** (`a3b489a`, ARC-03):
   - `crates/odc-service/src/dbus.rs`: `CALL_LIMIT` (5 s, its reasons in its comment), `Parts::call_limit`, the connection's `method_timeout`, and `Shared::refusal`, which writes every refused call's line (`refused` at notice, a failed check at warning); `service.rs` passes `CALL_LIMIT`.
   - `crates/odc-service/src/polkit.rs`: `PolkitAuthorizer` keeps the connection's limit and names a check that got no answer within it.
   - `docs/spec/dbus.md` (Who may call, and `NotAuthorized` in Errors) and `odc-ipc`'s documentation of `NotAuthorized`: a check polkit doesn't answer within 5 s is a refusal.
   - Tests: `HeldAuthority`, polkit served at its own name on the test's bus, which holds the checks of the callers it is told to; `Asks::Bus` and `Harness::start_with`, a D-Bus side that asks it over the bus within a limit; `tests/dbus/time_limit.rs`.
   - The visible change: such a call is refused at 5 s with `NotAuthorized` and a warning, where it waited for good. `NotAuthorized` is the contract's own refusal, so no client changes.
10. **The watchdog watches the D-Bus side** (`135f579`, ARC-03):
    - `crates/odc-service/src/runtime.rs`: `Progress::dbus`, `Progress::dbus_at`, and `healthy` with three parts; `PROGRESS_WINDOW` public, for the assertion that the limit is at most half of it.
    - `dbus.rs`: `Parts::progress`, the marks in `tell_watchers` and `Shared::recheck`; `service.rs` passes the service's `Progress`.
    - The PRD: the service model and the Decisions Log row "Service threads and supervision".
    - Tests: `tests/runtime.rs` (each watched part stalling in turn), `tests/dbus/watchdog.rs`, a second test in `time_limit.rs`, `Harness::progress_after` and `soon_within`.
11. **A lost bus ends the service with an error line and a failure exit** (`20dcf9e`, ARC-05):
    - `dbus.rs`: `lost`, in place of the `panic!`; a comment in `main.rs` where the main thread waits.
    - The PRD's service model and the same Decisions Log row.
    - `crates/odc-service/tests/lost_bus.rs`, a program of its own without libtest's harness (`[[test]] harness = false` in the crate's manifest), as the panic test is.

No frame, D-Bus name, method, error name or state key, settings key, polkit action, installed path or pixel changed. Two behaviours changed, both the owner's (D14): the refusal at 5 s, and a lost bus's exit status 1 in place of an abort. The watchdog's window (10 s) and `WatchdogSec=15` are unchanged.

## 9. Tests and validation results

All on this PC, one at a time. The guard ran fmt, clippy, the whole test suite and the udev rules check for each commit that touched code, the guard or a document the tests read; the PRD's commit ran none, as intended.

| Check | Result |
|---|---|
| `cargo test --workspace`, final tree (`41ad70d`) | Passed: 753 passed, 0 failed, 6 ignored, 116 suites (baseline 751: two new tests) |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed, no warning (by hand before the first three commits, and by the guard at every commit it checked) |
| `cargo fmt --all --check` | Passed |
| `cargo build --workspace` | Passed |
| `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules` | Passed, 2 of 2, through the guard at each code commit |
| `cargo run --locked -p odc-guard -- history` | Passed: 403 commits checked, 0 binary files in the tree (at `41ad70d`; 399 right after `140e94d`) |
| `cargo deny check` | Passed: advisories, bans, licenses and sources ok; the baseline's three `advisory-not-detected` warnings (a lead for Sub-phase 3) |
| `cargo test -p odc-app --features weston-tests` | Passed: 181 passed, 1 ignored, 21 suites (as at the baseline) |
| `cargo run -p odc-e2e -- --only app --require weston` | 30 of 31 passed, weston real. `app_real` failed as at the baseline: the packaged service runs without `--dev` (deferred to Sub-phase 10). Tile cost 6.30 % steady, 12.30 % busy, 0.00 % still |
| `cargo run -p odc-e2e -- --only package --require container`, on `41ad70d` with a clean tree | Passed, 26 of 26, container real, 610 s, as at the baseline: built the AUR way and the GitHub way with `check()`, which runs both new tests; the AUR builds alike byte for byte; installed and uninstalled both ways; the upgrade; the signed tags; the root as before. My changes touch no `packaging/` file, so the brief didn't require it; it ran because the new tests run inside `check()` |
| The two new tests against planted faults | Both failed as they should, then passed with the plants undone (section 6) |

**Not run, and why:** layer 2 (no change to `odc-protocol`'s encoding or to what `odc-render` draws); `--only gpu-rank` and `--only sensors` (no change to those crates); `odc-bindings --check` (no change to its inputs).

**Deferred to Sub-phase 10:** none of my changes needs a real-cooler check: no service, device, drawing or sound code changed, only tests and documents. `app_real` and the full run stay deferred as for every specialist (plan D1).

**(Sub-phase 9, 2026-12-04)** All on this PC, one at a time; the starting count was 791 passed, 0 failed, 6 ignored, 119 suites (the tracking file, on `ec7a8cc`).

| Check | Result |
|---|---|
| `cargo test -p odc-service` on `d719760`, before any change | Passed; the D-Bus program 49 tests in 7.1 s |
| `cargo test --workspace` with the time limit, before ARC-14's fix | Stopped at the D-Bus program: 1 failed, ARC-14's race; 602 passed in the programs before it |
| `cargo test --workspace --no-fail-fast` before `a3b489a` | 792 passed, 0 failed, 6 ignored, 119 suites |
| The same before `135f579` | 794 passed, 0 failed, 6 ignored, 119 suites |
| The same before `20dcf9e` | 794 passed, 0 failed, 6 ignored, 119 suites; the four programs without libtest's harness (the panic tests of the service and of the two helpers, and the new lost-bus test) each printed ok |
| The guard, at each of the four commits | Passed: fmt, clippy with every feature, the workspace tests, the udev rules (2 of 2) |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed before each commit |
| `cargo fmt --all --check` | Passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, with and without `--document-private-items` | Passed before each code commit |
| `cargo deny check` (`20dcf9e` adds a test target to the service's manifest) | advisories ok, bans ok, licenses ok, sources ok |
| The D-Bus program alone | 6 runs of 50 tests, all passed, after ARC-14's failure; at the end 52 tests in about 10 s, two runs |
| `coredumpctl list` | 73 entries before the first test and after every run, the planted panic's and the package test's included, the newest from 2026-12-02: no test left a core dump |
| `cargo run -p odc-e2e -- --only package --require container`, on `20dcf9e` with a clean tree | Passed, 27 of 27, container real, about 11 minutes. It built the package the AUR way and the GitHub way with `check()`, which runs the new tests (205.6 s and 199.6 s), the AUR way's builds alike byte for byte; installed and uninstalled both ways; the upgrade; the signed tags; the root as before. No `packaging/` file changed, so the brief didn't require it; it ran because the new tests run inside `check()` on users' PCs |
| Each new test against its planted fault | Each failed, then passed with the plant undone (section 6) |

**Not run, and why:** layer 2 (no change to `odc-protocol`'s encoding or to what `odc-render` draws); `--only gpu-rank` and `--only sensors` (no change to those crates); `odc-bindings --check` (no change to its inputs); the app's weston tests and `--only app` (no change to the app or its driver; `odc-ipc` changed one documentation comment).

**Deferred to Sub-phase 10** (the owner's password, plan D1):
- the service's start check, and `--only service` (`odc-service` and `odc-ipc` changed): the real system bus and polkit within the 5 s limit, and the real D-Bus side feeding the real watchdog;
- `--only music`: the D-Bus side's check each second of the attached sound helper now marks its progress;
- `app_real` and the full run against the real service.

No device or drawing code changed, so `--only device` and `--only display` need no rerun for these changes.

## 10. Remaining concerns and recommendations

- ARC-03, ARC-05 and ARC-06 wait for the owner (below).
- ARC-11: log a failed `READY=1`, with ARC-05's answer deciding whether the service also exits.
- ARC-12 and ARC-13: for the clean-code review to weigh; I'd leave ARC-13 as it is.
- For the security specialist (Sub-phase 3): ARC-06's table; ARC-03's unbounded polkit wait, which is also an availability question; ARC-05's core dump, which holds the latest sound window.
- For the code reviewer (Sub-phase 8): the new packaging test treats a path dependency outside the workspace as an error (`panic!` naming it); that's on purpose, since the workspace has none.

### Questions for the owner

1. **The D-Bus side and the watchdog (ARC-03).** Today a hung D-Bus side leaves the cooler drawing and the app and the sound helper waiting, with no restart; the watchdog sees only the device and sensor threads (P7-01), while OV-03's outcome says "every thread". Should (a) the service's own D-Bus calls get a time limit, so a silent polkit becomes a refused call with a journal line, and (b) the D-Bus side's once-a-second check count as progress for the watchdog? **Recommendation:** yes to both, then the PRD's Service model says "the engine, the cooler's writer, the sensor reader and the D-Bus side".
2. **A lost bus (ARC-05).** Should the service end with an error line and a failure exit when its bus connection ends, instead of a panic and a core dump? It restarts the same way. **Recommendation:** yes; keep panics for bugs.
3. **The entry-points table (ARC-06).** May the security specialist add a dated "Phase 12 update" under "Entry points after the cross-check" for its stale rows (the package scripts, the dev scripts, the app's `--report`, the settings file's device paths), the way its Phase 11a update did? **Recommendation:** yes.

Implemented, but the owner may prefer otherwise: since `140e94d`, a commit that touches only the README runs the guard's checks (about two and a half minutes), because two packaging tests read it. If README commits should stay fast, the README can leave the list again, and its two tests then run only with code.

### The questions now answered (Sub-phase 9, 2026-12-04)

The owner answered all three on 2026-12-04, "all as recommended" (plan D14):

1. **Q1 (ARC-03):** yes to both. Built in `a3b489a` (the time limit) and `135f579` (the watchdog), and the PRD's service model names the D-Bus side among the watched parts.
2. **Q2 (ARC-05, ARC-11):** yes for a lost bus, built in `20dcf9e`; panics stay for bugs, and core dumps stay on. For a failed `READY=1`, no change: its error line (RST-02), and the service runs on.
3. **Q3 (ARC-06):** yes, the security review's draft brought up to the end of the phase. That is the security specialist's, last in Sub-phase 9; it isn't changed here.

The Note on README commits: they keep running the guard's checks.

### What remains (Sub-phase 9, 2026-12-04)

- **The watchers are still checked one after another.** With a polkit that answers no one, a round of n watchers takes n × 5 s, and no `StateChanged` and no readings go out meanwhile. The time limit bounds it now, and it happens only while polkit answers nobody. Concurrent checks would bound a round by one limit; that wasn't asked for, so it is a note for Phase 13 if wanted.
- **A UI observation, no change proposed.** The settings app shows its own words for `NotAuthorized` ("This session may not change settings."), so a polkit that doesn't answer within 5 s reads as a refused session. The error's text says why, but the app doesn't show it, and the contract makes this a refusal on purpose (D14).
- **For the security specialist, last in Sub-phase 9:**
  - Q5's limit on refusal lines belongs in `Shared::refusal` (`dbus.rs`), which now writes every refused call's line, a check that got no answer included, at warning.
  - Q3's update: the entry-points draft's "Calls whose polkit checks never answer keep only themselves waiting (SEC-14)" becomes a refusal at 5 s with `NotAuthorized` and a warning (D14); and a lost bus now ends the service with exit status 1 and an error line, not an abort.
- **For the Arch Linux specialist:** the package's `check()` now runs three more D-Bus tests, of 3 to 7 s each in parallel with the rest, and the lost-bus program.
- **Unverified:** how often the system bus goes away while Arch runs. Whether dbus-broker ever ends a pending call by itself no longer matters: the limit ends it.

### Scope overlap

- `tools/guard/` and the testkit are part of the test architecture, which this review covers.
- The README's development section and AGENTS.md's layout and commands are documents that describe the architecture; they were corrected where they disagreed with the code, without changing a rule's meaning.
- Nothing of security, the packaging files, the app's look or the Rust idiom was changed.

## 11. Git commit information

| Commit | Subject |
|---|---|
| `406ed67` | test: Phase 12 architecture, the programs the package ships are made of the product's crates alone |
| `b4841f2` | test: Phase 12 architecture, the settings app's fake service is checked against the D-Bus contract |
| `140e94d` | fix: Phase 12 architecture, the guard runs the checks for every document the tests read |
| `265f257` | docs: Phase 12 architecture, the Music modes are 13-16 and 18-26 wherever a range is given |
| `26a77f9` | docs: Phase 12 architecture, the PRD's Technical Approach says what was built |
| `436eb51` | docs: Phase 12 architecture, the README names the settings app's flags as they are |
| `41ad70d` | docs: Phase 12 architecture, the app's client says how zbus 6 runs its connection |
| This report's own commit (a commit can't name its own hash; the tracking file lists it) | docs: Phase 12 architecture review, the report of Sub-phase 2 |
| `8fb1f69` (Sub-phase 9, 2026-12-04) | test: Phase 12 architecture, a frame watcher's refusal test no longer races its first Readings |
| `a3b489a` (Sub-phase 9) | fix: Phase 12 architecture, a polkit check with no answer within 5 s refuses the call instead of waiting for good |
| `135f579` (Sub-phase 9) | fix: Phase 12 architecture, the watchdog restarts the service when its D-Bus side stops |
| `20dcf9e` (Sub-phase 9) | fix: Phase 12 architecture, a lost bus ends the service with an error line and a failure exit, not a panic |
| This addition's own commit (Sub-phase 9) | docs: Phase 12 architecture review, the Sub-phase 9 follow-up for Q1 and Q2 |

## 12. Official documentation and technical references

All read on 2026-11-25.

- systemd.service(5), <https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html>: `Type=notify` and `READY=1`; `WatchdogSec=` ("The watchdog is activated when the start-up is completed", termination with `SIGABRT`, `WATCHDOG_USEC=`); `Restart=` and its table of exit causes (a failure exit, an unclean signal and a watchdog timeout all restart under `on-failure`).
- sd_notify(3), <https://www.freedesktop.org/software/systemd/man/latest/sd_notify.html>: `READY=1`, `STOPPING=1`, `STATUS=`, `WATCHDOG=1`; and its example implementation of the protocol without libsystemd, which reports a failed `READY=1` and exits (<https://www.freedesktop.org/software/systemd/man/latest/sd_pid_notify_with_fds.html>).
- sd_watchdog_enabled(3), <https://www.freedesktop.org/software/systemd/man/latest/sd_watchdog_enabled.html>: "It is recommended that a daemon sends a keep-alive notification message to the service manager every half of the time returned here."
- libsystemd's `sd-daemon.c`, <https://github.com/systemd/systemd-stable/blob/356c54394add8c6a1d52773852c23656590dc33b/src/libsystemd/sd-daemon/sd-daemon.c>: a blocking `SOCK_DGRAM` socket and `sendmsg`, as the service's own `sd_notify` does.
- D-Bus Specification, Message Bus Message Routing, <https://dbus.freedesktop.org/doc/dbus-specification.html>: a message with a destination is delivered to the specified recipient (the unicast signals the service relies on).
- The Cargo Book, Specifying Dependencies, Development dependencies, <https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#development-dependencies>: "Dev-dependencies are not used when compiling a package for building, but are used for compiling tests, examples, and benchmarks. These dependencies are not propagated to other packages which depend on this package."
- The Cargo Book, Workspaces, <https://doc.rust-lang.org/cargo/reference/workspaces.html>: "The members list also supports globs to match multiple paths", and "All path dependencies residing in the workspace directory automatically become members". The new packaging test reads the workspace's `folder/*` members, and fails loudly, naming the dependency, on a path it can't match to a member.
- The Cargo Book, Features, <https://doc.rust-lang.org/cargo/reference/features.html>: "features should be additive", and `required-features` for targets; the app's `weston-tests` feature only enables test targets, so it fits.
- Rust API Guidelines, checklist, <https://rust-lang.github.io/api-guidelines/checklist.html>: C-STRUCT-PRIVATE and C-NEWTYPE-HIDE, read for the crates' public types; they're written for published libraries, and these crates are internal (`publish = false`), so they were applied loosely and raised nothing at this level.
- gtk4-rs, the crate's README (Threads) and the book's "The Main Event Loop", <https://github.com/gtk-rs/gtk4-rs/blob/main/gtk4/README.md> and <https://github.com/gtk-rs/gtk4-rs/blob/main/book/src/main_event_loop.md> (through Context7, `/gtk-rs/gtk4-rs`): GTK isn't thread-safe; long work on the main thread freezes the window; `glib::spawn_future_local` runs async work on the main loop.
- GTK 4, `gtk_widget_add_tick_callback`, <https://docs.gtk.org/gtk4/method.Widget.add_tick_callback.html>: called "usually at the frame rate of the output device or as quickly as the application can be repainted, whichever is slower".
- zbus: the 6.2.0 and 6.1.0 READMEs, "Compatibility with async runtimes" ("a connection built outside a `zbus::block_on` call is simply run by that backend's own helper thread"), 6.2.0's `src/runtime/mod.rs` and `src/connection/builder.rs` (`method_timeout`, `None` by default), and the 5.19.0 README for comparison, as Cargo fetched the crates from crates.io; Context7 `/z-galaxy/zbus` for `method_timeout`.
- **Unverified:** whether dbus-broker answers a caller's pending call with an error when the callee leaves the bus; whether polkit can accept a check and never answer; how often the system bus goes away while Arch runs.

**(Sub-phase 9, 2026-12-04)** All read on 2026-12-04:

- zbus 6.2.0, `connection::Builder::method_timeout`, <https://docs.rs/zbus/6.2.0/zbus/connection/struct.Builder.html#method.method_timeout>: "Method calls will return `zbus::Error::InputOutput(std::io::Error(kind: ErrorKind::TimedOut))` if a client does not receive an answer from a service in time". Context7 (`/z-galaxy/zbus`, which served 6.5.0's documents for 6.2.0) says the same of a timed-out call.
- zbus 6.2.0's source, as Cargo fetched it from crates.io:
  - `src/connection/mod.rs`: `call_method` applies the limit through the runtime's `timeout`; `Connection::method_timeout()`; `request_name_with_flags` calls `RequestName` through `call_method`.
  - `src/runtime/timeout.rs`: the `TimedOut` error, the call's own outcome winning a tie.
  - `src/proxy/mod.rs`: `Proxy::call` and `call_method` go through `Connection::call_method`; `call_with_flags` doesn't, and no proxy of the service sets a flag.
  - `zbus_macros` 6.2.0, `src/proxy.rs`: a method without flags calls `Proxy::call`.
  - `src/fdo/dbus.rs`: the bus's proxy, `GetConnectionCredentials`, `NameHasOwner`, `GetNameOwner` and `AddMatch` among its methods.
  - `src/runtime/mod.rs` and the README, "Compatibility with async runtimes": a connection built inside `zbus::block_on` runs on that thread's runtime, and on a helper thread once no thread is inside `block_on`, which the tests' bus-served polkit relies on.
- polkit(8), <https://polkit.pages.freedesktop.org/polkit/polkit.8.html>, and the installed manual page of polkit 128: a rule's script is killed after 15 s, a helper it spawns after 10 s, and "no other authorization check can be handled while the helper is running".
- sd_bus_set_method_call_timeout(3), <https://www.freedesktop.org/software/systemd/man/latest/sd_bus_set_method_call_timeout.html> (systemd 262): "a predefined method call timeout of 25 seconds".
- systemd.service(5), <https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html>: "The watchdog is activated when the start-up is completed", termination with `SIGABRT`; `Restart=on-failure` restarts "when the process exits with a non-zero exit code, is terminated by a signal (including on core dump …)", and when the watchdog timeout is triggered (its Table 1).
- The Rust standard library, `std::process::exit`, <https://doc.rust-lang.org/std/process/fn.exit.html>: no destructors run; "preferably, simply return a type implementing `Termination` … from the `main` function" when a clean shutdown is needed; on Unix, "Rust mitigates this with a lock" against threads that exit at once. The toolchain's own source (1.99.1, `library/std/src/sys/exit.rs`, `unique_thread_exit`): the first thread exits, and any other waits.
- PR_SET_DUMPABLE(2const), <https://man7.org/linux/man-pages/man2/PR_SET_DUMPABLE.2const.html>: the attribute "determines whether core dumps are produced for the calling process", which the lost-bus and panic tests' children turn off; and core(5), <https://man7.org/linux/man-pages/man5/core.5.html>, which refers to it.
- `pkcheck --action-id io.github.dtmarangoni.OpenDeepCool1.use --process <the shell>`, five runs, for polkit's normal answer time (read-only; it changes nothing).
