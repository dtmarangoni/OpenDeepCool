# Phase 12, the deep review: tracking

The central record of Phase 12 ([PRD](../prds/opendeepcool-lp360.prd.md#implementation-phases)), kept by the orchestrator (plan D5). It is updated after each sub-phase is complete and before the next starts. The process is the owner's [guideline](../final-deep-review-guideline.md), mapped onto the project's rules by the [plan](../plans/phase-12-deep-review.plan.md) and its [solution review](../solution-reviews/phase-12-deep-review.review.md).

Status values: `PENDING`, `IN_PROGRESS`, `COMPLETED`, `BLOCKED`, `COMPLETED_WITH_ISSUES`.

## Overall status

| Item | Value |
|---|---|
| Overall status | `IN_PROGRESS` |
| Current sub-phase | 6, clean code and design patterns: in progress since 2026-11-26 (Subagent 3) |
| Branch | `phase-12-deep-review`, from `main` at `a27d4fa`; not pushed (the guideline, section 7) |
| Baseline commit | `a27d4fa` (Phase 11a complete) |
| Started | 2026-11-25 |
| Final report | `docs/prp/reports/phase-12-deep-review.report.md` (Sub-phase 11) |

## Sub-phases

| # | Sub-phase | Objective | Agent | Status | Started | Completed | Report | Commits | Validation |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Initial assessment | Understand the project, preserve the owner's changes, establish the baseline, set up the phase and this file | Orchestrator | `COMPLETED` | 2026-11-25 | 2026-11-25 | This file; the plan; the solution review | `a77635d` (the phase's documents and this file's first version); `113ad8f` (this file: Sub-phase 1 closed with the package test's baseline) | [Baseline](#baseline-sub-phase-1-at-a27d4fa) |
| 2 | Software architecture | Structure, boundaries, dependencies between crates, data flow, failure handling, coherence of design and documents | Subagent 1, software architecture | `COMPLETED_WITH_ISSUES` (three findings wait for the owner: [questions](#questions-for-the-owner) Q1–Q3) | 2026-11-25 | 2026-11-25 | [`architecture-review.md`](architecture-review.md) | `406ed67`, `b4841f2`, `140e94d`, `265f257`, `26a77f9`, `436eb51`, `41ad70d`; the report `5bd9fab`; this file's update `cb18d0b` | Workspace tests 753 passed, 0 failed, 6 ignored (the baseline's 751 and 2 new); build, clippy, fmt, udev, guard history (403 commits) passed; deny passed with the baseline's 3 warnings; weston tests 181 passed, 1 ignored; `--only app` 30 of 31 (`app_real` deferred, as at the baseline); package 26 of 26 on `41ad70d`. Rerun by the orchestrator on `5bd9fab`: `cargo test --workspace` 753 passed, 0 failed, 6 ignored, 116 suites |
| 3 | Software security | Privilege boundaries, D-Bus and polkit, the root helpers, sandboxing, input validation, supply chain, privacy | Subagent 2, software security | `COMPLETED_WITH_ISSUES` (four more findings wait for the owner: [questions](#questions-for-the-owner) Q4–Q7) | 2026-11-25 | 2026-11-25 | [`security-review.md`](security-review.md) | `6b49644`, `7792d12`, `6c72ab2`, `a5b4e3f`, `ddabef9`, `adb9ce4`, `48ece20`, `99ab7eb`; the report `eadd3bc`; this file's update `9ee01d2` | Workspace tests 760 passed, 0 failed, 6 ignored (753 and 7 new); build, clippy, fmt, udev (2 of 2), guard history (413 commits) passed; deny passed with no warning (the baseline's 3 are gone, SEC-01); `--only sensors` 11 of 11; `--only gpu-rank` 6 of 6; package 26 of 26 on `99ab7eb`; `systemd-analyze security --offline` 0.4, 0.4 and 0.6, as before. Not run, their inputs untouched: layer 2, the bindings check, the weston tests, `--only app`. Rerun by the orchestrator on `eadd3bc`: `cargo test --workspace` 760 passed, 0 failed, 6 ignored, 116 suites; clippy and `cargo deny check` passed, no warning |
| 4 | Rust best practices | Idiom, API design, error handling, `unsafe`, lints, tests, workspace configuration, against the official Rust documentation | Subagent 7, Rust | `COMPLETED_WITH_ISSUES` (one more finding waits for the owner: [questions](#questions-for-the-owner) Q8) | 2026-11-25 | 2026-11-25 | [`rust-review.md`](rust-review.md) | `48c8e38`, `5ab1ecd`, `a4204aa`, `f8d284c`, `d2951ad`, `303a09c`, `69f7463`, `c914acd`, `ed87eec`, `4589c88`; the report `959349c`; this file's update `7f0591f` | Workspace tests 765 passed, 0 failed, 6 ignored (760 and 5 new); build, clippy (with `--all-features` since `ed87eec`), fmt, udev (2 of 2), the bindings check and the guard history passed; `cargo doc` with no warning (14 before); deny passed, no warning; layer 2, protocol 1 of 1 and drawing 5 of 5; `--only gpu-rank` 6 of 6; weston tests 181 passed, 1 ignored; `--only app` 30 of 31 (`app_real` deferred, as at the baseline); package 26 of 26 on `4589c88`. Not run, its input only a comment: `--only sensors`. Rerun by the orchestrator on `959349c`: `cargo test --workspace` 765 passed, 0 failed, 6 ignored, 118 suites; clippy with `--all-features`, fmt, `cargo deny check` (no warning), `cargo doc` with warnings as errors (public and private items) and the guard history (426 commits) passed |
| 5 | Arch Linux best practices | PKGBUILD, install script and hooks, units, sysusers, udev, polkit, D-Bus policy, file layout, against the Arch Wiki and Arch's package guidelines | Subagent 6, Arch Linux | `COMPLETED_WITH_ISSUES` (two more findings wait for the owner: [questions](#questions-for-the-owner) Q9–Q10) | 2026-11-26 | 2026-11-26 | [`arch-linux-review.md`](arch-linux-review.md) | `caf3e9b`, `ceaed86`, `0b2327a`, `e9b60e8`, `3d248b5`, `559b24e`, `c6fe535`; the report `a73b366`; this file's update is listed in the next | Workspace tests 770 passed, 0 failed, 6 ignored (765 and 5 new); build, clippy with `--all-features`, fmt and udev (2 of 2) passed through the guard at every commit; package 27 of 27 on `c6fe535` (26 at the baseline; the new check runs namcap on the built package: no error, 10 warnings, each explained); deny passed, no warning; the guard history (435 commits) passed; `namcap PKGBUILD`, shellcheck, `.SRCINFO` against `makepkg --printsrcinfo`, `systemd-analyze verify` and `desktop-file-validate` clean; `systemd-analyze security --offline=true` 0.4, 0.4 and 0.6, as before. Not run, their inputs untouched: layer 2, the bindings check, the weston tests, `--only app`, `--only gpu-rank`, `--only sensors`. Rerun by the orchestrator on `a73b366`: `cargo test --workspace` 770 passed, 0 failed, 6 ignored, 118 suites; clippy with `--all-features`, fmt, `cargo deny check` (no warning), the guard history (436 commits), `udevadm verify` (2 of 2), `namcap PKGBUILD`, shellcheck, `desktop-file-validate` and the `.SRCINFO` comparison passed |
| 6 | Clean code and design patterns | Modularity, reuse, duplication, naming, size, abstractions and patterns | Subagent 3, clean code and design patterns | `IN_PROGRESS` | 2026-11-26 | | [`clean-code-review.md`](clean-code-review.md) | | |
| 7 | UI/UX | The settings app's usability, accessibility, consistency and polish, through the design first | Subagent 5: the `ui-ux-designer` agent, then its implementer (plan D7) | `PENDING` | | | [`ui-ux-review.md`](ui-ux-review.md) | | |
| 8 | Independent code review | Logic errors, edge cases, regressions and missed opportunities across the whole project, including Sub-phases 2–7 | Subagent 4, code review | `PENDING` | | | [`code-review.md`](code-review.md) | | |
| 9 | Cross-phase integration assessment | Conflicts, duplicates, unintended interactions, regressions, unresolved findings, documents against code | Orchestrator; corrections by the owning specialist | `PENDING` | | | This file | | |
| 10 | Final validation and regression testing | Every check the repository supports, compared with the baseline; the owner's one password sitting (plan D1) | Orchestrator; corrections delegated | `PENDING` | | | This file | | |
| 11 | Final report and handover | The final report, this file closed, the open issues and recommendations | Orchestrator | `PENDING` | | | [Phase 12 report](../reports/phase-12-deep-review.report.md) | | |

## Baseline (Sub-phase 1, at `a27d4fa`)

**The project:** OpenDeepCool drives the DeepCool LP360's 14×14 display on Arch Linux and Arch-based systemd distributions. It is a Rust 2024 workspace of 21 members: 16 crates (the protocol, the device, the metrics, the sensors, the renderer, the D-Bus contract, the service, the GPU-rank helper, the boot switch, the sound helper, the GTK4 settings app, the dev manifest, and the test crates: end to end, the app's AT-SPI driver, the package test, the test kit) and 5 tools (the oracle, the guard, the dev setup, the bindings, the mockups). It has about 79,700 lines of Rust and 216 packages in its lock file. Its documents are the PRD, the spec (`docs/spec/`, with 30 expected-frame entries), the settings app's design (with 25 mockup files), the plans, the solution reviews and the reports. It is packaged as one Arch PKGBUILD, and CI runs in an Arch container.

**The owner's changes at the start:** only the guideline, untracked; it was committed unchanged with the owner's OK (plan D3). Nothing else was modified.

| Check | Command | Result | Time |
|---|---|---|---|
| Build | `cargo build --workspace` | Passed | 2 s (already built) |
| Layers 1 and 3 | `cargo test --workspace` | Passed: 751 passed, 0 failed, 6 ignored (the local differential tests, run below), 116 test suites | 131 s |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | Passed, no warnings | 1 s |
| Format | `cargo fmt --all --check` | Passed | 0 s |
| Kernel structures | `cargo run -p odc-bindings -- --check` | Passed | 1 s |
| udev rules | `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules` | Passed | 0 s |
| Commit history | `cargo run --locked -p odc-guard -- history` | Passed | 0 s |
| Dependency audit | `cargo deny check` (cargo-deny 0.22.1, plan D2) | Passed: advisories, bans, licenses and sources ok. Three warnings: the ignores for RUSTSEC-2026-0370, -0371 and -0372 in `deny.toml` match no crate any more | 1 s |
| The app's display tests | `cargo test -p odc-app --features weston-tests` | Passed: 181 passed, 1 ignored | 49 s |
| Layer 2, protocol | `cargo test -p odc-protocol --test differential_captures -- --ignored --nocapture` | Passed | 2 s |
| Layer 2, drawing | the four `odc-render` differential tests (AGENTS.md, Commands) | Passed | 6 s |
| End to end, GPU ranking | `cargo run -p odc-e2e -- --only gpu-rank`, this PC's GPU capability required (`docs/local/`) | Passed, 6 of 6: real where this PC has the device, through fakes otherwise | 1 s |
| End to end, sensors | `cargo run -p odc-e2e -- --only sensors`, this PC's sensor capabilities required (`docs/local/`) | Passed, 11 of 11; the sensor thread's work 0.070 % of one core | 25 s |
| End to end, the app | `cargo run -p odc-e2e -- --only app --require weston` | 30 of 31 passed. `app_real` failed: the packaged service runs without `--dev` (solution review P12-01; deferred to Sub-phase 10) | 140 s |
| End to end, the package | `cargo run -p odc-e2e -- --only package --require container`, on `a77635d` (the same code as `a27d4fa`; it needs a clean tree, P12-03) | Passed, 26 of 26: built the AUR way and the GitHub way with `check()`, the AUR builds alike byte for byte, installed and uninstalled both ways, the upgrade, signed tags, the root as before (`odc-pkg-test --export` adds a 27th check, the export) | 618 s |
| Real cooler: `--only device`, `display`, `service`, `music`, `app_real`, `baseline`, the full run | with `--dev-interface` | Not executed: each needs the owner's password (plan D1); they run in Sub-phase 10 | |

## Log

### Sub-phase 1: the initial assessment (2026-11-25)

- Read the guideline, `AGENTS.md`, `CLAUDE.md`, the PRD (phase table, Phases 11 to 12, Decisions Log), the conventions of the solution reviews, the end-to-end checks' probes and the package test's preconditions. Git: `main` = `origin/main` = `a27d4fa`, clean apart from the untracked guideline.
- Three conflicts between the guideline and the rules were put to the owner, who answered them (plan D1–D3): the password checks once at the end, cargo-deny for the owner's account, the guideline committed unchanged. The others follow from the rules (solution review P12-04 to P12-11).
- Created the branch `phase-12-deep-review`; installed cargo-deny 0.22.1 for the owner's account (plan D2; recorded in `docs/local/`).
- Ran the baseline above.
- Wrote this phase's documents, committed with this file's first version in `a77635d` ("docs: Phase 12, the deep review, with its plan, solution review and tracking file; Releases becomes Phase 13"): the guideline (unchanged), the PRD (the Phase 12 row and details, Releases renumbered to 13 in the living text, a Decisions Log row, two notes), the plan, the solution review and its row in the reviews' README, `AGENTS.md` (the layout's new folder; Phase 13 for the toolchain), the README (status, the phase list, install) and the two Phase 3 history notes.
- Ran the package test on `a77635d` once the tree was clean: 26 of 26 passed (above). Sub-phase 1 closed: every planned item is done, the owner's untracked file is preserved (committed unchanged), and nothing of the code, configuration or tests was changed.
- Sub-phase 2 started: Subagent 1 (software architecture), a general-purpose agent. Every specialist gets the same brief: the plan's assignment and checks, the project's rules (AGENTS.md, the owner's decisions, privacy, no system change, commits) and the report's twelve sections; it stays local because it names this PC's `--require` lists.

### Sub-phase 2: software architecture (2026-11-25)

- Subagent 1 reviewed the crates' split and dependencies, the boundaries, the service at run time, the app, the test architecture, the documents against the code, and the bottlenecks. Its verdict: the architecture is sound, with no bottleneck worth chasing. No Critical or High finding; 3 Medium and 10 Low (ARC-01 to ARC-13).
- **Fixed** in seven commits:
  - ARC-01 (`406ed67`): a packaging test now requires that the five shipped programs link only the product's eleven crates; AGENTS.md's layout says the testkit is never in a shipped program, not "only ever a dev-dependency".
  - ARC-04 (`b4841f2`): the settings app's fake service is compared with the D-Bus contract, as the real service is, through one shared reader (`odc_testkit::contract`).
  - ARC-02 (`140e94d`): the guard runs its checks for `music.md`, the parity checklist and the README, which the tests read (solution review P5-08's rule).
  - ARC-07 to ARC-10 (`265f257`, `26a77f9`, `436eb51`, `41ad70d`): stale text corrected: the Music modes' range, the PRD's Technical Approach, the app's flags in the README, the client's comment on zbus 6.

  Both new tests were shown to fail on a planted fault. The report is `5bd9fab`.
- **For the owner:** ARC-03, ARC-05 and ARC-06 ([questions](#questions-for-the-owner) Q1–Q3). **Left as notes:** ARC-11, ARC-12 and ARC-13 ([leads](#leads-for-the-specialists)).
- No product behaviour changed: the frames, the contract, the settings keys, the polkit actions, the installed paths and the pixels are as before. Only the guard behaves differently, running its checks for three more documents.
- **The orchestrator's verification:**
  - the eight commits are on the branch, the tree is clean and nothing is stashed;
  - every commit staged its files by path and went through the guard, with no `--no-verify`, amend, rebase, reset, stash or push;
  - every commit has the repository's identity and no attribution line;
  - the agent ran no system command: no `sudo`, `pkexec`, `pacman`, systemctl change, `odc-dev setup` or teardown, or `--dev-interface`;
  - the added lines name no driver, device, path or other fact about this PC;
  - the report has the guideline's twelve sections;
  - the guard's new list was checked against every document the tests read, and the one gap left is recorded in ARC-02;
  - `cargo test --workspace` was rerun on `5bd9fab`: 753 passed, 0 failed, 6 ignored, the same as the agent's.
- Sub-phase 3 started: Subagent 2 (software security), with the leads below.

### Sub-phase 3: software security (2026-11-25)

- Subagent 2 reviewed the threat model against what is built, the privilege boundaries, the three units' sandboxes, D-Bus and polkit, the code that runs as root (the GPU helper's `unsafe` included), input handling, files and permissions, privacy, the supply chain and the commit guard. Its verdict: the security design is strong and built as designed. No Critical or High finding; 2 Medium and 13 Low (SEC-01 to SEC-15).
- **Fixed** in eight commits:
  - SEC-01 (`ddabef9`, Medium): `deny.toml` sets the unmaintained and unsound scopes to every crate of the graph. Since cargo-deny 0.19 and 0.22, both covered only the workspace's direct dependencies by default, which is also why the baseline's three ignores matched nothing; the ignores stay, because they apply again.
  - SEC-02 (`adb9ce4`, Medium): the guard checks the lines of a message that start with `#`, which git keeps for `-m` and `-F` messages: in the hook up to git's scissors line, and recorded messages whole at push.
  - SEC-03 (`6b49644`): `AttachAudio()` asks polkit first, so a caller it refuses isn't told whether a Music mode is shown; a new test calls all 20 methods from a refused caller; `dbus.md` says so.
  - SEC-04 (`a5b4e3f`): the GPU-rank unit names `StateDirectoryMode=0700`, so its runs no longer set the shared state directory to systemd's default 0755.
  - SEC-05 (`6c72ab2`): an energy counter above its own range starts a new interval, with dashes, instead of an overflow that stopped the service; `sensors.md` says so.
  - SEC-06 (`48ece20`): the guard checks file names and the names of pushed branches and tags.
  - SEC-07 (`99ab7eb`, the baseline's lead): the Phase 11a report names this PC's devices by role; the agent found no other such slip in the committed documents.
  - SEC-14 (`7792d12`, the ARC-03 lead): a test proves that a caller whose polkit checks never answer holds up no other caller.

  Each fix's test or check was shown to fail before it. The report is `eadd3bc`; its Appendix A drafts the entry-points table's "Phase 12 update" (Q3), not applied.
- **For the owner:** Q4–Q7 are new (SEC-03's order, SEC-08, SEC-10, SEC-12); Q1 and Q2 carry new evidence (SEC-14, SEC-15); Q3's draft is ready. **Left as notes:** SEC-09 (an optional hardening, offered to the Rust specialist), SEC-11 (the accepted design for the development PC), SEC-13 (the release key waits for Phase 13).
- **Behaviour that changed**, each for a defect the report proves: a refused caller gets `NotAuthorized` from `AttachAudio()` outside the Music modes, where it got `AudioNotWanted`; an out-of-range energy counter shows dashes for a second instead of stopping the service; the state directory stays 0700; the audit and the guard refuse more. The frames, the contract's names, methods and errors, the settings keys, the polkit action ids and the installed paths are as before.
- **Q4 checked against the record:** a Phase 9 test comment credited the owner (2026-10-26) with refusing outside the Music modes "before polkit is asked". OV-05's Outcome and the Phase 9 plan's own citation give that decision as sound only in the Music modes; the order is one of the plan's implementation steps, and `dbus.md`'s rule from the same day says every call is checked with polkit and no remote or inactive session reads anything. The change follows the owner's rules, so Q4 only asks the owner to confirm.
- **Stopped once by the usage limit:** 12 minutes in, the account's usage limit ended the agent's run after 51 read-only tool calls and before any change: the tree was clean at `cb18d0b`, with no commit of its own. After the reset, about 2 h 40 min later, the same agent was resumed with its whole conversation: it checked `git status` first and went on from its last step. Nothing was lost; it re-read only a few files.
- **The orchestrator's verification:**
  - the nine commits are on the branch, the tree is clean and nothing is stashed;
  - every commit staged its files by path and went through the guard, with no `--no-verify`, amend, rebase, reset, stash or push in this repository; the guard refused one first attempt for formatting, which was formatted and committed;
  - the commands that look like exceptions ran in throwaway repositories in the agent's scratchpad (`git config`, a `--no-verify` commit and a push to a local bare repository), to show the old guard let a `#` line through; to build the old guard, the agent swapped its own uncommitted guard files with HEAD's and back, from copies in its scratchpad;
  - every commit has the repository's identity and no attribution line;
  - the agent ran no system command: no `sudo`, `pkexec`, `pacman`, systemctl change, `odc-dev setup` or teardown, or `--dev-interface`; its checks of this PC were read-only (`systemd-analyze security --offline`, `systemctl show`, `stat`, `getfacl`);
  - the added lines name no driver, device, path or other fact about this PC (the new tests' PCI address and listed values are fixtures);
  - the report has the guideline's twelve sections; the Phase 11a report, a completed phase's record, was changed only to remove the privacy slip, as the rules allow;
  - reruns on `eadd3bc`: `cargo test --workspace` 760 passed, 0 failed, 6 ignored, 116 suites, the same as the agent's; `cargo clippy --workspace --all-targets -- -D warnings` passed; `cargo deny check` passed with no warning.
- Sub-phase 4 started: Subagent 7 (Rust), with the leads below.

### Sub-phase 4: Rust best practices (2026-11-25)

- Subagent 7 reviewed every crate and tool against the Rust documentation: idiom and API design, error handling and every panic in shipped code, the `unsafe` code, numbers and casts, concurrency, the 100 ms tick (measured), the lints (about 130 candidates, each judged on its own), the workspace's dependencies and profiles, and the tests. Its verdict: the Rust is careful and idiomatic, no `.unwrap()` is left outside the tests, and the `unsafe` code is sound. No Critical or High finding; 1 Medium and 18 Low (RST-01 to RST-19).
- **Fixed** in ten commits:
  - RST-01 (`5ab1ecd`, Medium): every line of a panic reaches the journal at critical priority. The standard library writes a panic as two lines and the hook prefixed only the first, so `journalctl -p crit` and the bug report's warnings section showed where a panic happened but not its message.
  - RST-02 (`a4204aa`, the ARC-11 lead): a `READY=1` that systemd doesn't get writes an error line; `sd_notify_to` takes its socket, so the tests name their own, and a socket path that isn't UTF-8 is now reached.
  - RST-09 (`4589c88`, the SEC-05 lead): the engine's deadline no longer ends the service after 2³² ticks (13.6 years without a restart), the one such bound the review found.
  - RST-03 (`ed87eec`): the guard and CI lint with `--all-features`, so the app's display tests (about 4,200 lines) are linted too; AGENTS.md and the README say so. CI's run of it waits for the sign-off push.
  - RST-04 (`c914acd`): chosen workspace lints: a `SAFETY:` comment on every `unsafe` block, a reason on every allow, no `dbg!`, `todo!` or `unimplemented!`, `#[must_use]` on methods that return a new value, `Arc::clone` written out. The GPU helper repeats the list, since Cargo can't combine inherited lints with its own, and a new test keeps the two alike.
  - RST-05 (`f8d284c`): `cargo doc` builds without its 14 warnings; one comment stood above the wrong function.
  - RST-06 and RST-07 (`303a09c`, `69f7463`): shared dependencies named once, in the workspace; zbus without its unused `tracing` and `object-manager` features. The service now links 65 packages (69 before), the app 83 (88), the sound helper 30 (35), and the lock file lost `tokio`, `mio` and `wasi` (216 → 213).
  - RST-08 (`d2951ad`): three `expect`s that the types now make unnecessary.
  - Plan D6 (`48c8e38`): `Cargo.toml` names the alpha as Phase 13.

  Each code fix's test was shown to fail before it. The report is `959349c`.
- **For the owner:** Q8 is new (RST-19, the documentation built in CI); Q2 gets new evidence (RST-02). **Left as notes or for later specialists:** RST-10 (SEC-09's hardening: sound, but only the service's own account can write the folder, and it would add a direct dependency), RST-11 (the helpers' panic lines, for the clean-code review with ARC-13), RST-12 (the tick's allocations, measured at well under a microsecond), RST-13 to RST-18 (inventories and notes).
- **Behaviour that changed**, each for a defect the report proves: a panic's message line is logged at critical priority; a failed `READY=1` writes an error line, and a notification socket whose path isn't UTF-8 is reached; the service no longer ends at its 2³²nd tick; the guard and CI lint more; the shipped programs no longer link zbus's tracing. The frames, the contract, the settings keys, the polkit actions, the installed paths and the pixels are as before.
- **Deferred to Sub-phase 10** (plan D1, the owner's password): `--only service` (the packaged service's start with `READY=1`, the new deadline), `--only device` and `--only display` (RST-08's lookups) and `--only music` (the new zbus features), with `app_real`, the baseline and the full run.
- **Stopped once by the usage limit:** about 14 minutes in, after 84 read-only tool calls and before any edit or commit; the tree was clean at `9ee01d2`, and the agent's lint survey was saved in its scratchpad. After the reset the same agent was resumed with its whole conversation: it checked `git status` first and went on from its last step. Nothing was lost.
- **The orchestrator's verification:**
  - the eleven commits are on the branch, the tree is clean and nothing is stashed;
  - every commit staged its files by path and went through the guard, with no `--no-verify`, amend, rebase, reset, stash or push; its throwaway work (a two-crate workspace for Cargo's lint refusal, an export of the commit before RST-06, a timing test deleted before any commit) stayed in its scratchpad;
  - every commit has the repository's identity and no attribution line;
  - the agent ran no system command: no `sudo`, `pkexec`, `pacman`, systemctl change, `odc-dev setup` or teardown, or `--dev-interface`; its outside lookups were documentation pages, with nothing personal in them;
  - the added lines name no driver, device, path or other fact about this PC (the GPU helper's driver names are its own code's);
  - the report has the guideline's twelve sections; its section 11 corrects one detail of `69f7463`'s message (`wasi` was never fetched for this platform), since commits are not rewritten;
  - two new comments give the tick deadline's fix as RST-10, which is RST-09 in the report: left to the code review, which reviews every commit of the phase ([leads](#leads-for-the-specialists));
  - each `cargo test --workspace` leaves three small folders in `/tmp`, from tests older than this phase: a lead for the code review;
  - reruns on `959349c`: `cargo test --workspace` 765 passed, 0 failed, 6 ignored, 118 suites, the same as the agent's; `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --all --check`, `cargo deny check` (no warning), `cargo doc --workspace --no-deps` with and without private items under `RUSTDOCFLAGS="-D warnings"`, and the guard history (426 commits) passed.
- **Paused at the owner's request:** Sub-phase 5 has not started. It begins in the next session with Subagent 6 (Arch Linux) and the leads below.
- Sub-phase 5 started on 2026-11-26, in a new session: Subagent 6 (Arch Linux), with the leads below. At the start the tree was clean at `7f0591f`, nothing was running, and the guard's history check passed (427 commits). The PC had restarted in between; the specialists' briefs (local, `docs/local/`) were intact. Their temporary-file folder and date were brought up to date, the common brief gained a line on versions (never this PC's kernel or distribution version; a tool's or manual's version may be named as a source), and the Arch brief a paragraph on the read-only commands it may run (pacman's queries, namcap, shellcheck, systemd-analyze, desktop-file-validate). The log line committed in `913c0eb` named only the folder and the date.

### Sub-phase 5: Arch Linux best practices (2026-11-26)

- Subagent 6 reviewed the PKGBUILD and its files against PKGBUILD(5), the Arch and Rust package guidelines and makepkg.conf(5); the scriptlets and the hook; the three units, sysusers, the udev rules, the D-Bus and polkit policies, the launcher entry, the icon and the file hierarchy; the install, the upgrade and the uninstall; the portability across Arch-based distributions; and the development tooling's Arch side (`odc-dev`, CI, `mise.toml`). Its verdict: the packaging is careful and close to Arch's guidelines. No Critical or High finding; 2 Medium and 12 Low (ARL-01 to ARL-14).
- **Fixed** in seven commits:
  - ARL-01 (`ceaed86`, Medium): the package test runs namcap on the package it builds, inside its root, as Arch's clean-chroot builds do (`makechrootpkg -n`). It fails on any error, on a line it can't read and on any warning but two explained kinds. Until now namcap had checked a built package only once, by hand, in Phase 11, though the PRD's packaging decision names its binary checks.
  - ARL-03 (`caf3e9b`): `graphene` in `depends`. Since Phase 11a the settings app links `libgraphene` directly, which the package got only through gtk4; the new namcap check caught it.
  - ARL-04 (`0b2327a`): `checkdepends=('libxml2' 'util-linux')`, for the `xmllint` and `setpriv` that `check()`'s tests run, which base-devel doesn't name; the package test's root installs them.
  - ARL-05 (`c6fe535`): the Arch tools test requires `desktop-file-validate` to print nothing for the launcher entry, and the icon to be well-formed SVG; CI's test job names `desktop-file-utils`.
  - ARL-06 to ARL-08 (`e9b60e8`, `3d248b5`, `559b24e`): stale text: the releases renumbered to Phase 13 in the PKGBUILD and FILES.md (plan D6), FILES.md's test path, a false comment in the removal script.

  Each new check was shown to fail on a planted fault: namcap's output on the Phase 11a package, desktop-file-validate's hints, a broken SVG, shellcheck on the old framing. The report is `a73b366`.
- **For the owner:** Q9 and Q10 are new (ARL-02, ARL-09). **Left as notes:** ARL-10 (the build flags, LTO and codegen units: only `RUSTFLAGS` reaches the build, and the programs have every hardening Arch's guidelines ask), ARL-11 (no shadow stack: stable Rust can't build one), ARL-12 (the units need systemd 257; `depends` names no version), ARL-13 (an SVG icon only), ARL-14 (the dev copy's GPU-rank drop-in names no mode).
- **The leads it was given:** SEC-04, both system units keep their state directory at 0700 with `UMask=0077`, as FILES.md and the README say; SEC-13, `validpgpkeys` and the checksum left empty for Phase 13; the sandboxes unchanged (0.4, 0.4 and 0.6); RST-01 and RST-02, no unit overrides `SyslogLevelPrefix=` or the output settings, and the service's `Type=notify` start keeps systemd's default timeout (the GPU-rank one-shot sets 30 s); RST-03, `--all-features` adds no dependency in CI; RST-07, the package was built from the 213-package lock file.
- **Behaviour that changed:** the package depends on `graphene`, and for its tests on `libxml2` and `util-linux`; the package test runs one more check, with namcap in its root; the Arch tools test checks two more files. No unit, rule, policy, installed path or program changed, and the scriptlets run the same commands. The frames, the contract, the settings keys, the polkit actions and the pixels are as before.
- **Deferred:** to Sub-phase 10, the final package's install with the new `depends` and the real-cooler runs, as for every specialist; to the sign-off's CI run, the new Arch tools check in CI's container; to the next real uninstall (Phase 13's fresh install, before the beta), `stat` on the cooler's node after `pacman -R`, ARL-02's evidence.
- **The orchestrator's verification:**
  - the eight commits are on the branch, the tree is clean and nothing is stashed;
  - every commit staged its files by path and went through the guard, with no `--no-verify`, amend, rebase, reset, stash or push;
  - every commit has the repository's identity and no attribution line;
  - the agent ran no system command: its pacman calls were read-only queries (`-Q`, `-Qo`, `-Qi`, `-Si`), and its other checks were read-only too (`namcap`, `shellcheck`, `makepkg --printsrcinfo`, `systemd-analyze verify` against a throwaway root in its scratchpad, `desktop-file-validate`, `readelf`); no `sudo`, `pkexec`, systemctl change, `odc-dev setup` or teardown, or `--dev-interface`; it built packages only inside the package test;
  - its outside lookups were 21 public documentation pages (the Arch Wiki, man.archlinux.org, the freedesktop.org and UAPI specifications, the Rust documentation, systemd's source), with nothing personal in them;
  - one throwaway Python one-off filled placeholders in the report's draft in its scratchpad; nothing in another language was committed (rule 13), and the later briefs now say to edit with the edit tools only;
  - the added lines name no driver, device node, address or other fact about this PC; the versions they name are those of the tools and manual pages it read, as its sources;
  - the report has the guideline's twelve sections; AGENTS.md is 148 lines;
  - the package test's own log shows HEAD `c6fe535`, 27 checks passed, exit 0;
  - no document that lists the package's dependencies needed `graphene`: the README and the PRD name only `pipewire-audio`, for the Music modes;
  - reruns on `a73b366`: `cargo test --workspace` 770 passed, 0 failed, 6 ignored, 118 suites, the same as the agent's; `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --all --check`, `cargo deny check` (no warning), the guard history (436 commits), `udevadm verify` (2 of 2), `namcap PKGBUILD`, shellcheck, `desktop-file-validate` and `.SRCINFO` against `makepkg --printsrcinfo` passed. The workspace run prints one panic on purpose, from `the_harness_sets_everything_back_even_when_a_check_panics` (`crates/odc-e2e/tests/music_tools.rs`, Phase 11a), which catches it.
- Sub-phase 6 started: Subagent 3 (clean code), with the leads below.

## Leads for the specialists

From the baseline and the finished sub-phases. Each is the named specialist's to judge; none is a finding yet.

| Lead | From | For |
|---|---|---|
| `deny.toml` ignores three advisories that match no crate any more | Baseline | Security: judged in SEC-01 (the default scopes were the cause; the ignores stay) |
| The Phase 11a report names one of this PC's drivers in two lists of capabilities (solution review P12-10; AGENTS.md rule 10, drivers tied to the owner's PC) | Baseline | Security: fixed, SEC-07 |
| `Cargo.toml`'s comment still says Phase 12 for the alpha | Baseline | Rust: fixed, `48c8e38` (plan D6) |
| The PKGBUILD's two comments and `packaging/FILES.md` still say Phase 12 for the releases | Baseline | Arch Linux: fixed, ARL-06 (`e9b60e8`, plan D6) |
| Phase 11a's housekeeping left several large files unsplit and some changes undone on purpose, each with its reason (its report, "After the housekeeping"): read before proposing them again | Baseline | Clean code (neither the architecture nor the Rust review proposed them again) |
| The D-Bus side waits on polkit without a time limit and is outside the watchdog: the availability side (Q1 waits for the owner) | ARC-03 | Security: judged in SEC-14 (evidence for Q1) |
| A lost bus ends the service with a core dump, which in a Music mode holds the latest sound window: who can read it (Q2 waits for the owner) | ARC-05 | Security: judged in SEC-15 (evidence for Q2) |
| The entry-points table, rule 5's reference, has stale rows: draft its "Phase 12 update" in the report, applied only with the owner's OK (Q3) | ARC-06 | Security: drafted in its report's Appendix A (Q3) |
| A failed `READY=1` leaves no journal line; a test needs `sd_notify` to take its socket as an argument | ARC-11 | Rust: fixed, RST-02 (whether the service also exits is Q2's) |
| The service's `Sensors` port repeats `odc_sensors::Readings` | ARC-12 | Clean code |
| Three shipped programs each write their own journal lines (the architecture review would leave it); the sound helper, the GPU helper and the boot switch set no panic hook, so their panics reach the journal at info (RST-11 would give them one, together with this) | ARC-13, RST-11 | Clean code |
| The parity checklist's test checks that the spec files its `replaced:` rows link to exist, so renaming such a file skips the guard's checks | ARC-02 | Code review |
| The new packaging test panics on a path dependency outside the workspace, on purpose | ARC-01 | Code review |
| The settings and ranking files are checked by path, then opened by path; an optional hardening (open with `O_NOFOLLOW` and `O_NONBLOCK`, check the opened file, read at most the limit plus one), since no privilege boundary is crossed | SEC-09 | Rust: judged in RST-10, left (only the service's own account can write the folder) |
| A counter's wrap overflowed and stopped the service (`overflow-checks` with `panic = "abort"`): the same pattern may exist elsewhere | SEC-05 | Rust: the tick count, fixed in RST-09; nothing else found (RST-13) |
| The GPU-rank unit lacked the state directory's mode: check every unit's directories and modes against systemd.exec(5) and `packaging/FILES.md` | SEC-04 | Arch Linux: judged (both system units 0700 with `UMask=0077`, as FILES.md and the README say); the dev copy's drop-ins are ARL-14, a note |
| The PKGBUILD's `validpgpkeys` and checksum stay empty until Phase 13's first release, and the build fails closed until then: leave them | SEC-13 | Arch Linux: left, as asked; Phase 13's first release fills them |
| Review the security fixes on their own: the guard's message checks (git's comment character, the scissors line, the `--cleanup` modes) and name checks, and the refusal test's method table, which must grow with the contract | SEC-02, SEC-03, SEC-06 | Code review |
| Every later change must pass the workspace's new lints; `odc-gpu-rank` repeats the list, and its `tests/lints.rs` fails when the two differ but for `unsafe_code`, on purpose | RST-04 | Clean code, UI/UX, Code review |
| The tick's allocations were measured, 0.23–0.40 µs a tick, and left: not worth a change for speed | RST-12 | Clean code |
| A panic's lines and the service's start rely on journald's `<N>` prefixes and on `READY=1`: the units' side (`SyslogLevelPrefix=`, `Type=notify`, `TimeoutStartSec=`); the release build's flags (LTO, codegen units, makepkg.conf's) were left to the Arch review | RST-01, RST-02; the Rust review's section 3 | Arch Linux: the units' side checked offline (no unit overrides `SyslogLevelPrefix=`; the service starts within systemd's default timeout); the flags judged in ARL-10 and ARL-11, left |
| CI's clippy now builds the app's display-test targets (`--all-features`): CI's Arch container must compile them, which only the sign-off's CI run proves | RST-03 | Arch Linux: judged (the targets add no dependency); the sign-off's CI run proves it |
| Review the Rust fixes on their own: the panic hook through the journal writer, `sd_notify_to` (abstract names, paths that aren't UTF-8; a `vsock:` address stays unsupported, unverified), `due_at`, the lints test and the `mod bindings` exemption, zbus's features (no `ObjectManager` anywhere) | RST-01, RST-02, RST-04, RST-07, RST-09 | Code review |
| Two new comments give the tick deadline's fix as RST-10; the report's number is RST-09 (`crates/odc-service/src/runtime.rs:237`, `crates/odc-service/tests/runtime.rs:226`) | The orchestrator's check of Sub-phase 4 | Code review |
| Each `cargo test --workspace`, so each guarded commit, leaves three folders in `/tmp`: the tests behind `folder("choice")` in `crates/odc-e2e/src/music.rs` and `scratch("snapshot-walk")` and `scratch("snapshot-sha")` in `crates/odc-pkg-test/src/snapshot.rs` clear their folder before they run, never after; 34 of each on 2026-11-25, about 400 KiB; the code is older than this phase | The orchestrator's check of Sub-phase 4 | Code review |
| A few tests wait real time to show that something doesn't happen (the sound helper's, up to 2.5 s; the service's audio; the app's harness): too short on a much slower PC? | RST-18 | Code review |
| `crates/odc-pkg-test/src/run.rs` grew to 1,586 lines with the namcap check (about 160, with its unit tests); Phase 11a's step 23 left the file unsplit as one cohesive sequence | ARL-01 | Clean code |
| Review the namcap check on its own: namcap exits 0 whatever it finds and prints an unreadable package as a plain `Error:` line; its list of five explained run-time dependencies (`dbus`, `hwdata`, `pipewire-audio`, `polkit`, `systemd`) must follow the PKGBUILD's `depends`, which a unit test keeps it within, and a new dependency fails the check until it is explained | ARL-01 | Code review |
| Review the other Arch fixes on their own: `checkdepends` in the package test's root, and the launcher-entry check, which reads `desktop-file-validate`'s output because it exits 0 on hints | ARL-04, ARL-05 | Code review |
| The dev copy's GPU-rank drop-in names no state directory mode, so a helper started by hand while the dev service runs leaves 0700 until the next restart (development only) | ARL-14 | Code review |
| For Phase 13, in the final report's recommendations: measure `lto = "thin"` and `codegen-units = 1` if size matters (ARL-10); a `systemd>=257` floor if derivatives hold packages back (ARL-12); `validpgpkeys` and the checksum filled before the first tag is announced (SEC-13) | ARL-10, ARL-12, SEC-13 | The final report (Sub-phase 11) |

## Outstanding issues and blockers

| # | Issue | Who | Status |
|---|---|---|---|
| 1 | The real-cooler checks need the owner's password | The owner, in Sub-phase 10 | Deferred (plan D1) |
| 2 | Configuration comments named Releases as Phase 12 | The Rust and Arch Linux specialists | Closed: `Cargo.toml` (`48c8e38`), the PKGBUILD's two and `packaging/FILES.md` (`e9b60e8`) (plan D6) |
| 3 | ARC-03, ARC-05, ARC-06, SEC-08, SEC-10, SEC-12, RST-19, ARL-02 and ARL-09 need the owner's decision before anything is changed (plan, first invariant); SEC-03's change needs the owner's confirmation | The owner ([questions](#questions-for-the-owner) Q1–Q10) | Open |
| 4 | Two checks only CI's Arch container proves: RST-03's clippy with `--all-features`, and ARL-05's launcher-entry check with `desktop-file-utils` now named | The sign-off's CI run (no push during the phase) | Deferred |

## Questions for the owner

Collected from the specialists' reports. They are put to the owner once, in Sub-phase 9, together, unless one blocks a sub-phase before then (the guideline, section 8: questions only when a decision prevents safe and correct execution). Until the owner answers, nothing they cover is changed. Q4 is the exception: it asks the owner to confirm a change already made under the owner's own rule.

| # | From | Question | The specialist's recommendation |
|---|---|---|---|
| Q1 | ARC-03 | Should the service's own D-Bus calls get a time limit, so that a polkit check that never answers becomes a refused call with a journal line? And should the D-Bus side's once-a-second check count as progress for the watchdog? Today the watchdog sees only the device and sensor threads (solution review P7-01), while OV-03's outcome says every thread. The security review adds (SEC-14): a caller who may not use OpenDeepCool can't stall the D-Bus side, as a test proves; only a polkit that stops answering everyone would | Yes to both (both reviews); the PRD's service model then names the D-Bus side among the watched threads |
| Q2 | ARC-05, ARC-11 | Should the service end with an error line and a failure exit when its bus connection ends, instead of a panic and a core dump? systemd restarts it the same way. The security review adds (SEC-15): the service's core dumps are readable by root alone, so the sound window they may hold exposes nothing beyond root. With it (ARC-11): should the service also exit when systemd can't be told it's ready? sd_notify(3)'s own sample code exits then; since `a4204aa` (RST-02) the service writes an error line, and systemd's start timeout stops it, as before | Yes, for a clear journal rather than for privacy; panics stay for bugs, and core dumps stay on (both reviews). For a failed `READY=1`, neither the architecture nor the Rust review recommends either way |
| Q3 | ARC-06 | May the entry-points table in `project-overview.review.md` get a dated "Phase 12 update" for its stale rows, as its Phase 11a update did? | Yes, as drafted in the security review's Appendix A |
| Q4 | SEC-03 | `6b49644` makes `AttachAudio()` ask polkit before it checks the mode, so a caller polkit refuses learns nothing of the state. A Phase 9 test comment had credited the owner (2026-10-26) with the order "refused before polkit is asked"; the record gives that decision as sound only in the Music modes (OV-05; the Phase 9 plan), and `dbus.md` says every call is checked. Was the order meant too? | Keep polkit first, the contract's rule for every call; if the order was meant, Sub-phase 9 puts it back |
| Q5 | SEC-08 | Should the service limit its journal lines for refused calls: the first from each caller, then at most one a minute with a count? Today any local account can make it log up to journald's per-service limit (10,000 lines in 30 s), which pushes its other lines out | Yes |
| Q6 | SEC-10 | Should a watcher that keeps failing its check give up its slot to a new caller when a cap (8 per user, 32 in all) is reached? | No change for a PC with one user at a time; revisit if several accounts share one |
| Q7 | SEC-12 | Should CI's three checkouts get `persist-credentials: false`, and its cargo commands `--locked`, applied at the phase's sign-off, where a CI run proves them? | Yes |
| Q8 | RST-19 | Should CI build the documentation with warnings as errors (`cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"`), applied at the phase's sign-off together with Q7's changes? The 14 warnings that RST-05 fixed had built up unseen. The guard could run it too; it takes a few seconds on a warm build | Yes in CI, at the sign-off; the guard stays as it is |
| Q9 | ARL-02 | After `pacman -R`, the cooler's device node keeps the deleted group's number, mode 0660, until the cooler is plugged in again or the PC restarts: udev keeps a group that no rule sets (systemd's source), and the kernel names none for a hidraw node. The PRD's System Footprint, FILES.md and the README say the uninstall's udev reload ends the access at once. Should `post_remove` and `odc-dev teardown` give the node back to root (`root:root 0600`) themselves, touching only a node whose group is still OpenDeepCool's, as they already do for the power counters? | Yes, with a scriptlet test over a fake device tree, checked at the next real uninstall; otherwise the three documents say the node keeps the number until the cooler is plugged in again or the PC restarts |
| Q10 | ARL-09 | The Arch Wiki (Users and groups) says package removal keeps a system account on purpose, so that files it made aren't left to a number a later account may get; the PRD's Decisions Log says Arch's guidelines are silent on it. OpenDeepCool deletes the account (owner, 2026-10-24). Keep that? | Keep deleting it: the state folder goes first, and the sandbox lets the account write nothing else (ARL-02 aside); correct the Decisions Log row to cite the wiki's note and this mitigation |
| Note | ARC-02 | Since `140e94d`, a commit that touches only the README runs the guard's checks, about two and a half minutes, because two packaging tests read it | Keep it (P5-08's rule); otherwise the README leaves the list and its two tests run only with code |
