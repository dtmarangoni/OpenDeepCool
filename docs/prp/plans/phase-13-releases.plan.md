# Phase 13: the releases: a signed alpha and beta on GitHub, each for at least a month and until every bug is fixed, then v1.0.0 on GitHub and the AUR, then DeepCreative deleted from the owner's PC

**Plan ID:** `phase-13-releases`
**Source PRD:** `docs/prp/prds/opendeepcool-lp360.prd.md` (repository-relative: an absolute path would name the owner's home folder, AGENTS.md rule 10)
**PRD Phase:** `13 — Releases`
**Source Issue:** `None`
**Plan Publication:** `None`

> Written 2026-12-16, after Phase 12 was signed off (`25415b7`). The owner crossed it with its solution review the same day and accepted every recommendation: D1–D14 as written, and the review's four questions as D15–D17 and the last point of D4.
>
> The plan's author applied ten of the [solution review](../solution-reviews/phase-13-releases.review.md)'s findings before the cross-check, the same day: P13-01, P13-02, P13-05, P13-06, P13-07 and P13-10 to P13-14. Each is a correction or a missing step, not a decision, and the owner accepted them with the rest.

## Outcome

**Problem:** OpenDeepCool is built, reviewed and tested, but nothing is published. Nobody can install a release. The PKGBUILD can't check one yet: its `validpgpkeys` is empty and its checksum is `SKIP` (`packaging/arch/PKGBUILD:46-49`). Every program reports version `0.0.0`, because no crate sets a version (`crates/odc-app/src/report.rs:251` prints `CARGO_PKG_VERSION`). DeepCreative's files, kept for the research, are still on the owner's PC.

**Affected user:** the owner first (the alpha). Then anyone with an LP360 on Arch or an Arch-based distribution: the beta on GitHub, then `v1.0.0` on GitHub and the AUR.

**User outcome:** a user installs a release the GitHub way or, from `v1.0.0`, the AUR way. makepkg builds it only when the tag carries the release key's signature and its files match the committed checksum. The owner's PC runs every release. From `v1.0.0`, no DeepCreative material is left on it.

**Invariant:**
- What a user builds is exactly what a signed release tag on `main` holds.
- A release is published only after every check passed on the code it ships.
- Nothing published carries the owner's personal or machine data: tags, release notes, the AUR repository and its commits included (AGENTS.md rule 10).

**Success signal:** the PRD's: `v1.0.0` is on GitHub and the AUR, and no DeepCreative material is left on the owner's PC. On the way, each stage lasted at least a month and closed with no open bug.

**Approach:**
- A release procedure whose rules the tools enforce:
  - one version in Cargo, the PKGBUILD and the changelog, checked by a test;
  - a release tag the guard refuses unless it is signed by the release key committed in the tree, named for the version, on `main`, and carries the changelog's section as its message;
  - GitHub's release notes taken from that tag.
- The package test gains a mode that builds a published release from GitHub (and from `v1.0.0` from the AUR) with the real key, and the upgrade from the release before.
- `odc-e2e` gains the fresh-install check for the owner's PC, with one password.
- Then the stages run on that procedure: the alpha, its month, the beta, its month, `v1.0.0`, and DeepCreative's deletion.

## Recommendation

Most of the machinery already exists, so the plan adds little:
- makepkg checks a tag's PGP signature (`?signed`, `validpgpkeys`) and a git source's checksum itself.
- `odc-pkg-test` already builds and installs the package the AUR way and the GitHub way in a rootless root, including a throwaway signed tag (`crates/odc-pkg-test/src/run.rs:1181-1250`).
- `odc-e2e` already has the pattern of one `pkexec` root step that does a run's system work (`crates/odc-e2e/src/dev_interface.rs:7-15`).
- The guard already checks a pushed tag's tagger and message (`tools/guard/src/main.rs:262-316`).

What the plan adds:
- one version source and its test;
- one committed key file;
- one guard rule for release tags, and one for the AUR repository;
- one package-test mode for published releases;
- one e2e check for the fresh install;
- one written procedure.

There is no release program. The procedure is about ten commands, and every rule a slip could break is enforced at a gate that can't be skipped:
- the tests, at each commit;
- the guard, when the tag is pushed;
- makepkg, when anyone builds.

Releases are made on the owner's PC, never by CI, so the signing key never leaves it (D13).

### Evidence

**Today's code**
- `packaging/arch/PKGBUILD:46-49`: `source=("$pkgname::git+$url.git?signed#tag=v$pkgver")`, `validpgpkeys=()`, `sha256sums=('SKIP')`, and a comment leaving both to Phase 13.
- `crates/odc-service/tests/packaging/pkgbuild.rs:166-221`: the PKGBUILD test checks the fields, the source line, a `major.minor.patch` `pkgver` and `.SRCINFO`. It doesn't yet check the key or the checksum.
- `Cargo.toml:5-13`: `[workspace.package]` has `rust-version = "1.99"` and no `version`. `mise.toml:4`: `rust = { version = "1.99", … }`.
- `tools/guard/src/main.rs:262-296`: `pre_push` checks each pushed annotated tag's tagger and message, and the commits it adds. It doesn't check signatures, names or what a release tag points at.
- `crates/odc-pkg-test/src/candidate.rs:54-75`: the candidate's PKGBUILD copy replaces only the `source=` line, with `#commit=<HEAD>`, and keeps the committed `sha256sums`. Once a release checksum is committed, every later candidate build would fail makepkg's checksum check, so Task 6 makes the copy use `SKIP`: the full commit id already pins its source.
- `crates/odc-pkg-test/src/run.rs:1243-1247`: the signed-tags run swaps the `source=` and `validpgpkeys=(` lines for its throwaway key. It keeps working once the real array is filled, as long as the array stays on one line.
- `crates/odc-pkg-test/src/candidate.rs:129-135` and `packaging/FILES.md:34-44`: "The PKGBUILD's own files" is the AUR repository's file list.
- `.github/workflows/ci.yml:13-15`: CI runs on every push, tags included.
- `AGENTS.md:35`: today `main` moves only at a phase's sign-off.
- `docs/spec/dbus.md:5`: from `v1.0.0` the contract is frozen, and an incompatible change gets `…OpenDeepCool2`. `crates/odc-ipc/tests/contract.rs:1-4` checks the document against the crate, and the service's introspection against the document's XML.
- `crates/odc-protocol/tests/differential_captures.rs:3-4,18`: layer 2 reads `research/logs/`, and "a missing capture fails it, never skips it". The four `crates/odc-render/tests/differential_*.rs` read it too.
- `docs/spec/settings.md:71-80`: the Start at boot switch runs `opendeepcool-boot on` through `pkexec`, then starts the sound helper in the current session without a password.

**pacman and makepkg on Arch** (pacman 7.1, read 2026-12-16)
- `/usr/share/makepkg/source/git.sh:152-177`: makepkg's checksum of a `tag` or `commit` source is `git -c core.abbrev=no archive --format tar <ref> | sha256sum`.
- A throwaway clone, 2026-12-16: the archive of an annotated tag and of its commit hash alike, and a bare tree's differs. So the checksum can be computed from the release commit before the tag exists.
- `/usr/share/makepkg/integrity/verify_signature.sh:89-108,226-240`: a good signature from a key that has since expired passes with a warning, and a revoked key fails. An expiry only warns; a revocation would stop every build.
- `/usr/bin/makepkg:836-841`: a source package carries `keys/pgp/<fingerprint>.asc` for each `validpgpkeys` entry.
- PKGBUILD(5): `validpgpkeys` takes only full, uppercase fingerprints.
- pacman depends on gnupg (`pacman -Qi pacman`), so `gpg` exists wherever the packaging tests run: in CI's Arch image and in makepkg's `check()`.

**Rust and Cargo**
- The Cargo Book, "Rust Version" (read 2026-12-16): "When your package is compiled on an unsupported toolchain, Cargo will report that as an error". The PKGBUILD builds with Arch's `cargo`, so `rust-version` may not pass Arch's `rust` package.
- Rust 1.100.1 is the newest stable (blog.rust-lang.org, 2026-11-27), and Arch's `extra/rust` is 1.100.1 (built 2026-11-28).

**Git, GitHub and keyservers**
- git-tag(1): `-s` signs with the key matching the committer's email, and `-u <key>` names the key.
- GitHub Docs, "Generating a new GPG key": use the account's no-reply address to keep the email private. A signed tag shows as Verified against a key on the account.
- The GitHub CLI 2.106: `gh release create --verify-tag --prerelease --notes-from-tag --title`. Its `gitTagInfo` reads `%(contents)` and cuts `%(contents:signature)` off the end, so the notes don't carry the signature (cli/cli `pkg/cmd/release/create/create.go`, read on `trunk` at `a4265f10a27d`, 2026-12-16).
- keys.openpgp.org FAQ (read 2026-12-16): it publishes a key's identity only after the address confirms by email, and GnuPG refuses a key with no identity. A no-reply address can't receive that email. `keyserver.ubuntu.com` is GnuPG's built-in default (`gpgconf`).

**The AUR**
- AUR submission guidelines (Arch Wiki): a dedicated SSH key, `git -c init.defaultBranch=master clone ssh://aur@aur.archlinux.org/<pkgbase>.git`, a per-repository identity, `.SRCINFO` regenerated on every change, and only the `master` branch.
- The AUR's RPC returned no package named `opendeepcool` on 2026-12-16.

**Changelog and CI pinning**
- Keep a Changelog 1.1.0: newest first, ISO dates, `## [Unreleased]` on top, and the sections Added, Changed, Deprecated, Removed, Fixed, Security, with `[YANKED]` for a withdrawn release.
- GitHub Docs, "Workflow dependency lockfiles" (read 2026-12-16): the lockfile pins every action including transitive ones, through the `gh actions-lock` extension. Both of CI's pinned actions are `using: node24` with no `uses:` of their own (their `action.yml` at the pinned commits), so there is nothing transitive to pin.

### Alternatives considered

- **A release program in `tools/`:** more code than the steps it would run. The steps are few. What matters is that a slip can't publish a wrong release, and the tests, the guard and makepkg catch every such slip where it happens.
- **Release notes from a file copied out of the changelog by hand:** the guard never sees the copy. With the notes taken from the tag (D2), the guard checks the exact text GitHub publishes.
- **The checksum committed after tagging:** the tag's archive equals its commit's, so the checksum can come first. Then CI tests the exact `main` users will clone before anything is public (D3).
- **keys.openpgp.org as the keyserver:** it can't verify a no-reply address, and GnuPG refuses the copy without an identity it would serve.
- **Driving the app's real switch during the fresh install:** a second password, and the app on the owner's real desktop, to prove only the polkit dialog (D5).
- **Keeping layer 2 alive on a derived copy of the captures:** the captures are DeepCreative's data, which the phase deletes. Layer 1's expected frames, matched to the captures since Phase 3, keep the proof (D11).
- **GitHub's workflow lockfile:** see D8.

## Decisions

The owner accepted every recommendation below on 2026-12-16, at the cross-check with the solution review. D15–D17 come from the review's questions.

**D1. `main` moves at each release, not only at the phase's sign-off.**
- *Recommendation:* yes. The release commits reach `main` once CI passes on the phase branch, and AGENTS.md's sign-off rule (`AGENTS.md:35`) gets this exception for releases, in the same commit as the procedure (Task 8).
- *Why:*
  - The PRD puts the tags on `main`.
  - The GitHub way builds what `main`'s PKGBUILD names (`README.md` "Install": `git clone`, then `makepkg -si` in `packaging/arch`).
  - A phase that lasts two months or more can't keep `main` at Phase 12 while it releases.
- *If different:* the tags would sit off `main`, and the GitHub way would build Phase 12's PKGBUILD, which names no checked release.

**D2. The release notes are the signed tag's message, and that message is the changelog's section for the version (Keep a Changelog 1.1.0).**
- *Recommendation:* yes:
  - `CHANGELOG.md` at the root;
  - `gh release create --notes-from-tag`;
  - the guard refuses a release tag whose message differs from the section (Task 5).
- *Why:* the guard then checks the exact text GitHub publishes (rule 10; Phase 11's P11-14), and nobody copies anything by hand.
- *If different:* the notes come from a file copied by hand, and the guard never sees that copy.

**D3. The checksum is committed before the tag, computed from the release commit.**
- *Recommendation:* yes, with makepkg's own command, `git -c core.abbrev=no archive --format tar <release commit> | sha256sum`.
- *Why:*
  - The tag's archive and its commit's hash alike (checked 2026-12-16).
  - CI then tests the very `main` users will clone, before the tag is public.
- *If different:* the checksum lands after the tag is public, and for that window `main` names a release with no checksum.

**D4. The release key.**
- *Recommendation:*
  - **What:** one ed25519 key that can only sign. Its identity is the repository's commit identity: the project's GitHub handle and its no-reply address, nothing else.
  - **Expiry:** two years, extended before it ends. Its fingerprint never changes.
  - **Who:** the owner creates it and types its passphrase.
  - **Backup:** the owner keeps the secret key and the revocation certificate offline.
  - **Where it's published:**
    - the owner's GitHub account, which shows the tags as Verified;
    - `keyserver.ubuntu.com`, so `gpg --recv-keys` finds it;
    - `packaging/arch/keys/pgp/<fingerprint>.asc`, makepkg's own convention, which also goes into the AUR.
- *Passphrase cache* (review P13-09): the tag step ends with `gpgconf --reload gpg-agent`. It flushes gpg-agent's cached passphrases (gpg-agent(1), SIGHUP), so no program can sign with the key in the ten minutes after a tag without the passphrase.
- *Why:*
  - The PRD names one long-lived key named with the handle and the no-reply address.
  - An expired key only warns at build time; a revoked one stops every build. So the key's care, not its expiry, is the risk to plan for.
- *If different:* a key without an expiry date is the other choice. A shorter or longer expiry changes only how often the owner extends it.

**D5. The fresh install uses one password, and the Start at boot switch's own program instead of the app's switch.**
- *Recommendation:* yes. One `pkexec` step does all the root work. As root it:
  1. takes the test access away;
  2. uninstalls the package and checks nothing is left;
  3. installs the release candidate and checks nothing is on;
  4. runs `/usr/lib/opendeepcool/opendeepcool-boot on`, the program the switch runs through `pkexec`, and checks the service is active;
  5. gives the test access back.

  Then the check goes on unattended, as the user:
  - it starts the sound helper in the session, as the switch does;
  - it sets the saved settings again through D-Bus and compares them.
- *Why:*
  - The PRD's "turn it on with the app's switch" would mean driving the real app on the owner's real desktop, with a second password, to prove only polkit's dialog.
  - The app's side of the switch is covered unattended by `--only app` with the fake `pkexec`.
  - The owner uses the real dialog in daily use.
- *If different:* the check drives the app's switch in a headless weston. polkit's dialog appears on the owner's desktop, for a second password.

**D6. The release candidate, not the published build, goes on the owner's PC, before the tag. The alpha also goes on through the fresh-install check.**
- *Recommendation:* yes:
  - The installed programs are compared with the published build by their hashes after publishing.
  - The alpha's install is a fresh install too, so the check is proven a month before the beta needs it.
- *Why:*
  - The builds are reproducible: two builds of one commit are alike byte for byte, and the GitHub way's differ only in `.BUILDINFO` and `.MTREE`, as the package test showed.
  - A bug found on the candidate then costs no published version number.
- *When the hashes differ* (P13-07): one of Arch's packages the build uses changed between the two builds, since each run sets up its root from Arch's current packages. The published build then goes on the owner's PC with one more `pkexec pacman -U`, and the report names the package that changed (`.BUILDINFO`).
- *If different:* the owner's PC gets the published build after the tag, and a bug found there needs a new version.

**D7. Bugs found during the stages are kept in a committed tracking file.**
- *Recommendation:* `docs/prp/reports/phase-13-releases.tracking.md`:
  - **What it holds:** the stages' dates and one row per bug, in plain words, with no machine data. Devices are named by their role, never by driver or vendor (rule 10; P13-13).
  - **Outside reports:** others' reports come as GitHub issues (the README's "Reporting a bug", called "Reporting a crash" until 2026-12-20), each mirrored as a row.
  - **Each fix:** a test that fails first, the fix in one commit (rule 4), a `Fixed` line in the changelog, and a new pre-release, which it shares with the other fixes ready at the same time (D16).
- *Why:*
  - The owner's own bugs would otherwise be public issues, with whatever their reports carry.
  - The PRD's stage end ("every open bug fixed with its test") needs a list to check against.
- *If different:* every bug, the owner's included, becomes a public GitHub issue.

**D8. GitHub's workflow lockfile is not adopted.**
- *Recommendation:* keep the pins by commit hash and their check at each sign-off.
- *Why:*
  - The lockfile's main gain is pinning transitive actions, and both of CI's actions are plain Node actions with none.
  - Adopting it would change AGENTS.md's pin rule and add a GitHub CLI extension on the owner's PC.
- *If different:* one `ci:` commit adds `.github/workflows/actions.lock` with `gh actions-lock`, drops the hashes from `ci.yml`, and changes AGENTS.md's sign-off rule.

**D9. The two test races the Rust review left are fixed before the alpha.**
- *Recommendation:* yes, one `test:` commit (Task 2). This is a scope addition that needs the owner's OK.
- *Why:* a flaky CI run would hold up a release push, since `main` moves only on a green run. Phase 12's own sign-off hit one such race.
- *If different:* they stay recorded, and become alpha bugs only if they fail.

**D10. The D-Bus contract freezes exactly at `v1.0.0`.**
- *Recommendation:* the frozen copy is kept as a test fixture, and any change fails the test. That copy holds `…OpenDeepCool1`'s XML as `docs/spec/dbus.md` has it, its state keys and its errors. Any change after `v1.0.0`, an addition included, goes into `…OpenDeepCool2`.
- *Why:*
  - The simplest freeze a test can hold: a byte comparison, with no XML parser.
  - Since the service's introspection is already checked against the document, freezing the document freezes the service.
- *If different:* the test lets additions through. That needs an XML comparison of members, and the owner's rule for which additions count as compatible.

**D11. Layer 2 retires with DeepCreative's captures.**
- *Recommendation:* the commit before the deletion does three things:
  - removes the five differential test files and AGENTS.md's "Layer 2, local" command;
  - marks layer 2 retired in the PRD's Testing Strategy, with the date and the reason;
  - leaves layer 1 (the expected frames and the oracle) as the proof.
- *Why:*
  - The captures are DeepCreative's data, which the phase deletes.
  - Kept, the tests would fail by design ("a missing capture fails it").
- *If different:* a derived copy of the captures stays on the PC, against the success signal.

**D12. The toolchain.**
- *Recommendation:*
  - **Task 1:** the newest stable Rust that Arch's `rust` package also has, on the day Task 1 starts (today 1.100).
  - **During the phase:** no move during the alpha, the beta or for `v1.0.0`.
  - **After `v1.0.0`:** "newest always" resumes.
- *Why:*
  - Cargo refuses to build a package whose `rust-version` is newer than the compiler, and the PKGBUILD builds with Arch's `cargo`.
  - The PRD keeps one build through the alpha and the beta. A move between the beta and `v1.0.0` would release an untested build.
- *If different:* a move for `v1.0.0` would need the whole release gate again before that release.

**D13. Releases are made from the owner's PC, never by CI, and carry no prebuilt package.**
- *Recommendation:* yes.
- *Why:*
  - The signing key never leaves the owner's PC.
  - The PRD installs every stage the GitHub way, with makepkg building from the signed tag.
  - A prebuilt package would need its own signature and its own install path.
- *If different:* CI would hold a signing secret, or users would install unsigned binaries.

**D14. The AUR repository lives in a git-ignored `aur/` folder of the project, with the guard's AUR check as its push hook.**
- *Recommendation:* yes (Task 14).
- *Why:*
  - Its commits must pass the same identity and value checks as this repository's (owner, 2026-10-27; P2-04).
  - Its files must equal `packaging/arch`'s on `main`, so the AUR can't drift from what GitHub builds.
- *If different:* the AUR clone lives elsewhere, and the guard must be told where the sensitive list is.

**D15. The real-cooler checks for Tasks 1 to 8 run once, at the alpha's gate** (review P13-03).
- Every commit runs every password-free check. The full unattended run on the cooler runs once, on the alpha's release candidate, after the fresh install and the next login, as in Phase 12 (its plan D1).
- Task 1's report lists the areas its lint fixes touched. From Task 10, each bug fix follows AGENTS.md's per-commit rule again.

**D16. Fixes ready at the same time share one pre-release** (review P13-04).
- Each fix keeps its own commit, test and `Fixed` line. A fix that waits for no other is released alone.
- The PRD's "Each fix comes out as a new pre-release" changes to match.

**D17. GitHub locks the release tags** (review P13-08).
- Before the first release, the repository gets release immutability: a published release's tag can't be moved or deleted, and its name can't be reused (GitHub Docs, "Immutable releases").
- It also gets a ruleset that blocks force-pushes to `main` and the deletion of `main` and of the `v*` tags. The ruleset's exact rules are read from GitHub's "About rulesets" when it is set up; they are unverified until then.
- Both are recorded in `docs/releasing.md`.

## Visuals

```mermaid
flowchart TD
  F["Fixes on phase-13-releases: one commit each, guard + CI"] --> RC["Release commit: the version, the dated changelog section, README status"]
  RC --> G["Release gate: candidate built from the commit (odc-pkg-test, exported) → on the owner's PC (fresh install for alpha, beta, 1.0.0; pacman -U for a fix) → unattended e2e"]
  G --> CK["Checksum commit: makepkg's hash of the release commit, .SRCINFO"]
  CK --> CI["Push the branch; CI passes"]
  CI --> T["The owner signs tag vX on the release commit; message = changelog section"]
  T --> M["main fast-forwards; push main + tag (owner's OK; guard: tag rules)"]
  M --> P["odc-pkg-test --published vX --previous vW: GitHub's copy, the real key"]
  P --> R["gh release create vX --verify-tag --notes-from-tag (pre-release for alpha and beta; owner's OK)"]
  R --> A["From 1.0.0: AUR push (owner's OK; guard's AUR check), then odc-pkg-test --aur"]
```

Every arrow that publishes something waits for the owner's explicit OK at that moment: a push of `main` or a tag, a GitHub release, an AUR push. Approving this plan doesn't approve them.

## Implementation Context

### Mandatory reading

| File | Why it matters |
|---|---|
| `docs/prp/prds/opendeepcool-lp360.prd.md:536-559` | Phase 13's scope, tests and success signal |
| `docs/prp/prds/opendeepcool-lp360.prd.md:646,655-659,668,697` | The decisions this phase carries out: Rust version, packaging guidelines, release stages, version numbers, fresh install, release source, uninstall, D-Bus contract |
| `docs/prp/plans/phase-11-packaging-final-validation.plan.md:696-709` | Task 8, moved here: the key, the changelog, the checksum after each tag, the AUR identity, the fresh installs |
| `docs/prp/reports/phase-12-deep-review.report.md` ("Deferred recommendations") | SEC-13, ARL-02, ARL-10, ARL-12, the GTK guard, Q14, the lockfile |
| `packaging/arch/PKGBUILD` | The release source, the empty `validpgpkeys`, the `SKIP` checksum |
| `packaging/FILES.md` | What the uninstall must remove, and the AUR's file list |
| `crates/odc-pkg-test/src/{candidate,run}.rs` | The candidate copy, the two install ways, the signed-tags run |
| `crates/odc-e2e/src/dev_interface.rs` | The one-`pkexec` root step to copy for the fresh install |
| `tools/guard/src/main.rs:262-316` | The push check that gains the release-tag rules |
| `crates/odc-service/tests/packaging/pkgbuild.rs:166-221` | The PKGBUILD test that gains the version, key and checksum checks |

### Existing patterns and primitives

- **One root step through `pkexec`:** `crates/odc-e2e/src/dev_interface.rs:7-15,45,164`. The run starts its own program as `pkexec <path> <hidden subcommand>`. The subcommand refuses unless `pkexec` started it, and the run reports each step. The fresh-install root step copies it.
- **Throwaway signing keys and tags:** `crates/odc-pkg-test/src/run.rs:1181-1250`. `gpg --quick-gen-key … ed25519 sign never` in a temporary keyring, and a PKGBUILD copy whose `source=` and `validpgpkeys=(` lines are swapped. The guard's tests and the published mode's own test reuse the method.
- **Atomic test-file writes:** `FakeTree::replace` in `crates/odc-testkit/src/fake_tree.rs` (`eee4082`) writes a file beside the target and renames it into place. Task 2 uses the same method.
- **FILES.md as data:** `crates/odc-pkg-test/src/candidate.rs` reads FILES.md's tables. The fresh install's "nothing left" check reads the same tables, through the same reader moved to wherever both crates can use it.
- **Pushing:** the HTTPS way with the gh login, the remote named (see `docs/local/`).

### Integration points

- `Cargo.toml:5-13` and each member's `[package]`: the workspace version.
- `packaging/arch/{PKGBUILD,.SRCINFO}`, `packaging/arch/keys/pgp/`: the key, the version, the checksum.
- `tools/guard/src/{main,checks}.rs`: the release-tag rules, the AUR check, and `CHANGELOG.md` among the documents the tests read.
- `crates/odc-pkg-test/src/main.rs:53-56`: the flags `--published`, `--previous` and `--aur`.
- `crates/odc-e2e/src/lib.rs:27` (USAGE): the named-only area `fresh-install`.
- `README.md`'s "Status" and "Install" sections: updated at each stage (the README is the user manual since 2026-12-20, and its phase lines moved to `docs/development.md`).
- `AGENTS.md:35` (sign-off rule), `:135` (toolchain), `:148` (layer 2), and Commands: updated with the tasks that change them.

## Scope

### In scope

- Everything in the PRD's Phase 13: the toolchain, the alpha and its month, the fresh install and the beta and its month, the fresh install and `v1.0.0` on GitHub and the AUR, the frozen D-Bus contract, and DeepCreative's deletion.
- What those need: one workspace version and its test, `CHANGELOG.md`, the release key in the repository, the guard's release-tag and AUR checks, the package test's published mode, the fresh-install check, and the written procedure.
- The two test races (D9).

### Not building

- **A release program:** see Alternatives.
- **Releases from CI, prebuilt packages on the GitHub releases, signed commits:** D13. The PRD signs tags only.
- **The AUR before `v1.0.0`:** PRD, Release stages.
- **New features during the stages:** only bug fixes, each with its test. Anything else is a post-v1 item in the PRD.
- **A toolchain move after Task 1, within the phase:** D12.
- **The Phase 12 watch items as tasks:**
  - ARL-10 (thin LTO);
  - ARL-12 (a `systemd>=257` floor);
  - the GTK guard's first check (dropped only once a GTK release with the crash fix is the oldest one users can have);
  - Q14 (announcements in the e2e run).

  Each becomes a task only if a bug in a stage calls for it.
- **System packages installed before the research** (Wine): they stay, unless the owner adds them to the deletion list.

## Delivery Considerations

| Concern | Decision and owned work |
|---|---|
| Discoverability / adoption | README "Status" and "Install" at each stage (Tasks 9, 11, 15); the GitHub release pages; the AUR page from `v1.0.0` |
| Compatibility / migration | The owner's PC moves from the Phase 12 candidate (version `0.1.0-1`) to the alpha by the fresh install (D6). Each later release is an upgrade, which the package test checks from the release before (Task 6). Beta users upgrade to `v1.0.0` the GitHub way, or move to the AUR under the same package name |
| Rollout / reversibility | A pushed tag is never moved or deleted, and once its release is published GitHub's release immutability enforces it (D17). A bad release is fixed by the next version, and the changelog marks it `[YANKED]`. Each release keeps the previous exported package, so the owner's PC can go back with one `pacman -U` |
| Observability | `opendeepcool --report` names the version once Task 3 lands, so every bug report says which release it's from |
| Documentation / communication | `CHANGELOG.md`; `docs/releasing.md`; README "Install" with the key's import and removal. FILES.md: the key file among the PKGBUILD's own files, and in "What outlasts the uninstall" the key a user imported into their own keyring |

## Implementation

The tasks run in this order. Each is one commit, or one commit per item it lists (rule 4), and each commit passes the guard and CI. Tasks 1 to 8 come before the alpha. Their real-cooler checks run once, at the alpha's gate (D15).

### 1. The toolchain moves to the newest stable Rust that Arch ships

**Files and integration points**
- `Cargo.toml:7-11`: UPDATE `rust-version`, and the comment above it, to record the move.
- `mise.toml:4`: UPDATE `rust`.
- `AGENTS.md:135`: UPDATE the Toolchain line to say the move happened, with its version.
- The PRD's "Rust version" decision (`:646`): UPDATE with the version and the date.
- Code: only what new warnings and lints require.

**Implementation**
- On the day, read the newest stable from the Rust blog's releases and Arch's `extra/rust` version, and take the newest both have (D12).
- `mise install`.
- Fix each new warning or clippy lint in the code. An `allow` needs its reason in a comment.
- `Cargo.lock` doesn't change. No `cargo update` here.

**Tests**
- The whole suite on the new compiler, the weston tests included.
- Layer 2 while the captures exist, since every crate's machine code changes.
- The real-cooler run comes at the alpha's gate (Task 9), where this build is installed.

**Validation**
- The five commands of AGENTS.md's "Build, test, lint, format, document": all pass.
- `cargo test -p odc-app --features weston-tests`: passes.
- The layer-2 commands of AGENTS.md: 0 mismatches, as on 2026-12-15.
- `cargo run -p odc-bindings -- --check`: unchanged.
- CI passes on the branch.

### 2. The two test races are fixed (D9)

**Files and integration points**
- `crates/odc-audio/tests/helper.rs`: the fake `pw-record` writes each line in one write.
- `crates/odc-e2e/tests/music_tools.rs`: the fake helper writes its pid file beside the target and renames it in.
- Both are as the Rust review's sign-off section describes them (`docs/prp/deep-review/rust-review.md`, "What remains").

**Implementation**
- The `FakeTree::replace` method (`eee4082`): write fully, then rename.

**Tests**
- For each race, a copy that holds the write halfway shows the reader failing before the fix and passing after, as `eee4082` showed its race.

**Validation**
- `cargo test -p odc-audio --test helper` and `cargo test -p odc-e2e --test music_tools`: pass. Then the workspace.

### 3. One version for the whole workspace, and the changelog

**Files and integration points**
- `Cargo.toml:5`: ADD `version = "0.1.0"` to `[workspace.package]`. Every member's `[package]` gets `version.workspace = true`, the tools included.
- `CHANGELOG.md`: CREATE, with:
  - Keep a Changelog 1.1.0's header and a line that the project follows Semantic Versioning (its 0.y.z rule, as the PRD's Version numbers decision says);
  - one `## [Unreleased]` section listing what `0.1.0` brings, in plain words with no machine data: the display service and its 25 modes, the settings app, the package (25 corrected on 2026-12-16 from a first 23: the spec's modes are 1–26 but 17, as `Mode::all()` gives them);
  - version headings without link references, which would repeat the repository's URL for each version.
- `crates/odc-service/tests/packaging/pkgbuild.rs`: ADD `one_version_everywhere`.
- `tools/guard/src/checks.rs:201-215`: ADD `CHANGELOG.md` to the documents whose change runs the Rust checks. AGENTS.md's list of those documents follows.

**Implementation**
- `one_version_everywhere` checks:
  - `CARGO_PKG_VERSION` equals the PKGBUILD's `pkgver` and `.SRCINFO`'s;
  - every workspace member inherits the version, and none sets its own;
  - the changelog's headings are `[Unreleased]` or `[x.y.z] - YYYY-MM-DD`, optionally followed by ` [YANKED]`;
  - its newest dated heading, once there is one, names the workspace version.
- The guard checks the release itself (Task 5), so the one case this test lets through, before the first release, never reaches a user.

**Tests**
- The new test fails on today's tree (`0.0.0` against `0.1.0`), then passes.
- `opendeepcool --report`'s own test prints `0.1.0`.

**Validation**
- `cargo test -p odc-service --test packaging`: passes. Then the guard's full checks.

### 4. The release key, and the PKGBUILD accepts only its signatures

**The owner's steps** (the owner's own key, so nothing system-level; publishing it is outward-facing, and the owner does it):
1. Create the key: `gpg --quick-gen-key "$(git config user.name) <$(git config user.email)>" ed25519 sign 2y`. The identity comes from the repository's configured commit identity, so no address is typed. The passphrase goes in through pinentry.
2. Back up offline the secret key (`gpg --export-secret-keys --armor <fingerprint>`) and the revocation certificate gpg wrote when it made the key (`~/.gnupg/openpgp-revocs.d/<fingerprint>.rev`).
3. Add the public key to the GitHub account (Settings, "SSH and GPG keys"), and send it to `keyserver.ubuntu.com` (`gpg --keyserver hkps://keyserver.ubuntu.com --send-keys <fingerprint>`).

