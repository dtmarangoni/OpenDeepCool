//! The fresh install on the PC it runs on (Phase 13 plan, Task 7, D5 and D6), `--only
//! fresh-install --package <file>`: OpenDeepCool removed entirely, the PC checked to hold nothing
//! of it, the release candidate installed afresh and turned on the way the settings app's Start
//! at boot switch turns it on. The PRD asks for it before the beta and `v1.0.0`, and the alpha
//! goes on the owner's PC through it.
//!
//! As the owner, before: it refuses unless the package is installed, its service runs with the
//! cooler connected (so no test session holds it), no other program of the owner's holds the
//! cooler (the research rig), and `--package` names an OpenDeepCool package. It keeps the
//! settings `GetState` returns.
//!
//! One `pkexec` step, `odc-e2e fresh-install-root --package <file>`, which the owner approves
//! with the password, does all the root work (D5). It reports each part as a line, `ok <part>
//! <note>` or `FAILED <part> <why>`, and a failure stops it there and says what the PC holds:
//! 1. the test access taken away, through `odc-dev`'s own root step for its teardown
//!    (`remove-root`), so its manifest stays true;
//! 2. the package's own file list kept, then `pacman -R`;
//! 3. nothing of it left ([`leftovers`]), with the removed package's list as the reference, not
//!    the checkout's `FILES.md`, which may describe a newer version (solution review P13-05);
//! 4. `pacman -U` of the file, copied first into a folder only root can reach, so nothing can
//!    change it between its check and its install;
//! 5. nothing on ([`anything_on`]);
//! 6. turned on by `/usr/lib/opendeepcool/opendeepcool-boot on`, the program the switch runs
//!    through `pkexec`;
//! 7. the service active;
//! 8. the test access given back, through `odc-dev setup --test-access`'s root step, when there
//!    was one.
//!
//! As the owner, after: the sound helper started in this session, as the switch does; the cooler
//! connected; the kept settings set again through the setters, and `GetState` holding them; the
//! helper active. The group's new membership takes effect at the owner's next login.
//!
//! Like the dev interface's step, the root step is left out of `USAGE`, refuses a caller or
//! arguments it doesn't expect, and takes nothing else from its caller: `pkexec` lets the caller
//! choose the arguments (solution review P13-06). It runs `odc-dev` from beside itself, which the
//! run builds first, as the owner.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use odc_device::HidrawConnector;
use odc_ipc::{BUS_NAME, CoolerState, OpenDeepCoolProxy, State};
use odc_testkit::hardware::{Capability, Mode, Roots, Summary};

use crate::dev_interface::{self, effective_uid};
use crate::service::{set_settings, settings_of};

/// The root step's name, its first argument.
pub const ROOT_STEP: &str = "fresh-install-root";

/// Exit codes: 2 for a refusal, before anything is removed, and 1 for a failed part.
pub const REFUSED: u8 = 2;
pub const FAILED: u8 = 1;

/// The package, and its three units.
const PACKAGE: &str = "opendeepcool";
const SERVICE: &str = odc_boot::SERVICE;
const HELPER: &str = odc_boot::HELPER;
const GPU_RANK: &str = "opendeepcool-gpu-rank.service";

const PKEXEC: &str = "/usr/bin/pkexec";
const PACMAN: &str = "/usr/bin/pacman";
const SYSTEMCTL: &str = "/usr/bin/systemctl";
const BSDTAR: &str = "/usr/bin/bsdtar";
const BOOT: &str = "/usr/lib/opendeepcool/opendeepcool-boot";

/// The package file's copy, in a folder of `/run` that only root can reach, and its name there.
const STAGE: &str = "/run/odc-e2e-fresh-install";
const COPY: &str = "opendeepcool.pkg.tar.zst";

/// How long the service may take to be active once turned on, and the cooler to be connected
/// and the settings taken once the step has ended.
const ACTIVE_WITHIN: Duration = Duration::from_secs(30);
const READY_WITHIN: Duration = Duration::from_secs(60);

