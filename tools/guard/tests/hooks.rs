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
