# Releasing OpenDeepCool

How a release is made, step by step (Phase 13 plan, Task 8). The owner makes every release on the development PC, never CI. Users build it from source with makepkg, the GitHub way and from `1.0.0` the AUR way, so no prebuilt package is published (plan D13).

A release is:

- a signed tag `vX` on `main`, whose message is the changelog's section for `X` (plan D2);
- `main`'s PKGBUILD naming that tag, the release key and the SHA-256 of the tag's archive (plan D3);
- a GitHub release made from the tag: a pre-release for the alpha (`0.1.z`) and the beta (`0.9.z`), a full release from `1.0.0`;
- from `1.0.0`, the same PKGBUILD in the AUR.

Every step that publishes something waits for the owner's explicit OK at that moment: each push, the GitHub release, the AUR push, each key upload. Agreeing to make a release doesn't agree to its pushes.

## Names used below

| Name | Meaning |
|---|---|
| `X` | The version being released, which `Cargo.toml`'s `[workspace.package]` sets |
| `W` | The release before it, if there is one |
| `<branch>` | The current phase's branch, where every release commit is made |
| `<C>` | The release commit: the one the tag names |
| `FPR` | The release key's fingerprint, `0F452D13C45030C56686E52FCBCEF9A55159C831` |
| `<list>` | What must run real on the development PC (`odc-e2e --require`), kept in `docs/local/` |

## 1. The release commit

On `<branch>`, with nothing uncommitted:

1. `Cargo.toml`: `version = "X"` under `[workspace.package]`. Then `cargo update --workspace`, which writes it into `Cargo.lock`.
2. `packaging/arch/PKGBUILD`: `pkgver=X`, `pkgrel=1` and `sha256sums=('SKIP')`. A commit can't hold the checksum of its own archive, so the checksum comes in a commit of its own (step 3). Then regenerate `.SRCINFO`: `(cd packaging/arch && makepkg --printsrcinfo > .SRCINFO)`.
3. `CHANGELOG.md`: the changes under `## [Unreleased]` move under a new heading, `## [X] - YYYY-MM-DD` with today's date, and an empty `## [Unreleased]` stays above it (Keep a Changelog 1.1.0).
4. `README.md`: "Status", and "Install" when the stage changes (alpha, beta, `1.0.0`).
5. Commit, for example `chore: release X`. The packaging test `one_version_everywhere` checks that the versions agree.

## 2. The gate

The release commit is tested before anything is published.

1. With the owner's OK, push the branch: `git push origin <branch>`. CI must pass on it.
2. Build the candidate from the commit in a rootless throwaway root. It takes about ten minutes and changes nothing on the PC:

   ```sh
   cargo run -p odc-pkg-test -- --repo . --work target/pkg-work --export target/candidate-<C>
   ```

3. Install the candidate on the development PC (plan D6):
   - **The alpha, the beta and `1.0.0`**, afresh, with one password:

     ```sh
     cargo run -p odc-e2e -- --only fresh-install --package target/candidate-<C>/opendeepcool-X-1-x86_64.pkg.tar.zst --require lp360
     ```

     Then the owner logs out and in again, or restarts the PC. A session keeps the groups it started with, and the next run needs the account's group back for the cooler and the CPU's energy counters (review P13-02).
   - **A fix release**, with one password: `pkexec pacman -U target/candidate-<C>/opendeepcool-X-1-x86_64.pkg.tar.zst`.
4. Run the unattended checks against the installed candidate, with one password; every check must pass:

   ```sh
   cargo run -p odc-e2e -- --dev-interface --require <list>
   ```

   The full run takes about twenty minutes. A fix release runs only the areas AGENTS.md names for what it touched (`--only <area>`).

## 3. The checksum commit

1. Compute the checksum of the tag's archive, with the command makepkg uses for a git source (plan D3):

   ```sh
   git -c core.abbrev=no archive --format tar <C> | sha256sum
   ```

2. Put it in the PKGBUILD, `sha256sums=('<sum>')`, and regenerate `.SRCINFO` as in step 1.
3. Commit, for example `build: X's checksum in the PKGBUILD`.
4. Run the package test from this commit: `cargo run -p odc-e2e -- --only package --require container`. Its GitHub way builds a stand-in release whose checksum is computed the same way.
5. With the owner's OK, push the branch. CI must pass.

