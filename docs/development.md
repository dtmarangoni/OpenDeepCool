# Developing OpenDeepCool

This guide is for people working on OpenDeepCool's code and documents. The [README](../README.md) is the user manual: what the app is, and how to install, use, upgrade, uninstall and report bugs. Everything about building, testing and the project's progress is here (moved from the README on 2026-12-20). Coding agents follow [AGENTS.md](../AGENTS.md), which has every rule and command in full.

## Project status

The [PRD phase table](prp/prds/opendeepcool-lp360.prd.md#implementation-phases) is the only progress record. In short:

- **Phase 1** (done, 2026-10-22): DeepCreative 1.2.14 runs under Wine on the target PC and drives the real cooler; every display mode was recorded. See [the report](research/phase1-wine-spike.md).
- **Phase 2** (done, 2026-10-22): this repository, with agent instructions and a commit guard.
- **Phase 3** (done, 2026-10-23): the full functionality and protocol spec in [docs/spec/](spec/), with the expected frame of every mode, rotation and unit, and a parity checklist the owner checked on the cooler.
- **Phase 4** (done, 2026-10-25): one implementation plan for each of Phases 5–11.
- **Solution reviews** (done, 2026-10-27): every plan's [review](prp/solution-reviews/README.md) was crossed with the owner, and the PRD, plans and spec follow the decisions.
- **Phase 5** (done, 2026-10-28): the Rust workspace. Frames reach the cooler byte-exact, without root, and keep reaching it after a reconnect, all tested unattended on the real cooler. CI runs on every push. See [the report](prp/reports/phase-5-device-protocol-core.report.md).
- **Phase 6** (done, 2026-10-29): the sensors. The display's seven readings come from built-in driver rules on any PC. A short-lived helper tells each GPU's kind. Every test runs unattended: real where the PC has the device, through fakes where it hasn't. See [the report](prp/reports/phase-6-sensors.report.md).
- **Phase 7** (done, 2026-11-05): the MVP. A sandboxed system service shows Load on the cooler from boot, keeps its settings in one file, and takes changes over D-Bus, each checked with polkit. On the development PC, its end-to-end checks drive the real service through every Load mode and each scenario type a run can drive, unattended. See [the report](prp/reports/phase-7-service-settings-load-mode.report.md).
- **Phase 8** (done, 2026-11-05): Temperature and Power. The service shows the CPU's and the GPU's temperatures in °C or °F and their power in W, each alone or one over the other, every value in full up to 9999. Every scenario of modes 1–12 runs in-process in all four rotations, and each mode ran on the real cooler before its commit. See [the report](prp/reports/phase-8-temperature-power.report.md).
- **Phase 9** (done, 2026-11-06): Music. The service shows the sound the PC plays as a 14-column spectrum with falling peak dots, alone, under one of four emoji animations, or under a value; and OpenDeepCool's own Dancer, who dances to the bass. A small helper in each user's session hands the service that sound, only while a Music mode is shown. Every mode from 1 to 23 is now drawn, and each ran on the real cooler before its commit. See [the report](prp/reports/phase-9-music.report.md).
- **Phase 10** (done, 2026-11-07): the settings app. One GTK4 window mirrors the cooler with a live preview and changes every setting at once, as the service confirms it; it follows the Omarchy theme live and has its own theme elsewhere. Its tests drive the real app through the accessibility interface in an invisible display, against a fake service and against the real one. See [the report](prp/reports/phase-10-settings-app.report.md).
- **Phase 11** (done, 2026-11-17): the Arch package. One PKGBUILD for the AUR and for a GitHub clone; installing, upgrading and uninstalling leave nothing of OpenDeepCool behind, tested in a rootless throwaway root; the Start at boot switch; `opendeepcool --report` for bug reports; and a full unattended run of every end-to-end check against the installed package on the real cooler, with every row of the parity checklist proven. See [the report](prp/reports/phase-11-packaging-final-validation.report.md).
- **Phase 11a** (done, 2026-11-24): the owner's review of the settings app, in nine lists. Fans and pump leave the product; the app gets a new header, pages, window size and a Theme card with its own dark and light themes (Dusk and Snowday) and a Default Theme that greys out while the system theme is followed; its tiles go live; the Start at boot switch asks for the password in plain words; two-value pictures are centred on the cooler; the Music modes gain the owner's own emoji. A housekeeping pass over the whole repository closed it: leftovers removed, duplicated tables tied together by tests, large files split into topics. See [the plan](prp/plans/phase-11a-settings-app-ui-review.plan.md) and [the report](prp/reports/phase-11a-settings-app-ui-review.report.md).
- **Phase 12** (done, 2026-12-16): a deep review of the whole project before the alpha. Seven specialists in turn (software architecture, security, Rust, Arch Linux, clean code, UI/UX and an independent code review) each reviewed everything against the official documentation, fixed what they could justify and committed it; then an integration check, a final validation against the starting baseline and a final report. They made 119 findings, none critical or high; every fix they could justify is in, and the rest are recorded with their reasons. The tests grew from 751 to 869, and every check passed, on the real cooler too. See [the plan](prp/plans/phase-12-deep-review.plan.md), [the tracking file](prp/deep-review/deep_review_tracking.md) and [the report](prp/reports/phase-12-deep-review.report.md).
- **Releases** (Phase 13, in progress): the alpha, `0.1.0`, then a beta, each a GitHub pre-release for at least a month and until its open bugs are fixed; then `v1.0.0`, on GitHub and the AUR. Its [tracking file](prp/reports/phase-13-releases.tracking.md) records each stage and every bug.

## Documentation

| Document | What it covers |
|---|---|
| [README](../README.md) | The user manual |
| [Changelog](../CHANGELOG.md) | What each release holds |
| [PRD](prp/prds/opendeepcool-lp360.prd.md) | Problem, scope, decisions, phases, planned system footprint |
| [Spec](spec/) | The contract: USB messages, display modes, sensors, settings, expected frames and the parity checklist |
| [Settings app design](design/README.md) | The settings app's [design](design/settings-app.md): screens, states, theme, keyboard and accessible names, with [mockups](design/mockups/) |
| [Solution reviews](prp/solution-reviews/README.md) | Architecture, best-practice and security reviews of the whole solution and of each phase's plan, done after planning and before implementation |
| [Releasing](releasing.md) | Every step of a release, with its commands |
| [Packaging files](../packaging/FILES.md) | Every path the package installs or makes, and its source |
| [Phase 1 report](research/phase1-wine-spike.md) | History: the Wine spike that first recorded DeepCreative; the spec supersedes it |
| [Music tags](research/phase9-music-tags.md) | Research: could the Music spectrum follow only the sound that players tag as music? (Few tag it, so it follows everything the PC plays) |
| [LP360 notes](hardware/deepcool-lp360.md) | Wiring, identity, what the manual does and doesn't say |
| [Reference documents](reference/README.md) | Vendor manuals kept locally (not in git) and where to get them |
| [AGENTS.md](../AGENTS.md) / [CLAUDE.md](../CLAUDE.md) | Rules and workflow for coding agents working on this repository |

## Building and testing

Install the toolchain once per clone with [mise](https://github.com/jdx/mise). It sets up the Rust version pinned in `mise.toml`, with clippy and rustfmt:

```sh
mise install
```

Enable the commit guard once per clone. It's a Rust program (`tools/guard/`) that git starts at every commit and push. It rejects vendor files, DeepCreative code, binary files outside its allow-list (the README's two screenshots), and another identity than the GitHub no-reply address, and it runs the checks below whenever a commit touches code or a document the tests read, such as the spec's frames, its D-Bus contract or the README:

```sh
git config core.hooksPath .githooks
```

Build, test, lint, format and document the workspace; the documentation is built with warnings as errors, private items included:

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all --check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items
```

`cargo run -p odc-oracle -- docs/spec/frames` rebuilds the expected frames from the spec's rules. The tests on the real cooler need access to it without root, and so do the tests that read the CPU's power counter: `cargo run -p odc-dev -- setup` sets both up with one `pkexec` step, `check` reports them and `teardown` removes them. `cargo run -p odc-e2e` then runs the end-to-end checks, on the real cooler when one is attached.

While the Arch package is installed, `odc-dev setup` refuses and changes nothing, because the development copy's files in `/etc` would override the package's, and the package's removal would delete them: remove the package first with `sudo pacman -R opendeepcool`. `odc-dev setup --test-access` then gives the tests what they need from the installed package, with one `pkexec` step: your account in the package's group, and the reconnect rule. `odc-dev check` and `teardown` follow whichever is installed.

`odc-dev setup` also builds a development copy of the display service and installs it as `opendeepcool.service`, enabled at boot. It drives the cooler from then on, as the package's does, and starts with `--dev`, which adds the test session the end-to-end checks use. Besides the settings app, its mode, unit and rotation can be changed over D-Bus, and its journal read:

```sh
busctl call io.github.dtmarangoni.OpenDeepCool1 /io/github/dtmarangoni/OpenDeepCool1 \
  io.github.dtmarangoni.OpenDeepCool1 SetMode u 4
busctl call io.github.dtmarangoni.OpenDeepCool1 /io/github/dtmarangoni/OpenDeepCool1 \
  io.github.dtmarangoni.OpenDeepCool1 SetMode u 7
busctl call io.github.dtmarangoni.OpenDeepCool1 /io/github/dtmarangoni/OpenDeepCool1 \
  io.github.dtmarangoni.OpenDeepCool1 SetTemperatureUnit s fahrenheit
busctl call io.github.dtmarangoni.OpenDeepCool1 /io/github/dtmarangoni/OpenDeepCool1 \
  io.github.dtmarangoni.OpenDeepCool1 SetMode u 10
busctl call io.github.dtmarangoni.OpenDeepCool1 /io/github/dtmarangoni/OpenDeepCool1 \
  io.github.dtmarangoni.OpenDeepCool1 SetRotation y 1
busctl call io.github.dtmarangoni.OpenDeepCool1 /io/github/dtmarangoni/OpenDeepCool1 \
  io.github.dtmarangoni.OpenDeepCool1 GetState
journalctl -u opendeepcool
```

`odc-dev setup` also installs the sound helper `opendeepcool-audio` as a user unit enabled for every user, so it starts at each login. While the display shows a Music mode (13–16 or 18–26), it hands the service the sound of the session's default output through PipeWire's `pw-record`; in every other mode it captures nothing and only waits. Check it, show the full-screen spectrum and turn its peak dots off:

```sh
systemctl --user status opendeepcool-audio
busctl call io.github.dtmarangoni.OpenDeepCool1 /io/github/dtmarangoni/OpenDeepCool1 \
  io.github.dtmarangoni.OpenDeepCool1 SetMode u 13
busctl call io.github.dtmarangoni.OpenDeepCool1 /io/github/dtmarangoni/OpenDeepCool1 \
  io.github.dtmarangoni.OpenDeepCool1 SetMusicPeaks b false
```

`odc-dev setup` also installs the settings app `opendeepcool` with its launcher entry and icon under `/usr/local`, so the launcher lists OpenDeepCool; `odc-dev teardown` removes them with the rest. `cargo run -p odc-app` starts the app being built, against the dev service on the system bus. It follows the current Omarchy theme live, with your own `~/.config/omarchy/shell.toml` merged over the theme's as Omarchy's shell merges them, and uses its own default theme elsewhere. Besides `--report` ([Reporting a bug](../README.md#reporting-a-bug)), its six flags are for the tests only: `--service-address` points it at a fake service on a private bus, `--omarchy-state` at another theme folder, `--omarchy-config` at another folder in place of `~/.config/omarchy` (given another test flag without it, the app reads no `shell.toml` of yours), `--frame-log` makes it write each preview frame it receives to a file, and `--user-bus-address` and `--pkexec` point its Start at boot switch at a fake systemd and a fake `pkexec`. `cargo test -p odc-app --features weston-tests` runs its widget tests in a headless weston (it needs `weston`), and `cargo run -p odc-e2e -- --only app` drives the real app through the accessibility interface (AT-SPI), against a fake service and, where the dev service runs, against that too; nothing appears on your screen.

`cargo run -p odc-e2e -- --only service` drives the dev service through each drawn mode, in each unit it shows, and each scenario it can be driven through, unattended. It tests the installed copy, so run `odc-dev setup` again after changing the service or what it links. `--only display` writes each drawn mode's examples straight to the cooler, from the code just built, and `--modes 7-9` limits either to some modes. `--only music` plays a test tone into a virtual output, checks what the cooler shows for it, and measures the delay from sound to frame. `--only baseline` measures its CPU and memory use over 10 minutes, and `--attended` is an optional tour to watch on the cooler. `--only package` builds the package from the committed HEAD in a rootless throwaway Arch root, installs and uninstalls it the AUR way and the GitHub way, and requires the root to end as it started: that is the proof behind the README's "Uninstall". AGENTS.md's "Commands" lists every area and when each one must run.

## The README

The README is the user manual (owner, 2026-12-20). Write it for someone who uses OpenDeepCool: what it is, what it needs, install, use, upgrade, uninstall, troubleshooting, bug reports and the license, concisely. Developer notes, progress and history belong here or in the PRD, never in the README.

Two of its parts are tested (`crates/odc-service/tests/packaging/files_md.rs`), so the commit guard runs the checks for any change to it:

- "Installed on your system" lists exactly the paths of [packaging/FILES.md](../packaging/FILES.md)'s tables (AGENTS.md rule 7);
- "Turn it on and off" holds, word for word and each on its own line, the three commands the package's install message prints.

**The screenshots** (`docs/screenshots/`) were taken on 2026-12-20 on the development PC, from the installed `0.1.0` package, with the owner's OK:

- the app ran a second time with `--omarchy-state` pointing at a scratch copy of the current theme's `colors.toml` and `shell.toml`, beside an Omarchy `toggles/hypr/window-opaque.lua` toggle file, and with `--omarchy-config ~/.config/omarchy`, so it drew the current Omarchy theme with an opaque window, against the real service, while no setting changed;
- each page was captured alone with grim's `-T`, which copies one window's own surface (on Hyprland, the window's identifier is its `stableId` in `hyprctl clients -j`), with nothing of the desktop;
- the Configuration page was opened by pressing the gear through AT-SPI, so no key reached any other window;
- ImageMagick's `-strip` removed every text, time and EXIF chunk, and each picture was checked by eye for private details before it was committed.

The guard lets exactly these two paths through as binary files (`BINARY_ALLOWED` in `tools/guard/src/checks.rs`; owner, 2026-12-20, a later outcome of solution review P2-03). Take them again when the app's look changes, the same way, and keep their names.