/// Why the step refuses, before it removes anything.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    NotRoot { euid: u32 },
    NoPkexecUid,
    BadPkexecUid,
    Arguments { count: usize },
    NotAbsolute { path: PathBuf },
    NotAFile { path: PathBuf, why: String },
    NotThePackage { path: PathBuf, why: String },
    NotInstalled { why: String },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NotRoot { euid } => write!(
                f,
                "refused: it runs through pkexec as root, not as user {euid}"
            ),
            Refusal::NoPkexecUid => write!(
                f,
                "refused: PKEXEC_UID isn't set, so pkexec didn't start it"
            ),
            Refusal::BadPkexecUid => write!(f, "refused: PKEXEC_UID isn't a user ID"),
            Refusal::Arguments { count } => write!(
                f,
                "refused: it takes --package and one file, and was given {count} arguments"
            ),
            Refusal::NotAbsolute { path } => write!(
                f,
                "refused: {} isn't an absolute path, which pkexec's folder would change",
                path.display()
            ),
            Refusal::NotAFile { path, why } => {
                write!(f, "refused: {}: {why}", path.display())
            }
            Refusal::NotThePackage { path, why } => write!(
                f,
                "refused: {} isn't an OpenDeepCool package: {why}",
                path.display()
            ),
            Refusal::NotInstalled { why } => {
                write!(f, "refused: the package {PACKAGE} isn't installed: {why}")
            }
        }
    }
}

/// How the step ends when it doesn't.
#[derive(Debug, PartialEq, Eq)]
pub enum StepError {
    Refused(Refusal),
    Failed(String),
}

impl StepError {
    pub fn code(&self) -> u8 {
        match self {
            StepError::Refused(_) => REFUSED,
            StepError::Failed(_) => FAILED,
        }
    }
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StepError::Refused(refusal) => refusal.fmt(f),
            StepError::Failed(why) => f.write_str(why),
        }
    }
}

/// Whether the caller is `pkexec` on a user's behalf, with `--package` and one absolute path:
/// root, a `PKEXEC_UID` of digits only, and nothing else. The path.
pub fn check_caller(
    euid: u32,
    pkexec_uid: Option<&OsStr>,
    args: &[OsString],
) -> Result<PathBuf, Refusal> {
    if euid != 0 {
        return Err(Refusal::NotRoot { euid });
    }
    let uid = pkexec_uid.ok_or(Refusal::NoPkexecUid)?;
    if !dev_interface::is_user_id(uid) {
        return Err(Refusal::BadPkexecUid);
    }
    let [flag, file] = args else {
        return Err(Refusal::Arguments { count: args.len() });
    };
    if flag != "--package" || file.is_empty() {
        return Err(Refusal::Arguments { count: args.len() });
    }
    let path = PathBuf::from(file);
    if !path.is_absolute() {
        return Err(Refusal::NotAbsolute { path });
    }
    Ok(path)
}

/// The one `pkgname` a package's `.PKGINFO` names.
pub fn pkgname(pkginfo: &str) -> Result<String, String> {
    let names: Vec<&str> = pkginfo
        .lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(key, _)| key.trim() == "pkgname")
        .map(|(_, value)| value.trim())
        .collect();
    match names.as_slice() {
        [name] if !name.is_empty() => Ok((*name).to_owned()),
        _ => Err(format!(
            "its .PKGINFO has {} pkgname lines, not one",
            names.len()
        )),
    }
}

/// `file`, which must be a plain file and not a link, copied into `stage`, a folder this makes
/// that only root can reach, so nothing can change the copy between its check and its install.
/// The file is checked as opened: the file opened must be the one whose kind was checked. A stage
/// that a killed step left goes first.
pub fn take_package(file: &Path, stage: &Path) -> Result<PathBuf, StepError> {
    let refused = |why: String| {
        StepError::Refused(Refusal::NotAFile {
            path: file.to_owned(),
            why,
        })
    };
    let before = fs::symlink_metadata(file).map_err(|e| refused(e.to_string()))?;
    let kind = before.file_type();
    if kind.is_symlink() {
        return Err(refused("a link, not the package file itself".into()));
    }
    if kind.is_dir() {
        return Err(refused("a folder, not a file".into()));
    }
    if !kind.is_file() {
        return Err(refused("not a plain file".into()));
    }
    let mut source = File::open(file).map_err(|e| refused(e.to_string()))?;
    let opened = source.metadata().map_err(|e| refused(e.to_string()))?;
    if (opened.dev(), opened.ino()) != (before.dev(), before.ino()) {
        return Err(refused("it changed while it was opened".into()));
    }
    let failed = |e: io::Error| StepError::Failed(format!("{}: {e}", stage.display()));
    match fs::remove_dir_all(stage) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(failed(e)),
    }
    DirBuilder::new()
        .mode(0o700)
        .create(stage)
        .map_err(failed)?;
    let copy = stage.join(COPY);
    let mut target = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&copy)
        .map_err(failed)?;
    io::copy(&mut source, &mut target).map_err(failed)?;
    Ok(copy)
}

/// How a command ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ran {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

