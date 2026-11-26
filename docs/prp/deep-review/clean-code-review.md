# Phase 12, Sub-phase 6: the clean code and design patterns review

**Specialist:** Subagent 3, clean code, modularity, code reuse, maintainability and design patterns
**Reviewed:** 2026-11-26, on branch `phase-12-deep-review`, from `1698295` (Sub-phase 5 closed) to `b777bd2`
**Prefix of the findings:** CLN
**Inputs:** the [guideline](../final-deep-review-guideline.md), the [plan](../plans/phase-12-deep-review.plan.md) and its [solution review](../solution-reviews/phase-12-deep-review.review.md), the [tracking file](deep_review_tracking.md), the [architecture](architecture-review.md), [security](security-review.md), [Rust](rust-review.md) and [Arch Linux](arch-linux-review.md) reviews with their commits, `AGENTS.md`, `CLAUDE.md`, the PRD (phase table, Phase 12, Decisions Log), Phase 11a's housekeeping (its plan's Task 64 and its report's row 64 and "After the housekeeping"), and the code of every crate, tool and test.

## 1. Executive summary

OpenDeepCool's code is clean and well structured. Its crates split by concern, its pure parts carry their rules in types and exhaustive matches, its state machines are small and explicit, and every seam the tests need is a trait with a real adapter and a fake. Phase 11a's housekeeping had already removed most of the repetition; I didn't redo or undo any of its decisions.

I found one Medium issue and fourteen Low ones (CLN-01 to CLN-15). Most are knowledge written twice: a rule kept in two or more places that the next change has to find and edit by hand.

- **Fixed, in ten commits, every one behaviour-preserving but one:**
  - the number and symbol of each value were chosen in four places, one of them matching mode numbers by hand beside the mode table (CLN-01, Medium);
  - three callers repeated the renderer's own dispatch of the Music modes (CLN-02);
  - the service's sensor port declared the readings port's methods again (CLN-03, the architecture review's ARC-12);
  - two twin types carried the frames and the levels to the D-Bus side, and the frames went there in pieces (CLN-04);
  - five copies of one lock helper (CLN-05);
  - three fragments of the D-Bus side written again in each method (CLN-06);
  - the two helpers that systemd runs logged a panic at info, where the bug report's warnings section misses it (CLN-07, the Rust review's RST-11 judged with ARC-13): **the one behaviour change**, a defect fix that a test proves;
  - namcap's parser sat in the package test's sequence of steps (CLN-08, the Arch review's lead);
  - three stale or broken comments (CLN-09);
  - the bug report's list of programs was a list of its own, tied to nothing (CLN-10).
- **Judged and left, with the reasons:** the functions Phase 11a's step 18 left long, and the service's start (CLN-11); small duplicates that only a new crate could share (CLN-12, where I agree with ARC-13); a port with one adapter (CLN-13); flat view-model flags (CLN-14); the end-to-end tool's usage text (CLN-15).
- **No question for the owner.** Nothing I changed touches an owner decision, the expected frames, the D-Bus contract, the settings keys, the polkit actions, the installed paths or the app's look.

Every password-free check passes. The workspace has 771 tests, against 770 after Sub-phase 5, and two more panic tests that run as their own programs.

## 2. Review scope

- **Modularity and cohesion:** each module's size against its job; functions over 100 lines; long parameter lists; nesting.
- **Reuse and duplication:** the same logic in two crates or modules; hand-kept parallel lists; copied test helpers. Two kinds were out of scope by the brief: the oracle's independent drawing (solution reviews P3-01, OV-07), and the `std`-only crates that can't share the test kit (`odc-boot`, the guard).
- **Naming and readability:** names, comments that say why and are still true, dead code, magic numbers.
- **Design patterns:** state machines, ports and adapters, builders, traits with one implementation, generics, macros.
- **Maintainability:** where the next change needs several hand edits, types that admit states the code forbids, brittle tests.
- **The leads:** ARC-12, ARC-13 with RST-11, the new lints (RST-04), RST-12, RST-17, the shared dependencies (RST-06), `run.rs` and the namcap check (ARL-01), and the deliberate pins of the PKGBUILD's dependencies.

Out of scope, and left to the specialists after me: the settings app's look (Sub-phase 7) and the independent code review (Sub-phase 8).

## 3. Current implementation assessment

### Structure

- **Crates and modules.** Twenty-one members, each with one job, as the architecture review found. Inside them, the modules follow the spec's sections: the protocol, the metrics, the sensor rules as data, the renderer's glyphs, values, pictures, movement and Music parts, the service's engine and threads, the app's pure model and its widgets. The pure code takes no clock, file or thread, so whole matrices of cases run as unit tests.
- **Size.** About 80,700 lines of Rust. Clippy's `too_many_lines` (pedantic, 100 lines) flags 35 functions: 22 are tests or data tables (the oracle's scenarios, the mockups' page, the e2e checks' sequences). In shipped code the long ones are the app's `Window::new` (300 lines), `ConfigPage::new` (272) and `Dropdown::new` (124), which Phase 11a's step 18 left on purpose, and the service's `Running::start` (172) (CLN-11). The largest files are those step 23 kept whole.
- **Parameters and nesting.** One function takes more than seven parameters, `run_engine`, with an `#[expect]` that names each seam. No function nests deeply enough to stand out.