**Files and integration points**
- `packaging/arch/keys/pgp/<fingerprint>.asc`: CREATE with `gpg --armor --export --export-options export-minimal <fingerprint>`.
- `packaging/arch/PKGBUILD:47-48`: UPDATE `validpgpkeys=('<fingerprint>')`. The comment now says the checksum comes with each release's checksum commit. `.SRCINFO` is regenerated with `makepkg --printsrcinfo`.
- `packaging/FILES.md`:
  - ADD the key file's row to "The PKGBUILD's own files";
  - ADD to "What outlasts the uninstall": the key a user imported into their own keyring, and how they remove it.
- `crates/odc-service/tests/packaging/pkgbuild.rs`: EXTEND `the_pkgbuild_builds_the_signed_tag`.

**Implementation**
- The extended test checks:
  - `validpgpkeys` holds exactly one 40-character uppercase hexadecimal fingerprint;
  - `keys/pgp/` holds exactly `<that>.asc`;
  - `.SRCINFO` has `validpgpkeys = <that>`.
- It also reads the file with `gpg --homedir <temporary> --show-keys --with-colons` and checks that:
  - there is one primary key with that fingerprint, able to sign;
  - it has an expiry date and isn't revoked;
  - its one identity is `<handle> <…+<handle>@users.noreply.github.com>`, where `<handle>` comes from the PKGBUILD's `url`.
