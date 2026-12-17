//! The guard in throwaway repositories (Phase 5 plan, Task 10; solution review P2-01 to P2-04):
//! hook files that start the built guard, a local bare remote, and a made-up sensitive list. Git
//! runs with a cleared environment and a home of its own, so neither the developer's git
//! settings nor an outer hook's variables reach these repositories.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const NO_REPLY: &str = "1+dev@users.noreply.github.com";
const LISTED: &str = "SecretSerial123";
const LISTED_NAME: &str = "Dev Realname";

/// A repository with the guard's hooks, the made-up list, and a bare remote `origin`.
struct Repo {
    dir: PathBuf,
    home: PathBuf,
}

impl Repo {
    fn new(name: &str) -> Repo {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("guard")
            .join(name);
        let _ = fs::remove_dir_all(&root);
        let (dir, home, hooks) = (root.join("repo"), root.join("home"), root.join("hooks"));
        for d in [&dir, &home, &hooks] {
            fs::create_dir_all(d).expect("a folder");
        }
        for hook in ["pre-commit", "commit-msg", "pre-push"] {
            let path = hooks.join(hook);
            let starter = format!(
                "#!/bin/sh\nexec '{}' {hook} \"$@\"\n",
                env!("CARGO_BIN_EXE_odc-guard")
            );
            fs::write(&path, starter).expect("a hook file");
            make_executable(&path);
        }
        let repo = Repo { dir, home };
        repo.ok(&["init", "-q", "-b", "main"]);
        repo.ok(&["config", "user.name", "Dev"]);
        repo.ok(&["config", "user.email", NO_REPLY]);
        repo.ok(&["config", "core.hooksPath", hooks.to_str().expect("UTF-8")]);
        let remote = root.join("remote.git");
        let remote = remote.to_str().expect("UTF-8");
        repo.ok(&["init", "-q", "--bare", remote]);
        repo.ok(&["remote", "add", "origin", remote]);
        repo.write(
            "docs/local/machine.md",
            &format!(
                "<!-- guard:sensitive-begin -->\n- {LISTED}\n- {LISTED_NAME}\n<!-- guard:sensitive-end -->\n"
            ),
        );
        repo
    }

    fn write(&self, path: &str, content: &str) {
        self.write_bytes(path, content.as_bytes());
    }

    fn write_bytes(&self, path: &str, content: &[u8]) {
        let path = self.dir.join(path);
        fs::create_dir_all(path.parent().expect("a parent")).expect("a folder");
        fs::write(path, content).expect("a file");
    }

    fn git(&self, args: &[&str], env: &[(&str, &str)]) -> Output {
        let mut command = Command::new("git");
        command
            .args(args)
            .current_dir(&self.dir)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", &self.home)
            .env("GIT_CONFIG_NOSYSTEM", "1");
        for (key, value) in env {
            command.env(key, value);
        }
        command.output().expect("git runs")
    }

    fn ok(&self, args: &[&str]) {
        let out = self.git(args, &[]);
        assert!(out.status.success(), "git {args:?}: {}", said(&out));
    }

    /// Commits a new file and returns git's output.
    fn commit(&self, file: &str, content: &str, args: &[&str], env: &[(&str, &str)]) -> Output {
        self.write(file, content);
        self.ok(&["add", file]);
        let mut all = vec!["commit", "-q", "-m", "a change"];
        all.extend_from_slice(args);
        self.git(&all, env)
    }
}

#[cfg(unix)]
fn make_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("an executable hook");
}