impl Ran {
    /// Its output, or why it failed, with `what` it was.
    fn check(self, what: &str) -> Result<String, String> {
        if self.ok {
            Ok(self.stdout)
        } else {
            let said = if self.stderr.trim().is_empty() {
                self.stdout.trim()
            } else {
                self.stderr.trim()
            };
            Err(format!("{what} failed: {said}"))
        }
    }
}

/// What the step runs.
pub trait System {
    /// `program` with `args`, and how it ended; an error when it can't start.
    fn run(&self, program: &Path, args: &[&OsStr]) -> Result<Ran, String>;
}

/// The PC's programs, each with an emptied environment but `PKEXEC_UID`, which `odc-dev`'s root
/// steps and `opendeepcool-boot` require, no input, and `/` as their folder.
pub struct RealSystem {
    pub pkexec_uid: OsString,
}

impl System for RealSystem {
    fn run(&self, program: &Path, args: &[&OsStr]) -> Result<Ran, String> {
        let out = Command::new(program)
            .args(args)
            .env_clear()
            .env("PKEXEC_UID", &self.pkexec_uid)
            .current_dir("/")
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("{}: {e}", program.display()))?;
        Ok(Ran {
            ok: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
}

/// The system the checks read: `/` on the PC, or a test's tree, and who owns root's files there:
/// user and group 0 on the PC, the test's own in a tree.
#[derive(Clone, Debug)]
pub struct Tree {
    pub root: PathBuf,
    pub root_ids: (u32, u32),
}

impl Tree {
    pub fn system() -> Tree {
        Tree {
            root: PathBuf::from("/"),
            root_ids: (0, 0),
        }
    }

    /// `path`, an absolute path on the PC such as `/etc/group`, in this tree.
    fn path(&self, path: &str) -> PathBuf {
        self.root.join(path.trim_start_matches('/'))
    }
}

/// Whether anything is at `path`, a link that leads nowhere included.
fn there(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

/// Every link to one of the package's units in a `.wants` or `.requires` folder of systemd's
/// system and user folders, in `/etc` and in `/run`: from turning OpenDeepCool on, which FILES.md
/// lists, or made by hand (`systemctl add-wants`, `enable --runtime`).
fn unit_links(tree: &Tree) -> Vec<String> {
    let mut links = Vec::new();
    for base in [
        "/etc/systemd/system",
        "/etc/systemd/user",
        "/run/systemd/system",
        "/run/systemd/user",
    ] {
        let Ok(entries) = fs::read_dir(tree.path(base)) else {
            continue;
        };
        let mut folders: Vec<String> = entries
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|name| name.ends_with(".wants") || name.ends_with(".requires"))
            .collect();
        folders.sort();
        for folder in folders {
            for unit in [SERVICE, GPU_RANK, HELPER] {
                let link = format!("{base}/{folder}/{unit}");
                if there(&tree.path(&link)) {
                    links.push(link);
                }
            }
        }
    }
    links
}

/// Every file an administrator can make under OpenDeepCool's names where the system reads it in
/// front of, or beside, the package's own (FILES.md, Made by an administrator under OpenDeepCool's
/// names), which the removal deletes too (owner, 2026-11-11).
pub fn admin_files() -> Vec<String> {
    let mut paths = Vec::new();
    for dir in ["/etc", "/run"] {
        for unit in [SERVICE, GPU_RANK] {
            paths.push(format!("{dir}/systemd/system/{unit}"));
            paths.push(format!("{dir}/systemd/system/{unit}.d"));
            paths.push(format!("{dir}/systemd/system.control/{unit}.d"));
        }
        paths.push(format!("{dir}/systemd/user/{HELPER}"));
        paths.push(format!("{dir}/systemd/user/{HELPER}.d"));
        paths.push(format!("{dir}/sysusers.d/{PACKAGE}.conf"));
        paths.push(format!("{dir}/udev/rules.d/70-{PACKAGE}.rules"));
        paths.push(format!("{dir}/polkit-1/actions/{BUS_NAME}.policy"));
    }
    // D-Bus and pacman read no folder in /run.
    paths.push(format!("/etc/dbus-1/system.d/{BUS_NAME}.conf"));
    paths.push(format!("/etc/pacman.d/hooks/{PACKAGE}-restart.hook"));
    paths
}

/// Whether `file`, `/etc/passwd` or `/etc/group`, has an entry named `name`.
fn has_entry(tree: &Tree, file: &str, name: &str) -> bool {
    fs::read_to_string(tree.path(file)).is_ok_and(|text| {
        text.lines()
            .any(|line| line.split(':').next() == Some(name))
    })
}

/// What is left of the package after `pacman -R`, each said, so nothing is the answer:
/// - each file of `files`, the removed package's own list (`pacman -Qlq`), and each of its folders
///   that no other package owns (`owned` says whether one does);
/// - every link to its units (`unit_links`), and every administrator's file under its names
///   (`admin_files`);
/// - its account and group;
/// - its state folder, `/var/lib/opendeepcool`;
/// - the cooler's node, which must be the kernel's root:root 0600 again (ARL-02);
/// - each `package-*` energy counter, whose group must be root's again, without the group's read.
pub fn leftovers(tree: &Tree, files: &[String], owned: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    for path in files {
        if !there(&tree.path(path)) {
            continue;
        }
        if path.ends_with('/') {
            if !owned(path) {
                found.push(format!(
                    "{path} is still there, and no other package owns it"
                ));
            }
        } else {
            found.push(format!("{path} is still there"));
        }
    }
    for link in unit_links(tree) {
        found.push(format!("{link} is still there"));
    }
    for path in admin_files() {
        if there(&tree.path(&path)) {
            found.push(format!("{path} is still there"));
        }
    }
    for (file, kind) in [("/etc/passwd", "account"), ("/etc/group", "group")] {
        if has_entry(tree, file, PACKAGE) {
            found.push(format!("the {kind} {PACKAGE} is still in {file}"));
        }
    }
    let state = format!("/var/lib/{PACKAGE}");
    if there(&tree.path(&state)) {
        found.push(format!("{state} is still there"));
    }
    let (uid, gid) = tree.root_ids;
    let connector = HidrawConnector::new(tree.path("/sys"), tree.path("/dev"));
    match connector.find() {
        Ok(Some(node)) => match fs::metadata(&node.dev) {
            Ok(meta) if meta.uid() == uid && meta.gid() == gid && meta.mode() & 0o7777 == 0o600 => {
            }
            Ok(meta) => found.push(format!(
                "the cooler's node {} is {}:{} {:04o}, not the kernel's root:root 0600",
                node.name,
                meta.uid(),
                meta.gid(),
                meta.mode() & 0o7777
            )),
            // Unplugged meanwhile: nothing of the package is on it.
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => found.push(format!("the cooler's node {}: {e}", node.name)),
        },
        Ok(None) => {}
        Err(e) => found.push(format!(
            "the cooler's node: {}: {}",
            e.path.display(),
            e.error
        )),
    }
    found.extend(power_counters(tree));
    found
}

/// Each `package-*` zone's energy counter of the intel-rapl control type, the ones the udev rule
/// gives the group (AMD CPUs use it too), whose group isn't root's or that the group may read.
fn power_counters(tree: &Tree) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(tree.path("/sys/class/powercap")) else {
        return found;
    };
    let mut zones: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("intel-rapl:"))
        .map(|e| e.path())
        .collect();
    zones.sort();
    for zone in zones {
        let package = fs::read_to_string(zone.join("name"))
            .is_ok_and(|name| name.trim().starts_with("package-"));
        if !package {
            continue;
        }
        let energy = zone.join("energy_uj");
        let Ok(meta) = fs::metadata(&energy) else {
            continue;
        };
        if meta.gid() != tree.root_ids.1 || meta.mode() & 0o040 != 0 {
            found.push(format!(
                "{} is group {} and {:04o}: not root's group alone again",
                energy.display(),
                meta.gid(),
                meta.mode() & 0o7777
            ));
        }
    }
    found
}

