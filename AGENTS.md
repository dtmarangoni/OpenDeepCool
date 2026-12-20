# AGENTS.md — OpenDeepCool

Instructions for any coding agent (Claude Code, Codex, Cursor, …) working in this repository. Keep this file under 200 lines and put details in the documents it points to.

## What this project is

OpenDeepCool replaces DeepCreative, DeepCool's Windows app, on Linux. It is written in Rust and supports only the DeepCool LP360 AIO cooler, on Arch Linux and on the Arch-based distributions that use Arch's packages and systemd (owner, 2026-10-23 and 2026-11-17). Omarchy, the owner's system, is one of them. Real-hardware tests run on the owner's PC.

- A system service drives the LP360's 14×14 dot-matrix display from boot, the same for every user.
- A GTK4 app changes the settings. It follows the current Omarchy theme live when there is one, and uses its own default theme everywhere else.

It covers only the DeepCool cooler's display (owner, 2026-10-23; the cooler's fans and pump left the product on 2026-11-18, and what was learned about them is kept in `docs/spec/fans-and-pump.md`). The CPU, GPU and RAM are read only for the values the display shows.

It is a personal project in a public repository, MIT-licensed, and not affiliated with DeepCool.

## Start of every session

1. Read the PRD at `docs/prp/prds/opendeepcool-lp360.prd.md`. Its **Implementation Phases** table is the only record of progress.
2. Find the current phase: the first row whose status isn't `complete` and whose dependencies are all `complete`. Open its plan (Plan column), its solution review in `docs/prp/solution-reviews/`, and its latest report, if they exist.
3. Run `git status` and `git log --oneline -15` to see where the work stopped.
4. Before changing anything, tell the owner in one or two lines which phase and step you're on.

## How to work

- Work only on the current phase, and only on the steps in its plan. Get the owner's OK before adding scope, switching phases or skipping a step.
- **Solution review, between plan and implementation:** once a phase's plan exists, and before implementing it, review it for architecture, best practices, security, bottlenecks and coherence with the PRD and other plans.
  - Write the review to `docs/prp/solution-reviews/phase-N-<slug>.review.md`, and update `project-overview.review.md` there when the architecture changes.
  - A review only reports; it never edits the PRD, a plan, the spec or code.
  - Cross its findings with the PRD and the plan together with the owner, and put the agreed changes into those documents before writing code ([how](docs/prp/solution-reviews/README.md)).
  - The owner's decisions, recorded as Outcome lines in the reviews, win over the PRD, the plans and the spec: where one disagrees with an outcome, correct it to match. A later outcome supersedes an earlier one (owner, 2026-10-27).
- After a context compaction or a long pause, re-read the current plan step before continuing.
- Before a phase's first task, compare its plan with what the earlier phases actually built (names, types, files, commands). Where they differ, update the plan with the owner's OK before writing code (owner, 2026-10-27).
- If the plan or spec is wrong, incomplete, or contradicts what you see: stop, explain, and update the document with the owner's OK before writing code.
- When a phase changes state, update the PRD table (status, plan, report, PR). In Claude Code, use `/prp-core:prp-prd-update`.
- When a phase is done and signed off, push its branch and wait until its CI run passes, then fast-forward `main` to it and push; no pull requests (owner, 2026-10-23 and 2026-10-27). Its PRD row then becomes `complete`, with `-` in the PR column. At sign-off, CI's pinned actions are checked for newer releases and their hashes updated (owner, 2026-10-27). A release moves `main` too, once CI passes on its commits, as [docs/releasing.md](docs/releasing.md) describes (Phase 13 plan, D1).
- Write what you learn about the hardware or DeepCreative into the spec (`docs/spec/`, from Phase 3), not only into code or chat.
- **The README is the user manual** (owner, 2026-12-20): what the app is, its status, what it needs, install, use, upgrade, uninstall, troubleshooting, bug reports and the license, concisely. Progress, history, the documents map and the developer setup live in `docs/development.md`; update the README only where users see a change (the status at each release stage, install, use).
- When a rule or command changes, update this file in the same commit.

