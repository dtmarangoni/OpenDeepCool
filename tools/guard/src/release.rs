//! The rules a release tag keeps before it leaves the PC (Phase 13 plan, Task 5).
//!
//! A pushed `refs/tags/v*` is a release: GitHub's release is made from it and the PKGBUILD's
//! source names it, so the guard checks it against the commit it tags before the push sends
//! anything (plan D1 to D4). A refusal names the rule it breaks; the local tag can be made again.

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::process::Command;

use crate::git::{git, git_text};

/// Where the tagged commit keeps the PKGBUILD, and the release key's public part.
const PKGBUILD: &str = "packaging/arch/PKGBUILD";
const KEYS: &str = "packaging/arch/keys/pgp";

/// What's wrong with the release tag pushed as `name` (`refs/tags/v…`), whose object is `sha`.
/// It must be an annotated tag, signed by the release key the tagged commit's PKGBUILD names,
/// named `v` and the workspace version at that commit, with that version's changelog section as
/// its message, and it must tag a commit on `main`.
pub fn check_release_tag(name: &str, sha: &str) -> Vec<String> {
    release_problems(name, sha).unwrap_or_else(|e| vec![format!("{name}: {e}")])
}

fn release_problems(name: &str, sha: &str) -> Result<Vec<String>, String> {
    if git_text(&["cat-file", "-t", sha])?.trim() != "tag" {
        return Ok(vec![format!(
            "{name} is a lightweight tag: a release tag is annotated and signed (git tag -s)"
        )]);
    }
    let commit = git_text(&["rev-parse", &format!("{sha}^{{commit}}")])?
        .trim()
        .to_owned();
    let show = |path: &str| {
        git_text(&["show", &format!("{commit}:{path}")]).map_err(|e| format!("its {path}: {e}"))
    };
    let version = workspace_version(&show("Cargo.toml")?)
        .ok_or("its Cargo.toml sets no version in [workspace.package]")?;
    let wanted = format!("v{version}");
    let object = git_text(&["cat-file", "tag", sha])?;
    let (header, body) = object.split_once("\n\n").unwrap_or((&object, ""));
    let own_name = header
        .lines()
        .find_map(|l| l.strip_prefix("tag "))
        .unwrap_or_default();
    let mut problems = Vec::new();
    if name.strip_prefix("refs/tags/") != Some(wanted.as_str()) {
        problems.push(format!(
            "{name}: a release tag is named v and the workspace version at its commit: {wanted}"
        ));
    } else if own_name != wanted {
        problems.push(format!(
            "{name}: its tag object is named {own_name}, not {wanted}"
        ));
    }
    let pkgbuild = show(PKGBUILD)?;
    let pkgver = value(&pkgbuild, "pkgver");
    if pkgver != Some(version.as_str()) {
        problems.push(format!(
            "{name}: the PKGBUILD's pkgver at its commit is {}, not the workspace version {version}",
            pkgver.unwrap_or("missing")
        ));
    }
    // The message, without the signature git keeps after it in the tag object.
    let message = body
        .find("-----BEGIN PGP SIGNATURE-----")
        .map_or(body, |at| &body[..at]);
    match changelog_section(&show("CHANGELOG.md")?, &version) {
        Some(section) if section.trim_end() == message.trim_end() => {}
        Some(_) => problems.push(format!(
            "{name}'s message isn't the changelog's section for {version}, as it stands: tag with \
             git tag -s --cleanup=verbatim -F <the section>, since git's default cleanup drops \
             the section's # lines"
        )),
        None => problems.push(format!(
            "{name}: the changelog at its commit has no section ## [{version}] - <date>"
        )),
    }
    if !on_main(&commit)? {
        problems.push(format!(
            "{name} tags a commit that isn't on main: a release is tagged once main has it"
        ));
    }
    problems.extend(release_key_problems(name, sha, &commit, &pkgbuild)?);
    Ok(problems)
}

