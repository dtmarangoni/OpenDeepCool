//! The package test's steps, in order (Phase 11 plan, Task 5; a published release's, Phase 13
//! plan, Task 6). A step that later ones need stops the run when it fails; the root is removed
//! however the run ends, unless `--keep`.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use crate::candidate::{self, Commit, REPO_INSIDE};
use crate::namcap::namcap_findings;
use crate::root::{self, BUILDER, BUILDER_HOME, Ran, Root};
use crate::snapshot::{self, Allowed, Difference, Snapshot};

/// The build user clones through `file://` URLs, as makepkg does and as a user clones the AUR's
/// over a URL: a plain path is opened as a local repository, which git refuses when another
/// account owns it ("dubious ownership").
///
/// The build user's home holds the builds, so the comparisons inside a run leave it out; the
/// last one, after the build user is gone, doesn't.
const SKIP: &[&str] = &[BUILDER_HOME];
const AUR_DIR: &str = "/home/builder/aur/opendeepcool";
/// The GitHub way's clone of the repository, and its folder that holds the PKGBUILD.
const GITHUB_CLONE: &str = "/home/builder/github/OpenDeepCool";
const GITHUB_DIR: &str = "/home/builder/github/OpenDeepCool/packaging/arch";
const STAGE: &str = "/srv/stage";
/// The candidate run's stand-in for GitHub (Phase 13 plan, Task 6): a bare repository whose
/// `main` is the candidate with a release's checksum commit on top, and whose release tag a
/// throwaway key signed. The GitHub way builds from it as a user builds a published release.
const ORIGIN: &str = "/srv/origin.git";
/// Where the stand-in's throwaway key and its commits are made; both go once it's made.
const SIGNER: &str = "/srv/signer";
const RELEASE: &str = "/srv/release";
/// The AUR's repository, which `--aur` builds from.
const AUR_URL: &str = "https://aur.archlinux.org/opendeepcool.git";
const ID: &str = "io.github.dtmarangoni.OpenDeepCool";
const BOOT: &str = "/usr/lib/opendeepcool/opendeepcool-boot";
/// The switch's two links (`opendeepcool-boot on`, FILES.md).
const SWITCH_LINKS: [(&str, &str); 2] = [
    (
        "/etc/systemd/system/multi-user.target.wants/opendeepcool.service",
        "/usr/lib/systemd/system/opendeepcool.service",
    ),
    (
        "/etc/systemd/user/default.target.wants/opendeepcool-audio.service",
        "/usr/lib/systemd/user/opendeepcool-audio.service",
    ),
];

/// One line a check, flushed at once, for `odc-e2e` to read as it goes.
#[derive(Default)]
struct Report {
    failed: bool,
}

impl Report {
    fn check(&mut self, name: &str, step: impl FnOnce() -> Result<String, String>) -> bool {
        let started = Instant::now();
        let result = step();
        let secs = started.elapsed().as_secs_f64();
        let one_line = |text: &str| {
            text.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect::<Vec<_>>()
                .join(" | ")
        };
        let mut out = std::io::stdout().lock();
        let ok = match &result {
            Ok(note) => {
                let _ = writeln!(out, "ok {name} {secs:.1} {}", one_line(note));
                true
            }
            Err(why) => {
                self.failed = true;
                let _ = writeln!(out, "FAILED {name} {secs:.1} {}", one_line(why));
                false
            }
        };
        let _ = out.flush();
        ok
    }
}

/// What a run builds.
#[derive(Clone, Debug, PartialEq)]
pub enum Build {
    /// The committed HEAD of `--repo`, the release candidate (Phase 11 plan, Task 5).
    Candidate,
    /// A release as published (`--published`; Phase 13 plan, Task 6).
    Published(Published),
}

/// A published release, and how to build it.
#[derive(Clone, Debug, PartialEq)]
pub struct Published {
    /// Its tag, such as `v0.1.0`.
    pub tag: String,
    /// An earlier release, built from its own tag and installed first, which the published one
    /// then upgrades (`--previous`).
    pub previous: Option<String>,
    /// From the AUR's repository instead of GitHub's (`--aur`).
    pub aur: bool,
}

/// Where the build user gets a release from, as a user does: the repository it clones, its
/// clone, and the clone's folder that holds the PKGBUILD and `keys/pgp/`.
struct Way {
    url: String,
    clone: &'static str,
    pkgdir: &'static str,
}

/// The release a way builds, as the checks before the build read it (`release_checks`).
#[derive(Default)]
struct Release {
    /// Its tag, `v0.1.0`.
    tag: String,
    /// The release key its PKGBUILD names.
    key: String,
    /// The commit the build user's clone must have checked out to build it: `main`'s, or the AUR
    /// repository's.
    main: String,
    /// With `--previous`, the key the earlier release's own PKGBUILD names.
    previous_key: String,
}

/// The run: whether every check passed.
pub fn run(repo: &Path, work: &Path, keep: bool, export: Option<&Path>, build: &Build) -> bool {
    let mut report = Report::default();
    let mut commit = Commit::default();
    // A published release is checked once the leftovers are gone: its clone goes under `work`.
    if *build == Build::Candidate
        && !report.check("candidate", || {
            let head = candidate::head(repo)?;
            let note = format!("HEAD {}", &head.hash[..12]);
            commit = head;
            Ok(note)
        })
    {
        return false;
    }
    let root = match Root::new(&work.join("root")) {
        Ok(root) => root,
        Err(e) => {
            report.check("root", || Err(e));
            return false;
        }
    };
    // A killed run's root goes first; its files belong to the namespace's IDs.
    if !report.check("leftovers", || {
        root.remove(work)
            .map(|()| "the work folder is empty".to_owned())
    }) {
        return false;
    }
    if !report.check("container", || {
        root::usable()
            .map(|()| "pacstrap, arch-chroot and a user namespace with subordinate IDs".into())
    }) {
        return false;
    }
    let counters = power_counters();
    let mut test = Test {
        repo: repo.to_owned(),
        work: work.to_owned(),
        root,
        commit,
        pristine: Snapshot::new(),
        baseline: Snapshot::new(),
        packages: Vec::new(),
        aur_packages: Vec::new(),
        export: export.map(Path::to_owned),
        build: build.clone(),
        way: Way {
            url: format!("file://{ORIGIN}"),
            clone: GITHUB_CLONE,
            pkgdir: GITHUB_DIR,
        },
        release: Release::default(),
    };
    test.steps(&mut report);
    report.check("power_counters", || {
        let now = power_counters();
        if now == counters {
            Ok(format!(
                "the host's {} package energy counters are as they were",
                now.len()
            ))
        } else {
            Err(format!("before {counters:?}, after {now:?}"))
        }
    });
    if !keep {
        report.check("cleanup", || {
            test.root
                .remove(&test.work)
                .map(|()| "the root and its builds are removed".to_owned())
        });
    }
    !report.failed
}

struct Test {
    repo: PathBuf,
    work: PathBuf,
    root: Root,
    commit: Commit,
    /// Before the build user and the sources: the last comparison's.
    pristine: Snapshot,
    /// After them, the build user's home left out: every uninstall's.
    baseline: Snapshot,
    /// The GitHub way's packages, release 1, as paths inside the root.
    packages: Vec<String>,
    /// The AUR way's first build, for the comparison with the GitHub way's.
    aur_packages: Vec<String>,
    /// Where the built packages are copied to, when asked (`--export`).
    export: Option<PathBuf>,
    /// What the run builds.
    build: Build,
    /// Where the GitHub way's release, or the published one, comes from.
    way: Way,
    /// The release the way builds.
    release: Release,
}

/// The account files shadow-utils backs up as `<file>-` when an account changes.
const ACCOUNT_FILES: [&str; 6] = ["passwd", "group", "shadow", "gshadow", "subuid", "subgid"];

/// What every comparison accepts:
/// - pacman's log and package cache;
/// - `ldconfig`'s auxiliary cache, which pacman's `ldconfig` rewrites after every transaction:
///   each entry is a file's inode, change time, size and device (glibc, `elf/cache.c`, read
///   2026-11-11), so a reinstalled file changes it;
/// - the backups shadow-utils writes when an account changes, as long as each then holds what
///   its file held before, at the snapshot or just before the change (`Test::held`).
fn allowed() -> Allowed {
    Allowed {
        anything: vec![
            "/var/log/pacman.log".into(),
            "/var/cache/pacman/pkg".into(),
            "/var/cache/ldconfig/aux-cache".into(),
        ],
        backups: ACCOUNT_FILES
            .iter()
            .map(|f| (format!("/etc/{f}-"), format!("/etc/{f}")))
            .collect(),
        starts: Vec::new(),
        held: Vec::new(),
    }
}

/// What a case made that must go however the case ends: folders it created and files it put; and
/// what the comparison accepts after its uninstall.
#[derive(Default)]
struct Made {
    dirs: Vec<String>,
    files: Vec<String>,
    allowed: Option<Allowed>,
}

fn equal(before: &Snapshot, after: &Snapshot, allowed: &Allowed) -> Result<(), String> {
    let differences = snapshot::compare(before, after, allowed);
    if differences.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} differences: {}",
            differences.len(),
            snapshot::lines(&differences, 40)
        ))
    }
}

