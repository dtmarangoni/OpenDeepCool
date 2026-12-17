# Phase 13 review: the releases

**Review ID:** `phase-13-releases`
**Reviewed:** 2026-12-16, at commit `25415b7` (Phase 12 complete), on the plan written the same day
**Phase status in the PRD:** in progress (planned the same day)
**Inputs:**
- the [Phase 13 plan](../plans/phase-13-releases.plan.md) as first written;
- `AGENTS.md` and `CLAUDE.md`;
- the PRD: Phase 13, and the Decisions Log rows on the Rust version, packaging, release stages, version numbers, fresh install, release source, uninstall and the D-Bus contract;
- the [Phase 11 plan](../plans/phase-11-packaging-final-validation.plan.md)'s Task 8, and the [Phase 12 report](../reports/phase-12-deep-review.report.md)'s deferred recommendations;
- read at that commit: `packaging/arch/PKGBUILD`, `crates/odc-service/tests/packaging/pkgbuild.rs`, `crates/odc-pkg-test/src/{candidate,run}.rs`, `tools/guard/src/{main,checks}.rs`, `crates/odc-e2e/src/dev_interface.rs`, `.github/workflows/ci.yml`;
- primary sources, read the same day: git-tag(1), gpg(1), gpg-agent(1), makepkg's own scripts, GitHub Docs and keys.openpgp.org's FAQ (see Sources);
- two experiments in throwaway repositories.

**Overview:** [project-overview.review.md](project-overview.review.md), section "Phase 13 update (2026-12-16)": the release path adds a root step, two guard checks, a network test mode and an outward-facing repository.

The planner wrote this review in the same session as the plan, as in Phase 12. Ten findings are corrections or missing steps, and the plan's author applied them before the cross-check; each says so. The four questions, and the plan's decisions D1–D14, wait for the owner.

## Verdict

The plan fits the PRD and builds on what exists:
- makepkg's own signature and checksum checks;
- the package test's rootless root;
- the one-password root step;
- the guard's push check.

Its decisions follow the owner's rules: no machine data outward, `pkexec` for every system change, the owner's OK before every publication.

Two defects would have stopped the first release, and both are fixed in the plan:
- the tag's message would have lost the changelog's headings, so the guard would have refused every release tag (P13-01);
- the full run on the cooler would have started before the account's group came back (P13-02).

Four points change how the phase runs or what GitHub allows, and are the owner's to decide (P13-03, P13-04, P13-08, P13-09).

## Findings

### P13-01: The tag message would lose the changelog's headings (High)

- **Evidence:**
  - git-tag(1), `--cleanup=<mode>`: "The strip mode is default … strip removes both whitespace and commentary", that is, every line that starts with `#`.
  - In a throwaway repository on 2026-12-16, `git tag -a v1 -F <file>` with a section `## [0.1.0] - …`, `### Added`, `- one` stored only `- one`. `--cleanup=verbatim` stored the section whole.
- **Effect:** the plan's guard rule compares the tag's message with the changelog's section (Task 5), and every section starts with headings. Every release tag would be refused. Had the rule been looser, GitHub's notes would have lost their headings.
- **Recommendation:** `git tag -s --cleanup=verbatim -u <fingerprint> vX -F <section>`, written into the procedure.
- **Applied by the plan's author** (2026-12-16): Task 8's procedure and Task 9's tag step.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-02: The full run after a fresh install would start without the group (High)

- **Evidence:**
  - The fresh install removes the package, and `post_remove` deletes the group `opendeepcool` (`packaging/FILES.md`, "Created by systemd's pacman hooks at install").
  - The root step gives the account the group again (`test-access-root`), but a session keeps the groups it started with: the PRD's "the test access comes back with one approved step and the next login".
  - The full run needs the group for the cooler's node, the CPU's energy counters and the dev interface's callers (AGENTS.md, Commands: `odc-dev setup --test-access`).
- **Effect:** at the alpha's, the beta's and `v1.0.0`'s gates, the device and sensor checks would fail as "present but unusable".
- **Recommendation:** the owner logs out and in, or restarts the PC, between the fresh install and the full run.
- **Applied by the plan's author** (2026-12-16): the gates of Tasks 9, 11 and 15.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-03: The real-cooler checks for Tasks 1 to 8 wait for the alpha's gate (Medium)