fn said(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

/// A `bin` folder beside the repository, in which each of `programs` is coreutils' `true`, so it
/// runs and passes at once.
fn stand_ins(repo: &Repo, programs: &[&str]) -> PathBuf {
    let dir = repo.dir.parent().expect("the test's folder").join("bin");
    fs::create_dir_all(&dir).expect("a folder");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let truth = std::env::split_paths(&path)
        .map(|dir| dir.join("true"))
        .find(|program| program.is_file())
        .expect("coreutils' true");
    for program in programs {
        std::os::unix::fs::symlink(&truth, dir.join(program)).expect("a stand-in");
    }
    dir
}

/// This test's `PATH`, with `first` ahead of it.
fn path_with(first: Vec<PathBuf>) -> String {
    let mut dirs = first;
    dirs.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let path = std::env::join_paths(dirs).expect("a PATH");
    path.into_string().expect("UTF-8")
}

fn refused(out: &Output, reason: &str) {
    assert!(
        !out.status.success(),
        "accepted, expected {reason:?}: {}",
        said(out)
    );
    assert!(
        said(out).contains(reason),
        "expected {reason:?}: {}",
        said(out)
    );
}

#[test]
fn a_clean_commit_and_its_push_are_accepted() {
    let repo = Repo::new("clean");
    let out = repo.commit("README.txt", "hello\n", &[], &[]);
    assert!(out.status.success(), "{}", said(&out));
    assert!(said(&out).contains("no Rust checks"), "{}", said(&out));
    let out = repo.git(&["push", "-q", "origin", "main"], &[]);
    assert!(out.status.success(), "{}", said(&out));
}

/// A way to set the identity: its name, the commit's arguments, and its environment.
type IdentityCase<'a> = (&'a str, Vec<&'a str>, Vec<(&'a str, &'a str)>);

#[test]
fn another_identity_is_refused_at_commit_however_it_is_set() {
    let wrong = "x@example.com";
    let repo = Repo::new("identity");
    let author = format!("X <{wrong}>");
    let cases: [IdentityCase<'_>; 6] = [
        ("--author", vec!["--author", &author], vec![]),
        (
            "GIT_AUTHOR_EMAIL",
            vec![],
            vec![("GIT_AUTHOR_EMAIL", wrong)],
        ),
        (
            "GIT_COMMITTER_EMAIL",
            vec![],
            vec![("GIT_COMMITTER_EMAIL", wrong)],
        ),
        (
            "GIT_AUTHOR_NAME",
            vec![],
            vec![("GIT_AUTHOR_NAME", LISTED_NAME)],
        ),
        (
            "GIT_COMMITTER_NAME",
            vec![],
            vec![("GIT_COMMITTER_NAME", LISTED_NAME)],
        ),
        ("-c author.email", vec![], vec![]),
    ];
    for (i, (case, args, env)) in cases.into_iter().enumerate() {
        let file = format!("file{i}.txt");
        let out = if case == "-c author.email" {
            repo.write(&file, "x\n");
            repo.ok(&["add", &file]);
            repo.git(
                &[
                    "-c",
                    &format!("author.email={wrong}"),
                    "commit",
                    "-q",
                    "-m",
                    "m",
                ],
                &[],
            )
        } else {
            repo.commit(&file, "x\n", &args, &env)
        };
        let reason = if case.ends_with("NAME") {
            "contains a sensitive value"
        } else {
            "isn't the GitHub no-reply address"
        };
        assert!(!out.status.success(), "{case}: accepted: {}", said(&out));
        assert!(said(&out).contains(reason), "{case}: {}", said(&out));
        repo.ok(&["reset", "-q"]);
    }
}

#[test]
fn a_binary_a_listed_value_or_a_local_file_is_refused_at_commit() {
    let repo = Repo::new("files");
    repo.write_bytes("img.png", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
    repo.ok(&["add", "img.png"]);
    refused(
        &repo.git(&["commit", "-q", "-m", "m"], &[]),
        "img.png: a binary file",
    );
    repo.ok(&["reset", "-q"]);

    let out = repo.commit(
        "notes.txt",
        &format!("serial {}\n", LISTED.to_uppercase()),
        &[],
        &[],
    );
    refused(&out, "notes.txt contains a sensitive value");
    repo.ok(&["reset", "-q"]);

    repo.ok(&["add", "-f", "docs/local/machine.md"]);
    refused(
        &repo.git(&["commit", "-q", "-m", "m"], &[]),
        "a local-only folder",
    );
}

// A file's name and a pushed branch's name are published as much as a file's text (Phase 12
// security review, SEC-06). Before, the guard read only the text, and let both through.
#[test]
fn a_listed_value_in_a_file_name_or_a_pushed_ref_name_is_refused() {
    let repo = Repo::new("file-name");
    let file = format!("notes-{LISTED}.txt");
    refused(
        &repo.commit(&file, "nothing private here\n", &[], &[]),
        "its name contains a sensitive value",
    );
    let out = repo.git(&["commit", "-q", "--no-verify", "-m", "a change"], &[]);
    assert!(out.status.success(), "{}", said(&out));
    refused(
        &repo.git(&["push", "-q", "origin", "main"], &[]),
        "its name contains a sensitive value",
    );

    let repo = Repo::new("ref-name");
    assert!(repo.commit("a.txt", "x\n", &[], &[]).status.success());
    let branch = format!("fix-{LISTED}");
    repo.ok(&["branch", &branch]);
    refused(
        &repo.git(&["push", "-q", "origin", &branch], &[]),
        "its name contains a sensitive value",
    );
    repo.ok(&["push", "-q", "origin", "main"]);
}

// A tracked file replaced by a symbolic link is a change of type, which git lists apart from a
// change of content (git-diff(1), `--diff-filter`, `T`); the link's target is what the repository
// keeps and publishes, so it is checked like a file's text at commit and at push (Phase 12 code
// review, CRV-01). Before, both checks left type changes out, and the remote got the link.
#[test]
fn a_file_replaced_by_a_link_is_checked_at_commit_and_at_push() {
    let repo = Repo::new("type-change");
    assert!(repo.commit("notes.txt", "x\n", &[], &[]).status.success());
    let path = repo.dir.join("notes.txt");
    fs::remove_file(&path).expect("the file gone");
    std::os::unix::fs::symlink(format!("/home/{LISTED}/notes.txt"), &path).expect("a link");
    repo.ok(&["add", "notes.txt"]);
    refused(
        &repo.git(&["commit", "-q", "-m", "a change"], &[]),
        "notes.txt contains a sensitive value",
    );
    let out = repo.git(&["commit", "-q", "--no-verify", "-m", "a change"], &[]);
    assert!(out.status.success(), "{}", said(&out));
    refused(
        &repo.git(&["push", "-q", "origin", "main"], &[]),
        "notes.txt contains a sensitive value",
    );
}

// A commit that only removes files runs the Rust checks when a change of one of them would, since
// the code or a test may need what went, and so does one that removes a spec file, whose existence
// a parity checklist row may need (Phase 12 code review, CRV-02; architecture review, ARC-02).
// Before, the guard listed only the paths a commit adds or changes, so such a commit ran none.
// Here `cargo` and `udevadm` are coreutils' `true`, so the checks run and pass at once.
#[test]
fn a_commit_that_only_removes_files_runs_the_rust_checks_when_one_matters() {
    let repo = Repo::new("removal");
    let path = path_with(vec![stand_ins(&repo, &["cargo", "udevadm"])]);
    let path = path.as_str();
    // The guard runs the Rust checks in a Cargo workspace only.
    let files = [
        "Cargo.toml",
        "crates/x/src/lib.rs",
        "docs/spec/settings.md",
        "docs/notes.md",
    ];
    for file in files {
        repo.write(file, "x\n");
        repo.ok(&["add", file]);
    }
    let out = repo.git(&["commit", "-q", "--no-verify", "-m", "files"], &[]);
    assert!(out.status.success(), "{}", said(&out));
    for (file, checks) in [
        ("docs/notes.md", false),
        ("crates/x/src/lib.rs", true),
        ("docs/spec/settings.md", true),
    ] {
        repo.ok(&["rm", "-q", file]);
        let out = repo.git(&["commit", "-q", "-m", "a removal"], &[("PATH", path)]);
        assert!(out.status.success(), "{file}: {}", said(&out));
        assert_eq!(
            said(&out).contains("odc-guard: Rust checks: fmt, clippy, doc, test, udev rules"),
            checks,
            "{file}: {}",
            said(&out)
        );
    }
}

/// A tiny crate's library, whose private function's comment links to `target`.
fn planted(target: &str) -> String {
    format!(
        "//! A crate whose private function's comment links to another item.\n\n/// One.\npub fn \
         one() -> u8 {{\n    two() - 1\n}}\n\n/// Two, one more than [`{target}`].\nfn two() -> u8 \
         {{\n    2\n}}\n"
    )
}

// The guard builds the documentation with warnings as errors, private items included (owner,
// 2026-12-04; Phase 12 plan D14, Q8): only rustdoc reads a comment's links, and only with private
// items does it read a private item's. A broken link there refuses the commit, even when the
// developer's environment holds an empty `CARGO_ENCODED_RUSTDOCFLAGS`, which Cargo would take
// instead of the guard's `RUSTDOCFLAGS`; mended, that check passes. The crate is real and tiny,
// built by the toolchain beside the cargo that built this test, so rustup's settings aren't
// needed; `udevadm` is coreutils' `true`. fmt and clippy may fail where a toolchain lacks them,
// which doesn't matter here: the guard runs every check, and names each that fails.
#[test]
fn a_broken_link_in_a_private_item_s_documentation_is_refused_at_commit() {
    let repo = Repo::new("documentation");
    let toolchain = Path::new(env!("CARGO"))
        .parent()
        .expect("the toolchain's folder");
    let path = path_with(vec![
        toolchain.to_path_buf(),
        stand_ins(&repo, &["udevadm"]),
    ]);
    let env = [("PATH", path.as_str()), ("CARGO_ENCODED_RUSTDOCFLAGS", "")];
    // A workspace of its own: without `[workspace]`, cargo would look for one up to this
    // repository's.
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"planted\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = \
         false\n\n[workspace]\n",
    );
    repo.write("src/lib.rs", &planted("three"));
    repo.ok(&["add", "Cargo.toml", "src/lib.rs"]);
    let out = repo.git(&["commit", "-q", "-m", "a crate"], &env);
    refused(
        &out,
        "blocked: doc: RUSTDOCFLAGS=\"-D warnings\" cargo doc --workspace --no-deps \
         --document-private-items",
    );
    assert!(
        said(&out).contains("unresolved link to `three`"),
        "{}",
        said(&out)
    );

    repo.write("src/lib.rs", &planted("one"));
    repo.ok(&["add", "src/lib.rs"]);
    let out = repo.git(&["commit", "-q", "-m", "a crate"], &env);
    let said = said(&out);
    assert!(
        said.contains("odc-guard: Rust checks: fmt, clippy, doc, test, udev rules"),
        "{said}"
    );
    assert!(!said.contains("blocked: doc:"), "{said}");
}

#[test]
fn a_listed_value_in_the_message_is_refused_at_commit() {
    let repo = Repo::new("message");
    repo.write("a.txt", "x\n");
    repo.ok(&["add", "a.txt"]);
    let out = repo.git(&["commit", "-q", "-m", &format!("fix for {LISTED}")], &[]);
    refused(&out, "the commit message contains a sensitive value");
}

// A message given with `-m` keeps its `#` lines (git-commit(1), `--cleanup`), so they are checked
// at commit and at push like any other line (Phase 12 security review, SEC-02). Before, both
// hooks skipped them, and this commit reached the remote.
#[test]
fn a_listed_value_on_a_hash_line_of_the_message_is_refused_at_commit_and_at_push() {
    let repo = Repo::new("message-hash-line");
    repo.write("a.txt", "x\n");
    repo.ok(&["add", "a.txt"]);
    let hidden = format!("# {LISTED}");
    let out = repo.git(&["commit", "-q", "-m", "a change", "-m", &hidden], &[]);
    refused(&out, "the commit message contains a sensitive value");

    let out = repo.git(
        &[
            "commit",
            "-q",
            "--no-verify",
            "-m",
            "a change",
            "-m",
            &hidden,
        ],
        &[],
    );
    assert!(out.status.success(), "{}", said(&out));
    let recorded = repo.git(&["log", "-1", "--format=%B"], &[]);
    assert!(
        said(&recorded).contains(&hidden),
        "git kept the line: {}",
        said(&recorded)
    );
    refused(
        &repo.git(&["push", "-q", "origin", "main"], &[]),
        "message contains a sensitive value",
    );
}

#[test]
fn what_skipped_pre_commit_is_refused_at_push() {
    let repo = Repo::new("push-identity");
    assert!(repo.commit("a.txt", "x\n", &[], &[]).status.success());
    let out = repo.commit(
        "b.txt",
        "y\n",
        &["--no-verify"],
        &[("GIT_AUTHOR_EMAIL", "x@example.com")],
    );
    assert!(
        out.status.success(),
        "--no-verify skips the hook: {}",
        said(&out)
    );
    refused(
        &repo.git(&["push", "-q", "origin", "main"], &[]),
        "isn't the GitHub no-reply address",
    );

    let repo = Repo::new("push-value");
    assert!(repo.commit("a.txt", "x\n", &[], &[]).status.success());
    repo.ok(&["push", "-q", "origin", "main"]);
    let out = repo.commit("c.txt", &format!("{LISTED}\n"), &["--no-verify"], &[]);
    assert!(out.status.success(), "{}", said(&out));
    refused(
        &repo.git(&["push", "-q", "origin", "main"], &[]),
        "c.txt contains a sensitive value",
    );
}

#[test]
fn a_tag_whose_message_holds_a_listed_value_is_refused_at_push() {
    let repo = Repo::new("push-tag");
    assert!(repo.commit("a.txt", "x\n", &[], &[]).status.success());
    repo.ok(&["push", "-q", "origin", "main"]);
    repo.ok(&["tag", "-a", "v0.0.1", "-m", &format!("release {LISTED}")]);
    refused(
        &repo.git(&["push", "-q", "origin", "v0.0.1"], &[]),
        "refs/tags/v0.0.1's message contains a sensitive value",
    );
}

// Release tags (Phase 13 plan, Task 5): a pushed `v*` tag is checked against the commit it tags.
// Each test makes its keys in a keyring of its own, and its release as the procedure makes one.

/// A keyring of gpg's for a test's keys, in the system's temporary folder under a short name:
/// where `/run/user/<uid>` doesn't exist (CI's container, a clean chroot), gpg-agent puts its
/// sockets in the keyring's folder, and their paths must stay under 107 characters. Dropping it
/// stops what gpg started for it and removes its socket folder and itself.
struct Keyring(PathBuf);

impl Keyring {
    fn new() -> Keyring {
        use std::os::unix::fs::DirBuilderExt;
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        loop {
            let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let home =
                std::env::temp_dir().join(format!("odc-guard-test-gpg-{}-{n}", std::process::id()));
            // A folder of its own, made here: one another run left is never used or removed.
            match fs::DirBuilder::new().mode(0o700).create(&home) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{}: {e}", home.display()),
            }
            fs::write(home.join("common.conf"), "").expect("its common.conf");
            return Keyring(home);
        }
    }

    fn home(&self) -> &str {
        self.0.to_str().expect("UTF-8")
    }

    /// `gpg --batch` with `args` in this keyring: its standard output.
    fn gpg(&self, args: &[&str]) -> String {
        let out = Command::new("gpg")
            .arg("--homedir")
            .arg(&self.0)
            .args(["--batch", "--no-tty"])
            .args(args)
            .output()
            .expect("gpg runs");
        assert!(out.status.success(), "gpg {args:?}: {}", said(&out));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// A new ed25519 key for `identity` that can only sign, with no passphrase: its fingerprint.
    fn key(&self, identity: &str) -> String {
        self.gpg(&[
            "--pinentry-mode",
            "loopback",
            "--passphrase",
            "",
            "--quick-gen-key",
            identity,
            "ed25519",
            "sign",
            "2y",
        ]);
        self.gpg(&["--with-colons", "--list-keys", identity])
            .lines()
            .find_map(|l| l.strip_prefix("fpr:"))
            .and_then(|rest| rest.split(':').find(|f| f.len() == 40))
            .expect("its fingerprint")
            .to_owned()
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

/// The changelog's section for version 0.1.0, as a release commit holds it. Its headings start
/// with `#`, which git's default message cleanup drops.
const SECTION: &str = "## [0.1.0] - 2026-12-17\n\n### Added\n\n- The first release.\n";

/// A repository whose `main` holds the release 0.1.0 as the release procedure makes it, pushed:
/// the workspace version, the PKGBUILD's `pkgver` and `validpgpkeys`, the release key's public
/// part in its key folder, and the changelog with its section. With the keyring that holds the
/// key, the key's fingerprint, and the section's file for `git tag -F`.
fn released(name: &str) -> (Repo, Keyring, String, String) {
    let repo = Repo::new(name);
    let keyring = Keyring::new();
    let key = keyring.key(&format!("Dev <{NO_REPLY}>"));
    let public = keyring.gpg(&["--armor", "--export", &key]);
    repo.write(
        "Cargo.toml",
        "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.1.0\"\n",
    );
    repo.write(
        "packaging/arch/PKGBUILD",
        &format!("pkgname=x\npkgver=0.1.0\npkgrel=1\nvalidpgpkeys=('{key}')\n"),
    );
    repo.write(&format!("packaging/arch/keys/pgp/{key}.asc"), &public);
    repo.write(
        "CHANGELOG.md",
        &format!("# Changelog\n\n## [Unreleased]\n\n{SECTION}"),
    );
    repo.ok(&["add", "Cargo.toml", "packaging", "CHANGELOG.md"]);
    // No Rust checks: the repository holds no workspace to build.
    let out = repo.git(&["commit", "-q", "--no-verify", "-m", "the release"], &[]);
    assert!(out.status.success(), "{}", said(&out));
    repo.ok(&["push", "-q", "origin", "main"]);
    let section = repo.home.join("section.md");
    fs::write(&section, SECTION).expect("the section's file");
    let section = section.to_str().expect("UTF-8").to_owned();
    (repo, keyring, key, section)
}

/// `git tag` with `args`, signing with `keyring`'s keys.
fn tag(repo: &Repo, keyring: &Keyring, args: &[&str]) {
    let mut all = vec!["tag"];
    all.extend_from_slice(args);
    let out = repo.git(&all, &[("GNUPGHOME", keyring.home())]);
    assert!(out.status.success(), "git {all:?}: {}", said(&out));
}

#[test]
fn a_release_tag_that_keeps_every_rule_is_accepted_at_push() {
    let (repo, keyring, key, section) = released("release-ok");
    tag(
        &repo,
        &keyring,
        &[
            "-s",
            "--cleanup=verbatim",
            "-u",
            &key,
            "v0.1.0",
            "-F",
            &section,
        ],
    );
    let out = repo.git(&["push", "-q", "origin", "v0.1.0"], &[]);
    assert!(out.status.success(), "{}", said(&out));
}

#[test]
fn a_lightweight_release_tag_is_refused_at_push() {
    let (repo, _keyring, _key, _section) = released("release-light");
    repo.ok(&["tag", "v0.1.0"]);
    refused(
        &repo.git(&["push", "-q", "origin", "v0.1.0"], &[]),
        "refs/tags/v0.1.0 is a lightweight tag",
    );
}

#[test]
fn an_unsigned_release_tag_is_refused_at_push() {
    let (repo, keyring, key, section) = released("release-unsigned");
    tag(
        &repo,
        &keyring,
        &["-a", "--cleanup=verbatim", "v0.1.0", "-F", &section],
    );
    refused(
        &repo.git(&["push", "-q", "origin", "v0.1.0"], &[]),
        &format!(
            "refs/tags/v0.1.0 isn't signed by the release key its commit's PKGBUILD names, \
             {key}: it has no signature"
        ),
    );
}

#[test]
fn a_release_tag_signed_by_another_key_is_refused_at_push() {
    let (repo, keyring, key, section) = released("release-other-key");
    let other = keyring.key("Other <2+other@users.noreply.github.com>");
    tag(
        &repo,
        &keyring,
        &[
            "-s",
            "--cleanup=verbatim",
            "-u",
            &other,
            "v0.1.0",
            "-F",
            &section,
        ],
    );
    refused(
        &repo.git(&["push", "-q", "origin", "v0.1.0"], &[]),
        &format!(
            "refs/tags/v0.1.0 isn't signed by the release key its commit's PKGBUILD names, \
             {key}: another key signed it"
        ),
    );
}

#[test]
fn a_release_tag_with_another_name_is_refused_at_push() {
    let (repo, keyring, key, section) = released("release-name");
    tag(
        &repo,
        &keyring,
        &[
            "-s",
            "--cleanup=verbatim",
            "-u",
            &key,
            "v0.1.1",
            "-F",
            &section,
        ],
    );
    refused(
        &repo.git(&["push", "-q", "origin", "v0.1.1"], &[]),
        "refs/tags/v0.1.1: a release tag is named v and the workspace version at its commit: \
         v0.1.0",
    );
}

#[test]
fn a_release_tag_made_without_verbatim_cleanup_is_refused_at_push() {
    let (repo, keyring, key, section) = released("release-message");
    // git's default cleanup drops the section's lines that start with `#`, its headings.
    tag(
        &repo,
        &keyring,
        &["-s", "-u", &key, "v0.1.0", "-F", &section],
    );
    refused(
        &repo.git(&["push", "-q", "origin", "v0.1.0"], &[]),
        "refs/tags/v0.1.0's message isn't the changelog's section for 0.1.0",
    );
}

#[test]
fn a_release_tag_off_main_is_refused_at_push() {
    let (repo, keyring, key, section) = released("release-off-main");
    repo.ok(&["switch", "-q", "-c", "elsewhere"]);
    let out = repo.commit("notes.txt", "x\n", &["--no-verify"], &[]);
    assert!(out.status.success(), "{}", said(&out));
    tag(
        &repo,
        &keyring,
        &[
            "-s",
            "--cleanup=verbatim",
            "-u",
            &key,
            "v0.1.0",
            "-F",
            &section,
        ],
    );
    refused(
        &repo.git(&["push", "-q", "origin", "v0.1.0"], &[]),
        "refs/tags/v0.1.0 tags a commit that isn't on main",
    );
}

#[test]
fn a_release_whose_pkgbuild_names_another_version_is_refused_at_push() {
    let (repo, keyring, key, section) = released("release-pkgver");
    repo.write(
        "packaging/arch/PKGBUILD",
        &format!("pkgname=x\npkgver=0.0.9\npkgrel=1\nvalidpgpkeys=('{key}')\n"),
    );
    repo.ok(&["add", "packaging/arch/PKGBUILD"]);
    let out = repo.git(
        &["commit", "-q", "--no-verify", "-m", "another pkgver"],
        &[],
    );
    assert!(out.status.success(), "{}", said(&out));
    tag(
        &repo,
        &keyring,
        &[
            "-s",
            "--cleanup=verbatim",
            "-u",
            &key,
            "v0.1.0",
            "-F",
            &section,
        ],
    );
    refused(
        &repo.git(&["push", "-q", "origin", "main", "v0.1.0"], &[]),
        "refs/tags/v0.1.0: the PKGBUILD's pkgver at its commit is 0.0.9, not the workspace \
         version 0.1.0",
    );
}

#[test]
fn a_release_tag_published_under_another_name_is_refused_at_push() {
    let (repo, keyring, key, section) = released("release-renamed");
    tag(
        &repo,
        &keyring,
        &[
            "-s",
            "--cleanup=verbatim",
            "-u",
            &key,
            "release",
            "-F",
            &section,
        ],
    );
    refused(
        &repo.git(&["push", "-q", "origin", "release:refs/tags/v0.1.0"], &[]),
        "refs/tags/v0.1.0: its tag object is named release, not v0.1.0",
    );
}
