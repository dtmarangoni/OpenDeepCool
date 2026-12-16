# Phase 12, the deep review: tracking

The central record of Phase 12 ([PRD](../prds/opendeepcool-lp360.prd.md#implementation-phases)), kept by the orchestrator (plan D5). It is updated after each sub-phase is complete and before the next starts. The process is the owner's [guideline](../final-deep-review-guideline.md), mapped onto the project's rules by the [plan](../plans/phase-12-deep-review.plan.md) and its [solution review](../solution-reviews/phase-12-deep-review.review.md).

Status values: `PENDING`, `IN_PROGRESS`, `COMPLETED`, `BLOCKED`, `COMPLETED_WITH_ISSUES`.

## Overall status

| Item | Value |
|---|---|
| Overall status | `COMPLETED` |
| Current sub-phase | None: all eleven sub-phases are complete (2026-12-16), the [final report](../reports/phase-12-deep-review.report.md) is written, and the owner signed the phase off on 2026-12-16 ([the sign-off](#the-sign-off-2026-12-16)). CI's pinned actions are at their newest releases, and CI's run 49859994992 on the pushed branch passed, which closes issues 4 and 11. `main` is fast-forwarded to the branch once CI passes on the commit that records this. Sub-phase 10, the final validation and regression testing, ran on 2026-12-16: every check the repository supports passed on the final code, without a password and in the owner's one sitting (plan D1). Its one finding, issue 10, is fixed, and its one question, Q16, answered. Sub-phase 9, the cross-phase integration assessment, ran from 2026-12-04 to 2026-12-16 (the phase was paused after Sub-phase 8, at the owner's request on 2026-12-02). The owner answered its questions on 2026-12-04 (plan D14), Q15 and Q12 put again on 2026-12-15 (plan D15), and Q12 a third time on 2026-12-16 (plan D16); the owning specialists built the answers one at a time, and the orchestrator checked each round |
| Branch | `phase-12-deep-review`, from `main` at `a27d4fa`; nothing was pushed during the phase (the guideline, section 7); pushed at the sign-off, 2026-12-16 |
| Baseline commit | `a27d4fa` (Phase 11a complete) |
| Started | 2026-11-25 |
| Signed off | 2026-12-16, by the owner |
| Final report | `docs/prp/reports/phase-12-deep-review.report.md` (Sub-phase 11) |

## Sub-phases

| # | Sub-phase | Objective | Agent | Status | Started | Completed | Report | Commits | Validation |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Initial assessment | Understand the project, preserve the owner's changes, establish the baseline, set up the phase and this file | Orchestrator | `COMPLETED` | 2026-11-25 | 2026-11-25 | This file; the plan; the solution review | `a77635d` (the phase's documents and this file's first version); `113ad8f` (this file: Sub-phase 1 closed with the package test's baseline) | [Baseline](#baseline-sub-phase-1-at-a27d4fa) |
| 2 | Software architecture | Structure, boundaries, dependencies between crates, data flow, failure handling, coherence of design and documents | Subagent 1, software architecture | `COMPLETED_WITH_ISSUES` (three findings wait for the owner: [questions](#questions-for-the-owner) Q1–Q3) | 2026-11-25 | 2026-11-25 | [`architecture-review.md`](architecture-review.md) | `406ed67`, `b4841f2`, `140e94d`, `265f257`, `26a77f9`, `436eb51`, `41ad70d`; the report `5bd9fab`; this file's update `cb18d0b` | Workspace tests 753 passed, 0 failed, 6 ignored (the baseline's 751 and 2 new); build, clippy, fmt, udev, guard history (403 commits) passed; deny passed with the baseline's 3 warnings; weston tests 181 passed, 1 ignored; `--only app` 30 of 31 (`app_real` deferred, as at the baseline); package 26 of 26 on `41ad70d`. Rerun by the orchestrator on `5bd9fab`: `cargo test --workspace` 753 passed, 0 failed, 6 ignored, 116 suites |
| 3 | Software security | Privilege boundaries, D-Bus and polkit, the root helpers, sandboxing, input validation, supply chain, privacy | Subagent 2, software security | `COMPLETED_WITH_ISSUES` (four more findings wait for the owner: [questions](#questions-for-the-owner) Q4–Q7) | 2026-11-25 | 2026-11-25 | [`security-review.md`](security-review.md) | `6b49644`, `7792d12`, `6c72ab2`, `a5b4e3f`, `ddabef9`, `adb9ce4`, `48ece20`, `99ab7eb`; the report `eadd3bc`; this file's update `9ee01d2` | Workspace tests 760 passed, 0 failed, 6 ignored (753 and 7 new); build, clippy, fmt, udev (2 of 2), guard history (413 commits) passed; deny passed with no warning (the baseline's 3 are gone, SEC-01); `--only sensors` 11 of 11; `--only gpu-rank` 6 of 6; package 26 of 26 on `99ab7eb`; `systemd-analyze security --offline` 0.4, 0.4 and 0.6, as before. Not run, their inputs untouched: layer 2, the bindings check, the weston tests, `--only app`. Rerun by the orchestrator on `eadd3bc`: `cargo test --workspace` 760 passed, 0 failed, 6 ignored, 116 suites; clippy and `cargo deny check` passed, no warning |
| 4 | Rust best practices | Idiom, API design, error handling, `unsafe`, lints, tests, workspace configuration, against the official Rust documentation | Subagent 7, Rust | `COMPLETED_WITH_ISSUES` (one more finding waits for the owner: [questions](#questions-for-the-owner) Q8) | 2026-11-25 | 2026-11-25 | [`rust-review.md`](rust-review.md) | `48c8e38`, `5ab1ecd`, `a4204aa`, `f8d284c`, `d2951ad`, `303a09c`, `69f7463`, `c914acd`, `ed87eec`, `4589c88`; the report `959349c`; this file's update `7f0591f` | Workspace tests 765 passed, 0 failed, 6 ignored (760 and 5 new); build, clippy (with `--all-features` since `ed87eec`), fmt, udev (2 of 2), the bindings check and the guard history passed; `cargo doc` with no warning (14 before); deny passed, no warning; layer 2, protocol 1 of 1 and drawing 5 of 5; `--only gpu-rank` 6 of 6; weston tests 181 passed, 1 ignored; `--only app` 30 of 31 (`app_real` deferred, as at the baseline); package 26 of 26 on `4589c88`. Not run, its input only a comment: `--only sensors`. Rerun by the orchestrator on `959349c`: `cargo test --workspace` 765 passed, 0 failed, 6 ignored, 118 suites; clippy with `--all-features`, fmt, `cargo deny check` (no warning), `cargo doc` with warnings as errors (public and private items) and the guard history (426 commits) passed |
| 5 | Arch Linux best practices | PKGBUILD, install script and hooks, units, sysusers, udev, polkit, D-Bus policy, file layout, against the Arch Wiki and Arch's package guidelines | Subagent 6, Arch Linux | `COMPLETED_WITH_ISSUES` (two more findings wait for the owner: [questions](#questions-for-the-owner) Q9–Q10) | 2026-11-26 | 2026-11-26 | [`arch-linux-review.md`](arch-linux-review.md) | `caf3e9b`, `ceaed86`, `0b2327a`, `e9b60e8`, `3d248b5`, `559b24e`, `c6fe535`; the report `a73b366`; this file's update `1698295` | Workspace tests 770 passed, 0 failed, 6 ignored (765 and 5 new); build, clippy with `--all-features`, fmt and udev (2 of 2) passed through the guard at every commit; package 27 of 27 on `c6fe535` (26 at the baseline; the new check runs namcap on the built package: no error, 10 warnings, each explained); deny passed, no warning; the guard history (435 commits) passed; `namcap PKGBUILD`, shellcheck, `.SRCINFO` against `makepkg --printsrcinfo`, `systemd-analyze verify` and `desktop-file-validate` clean; `systemd-analyze security --offline=true` 0.4, 0.4 and 0.6, as before. Not run, their inputs untouched: layer 2, the bindings check, the weston tests, `--only app`, `--only gpu-rank`, `--only sensors`. Rerun by the orchestrator on `a73b366`: `cargo test --workspace` 770 passed, 0 failed, 6 ignored, 118 suites; clippy with `--all-features`, fmt, `cargo deny check` (no warning), the guard history (436 commits), `udevadm verify` (2 of 2), `namcap PKGBUILD`, shellcheck, `desktop-file-validate` and the `.SRCINFO` comparison passed |
| 6 | Clean code and design patterns | Modularity, reuse, duplication, naming, size, abstractions and patterns | Subagent 3, clean code and design patterns | `COMPLETED_WITH_ISSUES` (no question for the owner; the orchestrator's check found one regression, the documentation build: [outstanding](#outstanding-issues-and-blockers) issue 5) | 2026-11-26 | 2026-11-26 | [`clean-code-review.md`](clean-code-review.md) | `822402a`, `47dd9be`, `4088766`, `1574f4a`, `467dca5`, `300b109`, `dafc492`, `a03cab1`, `69a8552`, `b777bd2`; the report `79c5113`; this file's update `646d889` | Workspace tests 771 passed, 0 failed, 6 ignored (770 and 1 new), with 3 panic tests that run as their own programs (1 before); build, clippy with `--all-features`, fmt and udev (2 of 2) passed through the guard at each of the 10 code commits; layer 2, drawing 5 of 5, and `cargo test -p odc-render -p odc-oracle` 110 passed (the expected frames unchanged); `--only gpu-rank` 6 of 6; weston tests 182 passed, 1 ignored; `--only app` 30 of 31 (`app_real` deferred, as at the baseline); package 27 of 27 on `b777bd2`; deny passed; `cargo doc` with warnings as errors for `odc-app` and `odc-ipc` only; the guard history (447 commits) passed. Not run, their inputs untouched: layer 2 for the protocol, the bindings check, `--only sensors`. Rerun by the orchestrator on `79c5113`: `cargo test --workspace` 771 passed, 0 failed, 6 ignored, 118 suites; clippy with `--all-features`, fmt, `cargo deny check` (no warning), the guard history (448 commits), `udevadm verify` (2 of 2), layer 2 drawing (5 of 5) and the weston tests (182 passed, 1 ignored) passed. **`cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` failed**, with and without private items: `odc-render`'s public documentation links to the private `Band::of` (`crates/odc-render/src/lib.rs:78`, from `47dd9be`) |
| 7 | UI/UX | The settings app's usability, accessibility, consistency and polish, through the design first | Subagent 5: the `ui-ux-designer` agent, then its implementer (plan D7) | `COMPLETED` (no question left for the owner: Q-UIX-1 to Q-UIX-4 answered on 2026-12-01, plan D12 and D13) | 2026-11-26 | 2026-12-02 | [`ui-ux-review.md`](ui-ux-review.md) | The owner's decisions in the plan: `ba50433`, `9dadb94` (D10, D11), `de94a0d` (D12), `77effaf` (D13); `3ba2945`, `e038b47`, `4ab3eda`, `e37e98a`, `c95832e`, `7039ef3`, `1383664`, `a893ace`, `185291f`, `42d9d43`, `ff47cf3`, `14788c6`, `8c4e542`, `7fa2584`, `9921659`, `4b3b28c`, `0bdb617`, `3c72d72`, `62a5db4`, `526e532`, `f0b9ae5`, `b688ad8`, `fe9e5e9`, `8d73282`, `f54617e`; the report `d59c700`; D69's follow-up `acd6630`, `2a644ac`, `12dfc03`, the report `a7688b6`; this file's update `10e74fe` | Workspace tests 779 passed, 0 failed, 6 ignored (771 and 8 new); build, clippy with `--all-features`, fmt and udev (2 of 2) passed through the guard at every commit; weston tests 209 passed, 1 ignored (182 and 27 new; D69 extends existing checks); `--only app` 30 of 31 (`app_real` deferred, as at the baseline); the mockups regenerated unchanged with each design commit, 5 tests passed; `cargo doc` with warnings as errors for `odc-app`, public and private; each fix's check shown to fail first. Not run, their inputs untouched: layer 2, the bindings check, the package test, `--only gpu-rank`, `--only sensors`. Rerun by the orchestrator on `d59c700` and again on `a7688b6`: `cargo test --workspace` 779 passed, 0 failed, 6 ignored, 118 suites; clippy with `--all-features`, fmt, `cargo deny check` (no warning), the guard history (479, then 483 commits), the mockups (regenerated identical, 5 tests), the weston tests (209 passed, 1 ignored, 21 suites) and `--only app` (30 of 31) passed; `cargo doc` with warnings as errors, public and private, for `odc-app` and `odc-ui-e2e` on `d59c700` and for `odc-app` on `a7688b6` (D69 touched no other crate) |
| 8 | Independent code review | Logic errors, edge cases, regressions and missed opportunities across the whole project, including Sub-phases 2–7 | Subagent 4, code review | `COMPLETED_WITH_ISSUES` (three more questions wait for the owner: [questions](#questions-for-the-owner) Q11–Q13) | 2026-12-02 | 2026-12-02 | [`code-review.md`](code-review.md); the UI follow-up in [`ui-ux-review.md`](ui-ux-review.md) | `de55170`, `9a5218d`, `f4b0770`, `4083141`, `2e7853c`, `e1fea62`; the report `54d7186`; CRV-03's follow-up `0d13a70`, `b02ba0d`, the report `443e4e6`; CRV-11's follow-up `a22a397`, `dfb4308`, the report `f563308`; the UI follow-up (CRV-04, CRV-05) by Sub-phase 7's designer and implementer `5e659c9`, `49f044c`, `da7e14b`, their report `f2de0bd`; this file's update `ec7a8cc` | Workspace tests 791 passed, 0 failed, 6 ignored, 119 suites (779, then 782, 784, 785 and 791 as the fixes came); build, clippy with `--all-features`, fmt and udev (2 of 2) passed through the guard at every commit; `cargo doc --workspace --no-deps` with warnings as errors, public and private, passes again (outstanding issue 5); layer 2 drawing 5 of 5; weston tests 222 passed, 1 ignored, 24 suites (209 before); `--only app` 30 of 31 (`app_real` deferred, as at the baseline); the mockups regenerated with the design commit, 5 tests passed; deny passed; each fix's check shown to fail first. Not run, their inputs untouched: layer 2 for the protocol, the bindings check, the package test, `--only gpu-rank`, `--only sensors`. Rerun by the orchestrator after each round: `cargo test --workspace` with 0 failed and 6 ignored each time, 782 passed in 118 suites on `54d7186` (no folder added to `/tmp`), 784 on `443e4e6` (and `--test client` three more runs), 785 in 119 suites on `f563308` (the three new tests three runs each, no new core dump) and 791 in 119 suites on `f2de0bd`; each time clippy with `--all-features`, fmt, `cargo deny check` (no warning), the guard history (491, 494, 497, then 501 commits), `cargo doc --workspace --no-deps` with warnings as errors (public and private), the weston tests (209, 212, 214, then 222 passed, 1 ignored) and `--only app` (30 of 31) passed; layer 2 drawing 5 of 5 and `udevadm verify` 2 of 2 on `54d7186`; the mockups regenerated identical, 5 tests passed, on `f2de0bd` |
| 9 | Cross-phase integration assessment | Conflicts, duplicates, unintended interactions, regressions, unresolved findings, documents against code | Orchestrator; corrections by the owning specialist | `COMPLETED` (the assessment done; the owner's questions Q1–Q14 answered on 2026-12-04, plan D14, and built; the UI/UX follow-up's new question, [Q15](#questions-for-the-owner), answered on 2026-12-15 with Q12 put again, plan D15, and built on 2026-12-16; Q12 answered a third time on 2026-12-16, plan D16: no GTK issue. No question left for the owner; issue 9, found at the last round's check, closed) | 2026-12-04 | 2026-12-16 | This file ([assessment](#sub-phase-9-the-cross-phase-integration-assessment-from-2026-12-04)) | The assessment `222e684`; the owner's answers `d719760` (plan D14); architecture (Q1, Q2) `8fb1f69`, `a3b489a`, `135f579`, `20dcf9e`, its report `d89b1d9`; this file's update `1bb7ebe`; Rust (Q8, RST-18) `aee95b5`, `c93b5df`, its report `1012a75`; this file's update `f8318af`; Arch Linux (Q9, Q10, issue 7) `bc8672e`, `aaf801b`, `7bab9cc`, `a9ee8b3`, `b2d5d00`, `78cdac7`, its report `e925a40`; this file's update `6dac911`; UI/UX (Q11, Q13, S-15's row, D75): the designer's text `ea0db58`, its implementer's `b90b019`, `1786c3f`, `3b59f56`, their report `40eaead`; this file's update `5fc455d`; security (Q3, Q4, Q5, Q7): `f5d5f84`, `13ac48c`, `2c6efff`, `e58c767`, `3530e36`, its report `0bb4530`; its correction (SEC-16): `68af156`, `22e9545`, its report `872bc9b`; this file's update `e5d7f06`; the owner's answers `25d5cc5` (plan D15), with this file's correction `2f0c098`; UI/UX (Q15): the designer's text `84899f3`, its implementer's `2cb8d28`, `8616992`, `d84b063`, their report `19ec453`; the owner's answer `4eb210b` (plan D16); this file's closing update `6c9a8d1` | `cargo test --workspace` on `ec7a8cc`: 791 passed, 0 failed, 6 ignored, 119 suites, as on `f2de0bd`; nothing added to `/tmp`. `cargo doc --workspace --no-deps` with warnings as errors: passed. After the architecture follow-up, on `d89b1d9`: 794 passed, 0 failed, 6 ignored, 119 suites; clippy with `--all-features`, fmt, deny, the guard history (509 commits) and the documentation, public and private, passed. After the Rust follow-up, on `1012a75`: 795 passed, 0 failed, 6 ignored, 119 suites, with `/tmp` and the core dumps unchanged; the same checks passed (the guard history 513 commits). After the Arch Linux follow-up, on `e925a40`: 803 passed, 0 failed, 6 ignored, 119 suites; the same checks passed (the guard history 521 commits), and so did `udevadm verify` (2 of 2), shellcheck and `namcap PKGBUILD`; the package test 27 of 27, with `/tmp` and the core dumps unchanged. After the UI/UX follow-up, on `40eaead`: 819 passed, 0 failed, 6 ignored, 119 suites, with `/tmp` and the core dumps unchanged; the same checks passed (the guard history 527 commits); the weston tests 239 passed, 1 ignored, 24 suites (222 before), and `--only app` 31 of 32 (`app_real` deferred, as at the baseline). After the security follow-up, on `0bb4530`, checked on 2026-12-15 after the PC's packages were updated: 829 passed, 0 failed, 6 ignored, 119 suites; the same checks passed (the guard history 534 commits), with `cargo deny` with and without `--locked` and `udevadm verify` (2 of 2); `/tmp` unchanged and no core dump. After its correction, on `872bc9b`: 830 passed, 0 failed, 6 ignored, 119 suites; the same checks passed (the guard history 537 commits). After the UI/UX round for Q15, on `4eb210b`: 867 passed, 0 failed, 6 ignored, 119 suites; the same checks passed (the guard history 546 commits), with `cargo deny` with and without `--locked` and `udevadm verify` (2 of 2); the weston tests 281 passed, 1 ignored, 24 suites (239 before), and `--only app` 31 of 32 (`app_real` deferred, as at the baseline); the reruns added nothing to `/tmp`, and no core dump |
| 10 | Final validation and regression testing | Every check the repository supports, compared with the baseline; the owner's one password sitting (plan D1) | Orchestrator; corrections delegated | `COMPLETED` (every check passed, without a password and in the owner's sitting; its one finding, [issue 10](#outstanding-issues-and-blockers), fixed; one question for the owner, Q16, answered) | 2026-12-16 | 2026-12-16 | This file ([Sub-phase 10](#sub-phase-10-the-final-validation-and-regression-testing-from-2026-12-16)) | Arch Linux (issue 10): `67b3192`, its report `cfe2d06`; this file's update `2795d36`, and its closing update, listed in the next | In the owner's sitting, on the package built from `6c9a8d1`: the reinstall, 41 files, 0 altered; the full run on the cooler, 236 of 236, `app_real` among them; the baseline, 0.21 % of one core, peak RSS 5.9 MiB. On `6c9a8d1`, without a password: `cargo test --workspace` 867 passed, 0 failed, 6 ignored, 119 suites; build, clippy with `--all-features`, fmt, the documentation, public and private, the bindings check, `udevadm verify` (2 of 2), the guard history (547 commits) and `cargo deny check` with and without `--locked` passed; the weston tests 281 passed, 1 ignored, 24 suites; layer 2, the protocol (210,221 captured messages, 0 mismatches) and the drawing, passed; end to end, GPU ranking 6 of 6, sensors 11 of 11, the app 31 of 32 (`app_real` for the sitting), the package 27 of 27, and with the export 28. After issue 10's commits, the guard history (549 commits) passed |
| 11 | Final report and handover | The final report, this file closed, the open issues and recommendations | Orchestrator | `COMPLETED` (the report written and linked from the PRD's Phase 12 row; issue 4 closed at the sign-off's CI run) | 2026-12-16 | 2026-12-16 | [Phase 12 report](../reports/phase-12-deep-review.report.md) | Sub-phase 10's closing update `e15f721`; the report and the PRD row's link `03a7de8`; this file's closing update `5da42cc`; the sign-off's commits are listed in [the sign-off](#the-sign-off-2026-12-16) | The seven reports present, each with the guideline's twelve sections; every commit of the phase named in this file (`git log a27d4fa..` against it); the guideline's acceptance criteria checked one by one in the report; the report's links and anchors resolve, and it names nothing of the owner's PC |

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

### Sub-phase 6: clean code and design patterns (2026-11-26)

- Subagent 3 reviewed every crate, tool and test for modularity, reuse and duplication, naming, design patterns and maintainability, after reading Phase 11a's housekeeping. Its verdict: the code is clean and well structured, and most of what it found is knowledge written twice, a rule kept in several places that the next change has to find by hand. No Critical or High finding; 1 Medium and 14 Low (CLN-01 to CLN-15).
- **Fixed** in ten commits, all behaviour-preserving but one:
  - CLN-01 (`47dd9be`, Medium): each value the cooler shows is drawn by its own metric's rule, chosen in one exhaustive match (`Band::of`), where four places had chosen it, one matching mode numbers by hand beside the mode table; `load.rs`, `power.rs`, `temperature.rs` and `value_picture` are gone. CLN-02 (`822402a`): the live tiles and the render tests take a value's strip from the renderer's picture alone, instead of repeating its dispatch of the Music modes.
  - CLN-03 to CLN-06 (`4088766`, `1574f4a`, `467dca5`, `300b109`): the service's sensor port builds on the readings port (ARC-12); one generic tap carries the frames and the levels to the D-Bus side; one lock helper replaces five copies; the D-Bus side writes each repeated step once.
  - CLN-07 (`dafc492`, the RST-11 lead with ARC-13): a panic in the sound helper or the GPU-rank helper reaches the journal at critical priority, each through its own writer, proved by a child-process test in each crate. The boot switch gets no hook: pkexec runs it for the app, which logs its output in a line of its own.
  - CLN-08 to CLN-10 (`a03cab1`, `69a8552`, `b777bd2`): namcap's parser moved to a module of its own (`run.rs` from 1,586 to 1,452 lines); three stale comments; the bug report's list of programs held to `packaging/FILES.md` by a test.

  The report is `79c5113`.
- **Behaviour that changed:** only `dafc492`, the two helpers' panic lines at priority 2. The frames, the contract, the journal lines, the settings keys, the polkit actions, the installed paths and the pixels are as before.
- **No question for the owner.** **Left as notes:** CLN-11 (the long functions Phase 11a's step 18 kept, and the service's start), CLN-12 (the three journal writers stay apart, since sharing them needs a new crate, which it doesn't recommend; one helper for the app's log prefix is suggested), CLN-13 (the PRD's display port, with one adapter), CLN-14 (`ThemeCard`'s four flags), CLN-15 (`Area::ALL` and a test of `odc-e2e`'s usage text, recommended).
- **The leads it was given:** ARC-12 done (CLN-03); ARC-13 agreed (CLN-12); RST-11 done for the two helpers (CLN-07); RST-04's lints passed, the GPU helper's list unchanged; RST-12 and RST-17 respected; the namcap pins kept as deliberate; the namcap check moved (CLN-08); none of Phase 11a's housekeeping redone or undone.
- **Deferred to Sub-phase 10:** `--only display` (`47dd9be`), `--only service` (`4088766`, `1574f4a`, `467dca5`, `300b109`), `--only music` (`dafc492`, `467dca5`), with `app_real`, the baseline and the full run.
- **Stopped once by the usage limit:** after its first commit (`822402a`), the account's five-hour usage limit ended its run in the middle of a change to `odc-render` (four files modified, three staged for deletion). The tree was left as it was, and after the reset, at 15:20, the same agent was resumed with its whole conversation: it checked `git status` first and finished the change. Nothing was lost.
- **The orchestrator's verification:**
  - the eleven commits are on the branch, the tree is clean and nothing is stashed;
  - every commit staged its files by path and went through the guard, with no `--no-verify`, amend, rebase, reset, stash or push;
  - every commit has the repository's identity and no attribution line;
  - the agent ran no system command; its commands were builds, tests, the package test and read-only checks; it edited with the edit tools, but for one `sed` fix to a test, which it reported, and it ran `perl -e1` once, a probe that does nothing; nothing in another language was committed;
  - its outside lookups were 11 public documentation pages (the Rust Book and Reference, the standard library, Clippy's lint list, the API Guidelines, a refactoring catalogue, pkexec(1), systemd.exec(5), sd-daemon(3)) and one Context7 query about zbus, with nothing personal in them;
  - the added lines name no fact about this PC; the report has the guideline's twelve sections; AGENTS.md is unchanged;
  - reruns on `79c5113`: `cargo test --workspace` 771 passed, 0 failed, 6 ignored, 118 suites, the same as the agent's; clippy with `--all-features`, fmt, `cargo deny check` (no warning), the guard history (448 commits), `udevadm verify` (2 of 2), layer 2 drawing (5 of 5) and `cargo test -p odc-app --features weston-tests` (182 passed, 1 ignored, 21 suites) passed;
  - **one regression:** `cargo doc --workspace --no-deps` with warnings as errors, which passed at the end of Sub-phase 4 (RST-05), fails with and without private items, because `odc-render`'s public documentation now links to the private `Band::of` (`crates/odc-render/src/lib.rs:78`, `47dd9be`). The agent built the documentation only for `odc-app` and `odc-ipc`, so its report's "every password-free check passes" doesn't hold for this one. The guard and CI don't build the documentation (Q8), so no commit was blocked. As with Sub-phase 4's slips, it goes to the code review ([leads](#leads-for-the-specialists); outstanding issue 5) instead of a second resume of this agent.
- Sub-phase 7 started: Subagent 5's first half, the `ui-ux-designer` agent, on the eight screenshots that the weston run above refreshed in `target/tmp/`; its implementer follows.

### Sub-phase 7: UI/UX (2026-11-26 to 2026-12-02)

- **The review.** Subagent 5's first half, the `ui-ux-designer` agent, reviewed the settings app through its design. It has no shell.
  - **What it covered** (plan D11): OpenDeepCool's own themes, Dusk and Snowday, first and in full; then the 23 stock Omarchy themes that have colours; the switch between themes while the app runs; and the layout of every page and state, with a coverage table.
  - **What it read:** the code, the design, the screenshots, Omarchy's theme files and GTK's documentation and source. It computed every contrast from WCAG's formula.
  - **Its verdict:** the app is well built for its brief, and the own themes meet WCAG 2.2's contrast needs everywhere but the scale marks.
  - **Findings:** no High finding; 5 Medium, 11 Low and 6 for information (UIX-01 to UIX-22, the last found after the build).
- **The owner's decisions during the sub-phase:**
  - 2026-11-26 (`ba50433`, `9dadb94`; plan D10, D11): a failure the orchestrator's check finds is fixed at once by the specialist who caused it. The UI/UX review checks the own themes first and in full, then every stock theme and the layout of every page and state.
  - 2026-12-01 (`de94a0d`; plan D12): under a system theme, the app shows the theme's colours, transparency and opacity as the theme gives them; under its own themes, the designer chooses each value. So the designer's contrast floors (D56), which lifted Omarchy's hint, warning and accent colours, were withdrawn before they were built. The rule also answered Q-UIX-1 and Q-UIX-3.
  - 2026-12-01 (`77effaf`; plan D13): the answers to the remaining questions.
    - Q-UIX-4: under an Omarchy theme, a chosen tile and a chosen toggle look as Omarchy draws each kind (D67).
    - Q-UIX-2: a row's title lines up with the text of the button group or dropdown beside it (D68).
    - The rule covers colours, transparency and opacity, not the theme's font or spacing.

  The designer revised its decisions under them: D57, D58 and D64 revised, D65 to D68 new. No question is left open.
- **Built** by its implementer, a general-purpose agent, in 30 commits. Each decision's design text came first, then its code with its tests:
  - D57 (`3ba2945`, `e038b47`): the scales' marks, filled bar and focus ring in the theme's tokens.
  - D58 (`4ab3eda`, `e37e98a`): tooltips, the open GPU list and the scrollbars in the theme's tokens; under an Omarchy theme, from its own `shell.toml` (`[tooltip]`, `[popups]`). Before, GTK's built-in theme could show them in the other variant.
  - D59 (`c95832e`, `7039ef3`): a row of linked toggles rounds only its two outer corners.
  - D60 (`1383664`, `a893ace`): "Refreshed", the cooler banners and the lost reading are announced to screen readers.
  - D61 (`185291f`, `42d9d43`): the Rotation and unit groups are named, and the dimmed Use system theme switch says why it is dimmed.
  - D62 (`ff47cf3`, `14788c6`): a long reason, notice or GPU label no longer widens its column or control.
  - D63 (`8c4e542`, `7fa2584`): the design's text says what is built (about twenty passages), and a stylesheet rule that no widget matches is removed.
  - D65 (`9921659`, `4b3b28c`): the owner's rule in the design and the spec's Theme lines, and three comments corrected that said the disabled colour is weaker than any theme's muted colour.
  - D66 (`0bdb617`, `3c72d72`): under an Omarchy theme, an inactive see-through window takes Omarchy's own 0.96, and a missing `selection` colour is taken at 0.35.
  - D67 (`62a5db4`, `526e532`, `f54617e`): under an Omarchy theme only, a chosen tile is framed as Omarchy's picture picker frames a picture, and a chosen toggle is filled without a border.
  - D68 (`f0b9ae5`, `b688ad8`): a row's title lines up with the text of the button group or dropdown beside it.
  - D64 (`fe9e5e9`, `8d73282`): a weston picture of every page and state, each with its pixel checks, in both own themes and two made-up Omarchy-like ones (S-1 to S-14).
  - D69 (`acd6630`, `2a644ac`, `12dfc03`): below.

  The reports are `d59c700` and `a7688b6`. Each fix's check was shown to fail on the code before it.
- **D69, found and fixed within the sub-phase.**
  - **What the implementer saw:** in D64's pictures, with keyboard focus shown, the 2 px accent ring was drawn around every box that holds the focused control: the page, the group or card, and the row.
  - **The cause:** GTK gives `:focus-visible` to each ancestor of the focus widget, and the stylesheet's universal rule matched them all. The rule had been there since `33112d0` (Phase 10, 2026-11-06).
  - **Not put to the owner:** the implementer asked whether to fix it now or later. The owner's rules answer that: what a sub-phase finds is fixed before it closes (plan D10, D11), and UI details are the designer's.
  - **The designer** specified it as D69 (UIX-22, Medium), with GTK 4.24.1's source as evidence. It also brought into line four places where the written design differed from what was built and measured: D58's list-view rule, D67's border checks and S-10's wording, D68's page growth, and the report's section 10.
  - **The implementer** built it. Its check failed with the old rule: 180 points changed around six controls, each to the theme's accent, so the app's ring was the only change. It passes with `:focus:focus-visible` (outstanding issue 6, closed).
- **Figures the code corrected:**
  - D68's hand figures (the GPU hint about 19 px lower, the row up to about 8 px taller) became the measured 16 px and 11 px; the page went from 742 × 844 to 742 × 855.
  - 38 of the report's contrast figures were one step off in their last digit, and none crossed its threshold.
- **D65's local check:** a temporary test, never committed, gave each of the 23 stock themes that have colours to the app's theme reader. Result: no problem lines, and every token as the theme gives it.
- **Behaviour that changed:** only the settings app's look, its screen-reader announcements and its accessible names, each for a defect the report proves. Under an Omarchy theme, the app now takes more of the theme's own values: the tooltips, the open list, the inactive see-through window and the chosen state. The frames, the service, the contract, the settings keys, the polkit actions and the installed paths are as before.
- **Unverified, left as notes:**
  - tooltips' pixels, and whether the theme's tokens reach a tooltip's surface;
  - a real loss of window focus (S-14 sets the backdrop state itself);
  - what Omarchy's shell draws for a `[popups]` without a border width;
  - the width of the frame Omarchy's picture picker draws.
- **Deferred to Sub-phase 10:** `app_real`, with the other password checks.
- **Stopped five times by the usage limit**, each time without loss:
  - the designer, 2026-11-26, at the five-hour limit after two lines written; resumed the same day;
  - the first implementer, 2026-11-26 20:33, at the weekly limit, after 46 read-only calls. By the reset its session had ended, and its transcript showed it had changed nothing, so on 2026-12-01 a new implementer with the same prompt replaced it;
  - that implementer, 2026-12-01 19:24, at the five-hour limit after one read-only command; resumed at 22:31;
  - again, 2026-12-02 00:53, after 23 commits, in the middle of D64's tests (two test files edited, uncommitted); resumed at 03:31, and it finished them;
  - again, 2026-12-02 04:29, just after its resume for D69, after one read-only command; resumed at 08:31.

  While it built, the implementer kept the designer's uncommitted changes as diffs in its temporary folder, so it could commit each with its code. The orchestrator kept a local copy until all of them were committed.
- **The orchestrator's verification:**
  - the 30 commits are on the branch, the tree is clean and nothing is stashed;
  - every commit staged its files by path and went through the guard, with no `--no-verify`, amend, rebase, reset, stash or push;
  - every commit has the repository's identity and no attribution line;
  - the agents ran no system command;
  - the implementer's outside reads were Omarchy's installed theme files, for the local check. Both agents' web reads were public documentation and source (GTK's documentation and its 4.24.1 source, W3C, MDN), with nothing personal in them;
  - the added lines name no fact about this PC, and no committed test reads Omarchy's installed files;
  - the designer's changes are in the commits line for line: the first round's all but D68's two measured figures, the D69 round's byte for byte;
  - the report has the guideline's twelve sections, with three appendices;
  - the pictures: the orchestrator read the focus, Omarchy-like, configuration, GPU list and backdrop pictures. Each decision shows as specified, and after D69 the ring is on the focused control alone in Dusk, Snowday and both Omarchy-like themes;
  - the reruns on `d59c700` and `a7688b6` are in the table above.
- Sub-phase 8 started: Subagent 4 (code review), with the leads below.

### Sub-phase 8: the independent code review (2026-12-02)

- **The review.** Subagent 4 read every commit of the phase (90 up to `10e74fe`), the product's code in each in full, and the tests the leads named. Then it reviewed the whole project for logic errors, edge cases, error paths, leaks and reliability.
  - **Its verdict:** the code is careful, and the phase's commits did what their messages say. It found no behaviour change hidden in a refactor, no test that stopped testing what it tested, and no conflict between the specialists.
  - **Findings:** no Critical or High finding; 3 Medium and 9 Low (CRV-01 to CRV-12). Its Appendix A gives a verdict on every lead from Sub-phases 2 to 7 ([leads](#leads-for-the-specialists)).
- **Fixed** by the code review, each with a check that failed before its fix:
  - CRV-01 (`4083141`, Medium): the commit guard missed a tracked file replaced by a symbolic link, at commit and at push. A link whose target held a listed value reached a throwaway remote.
  - CRV-02 (`2e7853c`, Medium): a commit that only removed files ran none of the guard's Rust checks. It also closes ARC-02's gap: a removed spec file now runs them. AGENTS.md and the PRD's Testing Strategy say so.
  - CRV-06 (`de55170`): `odc-render`'s documentation link (outstanding issue 5, closed).
  - CRV-07 (`f4b0770`): three tests left a folder in `/tmp` at every run.
  - CRV-08 (`9a5218d`, `e1fea62`): stale comments.
- **The orchestrator's two follow-ups to the same agent** (plan D10):
  - **CRV-03 (Low).** The settings app's client waited for the service's replies inside the loop that takes its signals. So frames ahead of a reply could stall it for good, and a change that came during a read could be lost. The reviewer had left it for Phase 13, but no owner decision blocked it, so it went back to be fixed. The client now keeps every change that comes during a read and applies it after the read (`b02ba0d`). The fake service gained a delayed answer and a burst of frames (`0d13a70`), and a new weston test proves both cases.
  - **CRV-11 (Medium).** The orchestrator found it from the crash of the reviewer's own new test, and checked it in GTK 4.24.1's source. GTK falls back to its test accessibility context when no accessibility bus answers, or when `GTK_A11Y` names a backend this GTK lacks. Announcing through that context calls a function it doesn't have. So the settings app died on its first announcement in such a session; opening Configuration is one. The window now asks GTK to announce only where it can (`dfb4308`), with two tests: one died with SIGSEGV on the old window, and the other hears the announcements over AT-SPI. With it, CRV-12 (`a22a397`): the test kit's private buses end with their thread.
  - The orchestrator's brief had said `--only app` checks announcements. It doesn't: its scenarios read the accessible tree. The new AT-SPI test now listens for them, in process ([leads](#leads-for-the-specialists)).
- **The UI findings**, through the orchestrator to Sub-phase 7's designer and implementer (the common brief's route since that sub-phase closed):
  - **CRV-05.** Omarchy's picture picker frames a chosen picture 3 px wide, so under an Omarchy theme a chosen tile's frame is now 3 px (D67 revised, `49f044c`), as plan D13 asks.
  - **CRV-04.** What Omarchy's shell reads that the app didn't is now followed where the owner's rules cover it (D70, `da7e14b`):
    - a `pressed-color` the theme gives;
    - the picker's, the open list's and the tooltip's missing colours, which take Omarchy's own defaults;
    - the tooltip's border width;
    - a hover or focus border width of 0.

    The design is `5e659c9`, and the UI/UX report records it (`f2de0bd`).
  - **Corrected at the orchestrator's check:** D70 first changed decisions log D32's fallback for a missing `pressed-color`. D32 is one of the owner's decisions, and D12 settles only a colour the theme gives. So D32's fallback stands until the owner answers Q13.
  - **The stock themes look the same,** but for the chosen tile's 3 px frame. Omarchy's template writes no `pressed-color`, its normal and hover colours are both the foreground, and no stock theme ships its own `shell.toml`.
- **For the owner:**
  - Q11: Omarchy's other colour forms; P10-05 is the owner's list.
  - Q12: may GTK be told about the crash (decisions log D49).
  - Q13: D32's fallbacks against Omarchy's.
  - Q8 gets new evidence.
- **Left as notes:** CRV-09, CRV-10, and the empty bus folder a dead test leaves ([leads](#leads-for-the-specialists)).
- **Behaviour that changed,** each for a defect the reports prove:
  - the guard refuses a link whose target holds a listed value, and runs its checks for removals;
  - the settings app's client no longer stalls behind frames or loses a change made during a read;
  - the app no longer dies where GTK can't announce;
  - under an Omarchy theme, a chosen tile's frame is 3 px, and the theme's pressed colour, its zero state widths, its tooltip width and Omarchy's own defaults for a few missing keys are followed.

  The frames, the service, the contract, the settings keys, the polkit actions and the installed paths are as before.
- **Deferred to Sub-phase 10:** `app_real`, which drives the client's real reconnects. The crash's real cases (a session with no accessibility bus, an unsupported `GTK_A11Y`) are proved through GTK's source and the test context, not run.
- **Stopped twice by the usage limit**, each time without loss:
  - the code reviewer, at 10:03, right after its first follow-up began, after one read-only command; resumed at 13:31;
  - the designer, at 14:48, after reading three files; resumed at 18:32.
- **One test crash on this PC.** The reviewer's first run of its new client test, before it had the tests' announcer, crashed. It left:
  - a core dump of the test program in the system's store (13:44);
  - two of the test's private `dbus-daemon`s, which the agent ended after checking they were the test's own;
  - two empty folders in `/tmp`.

  That crash led to CRV-11.
- **The orchestrator's verification**, after each of the four rounds:
  - every commit is on the branch, the tree is clean and nothing is stashed;
  - every commit staged its files by path and went through the guard, with no `--no-verify`, amend, rebase, reset, stash or push in this repository. The reviewer's guard experiments, its pushes included, ran in throwaway repositories in its scratch folder, with git's `-c` options;
  - every commit has the repository's identity and no attribution line;
  - no system command:
    - its one `pacman` call was the read-only `-Qi gtk4` (the brief lists `pacman` for its changes);
    - its other reads of this PC were read-only: Omarchy's installed shell files, the installed GTK library's strings, `coredumpctl list`;
    - its outside lookups were public sources (GTK's source and documentation, git's and Rust's documentation, man7.org, the Linux kernel's source), with nothing personal in them;
  - the added lines name no fact about this PC; a test's `/home/…` link target is built from a made-up listed value;
  - the reports have the guideline's twelve sections. The UI follow-up's design and mockup sources are the designer's byte for byte, and its report differs from the designer's only in the implementer's sections 8, 9 and 11;
  - the pictures: the orchestrator read S-11's and S-15's;
  - the reruns are in the table above.
- **Paused at the owner's request:** Sub-phase 9 has not started. It begins in the next session, with the owner's thirteen questions (Q1 to Q13) put once, together.

### Sub-phase 9: the cross-phase integration assessment (from 2026-12-04)

- **Resumed** on 2026-12-04, in a new session, after the PC had been powered off.
  - The tree was clean at `ec7a8cc`.
  - No system package had changed since Sub-phase 8's checks (pacman's log).
  - The specialists' common brief (local) got this session's temporary-file folder and today's date.
  - `cargo test --workspace` on `ec7a8cc`: 791 passed, 0 failed, 6 ignored, 119 suites, as on `f2de0bd`, with nothing added to `/tmp`; `cargo doc --workspace --no-deps` with warnings as errors passed (3 to 10 s on a warm tree).
- **How it was assessed:**
  - the seven reports read together: their findings, their remaining concerns (section 10) and the code review's verdict on every lead (its Appendix A);
  - each part that two or more sub-phases changed, checked in the code;
  - the documents against the code, wherever the phase changed either.
- **Conflicting decisions: none between the specialists.** Where several changed one part, their changes compose:
  - **The commit guard** (ARC-02, SEC-02, SEC-06, RST-03, CRV-01, CRV-02): one list of paths, one message check and one name check, each made wider; AGENTS.md and the PRD's Testing Strategy describe what it does now. Its list still holds every repository file that a test or tool reads (path strings, `include_str!` and path joins across `crates/` and `tools/`), so solution review P5-08's rule still holds.
  - **The settings app** (D57 to D70, CLN-02, CRV-03, CRV-11):
    - D60's announcements and CRV-11's check compose: the window announces only where GTK can.
    - CRV-03 replays a change made during a read. The replay draws again but repeats no announcement: a banner, a lost reading and a note are announced once per change (`announce_once`), and "Refreshed" only on the Refresh call's reply (`client.rs`).
  - **The service** (SEC-03, SEC-05, SEC-14, RST-01, RST-02, RST-09, CLN-03 to CLN-06): the code review read the clean-code changes diff by diff against SEC-03's order and the refusal tests.
  - **The one conflict with an owner decision** was caught in Sub-phase 8: D70 against decisions log D32. It is Q13.
- **Duplicated or inconsistent implementations:**
  - **Two, both waiting for the owner:**
    - The theme reader falls back two ways. Where the designer's own decisions added keys (`[popups]`, `[tooltip]`, `[image-picker]`), it falls back as Omarchy's shell does; for `[controls]` it falls back as D32 decided (Q13).
    - It accepts fewer colour forms than Omarchy's shell does (Q11).
  - **One by choice:** the three journal writers stay apart (CLN-12).
- **Unintended interactions:**
  - D60 (Sub-phase 7) added announcements. That widened the app's exposure to GTK's crash where GTK has no accessibility backend. The code review found the crash and fixed it within the phase (CRV-11).
  - The guard now runs its full checks for more commits (ARC-02: the README; CRV-02: removals) and lints the app's display tests (RST-03). Commits are slower, with no defect (the Note under the questions).
- **Regressions and compatibility:** none open.
  - Outstanding issues 5 and 6 are closed and proven.
  - Issue 1 (the password checks) stays deferred to Sub-phase 10, and issue 4 (the CI-only checks) to the sign-off.
- **Unresolved findings:** every finding of the seven reports has one of four dispositions:
  - fixed, with its commit;
  - a question for the owner (Q1 to Q14);
  - left as a note, with its reason;
  - for Phase 13 (SEC-13, ARL-10, ARL-12).

  The final report lists them all. Two need a correction now, each by its owning specialist:
  1. **The sound helper's counting tests** (RST-18; the code review's Appendix A).
     - Three tests in `crates/odc-audio/tests/helper.rs` count the helper's tries in a fixed window that starts with the helper. Their floors hold only until a start about one second late, about twenty times this PC's.
     - They run in the PKGBUILD's `check()`, so a user who builds the package on a much slower PC could see the build fail for no fault.
     - The owner's rule for test margins (2026-11-17: about sixty times the measured figure, so that slower PCs pass) asks for more.
     - **Correction:** count from the first try, so the start's time no longer matters.
  2. **The design's S-15 row** names two pictures, while the test saves a third, `omarchy-fallbacks-gpu-list` (the UI/UX report's section 9). It goes to the designer with the next UI round.
- **Documents against the code:**
  - **Q3's draft** (the security review's Appendix A) describes the entry points as they were at the end of Sub-phase 3. Since then:
    - the settings app reads more of an Omarchy theme's `shell.toml` (D58, D66, D67, D70), with refusals of its own: NaN, infinities, alphas outside 0 to 1 and widths over 16 px (the code review's Appendix A);
    - the guard checks a link's target (CRV-01).

    If the owner approves Q3, the update is first brought up to the end of the phase.
  - **S-15** (above).
  - **Three PRD passages wait for the owner:** the System Footprint (ARL-02, Q9), the Decisions Log row on the account (ARL-09, Q10) and the service model's watched threads (ARC-03, Q1).
  - **Already in line with the phase as it stands:** AGENTS.md (148 lines), the README's status and phase list, and the PRD's phase table.
- **The questions** went to the owner on 2026-12-04, all together: Q1 to Q13, and Q14, which is new ([below](#questions-for-the-owner)).
- **The owner's answer**, the same day: "all as recommended" (plan D14).
- **The corrections**, built one specialist at a time. Each specialist is a new agent, since the earlier ones ended with the last session. Each gets its sub-phase's brief and a follow-up brief, and adds the follow-up to its own report. The order:
  1. **Architecture:** Q1 and Q2.
  2. **Rust:** Q8, with RST-18's counting tests (the correction above).
  3. **Arch Linux:** Q9 and Q10, then the package test.
  4. **UI/UX,** the designer and then its implementer: Q11, Q13 and S-15's row.
  5. **Security, last:** Q5 and Q7; Q4 checked; and Q3's update, brought up to the end of the phase with everything above.
  6. **The orchestrator:** Q12's draft, which stays local until the owner posts it.

  Q6, Q14 and the Note need no change now.
- **1. Architecture: Q1 and Q2 built** (2026-12-04, 13:10 to 14:15, a new agent briefed as Subagent 1). Its commits:
  - `8fb1f69` (ARC-14, new): a frame watcher's refusal test raced its first `Readings`. It failed once in a workspace run; a planted 200 ms delay made it fail every time, and the fix passes with it.
  - `a3b489a` (Q1a): the service's connection has a 5 s time limit on every call it makes: polkit's checks, the bus's, and its start's. A polkit check with no answer by then refuses the call with `NotAuthorized` and a warning line. Every refusal's line is now written in one place, which Q5 needs. `dbus.md` and `odc-ipc` say so. 5 s is half the watchdog's 10 s progress window, which a compile-time assertion holds; a `pkcheck` run took 5 to 7 ms here.
  - `135f579` (Q1b, Q1c): the watchdog's progress has a third part, the D-Bus side. It counts when the D-Bus side's loop starts, when each second's check starts, and when each polkit check ends, however it ends. The PRD's service model and its Decisions Log row "Service threads and supervision" say so.
  - `20dcf9e` (Q2): a lost bus connection ends the service with an error line and exit status 1 from the D-Bus thread, with no panic or core dump; the dev copy's recording is flushed first. A failed `READY=1` is unchanged.
  - `d89b1d9`: its report's follow-up (`architecture-review.md`, marked "Sub-phase 9").

  Each new test failed on a plant of the old behaviour first. Its own runs: `cargo test --workspace` 794 passed, 0 failed, 6 ignored, 119 suites; the package test 27 of 27 on `20dcf9e`, with the new tests in `check()`. Deferred to Sub-phase 10: `--only service` (the real bus and polkit, and the real watchdog), `--only music` and `app_real`.
- **The orchestrator's check of it** (plan D10):
  - the five commits are on the branch, the tree is clean and nothing is stashed;
  - each was staged by path and went through the guard; each has the repository's identity and no attribution line;
  - no system command: its `pacman` calls were read-only queries, its other reads `coredumpctl list` and manual pages;
  - its web reads were public documentation (polkit, systemd, zbus on docs.rs, Rust's standard library, man7.org);
  - the added lines name no fact about this PC: the tool versions they name are those of the manual pages read, as sources;
  - the report keeps its twelve sections, with each addition marked;
  - the reruns on `d89b1d9`: `cargo test --workspace` 794 passed, 0 failed, 6 ignored, 119 suites; clippy with `--all-features`, fmt, `cargo deny check`, the guard history (509 commits) and `cargo doc --workspace --no-deps` with warnings as errors, public and private, all passed; core dumps 73 before and after.
  - The design was read in the code:
    - the three progress times start together;
    - `READY=1` follows the bus name, so the watchdog starts after the D-Bus side's loop has counted its first progress;
    - the lost bus exits only when the service isn't stopping.
- **A leftover the check found, older than the phase** ([outstanding](#outstanding-issues-and-blockers) issue 7):
  - **What:** after the agent's package test, `/tmp` held 436 more files. They were 218 packages and their signatures, 255 MB of the PC's memory, all written at 14:01, while `pacstrap -N -c` built the test's root.
  - **The cause:** pacman's own fallback. In a rootless root, pacman can't write to the host's package cache, and libalpm then downloads into `/tmp` (`_alpm_filecache_setup`, `lib/libalpm/util.c` on pacman's main branch, read 2026-12-04). Its `TMPDIR` branch tests `stat()`'s result the wrong way round, so it is always `/tmp`.
  - **Since when:** every package test since Phase 11 Task 5 has done this. `/tmp` is cleared at each boot, which hid it.
  - **Against the documents:** AGENTS.md says the test "changes nothing on the PC".
  - **What was done:** the orchestrator removed the 436 files, each checked first by its write time and owner. The fix goes to the Arch Linux follow-up, as the package test's specialist.
- **2. Rust: Q8 and RST-18 built** (2026-12-04, 14:30 to 18:15, a new agent briefed as Subagent 7). Its commits:
  - `aee95b5` (Q8): the commit guard and CI build the documentation with warnings as errors, private items included (`cargo doc --workspace --no-deps --document-private-items`).
    - The flag reaches that one `cargo` only: in the guard, `RUSTDOCFLAGS` is set for its child, which also drops a `CARGO_ENCODED_RUSTDOCFLAGS` that Cargo would take first; in CI, it is set in that step alone. Set for the whole run, it would also reach the doctests of `cargo test`.
    - The private items cost nothing extra: the build takes about 14 s cold either way. In five planted cases, it caught all the public build caught, plus two faults in private items' comments.
    - A guarded commit takes 0.1 s more with nothing changed, under 1 s after a change to a leaf crate and up to about 9 s after a change to a crate most others use.
    - A new guard test commits a crate whose private comment links to nothing and expects a refusal. It failed on each of four weaker guards planted for the check.
    - AGENTS.md's Commands (149 lines), the README's development section and the PRD's Enforcement passage say so.
  - `c93b5df` (RST-18): the sound helper's three counting tests count from the first try. With `Watch()` answered 1.5 s late on purpose, the old counting failed all three and the new passed.
    - Measured here, the helper's start takes about 2 ms and a try under 3 ms beyond the timer's wait. The new windows leave at least 210 times the time of a try.
    - The code review had estimated the old margin at about twenty times this PC's start. Measured, it was about 500 to 900 times, so the old tests would have needed a far slower PC to fail. The start no longer matters either way.
    - The file's other waits were measured too; each has more than sixty times its figure, and none changed.
  - `1012a75`: its report's follow-up (`rust-review.md`, marked "Sub-phase 9").

  Its own runs: `cargo test --workspace` 795 passed, 0 failed, 6 ignored, 119 suites (the new guard test); `cargo test -p odc-audio --test helper` five times, 11 of 11 each; the package test 27 of 27 on `c93b5df`, since both changed test files run in `check()`.
  - It also corrected the brief: a whole-run `RUSTDOCFLAGS` reaches the doctests but didn't rebuild them here.
  - CI's run of the new step waits for the sign-off push (outstanding issue 4). Nothing of it needs the password checks.
- **Stopped once by the usage limit:**
  - **When:** at about 14:35, at the five-hour limit, before any commit.
  - **What it left:** one test file with temporary timing lines, its original saved in the agent's scratch folder. One of those lines locked a mutex twice, so the test run it had started hung until the agent came back.
  - **The resume:** after the reset, at 17:41, the same agent was resumed with its whole conversation. It ended the hung run (SIGTERM, its own process, checked first; no core dump), removed that run's empty bus folder from `/tmp`, and committed none of the timing lines.
- **Issue 7 again:** its package test left 538 more of pacman's downloads in `/tmp` (482 MB), all written during that run's `pacstrap`. The agent removed exactly those: the names new since its listing just before the run. The orchestrator checked the list: all 538 are packages or their signatures.
- **The orchestrator's check of it** (plan D10):
  - the three commits are on the branch, the tree is clean and nothing is stashed;
  - each was staged by path and went through the guard; each has the repository's identity and no attribution line;
  - no system command;
  - its web reads were Cargo's and rustdoc's documentation, and one search on GitHub Actions' step environment;
  - the added lines name no fact about this PC; the report keeps its twelve sections, with each addition marked;
  - the reruns on `1012a75`:
    - `cargo test --workspace` 795 passed, 0 failed, 6 ignored, 119 suites, with `/tmp` unchanged (29 entries) and core dumps 73 before and after;
    - clippy with `--all-features`, fmt, `cargo deny check`, the guard history (513 commits) and the documentation, public and private, all passed.
- **3. Arch Linux: Q9, Q10 and issue 7 built** (2026-12-07, 10:40 to 12:03, a new agent briefed as Subagent 6). Its commits:
  - `bc8672e` (Q9, ARL-02): the uninstall gives each of the cooler's hidraw nodes still in OpenDeepCool's group back to the kernel's `root:root 0600`.
    - It runs after the power counters and before the state folder, the account and the group go, and never in a chroot.
    - It finds the nodes as the udev rule does: a hidraw device whose own USB device, or a parent, has both of the cooler's IDs, never by number. A node an administrator's rule gave another group stays as it is.
    - A scriptlet test over a fake device tree covers seven nodes and the chroot. The test kit gained `FakeTree::usb_hid`, which `odc-device`'s own lookup finds.
    - The PRD's System Footprint, `packaging/FILES.md` and the README say what now happens.
  - `aaf801b` (Q9): `odc-dev teardown` does the same before its manifest's removals. It compares each node's group number with the group's, and acts only when its manifest lists the group; the test access leaves the nodes.
  - `7bab9cc` (Q10, ARL-09): the Decisions Log row "Packaging guidelines" cites the Arch Wiki's note on keeping a removed package's account (Users and groups, read 2026-12-07), with the mitigation. FILES.md and the README made no such claim.
  - `a9ee8b3` (issue 7, ARL-15, Medium): the package test gives `pacstrap -C` a pacman configuration of its own, written beside the root.
    - It lists a cache of the run's own first and the host's caches next, then holds the host's configuration as it is. pacman downloads into the first cache it can write and reads them all, so the host's packages are still reused.
    - Before pacstrap runs, `pacman-conf` must read the run's cache first. libalpm's fallback warning fails the step, a work path with a blank is refused, and the cleanup removes the cache with the root.
  - `b2d5d00` and `78cdac7` (ARL-16, Low, new): `pacstrap -N` exits 0 even when it fails, because its last command removes its copy of the configuration. The root step now also fails on pacstrap's own `==> ERROR:` line.
    - The first fix, `b2d5d00`, read both outputs and failed a good root: in every rootless root, the keyring's scriptlet prints its own `==> ERROR:` line on the standard output. The agent's own package test caught it.
    - `78cdac7` reads only the error output.
  - `e925a40`: its report's follow-up (`arch-linux-review.md`, marked "Sub-phase 9, 2026-12-07").

  Each new test failed first. Its own runs: `cargo test --workspace` 803 passed, 0 failed, 6 ignored, 119 suites; the package test 27 of 27 on `a9ee8b3` and on `78cdac7`, and failed at its root step on `b2d5d00` (the regression above). None of the three left a package file in `/tmp`. Deferred: a real `pacman -R` with `stat` on the node, at Phase 13's fresh install; a real `odc-dev teardown` (a system change). Nothing new for Sub-phase 10.
- **Stopped once, and replaced:**
  - **When:** its first agent started on 2026-12-04 at 18:23 and stopped seconds later, at the weekly usage limit, after two read-only commands. This session stopped at the same limit. The PC then lost power, at about 18:37, with nothing running.
  - **What it left:** nothing; it had only read.
  - **The checks on 2026-12-07, before anything else:** the tree clean at `f8318af`; `git fsck --full` found only dangling objects, and every tracked file matched its commit; no package had changed on the PC; `cargo test --workspace` gave 795 passed, 0 failed, 6 ignored, 119 suites again; deny and the guard history (514 commits) passed.
  - **The replacement:** the old agent couldn't be resumed, since its session had ended. A new agent got the same prompt, and was told that its predecessor had only read: the rule for an agent that can't be reached and changed nothing.
- **The orchestrator's check of it** (plan D10):
  - the seven commits are on the branch, the tree is clean and nothing is stashed;
  - each was staged by path and went through the guard; each has the repository's identity and no attribution line;
  - no system command: its `pacman` calls were read-only queries. Its two `pacstrap -N` probes ran rootless, in its scratch folder and under `target/`, and it removed both roots;
  - its web reads were public sources: pacman's, systemd's and the kernel's source, and the Arch Wiki;
  - the added lines name no fact about this PC; the report keeps its twelve sections, with each addition marked;
  - read in the code and on the PC:
    - the scriptlet's walk up from each node stops at `/sys`, and both IDs must be on one device;
    - the teardown reads the group's number before the group goes;
    - `/usr/bin/pacstrap` (arch-install-scripts 31) does end with `rm "$tmpfile"` in `-N` mode, as ARL-16 says;
    - both system units, which run as the account, set the four sandbox options the Decisions Log names;
  - the reruns on `e925a40`:
    - the package test 27 of 27, container real, in 10 min 35 s. Its root had 331 packages, 269 of them downloaded into the run's own cache. `/tmp`'s listing was the same before and after (23 entries, no package file), and the work folder was removed;
    - `cargo test --workspace` 803 passed, 0 failed, 6 ignored, 119 suites, with `/tmp` unchanged and core dumps 73 before and after;
    - clippy with `--all-features`, fmt, `cargo deny check`, the guard history (521 commits), the documentation, public and private, and `udevadm verify` (2 of 2) passed;
    - shellcheck found nothing; with `-o all`, it gave the style notes the report lists. `namcap PKGBUILD` gave only the Contributor note.
- **Issue 7 is closed** ([below](#outstanding-issues-and-blockers)).
- **4. UI/UX: Q11, Q13 and S-15's row built, with D75** (2026-12-07, 12:21 to 21:03). A new `ui-ux-designer` agent, briefed as Subagent 5, wrote the decisions; a new implementer built them and committed both (plan D7).
  - **The designer's decisions,** in the design's decisions log and the UI/UX report (UIX-25, UIX-26, S-16); no mockup or spec line changed:
    - **D71 (Q11):** every colour key of a theme's own `shell.toml` takes every form Omarchy's shell takes there: a palette role, `transparent`, a reference to another key, `#RGB`, `#RRGGBB` and `#RRGGBBAA`, `rgb()` and `rgba()` in hex and in decimal (a channel over 255 is 255, an alpha over 1 is 1), `0xAARRGGBB`, and a gradient's first colour.
      - Each is still parsed into numbers and written back as numbers (P10-05's reason).
      - The file is read line by line, as Omarchy's shell reads it (`parseShell`), no longer as TOML; `colors.toml` stays TOML.
    - **D72:** a chain of references ends at its first colour. A loop, a key the file doesn't have, a value that is no colour, or a 17th reference each gives the key's fallback and a problem line.
    - **D73 (Q13):** a missing or refused `[controls]` key falls back as Omarchy's shell does.
      - A pressed or focus colour takes the hover colour, and a border its state's colour.
      - An alpha takes Omarchy's own default: fills 0.04, hover 0.08, selected 0.18, pressed 0.22; borders 0.4, hover 0.25, selected 1.0.
      - `[style]` is read with `[controls]`, and Omarchy's defaults apply when the theme has no such section or no `shell.toml`.
      - Under an Omarchy theme this replaces Phase 10's D32, which stays as written.
    - **D74:** S-15 names its three pictures, `omarchy-fallbacks-gpu-list` included (the lead below); its checks stand.
    - **D75,** the architecture follow-up's question to judge: since `a3b489a` a polkit with no answer refuses too, so the app now words a refusal by logind's view of its own session, never by the error's text.
      - A remote or inactive session keeps today's words.
      - The session at the PC, or one logind can't place, reads "OpenDeepCool isn't allowed in this session" and "The service refused this session. The journal says why."; a refused change ends "The service refused it. The journal says why."
      - New picture S-16, `not-available-local-dusk`.
    - **One new question,** Q-UIX-6, [Q15 below](#questions-for-the-owner). Until the owner answers, the app keeps today's behaviour there.
  - **The orchestrator's check of the designer's work,** before the implementer started:
    - only the design and the report changed, and the designer read nothing on the web;
    - its reading of `parseShell` holds in Omarchy's shell (`Commons/Color.qml`): a line walker, in which a key given twice takes the later line;
    - nothing about this PC in its lines;
    - each decision dated 2026-12-07 with plan D14, and every acceptance check named as a test the implementer could write.
  - **The implementer's commits** (16:05 to 21:03):
    - `ea0db58`: the designer's text, the design and the report's section 7.
    - `b90b019` (D71, D72): the line reader, the forms and the references.
      - With them comes a saved proptest case (`crates/odc-app/proptest-regressions/theme/tests.txt`), as the project keeps two others.
      - A temporary comparison, never committed, gave the same tokens before and after for every made-up theme.
    - `1786c3f` (D73): the fallbacks, `[style]` and the defaults. Only the two made-up themes without a `shell.toml` drew differently, as the design's check K13 asks.
    - `3b59f56` (D75): the window sets the message's words at each render and announces them once per change.
      - In the AT-SPI scenarios, `not_available` now runs in a remote session and `refused` expects the local words.
      - `not_available_local` is new, which makes 31 scenarios.
    - `40eaead`: its report's follow-up (`ui-ux-review.md`'s sections 8, 9 and 11), marked "Sub-phase 9 (2026-12-07)", the form the designer's section 7 had begun.

    Each new test failed first:
    - D71 and D72: nine of the ten new tests, and the changed "not TOML" test. The tenth, the refused forms, passed already, since the old reader refused them too.
    - D73: sixteen tests.
    - D75: the model test; the other two didn't build against the old code.

    Its own runs:
    - `cargo test --workspace` before each code commit: 813, 819 and 819 passed, 0 failed, 6 ignored, 119 suites;
    - the weston tests once at the end, 239 passed, 1 ignored, 24 suites;
    - `--only app` 31 of 32 (`app_real` deferred).

    Where the design allowed two readings, its report's section 9 says which it built and why. Deferred: only `app_real`, to Sub-phase 10.
  - **Stopped twice by the usage limit, each resumed:**
    - **The designer:** at 12:46, at the five-hour limit, after 102 read-only calls and no edit. After the reset, at 15:31, the same agent was resumed.
    - **The implementer:** at 16:50, at the five-hour limit, after `ea0db58` and `b90b019`, with D73's edits uncommitted in `theme.rs` and its tests.
      - Its temporary test file was already gone, and nothing was left running.
      - After the reset, at 20:31, the same agent was resumed; it checked its work in progress and went on.
  - **The orchestrator's check of it** (plan D10):
    - the five commits are on the branch, the tree is clean and nothing is stashed;
    - each was staged by path and went through the guard; each has the repository's identity and no attribution line;
    - no system command and no other language; its temporary test file, copied in and removed by its own runs, was never committed;
    - its web reads were MDN's pages on JavaScript's whitespace class and lexical grammar, and Rust's standard library through Context7;
    - the added lines name no fact about this PC: they name a stock theme, and Omarchy's files by their path inside its shell;
    - the report keeps its twelve sections and three appendices;
    - the pictures, read: S-15's three as D74 says; S-5's two with the remote words and S-16 with the local ones;
    - an editor's warning that `not_available_local` is never used was stale: `scenarios/mod.rs` lists it, and clippy with warnings as errors passed;
    - the reruns on `40eaead`:
      - `cargo test --workspace` 819 passed, 0 failed, 6 ignored, 119 suites, with `/tmp` unchanged (26 entries) and core dumps 73 before and after;
      - clippy with `--all-features`, fmt, `cargo deny check`, the guard history (527 commits) and the documentation, public and private, passed;
      - the weston tests 239 passed, 0 failed, 1 ignored, 24 suites; `--only app` 31 of 32, weston real, with `app_real` failing as at the baseline (the packaged service runs without `--dev`; Sub-phase 10).
  - **Seen, and older than this work:** while its checks pass, `config_page.rs` prints four GTK critical lines (`gdk_seat_ungrab`), as it did on `6dac911`'s code. The headless weston has no seat. A lead for the final report.
  - **For the security follow-up:** the designer's three notes, in the leads below.
- **5. Security: Q3, Q4, Q5 and Q7 built** (2026-12-07, 21:18 to 22:12, a new agent briefed as Subagent 2). Its commits:
  - `f5d5f84` (Q5, SEC-08): a refused call's journal line names the caller's Unix user. Each user gets its first refusal's line at once, then at most one line a minute: the count of the rest, the most severe level among them and the last one's own line.
    - The limiter is `crates/odc-service/src/refusals.rs`, with an injected clock; the D-Bus side's check each second writes the counts that are due.
    - It keeps at most 64 users and one entry for the rest; callers whose user the bus doesn't give share one entry.
    - `docs/spec/dbus.md` gains "Refused calls in the journal", and D75's note in the design says the journal still says why.
  - `13ac48c` (the designer's lead from D75): the errors table, `odc-ipc`'s comment and D75's note list every case of `NotAuthorized`: polkit refused, its check failed or got no answer within 5 s, a call came with no sender, or a `Watch()` or `WatchFrames()` came from a caller whose user the bus doesn't give. Text only.
  - `2c6efff` (Q7, SEC-12): CI's three checkouts keep no token (`persist-credentials: false`), and its cargo commands use `Cargo.lock` as committed (`--locked`). AGENTS.md's CI line and the PRD's CI supply chain row say so.
  - `e58c767`: a test that `Watch()` and `WatchFrames()` refuse a caller whose user the bus doesn't give, a refusal the entry points' update names.
  - `3530e36` (Q3, ARC-06): the entry-points table's "Phase 12 update (2026-12-07)" in `project-overview.review.md`. Its draft in the report's Appendix A was first brought up to the end of the phase: polkit's 5 s limit, the watchdog, the exit on a lost bus, the limiter, D71 to D73, and the guard's link targets and removals.
  - `0bb4530`: its report's follow-up, marked "(Sub-phase 9, 2026-12-07)".

  Q4 is confirmed with no commit: `AttachAudio()` asks polkit first, as every call does (`6b49644`). It judged the Arch Linux follow-up's lead not a finding (the leads below), and raised no question for the owner. Two of its ten new tests were run against the faults they cover: on the old service, the twelve-connection test found twelve lines where it expects one, and the unknown-watcher test failed against a service that took an unknown user as user 0. Its own runs: `cargo test --workspace` 829 passed, 0 failed, 6 ignored, 119 suites; CI's changed commands built here with `--locked`. Deferred: `--only service`, to Sub-phase 10; CI's run, to the sign-off.
- **Its check waited until 2026-12-15:**
  - **Why:** this session stopped at its five-hour limit at 22:13, seconds after the report came in, before any check. The follow-up's agent couldn't be reached from the next session, so the check read its commits and its transcript.
  - **What changed meanwhile:** the owner updated the PC's packages on 2026-12-08 and 2026-12-09 (GTK, GLib, D-Bus, systemd, AT-SPI, PipeWire, WirePlumber and the kernel among them) and rebooted.
  - **What that asks of the coming checks:** Sub-phase 10 runs the bindings check against the new kernel headers, and the app's runs take Omarchy's new stock themes (the leads below).
- **The orchestrator's check of it** (plan D10, 2026-12-15):
  - the six commits are on the branch, the tree was clean and nothing was stashed;
  - each was staged by path and went through the guard; each has the repository's identity and no attribution line;
  - no system command: its `gh api` calls read `actions/checkout`'s tag and files, and one shell command appended a Rust test to `refusals.rs`;
  - its web reads: man7's user_namespaces(7), the D-Bus Specification, cargo-deny's book through Context7, and rustfmt's source;
  - the added lines name no fact about this PC; the report keeps its twelve sections and Appendix A, with each addition marked;
  - D75's two sentences in the design state what the contract says, so they need no designer's review;
  - the limiter, read in full (`refusals.rs`, `Shared::refusal`): bounded, and each user's first line written at once;
  - the reruns on `0bb4530`:
    - `cargo test --workspace` 829 passed, 0 failed, 6 ignored, 119 suites;
    - clippy with `--all-features`, fmt, the documentation, public and private, `cargo deny check` with and without `--locked`, the guard history (534 commits) and `udevadm verify` (2 of 2) passed;
    - `/tmp` unchanged (28 entries). No core dump: `coredumpctl` lists none now, since the journal starts on 2026-12-09 (73 before);
  - **one defect** ([issue 8](#outstanding-issues-and-blockers)): the clause `f5d5f84` added under `docs/spec/dbus.md`'s errors table said a call that fails inside the service leaves its journal line within each user's limit. The settings' save and `AttachAudio()`'s pipe write their error lines each time, outside it.
- **Its correction, with SEC-16** (2026-12-15, 20:56 to 21:20): a new agent, briefed as Subagent 2 with a correction brief, since the follow-up's agent couldn't be reached.
  - **It stopped at its first step, as briefed,** at 21:04, on finding the code differ from the brief:
    - since `dca9ed3` (Phase 7), `RotateScreen()` returned the save's result without `logged`, so a rotation that couldn't be saved wrote only the error line;
    - that line named neither the call nor its caller, and the limiter never counted it;
    - `Shared::change`'s comment (`300b109`) says every setter goes through it;
    - a probe test showed it, and was removed.
  - **The orchestrator chose the fix** under plan D10, with no question for the owner: an oversight, and only the journal changes. The same agent was resumed at 21:06. Its commits:
    - `68af156` (SEC-16, Low): `rotate_screen` goes through `Shared::change`, as every other setter does. Its test fails two rotations on an unwritable store: on the old code it found no call line; now it finds one, then the count a minute later.
    - `22e9545`: the clause says which lines count. A failed call's own line, which names the call and its caller, counts within each user's limit. The save's error line, and `AttachAudio()`'s when its pipe or reader thread can't be made, come each time, outside it.
    - `872bc9b`: its report (sections 5 and 8 to 12), marked "(Sub-phase 9, 2026-12-15)".
  - **Its judgment:** the error lines outside the limit stay, with no question for the owner:
    - only a caller polkit allows reaches them;
    - none can cause them at will: the state directory is 0700, and a pipe or a thread fails only when the service or the PC runs out;
    - they carry no text a caller chooses.
  - **Its runs:** the new test failed on the old code, then passed 5 of 5; `cargo test --workspace` 830 passed, 0 failed, 6 ignored, 119 suites; `odc-ipc`'s tests; the guard history (537 commits).
  - **A note it left:** a failed call's line says "refused", as it has since Phase 7, and so does the minute's count. For the final report.
- **The orchestrator's check of the correction** (plan D10):
  - the three commits are on the branch and the tree is clean;
  - each was staged by path and went through the guard; each has the repository's identity and no attribution line;
  - no system command; its probe test in `tests/dbus/settings.rs` was added and removed, leaving the file unchanged;
  - its web reads: MITRE's CWE-778, and the man7 pages pipe(2), pipe(7) and pthread_create(3);
  - nothing about this PC in its lines;
  - every D-Bus method read: no other call can fail inside the service outside `logged`. The watches, the reads and the test session's calls only refuse, through `refused`;
  - the reruns on `872bc9b`:
    - `cargo test --workspace` 830 passed, 0 failed, 6 ignored, 119 suites;
    - clippy with `--all-features`, fmt, the documentation, public and private, `cargo deny check` with and without `--locked`, the guard history (537 commits) and `udevadm verify` (2 of 2) passed;
    - `/tmp` unchanged by the reruns, and no core dump. Two `proc-macro-srv…` folders had appeared in `/tmp` during the agent's run: rust-analyzer's, started by the agents' editor support when `dbus.rs` was edited, not by the tests. They go when it ends.
- **Issue 3 is closed,** and issue 8 opened and closed ([below](#outstanding-issues-and-blockers)).
- **The owner's answers, 2026-12-15** (plan D15), each the recommended option:
  - **Q15:** (a) a colour's own alpha in a theme's `shell.toml` is combined with the key's as Omarchy's shell does, kind by kind; (b) an alpha out of range is clamped, with a problem line, and a quoted one is read as a number; (c) under an Omarchy theme the app also reads and watches the user's own `~/.config/omarchy/shell.toml`, merged as Omarchy merges it.
  - **Q12, put again:** GTK had fixed the crash itself on its main branch, so the owner chose a trimmed issue that asks only for the annotation (the leads below). The draft is rewritten and stays local until the owner posts it.
- **Next, Q15's round,** one agent at a time: a new `ui-ux-designer` agent writes the decisions against Omarchy's current shell, with the stock themes' changes (the leads below); a new implementer builds and commits them (plan D7). Then Sub-phase 9 closes.
- **The owner, 2026-12-16, on Q12 a third time** (plan D16): no GTK issue after all. The trimmed one would only have asked for an annotation that OpenDeepCool doesn't need, and the owner judged it not worth sending. Nothing in the code was there for the issue, so nothing is removed: `gtk_announces` (`crates/odc-app/src/ui/window.rs`) still keeps the app from GTK's crash, which no GTK release has fixed yet, and from asking for a context GTK doesn't give under `GTK_A11Y=none`, which the Rust binding takes as never empty (gtk4-rs 0.11.5's `at_context()`; glib 0.22.10 checks for a null pointer only in debug builds; read in the crates' sources on 2026-12-16). The local draft is deleted.
- **6. UI/UX: Q15 built, with D76 to D80** (2026-12-15 21:32 to 2026-12-16 07:26). A new `ui-ux-designer` agent, briefed as Subagent 5, wrote the decisions; a new implementer built them and committed both (plan D7).
  - **Baselines on `2f0c098`,** after the PC's package update, taken by the orchestrator while the designer ran (it edits documents only): the weston tests 239 passed, 0 failed, 1 ignored, 24 suites, as on 2026-12-07; `--only app` 31 of 32 (`app_real` as always); `cargo run -p odc-bindings -- --check` passed against the new kernel headers.
  - **The designer's decisions,** in the design's decisions log (D76 to D80, dated 2026-12-15 with plan D15), its new section "Answers decided on 2026-12-15, Omarchy's alphas and the user's own `shell.toml`", the spec's two Theme lines and the UI/UX report (UIX-27, new); no mockup changed:
    - **D76 (Q15 a):** a colour's own alpha is replaced by its key's in the five `[controls]` fills, the `[tooltip]` and `[popups]` backgrounds and the picture picker's two frames, and multiplied by it in every border, D73's stand-in and the chosen toggle's included, as Omarchy's shell does. `transparent` fills black at the fill's alpha.
    - **D77 (Q15 b):** the fifteen alpha keys are read as Omarchy's readers read them: a quoted one as JavaScript's `Number` reads a text, and one outside 0 to 1 clamped, with a new problem line. A number that isn't finite is still refused.
    - **D78 (Q15 c):** the user's own `$HOME/.config/omarchy/shell.toml`, read only while the window follows the Omarchy theme and watched live. It is merged over the theme's key by key, the user's keys winning, with references across both files and its problems under its own label. A sixth test flag, `--omarchy-config DIR`; a run given another test flag without it reads no user's file.
    - **D79 (UIX-27, Low, the designer's own):** each of the three files is opened read-only without blocking, and refused unless it is a plain file of 1 MiB at most in UTF-8, each refusal with its line. Before, a FIFO in a file's place froze the window.
    - **D80:** no stock theme draws differently. anduril-bluechip's figures join Appendix B, and the report's lines on `osaka-jade` are corrected (the stock themes' lead below).
    - No question for the owner.
  - **The orchestrator's check of the designer's work,** before the implementer started:
    - only the three allowed files changed;
    - its web reads were all primary: Quickshell's FileView, MDN's `Number`, ECMA-262's abstract operations, man7's fifo(7) and open(2), and Omarchy's repository on branch `quattro`;
    - no fact about this PC, and no home or install path, in an added line;
    - its reading of Omarchy's shell holds where compared (`Util.alpha`, `composed`, `canonicalColor`, `Border.cssColor`, `pickAlpha`, `clamp`, `mergeShell`, `parseShell`).

    No defect.
  - **The implementer's commits** (02:18 to 07:26):
    - `84899f3`: the designer's three files, as written.
    - `2cb8d28` (D76, D77): `Rgba::at` beside `times`, and one alpha reader for the fifteen keys.
    - `8616992` (D79): the non-blocking read, through rustix's `fs` feature. `odc-audio` already builds rustix with it, so there is no new crate and `Cargo.lock` is unchanged.
    - `d84b063` (D78): the user's file, the merge, the live watch and `--omarchy-config`. The documents it makes true come in the same commit: AGENTS.md's "Omarchy 4 theming" line, the README, the project overview's "Phase 12 update" and the PRD's Technical Approach, Theme (plan D15).
    - `19ec453`: its report's follow-up (`ui-ux-review.md`'s sections 8 to 11 and Appendix B), marked "(Sub-phase 9, 2026-12-15)".

    Each new test failed first:
    - D76 and D77: 12 tests.
    - D79: 4 of the 5 that build on the old code; the FIFO one failed at its 10 s limit.
    - D78: 12, 5 and 9 tests with three of its parts undone, and three weston checks.

    Its own runs:
    - `cargo test --workspace` before each commit: 840, 847, 867 and 867 passed, 0 failed, 6 ignored, 119 suites;
    - the weston tests once at the end: 281 passed, 1 ignored, 24 suites (37 new unit tests and 5 weston checks);
    - `--only app` 31 of 32;
    - D65's local check, rewritten, copied in for its run and deleted after it, never committed: the 24 stock themes gave 0 problem lines, and anduril-bluechip's figures from the code equal the designer's.

    Deferred: only `app_real`, to Sub-phase 10.
  - **Stopped once each by the usage limit, each resumed:**
    - **The designer:** at 22:13 on 2026-12-15, after 208 read-only calls and no edit. The same agent was resumed at 01:41.
    - **The implementer:** at 06:03, after `84899f3`, `2cb8d28` and `8616992`, with no edit for D78 yet and nothing running. The same agent was resumed at 06:42.
  - **The orchestrator's check of it** (plan D10):
    - the five commits are on the branch and the tree is clean;
    - each was staged by path and went through the guard; each has the repository's identity and no attribution line;
    - no system command (one `pacman -Q`, a query) and no other language;
    - its web reads: rustix's and Rust's `f64` documentation through Context7, and man7's path_resolution(7);
    - the added lines name no fact about this PC, and their one path under a home folder is made up, in a test;
    - the documents it changed say what the code does, and AGENTS.md stays under 200 lines (149);
    - two pictures read, the faint dark theme's Display page and S-15's Configuration page: nothing out of place;
    - the reruns on `4eb210b`:
      - `cargo test --workspace` 867 passed, 0 failed, 6 ignored, 119 suites, adding nothing to `/tmp`; no core dump;
      - clippy with `--all-features`, fmt, the documentation, public and private, `cargo deny check` with and without `--locked`, the guard history (546 commits) and `udevadm verify` (2 of 2) passed;
      - the weston tests 281 passed, 0 failed, 1 ignored, 24 suites; `--only app` 31 of 32, weston real, with `app_real` failing as at the baseline (Sub-phase 10);
    - **one defect** ([issue 9](#outstanding-issues-and-blockers)): its deliberately failing runs, the proofs that each new test fails first, had left 18 test folders in `/tmp` (4.2 MB of memory), and its final message said no failure was left behind. A passing run removes its folder, and a test that dies leaves it (CRV-12's note), so the code needs no change. The same agent, resumed, checked that each was its own and removed exactly those 18. The orchestrator's listing then matched the one taken before the round, but for a folder of the agents' own tool and one that another program removed meanwhile.
- **Sub-phase 9 closed** (2026-12-16). Every question put to the owner is answered and built: Q1 to Q14 (plan D14), Q15 (plan D15) and Q12 a third time (plan D16). Issues 3, 7, 8 and 9 are closed. Issue 1 waits for Sub-phase 10's password sitting, and issue 4 for the sign-off's CI run. The leads below that name the final report go to Sub-phase 11.

### Sub-phase 10: the final validation and regression testing (from 2026-12-16)

The plan's Sub-phase 10 runs every check the repository supports on the final commit and compares it with the baseline (Sub-phase 1). First the orchestrator runs every check that needs no password, one at a time. Then comes the owner's one password sitting (plan D1), for the real cooler.

- **Without a password** (2026-12-16, 10:19 to 10:50, on `6c9a8d1`, with the tree clean and `/tmp` and the core dumps listed first):

  | Check | Command | Baseline (`a27d4fa`) | Final (`6c9a8d1`) |
  |---|---|---|---|
  | Build | `cargo build --workspace` | Passed | Passed |
  | Layers 1 and 3 | `cargo test --workspace` | 751 passed, 0 failed, 6 ignored, 116 suites | 867 passed, 0 failed, 6 ignored, 119 suites |
  | Lint | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Passed (then without `--all-features`) | Passed |
  | Format | `cargo fmt --all --check` | Passed | Passed |
  | Documentation | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, with and without `--document-private-items` | Not in the baseline | Passed both ways |
  | Kernel structures | `cargo run -p odc-bindings -- --check` | Passed | Passed, against the kernel headers the PC's update brought |
  | udev rules | `udevadm verify --resolve-names=never` on both rules files | Passed | Passed, 2 of 2 |
  | Commit history | `cargo run --locked -p odc-guard -- history` | Passed | Passed: 547 commits, 0 binary files |
  | Dependency audit | `cargo deny check`, and with `--locked` | Passed, with three warnings | Passed both ways, no warning |
  | The app's display tests | `cargo test -p odc-app --features weston-tests` | 181 passed, 1 ignored | 281 passed, 0 failed, 1 ignored, 24 suites |
  | Layer 2, protocol | `cargo test -p odc-protocol --test differential_captures -- --ignored --nocapture` | Passed | Passed: 210,221 captured messages (15 start-ups, 210,206 frames), 0 mismatches |
  | Layer 2, drawing | the four `odc-render` differential tests | Passed | Passed, the four suites |
  | End to end, GPU ranking | `--only gpu-rank`, this PC's GPU capability required (`docs/local/`) | 6 of 6 | 6 of 6: the GPU real, the other drivers through fakes |
  | End to end, sensors | `--only sensors`, this PC's sensor capabilities required | 11 of 11; the sensor thread 0.070 % of one core | 11 of 11; the sensor thread 0.100 % of one core (its ceiling is 10 %); the CPU at 47 °C at most, read once a second by a separate sampler |
  | End to end, the app | `--only app --require weston` | 30 of 31 | 31 of 32; `app_real` waits for the sitting, as at the baseline |
  | End to end, the package | `--only package --require container` | 26 of 26 | 27 of 27 in 640 s; the AUR builds alike byte for byte, and `/tmp` unchanged |
  | The package, kept | `odc-pkg-test --repo . --work target/pkg-work --export <dir>` | Not run | 28 of 28 with the export, in 637 s: releases 1 and 2, kept for the sitting |

- **Every warning has its cause** (the guideline asks that none stays unexplained):
  - the weston tests' four GTK critical lines from `config_page.rs` (`gdk_seat_ungrab`): the headless weston has no seat (a lead, below);
  - their six GDK warnings from `theme_choice.rs`: the tests' fake portal serves only its settings (a lead, below);
  - the workspace tests' one panic line, at `crates/odc-e2e/tests/music_tools.rs:294`: a test that panics on purpose inside `catch_unwind`;
  - the build, clippy, the documentation and `cargo deny` print none.
- **The documents agree:**
  - `AGENTS.md` has 149 lines;
  - the README's "Installed on your system" lists exactly `packaging/FILES.md`'s paths, which a test holds, and `FILES.md` matches the PKGBUILD and the repository, which the tests and the package test hold;
  - the PRD's row, the plan and this file agree;
  - where the stock themes' counts changed, the documents date the change;
  - **one gap** ([issue 10](#outstanding-issues-and-blockers)): the PRD's System Footprint table named 16 of the package's 18 paths. It lacked the license folder and file, which `FILES.md` and the README list, and AGENTS.md rule 7 asks both lists to name every installed file. The gap dates from Phase 11 (`c3ad44e`).
- **Its correction** (10:51 to 10:57, by a new agent briefed as Subagent 6, since the Arch Linux specialists' sessions had ended):
  - `67b3192`: the PRD's row for the license. Its reason comes from the Arch Wiki's PKGBUILD article: each license "must have a corresponding entry in `/usr/share/licenses/`", and MIT's file is provided "as if it was a custom license". It also cites the package guidelines' Directories table.
  - `cfe2d06`: its report's sections 8, 9, 11 and 12, marked "(Sub-phase 10, 2026-12-16)".
  - No other list of installed paths needed the license, and no code, packaging or test changed.
- **The orchestrator's check of it** (plan D10):
  - the two commits were staged by path, with the repository's identity and no attribution line;
  - no system command;
  - its web reads were the Arch Wiki's two pages and its API, both primary, and it read PKGBUILD(5) locally;
  - its quotes are as the wiki gives them, read again;
  - all 18 paths are now named in the footprint;
  - the guard history (549 commits) passed, `/tmp` was unchanged, and there was no core dump.

  No defect.
- **The owner's sitting** (plan D1; 2026-12-16, 11:19 to 11:56, one password for each step). The orchestrator recorded the state first and compared it after each step.
  1. **The package, reinstalled** (11:19): release 1, built from `6c9a8d1`, installed with `pacman -U` over the PC's earlier build of 0.1.0-1. The commits after `6c9a8d1` change documents only.
     - pacman checked 41 files, 0 altered.
     - Its hook restarted the service, and the sound helper restarted itself when its program was replaced.
     - Both units stayed enabled, the cooler's node kept its group and mode, and the five polkit actions were listed.
     - `GetState` was the same as before.
  2. **The full end-to-end run on the cooler** (11:20 to 11:41, `--dev-interface`, every area, this PC's capabilities required, `docs/local/`): 236 of 236 passed (Phase 11a's sign-off: 234 of 235, its one failure a stray sound).
     - Every capability ran real except the GPU drivers this PC doesn't have, which ran through fakes.
     - The cooler: the 25 drawn modes, the test pictures, the reconnect and the reset. After each of these checks, the service took the cooler back within 300 ms.
     - The timing: 3000 frames, mean 100.001 ms (p50 96.26, p99 104.18, max 104.27), inside the PRD's 99.98 to 100.06 ms. Writes p50 4.36 ms, p99 8.21, max 8.41.
     - The music delay over 200 bursts: median 49.6 ms, p95 94.5, p99 102.0, max 103.6 (Phase 11a: about 50).
     - The service's examples and scenarios took 553 s (Phase 11: 551 s).
     - The app: 37 checks, among them `app_real`'s six against the real service ([issue 1](#outstanding-issues-and-blockers)).
     - The sensor thread: 0.070 % of one core.
  3. **The baseline** (11:46 to 11:56, mode 4, 600 s): mean CPU 0.21 % of one core (Phase 11a: 0.17 %; the PRD's Phase 7 reference: 0.21 %), peak RSS 5.9 MiB (5.9).
     - By thread: sensors 0.115 % (0.072), device 0.043 % (0.037), D-Bus 0.029 % (0.030), engine 0.025 % (0.033).
     - The difference is the sensor thread's. Phase 12 changed the sensor code once (`6c72ab2`), in a path that runs only when a power counter passes its range. The same build's sensor check measured 0.070 % and 0.100 % on the same day. So the difference reads as the PC's state, not a change.
     - 6000 writes: p50 4.25 ms, p99 8.18, max 8.32. 599 snapshots: p50 0.95 ms, p99 3.82, max 4.68.

  After each run:
  - the dev interface's drop-in was gone, and the service ran without `--dev`, its state folder at 0700;
  - the owner's settings were as before, the sound helper was active, and no test sink was left;
  - the cooler's node was unchanged, and there was no core dump;
  - `/tmp` held nothing of the runs': only the restarted services' private folders and the owner's own programs' files.
- **The CPU's temperature** ([Q16](#questions-for-the-owner)). The owner's rule is that tests never push the CPU towards 60 °C. A separate sampler read the CPU's temperature once a second through the sitting: 1,282 readings in step 2, 604 in step 3.
  - The tests' own CPU load, in the sensors' check, held 42 to 46 °C for five seconds, under its 50 °C stop, as in the first part (47 °C).
  - During the service checks, which load nothing, the sampler read bursts of 50 to 62 °C, at most 4 s each: 60 °C twice and 62 °C once. The journal names no process at those moments.
  - With no test running, a two-minute sample read the same kind of burst, up to 55 °C, when a program started on the PC. Step 3 peaked at 52 °C.
  - The owner decided on 2026-12-16 to record it and run nothing more.
- **Sub-phase 10 closed** (2026-12-16). Every check the repository supports passed on the final code, with and without the password. Issues 1 and 10 are closed; issue 4 waits for the sign-off's CI run.

### Sub-phase 11: the final report and handover (2026-12-16)

- **The checks the guideline asks for:**
  - the seven reports are present, each with the guideline's twelve sections;
  - every commit of the phase is named in this file: `git log a27d4fa..` against it found only Sub-phase 10's closing update, `e15f721`, which row 11 names;
  - the acceptance criteria are checked one by one in the report.
- **The report** (`03a7de8`, with the PRD row's link): [Phase 12 report](../reports/phase-12-deep-review.report.md).
  - It sums up the 119 findings, none Critical or High, by specialist, with the questions each put to the owner.
  - It keeps apart the resolved and unresolved issues, the implemented improvements, the deferred recommendations and the checks that could not run.
  - It holds the final validation against the baseline and against Phase 11a's sign-off.
- **The leads that named the final report** are all taken up there:
  - the Phase 13 items (ARL-10, ARL-12, SEC-13) and the notes left as they are (CRV-09, CRV-10, CRV-12);
  - the upstream defects behind ARL-15 and ARL-16, left to the owner;
  - the display tests' GTK lines;
  - the wording of a failed call's journal line;
  - GTK's announcement fix and when the guard's test-context check can go.
- **Three leads the report had to check:**
  - the "journal" wording: the app writes its lines to its standard error and has no journal writer, so the report recommends "its standard error";
  - the design's passage on Omarchy's install folders: they are the package's own, the same on every Omarchy, so rule 10 needs no change;
  - pair 12's rounding: the designer's choice, at its next round.
- **Sub-phase 11 closed** (2026-12-16), and with it the phase's eleven sub-phases. The owner's sign-off is next: CI's pinned actions brought to their newest releases, the push and CI's run (issue 4), the PRD row `complete` and the fast-forward of `main`.

### The sign-off (2026-12-16)

- **The owner's approval**, at about 13:20 ("Sign off now"), of the four steps the final report lists.
- **CI's pinned actions** (AGENTS.md: checked at each sign-off).
  - `actions/checkout` v7.0.1 is still its newest release. `jdx/mise-action` had five newer releases, the newest v5.6.2, published that day.
  - The pin change is CI configuration, so a security specialist made it (plan D5), a new agent with a brief: `7fb2538` (the three `uses:` lines to v5.6.2) and its report's additions `63713c7` (`security-review.md`, "(sign-off, 2026-12-16)").
  - It judged that no release since v5.3.0 needs a workflow change, and that pinning a release this fresh is sound: the job's token reads contents only, CI uses no secret and publishes nothing, and v5.6.2 hardens exactly CI's setup.
  - The orchestrator's check: no defect.
    - The tag was read again from mise-action's own repository: lightweight, `409a785`, identical to its `main`.
    - The quotes were read again from GitHub's documentation (secure use, workflow dependency lockfiles) and zizmor's `impostor-commit` audit.
    - Identity, no attribution, staging by path, no system command, writes only in its scratch folder; the guard history 555 commits; `/tmp` unchanged; no core dump.
- **The push.**
  - The orchestrator's first push named the repository's address instead of its remote. The guard's pre-push check then had no remote-tracking branches to leave out, checked the whole history, and refused the push at `311871e`, the October shell guard, whose own list of DeepCreative patterns matches the check. Nothing was pushed.
  - The push through the named remote checked the phase's 161 commits and went through, at `63713c7`.
- **CI's first run, 49850100396** (`63713c7`): `ui` and `privacy` passed, the new pin included. `test` failed one test (issue 11).
- **Issue 11's fix:** a Rust specialist, a new agent with a brief, confirmed the cause and fixed it.
  - `eee4082`: `FakeTree::replace` writes a new reading beside the file and renames it over (rename(2)). The load test uses it. A fake-clock test shows that one empty look costs the source until the 5 s scan, and a test of `replace` failed with `FakeTree::file` in its place.
  - Its report's additions: `023d800` (`rust-review.md`, "(sign-off, 2026-12-16)").
  - A reproduction with the writer paused between emptying and writing, kept out of the commit, gave 4.11 s in place and 20 ms with `replace`.
  - The registry's rule, the load, its 50 °C stop and the test's 1 s ceiling are unchanged.
  - It found no other test that rewrites a fake sysfs or proc file while another thread reads it. It names two races of another kind for later (the final report).
  - The orchestrator's check: no defect.
    - Only test code and test support changed. The reproduction test was deleted, never committed.
    - 869 passed, 0 failed, 6 ignored, 119 suites; the guard history 557 commits; `/tmp` unchanged; no core dump.
    - One slip: a read-only `pacman -Qo`, to name the package of rename(2)'s manual page, which its brief forbids by name. It changed nothing.
  - The CPU's temperature during that work: the load test ran alone twice, then a reading of 54 °C stopped the series at the 50 °C limit set for it. Builds and lints read 52 to 55 °C, back to 41 °C or less within seconds (the pattern of [Q16](#questions-for-the-owner)).
- **CI's second run, 49859994992** (`023d800`, 17:30 to 17:41 UTC): all three jobs passed, every step.
  - `test`: the dependency audit, format, the lint with `--all-features`, the documentation, 869 passed, 0 failed, 6 ignored in 119 suites, and the udev rules.
  - `ui`: the display tests 281 passed, 1 ignored, in 24 suites; the app's run through AT-SPI 31 passed (`app_real` not run: CI has no service).
  - `privacy`: every commit's identity, and no binary file.
  - Every checkout ran without a token and every cargo command with `--locked`. Issues 4 and 11 are closed.
- **Then:** this file's update, the final report's sign-off, the PRD row `complete` and the README's Phase 12 line, in one commit. `main` is fast-forwarded to the branch once CI passes on that commit.

## Leads for the specialists

From the baseline and the finished sub-phases. Each is the named specialist's to judge; none is a finding yet.

| Lead | From | For |
|---|---|---|
| `deny.toml` ignores three advisories that match no crate any more | Baseline | Security: judged in SEC-01 (the default scopes were the cause; the ignores stay) |
| The Phase 11a report names one of this PC's drivers in two lists of capabilities (solution review P12-10; AGENTS.md rule 10, drivers tied to the owner's PC) | Baseline | Security: fixed, SEC-07 |
| `Cargo.toml`'s comment still says Phase 12 for the alpha | Baseline | Rust: fixed, `48c8e38` (plan D6) |
| The PKGBUILD's two comments and `packaging/FILES.md` still say Phase 12 for the releases | Baseline | Arch Linux: fixed, ARL-06 (`e9b60e8`, plan D6) |
| Phase 11a's housekeeping left several large files unsplit and some changes undone on purpose, each with its reason (its report, "After the housekeeping"): read before proposing them again | Baseline | Clean code: none redone or undone (neither had the architecture, the Rust or the Arch review) |
| The D-Bus side waits on polkit without a time limit and is outside the watchdog: the availability side (Q1 waits for the owner) | ARC-03 | Security: judged in SEC-14 (evidence for Q1) |
| A lost bus ends the service with a core dump, which in a Music mode holds the latest sound window: who can read it (Q2 waits for the owner) | ARC-05 | Security: judged in SEC-15 (evidence for Q2) |
| The entry-points table, rule 5's reference, has stale rows: draft its "Phase 12 update" in the report, applied only with the owner's OK (Q3) | ARC-06 | Security: drafted in its report's Appendix A (Q3) |
| A failed `READY=1` leaves no journal line; a test needs `sd_notify` to take its socket as an argument | ARC-11 | Rust: fixed, RST-02 (whether the service also exits is Q2's) |
| The service's `Sensors` port repeats `odc_sensors::Readings` | ARC-12 | Clean code: fixed, CLN-03 (`4088766`) |
| Three shipped programs each write their own journal lines (the architecture review would leave it); the sound helper, the GPU helper and the boot switch set no panic hook, so their panics reach the journal at info (RST-11 would give them one, together with this) | ARC-13, RST-11 | Clean code: the two helpers fixed, CLN-07 (`dafc492`); the boot switch left (its caller logs its output); the writers stay apart, CLN-12 |
| The parity checklist's test checks that the spec files its `replaced:` rows link to exist, so renaming such a file skips the guard's checks | ARC-02 | Code review: fixed, CRV-02 (`2e7853c`): a commit that removes a spec file now runs the checks |
| The new packaging test panics on a path dependency outside the workspace, on purpose | ARC-01 | Code review: judged in its Appendix A |
| The settings and ranking files are checked by path, then opened by path; an optional hardening (open with `O_NOFOLLOW` and `O_NONBLOCK`, check the opened file, read at most the limit plus one), since no privilege boundary is crossed | SEC-09 | Rust: judged in RST-10, left (only the service's own account can write the folder) |
| A counter's wrap overflowed and stopped the service (`overflow-checks` with `panic = "abort"`): the same pattern may exist elsewhere | SEC-05 | Rust: the tick count, fixed in RST-09; nothing else found (RST-13) |
| The GPU-rank unit lacked the state directory's mode: check every unit's directories and modes against systemd.exec(5) and `packaging/FILES.md` | SEC-04 | Arch Linux: judged (both system units 0700 with `UMask=0077`, as FILES.md and the README say); the dev copy's drop-ins are ARL-14, a note |
| The PKGBUILD's `validpgpkeys` and checksum stay empty until Phase 13's first release, and the build fails closed until then: leave them | SEC-13 | Arch Linux: left, as asked; Phase 13's first release fills them |
| Review the security fixes on their own: the guard's message checks (git's comment character, the scissors line, the `--cleanup` modes) and name checks, and the refusal test's method table, which must grow with the contract | SEC-02, SEC-03, SEC-06 | Code review: judged in its Appendix A; it found the guard missed a file replaced by a link (CRV-01, fixed in `4083141`) and two message edge cases (CRV-09, notes) |
| Every later change must pass the workspace's new lints; `odc-gpu-rank` repeats the list, and its `tests/lints.rs` fails when the two differ but for `unsafe_code`, on purpose | RST-04 | Clean code, UI/UX, Code review: respected |
| The tick's allocations were measured, 0.23–0.40 µs a tick, and left: not worth a change for speed | RST-12 | Clean code: respected |
| A panic's lines and the service's start rely on journald's `<N>` prefixes and on `READY=1`: the units' side (`SyslogLevelPrefix=`, `Type=notify`, `TimeoutStartSec=`); the release build's flags (LTO, codegen units, makepkg.conf's) were left to the Arch review | RST-01, RST-02; the Rust review's section 3 | Arch Linux: the units' side checked offline (no unit overrides `SyslogLevelPrefix=`; the service starts within systemd's default timeout); the flags judged in ARL-10 and ARL-11, left |
| CI's clippy now builds the app's display-test targets (`--all-features`): CI's Arch container must compile them, which only the sign-off's CI run proves | RST-03 | Arch Linux: judged (the targets add no dependency); the sign-off's CI run proves it |
| Review the Rust fixes on their own: the panic hook through the journal writer, `sd_notify_to` (abstract names, paths that aren't UTF-8; a `vsock:` address stays unsupported, unverified), `due_at`, the lints test and the `mod bindings` exemption, zbus's features (no `ObjectManager` anywhere) | RST-01, RST-02, RST-04, RST-07, RST-09 | Code review: judged in its Appendix A |
| Two new comments give the tick deadline's fix as RST-10; the report's number is RST-09 (`crates/odc-service/src/runtime.rs:237`, `crates/odc-service/tests/runtime.rs:226`) | The orchestrator's check of Sub-phase 4 | Code review: fixed, CRV-08 (`9a5218d`) |
| Each `cargo test --workspace`, so each guarded commit, leaves three folders in `/tmp`: the tests behind `folder("choice")` in `crates/odc-e2e/src/music.rs` and `scratch("snapshot-walk")` and `scratch("snapshot-sha")` in `crates/odc-pkg-test/src/snapshot.rs` clear their folder before they run, never after; 34 of each on 2026-11-25, about 400 KiB; the code is older than this phase | The orchestrator's check of Sub-phase 4 | Code review: fixed, CRV-07 (`f4b0770`); no other test leaves a folder |
| A few tests wait real time to show that something doesn't happen (the sound helper's, up to 2.5 s; the service's audio; the app's harness): too short on a much slower PC? | RST-18 | Code review: judged in its Appendix A |
| `crates/odc-pkg-test/src/run.rs` grew to 1,586 lines with the namcap check (about 160, with its unit tests); Phase 11a's step 23 left the file unsplit as one cohesive sequence | ARL-01 | Clean code: the namcap reading moved to a module of its own, CLN-08 (`a03cab1`, 1,452 lines left) |
| Review the namcap check on its own: namcap exits 0 whatever it finds and prints an unreadable package as a plain `Error:` line; its list of five explained run-time dependencies (`dbus`, `hwdata`, `pipewire-audio`, `polkit`, `systemd`) must follow the PKGBUILD's `depends`, which a unit test keeps it within, and a new dependency fails the check until it is explained | ARL-01 | Code review: judged in its Appendix A |
| Review the other Arch fixes on their own: `checkdepends` in the package test's root, and the launcher-entry check, which reads `desktop-file-validate`'s output because it exits 0 on hints | ARL-04, ARL-05 | Code review: judged in its Appendix A |
| The dev copy's GPU-rank drop-in names no state directory mode, so a helper started by hand while the dev service runs leaves 0700 until the next restart (development only) | ARL-14 | Code review: judged in its Appendix A |
| For Phase 13, in the final report's recommendations: measure `lto = "thin"` and `codegen-units = 1` if size matters (ARL-10); a `systemd>=257` floor if derivatives hold packages back (ARL-12); `validpgpkeys` and the checksum filled before the first tag is announced (SEC-13) | ARL-10, ARL-12, SEC-13 | The final report (Sub-phase 11) |
| The documentation build fails since `47dd9be`: `odc-render`'s public documentation links to the private `Band::of` (`crates/odc-render/src/lib.rs:78`); `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"` fails with and without private items, where RST-05 had left it clean. Fix it, and check the documentation builds after the phase's other changes | The orchestrator's check of Sub-phase 6 | Code review: fixed, CRV-06 (`de55170`); outstanding issue 5 closed |
| Review the clean-code changes on their own: `Band::of` against `display.md`'s Values and `music.md`'s Value area; `Shared::change` and `Shared::session` against the refusal tests; the generic tap and the lock helper; the helpers' panic hooks | CLN-01, CLN-04 to CLN-07 | Code review: judged in its Appendix A |
| One helper for the app's `opendeepcool: ` log prefix; `Area::ALL` and a test that `odc-e2e`'s usage text names every capability and area: recommendations, not done | CLN-12, CLN-15 | Code review: weighed in its Appendix A |
| The live tiles take a value's strip from the renderer's picture alone (`822402a`); the bug report's list of programs is held to `packaging/FILES.md` (`b777bd2`); `ThemeCard`'s four flags were left as they are (CLN-14) | CLN-02, CLN-10, CLN-14 | UI/UX: respected (the strip, the list and the flags unchanged) |
| Review the UI/UX changes on their own: `theme.rs`'s reading of `shell.toml`'s `[tooltip]`, `[popups]`, `[hyprland]` and `[image-picker]` and of `selected-border-width` (the template's fallbacks, the problem lines, and no value the theme gives changed: plan D12); `window_style::inactive_alpha` and the `:backdrop` tokens; the window class `omarchy` from `follow.rs`; D68's size group; D60's announcements; D62's limits | D58, D60, D62, D66 to D68 | Code review: judged in its Appendix A; CRV-04 and CRV-05 went to the designer (D70, D67 revised), and the colour forms to the owner (Q11) |
| Tests that stand in for what the headless weston can't do: S-14 sets GTK's backdrop state itself, so a real loss of focus is never tested; S-7 checks the gear, because the kiosk shell fullscreens the window and GTK hides its header bar; no test hovers a tooltip | D64, D66 | Code review: judged in its Appendix A (S-14 sets the flag GTK itself sets once the compositor reports the window unfocused) |
| GTK gives `:focus-visible` to every ancestor of the focus widget, which a universal rule turned into rings on every container until D69: check `app.css`'s other state selectors against how GTK 4.24 propagates each state | D69 | Code review: judged in its Appendix A |
| The app's shared test helper grew by about 300 lines (S-1's state builders, the made-up Omarchy-like themes, `ring_alone`): duplication with the app's own code, and the themes stay made up (rules 12 and 14) | D64, D69 | Code review: judged (its Appendix A; none of the made-up themes' 25 colours is in a stock theme) |
| The security review's draft of the entry-points table's "Phase 12 update" (Q3): if the owner approves it, its line on the commit guard adds "a link's target" (CRV-01), and the guard now runs its checks for removals too (CRV-02) | CRV-01, CRV-02 | Sub-phase 9: judged; the draft also predates the theme reader's new inputs (D58, D66, D67, D70), so Q3 now says it is brought up to the end of the phase first |
| The design's S-15 row names two pictures; the test also saves the open list beside the page as `omarchy-fallbacks-gpu-list`, because GTK draws the list on a surface of its own (the UI/UX report's section 9) | The UI follow-up of Sub-phase 8 | Sub-phase 9: confirmed (`crates/odc-app/tests/config_page.rs` saves it; the design's table named two); corrected by D74 (`ea0db58`) |
| The app's end-to-end AT-SPI scenarios read the accessible tree but never listen for announcements; `announce_atspi.rs` now does, in process. Adding it to the scenarios is a recommendation for Phase 13 or as the owner prefers | CRV-11 | Sub-phase 9: put to the owner as Q14 |
| The sound helper's counting tests hold only until a start about one second late, about twenty times this PC's, and they run in the PKGBUILD's `check()` | RST-18, the code review's Appendix A | Sub-phase 9: a correction, under the owner's rule for test margins (2026-11-17) |
| Notes left as they are: two edge cases of the commit message check (CRV-09); a dev-interface `ReleaseCooler()` that can wait for the rest of the service's run after its caller leaves (CRV-10); a test that dies leaves its empty bus folder in `/tmp` (CRV-12) | CRV-09, CRV-10, CRV-12 | The final report |
| Review on their own the two new steps that run as root: `post_remove`'s `_odc_cooler_nodes` and `odc-dev teardown`'s `nodes_to_reset`. Each finds the cooler's node through `/sys`, checks its group (the scriptlet by name, the teardown by number), then changes its owner and mode: a node replaced in between, by a replug within that moment, would be changed too | ARL-02's fix (`bc8672e`, `aaf801b`) | Security: judged, not a finding (its report's section 10). A replug in that moment would only take access away from one device until its next udev event, and needs a removal run as root at that very moment (CWE-367, accepted); no user can plant a link or a file under `/dev` or `/sys` |
| Two upstream defects lie behind ARL-15 and ARL-16: libalpm's `TMPDIR` test is the wrong way round, and `pacstrap -N` exits 0 when it fails. Whether either is reported upstream is unverified; the package test no longer depends on either. Reporting them is the owner's call, as Q12's is | ARL-15, ARL-16 | The final report (Sub-phase 11) |
| `docs/spec/dbus.md`'s errors table says `NotAuthorized` means polkit refused or didn't answer, but the service also returns it to a call with no sender, and to `Watch()` and `WatchFrames()` when the bus doesn't say whose the caller is (`crates/odc-service/src/dbus.rs`): the contract's text, not the contract | The UI/UX follow-up's designer (D75) | Security: fixed, `13ac48c` (the table, `odc-ipc`'s comment and D75's note; text only) |
| Q3's "Phase 12 update" must also take in D71 to D73: `shell.toml` read line by line, Omarchy's forms each parsed into numbers, references with a limit of 16, channels and alphas capped | D71–D73 | Security: taken in, `3530e36` |
| D75's words for a refused session at the PC end "The journal says why", which holds only while Q5's limiter keeps each caller's first refused line, as Q5's answer says | D75 | Security: holds. The limiter writes each user's first refused line at once, and the rest in the minute's count with the last one's own line (`f5d5f84`); D75's note says so |
| `crates/odc-app/tests/config_page.rs` prints four GTK critical lines (`gdk_seat_ungrab: assertion 'GDK_IS_SEAT (seat)' failed`) while its checks pass, since before Sub-phase 9: the headless weston has no seat | The UI/UX follow-up's implementer | The final report (Sub-phase 11) |
| Omarchy's stock themes changed (its repository, branch `quattro`, read 2026-12-15): still 24, with `osaka-jade` gone and `anduril-bluechip` new, and every one now has a `colors.toml`, so no stock theme takes the app's "no `colors.toml`" path any more. As on 2026-12-07, no stock theme ships a `shell.toml`, and `tokyo-night` ships a `shell.lock.toml`, which the app doesn't read. The UI/UX report names `osaka-jade` as that path's stock case (its sections 2, 9 and 10, its Appendix A2 and Appendix B) | The orchestrator's check of the security follow-up | UI/UX (Q15's round): done in `84899f3` (D80). The report's lines on `osaka-jade` are corrected and anduril-bluechip's figures are in Appendix B, checked from the code in `19ec453`. The lost case is judged: a made-up theme in the tests takes that path (D78's R2). The app's runs stay for Sub-phase 10 |
| A failed call's own journal line says "refused" ("… refused: the settings can't be saved: …"), and so does the minute's count, as since Phase 7 | SEC-16's correction | The final report (Sub-phase 11) |
| GTK fixed the announcement crash on its main branch: `209d46ff`, "a11y: Give GtkATContext a default announce" (2026-12-09), in no release yet (4.24.2 and 4.25.1 predate it). There, `gtk_accessible_get_at_context()` is still not annotated `(nullable)` (read on `main` at `09b18c3f`, 2026-12-14), and GNOME's tracker has no issue that asks for it | CRV-11, Q12 | No issue (plan D16, 2026-12-16, which supersedes D15's trimmed issue); the final report records GTK's fix, and that the guard's test-context check can go once a GTK release with the fix is the oldest a user can have |
| The design, since before Sub-phase 9, and the spec's Theme line (`84899f3`) say the app's lines go to "the journal". The app writes them to its standard error (`crates/odc-app/src/main.rs`), which reaches the user's journal only when the desktop's launcher connects it | The orchestrator's check of the Q15 designer | The final report (Sub-phase 11): check it and word it |
| The design's "What Omarchy does, read on 2026-11-22" (its Window opacity section, `4edf4bc`) names the folders where Omarchy's package installs its files. Since Sub-phase 9 the briefs name Omarchy's files by their path inside its own tree. Those folders are the package's, the same on every Omarchy, so they say nothing about this PC | The Q15 designer (the UI/UX report's section 10) | The final report (Sub-phase 11): whether to reword them |
| Appendix B's pair 12, the unlit dot, is the blend unrounded, while the preview draws `Tokens::unlit()`, rounded per channel. With the rounded colour, five stock themes' figures would move one step in the last digit (lumon 7.7, nord 5.5, ristretto 6.9, tokyo-night 5.5, vantablack 12.3), none near 3:1 | The Q15 implementer (the UI/UX report's sections 9 and 10) | The final report (Sub-phase 11): which figure the table gives is the designer's choice, at its next round |
| `crates/odc-app/tests/theme_choice.rs`'s three tests print six GDK warnings, two each (`Cannot get portal org.freedesktop.host.portal.Registry version`, and the same for `org.freedesktop.portal.Inhibit`), while their checks pass: the tests' fake portal (`odc_testkit::portal`) serves only `org.freedesktop.portal.Settings`. Seen since the PC's package update of 2026-12-08; whether that update brought them is unknown, since the older outputs are gone | The orchestrator's baselines on `2f0c098` | The final report (Sub-phase 11), with the `gdk_seat_ungrab` lines |

## Outstanding issues and blockers

Every failure or regression found at any check, whichever sub-agent caused or found it, stays in this table until a commit fixes it and a rerun proves it, and Sub-phases 9 and 10 check that none is left (plan D10, owner 2026-11-26). From Sub-phase 7 on, one that the orchestrator's check finds is fixed at once by the specialist who caused it, before its sub-phase closes; issue 5, found before that decision, stays with the code review, as planned.

| # | Issue | Who | Status |
|---|---|---|---|
| 1 | The real-cooler checks need the owner's password | The owner, in Sub-phase 10 | Closed: the owner's sitting on 2026-12-16 ran them all on the final code, and all passed: the full run on the cooler 236 of 236, `app_real` among them, and the baseline ([the log](#sub-phase-10-the-final-validation-and-regression-testing-from-2026-12-16)) |
| 2 | Configuration comments named Releases as Phase 12 | The Rust and Arch Linux specialists | Closed: `Cargo.toml` (`48c8e38`), the PKGBUILD's two and `packaging/FILES.md` (`e9b60e8`) (plan D6) |
| 3 | ARC-03, ARC-05, ARC-06, SEC-08, SEC-10, SEC-12, RST-19, ARL-02 and ARL-09 need the owner's decision before anything is changed (plan, first invariant); SEC-03's change needs the owner's confirmation | The owner ([questions](#questions-for-the-owner) Q1–Q10) | Closed: answered on 2026-12-04, with Q11–Q14 (plan D14: all as recommended), and built in Sub-phase 9 by the owning specialists, one at a time: Q1 and Q2 (`8fb1f69`, `a3b489a`, `135f579`, `20dcf9e`), Q8 (`aee95b5`), Q9 (`bc8672e`, `aaf801b`), Q10 (`7bab9cc`), Q5 (`f5d5f84`), Q7 (`2c6efff`) and Q3 (`3530e36`); Q4 confirmed and Q6 left, as answered. Each was proven by the orchestrator's reruns, the last on `872bc9b`; what only CI or the real cooler proves stays in issues 4 and 1 |
| 4 | Checks only CI's Arch container proves: RST-03's clippy with `--all-features`, ARL-05's launcher-entry check with `desktop-file-utils` now named, and from Sub-phase 9 the documentation step (Q8, `aee95b5`) and Q7's checkouts and `--locked` | The sign-off's CI run (no push during the phase) | Closed: CI's run 49859994992 on `023d800` (2026-12-16) passed all three jobs, with the lint's `--all-features`, the documentation step, the workspace tests with `desktop-file-utils` installed, every checkout without a token and every cargo command with `--locked` ([the sign-off](#the-sign-off-2026-12-16)) |
| 5 | The documentation build fails with warnings as errors since `47dd9be` (`odc-render`'s public docs link to the private `Band::of`) | The code review (Sub-phase 8) | Closed: `de55170` (CRV-06); `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"`, with and without private items, passed in the orchestrator's reruns on `54d7186`, `443e4e6`, `f563308` and `f2de0bd` |
| 6 | With keyboard focus shown, the settings app drew its focus ring around every box that holds the focused control, as well as around the control, since `33112d0` (Phase 10); found by the UI/UX implementer in D64's pictures | The UI/UX designer and implementer (D69, UIX-22) | Closed: `2a644ac` and `12dfc03`; the check failed with the old rule and passes, and the orchestrator's rerun on `a7688b6` passed |
| 7 | The package test leaves pacman's downloads in `/tmp`, about 255 MB of memory a run: `pacstrap -N -c` can't write to the host's package cache, so libalpm falls back to `/tmp`. Since Phase 11 Task 5; AGENTS.md says the test changes nothing on the PC. Found at the Sub-phase 9 check of the architecture follow-up | The Arch Linux follow-up (Sub-phase 9) | Closed: `a9ee8b3` (ARL-15). The agent's package tests on `a9ee8b3` and `78cdac7`, and the orchestrator's rerun on `e925a40`, left no package file in `/tmp`, and its listing was unchanged. The 436 files of the first 2026-12-04 run were removed by the orchestrator, and the 538 of the second (the Rust follow-up's run) by that agent |
| 8 | `docs/spec/dbus.md`'s clause under the errors table, from `f5d5f84`, said a failed call's journal line counts within each user's limit; the save's and `AttachAudio()`'s error lines come each time. Behind it, since `dca9ed3` (Phase 7), a failed `RotateScreen()` wrote no line naming the call or its caller (SEC-16). Found at the orchestrator's check of the security follow-up, 2026-12-15 | The security specialist (a new agent with a correction brief, since the follow-up's couldn't be reached) | Closed: `68af156` (SEC-16; its test failed on the old code) and `22e9545` (the clause); the orchestrator's reruns on `872bc9b` passed |
| 9 | The Q15 implementer's deliberately failing runs, its proofs that each new test fails first (2026-12-16, at 02:55 and from 06:51 to 06:52), left 18 test folders in `/tmp`, 4.2 MB of memory, with FIFOs and files of mode 000 among them; its final message said no failure was left behind. A passing run removes its folder, and a test that dies leaves it (CRV-12's note). Found at the orchestrator's check, 2026-12-16 | The UI/UX implementer (the same agent, resumed) | Closed: it checked that each was its own (name, owner, time) and removed exactly those 18, each by its full name. No code change and no commit. The orchestrator's listing afterwards matched the one taken before the round, but for a folder of the agents' own tool and one that another program removed meanwhile |
| 10 | The PRD's System Footprint table didn't name the license folder and file the package installs (`/usr/share/licenses/opendeepcool/` and its `LICENSE`). `packaging/FILES.md` and the README list them, and AGENTS.md rule 7 asks both lists to name every installed file. Since Phase 11 (`c3ad44e`). Found at Sub-phase 10's documentation check, 2026-12-16 | The Arch Linux specialist (a new agent with a correction brief) | Closed: `67b3192` (the row, with its reason from the Arch Wiki's PKGBUILD article and the package guidelines), and its report `cfe2d06`. The orchestrator's check: all 18 paths named, the quotes as the wiki gives them, and the guard history (549 commits) passed |
| 11 | CI's first run at the sign-off push (49850100396, on `63713c7`) failed one test, `odc-e2e`'s `the_cpu_load_stops_itself_at_the_temperature_limit_and_only_there`: the load stopped 4.4 s after the test wrote the limit, not within its 1 s. The test rewrote its fake reading in place (emptied, then written), and a look in between cost the registry its source until its 5 s scan. Since Phase 11 (`8abc392`); seen in no recorded run on the development PC. Found at the sign-off, 2026-12-16 | The Rust specialist (a new agent with a brief) | Closed: `eee4082` (`FakeTree::replace`, which writes beside the file and renames it over; a fake-clock test of the cause; a test of `replace`), its report `023d800`, and CI's run 49859994992, which passed. The orchestrator's check: test code and test support only, 869 passed, the guard history 557 commits ([the sign-off](#the-sign-off-2026-12-16)) |

## Questions for the owner

Collected from the specialists' reports. They are put to the owner once, in Sub-phase 9, together, unless one blocks a sub-phase before then (the guideline, section 8: questions only when a decision prevents safe and correct execution). Until the owner answers, nothing they cover is changed. Q4 is the exception: it asks the owner to confirm a change already made under the owner's own rule. All fourteen were put to the owner on 2026-12-04; Q14 came from the Sub-phase 9 assessment. **The owner answered the same day: "all as recommended"** (plan D14), so each row's recommendation is now the owner's decision. Where a row gives two, the orchestrator's stands: for Q2, no change for a failed `READY=1`; for Q8, the documentation build in CI and in the guard. Q15 came later, from the UI/UX follow-up of Sub-phase 9 (2026-12-07); the security follow-up raised none. **The owner answered Q15 on 2026-12-15,** each part as recommended, and answered Q12 again once GTK had fixed the crash itself (plan D15). **On 2026-12-16 the owner answered Q12 a third time:** no issue is opened (plan D16). Q15 was built the same day, and no question is left for the owner.

| # | From | Question | The specialist's recommendation |
|---|---|---|---|
| Q1 | ARC-03 | Should the service's own D-Bus calls get a time limit, so that a polkit check that never answers becomes a refused call with a journal line? And should the D-Bus side's once-a-second check count as progress for the watchdog? Today the watchdog sees only the device and sensor threads (solution review P7-01), while OV-03's outcome says every thread. The security review adds (SEC-14): a caller who may not use OpenDeepCool can't stall the D-Bus side, as a test proves; only a polkit that stops answering everyone would | Yes to both (both reviews); the PRD's service model then names the D-Bus side among the watched threads |
| Q2 | ARC-05, ARC-11 | Should the service end with an error line and a failure exit when its bus connection ends, instead of a panic and a core dump? systemd restarts it the same way. The security review adds (SEC-15): the service's core dumps are readable by root alone, so the sound window they may hold exposes nothing beyond root. With it (ARC-11): should the service also exit when systemd can't be told it's ready? sd_notify(3)'s own sample code exits then; since `a4204aa` (RST-02) the service writes an error line, and systemd's start timeout stops it, as before | Yes, for a clear journal rather than for privacy; panics stay for bugs, and core dumps stay on (both reviews). For a failed `READY=1`, neither the architecture nor the Rust review recommends either way; the orchestrator recommends no change (the error line, and the service runs on): sd_notify(3) "generally" recommends ignoring the call's result, though its standalone sample exits, and systemd's start timeout already turns a lost `READY=1` into a failed start and a restart (freedesktop.org, sd_notify, read 2026-12-04) |
| Q3 | ARC-06 | May the entry-points table in `project-overview.review.md` get a dated "Phase 12 update" for its stale rows, as its Phase 11a update did? The draft describes the end of Sub-phase 3; the Sub-phase 9 assessment found it must first take in the theme reader's new inputs and refusals (D58, D66, D67, D70) and the guard's link targets (CRV-01) | Yes, as drafted in the security review's Appendix A, brought up to the end of the phase |
| Q4 | SEC-03 | `6b49644` makes `AttachAudio()` ask polkit before it checks the mode, so a caller polkit refuses learns nothing of the state. A Phase 9 test comment had credited the owner (2026-10-26) with the order "refused before polkit is asked"; the record gives that decision as sound only in the Music modes (OV-05; the Phase 9 plan), and `dbus.md` says every call is checked. Was the order meant too? | Keep polkit first, the contract's rule for every call; if the order was meant, Sub-phase 9 puts it back |
| Q5 | SEC-08 | Should the service limit its journal lines for refused calls: the first from each caller, then at most one a minute with a count? Today any local account can make it log up to journald's per-service limit (10,000 lines in 30 s), which pushes its other lines out | Yes |
| Q6 | SEC-10 | Should a watcher that keeps failing its check give up its slot to a new caller when a cap (8 per user, 32 in all) is reached? | No change for a PC with one user at a time; revisit if several accounts share one |
| Q7 | SEC-12 | Should CI's three checkouts get `persist-credentials: false`, and its cargo commands `--locked`, applied at the phase's sign-off, where a CI run proves them? | Yes |
| Q8 | RST-19 | Should CI build the documentation with warnings as errors (`cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"`), applied at the phase's sign-off together with Q7's changes? The 14 warnings that RST-05 fixed had built up unseen. The guard could run it too; it takes a few seconds on a warm build | Yes in CI, at the sign-off; the guard stays as it is. The code review adds (CRV-06): the phase produced a public-to-private documentation link twice, `47dd9be` and once in its own draft, which only a documentation build caught; it agrees, and says the guard could run it too. The orchestrator recommends both, CI and the guard: the build took 3 to 10 s on a warm tree on 2026-12-04, and the slip that was committed (`47dd9be`) passed the guard and was found only by the orchestrator's check, by hand |
| Q9 | ARL-02 | After `pacman -R`, the cooler's device node keeps the deleted group's number, mode 0660, until the cooler is plugged in again or the PC restarts: udev keeps a group that no rule sets (systemd's source), and the kernel names none for a hidraw node. The PRD's System Footprint, FILES.md and the README say the uninstall's udev reload ends the access at once. Should `post_remove` and `odc-dev teardown` give the node back to root (`root:root 0600`) themselves, touching only a node whose group is still OpenDeepCool's, as they already do for the power counters? | Yes, with a scriptlet test over a fake device tree, checked at the next real uninstall; otherwise the three documents say the node keeps the number until the cooler is plugged in again or the PC restarts |
| Q10 | ARL-09 | The Arch Wiki (Users and groups) says package removal keeps a system account on purpose, so that files it made aren't left to a number a later account may get; the PRD's Decisions Log says Arch's guidelines are silent on it. OpenDeepCool deletes the account (owner, 2026-10-24). Keep that? | Keep deleting it: the state folder goes first, and the sandbox lets the account write nothing else (ARL-02 aside); correct the Decisions Log row to cite the wiki's note and this mitigation |
| Q11 | CRV-04 (Q-CRV-1) | Under an Omarchy theme the app shows the theme's colours as the theme gives them (plan D12), but its theme reader accepts only the colour forms P10-05 lists. Omarchy's own shell also takes palette roles (`accent`, `foreground` and so on), `transparent`, references to other `shell.toml` keys, `#RGB`, decimal `rgb()` and `rgba()`, and `0xAARRGGBB`. Should the app take them too, so that a theme that writes them looks the same in both? No stock theme writes them | Yes, as the designer specifies, each value still parsed and written back as numbers; low priority (the code review) |
| Q12 | CRV-11 (Q-CRV-2) | GTK's test accessibility context has no announce function, so an announcement crashes any app GTK falls back to it for; since `dfb4308` the settings app no longer asks GTK to announce there. May the project open a GTK issue about it, and ask for `gtk_accessible_get_at_context` to be marked as able to return nothing? Phase 10's decisions log D49 left it unreported without the owner's OK | Yes (the code review). **Put again on 2026-12-15** (plan D15): GTK fixed the crash on its main branch (`209d46ff`, 2026-12-09, in no release yet), and the owner chose a trimmed issue that asks only for the annotation, which `main` still lacks; the owner posts it. **Answered a third time on 2026-12-16** (plan D16): no issue; the app doesn't need the annotation, and its guard stays whole |
| Q13 | UIX-24 (Q-UIX-5) | When a theme's own `shell.toml` leaves out `[controls]` keys, Phase 10's decisions log D32 falls back to the theme's foreground for a missing colour, to `normal-color` for a missing `pressed-color`, and to OpenDeepCool's own alphas for a missing alpha. Omarchy's shell falls back to each state's own colour, a missing focus colour or alpha to the hover one, a missing `pressed-color` to `hover-cursor-color`, and missing alphas to its own defaults. Should the app follow Omarchy's fallbacks? No stock theme leaves a key out, and in Omarchy's template `normal-color` and `hover-cursor-color` are both the foreground | Yes, as plan D12 implies; low priority (the designer) |
| Q14 | CRV-11; the code review's section 10 | The end-to-end run of the app (`--only app`) reads its accessible tree through AT-SPI but never listens for its announcements (D60); the in-process weston test `announce_atspi` does, through GTK's real AT-SPI backend. Should the end-to-end scenarios listen for them too, in this phase, or in Phase 13? | Phase 13 (the code review left it to the owner): the in-process test already covers the window's real path, and the end-to-end check would add only the program's start-up |
| Q15 | UIX-24, UIX-25 (Q-UIX-6) | After D71 to D73, three places remain where a theme's own `shell.toml` is drawn differently from Omarchy's shell, each kept by an owner decision. **(a)** A colour's own alpha (`#RRGGBBAA`, `rgba(…)`, `0xAARRGGBB`): Omarchy's shell replaces it with the key's alpha in a fill and in the picture picker's frames, and multiplies the two in a border; the app multiplies them everywhere (Phase 10's decisions log D39). **(b)** An alpha outside 0 to 1, or written in quotes: Omarchy's shell clamps the first and reads the second as a number; the app refuses both (P10-05), so the key takes its fallback. **(c)** The user's own `~/.config/omarchy/shell.toml`, which Omarchy's shell reads over the theme's and watches live: the app doesn't read it. Should the app follow Omarchy in each? No stock theme is affected by any of the three | (a) Yes, kind by kind; (b) yes, with a problem line for a clamped value; (c) yes, read and watched under an Omarchy theme and merged the same way, which is one more file the app reads, so a change of scope. Each is low priority; until answered, each stays as built (the designer). **Answered on 2026-12-15:** each as recommended (plan D15). **Built on 2026-12-16** as D76 to D78 (`2cb8d28`, `d84b063`), with D79 (`8616992`) and D80, and checked ([the log](#sub-phase-9-the-cross-phase-integration-assessment-from-2026-12-04)) |
| Q16 | Sub-phase 10, the orchestrator's temperature sampler | During the full run on the cooler (2026-12-16), a separate once-a-second sampler of the CPU's temperature read bursts of 50 to 62 °C, at most 4 s each, while the service checks ran, which load nothing; the tests' own load stayed at 42 to 46 °C. Should the orchestrator look further, with a finer sampler and the processes behind each burst, before Sub-phase 10 closes? | Record it and run nothing more: the tests' own load stays under its stop, and the PC spikes the same way with no test running (the orchestrator). **Answered on 2026-12-16:** as recommended ([the log](#sub-phase-10-the-final-validation-and-regression-testing-from-2026-12-16)) |
| Note | ARC-02 | Since `140e94d`, a commit that touches only the README runs the guard's checks, about two and a half minutes, because two packaging tests read it | Keep it (P5-08's rule); otherwise the README leaves the list and its two tests run only with code |