/// Each package zone's `energy_uj` on the host, with its owner and mode: the uninstall in the
/// root must never reach them (`post_remove` skips them in a chroot).
fn power_counters() -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir("/sys/class/powercap")
        .into_iter()
        .flatten()
        .flatten()
    {
        let zone = entry.path();
        let name = fs::read_to_string(zone.join("name")).unwrap_or_default();
        if !name.starts_with("package-") {
            continue;
        }
        let counter = zone.join("energy_uj");
        if let Ok(meta) = fs::metadata(&counter) {
            found.push(format!(
                "{} {}:{} {:o}",
                counter.display(),
                meta.uid(),
                meta.gid(),
                meta.mode() & 0o7777
            ));
        }
    }
    found.sort();
    found
}

impl Test {
    fn steps(&mut self, report: &mut Report) {
        match self.build.clone() {
            Build::Candidate => self.candidate_steps(report),
            Build::Published(published) => self.published_steps(report, &published),
        }
    }

    fn candidate_steps(&mut self, report: &mut Report) {
        if !report.check("root", || self.build_root()) {
            return;
        }
        if !report.check("setup", || self.setup()) {
            return;
        }
        if !self.aur_way(report) {
            return;
        }
        if !self.github_way(report) {
            return;
        }
        report.check("upgrade", || self.upgrade());
        if let Some(dir) = &self.export {
            report.check("export", || self.export_packages(dir));
        }
        report.check("signed_tags", || self.signed_tags());
        report.check("teardown", || self.teardown());
    }

    /// A published release (`--published`; Phase 13 plan, Task 6): checked before anything is
    /// built (`published`), then built from GitHub, or the AUR, as a user builds it, maybe as an
    /// upgrade from an earlier one (`previous_way`), and installed and uninstalled with the
    /// candidate's checks.
    fn published_steps(&mut self, report: &mut Report, published: &Published) {
        if !report.check("published", || self.published(published)) {
            return;
        }
        if !report.check("root", || self.build_root()) {
            return;
        }
        if !report.check("setup", || {
            self.builder_user()?;
            self.baseline = self.snapshot()?;
            Ok(format!(
                "the build user; {} from {}",
                self.release.tag, self.way.url
            ))
        }) {
            return;
        }
        let mut output = String::new();
        let built = match &published.previous {
            None => report.check("published_build", || {
                let (said, note) = self.release_build("HEAD", true)?;
                output = said;
                Ok(note)
            }),
            Some(previous) => self.previous_way(report, previous, &mut output),
        };
        if !built {
            return;
        }
        report.check("namcap", || self.namcap(&self.packages));
        self.after_install(report, "published", &output);
        report.check("switch", || self.switch());
        report.check("published_uninstall", || self.uninstall_with_changes());
        if let Some(dir) = &self.export {
            report.check("export", || self.export_packages(dir));
        }
        report.check("teardown", || self.teardown());
    }

    /// Before anything is built (`--published`): a clone of GitHub's repository, the one the
    /// PKGBUILD's `url` names, under the work folder, with `main` and the tags; the release's
    /// checks on it (`release_checks`), and the earlier release's with `--previous`; and with
    /// `--aur`, the AUR's repository, which must hold exactly FILES.md's AUR files, each as `main`
    /// has it. The later checks read FILES.md and `.SRCINFO` from that clone, and the build user
    /// must build the commit checked here.
    fn published(&mut self, published: &Published) -> Result<String, String> {
        let ours = self.repo.join("packaging/arch/PKGBUILD");
        let text = fs::read_to_string(&ours).map_err(|e| format!("{}: {e}", ours.display()))?;
        let url = format!("{}.git", candidate::value(&text, "url")?);
        let github = self.work.join("published/github");
        clone_on_host(&url, &github, Some("main"))?;
        let tag = published.tag.clone();
        let key = release_checks(&github, &tag, true).map_err(|e| format!("{url}: {e}"))?;
        let main = candidate::git(&github, &["rev-parse", "refs/heads/main"])?;
        self.commit = Commit {
            hash: main.clone(),
            time: candidate::git(&github, &["log", "-1", "--format=%ct", "refs/heads/main"])?,
        };
        let mut notes = vec![format!(
            "{url}: {tag} signed and on main {}, whose PKGBUILD builds it with its checksum",
            &main[..12]
        )];
        let mut previous_key = String::new();
        if let Some(previous) = &published.previous {
            previous_key =
                release_checks(&github, previous, false).map_err(|e| format!("{url}: {e}"))?;
            notes.push(format!("{previous} signed and on main"));
        }
        self.release = Release {
            tag,
            key,
            main,
            previous_key,
        };
        self.way = Way {
            url,
            clone: GITHUB_CLONE,
            pkgdir: GITHUB_DIR,
        };
        if published.aur {
            let aur = self.work.join("published/aur");
            clone_on_host(AUR_URL, &aur, None)?;
            let differences = candidate::aur_differences(&aur, &github)?;
            if !differences.is_empty() {
                return Err(format!("{AUR_URL}: {}", differences.join("; ")));
            }
            self.release.main = candidate::git(&aur, &["rev-parse", "HEAD"])?;
            self.way = Way {
                url: AUR_URL.into(),
                clone: AUR_DIR,
                pkgdir: AUR_DIR,
            };
            notes.push(format!(
                "{AUR_URL} holds exactly FILES.md's AUR files, each as main has it"
            ));
        }
        self.repo = github;
        Ok(notes.join("; "))
    }

    /// `--previous`: the earlier release built from its own tag, then the published one, and the
    /// upgrade from one to the other, with the candidate's upgrade checks and the package's own
    /// files free to change (`upgrade_checks`); then the published one installed again for the
    /// install checks.
    fn previous_way(&mut self, report: &mut Report, previous: &str, output: &mut String) -> bool {
        let mut first = Vec::new();
        if !report.check("previous_build", || {
            let commit = candidate::git(
                &self.repo,
                &["rev-parse", &format!("refs/tags/{previous}^{{commit}}")],
            )?;
            self.checkout(previous, &commit)?;
            let key = self.release.previous_key.clone();
            let (_, names) = self.make(&key, false, previous.trim_start_matches('v'))?;
            first = names
                .iter()
                .map(|n| format!("{}/{n}", self.way.pkgdir))
                .collect();
            Ok(format!(
                "{previous} from its own tag and PKGBUILD, its signature verified: {}",
                names.join(", ")
            ))
        }) {
            return false;
        }
        if !report.check("published_build", || {
            self.release_build("main", false).map(|(_, note)| note)
        }) {
            return false;
        }
        if !report.check("upgrade", || {
            let mut made = Made::default();
            let result = self.upgrade_checks(&mut made, &first, &self.packages, true);
            self.settle(result, made)
        }) {
            return false;
        }
        report.check("published_install", || {
            let mut argv = vec!["pacman".to_owned(), "-U".into(), "--noconfirm".into()];
            argv.extend(self.packages.iter().cloned());
            let ran = self.root.root(&argv, &[]).check("pacman -U")?;
            *output = ran.said();
            Ok(format!("pacman -U {}", self.release.tag))
        })
    }

    /// The build user's clone of the way's repository, made the first time, with `rev` checked
    /// out (`HEAD` as cloned, `main`, or an earlier release's tag), which must be `commit`: the
    /// one the checks before the build read.
    fn checkout(&self, rev: &str, commit: &str) -> Result<(), String> {
        let way = &self.way;
        if !self.builder(BUILDER_HOME, &["test", "-d", way.clone]).ok {
            self.builder(
                BUILDER_HOME,
                &["git", "clone", "-q", way.url.as_str(), way.clone],
            )
            .check("git clone")?;
        }
        self.builder(way.clone, &["git", "checkout", "-q", rev])
            .check(&format!("git checkout {rev}"))?;
        let head = self
            .builder(way.clone, &["git", "rev-parse", "HEAD"])
            .check("git rev-parse")?;
        let head = head.stdout.trim();
        if head != commit {
            return Err(format!(
                "{rev} is {head} in the build user's clone, not {commit}, which the checks read"
            ));
        }
        Ok(())
    }

    /// What the clone holds built as a user builds it, after `checkout`: the release key `key`
    /// imported from beside the PKGBUILD, as the README tells users, then `makepkg -si` (`-s`
    /// unless `install`), which checks the tag's signature and the checksum the PKGBUILD names.
    /// makepkg's output, and the one package it built, which must be release `version`.
    fn make(
        &self,
        key: &str,
        install: bool,
        version: &str,
    ) -> Result<(String, Vec<String>), String> {
        let dir = self.way.pkgdir;
        self.builder(dir, &["gpg", "--import", &format!("keys/pgp/{key}.asc")])
            .check("gpg --import")?;
        let before = self.listed(dir)?;
        let flags = if install { "-si" } else { "-s" };
        let ran = self
            .builder(dir, &["makepkg", flags, "--noconfirm"])
            .check(&format!("makepkg {flags}"))?;
        let names: Vec<String> = self
            .listed(dir)?
            .into_iter()
            .filter(|name| !before.contains(name))
            .collect();
        the_one_package(&names).map_err(|e| format!("{dir}: {e}"))?;
        if !names[0].starts_with(&format!("opendeepcool-{version}-")) {
            return Err(format!("{dir}: {} isn't release {version}", names[0]));
        }
        Ok((ran.said(), names))
    }