/// What is on once the package is installed again, each said, so nothing is the answer: a link to
/// one of its units, its state folder, or its service, which `systemctl is-active` says is
/// `active` (anything but `inactive`).
pub fn anything_on(tree: &Tree, active: &str) -> Vec<String> {
    let mut on: Vec<String> = unit_links(tree)
        .into_iter()
        .map(|link| format!("{link} is there"))
        .collect();
    let state = format!("/var/lib/{PACKAGE}");
    if there(&tree.path(&state)) {
        on.push(format!("{state} is there"));
    }
    if active != "inactive" {
        on.push(format!("{SERVICE} is {active}"));
    }
    on
}

/// Where the step finds what it uses.
#[derive(Clone, Debug)]
pub struct Paths {
    pub tree: Tree,
    /// The folder the package file is copied into.
    pub stage: PathBuf,
    /// `odc-dev`, built beside this program.
    pub odc_dev: PathBuf,
    /// The checkout, whose reconnect rule the test access installs.
    pub repo: PathBuf,
    /// The dev setup's manifest: the test access is there when it is.
    pub manifest: PathBuf,
}

impl Paths {
    /// The PC's, with `odc-dev` in `bin`, this program's own folder.
    pub fn system(bin: &Path) -> Paths {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        Paths {
            tree: Tree::system(),
            stage: PathBuf::from(STAGE),
            odc_dev: bin.join("odc-dev"),
            repo: repo.canonicalize().unwrap_or(repo),
            manifest: PathBuf::from(odc_manifest::PATH),
        }
    }
}