### Patterns

| Pattern | Where | Judgement |
|---|---|---|
| State machines | `Marquee`, `EmojiLoop`, `Dancer`, `Spectrum`, the engine, the app's `Live` and `Boot` | Appropriate: pure, explicit and unit-tested |
| Ports and adapters | `Readings` and the registry; `Connector` and `Transport` behind `Lp360`; `Authorizer` and `Credentials`; `AudioSource`; `Journal`; `Ticker` and `Clock`; `KindSource`; `NvmlSource`; the report's `Runner` | Appropriate: each has a real adapter and fakes; the PRD names the readings and display ports (owner, 2026-10-22). `DisplayPort` has one adapter and no generic user (CLN-13) |
| Rules as data | the sensor rules, the mode table, the glyphs | Appropriate: a new driver or mode is a row, as the PRD's sensor architecture asks |
| Newtypes | `Mode`, `Rotation`, `Exact`, `PciAddr` | Appropriate (API Guidelines, C-NEWTYPE) |
| Small builders | `Device::recorded(..).timed(..)`, `SensorLoop::new(..).timed(..)` | Appropriate: optional parts of a value, each `#[must_use]` |
| Macros | `text_enum!` and `every_field!` in `odc-ipc` | Appropriate and narrow, as step 16 chose: a new state field fails to compile where it must be handled |
| Exhaustive matches as checklists | `Unavailable::kind`, the enum conversions, `STATE_KEYS`'s destructuring | Appropriate: the reason `#[non_exhaustive]` is absent (RST-17) |

What was missing was the abstraction each duplicated rule wanted: one band rule by metric (CLN-01), one port built on another (CLN-03), one generic tap (CLN-04), one helper for a repeated step (CLN-05, CLN-06). I found nothing over-engineered.

### The leads

- **ARC-12:** worth the fakes' extra `impl`. The PRD's sensor architecture says the display logic depends on a readings port and a display port; with `Sensors: Readings`, the service's port is that port plus what the service adds, the two methods are declared and documented once, and a method the readings port gains fails to compile in every service fake. Done (CLN-03).
- **ARC-13 with RST-11:** I agree with the architecture review that the three journal writers should stay apart. Sharing them needs a new crate in the shipped set, which is the owner's call, for about fifteen lines each of a format that sd-daemon(3) fixes; one source file shared with `#[path]` would compile the same code into each crate and tie them together outside Cargo's dependency graph. The hooks are worth adding, each through its own program's writer, in the sound helper and the GPU-rank helper. Not in the boot switch: RST-11's premise doesn't hold for it (CLN-07).
- **RST-04's lints:** every change passes them. The two new hooks have no `unsafe`, no `allow` and no shared pointer clone, and the GPU helper's lint list is unchanged.
- **RST-12:** the tick's allocations stay; nothing I changed adds work to the tick. `Band::of` is called where the old per-kind modules built the same bands.
- **RST-17:** `#[non_exhaustive]` stays absent; the new `Band::of` is one more exhaustive match. The fakes in the product crates stay.
- **RST-06:** no dependency added.
- **`run.rs` and namcap (ARL-01):** the namcap parser and its tests are a module of their own now (CLN-08). The rest of `run.rs` stays one sequence, as step 23 decided.
- **The deliberate pins:** the five run-time dependencies the namcap check explains, held within the PKGBUILD's `depends` by a unit test, and `checkdepends` pinned with its reason in the packaging tests, are pins, not duplication: each makes a change to the PKGBUILD say why. They stay, the first one moved with the parser unchanged.

### Phase 11a's housekeeping