- The test doesn't depend on today's date: a key that has expired only warns at build time (Evidence), and its extension is the procedure's job (Task 8).

**Tests**
- The extended test fails while `validpgpkeys` is empty, then passes.
- One case each for a lowercase fingerprint, a second identity, and a file name that differs from `validpgpkeys`, run against key files made in a temporary keyring.

**Validation**
- `cargo test -p odc-service --test packaging`: passes.
- After the commit, `cargo run -p odc-e2e -- --only package --require container`: passes, the throwaway signed tag still swapped in (`run.rs:1246`).

### 5. The guard checks release tags

**Files and integration points**
- `tools/guard/src/main.rs:262-316`: UPDATE `pre_push` and `check_tag`.
- `tools/guard/tests/`: ADD tests.
- AGENTS.md "Commit guard": one line on the release-tag rules.

**Implementation**
- A pushed `refs/tags/v*` passes only if all of these hold:
  - it is an annotated tag;
  - `git verify-tag --raw` passes in a temporary `GNUPGHOME` that holds only the tagged tree's `packaging/arch/keys/pgp/<fingerprint>.asc`, and the `VALIDSIG` fingerprint equals that tree's `validpgpkeys`;
  - its name is `v` and the workspace version at the tagged commit, which equals the PKGBUILD's `pkgver` there;
  - its message equals the tagged tree's changelog section for that version, from its heading to the line before the next `## [`;
  - the tagged commit is an ancestor of the local `main`;
  - it passes the tagger and message checks the guard already runs.
