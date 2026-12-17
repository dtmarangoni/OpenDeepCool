//! The release candidate and what the repository says about the package (Phase 11 plan,
//! Recommendation): the committed HEAD of a tree with no change in it, the PKGBUILD's temporary
//! copy whose source is that commit, the files the AUR repository holds, the package's
//! dependencies, and `FILES.md`'s list of what it installs.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Where the root holds a bare clone of the repository; the candidate's source.
pub const REPO_INSIDE: &str = "/srv/opendeepcool.git";

/// The committed HEAD.
pub struct Commit {
    pub hash: String,
    /// The commit's time, the builds' `SOURCE_DATE_EPOCH`.
    pub time: String,
}

fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .map_err(|e| format!("git can't start: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// HEAD, or an error when the tree has a change or a file git doesn't know: the build would
/// leave it out, so the test wouldn't test what's in the tree.
pub fn head(repo: &Path) -> Result<Commit, String> {
    let status = git(repo, &["status", "--porcelain"])?;
    if !status.is_empty() {
        let first: Vec<&str> = status.lines().take(5).collect();
        return Err(format!(
            "the tree has changes the candidate wouldn't hold; commit them first: {}",
            first.join(", ")
        ));
    }
    Ok(Commit {
        hash: git(repo, &["rev-parse", "HEAD"])?,
        time: git(repo, &["log", "-1", "--format=%ct"])?,
    })
}

/// The PKGBUILD's temporary copy for `commit`: its source the root's clone at that commit instead
/// of the release's signed tag, and its checksum `SKIP` (`pin`). A signed tag doesn't exist before
/// a release; the commit pins the source as firmly.
pub fn pkgbuild(repo: &Path, commit: &Commit) -> Result<String, String> {
    let path = repo.join("packaging/arch/PKGBUILD");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    pin(
        &text,
        &format!(
            "source=(\"$pkgname::git+file://{REPO_INSIDE}#commit={}\")",
            commit.hash
        ),
    )
}

/// `pkgbuild` with its one `source=` line replaced by `source`, and its one `sha256sums=` line by
/// `sha256sums=('SKIP')`. A release commits the checksum of its tag's archive (Phase 13 plan, D3),
/// which a build of another source fails: a temporary copy builds a commit or a throwaway tag.
pub fn pin(pkgbuild: &str, source: &str) -> Result<String, String> {
    for key in ["source=(", "sha256sums=("] {
        let lines: Vec<&str> = pkgbuild.lines().filter(|l| l.starts_with(key)).collect();
        match lines.as_slice() {
            [line] if line.trim_end().ends_with(')') => {}
            [_] => return Err(format!("the PKGBUILD's {key} array spans lines")),
            _ => {
                return Err(format!(
                    "the PKGBUILD has {} {key} lines, not one",
                    lines.len()
                ));
            }
        }
    }
    Ok(pkgbuild
        .lines()
        .map(|line| {
            if line.starts_with("source=(") {
                source.to_owned()
            } else if line.starts_with("sha256sums=(") {
                "sha256sums=('SKIP')".to_owned()
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n")
}

/// The rows of `FILES.md`'s table under `heading`, each row's cells without backticks.
fn table(repo: &Path, heading: &str) -> Result<Vec<Vec<String>>, String> {
    let path = repo.join("packaging/FILES.md");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let section = text
        .split(&format!("## {heading}"))
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .ok_or_else(|| format!("FILES.md has no section {heading:?}"))?;
    Ok(section
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().trim_matches('`').to_owned())
                .collect()
        })
        .collect())
}

/// One file the package installs, as `FILES.md` lists it.
pub struct Installed {
    pub path: String,
    /// `program`, `file` or `folder`.
    pub kind: String,
    /// `root:root`.
    pub owner: String,
    /// `0755`.
    pub mode: String,
}

/// `FILES.md`'s "Installed by the package".
pub fn installed(repo: &Path) -> Result<Vec<Installed>, String> {
    table(repo, "Installed by the package")?
        .into_iter()
        .map(|cells| match &cells[..] {
            [path, kind, owner, mode, _] => Ok(Installed {
                path: path.clone(),
                kind: kind.clone(),
                owner: owner.clone(),
                mode: mode.clone(),
            }),
            _ => Err(format!("FILES.md: a row of {} cells", cells.len())),
        })
        .collect()
}

/// Where `file`, one of `FILES.md`'s PKGBUILD files, lives in the AUR repository: its place below
/// `packaging/arch/`, so the release key stays at `keys/pgp/<fingerprint>.asc`, where
/// `makepkg --source` takes it from.
pub fn aur_path(file: &str) -> Result<&str, String> {
    file.strip_prefix("packaging/arch/")
        .filter(|rest| {
            !rest
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
        })
        .ok_or_else(|| format!("{file}: not a file below packaging/arch/"))
}

/// `FILES.md`'s "The PKGBUILD's own files", which the AUR repository holds.
pub fn aur_files(repo: &Path) -> Result<Vec<String>, String> {
    Ok(table(repo, "The PKGBUILD's own files")?
        .into_iter()
        .filter_map(|cells| cells.first().cloned())
        .collect())
}

/// `.SRCINFO`'s `depends`, `makedepends` and `checkdepends`, which the root gets before its first
/// snapshot, so the comparison sees only OpenDeepCool's own changes (solution review P11-10):
/// `makepkg -si` would install a missing one with the package.
pub fn dependencies(repo: &Path) -> Result<Vec<String>, String> {
    let path = repo.join("packaging/arch/.SRCINFO");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(text
        .lines()
        .filter_map(|line| {
            let (key, value) = line.trim().split_once(" = ")?;
            matches!(key, "depends" | "makedepends" | "checkdepends").then(|| value.to_owned())
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A release's PKGBUILD, its checksum committed (Phase 13 plan, D3).
    const RELEASED: &str = "pkgname=opendeepcool\npkgver=0.1.0\n\
        source=(\"$pkgname::git+$url.git?signed#tag=v$pkgver\")\n\
        validpgpkeys=('0123456789ABCDEF0123456789ABCDEF01234567')\n\
        sha256sums=('9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08')\n\
        build() {\n  true\n}\n";

    #[test]
    fn a_temporary_copy_skips_the_release_s_checksum() {
        let copy = pin(RELEASED, "source=(\"x::git+file:///srv/x#commit=abc\")").expect("pinned");
        assert_eq!(
            copy,
            "pkgname=opendeepcool\npkgver=0.1.0\nsource=(\"x::git+file:///srv/x#commit=abc\")\n\
             validpgpkeys=('0123456789ABCDEF0123456789ABCDEF01234567')\nsha256sums=('SKIP')\n\
             build() {\n  true\n}\n"
        );
    }

    #[test]
    fn the_aur_repository_keeps_each_file_s_place() {
        assert_eq!(aur_path("packaging/arch/PKGBUILD"), Ok("PKGBUILD"));
        assert_eq!(
            aur_path("packaging/arch/keys/pgp/AB12.asc"),
            Ok("keys/pgp/AB12.asc")
        );
        for wrong in [
            "packaging/FILES.md",
            "packaging/arch/",
            "packaging/arch/../FILES.md",
            "packaging/arch/keys//AB12.asc",
            "packaging/arch/./PKGBUILD",
        ] {
            assert!(aur_path(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_pkgbuild_without_one_whole_source_or_checksum_is_refused() {
        let source = "source=(\"x\")";
        let none = RELEASED.replace("sha256sums=", "b2sums=");
        assert!(pin(&none, source).is_err_and(|e| e.contains("0 sha256sums=( lines")));
        let two = format!("{RELEASED}sha256sums=('SKIP')\n");
        assert!(pin(&two, source).is_err_and(|e| e.contains("2 sha256sums=( lines")));
        let spread = RELEASED.replace("sha256sums=('", "sha256sums=(\n  '");
        assert!(pin(&spread, source).is_err_and(|e| e.contains("spans lines")));
        let sourceless = RELEASED.replace("source=", "noextract=");
        assert!(pin(&sourceless, source).is_err_and(|e| e.contains("0 source=( lines")));
    }
}