Read first; none of its decisions is redone or undone. Its scratch-folder helpers (step 11), its three enum families (step 15), its narrow macro for the state (step 16), its long builders (step 18), its unsplit files (step 23), its names (step 24) and the fakes and probes left in the release binaries (step 22) all stay. CLN-02 and CLN-09 are leftovers of its step 13, the draw gate's removal: three callers and one comment that it didn't reach.

## 4. Identified issues and weaknesses

1. A value's rule and symbol had four homes, one of them a hand-kept list of mode numbers (CLN-01).
2. Callers repeated a dispatch the renderer does itself (CLN-02).
3. A port declared another port's methods again (CLN-03).
4. One concept, the newest value and its pulse, had two types and two shapes (CLN-04).
5. One helper written five times in one crate (CLN-05).
6. Three fragments repeated by hand in nineteen D-Bus methods and signals (CLN-06).
7. Two helpers' panics reached the journal at info (CLN-07).
8. A parser of another tool's output sat inside a sequence of steps (CLN-08).
9. Comments that described removed code or ran past the comments' width (CLN-09).
10. A list of program names tied to nothing (CLN-10).
11. Long functions, small cross-crate duplicates, a single-adapter port, flat flags and a usage text kept by hand: judged and left (CLN-11 to CLN-15).

## 5. Findings by severity

### Critical

None.

### High

None.

### Medium

#### CLN-01: Each value's rule and symbol were chosen in four places, one of them by mode number

- **Evidence** (at `1698295`): `crates/odc-render/src/load.rs`, `power.rs` and `temperature.rs` were the same loop over the mode's metrics, each with its own symbol (`%`, `W`, `°C` or `°F` by the unit); `crates/odc-render/src/music.rs`'s `value_picture` chose the rule and symbol by matching `(18 | 19, unit)` and `(20..=22, _)`, numbers that the mode table (`mode.rs`, `mode_info`) already maps to their metrics; `load.rs:2` still said each mode "joins `DRAWN`", the arrays step 13 removed (`1c9620f`).
- **Effect:** "a metric's value is drawn by its own metric's rule" (AGENTS.md rule 11; `display.md`, Values, whose table is by metric) had no home of its own. A new value mode in Music needed edits in the mode table and in `value_picture`'s match, and a mistake there would draw one metric with another's symbol, which only the frame tests would catch.
- **Recommendation:** one rule by metric, an exhaustive match ("Matches in Rust are exhaustive", the Book, chapter 6.2), used for every kind, with the mode table as the one source of which metrics a mode shows: Fowler's *Parameterize Function* for the three modules that differed only in their symbol.
- **Done:** fixed in `47dd9be`. `Band::of(metric, value, unit)` gives each metric its rounding rule and its unit's symbol; `picture` builds the mode's bands from the mode table and lays them out, on the whole grid in modes 1–12 and in rows 2–6 in modes 18–22. The three per-kind modules go (`git rm`), with the stale comment, and so does `value_picture`, whose callers use `picture`. The expected frames (`docs/spec/frames/`, no file changed), the oracle's byte-for-byte check, the render tests against those frames and layer 2 against DeepCreative's captures (5 of 5) all pass as before.

### Low

#### CLN-02: Three callers repeated the renderer's dispatch of the Music modes

- **Evidence** (at `1698295`): `crates/odc-app/src/live.rs:163`, `crates/odc-app/tests/live.rs:88` and `crates/odc-render/tests/common/mod.rs:98` each sent a Music mode to `value_picture` and every other mode to `picture`. Since step 13 (`1c9620f`), `picture` does that itself (`Kind::Music => music::value_picture`); the helpers predate it, and one still expected "every mode is drawn", the draw gate's words.
- **Done:** fixed in `822402a` (Fowler, *Substitute Algorithm*): the three call `picture` alone, the one entry point the service's engine uses. Same pictures; CLN-01 then removed `value_picture`.

#### CLN-03: The service's sensor port declared the readings port's methods again (ARC-12)

- **Evidence:** `crates/odc-service/src/runtime.rs:445` declared `snapshot` and `restart_intervals` beside `odc_sensors::Readings` (`crates/odc-sensors/src/model.rs:10`), without its documentation; the registry adapter forwarded both.
- **Done:** fixed in `4088766`: `Sensors: Readings + Send`, adding only `choose` and `bindings` (the Rust Reference, Supertraits; the Book, chapter 20.2). The adapter and the three test fakes each implement both traits. The Reference confirms that a generic bounded by the subtrait reaches the supertrait's methods, so `SensorLoop` needed no change.

#### CLN-04: Two twin types carried the frames and the levels, and the frames went in pieces