- Other tags are checked as today.
- A refusal names the broken rule. The push sends nothing, and the local tag can be made again.

**Tests**
- One test per rule, each with a throwaway repository and a throwaway ed25519 key (the method of `run.rs:1181-1250`): a lightweight tag, an unsigned tag, another key's signature, a wrong name, a message that differs from the section, a tag off `main`.
- One test of a tag that passes.

**Validation**
- `cargo test -p odc-guard`: passes. The guard checks its own commit.

### 6. The package test builds a published release, and the upgrade from the one before

**Files and integration points**
- `crates/odc-pkg-test/src/{main,run,candidate}.rs`: ADD the flags `--published <tag>`, `--previous <tag>` and `--aur`.
- AGENTS.md Commands: ADD them.

**Implementation**
- **The candidate fix, first:** the candidate's and the signed-tags run's PKGBUILD copies set `sha256sums=('SKIP')`. The candidate's source is pinned by its full commit id, and the signed-tags tag is a throwaway. Otherwise a committed release checksum would fail every candidate build after the first release (`candidate.rs:54-75`).
- **`--published vX`:**
  - Refuses unless GitHub has the tag, and `main` on GitHub names `vX`, with a checksum that isn't `SKIP`.
  - In the rootless root, as today, the builder imports the key from `main`'s `packaging/arch/keys/pgp/`, as the README tells users.
  - It clones GitHub's repository and builds with `makepkg -si`, which checks the signature and the checksum.
  - Then the install and uninstall checks the candidate gets.