/// The step: the package file taken and checked, then each part in order, each reported on `out`;
/// the first that fails stops it, and its line says what the PC holds then. The copy goes however
/// it ends.
pub fn step(
    system: &dyn System,
    paths: &Paths,
    file: &Path,
    out: &mut dyn Write,
) -> Result<(), StepError> {
    let package = take_package(file, &paths.stage)?;
    let result = checked_parts(system, paths, file, &package, out);
    match fs::remove_dir_all(&paths.stage) {
        Ok(()) => result,
        Err(e) if e.kind() == io::ErrorKind::NotFound => result,
        Err(e) => result.and(Err(StepError::Failed(format!(
            "{}: {e}",
            paths.stage.display()
        )))),
    }
}

/// The refusals that need the copy and the PC, then the parts.
fn checked_parts(
    system: &dyn System,
    paths: &Paths,
    file: &Path,
    package: &Path,
    out: &mut dyn Write,
) -> Result<(), StepError> {
    let not_ours = |why: String| {
        StepError::Refused(Refusal::NotThePackage {
            path: file.to_owned(),
            why,
        })
    };
    let pkginfo = system
        .run(
            Path::new(BSDTAR),
            &[
                OsStr::new("-xOf"),
                package.as_os_str(),
                OsStr::new(".PKGINFO"),
            ],
        )
        .map_err(StepError::Failed)?
        .check("bsdtar")
        .map_err(not_ours)?;
    let name = pkgname(&pkginfo).map_err(not_ours)?;
    if name != PACKAGE {
        return Err(not_ours(format!("its .PKGINFO's pkgname is {name}")));
    }
    let files: Vec<String> = system
        .run(
            Path::new(PACMAN),
            &[OsStr::new("-Qlq"), OsStr::new(PACKAGE)],
        )
        .map_err(StepError::Failed)?
        .check("pacman -Qlq")
        .map_err(|why| StepError::Refused(Refusal::NotInstalled { why }))?
        .lines()
        .map(str::to_owned)
        .collect();
    parts(system, paths, package, &files, out)
}

/// One part's line on `out`: `ok <part> <note>`, or `FAILED <part> <why>` with what the PC holds.
fn report(
    system: &dyn System,
    paths: &Paths,
    out: &mut dyn Write,
    part: &str,
    result: Result<String, String>,
) -> Result<(), StepError> {
    let line = match &result {
        Ok(note) => format!("ok {part} {note}"),
        Err(why) => format!(
            "FAILED {part} {why}; the PC holds: {}",
            holds(system, paths)
        ),
    };
    writeln!(out, "{line}")
        .and_then(|()| out.flush())
        .map_err(|e| StepError::Failed(format!("telling the run: {e}")))?;
    result
        .map(drop)
        .map_err(|why| StepError::Failed(format!("{part}: {why}")))
}

/// The package's version installed, the service's state and whether it starts at boot, and
/// whether the test access is there.
fn holds(system: &dyn System, paths: &Paths) -> String {
    let said = |program: &str, args: &[&str]| {
        let args: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        match system.run(Path::new(program), &args) {
            Ok(ran) => {
                let text = if ran.stdout.trim().is_empty() {
                    ran.stderr
                } else {
                    ran.stdout
                };
                text.trim().to_owned()
            }
            Err(e) => e,
        }
    };
    format!(
        "package: {}; {SERVICE}: {}, at boot {}; test access: {}",
        said(PACMAN, &["-Q", PACKAGE]),
        said(SYSTEMCTL, &["is-active", SERVICE]),
        said(SYSTEMCTL, &["is-enabled", SERVICE]),
        if there(&paths.manifest) { "on" } else { "off" }
    )
}