## 4. The tag

1. Write the changelog's section to a file, and check the file isn't empty:

   ```sh
   awk -v v="X" 'index($0, "## [" v "] - ") == 1 {p = 1; print; next} p && /^## \[/ {exit} p' CHANGELOG.md > target/vX.notes
   test -s target/vX.notes
   ```

2. Sign the tag on the release commit:

   ```sh
   git tag -s --cleanup=verbatim -u FPR vX -F target/vX.notes <C>
   ```

   The owner types the passphrase in gpg's dialog, which closes after about a minute. `--cleanup=verbatim` keeps the message exactly as written. git's default cleanup, `strip`, drops every line that starts with `#`, so the section's headings would be lost and the guard would refuse the tag (git-tag(1); review P13-01).
3. Flush the passphrase at once: `gpgconf --reload gpg-agent`. Otherwise gpg-agent keeps it for ten minutes after its last use, and during that time any program of the owner's could sign with the key (gpg-agent(1); plan D4).
4. Check the tag: `git verify-tag vX` must report a good signature by FPR.

## 5. `main` and the tag on GitHub

1. Fast-forward `main` to the checksum commit: `git switch main && git merge --ff-only <branch> && git switch <branch>`.
2. With the owner's OK, push both: `git push origin main vX`. The guard's pre-push hook checks the tag first:
   - it is annotated, and signed by the key that the tagged commit's PKGBUILD names;
   - it is named `v` and the workspace version;
   - its message is the changelog's section;
   - it tags a commit on `main`.
3. CI must pass on `main` and on the tag.

A pushed tag is never moved or deleted. The ruleset forbids both, and once the tag has a GitHub release, so does GitHub.

## 6. The published check

Build GitHub's copy as a user builds it, with the real key. The first release has no `--previous`:

```sh
cargo run -p odc-pkg-test -- --repo . --work target/pkg-work --published vX --previous vW --export target/published-vX
```

It refuses unless GitHub has the signed tag on `main` and `main`'s PKGBUILD builds it with its checksum.

Then the programs it built must be the ones installed at the gate (plan D6):

```sh
pkg=target/published-vX/opendeepcool-X-1-x86_64.pkg.tar.zst
for f in /usr/bin/opendeepcool /usr/lib/opendeepcool/*; do
  if [ "$(bsdtar -xOf "$pkg" "${f#/}" | sha256sum)" = "$(sha256sum < "$f")" ]; then echo "same: $f"; else echo "DIFFERS: $f"; fi
done
```

A difference means the release isn't what was tested. Find out why before the GitHub release.

## 7. The GitHub release

With the owner's OK, one of:

| Stage | Command |
|---|---|
| Alpha | `gh release create vX --verify-tag --prerelease --notes-from-tag --title "OpenDeepCool X (alpha)"` |
| Beta | `gh release create vX --verify-tag --prerelease --notes-from-tag --title "OpenDeepCool X (beta)"` |
| `1.0.0` and later | `gh release create vX --verify-tag --notes-from-tag --title "OpenDeepCool X" --latest` |

- `--verify-tag` refuses unless the tag is already on GitHub.
- `--notes-from-tag` takes the tag's message without its signature (gh's own source, `gitTagInfo`), so the notes are the section the guard checked.
- No file is attached (plan D13).

Then read the release back with `gh release view vX --json tagName,name,isPrerelease,isImmutable,body`: `isImmutable` must be `true`.

## 8. The AUR, from `1.0.0`

**Once, before the first AUR push** (plan Task 15):

1. The owner makes an AUR account and an SSH key for the AUR alone, and adds the key to the account (AUR submission guidelines).
2. Check again on aur.archlinux.org that no package is named `opendeepcool`.
3. Clone the AUR repository into the project's git-ignored `aur/` folder (plan D14):

   ```sh
   git -c init.defaultBranch=master clone ssh://aur@aur.archlinux.org/opendeepcool.git aur
   ```

4. Give `aur/` this repository's identity: `git -C aur config user.name "$(git config user.name)"` and `git -C aur config user.email "$(git config user.email)"`. Its pre-push hook is the guard's AUR check (plan Task 14).

