# Phase 12, the deep review: tracking

The central record of Phase 12 ([PRD](../prds/opendeepcool-lp360.prd.md#implementation-phases)), kept by the orchestrator (plan D5). It is updated after each sub-phase is complete and before the next starts. The process is the owner's [guideline](../final-deep-review-guideline.md), mapped onto the project's rules by the [plan](../plans/phase-12-deep-review.plan.md) and its [solution review](../solution-reviews/phase-12-deep-review.review.md).

Status values: `PENDING`, `IN_PROGRESS`, `COMPLETED`, `BLOCKED`, `COMPLETED_WITH_ISSUES`.

## Overall status

| Item | Value |
|---|---|
| Overall status | `IN_PROGRESS` |
| Current sub-phase | 3, software security |
| Branch | `phase-12-deep-review`, from `main` at `a27d4fa`; not pushed (the guideline, section 7) |
| Baseline commit | `a27d4fa` (Phase 11a complete) |
| Started | 2026-11-25 |
| Final report | `docs/prp/reports/phase-12-deep-review.report.md` (Sub-phase 11) |

## Sub-phases

| # | Sub-phase | Objective | Agent | Status | Started | Completed | Report | Commits | Validation |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Initial assessment | Understand the project, preserve the owner's changes, establish the baseline, set up the phase and this file | Orchestrator | `COMPLETED` | 2026-11-25 | 2026-11-25 | This file; the plan; the solution review | `a77635d` (the phase's documents and this file's first version); `113ad8f` (this file: Sub-phase 1 closed with the package test's baseline) | [Baseline](#baseline-sub-phase-1-at-a27d4fa) |
| 2 | Software architecture | Structure, boundaries, dependencies between crates, data flow, failure handling, coherence of design and documents | Subagent 1, software architecture | `COMPLETED_WITH_ISSUES` (three findings wait for the owner: [questions](#questions-for-the-owner) Q1–Q3) | 2026-11-25 | 2026-11-25 | [`architecture-review.md`](architecture-review.md) | `406ed67`, `b4841f2`, `140e94d`, `265f257`, `26a77f9`, `436eb51`, `41ad70d`; the report `5bd9fab`; this file's update is listed in the next | Workspace tests 753 passed, 0 failed, 6 ignored (the baseline's 751 and 2 new); build, clippy, fmt, udev, guard history (403 commits) passed; deny passed with the baseline's 3 warnings; weston tests 181 passed, 1 ignored; `--only app` 30 of 31 (`app_real` deferred, as at the baseline); package 26 of 26 on `41ad70d`. Rerun by the orchestrator on `5bd9fab`: `cargo test --workspace` 753 passed, 0 failed, 6 ignored, 116 suites |
| 3 | Software security | Privilege boundaries, D-Bus and polkit, the root helpers, sandboxing, input validation, supply chain, privacy | Subagent 2, software security | `IN_PROGRESS` | 2026-11-25 | | [`security-review.md`](security-review.md) | | |
| 4 | Rust best practices | Idiom, API design, error handling, `unsafe`, lints, tests, workspace configuration, against the official Rust documentation | Subagent 7, Rust | `PENDING` | | | [`rust-review.md`](rust-review.md) | | |
| 5 | Arch Linux best practices | PKGBUILD, install script and hooks, units, sysusers, udev, polkit, D-Bus policy, file layout, against the Arch Wiki and Arch's package guidelines | Subagent 6, Arch Linux | `PENDING` | | | [`arch-linux-review.md`](arch-linux-review.md) | | |
| 6 | Clean code and design patterns | Modularity, reuse, duplication, naming, size, abstractions and patterns | Subagent 3, clean code and design patterns | `PENDING` | | | [`clean-code-review.md`](clean-code-review.md) | | |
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

## Leads for the specialists

From the baseline and the finished sub-phases. Each is the named specialist's to judge; none is a finding yet.

| Lead | From | For |
|---|---|---|
| `deny.toml` ignores three advisories that match no crate any more | Baseline | Security |
| The Phase 11a report names one of this PC's drivers in two lists of capabilities (solution review P12-10; AGENTS.md rule 10, drivers tied to the owner's PC) | Baseline | Security |
| `Cargo.toml`'s comment still says Phase 12 for the alpha | Baseline | Rust (plan D6) |
| The PKGBUILD's two comments and `packaging/FILES.md` still say Phase 12 for the releases | Baseline | Arch Linux (plan D6) |
| Phase 11a's housekeeping left several large files unsplit and some changes undone on purpose, each with its reason (its report, "After the housekeeping"): read before proposing them again | Baseline | Clean code, Rust (the architecture review proposed none of them again) |
| The D-Bus side waits on polkit without a time limit and is outside the watchdog: the availability side (Q1 waits for the owner) | ARC-03 | Security |
| A lost bus ends the service with a core dump, which in a Music mode holds the latest sound window: who can read it (Q2 waits for the owner) | ARC-05 | Security |
| The entry-points table, rule 5's reference, has stale rows: draft its "Phase 12 update" in the report, applied only with the owner's OK (Q3) | ARC-06 | Security |
| A failed `READY=1` leaves no journal line; a test needs `sd_notify` to take its socket as an argument | ARC-11 | Rust |
| The service's `Sensors` port repeats `odc_sensors::Readings` | ARC-12 | Clean code |
| Three shipped programs each write their own journal lines (the architecture review would leave it) | ARC-13 | Clean code |
| The parity checklist's test checks that the spec files its `replaced:` rows link to exist, so renaming such a file skips the guard's checks | ARC-02 | Code review |
| The new packaging test panics on a path dependency outside the workspace, on purpose | ARC-01 | Code review |

## Outstanding issues and blockers

| # | Issue | Who | Status |
|---|---|---|---|
| 1 | The real-cooler checks need the owner's password | The owner, in Sub-phase 10 | Deferred (plan D1) |
| 2 | Configuration comments still name Releases as Phase 12 | The Rust and Arch Linux specialists | Open (plan D6) |
| 3 | ARC-03, ARC-05 and ARC-06 need the owner's decision before anything is changed (plan, first invariant) | The owner ([questions](#questions-for-the-owner) Q1–Q3) | Open |

## Questions for the owner

Collected from the specialists' reports. They are put to the owner once, in Sub-phase 9, together, unless one blocks a sub-phase before then (the guideline, section 8: questions only when a decision prevents safe and correct execution). Until the owner answers, nothing they cover is changed.

| # | From | Question | The specialist's recommendation |
|---|---|---|---|
| Q1 | ARC-03 | Should the service's own D-Bus calls get a time limit, so that a polkit check that never answers becomes a refused call with a journal line? And should the D-Bus side's once-a-second check count as progress for the watchdog? Today the watchdog sees only the device and sensor threads (solution review P7-01), while OV-03's outcome says every thread | Yes to both; the PRD's service model then names the D-Bus side among the watched threads |
| Q2 | ARC-05 | Should the service end with an error line and a failure exit when its bus connection ends, instead of a panic and a core dump? systemd restarts it the same way | Yes; panics stay for bugs |
| Q3 | ARC-06 | May the entry-points table in `project-overview.review.md` get a dated "Phase 12 update" for its stale rows, as its Phase 11a update did? | Yes; the security specialist drafts it in its report |
| Note | ARC-02 | Since `140e94d`, a commit that touches only the README runs the guard's checks, about two and a half minutes, because two packaging tests read it | Keep it (P5-08's rule); otherwise the README leaves the list and its two tests run only with code |