    /// The release the way names built as a user builds it, from the build user's clone at `rev`
    /// (`checkout`), and installed with `install` (`make`); its package becomes the run's
    /// (`packages`). makepkg's output, and a note of what was done.
    fn release_build(&mut self, rev: &str, install: bool) -> Result<(String, String), String> {
        let commit = self.release.main.clone();
        self.checkout(rev, &commit)?;
        let key = self.release.key.clone();
        let version = self.release.tag.trim_start_matches('v').to_owned();
        let (said, names) = self.make(&key, install, &version)?;
        self.packages = names
            .iter()
            .map(|n| format!("{}/{n}", self.way.pkgdir))
            .collect();
        Ok((
            said,
            format!(
                "git clone of {} at {}, the release key imported from it, makepkg {} with \
                 check(), which verified {}'s signature and checksum: {}",
                self.way.url,
                &commit[..12],
                if install { "-si" } else { "-s" },
                self.release.tag,
                names.join(", ")
            ),
        ))
    }

    /// Copies the GitHub way's packages, release 1 and the upgrade's release 2, or the published
    /// releases', out of the root into `dir` (Phase 11 plan, Task 7; Phase 13 plan, Task 6): the
    /// exact packages this run validated, built with
    /// Arch's own toolchain under a neutral path, for the owner's PC. The build user's folders
    /// can't be read from outside the user namespace, so root inside copies each one to the
    /// stage folder, it's read from there, and the copy is removed again.
    fn export_packages(&self, dir: &Path) -> Result<String, String> {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let mut done = Vec::new();
        let built_in = self.way.pkgdir;
        for name in self.built(built_in)? {
            let from = format!("{built_in}/{name}");
            let to = format!("{STAGE}/{name}");
            self.root
                .root(&["install", "-m", "0644", from.as_str(), to.as_str()], &[])
                .check("copying a package out of the root")?;
            let target = dir.join(&name);
            let staged = self.root.path(&to);
            fs::copy(&staged, &target).map_err(|e| format!("{}: {e}", target.display()))?;
            // The later cases compare the root with its baseline: the copy must not stay in it.
            fs::remove_file(&staged).map_err(|e| format!("{}: {e}", staged.display()))?;
            let sha = snapshot::sha256(&target).map_err(|e| format!("{}: {e}", name))?;
            done.push(format!("{name} (sha256 {sha})"));
        }
        Ok(format!("{}: {}", dir.display(), done.join(", ")))
    }

    fn builder<S: AsRef<std::ffi::OsStr>>(&self, dir: &str, argv: &[S]) -> Ran {
        self.root
            .builder(dir, argv, &[("SOURCE_DATE_EPOCH", &self.commit.time)])
    }

    fn snapshot(&self) -> Result<Snapshot, String> {
        self.root.snapshot(SKIP)
    }