**At each release:**

1. Copy FILES.md's AUR files from `main`:

   ```sh
   for f in PKGBUILD .SRCINFO opendeepcool.install LICENSE keys/pgp/FPR.asc; do
     mkdir -p "aur/$(dirname "$f")" && git show "main:packaging/arch/$f" > "aur/$f"
   done
   ```

2. Commit in `aur/`: `git -C aur add -A && git -C aur commit -m "Update to X"`.
3. With the owner's OK, push it: `git -C aur push origin master`.
4. Run `cargo run -p odc-pkg-test -- --repo . --work target/pkg-work --published vX --aur`. It checks that the AUR repository holds exactly those files, each as `main` has it, and that it builds the release.

## 9. During Phase 13: the tracking file

`docs/prp/reports/phase-13-releases.tracking.md` (plan D7) records:

- the stage's start date and its earliest end, one month later;
- one row for each bug;
- each release's date.

A release's date there is the day its GitHub release was published, and a stage's month starts with its first. The changelog's and the tag's date is the release commit's, which can be earlier: `0.1.0`'s is 2026-12-18, and its GitHub release was published on 2026-12-19 (owner, 2026-12-19).

## A fix to the packaging alone

Sometimes only the PKGBUILD or its files change after a release (a dependency, a checksum), and the program doesn't (review P13-11):

- `pkgrel` goes up by one and `.SRCINFO` is regenerated. The change reaches `main` through the branch and CI, like any commit. From `1.0.0` it goes to the AUR too (section 8, "At each release").
- There is no new tag, no GitHub release and no changelog section, because the program's version is unchanged.
- The next release sets `pkgrel=1` again (step 1).

## A bad release

- Its tag stays. Release the next version with the fix, through every step above.
- In that release's commit, add ` [YANKED]` to the bad version's heading in `CHANGELOG.md`: `## [X] - YYYY-MM-DD [YANKED]` (Keep a Changelog 1.1.0). The guard compares a tag with the changelog at the tag's own commit, so the bad version's tag stays valid.
- Its GitHub release stays. An immutable release's title and notes can still be edited, so with the owner's OK its title can say it is withdrawn: `gh release edit vX --title "OpenDeepCool X (withdrawn: use vY)"`.

## The release key