fn parts(
    system: &dyn System,
    paths: &Paths,
    package: &Path,
    files: &[String],
    out: &mut dyn Write,
) -> Result<(), StepError> {
    let run = |program: &Path, args: &[&str], what: &str| -> Result<String, String> {
        let args: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        system.run(program, &args)?.check(what)
    };
    let access = there(&paths.manifest);
    let odc_dev = paths.odc_dev.as_path();
    report(
        system,
        paths,
        out,
        "test_access_off",
        if access {
            run(odc_dev, &["remove-root"], "odc-dev remove-root")
                .map(|_| "taken away by odc-dev's own teardown step".to_owned())
        } else {
            Ok("there was none".to_owned())
        },
    )?;
    report(
        system,
        paths,
        out,
        "uninstall",
        run(
            Path::new(PACMAN),
            &["-R", "--noconfirm", PACKAGE],
            "pacman -R",
        )
        .map(|_| format!("pacman -R {PACKAGE}, its {} paths kept first", files.len())),
    )?;
    let owned = |folder: &str| {
        system
            .run(Path::new(PACMAN), &[OsStr::new("-Qoq"), OsStr::new(folder)])
            .is_ok_and(|ran| ran.ok)
    };
    let left = leftovers(&paths.tree, files, &owned);
    report(
        system,
        paths,
        out,
        "nothing_left",
        if left.is_empty() {
            Ok(format!(
                "none of its {} paths, no link, account, group, state folder or administrator's \
                 file, the cooler's node and the power counters root's again",
                files.len()
            ))
        } else {
            Err(left.join("; "))
        },
    )?;
    let package = package.to_string_lossy();
    report(
        system,
        paths,
        out,
        "install",
        run(
            Path::new(PACMAN),
            &["-U", "--noconfirm", &package],
            "pacman -U",
        )
        .map(|_| "pacman -U of the file's copy".to_owned()),
    )?;
    let active = system
        .run(
            Path::new(SYSTEMCTL),
            &[OsStr::new("is-active"), OsStr::new(SERVICE)],
        )
        .map(|ran| ran.stdout.trim().to_owned());
    report(
        system,
        paths,
        out,
        "nothing_on",
        active.and_then(|active| {
            let on = anything_on(&paths.tree, &active);
            if on.is_empty() {
                Ok("no link to its units, no state folder, the service inactive".to_owned())
            } else {
                Err(on.join("; "))
            }
        }),
    )?;
    report(
        system,
        paths,
        out,
        "turned_on",
        run(Path::new(BOOT), &["on"], "opendeepcool-boot on").map(|said| said.trim().to_owned()),
    )?;
    report(
        system,
        paths,
        out,
        "service_active",
        active_within(system, ACTIVE_WITHIN),
    )?;
    report(
        system,
        paths,
        out,
        "test_access_on",
        if access {
            let repo = paths.repo.to_string_lossy();
            run(
                odc_dev,
                &["test-access-root", "--repo", &repo],
                "odc-dev test-access-root",
            )
            .map(|_| {
                "given back by odc-dev's own step: the group's membership takes effect at the \
                 next login"
                    .to_owned()
            })
        } else {
            Ok("left off, as it was".to_owned())
        },
    )
}

/// Whether the service is active within `limit`, asked every 200 ms.
fn active_within(system: &dyn System, limit: Duration) -> Result<String, String> {
    let start = Instant::now();
    loop {
        let ran = system.run(
            Path::new(SYSTEMCTL),
            &[OsStr::new("is-active"), OsStr::new(SERVICE)],
        )?;
        let word = ran.stdout.trim().to_owned();
        if word == "active" {
            return Ok(format!(
                "{SERVICE} active after {} ms",
                start.elapsed().as_millis()
            ));
        }
        if start.elapsed() >= limit {
            return Err(format!(
                "{SERVICE} is {word}, not active, after {} s",
                limit.as_secs()
            ));
        }
        thread::sleep(Duration::from_millis(200));
    }
}

/// The step as a process: the checks of the caller, then [`step`] on the PC, with the exit code
/// `main` returns.
pub fn root_main(args: &[OsString]) -> u8 {
    let euid = fs::read_to_string("/proc/self/status")
        .ok()
        .as_deref()
        .and_then(effective_uid);
    let Some(euid) = euid else {
        eprintln!("odc-e2e: /proc/self/status gives no effective user ID: refused");
        return REFUSED;
    };
    let pkexec_uid = std::env::var_os("PKEXEC_UID");
    let file = match check_caller(euid, pkexec_uid.as_deref(), args) {
        Ok(file) => file,
        Err(refusal) => {
            eprintln!("odc-e2e {ROOT_STEP}: {refusal}");
            return REFUSED;
        }
    };
    let bin = match std::env::current_exe() {
        Ok(me) => me.parent().map(Path::to_owned).unwrap_or_default(),
        Err(e) => {
            eprintln!("odc-e2e {ROOT_STEP}: this program's path: {e}");
            return FAILED;
        }
    };
    let system = RealSystem {
        pkexec_uid: pkexec_uid.unwrap_or_default(),
    };
    match step(
        &system,
        &Paths::system(&bin),
        &file,
        &mut io::stdout().lock(),
    ) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("odc-e2e {ROOT_STEP}: {e}");
            e.code()
        }
    }
}