/// The tag's signature, as `git verify-tag` sees it in a keyring that holds only the key the
/// tagged commit's PKGBUILD names, taken from that commit's own key folder: the developer's
/// keyring, and every key it trusts, play no part. The good signature must be that key's.
fn release_key_problems(
    name: &str,
    sha: &str,
    commit: &str,
    pkgbuild: &str,
) -> Result<Vec<String>, String> {
    let keys = list(pkgbuild, "validpgpkeys");
    let [fingerprint] = keys.as_slice() else {
        return Ok(vec![format!(
            "{name}: the PKGBUILD at its commit names {} keys in validpgpkeys, not one",
            keys.len()
        )]);
    };
    let key = git(&["show", &format!("{commit}:{KEYS}/{fingerprint}.asc")])
        .map_err(|e| format!("the release key's file at its commit: {e}"))?;
    let keyring = Keyring::new()?;
    keyring.import(&key)?;
    let out = Command::new("git")
        .args(["verify-tag", "--raw", sha])
        .env("GNUPGHOME", &keyring.0)
        .output()
        .map_err(|e| format!("git verify-tag: {e}"))?;
    let said = String::from_utf8_lossy(&out.stderr);
    // VALIDSIG's fields: the signing key's fingerprint first, and last, when the signing key is
    // a subkey or not, its primary key's (GnuPG's doc/DETAILS).
    let signer = said
        .lines()
        .find_map(|l| l.strip_prefix("[GNUPG:] VALIDSIG "))
        .map(|rest| {
            let fields: Vec<&str> = rest.split_whitespace().collect();
            fields
                .get(9)
                .or(fields.first())
                .copied()
                .unwrap_or_default()
                .to_owned()
        });
    if out.status.success() && signer.as_deref() == Some(fingerprint.as_str()) {
        return Ok(Vec::new());
    }
    let why = if said.contains("no signature found") {
        "it has no signature".to_owned()
    } else if said.contains("[GNUPG:] NO_PUBKEY ") {
        "another key signed it".to_owned()
    } else if said.contains("[GNUPG:] BADSIG ") {
        "its signature doesn't match it".to_owned()
    } else if let Some(signer) = signer {
        format!(
            "{signer} signed it, and git verify-tag said: {}",
            said.trim()
        )
    } else {
        format!("git verify-tag said: {}", said.trim())
    };
    Ok(vec![format!(
        "{name} isn't signed by the release key its commit's PKGBUILD names, {fingerprint}: {why}"
    )])
}

/// Whether `commit` is on the local `main`.
fn on_main(commit: &str) -> Result<bool, String> {
    let out = Command::new("git")
        .args(["merge-base", "--is-ancestor", commit, "refs/heads/main"])
        .output()
        .map_err(|e| format!("git merge-base: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!(
            "git merge-base --is-ancestor {commit} main: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

/// The version `[workspace.package]` sets in the root `Cargo.toml`.
fn workspace_version(manifest: &str) -> Option<String> {
    let mut inside = false;
    for line in manifest.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            inside = line == "[workspace.package]";
        } else if inside
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "version"
        {
            return value
                .trim()
                .strip_prefix('"')?
                .strip_suffix('"')
                .map(str::to_owned);
        }
    }
    None
}

/// A PKGBUILD variable's value, on its own `name=` line, its quotes removed.
fn value<'a>(pkgbuild: &'a str, name: &str) -> Option<&'a str> {
    pkgbuild
        .lines()
        .find_map(|l| l.strip_prefix(name)?.strip_prefix('='))
        .map(|v| v.trim().trim_matches(|c| c == '\'' || c == '"'))
}