- **`--previous vW`:** first builds and installs `vW` from its own tagged PKGBUILD, which has a `SKIP` checksum but a signature makepkg still checks. Then it upgrades to `vX` with the upgrade checks the candidate's release-1-to-2 run makes.
- **`--aur` (from `v1.0.0`):** builds from `https://aur.archlinux.org/opendeepcool.git` instead. It first checks that the AUR repository holds exactly FILES.md's AUR list, each file byte for byte as on GitHub's `main`.
- **`--export <dir>`:** as today.

**Tests**
- In-process:
  - the argument refusals;
  - the AUR file comparison against fake trees (one file extra, one missing, one changed);
  - the `SKIP` in the candidate copy.
- Before the first release: one run of `--published` against a local bare copy with a throwaway signed tag, in the method of `signed_tags`. Kept as the mode's own test.

**Validation**
- `cargo test -p odc-pkg-test`: passes.
- `cargo run -p odc-e2e -- --only package --require container` on the commit: passes.
- The first real `--published` run is the alpha's (Task 9).

### 7. `odc-e2e` checks a fresh install on the PC it runs on

**Files and integration points**
- `crates/odc-e2e/src/fresh_install.rs`: CREATE.
- `crates/odc-e2e/src/lib.rs:27`: ADD the named-only area `fresh-install` and its flag `--package <file>`. The hidden root subcommand `fresh-install-root` stays out of USAGE, as `dev-interface-root` does.
- AGENTS.md Commands: ADD the command.