/// Each process of the owner's but this one that holds `node` open, by its ID and name: a test
/// program or the research rig. Another account's processes, the service's among them, can't be
/// read, and are left out.
pub fn holders(proc: &Path, node: &Path, me: u32) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(proc) else {
        return found;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == me {
            continue;
        }
        let Ok(fds) = fs::read_dir(entry.path().join("fd")) else {
            continue;
        };
        let holds = fds
            .flatten()
            .any(|fd| fs::read_link(fd.path()).is_ok_and(|target| target == node));
        if holds {
            let name = fs::read_to_string(entry.path().join("comm")).unwrap_or_default();
            found.push(format!("{pid} ({})", name.trim()));
        }
    }
    found.sort();
    found
}

/// A file's `.PKGINFO`, read as the owner.
fn pkginfo_of(file: &Path) -> Result<String, String> {
    let out = Command::new(BSDTAR)
        .arg("-xOf")
        .arg(file)
        .arg(".PKGINFO")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{BSDTAR}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "bsdtar: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// The service's main interface on the system bus, from this process's own connection.
fn proxy() -> Result<OpenDeepCoolProxy<'static>, String> {
    zbus::block_on(async {
        let conn = zbus::Connection::system()
            .await
            .map_err(|e| format!("the system bus: {e}"))?;
        OpenDeepCoolProxy::new(&conn)
            .await
            .map_err(|e| e.to_string())
    })
}

/// The service's state.
fn state() -> Result<State, String> {
    let proxy = proxy()?;
    let dict = zbus::block_on(proxy.get_state()).map_err(|e| format!("GetState: {e}"))?;
    State::from_dict(&dict).map_err(|e| format!("GetState: {e:?}"))
}

/// The refusals before the password, as the owner, and the settings kept: the package installed,
/// its service connected to the cooler, no other program of the owner's holding the cooler, and
/// `package` an OpenDeepCool package. The file's absolute path, the settings, and a note.
fn before(roots: &Roots, package: &Path) -> Result<(PathBuf, State, String), String> {
    let file = package
        .canonicalize()
        .map_err(|e| format!("{}: {e}", package.display()))?;
    if !fs::metadata(&file).is_ok_and(|m| m.is_file()) {
        return Err(format!("{}: not a plain file", file.display()));
    }
    let name = pkgname(&pkginfo_of(&file)?).map_err(|e| format!("{}: {e}", file.display()))?;
    if name != PACKAGE {
        return Err(format!(
            "{}: its .PKGINFO's pkgname is {name}, not {PACKAGE}",
            file.display()
        ));
    }
    let installed = Command::new(PACMAN)
        .args(["-Q", PACKAGE])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{PACMAN}: {e}"))?;
    if !installed.status.success() {
        return Err(format!(
            "the package {PACKAGE} isn't installed: the fresh install starts from it"
        ));
    }
    let kept = state()?;
    if kept.cooler_state != Some(CoolerState::Connected) {
        return Err(format!(
            "the service's cooler is {:?}, not connected: a test session or a missing cooler",
            kept.cooler_state
        ));
    }
    let node = HidrawConnector::new(&roots.sysfs, &roots.dev)
        .find()
        .map_err(|e| format!("the cooler's node: {}: {}", e.path.display(), e.error))?
        .ok_or("no cooler's node, though the service is connected")?;
    let held = holders(&roots.proc, &node.dev, std::process::id());
    if !held.is_empty() {
        return Err(format!(
            "{} is open in {}: end them first (the research rig or a test)",
            node.dev.display(),
            held.join(", ")
        ));
    }
    let note = format!(
        "{} installed, the cooler connected and held by the service alone, {} an OpenDeepCool \
         package; the settings kept",
        String::from_utf8_lossy(&installed.stdout).trim(),
        file.display()
    );
    Ok((file, kept, note))
}

/// Builds `odc-dev` with this program's profile, next to it: the root step runs it.
fn build_odc_dev() -> Result<String, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut command = Command::new(cargo);
    command
        .args(["build", "--quiet", "-p", "odc-dev"])
        .current_dir(&workspace);
    if !cfg!(debug_assertions) {
        command.arg("--release");
    }
    let status = command
        .status()
        .map_err(|e| format!("cargo can't start: {e}"))?;
    if status.success() {
        Ok("odc-dev built beside this program".to_owned())
    } else {
        Err(format!("building odc-dev failed: {status}"))
    }
}

