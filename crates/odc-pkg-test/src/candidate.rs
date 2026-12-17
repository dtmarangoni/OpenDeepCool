//! The release candidate and what the repository says about the package (Phase 11 plan,
//! Recommendation): the committed HEAD of a tree with no change in it, the PKGBUILD's temporary
//! copy whose source is that commit, the files the AUR repository holds, the package's
//! dependencies, and `FILES.md`'s list of what it installs.

use std::fs;
use std::path::Path;
use std::process::Command;

/// Where the root holds a bare clone of the repository; the candidate's source.
pub const REPO_INSIDE: &str = "/srv/opendeepcool.git";

/// A commit the run builds: the committed HEAD, or a published `main`.
#[derive(Default)]
pub struct Commit {
    pub hash: String,
    /// The commit's time, the builds' `SOURCE_DATE_EPOCH`.
    pub time: String,
}

/// `git -C repo args`, its output trimmed, or an error naming the command and what git said.
pub fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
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

/// `pkgbuild` with each `(key, line)` of `lines` put in place of its one line starting with
/// `key`, such as `source=(`: a one-line array. Refuses a PKGBUILD without exactly one such line
/// for a key, or one whose array spans lines.
pub fn replace(pkgbuild: &str, lines: &[(&str, String)]) -> Result<String, String> {
    for (key, _) in lines {
        let found: Vec<&str> = pkgbuild.lines().filter(|l| l.starts_with(key)).collect();
        match found.as_slice() {
            [line] if line.trim_end().ends_with(')') => {}
            [_] => return Err(format!("the PKGBUILD's {key} array spans lines")),
            _ => {
                return Err(format!(
                    "the PKGBUILD has {} {key} lines, not one",
                    found.len()
                ));
            }
        }
    }
    Ok(pkgbuild
        .lines()
        .map(|line| {
            lines
                .iter()
                .find(|(key, _)| line.starts_with(key))
                .map_or(line, |(_, new)| new.as_str())
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n")
}

/// `pkgbuild` with its one `source=` line replaced by `source`, and its one `sha256sums=` line by
/// `sha256sums=('SKIP')`. A release commits the checksum of its tag's archive (Phase 13 plan, D3),
/// which a build of another source fails: a temporary copy builds a commit or a throwaway tag.
pub fn pin(pkgbuild: &str, source: &str) -> Result<String, String> {
    replace(
        pkgbuild,
        &[
            ("source=(", source.to_owned()),
            ("sha256sums=(", "sha256sums=('SKIP')".to_owned()),
        ],
    )
}

/// The value of `pkgbuild`'s one `name=` line, quotes taken off.
pub fn value(pkgbuild: &str, name: &str) -> Result<String, String> {
    let key = format!("{name}=");
    let found: Vec<&str> = pkgbuild
        .lines()
        .filter_map(|l| l.strip_prefix(key.as_str()))
        .collect();
    match found.as_slice() {
        [value] => Ok(value.trim().trim_matches(['\'', '"']).to_owned()),
        _ => Err(format!(
            "the PKGBUILD has {} {key} lines, not one",
            found.len()
        )),
    }
}

/// The items of `pkgbuild`'s one-line array `name=(…)`, quotes taken off.
fn items(pkgbuild: &str, name: &str) -> Result<Vec<String>, String> {
    let key = format!("{name}=(");
    let found: Vec<&str> = pkgbuild
        .lines()
        .filter_map(|l| l.strip_prefix(key.as_str()))
        .collect();
    let [rest] = found.as_slice() else {
        return Err(format!(
            "the PKGBUILD has {} {key} lines, not one",
            found.len()
        ));
    };
    let inner = rest
        .trim_end()
        .strip_suffix(')')
        .ok_or_else(|| format!("the PKGBUILD's {key} array spans lines"))?;
    Ok(inner
        .split_whitespace()
        .map(|item| item.trim_matches(['\'', '"']).to_owned())
        .collect())
}

/// What a release's PKGBUILD names, as `recipe` reads it.
#[derive(Debug, PartialEq)]
pub struct Recipe {
    /// The release key's full fingerprint.
    pub key: String,
    /// The SHA-256 of the tag's archive, or `None` for `SKIP`.
    pub checksum: Option<String>,
}

/// What `pkgbuild` builds, when it builds release `tag` (`v` and its version): its `pkgver` is
/// the tag's version, its one source the tag with its signature checked (`?signed#tag=v$pkgver`),
/// and it names one release key by its full fingerprint and one checksum, `SKIP` or a SHA-256.
pub fn recipe(pkgbuild: &str, tag: &str) -> Result<Recipe, String> {
    let version = tag
        .strip_prefix('v')
        .ok_or_else(|| format!("{tag}: a release tag starts with v"))?;
    let pkgver = value(pkgbuild, "pkgver")?;
    if pkgver != version {
        return Err(format!("the PKGBUILD builds {pkgver}, not {tag}"));
    }
    match items(pkgbuild, "source")?.as_slice() {
        [source] if source.ends_with("?signed#tag=v$pkgver") => {}
        sources => {
            return Err(format!(
                "the PKGBUILD's source isn't the signed tag alone: {sources:?}"
            ));
        }
    }
    let key = match items(pkgbuild, "validpgpkeys")?.as_slice() {
        [key]
            if key.len() == 40
                && key
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b)) =>
        {
            key.clone()
        }
        keys => {
            return Err(format!(
                "the PKGBUILD names {keys:?}, not one release key by its full fingerprint"
            ));
        }
    };
    let checksum = match items(pkgbuild, "sha256sums")?.as_slice() {
        [sum] if sum == "SKIP" => None,
        [sum]
            if sum.len() == 64
                && sum
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
        {
            Some(sum.clone())
        }
        sums => {
            return Err(format!(
                "the PKGBUILD's checksums are {sums:?}, not SKIP or one SHA-256"
            ));
        }
    };
    Ok(Recipe { key, checksum })
}

/// `recipe` for the PKGBUILD on a published `main`, which must name the tag's checksum: the
/// release's checksum commit puts it there before the tag (Phase 13 plan, D3).
pub fn published(pkgbuild: &str, tag: &str) -> Result<Recipe, String> {
    let recipe = recipe(pkgbuild, tag)?;
    if recipe.checksum.is_none() {
        return Err(format!(
            "the PKGBUILD builds {tag} with the checksum SKIP: the release's checksum commit \
             isn't there"
        ));
    }
    Ok(recipe)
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

/// How `aur`, a clone of the AUR repository, differs from `main`, a clone of GitHub's `main`: it
/// must hold exactly FILES.md's AUR files (`aur_files`) at their places (`aur_path`), each byte
/// for byte as `main` has it (Phase 13 plan, Task 6). Git's own folder is left out. Empty when
/// they agree.
pub fn aur_differences(aur: &Path, main: &Path) -> Result<Vec<String>, String> {
    let mut wanted = std::collections::BTreeMap::new();
    for file in aur_files(main)? {
        wanted.insert(aur_path(&file)?.to_owned(), file);
    }
    let mut differences = Vec::new();
    let mut found = std::collections::BTreeSet::new();
    let mut folders = vec![aur.to_owned()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", folder.display()))?;
            let path = entry.path();
            let name = path
                .strip_prefix(aur)
                .map_err(|e| format!("{}: {e}", path.display()))?
                .to_string_lossy()
                .into_owned();
            if name == ".git" {
                continue;
            }
            let kind = entry
                .file_type()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_symlink() {
                differences.push(format!("{name}: a link, not a file"));
            } else {
                found.insert(name);
            }
        }
    }
    for name in &found {
        let Some(file) = wanted.get(name) else {
            differences.push(format!("{name}: not one of FILES.md's AUR files"));
            continue;
        };
        let theirs = fs::read(aur.join(name)).map_err(|e| format!("{name}: {e}"))?;
        let ours = fs::read(main.join(file)).map_err(|e| format!("{file}: {e}"))?;
        if theirs != ours {
            differences.push(format!("{name}: differs from main's {file}"));
        }
    }
    for name in wanted.keys() {
        if !found.contains(name) {
            differences.push(format!("{name}: missing"));
        }
    }
    Ok(differences)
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

    /// A published `main`'s PKGBUILD for `v0.1.0`, the checksum commit made.
    const MAIN: &str = "pkgname=opendeepcool\npkgver=0.1.0\npkgrel=1\n\
        source=(\"$pkgname::git+$url.git?signed#tag=v$pkgver\")\n\
        validpgpkeys=('0123456789ABCDEF0123456789ABCDEF01234567')\n\
        sha256sums=('9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08')\n";

    #[test]
    fn a_published_main_names_its_tag_key_and_checksum() {
        let recipe = published(MAIN, "v0.1.0").expect("accepted");
        assert_eq!(recipe.key, "0123456789ABCDEF0123456789ABCDEF01234567");
        assert_eq!(
            recipe.checksum.as_deref(),
            Some("9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08")
        );
        // The tag's own PKGBUILD, before the checksum commit: SKIP, which only `recipe` takes.
        let tagged = MAIN.replace(
            "'9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08'",
            "'SKIP'",
        );
        assert_eq!(recipe_of(&tagged).map(|r| r.checksum), Ok(None));
        assert!(published(&tagged, "v0.1.0").is_err_and(|e| e.contains("checksum SKIP")));
    }

    fn recipe_of(pkgbuild: &str) -> Result<Recipe, String> {
        recipe(pkgbuild, "v0.1.0")
    }

    #[test]
    fn a_main_that_doesn_t_build_its_tag_as_released_is_refused() {
        let sum = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
        let key = "0123456789ABCDEF0123456789ABCDEF01234567";
        let cases = [
            (MAIN.to_owned(), "0.1.1", "builds 0.1.0, not v0.1.1"),
            (MAIN.to_owned(), "0.1.0-rc", "builds 0.1.0, not v0.1.0-rc"),
            (MAIN.replace("?signed", ""), "0.1.0", "isn't the signed tag"),
            (
                MAIN.replace("#tag=v$pkgver", "#commit=abc"),
                "0.1.0",
                "isn't the signed tag",
            ),
            (
                MAIN.replace(&format!("'{key}'"), &format!("'{key}' '{key}'")),
                "0.1.0",
                "not one release key",
            ),
            (
                MAIN.replace(key, &key.to_lowercase()),
                "0.1.0",
                "not one release key",
            ),
            (
                MAIN.replace(sum, &sum[1..]),
                "0.1.0",
                "not SKIP or one SHA-256",
            ),
            (
                MAIN.replace("validpgpkeys=(", "#validpgpkeys=("),
                "0.1.0",
                "0 validpgpkeys=( lines",
            ),
            (
                MAIN.replace("pkgver=", "#pkgver="),
                "0.1.0",
                "0 pkgver= lines",
            ),
        ];
        for (pkgbuild, version, why) in cases {
            let tag = format!("v{version}");
            let refused = published(&pkgbuild, &tag);
            assert!(
                refused.as_ref().is_err_and(|e| e.contains(why)),
                "{tag}, {why}: {refused:?}"
            );
        }
        assert!(published(MAIN, "0.1.0").is_err_and(|e| e.contains("starts with v")));
    }

    /// A folder of its own under the temporary folder, removed when dropped.
    struct Scratch(std::path::PathBuf);

    impl Scratch {
        fn new() -> Scratch {
            use std::sync::atomic::{AtomicUsize, Ordering};
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            loop {
                let n = NEXT.fetch_add(1, Ordering::Relaxed);
                let dir =
                    std::env::temp_dir().join(format!("odc-pkg-test-{}-{n}", std::process::id()));
                // Made here: a folder another run left is never used or removed.
                match fs::create_dir(&dir) {
                    Ok(()) => return Scratch(dir),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{}: {e}", dir.display()),
                }
            }
        }

        fn put(&self, name: &str, content: &str) {
            let path = self.0.join(name);
            fs::create_dir_all(path.parent().expect("a folder")).expect("its folder");
            fs::write(&path, content).expect("the file");
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A `main` whose FILES.md lists a PKGBUILD and a key, and an AUR clone holding both.
    fn trees() -> (Scratch, Scratch) {
        let main = Scratch::new();
        main.put(
            "packaging/FILES.md",
            "## The PKGBUILD's own files\n\n| File | What |\n|---|---|\n\
             | `packaging/arch/PKGBUILD` | The build |\n\
             | `packaging/arch/keys/pgp/AB12.asc` | The key |\n\n## Next\n",
        );
        main.put("packaging/arch/PKGBUILD", "pkgname=opendeepcool\n");
        main.put("packaging/arch/keys/pgp/AB12.asc", "the key\n");
        main.put("packaging/arch/opendeepcool.install", "not an AUR file\n");
        let aur = Scratch::new();
        aur.put("PKGBUILD", "pkgname=opendeepcool\n");
        aur.put("keys/pgp/AB12.asc", "the key\n");
        aur.put(".git/config", "git's own\n");
        (main, aur)
    }

    #[test]
    fn the_aur_repository_holds_exactly_files_md_s_list_as_main_has_it() {
        let (main, aur) = trees();
        assert_eq!(aur_differences(&aur.0, &main.0), Ok(Vec::new()));
        aur.put("notes.txt", "one file extra\n");
        assert_eq!(
            aur_differences(&aur.0, &main.0),
            Ok(vec![
                "notes.txt: not one of FILES.md's AUR files".to_owned()
            ])
        );

        let (main, aur) = trees();
        fs::remove_file(aur.0.join("keys/pgp/AB12.asc")).expect("removed");
        assert_eq!(
            aur_differences(&aur.0, &main.0),
            Ok(vec!["keys/pgp/AB12.asc: missing".to_owned()])
        );

        let (main, aur) = trees();
        aur.put("PKGBUILD", "pkgname=opendeepcool\npkgrel=2\n");
        assert_eq!(
            aur_differences(&aur.0, &main.0),
            Ok(vec![
                "PKGBUILD: differs from main's packaging/arch/PKGBUILD".to_owned()
            ])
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
