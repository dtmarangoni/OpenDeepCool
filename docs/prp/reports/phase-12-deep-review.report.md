# Phase 12 report: the deep review

Phase 12 had seven specialists review the whole project, one after another, against each technology's official documentation. Each fixed what it could justify and committed its own work. The orchestrator then assessed how their changes fit together and ran every check on the final code. The owner's guideline (`docs/prp/final-deep-review-guideline.md`) and the [plan](../plans/phase-12-deep-review.plan.md) set the process. The [tracking file](../deep-review/deep_review_tracking.md) records each step, commit and check.

- **When:** 2026-11-25 to 2026-12-16. The phase paused after Sub-phase 8, at the owner's request on 2026-12-02, and resumed on 2026-12-04.
- **Where:** the branch `phase-12-deep-review`, from `a27d4fa`. Nothing was pushed during the phase. The owner signed it off on 2026-12-16, and the branch was pushed then ([Sign-off](#sign-off)).
- **Size:** 157 commits before this report: 74 that change code, tests, the build or CI (43 `fix`, 14 `test`, 9 `refactor`, 5 `build`, 3 `ci`) and 83 documentation commits. The whole phase changed 183 files; the design's mockup pictures and the review reports are a large part of the lines. The report and the sign-off added seven more: one `ci`, one `test` and five documentation commits, this report's last update among them.

## Overall assessment

OpenDeepCool is in good shape for its alpha (Phase 13).

- **No serious defect was found.** The seven specialists raised 119 findings: none Critical, none High, 18 Medium, 95 Low and 6 for information. Every finding the specialists could justify was fixed in its own commit, with a test that failed first where code changed. The rest are notes or choices the owner's decisions settle, listed below.
- **Each specialist's verdict, in their own words:**
  - architecture: "The architecture is sound";
  - security: "OpenDeepCool's security design is strong, and it is built as designed";
  - Rust: "careful and idiomatic";
  - Arch Linux: the packaging is "careful and close to Arch's guidelines";
  - clean code: "clean and well structured";
  - UI/UX: the settings app "is well built for its brief";
  - code review: "The code is careful, and the phase's 90 commits did what their messages say".
- **Everything passes on the final code.** Every check the repository has ran without a password on `6c9a8d1`, and the checks on the real cooler ran in the owner's sitting on the package built from it. All passed (section [Final validation](#final-validation)).
- **The tests grew with the fixes:** 751 workspace tests at the start, 867 at the final validation and 869 after the sign-off's fix; 181 display tests of the settings app, 281 now.
- **CI passed at the sign-off** on GitHub's Arch containers, after one fix of a test that failed only there (issue 11).
- **What is left:** recommendations for Phase 13 and later. No issue is open, and no question is waiting for the owner.

## The acceptance criteria

The guideline's section 9, each with its evidence:

| Criterion | Evidence |
|---|---|
| All 11 sub-phases addressed | The tracking file's table: Sub-phases 1 to 10 `COMPLETED` or `COMPLETED_WITH_ISSUES` (each with issues the later sub-phases closed); Sub-phase 11 is this report |
| All seven subagents done | Sub-phases 2 to 8, one specialist each, strictly one after another. Corrections went back to the specialist who owned the work (plan D10) |
| All seven reports created | [Architecture](../deep-review/architecture-review.md), [security](../deep-review/security-review.md), [Rust](../deep-review/rust-review.md), [Arch Linux](../deep-review/arch-linux-review.md), [clean code](../deep-review/clean-code-review.md), [UI/UX](../deep-review/ui-ux-review.md), [code review](../deep-review/code-review.md); each has the guideline's twelve sections |
| Every justified improvement implemented and committed | Section [Implemented improvements](#implemented-improvements); what wasn't changed, and why, is in [Deferred recommendations](#deferred-recommendations) |
| Integration assessed | Sub-phase 9 ([the log](../deep-review/deep_review_tracking.md#sub-phase-9-the-cross-phase-integration-assessment-from-2026-12-04)): conflicts, duplicates, regressions, unresolved findings and documents against code; its corrections were made by the owning specialists |
| Final validation performed and documented | Sub-phase 10 ([the log](../deep-review/deep_review_tracking.md#sub-phase-10-the-final-validation-and-regression-testing-from-2026-12-16)) and section [Final validation](#final-validation) |
| The tracking file accurate | The orchestrator checked each agent's work against the rules before recording it (plan D10). Every commit of the phase is named in the tracking file: a comparison of `git log a27d4fa..` with the file found all 163 before its sign-off update, which names itself as "this file's update" |
| Remaining issues and recommendations documented | Sections [Unresolved issues](#unresolved-issues), [Deferred recommendations](#deferred-recommendations) and [Checks that could not run](#checks-that-could-not-run) |
| The final report complete | This report |

## Findings by specialist

| Sub-phase | Specialist | Report | Findings | Medium | Low | Info | Questions for the owner |
|---|---|---|---|---|---|---|---|
| 2 | Software architecture | [`architecture-review.md`](../deep-review/architecture-review.md) | 14 (ARC-01 to ARC-14) | 3 | 11 | 0 | Q1 to Q3 |
| 3 | Software security | [`security-review.md`](../deep-review/security-review.md) | 16 (SEC-01 to SEC-16) | 2 | 14 | 0 | Q4 to Q7 |
| 4 | Rust | [`rust-review.md`](../deep-review/rust-review.md) | 19 (RST-01 to RST-19) | 1 | 18 | 0 | Q8 |
| 5 | Arch Linux | [`arch-linux-review.md`](../deep-review/arch-linux-review.md) | 16 (ARL-01 to ARL-16) | 3 | 13 | 0 | Q9, Q10 |
| 6 | Clean code and design patterns | [`clean-code-review.md`](../deep-review/clean-code-review.md) | 15 (CLN-01 to CLN-15) | 1 | 14 | 0 | None |
| 7 | UI/UX (the designer, then its implementer) | [`ui-ux-review.md`](../deep-review/ui-ux-review.md) | 27 (UIX-01 to UIX-27) | 5 | 16 | 6 | Q-UIX-1 to Q-UIX-6 (Q-UIX-5 as Q13, Q-UIX-6 as Q15) |
| 8 | Independent code review | [`code-review.md`](../deep-review/code-review.md) | 12 (CRV-01 to CRV-12) | 3 | 9 | 0 | Q11, Q12, Q14 |
| | **All** | | **119** | **18** | **95** | **6** | |

No specialist found anything Critical or High. Each report's section 5 gives every finding with its evidence, and its section 8 what was done.

## Resolved issues

The tracking file's outstanding-issues table holds eleven issues, all closed:

| # | Issue | How it was resolved |
|---|---|---|
| 1 | The checks on the real cooler need the owner's password | Run in the owner's sitting on 2026-12-16, all passed (plan D1) |
| 2 | Configuration comments named Releases as Phase 12 | Corrected in `48c8e38` and `e9b60e8` (plan D6) |
| 3 | Nine findings needed the owner's decision first | Answered on 2026-12-04 (plan D14) and built in Sub-phase 9 by the owning specialists |
| 4 | Four CI changes only CI's Arch container proves: clippy with `--all-features` (RST-03), the launcher-entry check with `desktop-file-utils` named (ARL-05), the documentation step (Q8), and checkouts without a token with `--locked` cargo commands (Q7) | CI's run 49859994992 at the sign-off passed them all |
| 5 | The documentation build failed with warnings as errors (`47dd9be`) | Fixed in `de55170` (CRV-06); since `aee95b5` the commit guard and CI build the documentation that way |
| 6 | The focus ring was drawn around every box holding the focused control | Fixed in `2a644ac` and `12dfc03` (D69) |
| 7 | The package test left pacman's downloads in `/tmp` | Fixed in `a9ee8b3` (ARL-15) |
| 8 | A sentence of `docs/spec/dbus.md` didn't hold for every failed call's journal line | `68af156` (SEC-16, a failed `RotateScreen()` now writes its line) and `22e9545` (the sentence) |
| 9 | A specialist's deliberately failing test runs left 18 folders in `/tmp` | Removed by the same agent; no code change |
| 10 | The PRD's System Footprint didn't name the license folder and file | `67b3192`, the row, from the Arch Wiki's PKGBUILD article |
| 11 | CI's first run at the sign-off failed one test from Phase 11: the test rewrote a fake temperature in place, and a read in between cost the sensor registry its source until its 5 s scan | `eee4082`: the test kit's `FakeTree::replace` writes the new reading beside the file and renames it over it; CI's next run passed |

The questions put to the owner are all answered:

| Questions | Answered | Plan decision |
|---|---|---|
| Q-UIX-1 to Q-UIX-4 (the system theme shown as it is; alignment; chosen items drawn as Omarchy draws each kind) | 2026-12-01 | D12, D13 |
| Q1 to Q14 | 2026-12-04, all as recommended | D14 |
| Q15 (an Omarchy theme's alphas and the user's own `shell.toml`) and Q12 put again | 2026-12-15 | D15 |
| Q12 a third time: no GTK issue | 2026-12-16 | D16 |
| Q16 (the CPU's temperature bursts in the final run) | 2026-12-16: record it, no more runs | The tracking file |

## Unresolved issues

None. Issue 4, the checks only CI could prove, closed at the sign-off, when CI's run 49859994992 passed them all ([Sign-off](#sign-off)). No question waits for the owner.

## Implemented improvements

Grouped by what they change. Each commit is one coherent change; the reports give the evidence.

**The display service: reliability and security**
- A polkit check that doesn't answer within 5 s refuses the call instead of waiting for good (`a3b489a`). A caller whose checks never answer holds up no other caller (`7792d12`).
- The watchdog restarts the service when its D-Bus side stops (`135f579`). A lost bus ends the service with an error line and a failure exit, not a panic (`20dcf9e`).
- `AttachAudio()` asks polkit before it says whether a Music mode is shown (`6b49644`). `Watch()` and `WatchFrames()` refuse a caller whose user the bus doesn't give (`e58c767`).
- A refused account gets one journal line a minute instead of one per call (`f5d5f84`). A failed `RotateScreen()` writes its line, as every setter does (`68af156`).
- A power counter above its own range starts a new interval instead of stopping the service (`6c72ab2`). The engine's tick count no longer stops the service after 2^32 ticks (`4589c88`).
- The GPU-rank helper keeps the shared state folder at 0700 (`a5b4e3f`).
- Every line of a panic reaches the journal at critical priority, in the service and the helpers (`5ab1ecd`, `dafc492`). A `READY=1` that systemd doesn't get leaves a journal line (`a4204aa`).

**The repository's guard, CI and supply chain**
- The commit guard now checks message lines that start with `#`, file names, pushed branch and tag names, a file replaced by a link, and commits that only remove code or a spec file. It runs the full checks for every document the tests read (`adb9ce4`, `48ece20`, `4083141`, `2e7853c`, `140e94d`).
- `cargo deny` reports unmaintained and unsound crates anywhere in the graph again (`ddabef9`).
- CI's checkouts keep no token, and its cargo commands use `Cargo.lock` as committed (`2c6efff`). Clippy lints the settings app's display tests (`ed87eec`). The guard and CI build the documentation with warnings as errors, private items included (`aee95b5`).
- The workspace names each shared dependency once, builds zbus without unused features, and its lints say why code is unsafe or allowed (`303a09c`, `69f7463`, `c914acd`).

**The Arch package**
- The package depends on graphene, a library the settings app links (`caf3e9b`). The PKGBUILD names the programs its `check()` needs (`0b2327a`).
- The package test runs namcap on the package it builds, and checks the launcher entry and the icon against their specifications (`ceaed86`, `c6fe535`).
- The uninstall and `odc-dev teardown` give the cooler's device node back to root before the group goes (`bc8672e`, `aaf801b`).
- The package test downloads into its own cache, never `/tmp`, and fails when pacstrap fails (`a9ee8b3`, `b2d5d00`, `78cdac7`).
- A test holds the settings app's bug report to every program the package installs, so it lists each one's crashes (`b777bd2`). The PRD's System Footprint names every installed path (`67b3192`).

**Architecture and code structure**
- A test fails when a shipped program links a crate outside the product's own (`406ed67`). The app's fake service is checked against the D-Bus contract (`b4841f2`).
- Every value the cooler shows is drawn by its own metric's rule, from one source (`47dd9be`, `822402a`).
- The service's sensor port builds on the readings port; the frames and levels reach the D-Bus side through one kind of tap; the locks go through one helper; the D-Bus side writes each repeated step once (`4088766`, `1574f4a`, `467dca5`, `300b109`).
- Three lookups that only a bug could fail can't fail at all (`d2951ad`).

**The settings app**
- Scales, tooltips, the open list and scrollbars draw in the theme's colours (`e038b47`, `e37e98a`).
- Linked toggles round only their outer corners; row titles line up with the text beside them; a long reason, notice or label no longer widens its column (`7039ef3`, `b688ad8`, `14788c6`).
- Screen readers hear "Refreshed", the cooler banners and a lost reading. Rotation and the unit are named groups, and the dimmed Use system theme switch says why it is dimmed (`a893ace`, `42d9d43`).
- The focus ring is drawn on the focused control alone (`12dfc03`).
- Under an Omarchy theme, the app follows Omarchy's own shell (`526e532`, `49f044c`, `da7e14b`, `3c72d72`, `b90b019`, `1786c3f`, `2cb8d28`, `8616992`, `d84b063`):
  - a chosen tile and toggle look as Omarchy draws each kind;
  - `shell.toml` is read with every colour form and reference Omarchy's shell takes;
  - missing keys fall back as Omarchy's shell does, and its alphas are read and clamped the same way;
  - the user's own `~/.config/omarchy/shell.toml` is merged over the theme's and followed live;
  - the theme's files are read without blocking, at most 1 MiB, each refusal named.
- A refusal's words follow logind's view of the session (`3b59f56`).
- The app's client never stalls behind frames (`b02ba0d`), and the app never asks GTK to announce where GTK would crash (`dfb4308`).
- The stylesheet lost a rule no widget could match (`7fa2584`).
- A picture of every page and state, each with its pixel checks, in both own themes and two Omarchy-like ones (`8d73282`, `f54617e`).

**Test hygiene**
- Three tests remove their scratch folders when they pass, and the test kit's private buses end with the thread that started them (`f4b0770`, `a22a397`).
- Three tests were made robust: the app's fake service can answer late (`0d13a70`); the sound helper's counting tests count from its first try (`c93b5df`); a frame watcher's refusal test no longer races its first readings (`8fb1f69`).

## Deferred recommendations

Not done in this phase, each with its reason. None is a defect.

**For Phase 13 (Releases)**
- **Before the first tag is announced:** fill the PKGBUILD's `validpgpkeys` and the checksum (SEC-13). The package test's signed-tag checks already cover the mechanism.
- **If package size matters:** measure `lto = "thin"` and `codegen-units = 1` (ARL-10).
- **If Arch-based distributions hold systemd back:** a `systemd>=257` floor in `depends` (ARL-12).
- **At the first real uninstall:** check that the cooler's node is back to `root:root` 0600 after `pacman -R` (ARL-02). A test of the remove script proves the step with a fake node.
- **When a GTK release fixes the announcement crash:** GTK fixed it on its main branch on 2026-12-09 (`209d46ff`), in no release yet. Once a release with the fix is the oldest GTK a user can have, the app's guard (`gtk_announces` in `crates/odc-app/src/ui/window.rs`) can drop its check for GTK's test context. Its `GTK_A11Y=none` check stays, since GTK still gives no context there. The owner decided not to open a GTK issue (plan D16).
- **The end-to-end run of the app could listen for announcements** (Q14). The in-process display test `announce_atspi` already proves a screen reader hears them.
- **GitHub's workflow dependency lockfile** (the security review, at the sign-off). GitHub now documents `.github/workflows/actions.lock`, made by the `gh actions-lock` extension, which records each action's tag, commit and repository, and calls it "the strongest protection available", one that "supersedes SHA pinning". Adopting it would change AGENTS.md's sign-off rule on pinned actions and add a GitHub CLI extension on the development PC, so it is the owner's decision, to weigh with the releases.

**Small code and test notes, left by the specialists' judgement**
- The service checks its watchers one after another: with a polkit that answers no one, a round of n watchers takes n × 5 s. Concurrent checks would bound it (architecture).
- A cast on a reading's path could be a `try_from` (RST-13); the dev call's names could be sorted (RST-16); the unpublished crates' API notes (RST-17).
- Long functions, small duplicates that only a new crate could share, a port with one adapter, a theme card's flags, the end-to-end tool's hand-kept usage lists: left as they are (CLN-11 to CLN-15; the code review found no defect in CLN-12 and CLN-15).
- Two edge cases of the commit-message check (CRV-09); a dev-interface `ReleaseCooler()` that can wait after its caller leaves (CRV-10); a test that dies leaves its empty bus folder in `/tmp` (CRV-12).
- Two tests read a file that a fake program writes meanwhile, the kind of race behind issue 11, though neither has failed and neither file is a sysfs or proc file (the Rust review, at the sign-off): the sound helper's fake `pw-record` writes its log line in pieces (`crates/odc-audio/tests/helper.rs`), and the music check's fake helper writes its PID in place (`crates/odc-e2e/tests/music_tools.rs`). One `write_all` of the whole line, and a PID written beside and renamed, would close them.
- The settings and ranking files are checked by path, then opened by path: revisit if another account ever gets write access to the state folder (SEC-09, RST-10). The development PC's root steps trust the owner's checkout (SEC-11).
- No shadow stack or indirect branch tracking (ARL-11), the icon only as SVG (ARL-13), the dev copy's drop-ins (ARL-14): notes.
- The display tests print GTK lines while their checks pass. These are four `gdk_seat_ungrab` criticals (`config_page.rs`), because the headless weston has no seat, and six portal warnings (`theme_choice.rs`), because the tests' fake portal serves only the Settings portal. A seat in the test compositor, or the two portals in the fake, would silence them.
- The upstream defects behind ARL-15 and ARL-16 (libalpm's `TMPDIR` check, `pacstrap -N`'s exit status on failure): whether they are reported upstream is unverified, and the package test no longer depends on either. Reporting them is the owner's call.

**Documentation wording, for the next round of each document's owner**
- The design and the spec's Theme line say the settings app's lines go to "the journal". The app writes them to its standard error (`eprintln!` in `crates/odc-app/src/main.rs`), with no journal writer of its own. They reach the user's journal only when the desktop's launcher connects that stream. "Its standard error" is the exact wording.
- A failed call's journal line says "refused", and so does the minute's count, as since Phase 7. A failure isn't a refusal; the wording could say so.
- The UI/UX report's Appendix B gives pair 12, the unlit dot, blended unrounded, while the preview draws it rounded per channel. With the rounded colour, five stock themes' figures move one step in the last digit, none near 3:1. Which figure to give is the designer's choice.
- The design's "What Omarchy does, read on 2026-11-22" names folders of Omarchy's own package. They are the same on every Omarchy system and say nothing about the owner's PC, so rule 10 needs no change there.

**Left as they are by the owner's decisions**
- Under an Omarchy theme, the app shows the theme's colours, transparency and opacity as the theme gives them, even where a contrast falls under WCAG's figures in some stock themes (plan D12; UIX-01 to UIX-03, UIX-16, UIX-17).
- The live tiles' motion has no pause control, which knowingly leaves WCAG 2.2's criterion 2.2.2 unmet (Phase 11a's D5; UIX-18).
- A watcher that fails its check keeps its slot, for a one-seat PC (Q6, SEC-10).

**After v1, as the design says:** a typeface of the app's own, and a setting for where the theme comes from.

## Checks that could not run

Each is reported as not executed, never as passed:

- **A boot:** never tested by booting, by the owner's rule. The start check reads the running service's own start instead, and passed.
- **The GPU drivers the development PC doesn't have:** checked through fakes only, in the in-process tests and the end-to-end run.
- **The real uninstall of the cooler's node** (ARL-02): at the next real `pacman -R` (Phase 13).
- **A real loss of the window's focus, and tooltips' pixels:** the headless compositor has no seat, and no check hovers. Both are settled by GTK's source (the code review's Appendix A), not by pixels.
- **Two behaviours on Omarchy's side,** both unverified, and neither used by a stock theme:
  - what Omarchy's shell draws for a missing control border whose state colour has an alpha of its own;
  - whether it sees an edit of a `shell.toml` that is a link.
- **`odc-e2e --attended`:** optional, for the owner to watch; not run.

## Final validation

**Without a password** (2026-12-16, on `6c9a8d1`), compared with the baseline (`a27d4fa`):

| Check | Baseline | Final |
|---|---|---|
| `cargo build --workspace` | Passed | Passed |
| `cargo test --workspace` | 751 passed, 6 ignored, 116 suites | 867 passed, 0 failed, 6 ignored, 119 suites |
| Clippy, format | Passed (clippy then without `--all-features`) | Passed, clippy with `--all-features` |
| The documentation, with warnings as errors | Not checked | Passed, public and private |
| Kernel structures, udev rules, commit history | Passed | Passed (the history: 547 commits) |
| `cargo deny check` | Passed, three warnings | Passed with and without `--locked`, no warning |
| The settings app's display tests | 181 passed, 1 ignored | 281 passed, 0 failed, 1 ignored, 24 suites |
| Layer 2: the protocol and the drawing | Passed | Passed: 210,221 captured messages, 0 mismatches; the drawing's four suites |
| End to end: GPU ranking, sensors | 6 of 6, 11 of 11 | 6 of 6, 11 of 11 |
| End to end: the app against the fakes | 30 of 31 (`app_real` deferred) | 31 of 32 (`app_real` deferred) |
| End to end: the package | 26 of 26 | 27 of 27, and 28 with the export |

**In the owner's sitting** (2026-12-16, 11:19 to 11:56, three passwords), on the package built from `6c9a8d1`:

| Step | Result | Phase 11a's sign-off |
|---|---|---|
| The package reinstalled | 41 files, 0 altered; the settings kept | 41 files, 0 altered |
| The full end-to-end run on the cooler, with the dev interface | 236 of 236; the frame interval's mean 100.001 ms, inside the PRD's 99.98 to 100.06 ms; the music delay's median 49.6 ms; `app_real` passed | 234 of 235 (a stray sound); 100.000 ms; about 50 ms |
| The 10-minute baseline | 0.21 % of one core (the PRD's Phase 7 reference: 0.21 %), peak memory 5.9 MiB | 0.17 %, 5.9 MiB |

- After each run, the dev interface was gone, the service ran as packaged, the owner's settings were as before, and no core dump or test file was left.
- The baseline's difference from Phase 11a is the sensor thread's. The same build's sensor check measured 0.070 % and 0.100 % of one core on the same day, so it reads as the PC's state, not a change.
- The CPU's temperature, read once a second by a separate sampler: the tests' own load stayed under its 50 °C stop. Short bursts of up to 62 °C came during checks that put no load on the CPU, and the PC showed the same kind of burst with no test running. The owner chose to record it and run nothing more (Q16).

**On GitHub's CI, at the sign-off** (2026-12-16, Arch containers):

| Run | Commit | Result |
|---|---|---|
| 49850100396 | `63713c7` | `ui` and `privacy` passed. `test` failed one test, the CPU load's stop test (issue 11) |
| 49859994992 | `023d800`, with issue 11's fix | All three jobs passed: the dependency audit, format, clippy with `--all-features`, the documentation, 869 workspace tests passed with 0 failed and 6 ignored, the udev rules; the display tests 281 passed with 1 ignored; the app's run through AT-SPI 31 passed (`app_real` needs the service, which CI doesn't have); every commit's identity |

## Notes on the process

- Seven problems came up during the phase and the sign-off, and are recorded as issues 5 to 11, each fixed by a commit (issue 9 needed none) and proven by a rerun.
  - From plan D10 (owner, 2026-11-26), a failure or regression in a specialist's work went back at once to that same specialist, or to a new agent of its specialty when it couldn't be resumed.
  - The one found before D10, the documentation build (issue 5), stayed with the code review, as D10 says, and was fixed in Sub-phase 8.
- The orchestrator changed no code (plan D5). Its own commits are the phase's documents.
- Several agents stopped at usage limits. Each was resumed, or replaced by a new agent of its specialty, after a check that nothing was left half done.
- The development PC's system packages were updated during Sub-phase 9, so Sub-phase 10 ran every check against the new packages. Omarchy's stock themes changed meanwhile: one was replaced, and the design's counts date the change.
- During the sitting, a command the orchestrator used to record the state included a stray `sudo -n true`. It changed nothing and was refused, leaving one line in the system journal. The owner was told at once.
- At the sign-off, the orchestrator's first push named the repository's address instead of its remote. The commit guard's pre-push check then had no remote-tracking branches to leave out, checked the whole history, and refused the push at `311871e`, the October shell guard, whose own list of DeepCreative patterns matches the check. Nothing was pushed, and the push through the named remote went through.
- CI's first run at the sign-off found a fault that no recorded run on the development PC had shown (issue 11): a test wrote a fake reading in place, and on a busier runner a read could land between emptying the file and writing it. The test kit now replaces such a file whole.

## Sign-off

The owner signed Phase 12 off on 2026-12-16 (AGENTS.md, How to work):

1. **CI's pinned actions:** `actions/checkout` was at its newest release, v7.0.1. `jdx/mise-action` moved from v5.3.0 to v5.6.2, its newest, published that day (`7fb2538`; the security review's check, `63713c7`).
2. **The push and CI:** the branch was pushed at `63713c7`. CI's run 49850100396 failed one test (issue 11), which the Rust specialist fixed (`eee4082`, `023d800`). CI's run 49859994992 on `023d800` passed all three jobs, which closed issues 4 and 11.
3. **The records:** this report, the tracking file, the PRD's Phase 12 row (`complete`, with `-` in the PR column) and the README's phase list were updated in one commit.
4. **`main`:** fast-forwarded to the branch once CI passed on that commit.