    /// Writes `content` at `inside`, creating its missing folders, each recorded in `dirs`.
    fn put(&self, inside: &str, content: &[u8], dirs: &mut Vec<String>) -> Result<(), String> {
        self.folders(inside, dirs)?;
        let path = self.root.path(inside);
        fs::write(&path, content).map_err(|e| format!("{}: {e}", path.display()))?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644))
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    fn link(&self, inside: &str, target: &str, dirs: &mut Vec<String>) -> Result<(), String> {
        self.folders(inside, dirs)?;
        let path = self.root.path(inside);
        symlink(target, &path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn folders(&self, inside: &str, dirs: &mut Vec<String>) -> Result<(), String> {
        let mut missing = Vec::new();
        let mut parent = Path::new(inside).parent();
        while let Some(dir) = parent {
            if self.root.path(&dir.to_string_lossy()).exists() {
                break;
            }
            missing.push(dir.to_string_lossy().into_owned());
            parent = dir.parent();
        }
        for dir in missing.iter().rev() {
            let path = self.root.path(dir);
            fs::create_dir(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("{}: {e}", path.display()))?;
            dirs.push(dir.clone());
        }
        Ok(())
    }

    /// Removes the folders `dirs` lists, last first, that are still there: each must be empty,
    /// so what the uninstall should have removed from it is gone.
    fn unfold(&self, dirs: &[String]) -> Result<(), String> {
        for dir in dirs.iter().rev() {
            let path = self.root.path(dir);
            if fs::symlink_metadata(&path).is_ok() {
                fs::remove_dir(&path).map_err(|e| format!("{dir} isn't empty: {e}"))?;
            }
        }
        Ok(())
    }

    fn copy(&self, from: &str, to: &str, dirs: &mut Vec<String>) -> Result<(), String> {
        let path = self.root.path(from);
        let content = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        self.put(to, &content, dirs)
    }

    /// The root: what a build needs, the package's dependencies, and namcap, which checks the
    /// built package inside the root, as Arch's clean-chroot builds run it (`namcap()`).
    fn build_root(&mut self) -> Result<String, String> {
        let tools = ["base", "base-devel", "git", "namcap"];
        let mut packages: Vec<String> = tools.map(String::from).to_vec();
        packages.extend(candidate::dependencies(&self.repo)?);
        let ran = self.root.build(&packages)?;
        let installed = ran
            .stdout
            .lines()
            .filter(|l| l.starts_with("installing "))
            .count();
        // The packages the host's cache lacked, which pacman downloaded into this run's.
        let downloaded = fs::read_dir(self.root.cache())
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|entry| {
                        let name = entry.file_name();
                        let name = name.to_string_lossy();
                        name.contains(".pkg.tar.") && !name.ends_with(".sig")
                    })
                    .count()
            })
            .unwrap_or(0);
        self.pristine = self.root.snapshot(&[])?;
        Ok(format!(
            "pacstrap -N: {} and {} dependencies of the package; {installed} packages, \
             {downloaded} downloaded into this run's cache, {} paths",
            tools.join(", "),
            packages.len() - tools.len(),
            self.pristine.len()
        ))
    }

    /// The build user, allowed `sudo pacman` only, as makepkg -si needs, and the stage folder.
    fn builder_user(&self) -> Result<(), String> {
        self.root
            .root(&["useradd", "-m", BUILDER], &[])
            .check("useradd")?;
        let mut none = Vec::new();
        let sudoers = format!(
            "{BUILDER} ALL=(root) NOPASSWD: /usr/bin/pacman\n\
             Defaults:{BUILDER} env_keep += \"SYSTEMD_IN_CHROOT\"\n"
        );
        self.put("/etc/sudoers.d/builder", sudoers.as_bytes(), &mut none)?;
        fs::set_permissions(
            self.root.path("/etc/sudoers.d/builder"),
            fs::Permissions::from_mode(0o440),
        )
        .map_err(|e| format!("the sudoers file: {e}"))?;
        fs::create_dir_all(self.root.path(STAGE)).map_err(|e| format!("{STAGE}: {e}"))
    }

    /// The build user; the repository's bare clone; the AUR repository with exactly the AUR's
    /// files, its PKGBUILD the candidate's copy; and the stand-in for GitHub (`stand_in`).
    fn setup(&mut self) -> Result<String, String> {
        self.builder_user()?;
        let host_git = |args: &[&std::ffi::OsStr]| -> Result<(), String> {
            let out = std::process::Command::new("git")
                .args(args)
                .output()
                .map_err(|e| format!("git: {e}"))?;
            if out.status.success() {
                Ok(())
            } else {
                Err(format!(
                    "git {args:?}: {}",
                    String::from_utf8_lossy(&out.stderr)
                ))
            }
        };
        let os = std::ffi::OsStr::new;
        host_git(&[
            os("clone"),
            os("--quiet"),
            os("--bare"),
            os("--no-local"),
            self.repo.as_os_str(),
            self.root.path(REPO_INSIDE).as_os_str(),
        ])?;
        let pkgbuild = candidate::pkgbuild(&self.repo, &self.commit)?;
        // The AUR repository: the files FILES.md names, the PKGBUILD as the candidate's copy and
        // .SRCINFO written from it.
        let aur = self.work.join("aur");
        fs::create_dir_all(&aur).map_err(|e| format!("{}: {e}", aur.display()))?;
        let mut names = Vec::new();
        for file in candidate::aur_files(&self.repo)? {
            let name = candidate::aur_path(&file)?.to_owned();
            let content = match name.as_str() {
                "PKGBUILD" => pkgbuild.clone().into_bytes(),
                ".SRCINFO" => Vec::new(),
                _ => fs::read(self.repo.join(&file)).map_err(|e| format!("{file}: {e}"))?,
            };
            let path = aur.join(&name);
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
            }
            fs::write(&path, content).map_err(|e| format!("{name}: {e}"))?;
            names.push(name);
        }
        let srcinfo = std::process::Command::new("makepkg")
            .arg("--printsrcinfo")
            .current_dir(&aur)
            .output()
            .map_err(|e| format!("makepkg: {e}"))?;
        if !srcinfo.status.success() {
            return Err(format!(
                "makepkg --printsrcinfo: {}",
                String::from_utf8_lossy(&srcinfo.stderr)
            ));
        }
        fs::write(aur.join(".SRCINFO"), &srcinfo.stdout).map_err(|e| format!(".SRCINFO: {e}"))?;
        let in_aur = |args: &[&str]| -> Result<(), String> {
            let mut full = vec![os("-C"), aur.as_os_str()];
            full.extend(args.iter().map(|a| os(a)));
            host_git(&full)
        };
        in_aur(&["init", "--quiet"])?;
        in_aur(&["add", "--all"])?;
        in_aur(&[
            "-c",
            "user.name=odc-pkg-test",
            "-c",
            "user.email=odc-pkg-test@invalid",
            "commit",
            "--quiet",
            "--message",
            "The release candidate",
        ])?;
        host_git(&[
            os("clone"),
            os("--quiet"),
            os("--bare"),
            aur.as_os_str(),
            self.root.path("/srv/aur.git").as_os_str(),
        ])?;
        let stand_in = self.stand_in()?;
        self.baseline = self.snapshot()?;
        names.sort();
        Ok(format!(
            "the build user, the repository at {}, the AUR repository with {}; {stand_in}",
            &self.commit.hash[..12],
            names.join(", ")
        ))
    }

    /// The candidate run's stand-in for GitHub (`ORIGIN`), made the way a release is (Phase 13
    /// plan, Task 9 and D3): the candidate tagged `v` and its version, the tag signed by a
    /// throwaway release key, and a checksum commit on top, whose PKGBUILD builds that tag from
    /// the stand-in, names the throwaway key, holds its public part beside it, and names the
    /// checksum of the candidate's archive, by makepkg's own command. It must pass the checks a
    /// published release passes (`release_checks`). The key goes again with the working copy:
    /// nothing is signed after this.
    fn stand_in(&mut self) -> Result<String, String> {
        let signer = self.root.path(SIGNER);
        fs::create_dir(&signer).map_err(|e| format!("{SIGNER}: {e}"))?;
        fs::set_permissions(&signer, fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("{SIGNER}: {e}"))?;
        // root's own home stays as pacstrap left it: gpg and git keep their files in SIGNER.
        let env = [("HOME", SIGNER), ("GNUPGHOME", SIGNER)];
        let run = |what: &str, argv: &[&str]| self.root.root(argv, &env).check(what);
        run(
            "gpg --quick-gen-key",
            &[
                "gpg",
                "--batch",
                "--pinentry-mode",
                "loopback",
                "--passphrase",
                "",
                "--quick-gen-key",
                "odc-pkg-test release <release@odc-pkg-test.invalid>",
                "ed25519",
                "sign",
                "never",
            ],
        )?;
        let listed = run(
            "gpg --list-secret-keys",
            &["gpg", "--batch", "--with-colons", "--list-secret-keys"],
        )?;
        let key = fingerprint(&listed.stdout)?;
        let public = run(
            "gpg --export",
            &[
                "gpg",
                "--batch",
                "--armor",
                "--export",
                "--export-options",
                "export-minimal",
                &key,
            ],
        )?
        .stdout;
        let git = |what: &str, args: &[&str]| {
            let mut argv = vec![
                "git",
                "-c",
                "user.name=odc-pkg-test",
                "-c",
                "user.email=odc-pkg-test@invalid",
            ];
            argv.extend_from_slice(args);
            run(what, &argv)
        };
        let commit = self.commit.hash.clone();
        let from = format!("file://{REPO_INSIDE}");
        git("git clone", &["clone", "-q", &from, RELEASE])?;
        git(
            "git checkout",
            &["-C", RELEASE, "checkout", "-q", "-B", "main", &commit],
        )?;
        let pkgbuild = self
            .root
            .path(&format!("{RELEASE}/packaging/arch/PKGBUILD"));
        let template = fs::read_to_string(&pkgbuild).map_err(|e| format!("the PKGBUILD: {e}"))?;
        let tag = format!("v{}", candidate::value(&template, "pkgver")?);
        let signing = format!("user.signingkey={key}");
        git(
            "git tag -s",
            &[
                "-C", RELEASE, "-c", &signing, "tag", "-s", "-m", &tag, &tag, &commit,
            ],
        )?;
        let archive = format!("{RELEASE}.tar");
        git(
            "git archive",
            &[
                "-C",
                RELEASE,
                "-c",
                "core.abbrev=no",
                "archive",
                "--format",
                "tar",
                "-o",
                &archive,
                &commit,
            ],
        )?;
        let sum =
            snapshot::sha256(&self.root.path(&archive)).map_err(|e| format!("{archive}: {e}"))?;
        fs::remove_file(self.root.path(&archive)).map_err(|e| format!("{archive}: {e}"))?;
        let released = candidate::replace(
            &template,
            &[
                (
                    "source=(",
                    format!("source=(\"$pkgname::git+file://{ORIGIN}?signed#tag=v$pkgver\")"),
                ),
                ("validpgpkeys=(", format!("validpgpkeys=('{key}')")),
                ("sha256sums=(", format!("sha256sums=('{sum}')")),
            ],
        )?;
        fs::write(&pkgbuild, released).map_err(|e| format!("the PKGBUILD: {e}"))?;
        let keys = self
            .root
            .path(&format!("{RELEASE}/packaging/arch/keys/pgp"));
        for entry in fs::read_dir(&keys).map_err(|e| format!("keys/pgp: {e}"))? {
            let path = entry.map_err(|e| format!("keys/pgp: {e}"))?.path();
            fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        fs::write(keys.join(format!("{key}.asc")), public)
            .map_err(|e| format!("the key's public part: {e}"))?;
        git("git add", &["-C", RELEASE, "add", "-A", "packaging/arch"])?;
        git(
            "git commit",
            &[
                "-C",
                RELEASE,
                "commit",
                "-q",
                "-m",
                "The release's checksum",
            ],
        )?;
        git("git init", &["init", "-q", "--bare", "-b", "main", ORIGIN])?;
        let tag_ref = format!("refs/tags/{tag}");
        git(
            "git push",
            &["-C", RELEASE, "push", "-q", ORIGIN, "main", &tag_ref],
        )?;
        fs::remove_dir_all(self.root.path(RELEASE)).map_err(|e| format!("{RELEASE}: {e}"))?;
        fs::remove_dir_all(&signer).map_err(|e| format!("{SIGNER}: {e}"))?;
        let origin = self.root.path(ORIGIN);
        let checked = release_checks(&origin, &tag, true).map_err(|e| format!("{ORIGIN}: {e}"))?;
        if checked != key {
            return Err(format!("{ORIGIN}: its PKGBUILD names {checked}, not {key}"));
        }
        let main = candidate::git(&origin, &["rev-parse", "refs/heads/main"])?;
        let note = format!(
            "{ORIGIN}, the candidate tagged {tag} and signed by a throwaway key, under its \
             checksum commit {}",
            &main[..12]
        );
        self.release = Release {
            tag,
            key,
            main,
            previous_key: String::new(),
        };
        Ok(note)
    }

    /// The built packages in `dir`, by file name, at least one.
    fn built(&self, dir: &str) -> Result<Vec<String>, String> {
        let names = self.listed(dir)?;
        if names.is_empty() {
            return Err(format!("{dir}: no package"));
        }
        Ok(names)
    }

    /// The built packages in `dir`, by file name; none is fine.
    fn listed(&self, dir: &str) -> Result<Vec<String>, String> {
        let ran = self
            .builder(
                dir,
                &[
                    "find",
                    ".",
                    "-maxdepth",
                    "1",
                    "-name",
                    "*.pkg.tar.zst",
                    "-printf",
                    "%f\n",
                ],
            )
            .check("listing the packages")?;
        let mut names: Vec<String> = ran.stdout.lines().map(str::to_owned).collect();
        names.sort();
        Ok(names)
    }

    /// The one package built in `dir`: the PKGBUILD turns `debug` off, so makepkg builds no
    /// `opendeepcool-debug` beside it (owner, 2026-11-16).
    fn built_one(&self, dir: &str) -> Result<Vec<String>, String> {
        let names = self.built(dir)?;
        the_one_package(&names).map_err(|e| format!("{dir}: {e}"))?;
        Ok(names)
    }

    /// namcap on the AUR way's package, as the build user inside the root, the way Arch's
    /// `makechrootpkg -n` runs it on a package built in a clean chroot (devtools): no error, and
    /// no warning but the explained ones ([`namcap_findings`]). Its binary checks (full RELRO,
    /// PIE, no executable stack, no text relocations, no RPATH) and its dependency checks are
    /// the PRD's "namcap's binary checks" (Decisions Log, Packaging guidelines).
    fn namcap(&self, packages: &[String]) -> Result<String, String> {
        let mut notes = Vec::new();
        for package in packages {
            let ran = self
                .builder(BUILDER_HOME, &["namcap", "-m", package.as_str()])
                .check("namcap")?;
            let name = Path::new(package)
                .file_name()
                .map_or_else(|| package.clone(), |n| n.to_string_lossy().into_owned());
            notes.push(format!("{name}: {}", namcap_findings(&ran.stdout)?));
        }
        Ok(notes.join("; "))
    }

    /// OpenDeepCool's packages installed now. The uninstall removes only `opendeepcool`, as a
    /// user's one command does, so anything else of this name left installed makes the root
    /// differ from its baseline.
    fn installed(&self) -> Result<Vec<String>, String> {
        let ran = self
            .root
            .root(&["pacman", "-Qq"], &[])
            .check("pacman -Qq")?;
        Ok(ran
            .stdout
            .lines()
            .filter(|name| name.starts_with("opendeepcool"))
            .map(str::to_owned)
            .collect())
    }

    /// What the comparison accepts after an account change about to happen: the backups may
    /// also hold what the account files hold now (shadow-utils saves the file as it was before
    /// each change, so after `userdel` the backup still has the removed account's line).
    fn held(&self) -> Allowed {
        let mut allowed = allowed();
        for file in ACCOUNT_FILES {
            if let Ok(sha) = snapshot::sha256(&self.root.path(&format!("/etc/{file}"))) {
                allowed.held.push((format!("/etc/{file}-"), sha));
            }
        }
        allowed
    }

    /// `pacman -R opendeepcool`, the user's one command, and what the comparison afterwards
    /// accepts.
    fn uninstall(&self) -> Result<(Ran, Allowed), String> {
        let argv = ["pacman", "-R", "--noconfirm", "opendeepcool"].map(String::from);
        if self.installed()?.is_empty() {
            return Err("nothing to uninstall".into());
        }
        // GTK's icon cache tool keeps a cache it thinks is up to date, by whole seconds, so an
        // uninstall in the same second as its install would leave the icon theme's cache naming
        // OpenDeepCool's icon (checked in the root, 2026-11-11). A person never does that; the
        // test waits a second.
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let allowed = self.held();
        Ok((self.root.root(&argv, &[]).check("pacman -R")?, allowed))
    }

    /// After a case, however it ended: the package uninstalled if the case didn't get to it,
    /// what the case made removed, and, when the case passed, the root compared with the
    /// baseline. The case's own error comes first.
    fn settle(&self, result: Result<String, String>, mut made: Made) -> Result<String, String> {
        let mut problems = Vec::new();
        match self.installed() {
            Ok(left) if !left.is_empty() => match self.uninstall() {
                Ok((_, allowed)) => made.allowed = Some(allowed),
                Err(e) => problems.push(e),
            },
            Ok(_) => {}
            Err(e) => problems.push(e),
        }
        for file in made.files.iter().rev() {
            let path = self.root.path(file);
            if fs::symlink_metadata(&path).is_ok()
                && let Err(e) = fs::remove_file(&path)
            {
                problems.push(format!("{file}: {e}"));
            }
        }
        if let Err(e) = self.unfold(&made.dirs) {
            problems.push(e);
        }
        let note = result?;
        if !problems.is_empty() {
            return Err(format!("cleaning up: {}", problems.join("; ")));
        }
        let allowed = made.allowed.unwrap_or_else(allowed);
        equal(&self.baseline, &self.snapshot()?, &allowed)?;
        Ok(format!("{note}; the root is as before the install"))
    }

    fn aur_way(&mut self, report: &mut Report) -> bool {
        let mut output = String::new();
        if !report.check("aur_build", || {
            self.builder(
                BUILDER_HOME,
                &["git", "clone", "-q", "file:///srv/aur.git", AUR_DIR],
            )
            .check("git clone of the AUR repository")?;
            let ran = self
                .builder(AUR_DIR, &["makepkg", "-si", "--noconfirm"])
                .check("makepkg -si")?;
            output = ran.said();
            let names = self.built_one(AUR_DIR)?;
            self.aur_packages = names.clone();
            Ok(format!(
                "git clone, makepkg -si with check(): {}",
                names.join(", ")
            ))
        }) {
            return false;
        }
        report.check("namcap", || {
            let packages: Vec<String> = self
                .aur_packages
                .iter()
                .map(|n| format!("{AUR_DIR}/{n}"))
                .collect();
            self.namcap(&packages)
        });
        self.after_install(report, "aur", &output);
        report.check("switch", || self.switch());
        report.check("aur_uninstall", || self.uninstall_with_changes());
        // After the uninstall: .BUILDINFO lists the packages installed during the build, so the
        // second build needs the first one's root (seen 2026-11-11: the only difference was its
        // two `installed = opendeepcool…` lines).
        report.check("reproducible", || self.reproducible());
        true
    }

    fn github_way(&mut self, report: &mut Report) -> bool {
        let mut output = String::new();
        if !report.check("github_build", || {
            // As a user builds a published release, from the stand-in (Phase 13 plan, Task 6).
            let (said, note) = self.release_build("main", true)?;
            output = said;
            let names: Vec<String> = self
                .packages
                .iter()
                .filter_map(|p| Path::new(p).file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .collect();
            // The same source as the AUR way's, built in another folder from the stand-in's
            // PKGBUILD: alike, or which of the packages' files differ.
            let mut compared = Vec::new();
            for name in &names {
                let alike = self.aur_packages.contains(name)
                    && self
                        .builder(
                            BUILDER_HOME,
                            &[
                                "cmp",
                                "-s",
                                &format!("{AUR_DIR}/{name}"),
                                &format!("{GITHUB_DIR}/{name}"),
                            ],
                        )
                        .ok;
                compared.push(if alike {
                    format!("{name} byte for byte the AUR way's")
                } else {
                    let a = format!("{AUR_DIR}/{name}");
                    let b = format!("{GITHUB_DIR}/{name}");
                    format!(
                        "{name} differs from the AUR way's in: {}",
                        self.how_they_differ(&a, &b)?
                    )
                });
            }
            Ok(format!("{note}; {}", compared.join("; ")))
        }) {
            return false;
        }
        self.after_install(report, "github", &output);
        report.check("github_uninstall", || {
            let (_, allowed) = self.uninstall()?;
            let after = self.snapshot()?;
            equal(&self.baseline, &after, &allowed)?;
            Ok("the root is as before the install".into())
        });
        true
    }

    /// What every install must leave (Task 5, "After each install").
    fn after_install(&self, report: &mut Report, way: &str, output: &str) {
        let installed = match self.snapshot() {
            Ok(s) => s,
            Err(e) => {
                report.check(&format!("{way}_installed"), || Err(e));
                return;
            }
        };
        report.check(&format!("{way}_files"), || self.files(&installed));
        report.check(&format!("{way}_account"), || self.account());
        report.check(&format!("{way}_nothing_on"), || nothing_on(&installed));
        report.check(&format!("{way}_message"), || message(output));
        report.check(&format!("{way}_units"), || self.units());
    }

    /// Every path of `FILES.md`'s first table, with its kind, owner and mode.
    fn files(&self, installed: &Snapshot) -> Result<String, String> {
        let listed = candidate::installed(&self.repo)?;
        let mut wrong = Vec::new();
        for file in &listed {
            let path = match file.path.trim_end_matches('/') {
                "" => "/",
                path => path,
            };
            let Some(entry) = installed.get(path) else {
                wrong.push(format!("{} is missing", file.path));
                continue;
            };
            let kind = if file.kind == "folder" { 'd' } else { 'f' };
            let mode = u32::from_str_radix(&file.mode, 8).unwrap_or(u32::MAX);
            let owner = match file.owner.as_str() {
                "root:root" => (0, 0),
                other => {
                    wrong.push(format!("{}: owner {other} isn't checked", file.path));
                    continue;
                }
            };
            if entry.kind != kind || entry.mode != mode || (entry.uid, entry.gid) != owner {
                wrong.push(format!(
                    "{}: {} {:o} {}:{}, FILES.md says {} {} {}",
                    file.path,
                    entry.kind,
                    entry.mode,
                    entry.uid,
                    entry.gid,
                    file.kind,
                    file.mode,
                    file.owner
                ));
            }
        }
        if wrong.is_empty() {
            Ok(format!(
                "all {} paths of FILES.md, with their modes",
                listed.len()
            ))
        } else {
            Err(wrong.join("; "))
        }
    }

    /// `opendeepcool` is a locked system account that can't log in.
    fn account(&self) -> Result<String, String> {
        let read = |file: &str| {
            fs::read_to_string(self.root.path(file)).map_err(|e| format!("{file}: {e}"))
        };
        let passwd = read("/etc/passwd")?;
        let line = passwd
            .lines()
            .find(|l| l.starts_with("opendeepcool:"))
            .ok_or("no opendeepcool in /etc/passwd")?;
        let fields: Vec<&str> = line.split(':').collect();
        let uid: u32 = fields.get(2).and_then(|u| u.parse().ok()).ok_or(line)?;
        let shell = fields.last().copied().unwrap_or_default();
        let shadow = read("/etc/shadow")?;
        let password = shadow
            .lines()
            .find(|l| l.starts_with("opendeepcool:"))
            .and_then(|l| l.split(':').nth(1))
            .ok_or("no opendeepcool in /etc/shadow")?;
        let group = read("/etc/group")?;
        if !group.lines().any(|l| l.starts_with("opendeepcool:")) {
            return Err("no opendeepcool group".into());
        }
        if uid >= 1000 || !shell.ends_with("/nologin") || !password.starts_with('!') {
            return Err(format!("{line}, password field {password:?}"));
        }
        Ok(format!(
            "system account {uid}, shell {shell}, password locked ({password})"
        ))
    }

    /// The rank helper's unit has its state directory and a start time limit (solution review
    /// P6-03, P6-14).
    fn units(&self) -> Result<String, String> {
        let read = |name: &str| {
            let file = format!("/usr/lib/systemd/system/{name}");
            fs::read_to_string(self.root.path(&file)).map_err(|e| format!("{file}: {e}"))
        };
        let rank = read("opendeepcool-gpu-rank.service")?;
        let has = |text: &str, line: &str| text.lines().any(|l| l.starts_with(line));
        if !has(&rank, "StateDirectory=opendeepcool") {
            return Err("the rank helper's unit has no StateDirectory=opendeepcool".into());
        }
        if !has(&rank, "TimeoutStartSec=") {
            return Err("the rank helper's unit has no TimeoutStartSec=".into());
        }
        Ok("the rank helper's StateDirectory= and TimeoutStartSec=".into())
    }

    /// Two builds of the AUR way in the same folder, from a cleaned source folder, at the same
    /// SOURCE_DATE_EPOCH, with the same options and the same packages installed, are the same
    /// packages byte for byte.
    fn reproducible(&self) -> Result<String, String> {
        self.builder(BUILDER_HOME, &["mkdir", "-p", "first"])
            .check("mkdir")?;
        for name in &self.aur_packages {
            self.builder(
                BUILDER_HOME,
                &["cp", &format!("{AUR_DIR}/{name}"), "first/"],
            )
            .check("keeping the first build")?;
        }
        // The same options as the first build: .BUILDINFO records them, check() included.
        self.builder(AUR_DIR, &["makepkg", "-fC", "--noconfirm"])
            .check("the second build")?;
        let second = self.built(AUR_DIR)?;
        if second != self.aur_packages {
            return Err(format!("{:?}, then {second:?}", self.aur_packages));
        }
        let mut differ = Vec::new();
        for name in &second {
            let same = self
                .builder(
                    BUILDER_HOME,
                    &[
                        "cmp",
                        "-s",
                        &format!("first/{name}"),
                        &format!("{AUR_DIR}/{name}"),
                    ],
                )
                .ok;
            if !same {
                let first = format!("first/{name}");
                let second = format!("{AUR_DIR}/{name}");
                differ.push(format!(
                    "{name}: {}",
                    self.how_they_differ(&first, &second)?
                ));
            }
        }
        if differ.is_empty() {
            Ok(format!("{} alike byte for byte", second.join(", ")))
        } else {
            Err(differ.join("; "))
        }
    }

    /// Which files of two builds of `name` differ: both unpacked and compared.
    fn how_they_differ(&self, first: &str, second: &str) -> Result<String, String> {
        for (dir, from) in [("cmp/a", first), ("cmp/b", second)] {
            self.builder(BUILDER_HOME, &["rm", "-rf", dir])
                .check("rm")?;
            self.builder(BUILDER_HOME, &["mkdir", "-p", dir])
                .check("mkdir")?;
            self.builder(BUILDER_HOME, &["bsdtar", "-C", dir, "-xf", from])
                .check("bsdtar")?;
        }
        let ran = self.builder(BUILDER_HOME, &["diff", "-rq", "cmp/a", "cmp/b"]);
        let lines: Vec<String> = ran
            .stdout
            .lines()
            .take(20)
            .map(|line| line.replace("cmp/a/", "").replace(" and cmp/b/", " / "))
            .collect();
        Ok(lines.join(", "))
    }

    /// The Start at boot program inside the root: `on` makes exactly the two links and starts
    /// nothing (no systemd runs here), `off` removes them, anything else is refused and changes
    /// nothing; left on, so the uninstall must remove the links.
    fn switch(&self) -> Result<String, String> {
        let pkexec = [("PKEXEC_UID", "1000")];
        let before = self.snapshot()?;
        self.root
            .root(&[BOOT, "on"], &pkexec)
            .check("opendeepcool-boot on")?;
        let on = self.snapshot()?;
        let differences = snapshot::compare(&before, &on, &Allowed::default());
        let links: BTreeSet<&str> = SWITCH_LINKS.iter().map(|(l, _)| *l).collect();
        for d in &differences {
            let fine = match (&d.before, &d.after) {
                (None, Some(e)) if e.kind == 'l' => SWITCH_LINKS
                    .iter()
                    .any(|(l, t)| d.name == *l && e.data == *t),
                (None, Some(e)) if e.kind == 'd' => {
                    links.iter().any(|l| l.starts_with(&format!("{}/", d.name)))
                }
                _ => false,
            };
            if !fine {
                return Err(format!("on: {d}"));
            }
        }
        let made: Vec<&Difference> = differences
            .iter()
            .filter(|d| links.contains(d.name.as_str()))
            .collect();
        if made.len() != 2 {
            return Err(format!("on made {} of the two links", made.len()));
        }
        self.root
            .root(&[BOOT, "off"], &pkexec)
            .check("opendeepcool-boot off")?;
        equal(&before, &self.snapshot()?, &Allowed::default()).map_err(|e| format!("off: {e}"))?;
        let none: &[(&str, &str)] = &[];
        let refusals = [
            (vec![BOOT, "on"], none),
            (vec![BOOT, "start"], &pkexec[..]),
            (vec![BOOT], &pkexec[..]),
        ];
        for (argv, env) in refusals {
            if self.root.root(&argv, env).ok {
                return Err(format!("{argv:?} with {env:?} wasn't refused"));
            }
        }
        equal(&before, &self.snapshot()?, &Allowed::default())
            .map_err(|e| format!("a refusal changed something: {e}"))?;
        self.root
            .root(&[BOOT, "on"], &pkexec)
            .check("opendeepcool-boot on")?;
        Ok(
            "on made the two links, off removed them; no PKEXEC_UID, start and no argument refused"
                .into(),
        )
    }

    /// An administrator's changes under OpenDeepCool's names, then the uninstall: every one is
    /// gone (owner, 2026-11-11), a user's own change in their home stays, and the root is as
    /// before the install.
    fn uninstall_with_changes(&self) -> Result<String, String> {
        let mut dirs = Vec::new();
        let unit = |name: &str| format!("/usr/lib/systemd/system/{name}");
        let drop_in = b"[Service]\nNice=5\n";
        self.put(
            "/etc/systemd/system/opendeepcool.service.d/override.conf",
            drop_in,
            &mut dirs,
        )?;
        self.put(
            "/etc/systemd/system.control/opendeepcool.service.d/50-CPUQuota.conf",
            b"[Service]\nCPUQuota=50%\n",
            &mut dirs,
        )?;
        self.copy(
            &unit("opendeepcool-gpu-rank.service"),
            "/etc/systemd/system/opendeepcool-gpu-rank.service",
            &mut dirs,
        )?;
        self.root
            .root(
                &[
                    "systemctl",
                    "add-wants",
                    "multi-user.target",
                    "opendeepcool-gpu-rank.service",
                ],
                &[],
            )
            .check("systemctl add-wants")?;
        self.root
            .root(&["systemctl", "mask", "opendeepcool.service"], &[])
            .check("systemctl mask")?;
        self.put(
            "/etc/systemd/user/opendeepcool-audio.service.d/override.conf",
            drop_in,
            &mut dirs,
        )?;
        self.copy(
            "/usr/lib/sysusers.d/opendeepcool.conf",
            "/etc/sysusers.d/opendeepcool.conf",
            &mut dirs,
        )?;
        self.link(
            "/etc/udev/rules.d/70-opendeepcool.rules",
            "/dev/null",
            &mut dirs,
        )?;
        self.copy(
            &format!("/usr/share/polkit-1/actions/{ID}1.policy"),
            &format!("/etc/polkit-1/actions/{ID}1.policy"),
            &mut dirs,
        )?;
        self.copy(
            &format!("/usr/share/dbus-1/system.d/{ID}1.conf"),
            &format!("/etc/dbus-1/system.d/{ID}1.conf"),
            &mut dirs,
        )?;
        self.link(
            "/etc/pacman.d/hooks/opendeepcool-restart.hook",
            "/dev/null",
            &mut dirs,
        )?;
        let mine = ".config/systemd/user/opendeepcool-audio.service.d/override.conf";
        let mut none = Vec::new();
        self.put(&format!("{STAGE}/override.conf"), drop_in, &mut none)?;
        self.builder(
            BUILDER_HOME,
            &[
                "install",
                "-D",
                "-m",
                "0644",
                &format!("{STAGE}/override.conf"),
                mine,
            ],
        )
        .check("the user's own drop-in")?;
        let gone = [
            "/etc/systemd/system/opendeepcool.service.d".to_owned(),
            "/etc/systemd/system.control/opendeepcool.service.d".into(),
            "/etc/systemd/system/opendeepcool-gpu-rank.service".into(),
            "/etc/systemd/system/multi-user.target.wants/opendeepcool-gpu-rank.service".into(),
            "/etc/systemd/system/opendeepcool.service".into(),
            "/etc/systemd/user/opendeepcool-audio.service.d".into(),
            "/etc/sysusers.d/opendeepcool.conf".into(),
            "/etc/udev/rules.d/70-opendeepcool.rules".into(),
            format!("/etc/polkit-1/actions/{ID}1.policy"),
            format!("/etc/dbus-1/system.d/{ID}1.conf"),
            "/etc/pacman.d/hooks/opendeepcool-restart.hook".into(),
            SWITCH_LINKS[0].0.into(),
            SWITCH_LINKS[1].0.into(),
        ];
        let (ran, allowed) = self.uninstall()?;
        let left: Vec<&String> = gone
            .iter()
            .filter(|p| fs::symlink_metadata(self.root.path(p)).is_ok())
            .collect();
        if !left.is_empty() {
            return Err(format!("left after the uninstall: {left:?}"));
        }
        let removed = ran
            .said()
            .lines()
            .filter(|l| l.starts_with("removed"))
            .count();
        self.builder(BUILDER_HOME, &["test", "-f", mine])
            .check("the user's own drop-in stays")?;
        let fs_dirs: Vec<String> = dirs.into_iter().filter(|d| !gone.contains(d)).collect();
        self.unfold(&fs_dirs)?;
        fs::remove_file(self.root.path(&format!("{STAGE}/override.conf")))
            .map_err(|e| format!("the staged drop-in: {e}"))?;
        equal(&self.baseline, &self.snapshot()?, &allowed)?;
        Ok(format!(
            "{} of an administrator's changes gone ({removed} removals printed), the user's own \
             stays, the root is as before the install",
            gone.len()
        ))
    }

    /// The candidate, then the same build at a raised pkgrel: the switch's links, the account,
    /// the settings and an administrator's drop-in survive, the files are
    /// the same, and the restart hook skips its work in the chroot.
    fn upgrade(&self) -> Result<String, String> {
        let mut made = Made::default();
        let result = self
            .raised()
            .and_then(|second| self.upgrade_checks(&mut made, &self.packages, &second, false));
        self.settle(result, made)
    }

    /// Release 2: the GitHub way's build repackaged at a raised pkgrel, as package paths.
    fn raised(&self) -> Result<Vec<String>, String> {
        self.builder(
            GITHUB_DIR,
            &["sed", "-i", "s/^pkgrel=1$/pkgrel=2/", "PKGBUILD"],
        )
        .check("raising pkgrel")?;
        self.builder(GITHUB_DIR, &["makepkg", "-R", "--noconfirm"])
            .check("makepkg -R")?;
        // The folder still holds release 1's package, so only release 2's names count.
        let release_2: Vec<String> = self
            .built(GITHUB_DIR)?
            .into_iter()
            .filter(|n| n.ends_with("-2-x86_64.pkg.tar.zst"))
            .collect();
        if release_2.is_empty() {
            return Err("no release 2 package".into());
        }
        the_one_package(&release_2).map_err(|e| format!("release 2: {e}"))?;
        Ok(release_2
            .into_iter()
            .map(|n| format!("{GITHUB_DIR}/{n}"))
            .collect())
    }

    /// `first` installed and switched on, with settings and an administrator's drop-in, then
    /// `second` installed over it: the switch's links, the account, the settings and the drop-in
    /// survive, the restart hook skips its work in the chroot, and nothing else changes but
    /// pacman's database and, between two releases (`new_files`), the package's own files
    /// (`changed_paths`). Then the uninstall, which must take the drop-in too.
    fn upgrade_checks(
        &self,
        made: &mut Made,
        first: &[String],
        second: &[String],
        new_files: bool,
    ) -> Result<String, String> {
        let mut argv = vec!["pacman".to_owned(), "-U".into(), "--noconfirm".into()];
        argv.extend(first.iter().cloned());
        self.root.root(&argv, &[]).check("pacman -U the first")?;
        self.root
            .root(&[BOOT, "on"], &[("PKEXEC_UID", "1000")])
            .check("opendeepcool-boot on")?;
        let settings = format!("{STAGE}/settings.toml");
        made.files.push(settings.clone());
        self.put(&settings, b"mode = 4\n", &mut made.dirs)?;
        let as_service = ["-o", "opendeepcool", "-g", "opendeepcool"];
        let mut install_dir = vec!["install", "-d", "-m", "0700"];
        install_dir.extend(as_service);
        install_dir.push("/var/lib/opendeepcool");
        self.root
            .root(&install_dir, &[])
            .check("the state folder")?;
        let mut install_file = vec!["install", "-m", "0600"];
        install_file.extend(as_service);
        install_file.extend([settings.as_str(), "/var/lib/opendeepcool/settings.toml"]);
        self.root.root(&install_file, &[]).check("the settings")?;
        self.put(
            "/etc/systemd/system/opendeepcool.service.d/override.conf",
            b"[Service]\nNice=5\n",
            &mut made.dirs,
        )?;
        let paths_before = self.package_paths()?;
        let before = self.snapshot()?;
        let mut argv = vec!["pacman".to_owned(), "-U".into(), "--noconfirm".into()];
        argv.extend(second.iter().cloned());
        let ran = self.root.root(&argv, &[]).check("pacman -U the second")?;
        let said = ran.said();
        let hook = said
            .lines()
            .skip_while(|l| !l.contains("Restart a running opendeepcool.service"))
            .nth(1)
            .unwrap_or_default()
            .trim()
            .to_owned();
        if !hook.starts_with("Skipped") {
            return Err(format!("the restart hook: {hook:?}"));
        }
        let after = self.snapshot()?;
        let mut upgraded = allowed();
        upgraded
            .starts
            .push("/var/lib/pacman/local/opendeepcool-".into());
        if new_files {
            upgraded
                .anything
                .extend(changed_paths(&paths_before, &self.package_paths()?));
        }
        equal(&before, &after, &upgraded).map_err(|e| format!("the upgrade changed: {e}"))?;
        let (_, allowed) = self.uninstall()?;
        made.allowed = Some(allowed);
        if fs::symlink_metadata(self.root.path("/etc/systemd/system/opendeepcool.service.d"))
            .is_ok()
        {
            return Err("the administrator's drop-in stayed after the uninstall".into());
        }
        let file = |packages: &[String]| -> String {
            packages
                .iter()
                .filter_map(|p| Path::new(p).file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(", ")
        };
        Ok(format!(
            "{}, then {}: {}; restart hook: {hook}",
            file(first),
            file(second),
            if new_files {
                "the package's own files changed, the rest alike"
            } else {
                "everything else alike"
            }
        ))
    }

    /// pacman's list of `opendeepcool`'s paths, its folders ending in `/`.
    fn package_paths(&self) -> Result<BTreeSet<String>, String> {
        let ran = self
            .root
            .root(&["pacman", "-Qlq", "opendeepcool"], &[])
            .check("pacman -Qlq")?;
        Ok(ran.stdout.lines().map(str::to_owned).collect())
    }

    /// A copy of the PKGBUILD with `?signed` and a throwaway key's fingerprint verifies a tag
    /// that key signed, and refuses an unsigned tag and one another throwaway key signed.
    fn signed_tags(&self) -> Result<String, String> {
        let mut keys = Vec::new();
        for who in ["a", "b"] {
            self.builder(
                BUILDER_HOME,
                &[
                    "gpg",
                    "--batch",
                    "--pinentry-mode",
                    "loopback",
                    "--passphrase",
                    "",
                    "--quick-gen-key",
                    &format!("odc-pkg-test {who} <{who}@odc-pkg-test.invalid>"),
                    "ed25519",
                    "sign",
                    "never",
                ],
            )
            .check("gpg --quick-gen-key")?;
            let listed = self
                .builder(
                    BUILDER_HOME,
                    &[
                        "gpg",
                        "--batch",
                        "--with-colons",
                        "--list-secret-keys",
                        &format!("{who}@odc-pkg-test.invalid"),
                    ],
                )
                .check("gpg --list-secret-keys")?;
            let fpr = fingerprint(&listed.stdout)?;
            keys.push(fpr);
        }
        self.builder(
            BUILDER_HOME,
            &[
                "git",
                "clone",
                "-q",
                &format!("file://{REPO_INSIDE}"),
                "signed",
            ],
        )
        .check("git clone")?;
        let template = fs::read_to_string(self.repo.join("packaging/arch/PKGBUILD"))
            .map_err(|e| format!("the PKGBUILD: {e}"))?;
        let version = template
            .lines()
            .find_map(|l| l.strip_prefix("pkgver="))
            .ok_or("no pkgver")?
            .to_owned();
        let pinned = candidate::pin(
            &template,
            "source=(\"$pkgname::git+file:///home/builder/signed?signed#tag=v$pkgver\")",
        )?;
        let pkgbuild: String = pinned
            .lines()
            .map(|line| {
                if line.starts_with("validpgpkeys=(") {
                    format!("validpgpkeys=('{}')", keys[0])
                } else {
                    line.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        let mut none = Vec::new();
        self.put(
            &format!("{STAGE}/signed/PKGBUILD"),
            pkgbuild.as_bytes(),
            &mut none,
        )?;
        let install = fs::read(self.repo.join("packaging/arch/opendeepcool.install"))
            .map_err(|e| format!("the install file: {e}"))?;
        self.put(
            &format!("{STAGE}/signed/opendeepcool.install"),
            &install,
            &mut none,
        )?;
        let tag = format!("v{version}");
        let cases = [
            ("signed by its key", Some(&keys[0]), true),
            ("unsigned", None, false),
            ("signed by another key", Some(&keys[1]), false),
        ];
        let mut notes = Vec::new();
        for (i, (what, key, accepted)) in cases.into_iter().enumerate() {
            let mut argv: Vec<String> = [
                "git",
                "-c",
                "user.name=odc-pkg-test",
                "-c",
                "user.email=odc-pkg-test@invalid",
            ]
            .map(String::from)
            .to_vec();
            if let Some(key) = key {
                argv.extend(["-c".into(), format!("user.signingkey={key}")]);
            }
            argv.extend([
                "tag".into(),
                "-f".into(),
                if key.is_some() {
                    "-s".into()
                } else {
                    "-a".into()
                },
                "-m".into(),
                tag.clone(),
                tag.clone(),
                self.commit.hash.clone(),
            ]);
            self.builder("/home/builder/signed", &argv)
                .check(&format!("the tag, {what}"))?;
            let dir = format!("signed-{i}");
            self.builder(
                BUILDER_HOME,
                &["cp", "-r", &format!("{STAGE}/signed"), &dir],
            )
            .check("the PKGBUILD's copy")?;
            let ran = self.builder(
                &format!("{BUILDER_HOME}/{dir}"),
                &["makepkg", "--verifysource", "--noconfirm"],
            );
            if ran.ok != accepted {
                return Err(format!(
                    "{what}: makepkg --verifysource {}: {}",
                    if ran.ok { "accepted it" } else { "refused it" },
                    ran.said()
                ));
            }
            notes.push(format!(
                "{what} {}",
                if accepted { "verified" } else { "refused" }
            ));
        }
        fs::remove_dir_all(self.root.path(&format!("{STAGE}/signed")))
            .map_err(|e| format!("the staged copy: {e}"))?;
        Ok(notes.join(", "))
    }

    /// The build user and the sources go, and the root must be as pacstrap left it.
    fn teardown(&self) -> Result<String, String> {
        let allowed = self.held();
        self.root
            .root(&["userdel", "-r", BUILDER], &[])
            .check("userdel -r")?;
        let sudoers = "/etc/sudoers.d/builder";
        fs::remove_file(self.root.path(sudoers)).map_err(|e| format!("{sudoers}: {e}"))?;
        let made: &[&str] = match self.build {
            Build::Candidate => &[REPO_INSIDE, ORIGIN, "/srv/aur.git", STAGE],
            Build::Published(_) => &[STAGE],
        };
        for dir in made {
            fs::remove_dir_all(self.root.path(dir)).map_err(|e| format!("{dir}: {e}"))?;
        }
        let after = self.root.snapshot(&[])?;
        equal(&self.pristine, &after, &allowed)?;
        Ok(format!(
            "every path as pacstrap left it, but for {}",
            accepted(&self.pristine, &after, &allowed)
        ))
    }
}

/// The first full fingerprint in gpg's `--with-colons` listing.
fn fingerprint(listing: &str) -> Result<String, String> {
    listing
        .lines()
        .find_map(|l| l.strip_prefix("fpr:"))
        .and_then(|rest| rest.split(':').find(|f| f.len() == 40))
        .map(str::to_owned)
        .ok_or_else(|| "no fingerprint".to_owned())
}

/// `git clone` of `url` into `dir` on the host, as a new user's git does it: without the
/// account's or the system's git configuration, and failing at once where git would ask for a
/// login. `branch`, or the repository's own default.
fn clone_on_host(url: &str, dir: &Path, branch: Option<&str>) -> Result<(), String> {
    if let Some(parent) = dir.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let mut command = Command::new("git");
    command.args(["clone", "--quiet"]);
    if let Some(branch) = branch {
        command.args(["--branch", branch]);
    }
    let out = command
        .arg(url)
        .arg(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git can't start: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "git clone {url}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// The checks a release passes before it's built (Phase 13 plan, Task 6), in `git`, a
/// repository with `main` and the tags: `tag` is there, annotated, on `main`, and the PKGBUILD
/// that builds it names it, signed, with one release key whose public part is beside it. That
/// PKGBUILD is `main`'s for the published release, which must name the tag's checksum
/// (`candidate::published`), and the tag's own for an earlier one (`candidate::recipe`). makepkg
/// checks the signature and the checksum when it builds. The key's fingerprint.
fn release_checks(git: &Path, tag: &str, published: bool) -> Result<String, String> {
    let kind = candidate::git(git, &["cat-file", "-t", &format!("refs/tags/{tag}")])
        .map_err(|_| format!("there's no tag {tag}"))?;
    if kind != "tag" {
        return Err(format!("{tag} is a lightweight tag, not a signed one"));
    }
    let on_main = Command::new("git")
        .arg("-C")
        .arg(git)
        .args([
            "merge-base",
            "--is-ancestor",
            &format!("refs/tags/{tag}^{{commit}}"),
            "refs/heads/main",
        ])
        .output()
        .map_err(|e| format!("git can't start: {e}"))?;
    match on_main.status.code() {
        Some(0) => {}
        Some(1) => return Err(format!("{tag} tags a commit that isn't on main")),
        _ => {
            return Err(format!(
                "git merge-base: {}",
                String::from_utf8_lossy(&on_main.stderr).trim()
            ));
        }
    }
    let (name, rev) = if published {
        ("main".to_owned(), "refs/heads/main".to_owned())
    } else {
        (tag.to_owned(), format!("refs/tags/{tag}"))
    };
    let pkgbuild = candidate::git(git, &["show", &format!("{rev}:packaging/arch/PKGBUILD")])?;
    let recipe = if published {
        candidate::published(&pkgbuild, tag)
    } else {
        candidate::recipe(&pkgbuild, tag)
    }
    .map_err(|e| format!("{name}: {e}"))?;
    let key_file = format!("packaging/arch/keys/pgp/{}.asc", recipe.key);
    candidate::git(git, &["cat-file", "-e", &format!("{rev}:{key_file}")])
        .map_err(|_| format!("{name} has no {key_file}"))?;
    Ok(recipe.key)
}

/// What an upgrade from one release to another may change (`upgrade_checks`), from pacman's lists
/// of the package's paths before and after, its folders ending in `/`: every file of either, and
/// each folder only one of them has. A folder both have stays compared, with all in it that isn't
/// the package's.
fn changed_paths(before: &BTreeSet<String>, after: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    for path in before.union(after) {
        match path.strip_suffix('/') {
            None => out.push(path.clone()),
            Some(folder) if !(before.contains(path) && after.contains(path)) => {
                out.push(folder.to_owned());
            }
            Some(_) => {}
        }
    }
    out
}

/// The differences `allowed` accepted between `before` and `after`, counted by kind: each
/// allowed path, or the account files' backups.
fn accepted(before: &Snapshot, after: &Snapshot, allowed: &Allowed) -> String {
    let mut kinds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for d in snapshot::compare(before, after, &Allowed::default()) {
        let kind = allowed
            .anything
            .iter()
            .find(|p| d.name == **p || d.name.starts_with(&format!("{p}/")))
            .cloned()
            .or_else(|| {
                allowed
                    .backups
                    .iter()
                    .any(|(b, _)| *b == d.name)
                    .then(|| "the account files' backups".to_owned())
            })
            .unwrap_or(d.name);
        *kinds.entry(kind).or_default() += 1;
    }
    if kinds.is_empty() {
        return "nothing".into();
    }
    kinds
        .iter()
        .map(|(kind, n)| format!("{kind} ({n})"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// No link under `/etc/systemd`, or in a `.wants` folder under `/usr/lib/systemd`, names an
/// OpenDeepCool unit.
fn nothing_on(installed: &Snapshot) -> Result<String, String> {
    let links: Vec<&String> = installed
        .iter()
        .filter(|(name, e)| {
            e.kind == 'l'
                && (name.starts_with("/etc/systemd/")
                    || (name.starts_with("/usr/lib/systemd/") && name.contains(".wants/")))
                && (name.contains("opendeepcool") || e.data.contains("opendeepcool"))
        })
        .map(|(name, _)| name)
        .collect();
    if links.is_empty() {
        Ok("no link names an OpenDeepCool unit".into())
    } else {
        Err(format!("enabled at install: {links:?}"))
    }
}

/// The install message, with both commands.
fn message(output: &str) -> Result<String, String> {
    for command in [
        "sudo systemctl enable --now opendeepcool.service",
        "sudo systemctl --global enable opendeepcool-audio.service",
    ] {
        if !output.contains(command) {
            return Err(format!("the install didn't print {command:?}"));
        }
    }
    Ok("printed, with both commands".into())
}

/// What makepkg built: exactly one package, `opendeepcool-<version>-<release>-x86_64.pkg.tar.zst`.
/// The PKGBUILD turns `debug` off (owner, 2026-11-16), so there is no `opendeepcool-debug` that
/// `pacman -R opendeepcool` would leave behind.
fn the_one_package(names: &[String]) -> Result<(), String> {
    let is_the_package = |name: &String| {
        name.strip_prefix("opendeepcool-")
            .and_then(|rest| rest.strip_suffix("-x86_64.pkg.tar.zst"))
            .is_some_and(|version| version.starts_with(|c: char| c.is_ascii_digit()))
    };
    match names {
        [name] if is_the_package(name) => Ok(()),
        _ => Err(format!(
            "expected the one package opendeepcool-<version>-<release>-x86_64.pkg.tar.zst, \
             got {names:?}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{BTreeSet, changed_paths, the_one_package};

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn an_upgrade_between_releases_may_change_only_the_package_s_own_paths() {
        let set = |paths: &[&str]| -> BTreeSet<String> {
            paths.iter().map(|p| (*p).to_owned()).collect()
        };
        let before = set(&[
            "/usr/",
            "/usr/bin/",
            "/usr/bin/opendeepcool",
            "/usr/share/old/",
            "/usr/share/old/a",
        ]);
        let after = set(&[
            "/usr/",
            "/usr/bin/",
            "/usr/bin/opendeepcool",
            "/usr/bin/opendeepcool-new",
            "/usr/share/new/",
            "/usr/share/new/b",
        ]);
        assert_eq!(
            changed_paths(&before, &after),
            [
                "/usr/bin/opendeepcool",
                "/usr/bin/opendeepcool-new",
                "/usr/share/new",
                "/usr/share/new/b",
                "/usr/share/old",
                "/usr/share/old/a",
            ]
        );
        assert_eq!(changed_paths(&before, &before).len(), 2);
    }

    #[test]
    fn accepts_the_one_package() {
        assert!(the_one_package(&names(&["opendeepcool-0.1.0-1-x86_64.pkg.tar.zst"])).is_ok());
        assert!(the_one_package(&names(&["opendeepcool-1.0.0-12-x86_64.pkg.tar.zst"])).is_ok());
    }

    #[test]
    fn refuses_a_debug_package_beside_it_or_alone() {
        let package = "opendeepcool-0.1.0-1-x86_64.pkg.tar.zst";
        let debug = "opendeepcool-debug-0.1.0-1-x86_64.pkg.tar.zst";
        assert!(the_one_package(&names(&[debug, package])).is_err());
        assert!(the_one_package(&names(&[debug])).is_err());
    }

    #[test]
    fn refuses_none_two_or_another_name() {
        assert!(the_one_package(&[]).is_err());
        assert!(
            the_one_package(&names(&[
                "opendeepcool-0.1.0-1-x86_64.pkg.tar.zst",
                "opendeepcool-0.1.0-2-x86_64.pkg.tar.zst",
            ]))
            .is_err()
        );
        assert!(the_one_package(&names(&["other-0.1.0-1-x86_64.pkg.tar.zst"])).is_err());
        assert!(the_one_package(&names(&["opendeepcool-0.1.0-1-any.pkg.tar.zst"])).is_err());
    }
}
