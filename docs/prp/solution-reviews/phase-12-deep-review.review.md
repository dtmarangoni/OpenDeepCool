# Phase 12 review: the deep review

**Review ID:** `phase-12-deep-review`
**Reviewed:** 2026-11-25, at commit `a27d4fa` (Phase 11a complete), on the owner's guideline and the plan written from it the same day
**Phase status in the PRD:** in progress (planned the same day)
**Inputs:** the owner's guideline, [`docs/prp/final-deep-review-guideline.md`](../final-deep-review-guideline.md); the [Phase 12 plan](../plans/phase-12-deep-review.plan.md); `AGENTS.md` and `CLAUDE.md`; the PRD (Phases 11a to 13, Decisions Log); `crates/odc-e2e/src/{lib,session,app}.rs`, `crates/odc-testkit/src/hardware.rs` and `crates/odc-pkg-test/src/candidate.rs`, read at that commit; the development PC's state, read the same day (see `docs/local/`)
**Overview:** [project-overview.review.md](project-overview.review.md) (unchanged: this phase adds no architecture)

This review checks the guideline against the project's rules before any specialist starts. It was written by the orchestrator in the same session as the plan. The owner answered its three questions on 2026-11-25, and the other findings follow from the rules themselves; each Outcome line says which.

## Verdict

The guideline fits the project. Its sequence (assessment, seven specialists one at a time, integration, validation, handover), its reports and its commit rules match AGENTS.md's way of working, and its autonomy is bounded by the same rules: never guess, owner decisions win, no system change without the owner's OK.

Three points would have stopped the run, and the owner settled them: the checks on the real cooler need the owner's password while the package is installed (P12-01); the dependency audit can't run on this PC (P12-02); and the guideline's own file, untracked, blocks the package test (P12-03). The other points are readings of the rules, recorded so that every specialist applies them the same way.

## Findings

### P12-01: The checks on the real cooler need the owner's password (High)

- **Evidence:** with the Arch package installed and its service running without `--dev`, every check that writes to the cooler or drives the service first needs the dev interface: `release_for_direct` refuses when the dev-service probe finds a service without `--dev` (`crates/odc-e2e/src/session.rs`; `crates/odc-testkit/src/hardware.rs`, `dev_service`), and the app's run against the real service fails the same way (`crates/odc-e2e/src/app.rs`, `against_the_service`). The fix the probe prints is `--dev-interface`, one `pkexec` step with the owner's password per run (Phase 11 plan, Task 9). The service checks also test the installed package's binary, so new service code needs a package built and installed first (`pkexec pacman -U`, a second password). The baseline's `--only app` run shows it: 30 of 31 checks passed, and `app_real` failed with that fix.
- **Effect:** AGENTS.md's Commands ask for these runs before each commit that touches the device, the drawing, the service, D-Bus or sound. Unattended, a specialist can't run them.
- **Recommendation:** run every password-free check for each commit, and the password checks once, at the end, on a package built from the final commit.
- **Outcome (owner, 2026-11-25):** accepted: once, at the end (plan D1). Each specialist lists the checks its change would need as deferred to Sub-phase 10.

### P12-02: The dependency audit can't run on this PC (Medium)

- **Evidence:** CI runs `cargo deny check` from Arch's `cargo-deny` package (`.github/workflows/ci.yml`); the development PC has no `cargo-deny`, and the guideline forbids pushing, so CI won't run during the phase.
- **Recommendation:** install it for the owner's account.
- **Outcome (owner, 2026-11-25):** accepted: `cargo install --locked cargo-deny` into `~/.cargo/bin`, no sudo, recorded in `docs/local/` (plan D2).

### P12-03: The guideline's file blocks the package test (Medium)

- **Evidence:** `odc-pkg-test` refuses a tree where `git status --porcelain` prints anything, untracked files included (`crates/odc-pkg-test/src/candidate.rs`, `head`), and the guideline was untracked.
- **Recommendation:** commit it unchanged, as the plan's source.
- **Outcome (owner, 2026-11-25):** accepted: committed unchanged with the plan (plan D3).

### P12-04: One commit per specialist, or one per change? (Medium)

- **Evidence:** the guideline's workflow says each subagent "creates its Git commit"; AGENTS.md rule 4 says never to batch unrelated changes into one commit.
- **Recommendation:** both hold when a specialist commits each coherent change on its own and lists every hash.
- **Outcome (orchestrator, 2026-11-25, from the rules):** applied as recommended (plan D4). The guideline doesn't ask for exactly one commit; its section 7 asks that each specialist commit only its own changes.

### P12-05: Renumbering touches configuration files (Medium)

- **Evidence:** "Phase 12" for Releases appears in two comments of `packaging/arch/PKGBUILD`, one of `Cargo.toml` and one line of `packaging/FILES.md`; the guideline forbids the orchestrator to change configuration.
- **Recommendation:** the living documents are renumbered with the new phase; each configuration file is renumbered by the specialist who owns it.
- **Outcome (orchestrator, 2026-11-25, from the guideline):** applied as recommended (plan D5, D6). The completed phases' records keep their numbers, as Phase 11a's D1 kept them.

### P12-06: A specialist's recommendation against an owner decision (Medium)

- **Evidence:** the guideline asks each specialist to implement justified improvements; AGENTS.md makes the owner's Outcome lines, the Decisions Log and the rules win over any recommendation, and rule 8 limits scope.
- **Recommendation:** a finding that would change an owner decision, the scope or what the cooler shows is reported as a question for the owner, never implemented.
- **Outcome (orchestrator, 2026-11-25, from the rules):** applied (the plan's first invariant).

### P12-07: The UI/UX specialist has no shell (Low)

- **Evidence:** CLAUDE.md: the `ui-ux-designer` agent designs every screen of the settings app. Its tools are Read, Grep, Glob, Write, Edit and web access: it can't build, test or commit.
- **Recommendation:** Sub-phase 7 runs the designer for the review and the design's changes, then an implementer for the code, the mockups, the tests and the commits.
- **Outcome (orchestrator, 2026-11-25, from CLAUDE.md):** applied (plan D7).

### P12-08 to P12-11: notes

- **P12-08:** the guideline forbids pushing, and AGENTS.md's sign-off pushes. Both hold: nothing is pushed during the phase, and the sign-off follows when the owner approves it.
- **P12-09:** moving the Rust toolchain to the newest stable is the alpha's first step (owner, 2026-11-17), so the Rust specialist reviews against the pinned version and doesn't move it (plan D8).
- **P12-10:** the reports and commits name this PC's devices by role and its `--require` list as "see `docs/local/`" (rule 10, drivers tied to the owner's PC). The baseline found a current file that names one of this PC's drivers in such a list; that is the security specialist's to judge.
- **P12-11:** the settings app's AT-SPI run and its weston tests run once after a specialist's last change to the app, not after each commit (owner, 2026-11-22).

## Questions for the owner (answered 2026-11-25)

1. **The real cooler's checks** (P12-01): once, at the end, in one sitting (D1).
2. **The dependency audit** (P12-02): `cargo install` for the owner's account (D2).
3. **The guideline's file** (P12-03): committed unchanged (D3).

## Sources

Read on 2026-11-25: the repository at `a27d4fa`, the files cited above; the development PC's installed package and running units (read-only).