**Implementation**
1. **As the user, before:**
   - It refuses unless the package is installed, the service runs with the cooler connected, the `--package` file is an OpenDeepCool package, and no test session or research rig runs.
   - It keeps the settings `GetState` returns.
2. **One `pkexec` step** (D5) runs `odc-e2e fresh-install-root --package <file>`. `pkexec` lets the caller choose the arguments, so the step refuses (P13-06):
   - unless `pkexec` started it (`dev_interface.rs:164`);
   - any argument but `--package <file>`;
   - a file that isn't a plain file, or whose `.PKGINFO` doesn't say `pkgname = opendeepcool`.

   As root it:
   1. Takes the test access away, through `odc-dev`'s own root entry point for its teardown (`remove-root`), so its manifest stays true.
   2. Keeps the list of files `pacman -Qlq opendeepcool` gives, then runs `pacman -R --noconfirm opendeepcool`.
   3. Checks that nothing is left:
      - every file of that list is gone, so the removed package's own list is the reference, not the checkout's FILES.md, which may already describe a newer version (P13-05);
      - both enabled links are gone, as FILES.md lists them with what else pacman doesn't track;
      - there is no `opendeepcool` account or group;
      - there is no `/var/lib/opendeepcool`;
      - no administrator's file under its names is left in `/etc` or `/run`;
      - every cooler hidraw node is `root:root 0600` (ARL-02);
      - each `package-*` energy counter's group is root, with no group read.
   4. Runs `pacman -U --noconfirm <file>`.
   5. Checks that nothing is on: neither unit is enabled or active, and there is no state folder.
   6. Runs `/usr/lib/opendeepcool/opendeepcool-boot on`.
   7. Checks that the service is active.
   8. Gives the test access back, through `odc-dev setup --test-access`'s root part (`test-access-root`).

   It reports each step. A failure stops the step there and reports what the PC holds.
3. **As the user, after:**
   - `systemctl --user start opendeepcool-audio.service`, as the switch does in this session.
   - The service connects to the cooler.
   - The kept settings are set again through the D-Bus setters, and `GetState` equals the kept one.
   - The sound helper is active.
   - The report says the next login completes the test access.

**Tests**
- In-process, against fake roots (`FakeTree`):
  - the "nothing left" check fails for each kind of leftover, one at a time;
  - the "nothing on" check fails for an enabled link and for a state folder;
  - the caller and argument refusals, as `dev_interface.rs`'s tests do, with one case each for a second argument, a directory, a link and another package's file.
- The settings round-trip against the fake service.

**Validation**
- `cargo test -p odc-e2e`: passes.
- The first real run is the alpha's install (Task 9, D6).

### 8. The release procedure, written down

**Files and integration points**
- `docs/releasing.md`: CREATE, with the steps of the diagram and their exact commands:
  - the release commit, the gate, the checksum command (D3), `main`, the push, `--published`, `gh release create`;
  - the tag: `git tag -s --cleanup=verbatim -u <fingerprint> vX -F <section>`, the passphrase typed in pinentry. Without `--cleanup=verbatim`, git's default `strip` drops every line that starts with `#`, so the section's headings would be lost and the guard would refuse the tag (git-tag(1); P13-01). Then `gpgconf --reload gpg-agent` (D4);
  - GitHub's release immutability and the ruleset for `main` and the `v*` tags (D17): how they were set, and that they stay on;
  - a fix to the packaging alone after a release (a dependency, a checksum): `pkgrel` + 1 on `main`, and in the AUR from `v1.0.0`, with no new tag and no GitHub release (P13-11);
  - the AUR steps from `v1.0.0`;
  - the key's care: extend its expiry at least six months before it ends, and publish the extended key in all three places; what to do if the key is lost (revoke it, make a new one, change `validpgpkeys`, release again);
  - a bad release: the next version, and `[YANKED]` in the changelog.
- `AGENTS.md`:
  - `:35`, the sign-off rule with D1's exception;
  - Commands, one line pointing to `docs/releasing.md`.

**Validation**
- The guard and CI. AGENTS.md stays under 200 lines.

### 9. The alpha, `v0.1.0`

1. **Before the first release:**
   - **Tracking file:** CREATE `docs/prp/reports/phase-13-releases.tracking.md` (D7): the stages table and an empty bugs table.
   - **GitHub's locks (D17):** release immutability and the ruleset are on, set with the owner's OK given on 2026-12-16, and read back.
