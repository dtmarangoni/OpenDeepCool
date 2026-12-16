# Phase 12: the deep review: seven specialists in turn review the whole project, fix what they can justify and commit it, then an integration assessment, the final validation and the handover

**Plan ID:** `phase-12-deep-review`
**Source PRD:** `docs/prp/prds/opendeepcool-lp360.prd.md` (repository-relative: an absolute path would name the owner's home folder, AGENTS.md rule 10)
**PRD Phase:** `12 — Deep review`
**Source:** the owner's guideline, [`docs/prp/final-deep-review-guideline.md`](../final-deep-review-guideline.md) (owner, 2026-11-25), committed unchanged. The guideline is this phase's authority; this plan maps it onto the project's rules and records the owner's answers.
**Source Issue:** `None`
**Plan Publication:** `None`

> **Numbering** (owner, 2026-11-25): this phase is Phase 12, and Releases, Phase 12 until then, is Phase 13. The completed phases' plans, reports and reviews keep the numbers they were written with, as Phase 11a's records kept theirs (its D1): in a record written before 2026-11-25, "Phase 12" means today's Phase 13. The living documents (PRD, AGENTS.md, README) say Phase 13. Two comments in configuration files (`Cargo.toml`, `packaging/arch/PKGBUILD`) and `packaging/FILES.md` still say Phase 12 until the specialists who own them renumber them (D6).
>
> **Evidence read** on 2026-11-25 at `main` = `a27d4fa` (Phase 11a complete, the package installed on the development PC, its service on). The owner's answers D1–D3 were given the same day, in answer to three questions of [the solution review](../solution-reviews/phase-12-deep-review.review.md).

## Outcome

**Problem:** OpenDeepCool is feature-complete for v1 (Phases 1–11a), but no review has yet read the whole project at once from each specialist angle, against each technology's official documentation. The alpha (Phase 13) should start from a codebase whose architecture, security, Rust and Arch practice, code structure and user interface have each been checked by a specialist, and fixed where a fix is justified.

**Affected user:** the owner, who maintains the project, and every user of the releases.

**User outcome:**
- Seven specialist reports in `docs/prp/deep-review/`, each with its findings by severity, evidence, sources, the changes made and their validation.
- Every justified improvement implemented, validated and committed, one coherent change per commit.
- One tracking file, `docs/prp/deep-review/deep_review_tracking.md`, showing each sub-phase's agent, status, report, commits and validation.
- A final validation against the baseline, and a final report that separates resolved and unresolved issues, implemented and deferred improvements, and checks that ran and checks that could not.

**Invariants:**
- **The owner's decisions stand.** The Outcome lines in `docs/prp/solution-reviews/`, the PRD's Decisions Log, the plans' D-decisions and AGENTS.md's rules win over any specialist's recommendation (AGENTS.md, How to work). A finding that would change one of them, the product's scope (rule 8), or what the cooler shows (the expected frames in `docs/spec/frames/`) is reported as a question for the owner, never implemented.
- **Behaviour is preserved** unless a change fixes a defect the report proves. The expected frames, the D-Bus contract (`docs/spec/dbus.md`) and the System Footprint change only with a proven defect, and then in the same commit as their spec.
- **Nothing is pushed** during the phase (the guideline, section 7). Sign-off, push, CI and the fast-forward of `main` follow AGENTS.md once the owner approves.
- **No system change** without the owner's OK (rule 7): the specialists run no `sudo`, `pkexec`, package installs or `odc-dev` setup or teardown.
- **Sequential:** one agent at a time; each starts from the latest commit, including the previous agents' changes.

## Decisions

| ID | Decision | Source |
|---|---|---|
| D1 | Checks that need the owner's password run once, in Sub-phase 10, in one sitting: the package built from the final commit installed with `pkexec pacman -U`, then the full end-to-end run with `--dev-interface` and the `--only baseline` run (about three prompts). Until then every specialist runs, for each commit, every check that needs no password, and lists the real-cooler checks its change would need as deferred | Owner, 2026-11-25 (solution review P12-01) |
| D2 | `cargo-deny` is installed for the owner's account only, with `cargo install --locked cargo-deny` into `~/.cargo/bin` (no sudo; removal `cargo uninstall cargo-deny`), and recorded in `docs/local/` | Owner, 2026-11-25 (P12-02) |
| D3 | The owner's guideline is committed unchanged, in this phase's planning commit, as this plan's source | Owner, 2026-11-25 (P12-03) |
| D4 | Each specialist commits each coherent change on its own (rule 4: never batch unrelated changes), and its report in a commit of its own or with its last change. The tracking file lists every hash | AGENTS.md rule 4 and the guideline, section 7 (P12-04) |
| D5 | The orchestrator changes no code, configuration or tests. It writes this phase's documents (PRD rows, this plan, the solution review, the tracking file, the final report) and the living documents' phase numbers (PRD, AGENTS.md, README) | The guideline, section 2 (P12-05) |
| D6 | The configuration files that name Releases as Phase 12 are renumbered by the specialist who owns them: `Cargo.toml`'s comment by the Rust specialist (Sub-phase 4), the PKGBUILD's two comments and `packaging/FILES.md` by the Arch Linux specialist (Sub-phase 5) | D5 (P12-05) |
| D7 | Sub-phase 7 runs the `ui-ux-designer` agent (CLAUDE.md: it designs every screen of the settings app), which reviews the app and writes the design's changes and the UI/UX report, then an implementer, which builds those changes, regenerates the mockups, tests and commits. The designer has no shell, so it can't build or commit | CLAUDE.md; memory of the owner's UI rules (P12-07) |
| D8 | The Rust toolchain stays at the pinned version: moving `rust-version` and `mise.toml` to the newest stable is the alpha's first step (Phase 13) | Owner, 2026-11-17 (PRD Decisions Log, Rust version; P12-09) |
| D9 | The reports live in `docs/prp/deep-review/`, under the guideline's suggested names; the final report is `docs/prp/reports/phase-12-deep-review.report.md`, the PRD's Report link | The guideline, section 4; the project's report convention |
| D10 | A failure or regression that the orchestrator's check finds in a specialist's work is fixed at once by that same specialist, resumed with its context, before its sub-phase closes; issues are never left to pile up on one another. Every failure or regression, whichever sub-agent caused or found it, stays in the tracking file's outstanding issues until a commit fixes it and a rerun proves it, and Sub-phases 9 and 10 check that none is left. The one found in Sub-phase 6 (the documentation build) stays with the code review, as already planned | Owner, 2026-11-26 |
| D11 | The UI/UX review checks everything: first the app's own default light and dark themes, in full (every page and state; what every system without Omarchy shows), then the Omarchy themes it follows (each of Omarchy's stock themes), the switch between themes while it runs, the layout of every page and state, and a coverage table in its report that says what was checked and how, so nothing is skipped silently | Owner, 2026-11-26 |
| D12 | With a system theme followed (an Omarchy theme), the app shows the theme's own colours, transparency and opacity as the theme gives them, and changes none of them. With OpenDeepCool's own dark and light themes, the designer chooses each property's value for what fits each theme best. It confirms and widens the owner's earlier rules (2026-10-23: the app takes the theme's opacity, blur and so on; 2026-11-23: a system theme's colours and window opacity come from Omarchy's themes alone). So the UI/UX review's D56, the contrast floors that lightened or darkened an Omarchy theme's colours, is withdrawn before it is built. The rule also answers the review's Q-UIX-1 (the selected fill keeps `shell.toml`'s alpha) and Q-UIX-3 (D56 isn't kept). The designer revises its decisions under the rule, and the implementer then builds the revised list | Owner, 2026-12-01: "when using the system theme, it should follow the system theme, colours, transparency, opacity, etc. But when using its own app theme, then the designer agent can choose what fits best for dark and light themes in terms of how much to put in each property" |
| D13 | The owner's answers to the UI/UX review's questions. Under an Omarchy theme, a chosen mode tile and a chosen toggle are drawn as Omarchy draws each kind (Q-UIX-4, option (a)): a tile is framed as Omarchy's picture picker frames a chosen picture, and a toggle shows its chosen state as Omarchy's controls do, with a stronger fill and no border. A button group's or the dropdown's title lines up with the control's text, while switches and scales stay top-aligned (Q-UIX-2). D12 covers colours, transparency and opacity, not the theme's font or spacing, so the app keeps the system font and its own spacing. The designer specifies the first two, and the implementer builds them in Sub-phase 7 | Owner, 2026-12-01 |
| D14 | The owner's answers to the deep review's questions (the tracking file's Q1–Q14 and its Note), each as recommended there:<br>**Q1:** the service's own D-Bus calls get a time limit, so a polkit check that never answers becomes a refused call with a journal line, and the D-Bus side's once-a-second check counts as progress for the watchdog; the PRD's service model names the D-Bus side among the watched threads.<br>**Q2:** a lost bus connection ends the service with an error line and a failure exit, not a panic; panics stay for bugs, and core dumps stay on. A failed `READY=1` keeps today's error line, and the service runs on.<br>**Q3:** the entry-points table in `project-overview.review.md` gets a dated "Phase 12 update", the security review's draft brought up to the end of the phase.<br>**Q4:** confirmed: `AttachAudio()` asks polkit before it checks the mode, as every call does.<br>**Q5:** the journal lines for refused calls: the first from each caller, then at most one a minute, with a count.<br>**Q6:** no change.<br>**Q7:** CI's checkouts with `persist-credentials: false` and its cargo commands with `--locked`, committed in the phase and proven by the sign-off's CI run.<br>**Q8:** the documentation built with warnings as errors, in CI and in the commit guard.<br>**Q9:** `post_remove` and `odc-dev teardown` give the cooler's device node back to root (`root:root 0600`), touching only a node whose group is still OpenDeepCool's, with a scriptlet test; a real uninstall checks it in Phase 13.<br>**Q10:** the uninstall keeps deleting the account, and the Decisions Log's row cites the Arch Wiki's note and the mitigation.<br>**Q11:** the theme reader takes the colour forms Omarchy's shell takes, each still parsed and written back as numbers; this widens Phase 10's P10-05 list.<br>**Q12:** the orchestrator drafts a GTK issue about the announcement crash, with GTK's source lines, a minimal reproduction and nothing of this PC, and the owner posts it.<br>**Q13:** a theme's missing `[controls]` keys fall back as Omarchy's shell does; this replaces the fallbacks of Phase 10's decisions log D32.<br>**Q14:** the end-to-end run listens for announcements in Phase 13, not now.<br>**The Note:** a commit that touches only the README keeps running the guard's checks.<br>Each answer is built by the specialist whose area it is, one at a time, in Sub-phase 9 | Owner, 2026-12-04: "all as recommended" |
| D15 | The owner's answers to Q15 and to Q12 put again (the tracking file's questions), each as recommended:<br>**Q15 (a):** where a theme's own `shell.toml` gives a colour its own alpha (`#RRGGBBAA`, `rgba(…)`, `0xAARRGGBB`), the app combines it with the key's alpha as Omarchy's shell does, kind by kind: the key's alpha replaces the colour's where Omarchy replaces it (fills and the picture picker's frames), and the two multiply where Omarchy multiplies them (borders). This replaces Phase 10's decisions log D39 for a theme's `shell.toml`.<br>**Q15 (b):** an alpha outside 0 to 1 is clamped, with a problem line naming the clamped value, and an alpha written in quotes is read as a number, as Omarchy's shell does; this widens Phase 10's P10-05 list.<br>**Q15 (c):** under an Omarchy theme the app also reads the user's own `~/.config/omarchy/shell.toml`, merged over the theme's as Omarchy's shell merges them, and watches it live: one more file the app reads, a change of scope within rule 14 (it depends only on the Omarchy theme the app follows).<br>**Q12, put again:** GTK fixed the announcement crash on its main branch (`209d46ff`, 2026-12-09, in no release yet), so the drafted issue now asks only that `gtk_accessible_get_at_context()` be annotated `(nullable)`, which `main` still lacks; the owner posts it.<br>Q15 is built in Sub-phase 9 by the UI/UX designer and then its implementer (D7), one after the other, against Omarchy's current shell | Owner, 2026-12-15: "Follow Omarchy", "Follow Omarchy", "Read it too" and "Post a trimmed issue", each the recommended option |
| D16 | The owner's answer to Q12 put a third time (the tracking file's questions): **no GTK issue is opened.** GTK fixed the announcement crash on its main branch (`209d46ff`, in no release yet), and the trimmed issue of D15 would only have asked for `gtk_accessible_get_at_context()` to be annotated `(nullable)`, which OpenDeepCool doesn't need: the settings app guards both cases itself (`gtk_announces`, CRV-11). The guard stays whole: its test-context check because no GTK release has the fix yet, and its `GTK_A11Y=none` check because the Rust binding takes that function's result as never empty. This supersedes D15's Q12 line | Owner, 2026-12-16: "a fix just for return annotation? Is it needed? I dont think so" |