## Rules

1. **Never guess.** Don't invent facts, documentation, protocol bytes, sysfs paths, crate APIs or DeepCreative behaviour.
   - Check against this machine, the spec, primary sources (official docs through Context7 or Firecrawl) or the owner.
   - Mark anything you couldn't check as "unverified".
2. **If in doubt, ask now.** When something is ambiguous, stop and ask the owner right away. Never pick a default silently.
3. **Testing needs no person** (owner, 2026-10-24).
   - Phases 1–3 needed the owner's eyes to learn how the device works, and the spec records it. From Phase 5 on, every test (unit, integration, differential and end to end on the real LP360) runs unattended. Nobody watches the cooler or acts during a test.
   - The proof that bytes become the right picture is the byte-for-byte match with DeepCreative's captured messages, which the owner checked on the cooler in Phase 3. Where OpenDeepCool draws differently on purpose (owner decisions, such as no caps), the expected frames follow the spec, drawn with the same glyphs and encoding.
   - Ask the owner for decisions and for system changes (rule 7), never to look at the cooler. If a behaviour can only be judged by looking at the cooler, the spec has a gap: stop and raise it (rule 2).
   - The one exception is optional: `odc-e2e --attended` shows one case of each kind and of each edge case for the owner to watch and confirm, when the owner wants to (owner, 2026-10-24). It never replaces or gates the unattended tests.
4. **One implementation, one commit.**
   - Build each display mode and each combination on its own (for example Load Mode → Combined CPU/GPU): implement it, run all its tests, including the unattended end-to-end run on the cooler, then make **exactly one commit**.
   - Never batch several modes, combinations or unrelated changes into one commit.
   - Use Conventional Commits style (`feat:`, `fix:`, `test:`, `docs:`, `chore:`, `refactor:`).
   - Never commit failing tests or a broken build.
5. **Tests with every step, every combination automated** (details: PRD, Testing Strategy):
   - cover the whole test matrix (every mode × rotation × unit, scrolling included) and every scenario in the in-process layers (unit and integration), never samples; give every metric its own distinct, non-zero value in each case;
   - unit tests compare each case with the expected frames in `docs/spec/frames/`, plus property tests (rotation, scrolling, value rules);
   - differential tests replay DeepCreative's local captures and expect 0 differing pixels;
   - integration tests use fakes (fake sysfs trees, fake HID transport, fake clock and audio);
   - tests also cover what each entry point must refuse: callers and arguments the service must reject, forged or malformed files, impossible readings and samples. The entry-points table in `docs/prp/solution-reviews/project-overview.review.md` ("Entry points after the cross-check") is the reference (owner, 2026-10-27);
   - e2e: an unattended run on the real cooler takes one example of each mode and of each test type (owner, 2026-10-26: the whole cross would take days in real time, and runs in-process instead), and compares every written report with the expected frames (rule 3). It probes the PC it runs on: each device present and usable is tested for real, an absent one gets the same checks against fakes, and one present but unusable fails with its setup fix. `odc-e2e --require <list>` names what must run real on a given PC; every run reports which mode each device used (owner, 2026-10-24). Test options are program flags given at start, like the service's `--dev`, never environment variables (owner, 2026-10-24).
6. **Never put DeepCool material in the repository.**
   - This covers the installer and its extracted files, their code (including decompiled code or bytecode), and raw USB captures of DeepCreative.
   - Keep all of it outside the repository; `.gitignore` excludes it.
   - Describe protocol facts in our own words in the spec.
7. **No undocumented system changes.** Ask before any `sudo` or system-level change. List every file, package, rule, module or service the app installs or creates in the README's "Installed on your system" section and in the PRD's System Footprint.
   - Uninstalling removes everything the app installed or created (owner, 2026-10-24): files, users, groups, udev rules, enabled units, permissions and saved data, and every file an administrator made under its names in `/etc` and `/run` (owner, 2026-11-11). An automated install-and-uninstall test proves the system is left as it was.