2. **Release commit:**
   - The changelog's `[Unreleased]` becomes `[0.1.0] - <date>`, with a new empty `[Unreleased]` above it.
   - README "Status": the alpha, meant for the developer's own PC, with testers welcome to wait for the beta.
   - README "Install": importing the key (`gpg --import packaging/arch/keys/pgp/<fingerprint>.asc`, or `gpg --recv-keys <fingerprint>`), the GitHub way, and how to remove the key afterwards.
   - The key's full fingerprint, with a line saying to compare it with the keys the project's GitHub account publishes, and to fetch the key by its full fingerprint only, since a keyserver checks no identity (P13-10).
3. **Gate:**
   - CI passes on the branch.
   - `cargo run -p odc-pkg-test -- --repo . --work target/pkg-work --export target/candidate-<commit>` passes.
   - The fresh install with the exported package (Task 7, one password, D6).
   - The owner logs out and in again, or restarts the PC (P13-02). The fresh install gave the account its group back, but a session keeps the groups it started with, and the full run needs the group for the cooler and the CPU's energy counters.
   - The full unattended run against it, `cargo run -p odc-e2e -- --dev-interface --require <the list in docs/local/>` (one password): every check passes.
4. **Checksum commit:** `git -c core.abbrev=no archive --format tar <release commit> | sha256sum` into `sha256sums`, `.SRCINFO` regenerated, then `--only package` on it.
5. **Push and tag:**
   - Push the branch, and CI passes.
   - The owner's passphrase signs `v0.1.0` on the release commit, with the section as its message, kept verbatim (`--cleanup=verbatim`, Task 8). `gpgconf --reload gpg-agent` flushes the passphrase (D4). `git verify-tag v0.1.0` passes.
6. **`main`:** with the owner's OK, `main` fast-forwards to the checksum commit, and `main` and the tag are pushed the documented way. The guard's tag rules pass, and CI passes on `main` and on the tag.
7. **Published check:** `cargo run -p odc-pkg-test -- --repo . --work target/pkg-work --published v0.1.0 --export target/published-v0.1.0` passes. Its programs' hashes equal the installed ones (D6).
8. **GitHub release:** with the owner's OK, `gh release create v0.1.0 --verify-tag --prerelease --notes-from-tag --title "OpenDeepCool 0.1.0 (alpha)"`, then read back with `gh release view v0.1.0`.
9. **Tracking:** the alpha's start date, and its earliest end, one month later.

### 10. The alpha month

- **Each bug** follows D7:
  - its row in the tracking file;
  - a failing test, then the fix in one commit with the e2e areas AGENTS.md names for what it touches;
  - a `Fixed` line under `[Unreleased]`.
- **Then a patch release `0.1.(z+1)`**, carrying every fix ready at that moment (D16), through Task 9's steps 2 to 9:
  - the version moves in `Cargo.toml`, `pkgver` (with `pkgrel=1`), `.SRCINFO` and the changelog;
  - the gate's install on the owner's PC is `pkexec pacman -U` of the candidate (one password);
  - the gate's e2e run covers only the areas the fix touched;
  - `--published` runs with `--previous v0.1.z`.
- **The stage ends** at least one month after `v0.1.0`'s GitHub release was published (2026-12-19, so not before 2027-01-19; owner, 2026-12-19), with every bug closed. The tracking file records the end.

### 11. The fresh install, then the beta, `v0.9.0`

- **Release commit:**
  - `0.9.0` in `Cargo.toml`, `pkgver` (`pkgrel=1`), `.SRCINFO`, and the changelog's `[0.9.0] - <date>`;
  - README "Status": the beta, for anyone with an LP360 on Arch or an Arch-based distribution, with "Install" written for them.
- **Gate:**
  - the fresh install, required here by the PRD;
  - the next login (P13-02);
  - the full unattended run.
- **Then** Task 9's steps 4 to 9:
  - `--published v0.9.0 --previous v0.1.<last>`;
  - `--title "OpenDeepCool 0.9.0 (beta)"`, still `--prerelease`.

### 12. The beta month

- As Task 10, with `0.9.z`.

### 13. The D-Bus contract is frozen for `v1.0.0`

**Files and integration points**
- `crates/odc-ipc/tests/frozen/`: CREATE with `…OpenDeepCool1`'s XML as `docs/spec/dbus.md` has it on that day, its state keys and its errors.
- `crates/odc-ipc/tests/contract.rs`: ADD the comparison.
- `docs/spec/dbus.md:5`: UPDATE to say it's frozen since `v1.0.0`, that any change to `…OpenDeepCool1`, an addition included, goes into `…OpenDeepCool2` (D10), and where the frozen copy is.

**Implementation**
- A byte comparison of the document's interface XML with the frozen copy, and of the state keys and errors (D10).

**Tests**
- The test passes on the day, and fails when any member, key or error changes, shown by one case for each.

**Validation**
- `cargo test -p odc-ipc --test contract`: passes.

### 14. The guard checks the AUR repository

**Files and integration points**
- `tools/guard/src/`: ADD an `aur-pre-push` hook mode.
- `.gitignore`: ADD `/aur/`.
- `docs/releasing.md`: ADD the hook's install line.

**Implementation**
- The mode loads the sensitive list from the workspace it was built in, and refuses if that list is absent: inside `aur/` there is no `docs/local/`.
- It runs the commit checks `pre_push` runs: identity, message and added lines.
- It checks that the pushed tree holds exactly FILES.md's AUR list, each file equal to this repository's `packaging/arch` on the local `main`.

**Tests**
- Throwaway AUR-like repositories: a wrong identity, a listed value in a file, a file extra, a file that differs from `main`, and one that passes.

**Validation**
- `cargo test -p odc-guard`: passes.

### 15. The fresh install, then `v1.0.0` on GitHub and the AUR

- **Release commit:**
  - `1.0.0`, and the changelog's `[1.0.0] - <date>`;
  - README "Status": 1.0;
  - README "Install": the AUR way first (an AUR helper, or `git clone` of the AUR repository and `makepkg -si`), then the GitHub way.