| | |
|---|---|
| Fingerprint | `0F452D13C45030C56686E52FCBCEF9A55159C831` |
| Kind | ed25519, able only to sign; its one user ID is the repository's commit identity |
| Made | 2026-12-17, by the owner |
| Expires | 2028-12-16 |
| Published | `packaging/arch/keys/pgp/FPR.asc` (and the AUR's copy from `1.0.0`), keyserver.ubuntu.com, and the owner's GitHub account |

The owner keeps three things offline:

- **The secret key:** export it with `gpg --armor --output <offline place>/opendeepcool-release-key.secret.asc --export-secret-keys FPR`. The file stays encrypted with the passphrase.
- **The revocation certificate:** gpg wrote it when it made the key, at `~/.gnupg/openpgp-revocs.d/FPR.rev`.
- **The passphrase:** in a password manager.

### Extending it

Extend the key at least six months before it ends, so by 2028-06-16:

1. Run `gpg --quick-set-expire FPR 2y` (it asks for the passphrase).
2. Publish the extended key everywhere the key is:
   - **This repository:** `gpg --armor --export-options export-minimal --export FPR > packaging/arch/keys/pgp/FPR.asc`, then commit it and take it to `main` through the branch and CI. From `1.0.0`, push it to the AUR too (section 8, "At each release").
   - **The keyserver**, with the owner's OK: `gpg --keyserver hkps://keyserver.ubuntu.com --send-keys FPR`.
   - **The owner's GitHub account:** replace its copy with the extended key (Settings → SSH and GPG keys).
3. Run `gpgconf --reload gpg-agent`.

An expired key only makes makepkg warn. A revoked key stops every build (plan D4).

### If the key is lost or may have been stolen

1. **Revoke it.** Make a copy of the revocation certificate. In the copy, delete the colon gpg put before `-----BEGIN PGP PUBLIC KEY BLOCK-----` to prevent an accidental import. Then run `gpg --import <the copy>` and `gpg --keyserver hkps://keyserver.ubuntu.com --send-keys FPR`, and replace the GitHub account's copy with the revoked key. From then on, makepkg refuses every tag the old key signed.
2. **Make a new key** the way the first was made, and back it up as above:

   ```sh
   gpg --batch --quick-gen-key "$(git config user.name) <$(git config user.email)>" ed25519 sign 2y
   ```

3. **Switch the repository to the new key:**
   - `validpgpkeys` names the new fingerprint;
   - `packaging/arch/keys/pgp/` holds only the new key's file, exported as above;
   - `.SRCINFO` is regenerated;
   - this document shows the new fingerprint.

   Publish the new key on the keyserver and on GitHub.
4. **Release again:** the next version, signed by the new key.

## GitHub's locks (plan D17)

They are set before the first release, with the owner's OK given on 2026-12-16, and they stay on. Turning either one off is the owner's decision.

### Immutable releases

Once a release is published:

- its tag can't be moved, and can't be deleted while the release exists;
- if the release is deleted, the tag can be deleted too, but its name can never be used again;
- its title and notes can still be edited, and so can whether it is a pre-release or the latest.

The lock covers only releases published after it is turned on (GitHub Docs, "Immutable releases" and "Preventing changes to your releases").

- **Turn it on:** `gh api -X PUT repos/{owner}/{repo}/immutable-releases`.
- **Read it back:** `gh api repos/{owner}/{repo}/immutable-releases` must answer `{"enabled":true,"enforced_by_owner":false}`. Only `"enabled":true` means the lock is on. GitHub's REST reference gives 404 for a repository with the lock off, but on 2026-12-18 this repository answered `{"enabled":false,"enforced_by_owner":false}` before the lock was turned on. Turning it on answered `204 No Content`.

gh fills in `{owner}` and `{repo}` from the repository in the current folder.

### Rulesets

There are two rulesets. Both are active, and no one may bypass them, the owner included:

- **`main`:** the branch can't be deleted or force-pushed.
- **`release tags`:** a `v*` tag can't be deleted, moved or force-pushed. Making a new one is still allowed.

To create them:

```sh
gh api -X POST repos/{owner}/{repo}/rulesets --input - <<'EOF'
{"name": "main", "target": "branch", "enforcement": "active",
 "conditions": {"ref_name": {"include": ["refs/heads/main"], "exclude": []}},
 "rules": [{"type": "deletion"}, {"type": "non_fast_forward"}]}
EOF
gh api -X POST repos/{owner}/{repo}/rulesets --input - <<'EOF'
{"name": "release tags", "target": "tag", "enforcement": "active",
 "conditions": {"ref_name": {"include": ["refs/tags/v*"], "exclude": []}},
 "rules": [{"type": "deletion"}, {"type": "non_fast_forward"},
           {"type": "update", "parameters": {"update_allows_fetch_and_merge": false}}]}
EOF
```

To read them back:

- `gh api repos/{owner}/{repo}/rulesets` lists both;
- `gh api repos/{owner}/{repo}/rulesets/<id>`, with an id from that list, shows one ruleset whole: its refs, its rules, its bypass list, which must be empty, and `current_user_can_bypass`, which must be `never`;
- `gh api repos/{owner}/{repo}/rules/branches/main` lists `deletion` and `non_fast_forward`.

The rule names come from GitHub's REST API, "Create a repository ruleset" (read 2026-12-17):

| API name | Rule in GitHub's settings |
|---|---|
| `deletion` | Restrict deletions |
| `update` | Restrict updates |
| `non_fast_forward` | Block force pushes |

Both locks were set on this repository on 2026-12-18 (plan Task 9) and read back the same day:

- the immutability check answered `{"enabled":true,"enforced_by_owner":false}`;
- each ruleset, read by its id, was active with the refs and rules above, an empty bypass list and `"current_user_can_bypass":"never"`;
- `main` carried `deletion` and `non_fast_forward`, and a phase branch carried no rule.

GitHub's answers show the `update` rule as `{"type":"update"}` alone, without the `update_allows_fetch_and_merge: false` it was created with.