8. **Out of scope for v1:**
   - fan or pump speed control: never write to hwmon `pwm*` files;
   - hidden display settings (`screenBrightness`, `screenStatus`, `noLoadScreen`, `rgbOptical`, `gyroStatus`) and the device reports DeepCreative doesn't use: don't research or send them;
   - Creative Mode (DeepCreative's image editor, modes 100 and 100 + n), in any version (owner, 2026-10-25);
   - ARGB lighting: OpenRGB handles it;
   - other devices (sensors, though, must work on any PC: rule 12);
   - monitoring or controlling any hardware other than the cooler (owner, 2026-10-23): read the CPU, GPU and RAM only for the display's values, never write a CPU, GPU or power setting, and leave that to dedicated tools, as OpenRGB handles lighting;
   - following other desktops' themes: v1 uses its default theme there.
9. **Device safety.**
   - Send the LP360 only messages documented in the spec.
   - Run DeepCreative for research only in its dedicated Wine prefix, with the network blocked.
   - Never accept a firmware update.
10. **No personal or machine data in git or other public text.** The repository is public.
    - Committed files, commit messages, PR texts and commit metadata must not contain:
      - the owner's name, email, usernames, local paths or serial numbers;
      - the make, model, BIOS or firmware of the owner's PC parts, or its OS and kernel versions;
      - how the owner's PC logs in or encrypts its disk.
    - The same holds for all other outward-facing text (owner, 2026-10-27): tag messages, release notes, the AUR repository and its comments, issues and published pages.
    - Queries to outside services, such as web searches and MCP tools, never carry the owner's name, email, usernames, serial numbers or local paths, nor how the PC logs in or encrypts its disk. They may name a part or driver when a task needs it, such as a sensor chip to find its driver (owner, 2026-10-27).
    - Put such facts in `docs/local/` (git-ignored) and refer to them only as "see `docs/local/`".
    - Commit with the repository's configured identity (GitHub no-reply email). Never change it.
    - **Exception** (owner, 2026-10-22): the kernel driver and module names and sensor labels that the sensor rules need may appear in code, tests, packaging and the spec. Part models, serials and all other machine facts still may not; test fixtures use made-up chip names.
    - **Drivers tied to the owner's PC** (owner, 2026-10-27): nothing committed or outward-facing says which drivers, vendors or device kinds the owner's PC has, because they reveal its parts' makes. Reports and docs name its devices by role (for example "CPU temperature: real"); which drivers it uses stays in `docs/local/`.
11. **Every metric shows itself.** A CPU reading is shown as the CPU, a GPU reading as the GPU, and so on, everywhere: renderers, settings, the app, tests. Never swap or mix metrics, even where DeepCreative does (owner, 2026-10-22). The spec marks each such DeepCreative quirk and what OpenDeepCool does instead.
12. **Never rely on the owner's PC** (owner, 2026-10-23). The code must work on any PC with an LP360.
    - Find devices, drivers and sensors at runtime, from rules taken from primary documentation.
    - Where the hardware can't tell (which of two GPUs the display shows), the user chooses.
    - Facts about the owner's PC serve only for testing on it.
13. **Rust everywhere** (owner, 2026-10-28: "If the project is made with Rust, all testing framework should be made using rust as well").
    - The program, its tests and its tools are Rust. The tools are the expected-frame generator (`tools/oracle/`), the commit guard and its tests (`tools/guard/`), the dev setup tool (`tools/dev/`), the generator of the GPU helper's kernel structures (`tools/bindings/`, from Phase 6; owner, 2026-10-28) and the mockup generator (`tools/mockups/`, from Phase 10).
    - Other languages appear only where a tool requires its own format: git's hook files (one-line starters of the guard), the PKGBUILD and its install script, CI's YAML, and the mockups' own HTML, CSS and JS.
    - `research/` stays local and is exempt.
14. **Target Arch, not Omarchy** (owner, 2026-11-17: "It should be build for Arch or any Arch based distro in general"). OpenDeepCool must work on Arch Linux and on any Arch-based distribution that uses Arch's packages and systemd. Omarchy is one such system, and the owner's: the only thing that may depend on it is the theme the app follows when it finds one.
    - Nothing in the service, the packaging, the dependencies, the units, the rules or the tests may assume Omarchy, a desktop or a window manager.
    - Check a change against Arch's own documentation and packages, as the review `docs/prp/solution-reviews/arch-portability.review.md` does.

## Verified facts (details in the PRD Research Summary)

- **LP360**: USB HID device `3633:000c` ("DeepCool LP-Series") with a 14×14 display. Its USB messages are in `docs/spec/protocol.md`, and the display modes in `docs/spec/display.md` (1–12) and `docs/spec/music.md` (13–16 and 18–26; mode 17 is no mode). The Phase 1 report (`docs/research/phase1-wine-spike.md`) is history: the spec supersedes it, and its mode list is DeepCreative's, Creative Mode included.
- **The owner's PC**: board, sensor drivers, CPU and GPU are in `docs/local/machine.md`, which is local only. Read it on this machine, but never copy it into committed files or other outward-facing text (rule 10), and never make the code depend on it (rule 12).
- **Device lookup**: find hwmon and DRM devices by name or driver, never by index, because indexes change between boots.
- **Omarchy 4 theming**: theme colours live in `~/.local/state/omarchy/current/theme/colors.toml`, and its shell's in `shell.toml` beside it, with each user's own `~/.config/omarchy/shell.toml` merged over it key by key, the user's keys winning (its shell's `shell/Commons/Color.qml`, `mergeShell`, read 2026-12-15). App templates live in each user's `~/.config/omarchy/themed/*.tpl` and in Omarchy's own `$OMARCHY_PATH/default/themed/` (its `omarchy-theme-set-templates` script, read 2026-10-23).