- **Evidence:** `FrameTap` and `LevelTap` (`runtime.rs:136–162`) were one type twice, a one-slot mailbox and its pulse, with different field names; `service.rs:312` took the frame tap apart into `frames` and `frame_pulse`, which `dbus.rs`'s `Parts` and `Shared` kept as two fields, while the levels stayed a tap.
- **Done:** fixed in `1574f4a`: one generic `Tap<T>` (API Guidelines, C-GENERIC), with `FrameTap` and `LevelTap` naming its two uses, and both flows carried as taps. `Clone` and `Default` are written by hand, since derived ones would ask `Frame` for a default it doesn't have.

#### CLN-05: Five copies of one lock helper in `odc-service`

- **Evidence:** the same poison-recovering `lock` in `runtime.rs:37`, `dbus.rs:61` and `audio.rs:34`, `read` in `dbus.rs:67`, `write` in `service.rs:53`, and the same body in `Pulse::lock` (`pulse.rs:22`) and `Recorded::lock` (`log.rs:45`).
- **Done:** fixed in `467dca5`: one private module, `sync`, which says once why a poisoned lock is taken as it is (a panic ends the whole service, so none of its threads finds one). The locks and their order are unchanged.

#### CLN-06: The D-Bus side repeated three fragments by hand

- **Evidence** (at `1698295`): each of the eleven setters checked its caller, made its change and logged a refusal in the same lines (`dbus.rs:746–918`); five dev calls repeated the session check after the dev checks (`dbus.rs:1008–1090`); three signal functions built the same addressed emitter (`dbus.rs:1430–1464`); and `SetTemperatureUnit` parsed its argument inline, where the other three text setters had a `from_name` and a parser of their own.
- **Done:** fixed in `300b109`: `Shared::change`, `Shared::session` and `emitter_to` hold the three fragments (Fowler, *Extract Function*); `TemperatureUnit::from_name` and `Shared::unit` parse the unit, with the same error text. zbus 6.2.0's `SignalEmitter::set_destination` takes and returns the emitter, so the helper returns it ready (its source, read from the crate Cargo fetched). Every call's checks, their order, its journal lines and its replies are unchanged; the D-Bus integration tests, the table that calls every method from a refused caller included, pass unchanged. `RotateScreen` and `Refresh` keep their own shape: they log no refusal of their own, and changing that would change the journal.

#### CLN-07: The sound and GPU-rank helpers logged a panic at info (RST-11, with ARC-13)

- **Evidence:** `crates/odc-audio/src/main.rs` and `crates/odc-gpu-rank/src/main.rs` set no panic hook. The standard library's default hook prints the panic to standard error (std, `panic::set_hook`), as its place and its message on two lines, and sd-daemon(3): "A line that is not prefixed will be logged at the default log level SD_INFO". The bug report's section 7 lists the warnings and errors of the two system units and of the sound helper (`docs/spec/report.md`), so a helper's panic message was missing there, as the service's was before RST-01.
- **The boot switch is different.** `pkexec` runs it for the settings app, which pipes its standard output and error and logs them in one line of its own (`crates/odc-app/src/startup.rs:347–391`); the app reads the program's own message only from an exit code, never after a signal (`crates/odc-app/src/boot.rs:276–303`); pkexec(1) returns PROGRAM's return value. A `<2>` prefix would only show up as text inside the app's line. RST-13 found no panicking call in `odc-boot`, and the report's section 8 lists its core dumps. So it gets no hook.
- **Done:** fixed in `dafc492`, the one behaviour change of this review. Each helper sets `log_panics` first: every line of a panic at priority 2, through the sound helper's own `Stderr` (with a new `Priority::Critical`) and the GPU helper's own prefixes; the release build's `panic = "abort"` ends the program after it, as before (std: the hook runs "before the panic runtime is invoked … with both the aborting and unwinding runtimes"). A new test in each crate runs itself as a child that panics and requires every line to start with `<2>`; both failed with the hook left out. The journal writers stay three, as ARC-13 recommends (CLN-12).

#### CLN-08: namcap's parser sat in the package test's sequence of steps

- **Evidence:** ARL-01 (`ceaed86`) put `namcap_findings`, its two lists of explained warnings and four tests that pin namcap's verbatim output into `crates/odc-pkg-test/src/run.rs` (1,418–1,557 at `1698295`), beside the root's steps that step 23 kept together.
- **Done:** fixed in `a03cab1`: moved, as it was, to `namcap.rs`; `run.rs`'s namcap step calls it from there. `run.rs` is 1,452 lines (1,586). Only the place changed: the move adds `pub(crate)` and the imports. `the_one_package` and its tests, older than step 23, stay.