- **Gate:** the fresh install, the next login (P13-02) and the full unattended run.
- **Then** Task 9's steps 4 to 7: `--published v1.0.0 --previous v0.9.<last>`.
- **GitHub release:** `gh release create v1.0.0 --verify-tag --notes-from-tag --title "OpenDeepCool 1.0.0" --latest`, not a pre-release, with the owner's OK.
- **The AUR** (each step outward-facing; the owner's OK first):
  1. The owner makes an AUR account and an SSH key for the AUR only, and adds it to the account (AUR guidelines). If the key has a passphrase and no agent runs in the agent's shell, the owner runs the push with `!`.
  2. Check again that the name `opendeepcool` is free.
  3. Clone the repository into `aur/` with `git -c init.defaultBranch=master clone ssh://aur@aur.archlinux.org/opendeepcool.git aur`.
  4. Set that repository's `user.name` and `user.email` to this repository's identity, and its pre-push hook to Task 14's mode.
  5. Copy FILES.md's AUR files from `main`, commit, and push.
  6. Run `cargo run -p odc-pkg-test -- --published v1.0.0 --aur`: it passes.
- **Tracking:** `v1.0.0`'s date.

### 16. DeepCreative is deleted from the owner's PC

**1. The list, written in `docs/local/`** (its paths are local, so the plan names only the kinds; owner, 2026-10-23):
- **In `research/`:**
  - the Wine prefix;
  - the extracted app;
  - the captures, timelines and screenshots;
  - the static-analysis extracts;
  - DeepCreative's saved-data copies;
  - the research tools: the hook programs, the static tools, the run folder;
  - the Wine Mono installer;
  - the notes.
- **Outside the project:** the installer copy.
- **For the owner to decide, each with the reason it might stay:**
  - DeepCool's LP360 manual in `docs/reference/vendor/`, a DeepCool document but not DeepCreative;
  - the git bundle of the repository's history before the privacy clean-up, kept in `research/`, which isn't DeepCreative;
  - Claude Code's session logs for this project, which hold excerpts of DeepCreative's code read in Phases 1 to 3. Only the logs would go: the agent's memory notes sit beside them, hold no DeepCreative code, and stay (P13-14);
  - the Node runtime in `mise.local.toml`, which only the research tools used.

**2. Confirm:** the owner confirms the list (AskUserQuestion). Nothing is deleted before that.

**3. Retire layer 2 (D11), one commit:**
- remove `crates/odc-protocol/tests/differential_captures.rs` and the four `crates/odc-render/tests/differential_*.rs`;
- remove AGENTS.md's "Layer 2, local" command, and rule 5's bullet on the differential tests, an owner rule changed by D11 (P13-12);
- remove CLAUDE.md's line on reverse engineering DeepCreative with the REA skill, since nothing is left to study (P13-12);
- mark layer 2 retired in the PRD's Testing Strategy (the date, and why);
- the spec's references to the captures stay as history.

**4. Delete the confirmed items.** They belong to the owner's account, so no root is needed. Update `docs/local/machine.md`'s research section.

**5. Check:**
- a search of the owner's home by the names DeepCool, DeepCreative and its data folders finds only this project's own committed files;
- `research/` holds nothing of DeepCreative.

### 17. Phase 13 closes

- `cargo run -p odc-e2e -- --dev-interface --only baseline --require dev-service` (one password), for the PRD's Success Metrics.
- The report `docs/prp/reports/phase-13-releases.report.md`.
- The PRD row set to `complete`, and the phase's line in `docs/development.md` (in the README until 2026-12-20).
- The sign-off as AGENTS.md describes it: CI's pins checked for newer releases, the branch pushed, CI passing, `main` fast-forwarded and pushed. `main` already carries `v1.0.0`; these commits change no released tag.

## Acceptance

1. **AC1 — The alpha is published.**
   - **The tag:** the guard's rules pass on `v0.1.0`, a signed tag on `main`. makepkg accepts its signature only from the one key in `validpgpkeys`.
   - **The GitHub release:** a pre-release titled as the alpha, whose notes are the changelog's section.
   - **The checks:** `odc-pkg-test --published v0.1.0` passed.
   - **The owner's PC:** it runs that build, installed through a fresh-install check that passed.
2. **AC2 — Each stage closes properly.** It lasts at least a month after its first release, and ends with no open bug in the tracking file. Each fix has its test and its own pre-release, which passed its gate and `--published --previous`.
3. **AC3 — The beta is published** as in AC1, after a passing fresh install, with the upgrade from the last alpha checked.
4. **AC4 — `v1.0.0` is on GitHub and the AUR.**
   - **GitHub:** a release, not a pre-release, after a passing fresh install.
   - **The AUR:** it holds exactly FILES.md's list, each file equal to `main`'s, and `--published v1.0.0 --previous v0.9.z` and `--aur` passed.
   - **The D-Bus contract:** frozen by its test.
5. **AC5 — DeepCreative is gone.** Every item on the confirmed list is deleted, the search finds no DeepCreative material, and layer 2 is retired in the code, AGENTS.md and the PRD.
6. **AC6 — The invariants held throughout.**
   - One version in Cargo, the PKGBUILD, the changelog and the tag.
   - No outward-facing text carried a listed value: tags, release notes and AUR commits included.
   - Every system change went through `pkexec` with the owner's approval.
   - `main` moved only on a passing CI run.
   - Every publication waited for the owner's OK.

## Validation

| Gate | Command or procedure | Proves |
|---|---|---|
| Each commit | AGENTS.md's five commands and the guard, with the weston tests and layer 2 where AGENTS.md asks | Tasks 1–8, 13, 14; AC6 |
| Packaging change | `cargo run -p odc-e2e -- --only package --require container` | Tasks 4, 6, each checksum commit |
| Release candidate | `cargo run -p odc-pkg-test -- --repo . --work target/pkg-work --export <dir>` | Each release's gate |
| Fresh install | `cargo run -p odc-e2e -- --only fresh-install --package <file>` (one password) | AC1, AC3, AC4 |
| Full run on the cooler | `cargo run -p odc-e2e -- --dev-interface --require <the list in docs/local/>` (one password) | Each stage's gate |
| Published release | `cargo run -p odc-pkg-test -- --published vX --previous vW` (and `--aur` from 1.0.0) | AC1–AC4 |
| Push | The guard's pre-push rules, then CI on the branch, `main` and the tag | AC1, AC6 |
| Phase end | `cargo run -p odc-e2e -- --dev-interface --only baseline --require dev-service` | Success Metrics |

## Risks

| Risk | Recommendation | Evidence / mitigation | Consequence if it happens |
|---|---|---|---|
| A future git changes `git archive`'s tar output | Accept | The signature stays the main check. makepkg itself uses this checksum for every git source. A new checksum is one PKGBUILD commit | Builds fail the checksum until that commit |
| The key is lost | Offline backup (D4) | The procedure covers recovery | Without a backup: a new key, `validpgpkeys` changed, and a new release |
| The key is stolen | Revoke it at once with the stored certificate | makepkg refuses a revoked key (Evidence) | Every old tag stops building until it is re-tagged with a new key |
| The key expires | Extend it at least six months before (Task 8) | An expired key only warns at build time | Warnings for users until the extended key is published |
| Arch's `rust` lags behind the newest stable on Task 1's day | Take Arch's version (D12) | Cargo errors on a newer `rust-version` | — |
| A flaky test holds up a release push | D9, and the rule to fix a failure at once | Phase 12's sign-off hit one | The release waits for the fix |
| The fresh install fails after the uninstall | The step stops and reports; the previous exported package stays at hand | One `pkexec pacman -U` restores it | The display stays dark until then |
| A published tag turns out bad | Never move or delete it | The next version fixes it, and the changelog marks it `[YANKED]` | One version number spent |
| Someone takes the AUR name before `v1.0.0` | Checked again at Task 15 | It was free on 2026-12-16 | A different package name, decided by the owner |
| pinentry can't reach the owner from the agent's shell | The owner runs the tag command with `!` | The pinentry wrapper picks its front end when it runs | — |

## Related Plans

- **Depends on:** `docs/prp/plans/phase-12-deep-review.plan.md` (complete) and `docs/prp/plans/phase-11-packaging-final-validation.plan.md` (its Task 8 moved here).
- **Followed by:** None (v1's last phase; post-v1 items stay in the PRD).

## Agent Notes

- **Outward-facing text** (tags, release notes, GitHub releases, the AUR repository and its commits) follows rule 10 like committed files, and the guard checks it at push. Never paste a `--report` output, a journal line or a path into any of them.
- **pkexec, never sudo:** every root step runs through `pkexec`, the owner typing the password in polkit's dialog.
- **Pushing:** the documented HTTPS way, naming the remote (see `docs/local/`).
- **Heavy runs one at a time:** no package test during an e2e run, and the CPU stays far from 60 °C.