## Repository layout

| Path | Contents |
|---|---|
| `README.md` | The user manual (How to work); two of its sections are tested, `docs/development.md` says which |
| `docs/development.md` | The developer guide: project status in short, the documents map, building and testing, the README's rules and how its screenshots were taken |
| `docs/screenshots/` | The README's two screenshots of the app, the only binary files the guard lets through (P2-03; owner, 2026-12-20) |
| `docs/prp/prds/` | PRD: scope, decisions, phase status |
| `docs/prp/plans/` | One plan per phase (from Phase 3) |
| `docs/prp/reports/` | Implementation reports |
| `docs/prp/solution-reviews/` | Solution reviews: the whole solution and each phase's plan, reviewed after planning and before implementation; their findings are crossed with the owner before any code |
| `docs/prp/deep-review/` | Phase 12's deep review: the seven specialists' reports and the orchestrator's tracking file, `deep_review_tracking.md` |
| `docs/spec/` | Functionality and protocol spec (from Phase 3) |
| `docs/design/` | The settings app's design, its mockups and their style sheet and script (`mockups-src/`); a UI change updates them before the code. `odc-mockups` writes the mockups (rule 13) |
| `docs/research/` | Spike and research reports (e.g. `phase1-wine-spike.md`) |
| `docs/hardware/` | Our own notes on the LP360, with manual page references |
| `docs/local/` | Facts about the owner's PC: **local only, git-ignored** |
| `docs/reference/vendor/` | Vendor manuals: **local only, git-ignored**; see `docs/reference/README.md` |
| `research/` | Research workspace (Wine prefix, extracted DeepCreative, captures, screenshots, research tools): **local only, git-ignored** |
| `Cargo.toml`, `crates/` | The Rust workspace and the program's crates: `odc-protocol` (frames, rotation, the reports), `odc-device` (the LP360 adapter), `odc-metrics` (the seven metrics, their exact values, the reasons they have none and a snapshot: plain types with no code that reads a PC, which the renderer and the settings app depend on), `odc-sensors` (the display's readings: one source per metric, bound by the registry; builds on `odc-metrics` and re-exports it), `odc-render` (what the display shows: glyphs, value rules, pictures, the mode table and the movement; pure), `odc-ipc` (the D-Bus contract: names, the state, the methods, the errors and the client proxies, as `docs/spec/dbus.md` describes them), `odc-service` (the display service: its settings, engine, threads and D-Bus side, and the `opendeepcoold` binary), `odc-manifest` (the dev setup's manifest and its removal; dev-only), `odc-e2e` (layer 4: the end-to-end checks; dev-only), `odc-gpu-rank` (the one-shot helper that asks each GPU's driver for its kind; the only crate with `unsafe`, in its generated `bindings.rs` and its `ffi.rs`), `odc-boot` (`opendeepcool-boot`, the settings app's Start at boot switch: root through `pkexec`, only `on` or `off`; `std` only), `odc-audio` (`opendeepcool-audio`, the user unit that hands the service the session's sound through `pw-record` while a Music mode is shown), `odc-app` (`opendeepcool`, the GTK4 settings app: its pure view model, theme and PCI names, from Phase 10 Task 4 its window, and from Phase 11 its Start at boot switch), `odc-ui-e2e` (layer 4 of the settings app: drives the real app through AT-SPI against the fake service and the fake systemd; dev-only, on zbus 5 through `atspi`, so it links no other workspace crate), `odc-pkg-test` (the package test: builds the Arch package from the committed HEAD in a rootless throwaway root and installs and uninstalls it both ways; dev-only, run by `odc-e2e --only package`) and `odc-testkit` (test support, never in a shipped program: a dev-dependency of the product's crates, and a dependency of the dev-only `odc-e2e` and `odc-dev`; from Phase 10 Task 8 also the app's fake service, and from Phase 11 its fake systemd and logind and the fake `pkexec`, `odc-fake-pkexec`). A packaging test fails when a shipped program links a crate outside the product's eleven. Later phases add theirs |
| `tools/` | Dev-only Rust programs, never shipped: `oracle/` (`odc-oracle`) writes the expected frames of `docs/spec/frames/` from the spec's rules, sharing no code with the program; `dev/` (`odc-dev`) installs, checks and removes the development setup, with the dev-only reconnect rule; `bindings/` (`odc-bindings`) writes the GPU helper's kernel structures from the installed kernel headers with bindgen; `mockups/` (`odc-mockups`) writes the settings app's design mockups from the states they show |
| `packaging/`, `.github/workflows/` | From Phase 5 (Tasks 8 and 10): the product files (udev rule, system user) and CI; later phases add the units, the policies and the PKGBUILD |

