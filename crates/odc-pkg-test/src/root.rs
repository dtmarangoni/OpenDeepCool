//! The rootless throwaway root (Phase 11 plan, Task 5; spike, 2026-10-25): built with
//! `pacstrap -N`, entered with `arch-chroot -N`, never booted. Its files belong to this account's
//! subordinate IDs, so reading or removing all of them happens inside the same user namespace,
//! through `unshare` with `pacstrap`'s own mapping, where this program runs again as root.
//!
//! Two things `arch-chroot -N` does are put right here (arch-install-scripts 31, read
//! 2026-11-11):
//! - it binds the host's `resolv.conf` before bind-mounting the root on itself, which hides that
//!   bind, so the root gets the host's resolver in its own `/etc/resolv.conf` when it's built;
//! - it mounts `/proc` for its first PID namespace and runs the command in a second one, so a
//!   process's own PID isn't in `/proc`. The build user's commands first mount a `/proc` of
//!   their own (a test that checks `/proc/<pid>` failed in `check()` until then), and get
//!   `/run/systemd`, which every running system has and `systemd-analyze` needs.
//!
//! Every command gets `SYSTEMD_IN_CHROOT=1`, systemd's own override of its chroot check, so
//! pacman's hooks and the scriptlets act as in a chroot. A fresh `/proc` would otherwise hide it:
//! its PID 1 is inside the root. `sudo` keeps it for the build user's `makepkg -si`.
//!
//! `pacstrap -c` reads the host's package cache, which the user namespace can't write, so the
//! packages it lacks go into a cache of this run's own beside the root, never into `/tmp`, where
//! libalpm put them before (Phase 12 Arch review, ARL-15).

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::snapshot::{self, Snapshot};

/// The build user inside the root, who runs `makepkg`, as a user does.
pub const BUILDER: &str = "builder";
pub const BUILDER_HOME: &str = "/home/builder";

/// `pacstrap`'s and `arch-chroot`'s own mapping: this account as root, its first block of
/// subordinate IDs from 1.
const UNSHARE: [&str; 5] = ["--map-auto", "--map-root-user", "--setuid", "0", "--setgid"];

/// A command's result, with both outputs as text.
pub struct Ran {
    pub ok: bool,
    pub code: String,
    pub stdout: String,
    pub stderr: String,
}

impl Ran {
    fn from(output: std::io::Result<Output>, what: &str) -> Ran {
        match output {
            Ok(out) => Ran {
                ok: out.status.success(),
                code: out.status.to_string(),
                stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            },
            Err(e) => Ran {
                ok: false,
                code: format!("{what} can't start: {e}"),
                stdout: String::new(),
                stderr: String::new(),
            },
        }
    }