/// A PKGBUILD array's items, on its own `name=(…)` line, their quotes removed.
fn list(pkgbuild: &str, name: &str) -> Vec<String> {
    pkgbuild
        .lines()
        .find_map(|l| l.strip_prefix(name)?.strip_prefix("=(")?.strip_suffix(')'))
        .map(|items| {
            items
                .split_whitespace()
                .map(|item| item.trim_matches(|c| c == '\'' || c == '"').to_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// The changelog's section for `version`: from its heading, `## [version] - <date>`, to the line
/// before the next `## [`.
fn changelog_section(changelog: &str, version: &str) -> Option<String> {
    let heading = format!("## [{version}] - ");
    let mut lines = changelog.lines().skip_while(|l| !l.starts_with(&heading));
    let first = lines.next()?;
    let rest = lines.take_while(|l| !l.starts_with("## ["));
    Some(
        std::iter::once(first)
            .chain(rest)
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// A keyring of gpg's made for one check, in the system's temporary folder under a short name:
/// where `/run/user/<uid>` doesn't exist, gpg-agent puts its sockets in the keyring's folder, and
/// their paths must stay under 107 characters. An empty `common.conf` keeps gpg 2.4 from using
/// keyboxd. Dropping it stops what gpg started for it and removes its socket folder and itself.
struct Keyring(PathBuf);

impl Keyring {
    fn new() -> Result<Keyring, String> {
        let mut n = 0;
        loop {
            let home =
                std::env::temp_dir().join(format!("odc-guard-gpg-{}-{n}", std::process::id()));
            // A folder of its own, made here: one another run left is never used or removed.
            match fs::DirBuilder::new().mode(0o700).create(&home) {
                Ok(()) => {
                    let keyring = Keyring(home);
                    fs::write(keyring.0.join("common.conf"), "")
                        .map_err(|e| format!("{}: {e}", keyring.0.display()))?;
                    return Ok(keyring);
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(format!("{}: {e}", home.display())),
            }
        }
    }

    /// Imports the armoured public key `key`.
    fn import(&self, key: &[u8]) -> Result<(), String> {
        let file = self.0.join("release-key.asc");
        fs::write(&file, key).map_err(|e| format!("{}: {e}", file.display()))?;
        let out = Command::new("gpg")
            .arg("--homedir")
            .arg(&self.0)
            .args(["--batch", "--no-tty", "--quiet", "--import"])
            .arg(&file)
            .output()
            .map_err(|e| format!("gpg: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!(
                "gpg --import of the release key: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }
}

impl Drop for Keyring {
    fn drop(&mut self) {
        for args in [&["--kill", "all"][..], &["--remove-socketdir"][..]] {
            let _ = Command::new("gpgconf")
                .arg("--homedir")
                .arg(&self.0)
                .args(args)
                .output();
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_workspace_version_is_read_from_its_own_section() {
        let manifest = "[workspace]\nmembers = []\n\n[workspace.package] # shared\n\
                        rust-version = \"1.100\"\nversion = \"0.1.0\" # the release\n\n\
                        [workspace.dependencies]\nversion = \"9.9.9\"\n";
        assert_eq!(workspace_version(manifest).as_deref(), Some("0.1.0"));
        assert_eq!(workspace_version("[package]\nversion = \"0.1.0\"\n"), None);
    }

    #[test]
    fn a_section_runs_from_its_heading_to_the_next_one() {
        let changelog = "# Changelog\n\n## [Unreleased]\n\n## [0.2.0] - 2027-01-20\n\n\
                         ### Fixed\n\n- Two.\n\n## [0.1.0] - 2026-12-17\n\n### Added\n\n- One.\n";
        assert_eq!(
            changelog_section(changelog, "0.2.0").as_deref(),
            Some("## [0.2.0] - 2027-01-20\n\n### Fixed\n\n- Two.\n")
        );
        assert_eq!(
            changelog_section(changelog, "0.1.0").as_deref(),
            Some("## [0.1.0] - 2026-12-17\n\n### Added\n\n- One.")
        );
        assert_eq!(changelog_section(changelog, "0.3.0"), None);
    }

    #[test]
    fn the_pkgbuild_s_values_lose_their_quotes() {
        let pkgbuild = "pkgname=x\npkgver=0.1.0\nvalidpgpkeys=('AB12' \"CD34\")\nsource=()\n";
        assert_eq!(value(pkgbuild, "pkgver"), Some("0.1.0"));
        assert_eq!(value(pkgbuild, "pkgrel"), None);
        assert_eq!(list(pkgbuild, "validpgpkeys"), ["AB12", "CD34"]);
        assert!(list(pkgbuild, "source").is_empty());
    }
}