The PRP tools keep their files under `~/.prp/`, through a symlink to `docs/prp/`, so plans and reports land in the repository.

## Commands

- **Toolchain**: `mise install` sets up the Rust version pinned in `mise.toml`, with clippy and rustfmt. The newest stable Rust is used always (owner, 2026-11-17), never newer than Arch's own `rust` package, which the PKGBUILD builds with: `rust-version` in `Cargo.toml` and `mise.toml` moved to 1.100 at the start of the alpha (Phase 13, 2026-12-16), and stay there through the alpha, the beta and `v1.0.0` (Phase 13 plan D12). Research-only tools, such as Node for `research/hook/*.mjs`, go in the git-ignored `mise.local.toml`.
- **Development setup** (the cooler's access for the tests, without root, from Phase 7 the dev copy of the display service, enabled at boot, and from Phase 9 the sound helper's user unit, enabled for every user and started in the session that runs setup): `cargo run -p odc-dev -- setup` builds the dev binaries as the user, then installs it with one `pkexec` step, a system change the owner approves first (rule 7); `cargo run -p odc-dev -- check` reports it, the running service included; `cargo run -p odc-dev -- teardown` removes what its manifest lists. While the Arch package is installed, `setup` refuses and changes nothing (remove the package first with `sudo pacman -R opendeepcool`), and `cargo run -p odc-dev -- setup --test-access` gives the tests what they need from the installed package, one `pkexec` step: the user in the package's group, and the reconnect rule; `check` and `teardown` follow whichever is installed.
- **Expected frames**: `cargo run -p odc-oracle -- docs/spec/frames` rebuilds the files from the spec's rules, and `cargo test -p odc-oracle` fails when a committed file differs from what the oracle draws. A rule change updates the oracle and the files in the same commit.
- **Design mockups**: `cargo run -p odc-mockups -- docs/design/mockups` writes the 24 mockups from the states in `tools/mockups/src/lib.rs` and the style sheet and script in `docs/design/mockups-src/`, and `cargo test -p odc-mockups` fails when a committed mockup differs from what it writes, or when a palette misses the design's contrast table. A state's change updates the design, the tool and the mockups in the same commit.
- **GPU helper's kernel structures**: `cargo run -p odc-bindings` writes `crates/odc-gpu-rank/src/bindings.rs` from the installed kernel headers, and `cargo run -p odc-bindings -- --check` fails when the committed file differs from what they give. Only these need clang; never edit the file by hand.
- **Build, test, lint, format, document**, before every commit; the guard runs them, with the udev rules check, for any commit that touches code, packaging, the design, the guard, CI or a document the tests read (the frames, the D-Bus contract, `music.md`, the parity checklist, the README, the changelog), a removal included, or that removes a spec file:
  - `cargo build --workspace`
  - `cargo test --workspace`
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings` (every feature, so the settings app's display tests are linted too)
  - `cargo fmt --all --check`
  - `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items` (the documentation with warnings as errors, private items included; CI runs it too: owner, 2026-12-04)
- **The settings app's display tests**: `cargo test -p odc-app --features weston-tests` runs the tests that start a headless weston (`odc_testkit::weston`; needs `weston`); `cargo test --workspace` and the guard run without them and need no display.
- **Commit guard**: `git config core.hooksPath .githooks` once per clone. The hook files start `odc-guard` (`tools/guard/`), which checks every commit and push. At push, a `v*` tag must be annotated and signed by the release key its commit's PKGBUILD names, be named `v` and the workspace version there, carry that version's changelog section as its message, and tag a commit on `main` (Phase 13). CI runs `cargo deny --locked check` and `cargo run --locked -p odc-guard -- history` (CI's cargo commands use `Cargo.lock` as committed).
- **Releases**: [docs/releasing.md](docs/releasing.md) has every step of a release with its commands, the release key's care and GitHub's locks on `main` and the `v*` tags. Each step that publishes something (a push, a tag, a GitHub release, the AUR) waits for the owner's OK at that moment.
- **Layer 2, local**, before any commit that touches `odc-protocol`'s encoding: `cargo test -p odc-protocol --test differential_captures -- --ignored --nocapture` (the DeepCreative captures in `research/logs/`); before any that touches what `odc-render` draws: `cargo test -p odc-render --test differential_load --test differential_temperature --test differential_power --test differential_music -- --ignored --nocapture`, which compares each drawn mode with the captured steps where both sets of rules agree, a scrolling one in order (`cycle_match`), and lists the others with their reasons; a Music spectrum is checked against the layout both draw, never pixel for pixel.
- **Layer 4, local, unattended**, before any commit that touches `odc-device` or what it drives: `cargo run -p odc-e2e -- --only device`; before any that touches `odc-render`: `--only display`, which shows each drawn mode's examples, drawn by the code just built, straight on the cooler; before any that touches `odc-gpu-rank`: `--only gpu-rank`; before any that touches `odc-sensors`: `--only sensors`, which puts a light load on the CPU (one busy thread for each 16 logical CPUs, built optimised, stopping itself at 50 °C: the checks never push the CPU towards 60 °C) and loads each GPU for 5 s, checks the CPU temperature rises under the CPU load and agrees with `sensors`, and times the sensor thread's work once a second against a ceiling; before any that touches `odc-service` or `odc-ipc`: `--only service`, which drives the dev service through each drawn mode in each unit it shows, each scenario type a run can drive for each kind of mode, a 5-minute timing run and the start check. It tests the installed dev copy, so run `odc-dev setup` after a change to the service or to what it links, `odc-render` included. With the Arch package installed instead (`odc-dev setup` refuses then), add `--dev-interface` to a run that needs the dev service: one `pkexec` step, which the owner approves with the password, adds the dev interface and the frame recording to the packaged service through a drop-in in `/run` and a restart, stays until the run ends or dies, then removes both and restarts the service without `--dev` (Phase 11, Task 9); `odc-dev setup --test-access` gives the account the group access once. `--modes <list>` (`7`, or `7-9,12`) limits `display`, `service` and `--attended` to those modes; a mode's commit runs `--only display --modes <n>` and `--only service --modes <n>`. Before any commit that touches the sound path (`odc-audio`, the service's audio): `--only music`, which plays a test tone into a null sink of the user's PipeWire (`odc-e2e`), captured by the dev helper in place of the owner's, to the dev service in mode 13, checks the frames and measures the delay (`--require dev-service,pipewire`); it sets everything back however it ends, and repairs a killed run's leftovers at its start. Before any commit that touches `odc-app` or `odc-ui-e2e`: `--only app` (`--require weston`), which builds both and the fake `pkexec`, runs the real app in a headless weston on private buses against the fake service and a fake systemd, and drives every scenario through AT-SPI (needs `weston` and at-spi2-core; nothing reaches the user's session); where the dev service runs, it then runs the app against it too, which needs `odc-dev setup` after a change to the service (`--require dev-service,weston`). `--attended` is the optional tour for the owner to watch, never a gate. `--only baseline` measures the dev service's CPU (by thread, from the scheduler's exact run times), memory and durations over 10 minutes, at a phase's end, for the PRD's Success Metrics. `--only package` (`--require container`) builds the package from the committed HEAD in a rootless throwaway root (`pacstrap -N`, never booted), runs namcap on it there, installs and uninstalls it the AUR way and the GitHub way, the GitHub way as a published release from a stand-in for GitHub (the candidate tagged and signed by a throwaway key, its checksum committed on top), and requires the root to end as it started; it refuses a tree with uncommitted changes, so it runs after a commit that touches `packaging/`, before the push. `cargo run -p odc-pkg-test -- --repo . --work target/pkg-work --export <dir>` runs the same test and also copies the packages it built to `<dir>`: the real install on the development PC uses them (Phase 11, Task 7). With `--published vX` it builds release `vX` as published instead (Phase 13): it refuses unless GitHub has the signed tag on `main` and `main`'s PKGBUILD builds it with the release's checksum, then clones GitHub as a user does, imports the release key from `packaging/arch/keys/pgp/`, builds with `makepkg -si` and makes the candidate's install and uninstall checks; `--previous vW` first builds and installs `vW` from its own tag, then checks the upgrade; `--aur` (from `v1.0.0`) builds from the AUR's repository, which must hold exactly FILES.md's AUR files, each as `main` has it. It needs arch-install-scripts, subordinate IDs and the network, takes about ten minutes, and changes nothing on the PC. `--only fresh-install --package <file>` (Phase 13) installs `<file>` afresh on this PC, for the alpha and before the beta and `v1.0.0`: as the owner it refuses unless the package is installed, its service is connected to the cooler, no other program of the owner's holds the cooler and the file is an OpenDeepCool package, and keeps the settings; then one `pkexec` step, which the owner approves with the password, takes the test access away (`odc-dev remove-root`), runs `pacman -R`, checks nothing of the package is left, installs a copy of the file made in `/run/odc-e2e-fresh-install/` (removed at the end), checks nothing is on, runs `opendeepcool-boot on`, checks the service is active and gives the test access back (`odc-dev test-access-root`); then, as the owner, it starts the sound helper in the session, sets the kept settings again and compares them. The group's membership takes effect at the next login. `--require` names what must run real on this PC (the list is in `docs/local/`). While the dev service runs, `--only device` and `--only display` hold a test session that releases the cooler, and the service takes it back afterwards. Never with the research rig running.