- **Evidence:**
  - AGENTS.md's Commands ask for `--only device`, `--only display`, `--only sensors`, `--only service`, `--only music` or `--only app` before a commit that touches those crates. With the package installed, each such run that drives the service needs `--dev-interface`, one password each (Phase 12 review, P12-01).
  - Task 1 changes every crate's machine code, and may touch any crate's source for new lints. Tasks 3, 5, 6 and 7 touch the dev-only crates and the packaging tests.
  - The plan runs the real cooler once, at the alpha's gate, on the release candidate: the full run, after the fresh install.
- **Effect:** the per-commit rule isn't followed for Tasks 1 to 8. The same choice was made for Phase 12 (plan D1), for the same reason.
- **Recommendation:** run every password-free check at each commit, and the real-cooler checks once, at the alpha's gate. Task 1's report lists the areas its lint fixes touched. Afterwards, each bug fix follows AGENTS.md's per-commit rule again (Task 10).
- **Question for the owner:** Q1.
- **Outcome (owner, 2026-12-16):** accepted: every password-free check at each commit, and the real-cooler checks once, at the alpha's gate (Q1; plan D15).

### P13-04: One pre-release per fix costs the owner several steps each time (Medium)

- **Evidence:**
  - The PRD: "Each fix comes out as a new pre-release."
  - Task 10's patch release asks the owner for:
    - a password to install the candidate;
    - a second password when the fix touches the service, the cooler or the sound, for the e2e areas with `--dev-interface`;
    - the tag's passphrase;
    - an OK for the push, and one for the GitHub release.
  - Each release also runs two package tests of about ten minutes each (Phase 11's measured runs) and three CI runs: the branch, `main` and the tag.
- **Effect:** two bugs found the same day cost two full releases.
- **Recommendation:** fixes ready at the same time share one pre-release, and each still has its own commit, test and `Fixed` line. A fix that waits for no other is released alone, as the PRD says.
- **Question for the owner:** Q2.
- **Outcome (owner, 2026-12-16):** accepted: fixes ready at the same time share one pre-release, each with its own commit, test and `Fixed` line; the PRD's wording follows (Q2; plan D16).

### P13-05: "Nothing left" should check the removed package's own files (Medium)

- **Evidence:**
  - Task 7's first text took the file list from FILES.md, read from the checkout.
  - Before the beta and `v1.0.0`, the checkout may already describe a newer version than the one being removed. A file the old version installed but the new list no longer names would go unchecked.
  - pacman knows exactly what it installed: `pacman -Qlq opendeepcool`.
- **Recommendation:** keep `pacman -Qlq`'s list before the removal and check every file on it is gone. Use FILES.md only for what pacman doesn't track: the account, the links, the state folder, the administrator's files, the device modes.
- **Applied by the plan's author** (2026-12-16): Task 7.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-06: The fresh install's root step takes an argument from its caller (Medium)

- **Evidence:**
  - `pkexec` lets the caller choose the arguments (the overview's entry-points table).
  - `dev-interface-root` refuses every argument (`crates/odc-e2e/src/dev_interface.rs`), but `fresh-install-root` needs `--package <file>` and runs `pacman -U` on it as root.
  - The caller has typed the administrator's password, so no boundary is crossed. Still, a wrong file would install something else under OpenDeepCool's check.
- **Recommendation:** refuse:
  - any other argument;
  - a path that isn't a plain file;
  - a package whose `.PKGINFO` doesn't say `pkgname = opendeepcool`;

  each with its test.
- **Applied by the plan's author** (2026-12-16): Task 7, with four refusal tests.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-07: D6's hash comparison can differ through no fault of the release (Medium)

- **Evidence:**
  - Each package-test run sets up its root from Arch's current packages (`pacstrap -N`; Phase 11 plan, Task 5).
  - The candidate is built at the gate, and the published build after the push, possibly hours or days later. A rebuilt `rust`, `llvm`, `gcc` or library package in between changes the binaries, though the source is the same. The `.BUILDINFO` files would show which.
- **Effect:** the comparison fails, and the owner's PC runs a build that differs from the published one.
- **Recommendation:** when the hashes differ, install the published build with one more `pkexec pacman -U`, and record which package changed.
- **Applied by the plan's author** (2026-12-16): D6.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-08: Nothing on GitHub stops a release tag from being moved or deleted (Medium)

- **Evidence:**
  - GitHub Docs, "Immutable releases" (read 2026-12-16): once an immutable release is published, "its associated Git tag is locked to a specific commit, cannot be changed, and cannot be deleted while the release exists", and the tag's name can't be reused. It is enabled per repository: Settings, Releases, "Enable release immutability" ("Preventing changes to your releases").
  - GitHub Docs, "About rulesets": rulesets control how people interact with branches and tags. **Unverified:** which of their rules fit `main` and `v*` tags. Read them when they're set up.
  - The plan's rule "a pushed tag is never moved or deleted" is today only a promise. A mistaken or stolen login could move a tag, and makepkg would refuse it only if its signature no longer matched.
- **Recommendation:**
  - before the first release, enable release immutability;
  - optionally add a ruleset that blocks force-pushes to `main` and deletes of `main` and `v*` tags.

  Both are settings of the public repository, so they are the owner's to approve, and the procedure records them.
- **Question for the owner:** Q3.
- **Outcome (owner, 2026-12-16):** accepted: release immutability and a ruleset for `main` and the `v*` tags, both enabled before the first release, and recorded in the procedure (Q3; plan D17).

### P13-09: The key's passphrase stays cached after each signature (Low)

- **Evidence:**
  - gpg-agent(1): `--default-cache-ttl` "The default is 600 seconds. Each time a cache entry is accessed, the entry's timer is reset."
  - SIGHUP "flushes all cached passphrases", and `gpgconf --reload gpg-agent` sends it.
  - The release key lives in the owner's account on the PC where the agent runs commands.
- **Effect:** for ten minutes after the owner signs a tag, any program running as the owner can sign with the key without the passphrase.
- **Recommendation:** the procedure ends the tag step with `gpgconf --reload gpg-agent`. This changes no configuration file.
- **Question for the owner:** Q4.
- **Outcome (owner, 2026-12-16):** accepted: the tag step ends with `gpgconf --reload gpg-agent` (Q4; plan D4).

### P13-10: Users need an independent way to check the key's fingerprint (Low)

- **Evidence:**
  - The key reaches users from the repository (`keys/pgp/`), from `keyserver.ubuntu.com`, which checks no identity (keys.openpgp.org's FAQ explains why identities need checking), and from the owner's GitHub account.
  - The repository's copy and the PKGBUILD's `validpgpkeys` come from the same place.
- **Recommendation:** the README gives the full fingerprint, says to compare it with the keys the project's GitHub account publishes, and says to fetch the key by its full fingerprint only.
- **Applied by the plan's author** (2026-12-16): Task 9's README.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-11: A fix to the packaging alone has no procedure (Low)

- **Evidence:**
  - Arch's way to ship a PKGBUILD change without a new upstream version is `pkgrel` + 1 (PKGBUILD(5), `pkgrel`).
  - The plan covered only new versions. Its own risk "a future git changes `git archive`" ends in such a change.
- **Recommendation:** the procedure covers it: `pkgrel` + 1 on `main`, and in the AUR from `v1.0.0`, with no tag and no GitHub release.
- **Applied by the plan's author** (2026-12-16): Task 8.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-12: Layer 2's retirement missed AGENTS.md rule 5, and named CLAUDE.md's line wrongly (Low)

- **Evidence:**
  - AGENTS.md rule 5: "differential tests replay DeepCreative's local captures and expect 0 differing pixels". This is an owner rule, separate from the "Layer 2, local" command.
  - CLAUDE.md has no layer-2 line. Its DeepCreative line is "Reverse engineering of DeepCreative: use the `reverse-engineer-anything` skill".
- **Recommendation:** the retirement commit changes rule 5's bullet, as part of D11, and removes CLAUDE.md's reverse-engineering line.
- **Applied by the plan's author** (2026-12-16): Task 16.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-13: Bug rows must name devices by their role (Low)

- **Evidence:** AGENTS.md rule 10, "Drivers tied to the owner's PC": nothing committed says which drivers, vendors or device kinds the owner's PC has. A bug on the owner's PC is often about one of its devices.
- **Recommendation:** the tracking file names devices by role ("the GPU's temperature"), never by driver or vendor.
- **Applied by the plan's author** (2026-12-16): D7.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-14: The session logs sit beside the agent's memory notes (Note)

- **Evidence:** Task 16 asks the owner whether Claude Code's session logs for this project go, since they hold excerpts of DeepCreative's code. The agent's memory notes for the project live in the same place (see `docs/local/`), and hold no DeepCreative code.
- **Recommendation:** if the owner chooses to delete the logs, delete only them.
- **Applied by the plan's author** (2026-12-16): Task 16.
- **Outcome (owner, 2026-12-16):** accepted, with the plan's other recommendations ("Accept all"); applied as above.

### P13-15 to P13-19: notes

- **P13-15:** with D5, the real path from the app's switch through `pkexec` to polkit's `start-at-boot-on` action is never driven by an unattended test on a real system. The app's side runs against the fake `pkexec`, the action's file is checked by the packaging tests, and the owner uses the real dialog. D5 states this.
- **P13-16:** D3 puts the checksum before the tag, where the Phase 11 plan's Task 8 said "after each tag". That plan is history for this point, and D3 records the change.
- **P13-17:** CI runs three times per release on the same commits (the branch, `main`, the tag). The runs test the same code, so it is harmless and needs no change.
- **P13-18:** the guard's tag rule checks the signature against the key file in the tagged tree. A change of key is therefore a visible commit, and users' anchor stays `validpgpkeys` in the PKGBUILD they build.
- **P13-19:** a keyserver accepts any key under any identity, so every instruction fetches the key by its full fingerprint (P13-10). The plan's commands already do.
- **Outcome (owner, 2026-12-16):** no action; P13-15 holds with D5, which the owner chose (Q3 of the plan's cross-check: the switch's own program, one password).

## Questions for the owner (answered 2026-12-16)

1. **The real-cooler checks before the alpha** (P13-03): once, at the alpha's gate, as in Phase 12? Or before each commit, each with a password?
2. **One pre-release per fix** (P13-04): may fixes ready at the same time share one pre-release, each with its own commit, test and changelog line?
3. **Protecting the release tags on GitHub** (P13-08): enable release immutability before the first release? And a ruleset for `main` and the `v*` tags?
4. **The passphrase cache** (P13-09): flush gpg-agent's cached passphrases right after each signed tag?

The owner answered all four as recommended on 2026-12-16 (plan D15, D16, D17 and D4), and accepted the plan's decisions D1–D14 as recommended the same day: D5 the switch's own program, D7 a committed tracking file, D8 the hash pins kept, D9 the races fixed before the alpha, D10 an exact freeze, D11 layer 2 retired with the captures, D12 one toolchain through `v1.0.0`, and the rest together.

## Sources

Read on 2026-12-16:
- **The repository:** at `25415b7`, the files listed in Inputs.
- **Manual pages:** git-tag(1) (`--cleanup`), gpg(1) (`--quick-generate-key`: "If algo or usage are given, only the primary key is created"), gpg-agent(1) (`--default-cache-ttl`, SIGHUP), PKGBUILD(5).
- **pacman 7.1's makepkg:** `/usr/share/makepkg/source/git.sh`, `/usr/share/makepkg/integrity/verify_signature.sh` and `/usr/bin/makepkg`.
- **GitHub Docs:** "Immutable releases", "Preventing changes to your releases" and "About rulesets" (search excerpts); "Workflow dependency lockfiles".
- **Others:** the keys.openpgp.org FAQ; the Cargo Book's "Rust Version"; the GitHub CLI's `pkg/cmd/release/create/create.go` on `trunk`.
- **Two throwaway repositories:** a tag's archive hashes as its commit's does; `git tag -F` strips `#` lines unless `--cleanup=verbatim`.