    /// Both outputs, without `arch-chroot`'s two lines about its own mounts: the root isn't a
    /// mount point until `-N` binds it, and the `resolv.conf` it couldn't unmount.
    pub fn said(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
            .lines()
            .filter(|line| !line.contains("is not a mountpoint") && !line.contains("resolv.conf"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// `Ok` with the output, or an error naming `what`, its exit status and the output's end.
    pub fn check(self, what: &str) -> Result<Ran, String> {
        if self.ok {
            Ok(self)
        } else {
            let said = self.said();
            let tail: Vec<&str> = said.lines().rev().take(15).collect();
            let tail: Vec<&str> = tail.into_iter().rev().collect();
            Err(format!("{what}: {}\n{}", self.code, tail.join("\n")))
        }
    }
}

pub struct Root {
    /// The root's folder, absolute.
    pub dir: PathBuf,
    /// This program, run again inside the user namespace.
    me: PathBuf,
}

impl Root {
    pub fn new(dir: &Path) -> Result<Root, String> {
        let me = std::env::current_exe().map_err(|e| format!("this program's path: {e}"))?;
        Ok(Root {
            dir: dir.to_owned(),
            me,
        })
    }

    /// A path inside the root, from the root's own view (`/etc/passwd`).
    pub fn path(&self, inside: &str) -> PathBuf {
        self.dir.join(inside.trim_start_matches('/'))
    }

    /// This run's own package cache, beside the root, which the cleanup removes with it.
    pub fn cache(&self) -> PathBuf {
        self.dir.parent().unwrap_or(&self.dir).join("cache")
    }

    /// Builds the root with `pacstrap -N`, with `packages`, from the host's package cache where
    /// it can and into this run's own cache otherwise (`pacman_conf`), then gives it the host's
    /// resolver. Its exit status can't tell a failure, so its output is read (`pacstrap_said`);
    /// pacman runs in the C locale, so the lines read from it are the same on every PC.
    pub fn build(&self, packages: &[String]) -> Result<Ran, String> {
        fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        let config = self.pacman_config()?;
        let ran = Ran::from(
            Command::new("pacstrap")
                .args(["-N", "-c", "-C"])
                .arg(&config)
                .arg(&self.dir)
                .args(packages)
                .env("LC_ALL", "C")
                .output(),
            "pacstrap",
        )
        .check("pacstrap -N -c")?;
        pacstrap_said(&ran)?;
        let resolver =
            fs::read("/etc/resolv.conf").map_err(|e| format!("/etc/resolv.conf: {e}"))?;
        let inside = self.path("/etc/resolv.conf");
        // A link in the root would point into the root's own /run, empty here.
        let _ = fs::remove_file(&inside);
        fs::write(&inside, resolver).map_err(|e| format!("{}: {e}", inside.display()))?;
        Ok(ran)
    }

    /// Writes `pacstrap`'s pacman configuration beside the root (`pacman_conf`), with the host's
    /// own and this run's cache, and returns its path once pacman reads this run's cache first.
    fn pacman_config(&self) -> Result<PathBuf, String> {
        let cache = self.cache();
        fs::create_dir_all(&cache).map_err(|e| format!("{}: {e}", cache.display()))?;
        let host = fs::read_to_string(HOST_CONFIG).map_err(|e| format!("{HOST_CONFIG}: {e}"))?;
        let text = pacman_conf(&host, &cache, &cache_dirs(None)?)?;
        let config = self.dir.parent().unwrap_or(&self.dir).join("pacman.conf");
        fs::write(&config, text).map_err(|e| format!("{}: {e}", config.display()))?;
        let read = cache_dirs(Some(&config))?;
        let first = format!("{}/", cache.display());
        if read.first() == Some(&first) {
            Ok(config)
        } else {
            Err(format!(
                "{}: pacman reads the caches {read:?}, not {first} first",
                config.display()
            ))
        }
    }

    fn chroot(&self, argv: &[&OsStr]) -> Ran {
        let mut command = Command::new("arch-chroot");
        command.arg("-N").arg(&self.dir).args(argv);
        Ran::from(command.output(), "arch-chroot")
    }

    /// `argv` as root inside the root, with an environment of `env`, `PATH` and the chroot
    /// override only.
    pub fn root<S: AsRef<OsStr>>(&self, argv: &[S], env: &[(&str, &str)]) -> Ran {
        let mut full: Vec<std::ffi::OsString> = vec!["/usr/bin/env".into(), "-i".into()];
        full.push("PATH=/usr/bin".into());
        full.push("SYSTEMD_IN_CHROOT=1".into());
        for (key, value) in env {
            full.push(format!("{key}={value}").into());
        }
        full.extend(argv.iter().map(|a| a.as_ref().to_owned()));
        let refs: Vec<&OsStr> = full.iter().map(|a| a.as_os_str()).collect();
        self.chroot(&refs)
    }

    /// `argv` as the build user, in folder `dir` of the root, with an environment of its home,
    /// `PATH`, `LANG` and `env`, as a login gives it.
    pub fn builder<S: AsRef<OsStr>>(&self, dir: &str, argv: &[S], env: &[(&str, &str)]) -> Ran {
        let mut full: Vec<std::ffi::OsString> = [
            "/usr/bin/sh",
            "-c",
            "mount -t proc -o nosuid,nodev,noexec proc /proc && mkdir -p /run/systemd && exec \"$@\"",
            "sh",
            "/usr/bin/setpriv",
            &format!("--reuid={BUILDER}"),
            &format!("--regid={BUILDER}"),
            "--init-groups",
            "--reset-env",
            "/usr/bin/env",
            "-i",
            "-C",
            dir,
            &format!("HOME={BUILDER_HOME}"),
            &format!("USER={BUILDER}"),
            &format!("LOGNAME={BUILDER}"),
            "PATH=/usr/bin",
            "LANG=C.UTF-8",
            "SYSTEMD_IN_CHROOT=1",
        ]
        .iter()
        .map(Into::into)
        .collect();
        for (key, value) in env {
            full.push(format!("{key}={value}").into());
        }
        full.extend(argv.iter().map(|a| a.as_ref().to_owned()));
        let refs: Vec<&OsStr> = full.iter().map(|a| a.as_os_str()).collect();
        self.chroot(&refs)
    }

    /// This program again, as root of the user namespace that owns the root's files.
    fn inside(&self, args: &[&OsStr]) -> Ran {
        Ran::from(
            Command::new("unshare")
                .args(UNSHARE)
                .arg("0")
                .arg("--")
                .arg(&self.me)
                .args(args)
                .output(),
            "unshare",
        )
    }

    /// Every path of the root, the subtrees in `skip` left out (`snapshot::take`).
    pub fn snapshot(&self, skip: &[&str]) -> Result<Snapshot, String> {
        let out = self.dir.parent().unwrap_or(&self.dir).join("snapshot.txt");
        let mut args: Vec<&OsStr> = vec![
            OsStr::new("--snapshot"),
            self.dir.as_os_str(),
            out.as_os_str(),
        ];
        for path in skip {
            args.push(OsStr::new("--skip"));
            args.push(OsStr::new(path));
        }
        self.inside(&args).check("the snapshot")?;
        let text = fs::read_to_string(&out).map_err(|e| format!("{}: {e}", out.display()))?;
        let _ = fs::remove_file(&out);
        snapshot::parse(&text)
    }

    /// Removes `dir`, whatever its files' owners, from inside the user namespace.
    pub fn remove(&self, dir: &Path) -> Result<(), String> {
        if fs::symlink_metadata(dir).is_err() {
            return Ok(());
        }
        self.inside(&[OsStr::new("--remove"), dir.as_os_str()])
            .check(&format!("removing {}", dir.display()))
            .map(|_| ())
    }
}

/// The host's pacman configuration, which `pacstrap` reads unless it's given another.
const HOST_CONFIG: &str = "/etc/pacman.conf";

/// libalpm's warning when no cache folder it can write is listed: it then downloads into `/tmp`
/// (pacman's `lib/libalpm/util.c`, `_alpm_filecache_setup`, read 2026-12-07).
const NO_CACHE: &str = "couldn't find or create package cache";

/// The start of the line pacstrap prints on its error output when it gives up, just before it
/// exits (`error` and `die`, arch-install-scripts 31). With `-N` its exit status doesn't show it:
/// the work runs in a child `bash`, and the script's last command, which removes its copy of the
/// configuration, gives pacstrap's status (read in `/usr/bin/pacstrap`, and seen: 0 after a
/// failed install, 2026-12-07).
const PACSTRAP_ERROR: &str = "==> ERROR:";

/// `Ok` unless pacstrap's error output shows a failure its exit status hides: pacstrap's own
/// error, given with that output's last lines, or libalpm's fallback to `/tmp`. pacstrap and
/// libalpm print both there. The standard output isn't read: pacman passes the packages'
/// scriptlet lines on to it, and the keyring's prints its own `==> ERROR:` in every rootless root,
/// where `pacman-key` has no secret key to sign with, while pacstrap goes on (seen 2026-12-07).
fn pacstrap_said(ran: &Ran) -> Result<(), String> {
    let errors: Vec<&str> = ran.stderr.lines().collect();
    if errors.iter().any(|line| line.starts_with(PACSTRAP_ERROR)) {
        return Err(format!(
            "pacstrap -N -c failed, though it exits 0 then:\n{}",
            errors[errors.len().saturating_sub(15)..].join("\n")
        ));
    }
    if let Some(warning) = errors.iter().find(|line| line.contains(NO_CACHE)) {
        return Err(format!(
            "pacstrap: pacman found no cache it could write and downloaded into /tmp, which this \
             run would leave behind: {warning}"
        ));
    }
    Ok(())
}

/// The pacman configuration `pacstrap` builds the root with: the host's own, `host`, so the root
/// gets the host's repositories and options, behind an `[options]` section that lists `cache`,
/// this run's own cache folder, before `host_caches`, the host's. pacman downloads into the first
/// cache folder it can write (pacman.conf(5), CacheDir), so it downloads into this run's, even
/// where the host's would be writable, and reads the host's for what is there already. The
/// host's cache is root's and can't be written in the user namespace: without a folder of its
/// own, libalpm downloads into `/tmp` and leaves the packages there. pacman splits a `CacheDir`
/// value at each space (`src/pacman/conf.c`, `setrepeatingoption`), so a path with whitespace is
/// refused.
fn pacman_conf(host: &str, cache: &Path, host_caches: &[String]) -> Result<String, String> {
    let cache = cache
        .to_str()
        .filter(|path| !path.chars().any(|c| c.is_whitespace() || c.is_control()))
        .ok_or_else(|| {
            format!(
                "{}: pacman can't name a cache folder whose path has a space or another blank; \
                 move the work folder",
                cache.display()
            )
        })?;
    let mut text = String::from(
        "# odc-pkg-test: pacman downloads into this run's cache, the first, and reads the host's.\n\
         [options]\n",
    );
    for dir in std::iter::once(format!("{cache}/")).chain(host_caches.iter().cloned()) {
        text.push_str(&format!("CacheDir = {dir}\n"));
    }
    text.push('\n');
    text.push_str(host);
    Ok(text)
}

/// The cache folders pacman reads from `config`, or from the host's configuration, in order, as
/// `pacman-conf` prints them.
fn cache_dirs(config: Option<&Path>) -> Result<Vec<String>, String> {
    let mut command = Command::new("pacman-conf");
    if let Some(config) = config {
        command.arg("--config").arg(config);
    }
    let ran = Ran::from(command.arg("CacheDir").output(), "pacman-conf").check("pacman-conf")?;
    Ok(ran.stdout.lines().map(str::to_owned).collect())
}

/// Whether this account can build a rootless root here: the tools, and a user namespace with
/// `pacstrap`'s mapping. `Err` says what's missing.
pub fn usable() -> Result<(), String> {
    for tool in ["pacstrap", "arch-chroot", "unshare", "makepkg", "git"] {
        let found = std::env::var_os("PATH")
            .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(tool).is_file()));
        if !found {
            return Err(format!("{tool} is missing"));
        }
    }
    Ran::from(
        Command::new("unshare")
            .args(UNSHARE)
            .args(["0", "--", "true"])
            .output(),
        "unshare",
    )
    .check("a user namespace with subordinate IDs")
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder for `name` in the build's own `tmp` folder, where `CARGO_TARGET_TMPDIR`
    /// puts the integration tests' files: a unit test's program is
    /// `<target>/<profile>/deps/<name>`.
    fn scratch(name: &str) -> PathBuf {
        let program = std::env::current_exe().expect("the test program's path");
        let target = program.ancestors().nth(3).expect("the build's folder");
        let dir = target.join("tmp").join(format!("odc-pkg-test-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a scratch folder");
        dir
    }

    /// pacman reads this run's cache first, so it downloads there, then the host's, then any the
    /// host's own configuration lists, which follows whole: `pacman-conf`, pacman's own parser,
    /// reads the configuration as `pacstrap` hands it to pacman.
    #[test]
    fn pacman_downloads_into_this_runs_cache_and_reads_the_hosts() {
        let dir = scratch("pacman-conf");
        let cache = dir.join("cache");
        let host = "[options]\nArchitecture = auto\nCacheDir = /srv/made-up/pkg/\n\n\
                    [core]\nServer = https://mirror.invalid/$repo/os/$arch\n";
        let text = pacman_conf(host, &cache, &["/var/cache/pacman/pkg/".to_owned()])
            .expect("a configuration");
        assert!(text.ends_with(host), "{text}");
        let config = dir.join("pacman.conf");
        fs::write(&config, &text).expect("the configuration");
        assert_eq!(
            cache_dirs(Some(&config)).expect("pacman-conf"),
            [
                format!("{}/", cache.display()),
                "/var/cache/pacman/pkg/".to_owned(),
                "/srv/made-up/pkg/".to_owned()
            ]
        );
    }

    /// pacman splits a `CacheDir` value at each space, so a path with a blank is refused, never
    /// split into folders pacman would make.
    #[test]
    fn a_cache_path_with_a_blank_is_refused() {
        for path in [
            "/work folder/cache",
            "/work\tfolder/cache",
            "/work\nfolder/cache",
        ] {
            let refused = pacman_conf("[options]\n", Path::new(path), &[]).expect_err(path);
            assert!(refused.contains("a space or another blank"), "{refused}");
        }
    }

    /// What every rootless `pacstrap -N -c` prints first on its error output: the host's keyring
    /// files only root can read aren't copied, which pacstrap doesn't check (verbatim,
    /// 2026-12-07).
    const KEYRING_COPY: &str = "cp: cannot open '/etc/pacman.d/gnupg/secring.gpg' for reading: Permission denied\n\
         cp: cannot access '/etc/pacman.d/gnupg/private-keys-v1.d': Permission denied\n\
         cp: cannot access '/etc/pacman.d/gnupg/openpgp-revocs.d': Permission denied\n\
         cp: cannot access '/etc/pacman.d/gnupg/crls.d': Permission denied\n";

    /// pacstrap's result, exit status 0, with `stdout` and `stderr` after the keyring's lines.
    fn pacstrap(stdout: &str, stderr: &str) -> Ran {
        Ran {
            ok: true,
            code: "exit status: 0".to_owned(),
            stdout: stdout.to_owned(),
            stderr: format!("{KEYRING_COPY}{stderr}"),
        }
    }

    /// A root built well passes: the keyring's own `==> ERROR:`, which pacman passes on to the
    /// standard output, and the errors pacman reports for that scriptlet and a hook, as a
    /// rootless pacstrap of `archlinux-keyring` printed them (excerpts, verbatim, 2026-12-07).
    #[test]
    fn a_root_pacstrap_built_passes() {
        let ran = pacstrap(
            "==> Creating install root at /work/root\n\
             ==> Installing packages to /work/root\n\
             :: Synchronizing package databases...\n\
             installing archlinux-keyring...\n\
             ==> ERROR: There is no secret key available to sign with.\n\
             ==> Use 'pacman-key --init' to generate a default secret key.\n\
             :: Running post-transaction hooks...\n\
             ( 1/15) Generating the configured locale...\n",
            "warning: directory permissions differ on /work/root/dev/\n\
             filesystem: 555  package: 755\n\
             error: command failed to execute correctly\n\
             error: command failed to execute correctly\n",
        );
        assert_eq!(pacstrap_said(&ran), Ok(()));
    }

    /// `pacstrap -N` exits 0 when its pacman fails, as it did here with a configuration that lists
    /// no repository; only its own error line shows it (verbatim, 2026-12-07).
    #[test]
    fn a_failed_pacstrap_fails_though_it_exits_0() {
        let ran = pacstrap(
            "==> Creating install root at /work/root\n\
             ==> Installing packages to /work/root\n",
            "error: no usable package repositories configured.\n\
             ==> ERROR: Failed to install packages to new root\n",
        );
        let failed = pacstrap_said(&ran).expect_err("a failed pacstrap");
        assert!(
            failed.contains("==> ERROR: Failed to install packages to new root")
                && failed.contains("error: no usable package repositories configured."),
            "{failed}"
        );
    }

    /// A download into `/tmp`, libalpm's fallback, fails the root: the files would stay there.
    /// The warning as libalpm writes it, with pacman's prefix for a warning.
    #[test]
    fn a_download_into_tmp_fails() {
        let ran = pacstrap(
            "==> Installing packages to /work/root\n\
             :: Retrieving packages...\n",
            "warning: couldn't find or create package cache, using /tmp/ instead\n",
        );
        let failed = pacstrap_said(&ran).expect_err("a download into /tmp");
        assert!(failed.contains("using /tmp/ instead"), "{failed}");
    }
}