## The sub-phases

Each sub-phase starts only after the one before is complete, verified by the orchestrator, recorded in the tracking file and committed.

| # | Sub-phase | Agent | Output |
|---|---|---|---|
| 1 | Initial assessment | Orchestrator | The baseline, the tracking file, this phase's documents |
| 2 | Software architecture | Subagent 1 | `architecture-review.md`, its commits |
| 3 | Software security | Subagent 2 | `security-review.md`, its commits |
| 4 | Rust best practices | Subagent 7 | `rust-review.md`, its commits (and D6's `Cargo.toml` comment) |
| 5 | Arch Linux best practices | Subagent 6 | `arch-linux-review.md`, its commits (and D6's packaging comments) |
| 6 | Clean code and design patterns | Subagent 3 | `clean-code-review.md`, its commits |
| 7 | UI/UX | Subagent 5: the `ui-ux-designer` agent, then its implementer (D7) | `ui-ux-review.md`, the design's and the code's commits |
| 8 | Independent code review | Subagent 4 | `code-review.md`, its commits |
| 9 | Cross-phase integration assessment | Orchestrator; corrections by the specialist whose area they are | The tracking file's assessment; any correction commits |
| 10 | Final validation and regression testing | Orchestrator; corrections delegated | Every check run and compared with the baseline, the owner's one password sitting (D1) |
| 11 | Final report and handover | Orchestrator | `docs/prp/reports/phase-12-deep-review.report.md`, the tracking file closed |

### Each specialist's assignment

1. **Start:** read `AGENTS.md`, `CLAUDE.md`, `docs/local/machine.md` (local only), the PRD (its phase table, Phase 12, the Decisions Log), this plan, the tracking file and the reports written before it; run `git status` and `git log --oneline -20`.
2. **Review** the whole repository at the latest commit from its specialty: the code itself, not assumptions, citing `file:line`. Consult the official documentation of each technology it judges (Context7 or Firecrawl for crates; the Rust Reference, the API Guidelines and Clippy's lint list; the Arch Wiki and Arch's package guidelines; systemd's, D-Bus's, polkit's, udev's and GTK's own documentation; OWASP and RustSec for security; the GNOME HIG and WCAG for the interface), and cite each source with the date it was read. Mark anything not checked as unverified (rule 1).
3. **Report** to `docs/prp/deep-review/<name>.md` with the guideline's twelve sections; findings get IDs (ARC, SEC, RST, ARL, CLN, UIX, CRV followed by a number) and a severity (Critical, High, Medium, Low).
4. **Implement** the improvements it can justify within its area, behaviour-preserving unless fixing a proven defect, with their tests (rule 5), each coherent change its own Conventional Commit (D4). No new dependency unless the report justifies it and `cargo deny check` passes.
5. **Validate** each commit: the commit guard (build, tests, clippy with `-D warnings`, rustfmt), plus the password-free checks for what it touches (below). The checks that need the owner's password are listed in the report as deferred to Sub-phase 10 (D1).
6. **Finish** by telling the orchestrator its report's path, every commit hash, each validation command and its result, the outstanding issues and the questions for the owner.

### Password-free checks by what a commit touches

| A commit that touches | Runs |
|---|---|
| Any code (the guard runs these itself) | `cargo build --workspace`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check` |
| `odc-protocol`'s encoding | Layer 2: `cargo test -p odc-protocol --test differential_captures -- --ignored --nocapture` |
| What `odc-render` draws | Layer 2: the four render differential tests (AGENTS.md, Commands) |
| `odc-gpu-rank` | `cargo run -p odc-e2e -- --only gpu-rank` with this PC's GPU capability required (the list is in `docs/local/`) |
| `odc-sensors` | `cargo run -p odc-e2e -- --only sensors` with this PC's sensor capabilities required (`docs/local/`) |
| `odc-app` or `odc-ui-e2e` | `cargo test -p odc-app --features weston-tests` and `cargo run -p odc-e2e -- --only app --require weston`, once after the specialist's last change to them (owner, 2026-11-22: one run at the end of a UI batch) |
| `packaging/` | `cargo run -p odc-e2e -- --only package --require container` after the commit (it needs a clean tree and the network, about ten minutes) |
| The udev rules | `udevadm verify --resolve-names=never packaging/udev/70-opendeepcool.rules tools/dev/reconnect.rules` |
| `crates/odc-gpu-rank/src/bindings.rs`'s inputs | `cargo run -p odc-bindings -- --check` |
| Dependencies | `cargo deny check` (D2) |
| The guard or commit identities | `cargo run -p odc-guard -- history` |

Deferred to Sub-phase 10 (D1): `--only device`, `--only display`, `--only service`, `--only music`, the app's run against the real service (`app_real`), `--only baseline` and the full run, all of which need `--dev-interface` while the package is installed, and the service checks, which also need the package rebuilt and installed to test new service code.

## Sub-phase 10: the final validation

1. Every password-free check above, on the final commit, compared with the baseline in the tracking file.
2. `cargo deny check`, `cargo run -p odc-guard -- history`, the bindings check and the documentation's consistency.
3. The package test on the final commit (`--only package --require container`).
4. With the owner (D1): `cargo run -p odc-pkg-test -- --repo . --work target/pkg-work --export <dir>`, then `pkexec pacman -U` of the exported package, then the full run with `--dev-interface` and the whole `--require` list of this PC (`docs/local/`), then `--only baseline` with `--dev-interface`. The results are compared with Phase 11a's sign-off runs (234 of 235, the one failure a stray sound; baseline mean CPU 0.17 % of one core, peak RSS 5.9 MiB).
5. A check that couldn't run is reported as not executed, never as passed.

## Acceptance criteria

The guideline's section 9, unchanged:
- all eleven sub-phases addressed; all seven subagents done; all seven reports written;
- every justified improvement implemented and committed; the integration assessed;
- the final validation performed and documented; the tracking file accurate;
- remaining issues and recommendations documented; the final report complete.

Then, as AGENTS.md asks, the owner's sign-off: push the branch, wait for CI, fast-forward `main`, the PRD row `complete`; CI's pinned actions are checked for newer releases at the sign-off.

## Risks

| Risk | Mitigation |
|---|---|
| A specialist undoes an owner decision it disagrees with | The invariant above; the orchestrator checks every commit against the Outcome lines and the Decisions Log before the next sub-phase |
| Two specialists change the same code in opposite directions | Each reads the earlier reports first; Sub-phase 9 looks for conflicts; corrections go back to the owning specialist |
| A behaviour change slips in as a refactor | The expected frames, the D-Bus contract tests and the AT-SPI scenarios stay as they are; any change to them is a defect fix the report proves |
| A change to the service or the cooler's path is only tested in-process until Sub-phase 10 | The in-process matrix covers every case (rule 5); Sub-phase 10 runs the real cooler on the final package; a failure there goes back to the specialist who made the change |
| The private facts of the owner's PC leak into a report | Rule 10 in every assignment; the guard's value list; the orchestrator reads every report before committing the tracking update |