#### CLN-09: Three comments described removed code or ran past the width

- **Evidence:** `crates/odc-app/src/boot.rs:3` listed "the terminal commands" among what the Start at boot model shows, which Phase 11a's Task 19 removed from the app; `crates/odc-ipc/src/lib.rs:57` said `NotYetAvailable` is "a mode a later phase draws", where `docs/spec/dbus.md` (Errors) says every mode is drawn and the name stays for a client of another version; `crates/odc-app/src/live.rs:14` ran past the comments' width. (`load.rs`'s `DRAWN` comment went with CLN-01.) A search of every backticked name in the product crates' comments against their code found no other stale one.
- **Done:** fixed in `69a8552`, comments only.

#### CLN-10: The bug report's list of programs was tied to nothing

- **Evidence:** `crates/odc-app/src/report.rs:32` lists the five programs whose core dumps the report shows; `packaging/FILES.md`'s first table lists what the package installs, and the packaging tests hold it to the PKGBUILD. Nothing compared the two.
- **Done:** fixed in `b777bd2`: a unit test requires the report's list to be exactly the table's programs. It failed with one name planted missing.

#### CLN-11: Long functions: left

- **Evidence:** `crates/odc-app/src/ui/window.rs:182` (`Window::new`, 300 lines), `ui/config_page.rs:291` (`ConfigPage::new`, 272), `ui/dropdowns.rs:78` (`Dropdown::new`, 124), `crates/odc-service/src/service.rs:152` (`Running::start`, 172).
- **Judgement:** the app's three are step 18's, left because their closures share a dozen `Rc`s and the weston tests are the only net; I have no new evidence. `Running::start` reads as one sequence (state, three threads, the D-Bus side); splitting it would need a parameter object for about ten shared handles (Fowler, *Introduce Parameter Object*), more code than it saves. Left.

#### CLN-12: Small duplicates that only a new crate could share: left

- **Evidence:** the three journal writers (ARC-13): `crates/odc-service/src/log.rs`, `crates/odc-audio/src/lib.rs`'s `Log` and `Stderr`, and the GPU helper's hand-written prefixes; the one-line `next()` of a stream in `crates/odc-service/src/sleep.rs:17`, `crates/odc-app/src/client.rs:122` and `crates/odc-audio/src/lib.rs:499`; the `/proc/self/status` readers in the service's `main.rs` (`Gid:`) and `odc-boot` (`Uid:`, `std` only); the app's `opendeepcool: ` prefix in about ten `eprintln!` lines.
- **Judgement:** each copy is a few lines of a stable format, and the crates that hold them have no common dependency where the code would belong: the pure crates do no I/O, and `odc-ipc` is the contract. A new crate is the owner's call (the brief), and I wouldn't add one for this. The app's prefix could be one helper, a small gain left to the code review.

#### CLN-13: `DisplayPort` has one adapter and no generic user: kept

- **Evidence:** `crates/odc-device/src/port.rs:10`; `Lp360` implements it (`lp360.rs:108`), and every caller imports it only to call `show` on `Lp360`, since the service also needs `reset_connection` and `state_changed` (the architecture review).
- **Judgement:** kept. The PRD's sensor architecture names a display port beside the readings port (owner, 2026-10-22), and the fakes sit at the `Connector` level, where the tests need them.

#### CLN-14: The Theme card's flags admit states the theme choice never gives: left

- **Evidence:** `crates/odc-app/src/model.rs:280`, `ThemeCard`, four booleans (Clippy's `struct_excessive_bools`, pedantic: "often a sign that the type is being used to represent a state machine").
- **Judgement:** it is a flat projection for the widgets, computed in one function and tested over all 48 combinations, not a state machine. Left.

#### CLN-15: The end-to-end tool's usage text keeps its lists by hand: recommendation

- **Evidence:** `crates/odc-e2e/src/lib.rs:27–57` names the 17 capabilities and the areas in text, and `parse_args` (`:161–172`) maps the area names with a string match, where the capabilities have a table (`Capability::ALL` and `name`).
- **Recommendation:** `Area::ALL` with an exhaustive `name`, and a test that the usage names every capability and area. Today they agree. Not done: a dev tool's help text, and the least valuable of the parallel lists I found.

## 6. Evidence

- **The lint survey:** `cargo clippy --workspace --all-targets --all-features` with about 60 lints of Clippy's pedantic, nursery and restriction groups and rustc's allowed-by-default lints at `-W`, counted by lint (a library's line counts once for each target that builds it): `too_many_lines` 35 functions, `struct_excessive_bools` 2 structs, `cognitive_complexity` 6 (in Clippy's restriction group now, whose own text says it doesn't measure what its name says, so not used as evidence), `use_self` 1,466 and `shadow_unrelated` 324 messages (style choices, not adopted), `redundant_clone` 9 places (tests, and one in the oracle) and `unnecessary_wraps` 3 (tests). No new lint is adopted: RST-04 chose the workspace's one by one.
- **Duplication:** functions defined with the same name in several files, read where they matched (the lock helpers, the `strip` helpers, the signal functions); `rg` for repeated fragments (`poll_next`, `into_inner()`, `eprintln!("opendeepcool:`).
- **Stale comments:** every backticked name in the product crates' comments, compared with their code outside comments: `DRAWN` was the only internal name left; the rest are external APIs.
- **Each fix's test or check:**
  - CLN-01, CLN-02: `cargo test -p odc-render -p odc-oracle` 110 passed; the oracle's byte-for-byte check of the frames passes; layer 2, drawing, 5 of 5.
  - CLN-07: both new panic tests failed with `log_panics()` taken out of the child ("every line of the panic at critical priority, not \"\"": the default hook's first line has no prefix), and passed with it.
  - CLN-10: the new test failed with `opendeepcool-boot` taken out of the list, and passed with it.
  - Each plant was undone before its commit, and `git status` showed only the intended files.

## 7. Proposed improvements and their justification

| Improvement | Why | Status |
|---|---|---|
| One band rule by metric | rule 11, `display.md`'s Values by metric; one place for one rule | Done, `47dd9be` |
| Callers use `picture` alone | the renderer dispatches itself since step 13 | Done, `822402a` |
| `Sensors: Readings` | the PRD's two ports; one declaration; a compile-time checklist | Done, `4088766` |
| One generic tap | one concept, one type; both flows alike | Done, `1574f4a` |
| One lock helper | five copies in one crate | Done, `467dca5` |
| The D-Bus side's repeated steps once | nineteen copies of three fragments | Done, `300b109` |
| Panic hooks in the two helper units | the bug report's warnings section; RST-01's defect | Done, `dafc492` |
| namcap's parser in its own module | another tool's output is its own concern | Done, `a03cab1` |
| Comments say what is built | they mislead the next change | Done, `69a8552` |
| The report's list held to the package | a parallel list | Done, `b777bd2` |
| `Area::ALL` and a usage test | a parallel list in a dev tool | Recommendation (CLN-15) |
| One helper for the app's log prefix | ten copies of a prefix | For the code review (CLN-12) |
| A shared journal crate | ARC-13 | Not recommended (CLN-12) |

## 8. Changes actually implemented

1. **Callers of the renderer** (`822402a`): `crates/odc-app/src/live.rs`, `crates/odc-app/tests/live.rs`, `crates/odc-render/tests/common/mod.rs`.
2. **The band rule** (`47dd9be`): `crates/odc-render/src/lib.rs`, `picture.rs` (`Band::of`), `music.rs` (`value_area`); `load.rs`, `power.rs` and `temperature.rs` removed; the tests `music.rs`, `matrix_music.rs` and `differential_music.rs` call `picture`.
3. **The sensor port** (`4088766`): `crates/odc-service/src/runtime.rs`, `tests/runtime.rs`, `tests/dbus/main.rs`.
4. **The tap** (`1574f4a`): `runtime.rs`, `dbus.rs`, `service.rs`, `tests/dbus/main.rs`, `tests/runtime.rs`.
5. **The locks** (`467dca5`): the new `crates/odc-service/src/sync.rs`; `lib.rs`, `runtime.rs`, `dbus.rs`, `audio.rs`, `service.rs`, `pulse.rs`, `log.rs`.
6. **The D-Bus side** (`300b109`): `dbus.rs`, `settings.rs` (`TemperatureUnit::from_name`).
7. **The panic hooks** (`dafc492`): `crates/odc-audio/src/lib.rs` (`Priority::Critical`, `log_panics`), `main.rs`, `Cargo.toml`, the new `tests/panic.rs`; `crates/odc-gpu-rank/src/lib.rs` (`log_panics`), `main.rs`, `Cargo.toml`, the new `tests/panic.rs`.
8. **namcap** (`a03cab1`): the new `crates/odc-pkg-test/src/namcap.rs`; `run.rs`, `main.rs`.
9. **Comments** (`69a8552`): `crates/odc-app/src/boot.rs`, `live.rs`, `crates/odc-ipc/src/lib.rs`.
10. **The report's list** (`b777bd2`): `crates/odc-app/src/report/tests.rs`.

**What changed in behaviour:** a panic in the sound helper or the GPU-rank helper is logged at critical priority, every line (CLN-07). Nothing else: no frame, D-Bus name, method, error, state key or journal line of the service, settings key, polkit action, installed path or pixel.

## 9. Tests and validation results

All on this PC, one at a time. The guard ran fmt, clippy with `--all-features`, the whole test suite and the udev rules check (2 of 2) at each of the ten commits.

| Check | Result |
|---|---|
| `cargo test --workspace`, before each commit and through the guard; final tree (`b777bd2`) | Passed: 771 passed, 0 failed, 6 ignored, 118 suites (770 after Sub-phase 5, and CLN-10's test). The two new panic tests, like the service's, are programs of their own and print their own line: 3 passed |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed, through the guard at every commit |
| `cargo fmt --all --check` | Passed |
| `udevadm verify` of the two rules files | Passed, 2 of 2, through the guard |
| Layer 2, drawing (the four render differential tests) | Passed, 5 of 5, for `47dd9be` |
| `cargo test -p odc-render -p odc-oracle` | Passed, 110 |
| `cargo run -p odc-e2e -- --only gpu-rank` with this PC's GPU capability (`docs/local/`) | Passed, 6 of 6: the GPU real, the other drivers through fakes, for `dafc492` |
| `cargo test -p odc-app --features weston-tests` | Passed: 182 passed, 1 ignored, 21 suites (181 and CLN-10's unit test) |
| `cargo run -p odc-e2e -- --only app --require weston` | 30 of 31 passed, weston real. `app_real` failed as at the baseline: the packaged service runs without `--dev` (deferred to Sub-phase 10). Tile cost 6.50 % steady, 12.80 % busy, 0.00 % still |
| `cargo run -p odc-e2e -- --only package --require container`, on `b777bd2` with a clean tree | Passed, 27 of 27, container real: built the AUR way and the GitHub way with `check()`, which runs the new tests; namcap "no error, and 10 warnings, each explained", through the moved parser; installed, upgraded and uninstalled, the root as before |
| `cargo doc` for `odc-app` and `odc-ipc`, private items, warnings as errors | Passed, for the comments commit |
| `cargo deny check` | Passed: advisories, bans, licenses and sources ok (two manifests gained a test target, no dependency) |
| `cargo run --locked -p odc-guard -- history` | Passed: 447 commits checked, 0 binary files in the tree (at `b777bd2`) |

**Not run, their inputs untouched:** layer 2 for the protocol, the bindings check, `--only sensors`.

**Deferred to Sub-phase 10** (plan D1, the owner's password): `--only display` for the band rule (`47dd9be`); `--only service` for the service's commits (`4088766`, `1574f4a`, `467dca5`, `300b109`); `--only music` for the sound helper's hook (`dafc492`) and the audio module's locks (`467dca5`); `app_real`, the baseline and the full run, as for every specialist.

## 10. Remaining concerns and recommendations

- CLN-15: `Area::ALL` and a test that the end-to-end tool's usage names every capability and area.
- CLN-12: one helper for the app's `opendeepcool: ` prefix, if the code review agrees.
- For the code review (Sub-phase 8): read `Band::of` against `display.md`'s Values and `music.md`'s Value area; `Shared::change` and `Shared::session` against the refusal table; the two new hooks against the service's.

### Questions for the owner

None. ARC-13's shared crate, the one point that would need the owner, I don't recommend (CLN-12).

### Scope overlap

- CLN-07 changes two shipped programs' panic lines, the Rust review's area; RST-11 handed it to this review.
- CLN-10 adds an app test that reads `packaging/FILES.md`, the packaging's file; it changes no packaging file.
- CLN-09 edits comments in the app and in the contract crate; no code, no UI.
- Nothing of the app's look changed: the weston tests and the AT-SPI scenarios pass unchanged.

## 11. Git commit information

| Commit | Subject |
|---|---|
| `822402a` | refactor: Phase 12 clean code, the live tiles and the render tests take a value's strip from odc-render's picture alone |
| `47dd9be` | refactor: Phase 12 clean code, every value the cooler shows is drawn by its own metric's rule |
| `4088766` | refactor: Phase 12 clean code, the service's sensor port builds on the readings port |
| `1574f4a` | refactor: Phase 12 clean code, the frames and the levels reach the D-Bus side through one kind of tap |
| `467dca5` | refactor: Phase 12 clean code, the service takes its locks through one helper |
| `300b109` | refactor: Phase 12 clean code, the D-Bus side writes each of its repeated steps once |
| `dafc492` | fix: Phase 12 clean code, a panic in the sound or the GPU-rank helper reaches the journal at critical priority |
| `a03cab1` | refactor: Phase 12 clean code, the package test's namcap reading is a module of its own |
| `69a8552` | docs: Phase 12 clean code, three comments say what is built |
| `b777bd2` | test: Phase 12 clean code, the bug report lists the crashes of every program the package installs |
| This report's own commit (the tracking file lists it) | docs: Phase 12 clean code review, the report of Sub-phase 6 |

## 12. Official documentation and technical references

All read on 2026-11-26.

- The Rust Programming Language, chapter 20.2, Advanced Traits, "Using Supertraits", <https://doc.rust-lang.org/book/ch20-02-advanced-traits.html>: a trait that depends on another's functionality declares it as a supertrait (CLN-03).
- The Rust Reference, Traits, Supertraits, <https://doc.rust-lang.org/reference/items/traits.html>: "anywhere a generic or trait object is bounded by a trait, it has access to the associated items of its supertraits" (CLN-03).
- The Rust Programming Language, chapter 7.2, Control Scope and Privacy with Modules, <https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html>: "Modules let us organize code within a crate for readability and easy reuse … code within a module is private by default", for `sync` and `namcap` as private modules (CLN-05, CLN-08).
- The Rust Programming Language, chapter 6.2, The `match` Control Flow Construct, <https://doc.rust-lang.org/book/ch06-02-match.html>: "Matches in Rust are exhaustive: We must exhaust every last possibility in order for the code to be valid", the reason `Band::of` matches on the metric (CLN-01).
- The standard library, `std::panic::set_hook`, <https://doc.rust-lang.org/std/panic/fn.set_hook.html>: the hook "is invoked when a thread panics, but before the panic runtime is invoked … with both the aborting and unwinding runtimes"; the default hook "prints a message to standard error" (CLN-07).
- Rust API Guidelines, checklist, <https://rust-lang.github.io/api-guidelines/checklist.html>: C-NEWTYPE, C-CONV-TRAITS, C-METHOD (`Band::of` on the type it builds), C-GENERIC (`Tap<T>`), C-CUSTOM-TYPE (the Theme card's flags). The crates are internal (`publish = false`), so they were applied loosely.
- Clippy's lint list, <https://rust-lang.github.io/rust-clippy/master/index.html>: `too_many_lines` (pedantic), `too_many_arguments` and `type_complexity` (complexity), `struct_excessive_bools` (pedantic), `multiple_inherent_impl` (restriction), `cognitive_complexity` (restriction: "We used to think it measured how hard a method is to understand"), `use_self` (nursery).
- Martin Fowler, Catalog of Refactorings, <https://refactoring.com/catalog/>: *Parameterize Function* (CLN-01), *Substitute Algorithm* (CLN-02), *Extract Function* (CLN-05, CLN-06), *Move Function* (CLN-08), *Introduce Parameter Object* (CLN-11).
- sd-daemon(3), <https://www.freedesktop.org/software/systemd/man/latest/sd-daemon.html>: "simply prefix every line with one of these strings. A line that is not prefixed will be logged at the default log level SD_INFO" (CLN-07).
- systemd.exec(5), <https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html>: `SyslogLevelPrefix=`, "log lines written by the executed process that are prefixed with a log level will be processed with this log level set but the prefix removed … Defaults to true" (CLN-07).
- pkexec(1), <https://polkit.pages.freedesktop.org/polkit/pkexec.1.html>: "Upon successful completion, the return value is the return value of PROGRAM", 126 for a dismissed dialog and 127 otherwise (CLN-07, the boot switch).
- zbus 6.2.0, `src/object_server/signal_emitter.rs`, as Cargo fetched the crate from crates.io: `SignalEmitter::new(conn, path)` and `set_destination(mut self, destination: BusName<'s>) -> Self` (CLN-06). Context7's zbus index holds 5.x only, so the 6.2.0 source was read instead.
- **Unverified:** that libtest refuses an unknown flag such as `--panic-child`, the reason the panic tests have their own `main`, as the service's has; I followed the service's test rather than trying a harnessed one.