/// The root step through `pkexec`, each of its parts made one of this run's checks. Whether it
/// ended well.
fn root_step(file: &Path, summary: &mut Summary) -> bool {
    let me = match std::env::current_exe() {
        Ok(me) => me,
        Err(e) => {
            summary.check(
                "fresh_install_root_step",
                Err(format!("this program's path: {e}")),
            );
            return false;
        }
    };
    println!(
        "odc-e2e will, through pkexec, take the test access away, remove {PACKAGE}, check that \
         nothing of it is left, install {} afresh, check that nothing is on, turn it on as the \
         app's switch does, and give the test access back: one password.",
        file.display()
    );
    let child = Command::new(PKEXEC)
        .arg("--disable-internal-agent")
        .arg(&me)
        .arg(ROOT_STEP)
        .arg("--package")
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(e) => {
            summary.check("fresh_install_root_step", Err(format!("{PKEXEC}: {e}")));
            return false;
        }
    };
    let mut failed = false;
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(rest) = line.strip_prefix("ok ") {
                let (part, note) = rest.split_once(' ').unwrap_or((rest, ""));
                summary.check(&format!("fresh_install_{part}"), Ok(note.to_owned()));
            } else if let Some(rest) = line.strip_prefix("FAILED ") {
                let (part, why) = rest.split_once(' ').unwrap_or((rest, ""));
                summary.check(&format!("fresh_install_{part}"), Err(why.to_owned()));
                failed = true;
            } else {
                println!("{line}");
            }
        }
    }
    match child.wait() {
        Ok(status) if status.success() => !failed,
        Ok(status) => {
            if !failed {
                summary.check(
                    "fresh_install_root_step",
                    Err(dev_interface::describe(status)),
                );
            }
            false
        }
        Err(e) => {
            summary.check(
                "fresh_install_root_step",
                Err(format!("waiting for the step: {e}")),
            );
            false
        }
    }
}

/// `systemctl --user` in this session.
fn user_systemctl(args: &[&str]) -> Result<String, String> {
    let out = Command::new(SYSTEMCTL)
        .arg("--user")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{SYSTEMCTL}: {e}"))?;
    let said = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if out.status.success() {
        Ok(said)
    } else {
        Err(format!(
            "systemctl --user {}: {}",
            args.join(" "),
            if said.is_empty() {
                String::from_utf8_lossy(&out.stderr).trim().to_owned()
            } else {
                said
            }
        ))
    }
}

/// After the step, as the owner: the sound helper started in this session, as the switch does;
/// the cooler connected; the kept settings set again until the service takes them all, and
/// `GetState` holding them; the helper active.
fn after(kept: &State) -> Result<String, String> {
    user_systemctl(&["start", HELPER])?;
    let start = Instant::now();
    let mut tries = 0;
    loop {
        tries += 1;
        let connected = state().is_ok_and(|s| s.cooler_state == Some(CoolerState::Connected));
        let refused = if connected {
            set_settings(&proxy()?, kept)
        } else {
            vec!["the cooler isn't connected yet".to_owned()]
        };
        if refused.is_empty() {
            break;
        }
        if start.elapsed() >= READY_WITHIN {
            return Err(format!(
                "after {} s: {}",
                READY_WITHIN.as_secs(),
                refused.join("; ")
            ));
        }
        thread::sleep(Duration::from_secs(1));
    }
    let now = settings_of(&state()?);
    let wanted = settings_of(kept);
    if now != wanted {
        return Err(format!("the settings are {now:?}, not the kept {wanted:?}"));
    }
    let helper = user_systemctl(&["is-active", HELPER])?;
    Ok(format!(
        "{HELPER} {helper} in this session, the cooler connected, the kept settings set again \
         ({tries} tries in {} ms) and GetState holding them; the test access is complete at the \
         next login",
        start.elapsed().as_millis()
    ))
}

/// The fresh install (`--only fresh-install --package <file>`).
pub fn run(roots: &Roots, package: &Path, summary: &mut Summary) {
    let (file, kept) = match before(roots, package) {
        Ok((file, kept, note)) => {
            summary.check("fresh_install_before", Ok(note));
            (file, kept)
        }
        Err(e) => {
            summary.check("fresh_install_before", Err(e));
            return;
        }
    };
    summary.mode(Capability::Lp360, Mode::Real);
    match build_odc_dev() {
        Ok(note) => summary.check("fresh_install_build", Ok(note)),
        Err(e) => {
            summary.check("fresh_install_build", Err(e));
            return;
        }
    }
    if root_step(&file, summary) {
        summary.check("fresh_install_after", after(&kept));
    }
}
