//! What the guard checks in an identity, a message and a file (AGENTS.md rules 6 and 10): the
//! Phase 2 checks, the identity git will record, and binary files (owner, 2026-10-27; solution
//! review P2-01 to P2-03).

use std::fs;
use std::path::Path;

/// Folders whose files never go into the repository.
const LOCAL_ONLY: [&str; 4] = [
    "docs/reference/vendor/",
    "docs/local/",
    "research/",
    "captures/",
];

/// Installers, DLLs, Electron bundles, V8 bytecode, native modules, firmware, PDFs and USB
/// captures. `.bin` stays (P2-06).
const BLOCKED_EXTENSIONS: [&str; 13] = [
    "exe", "dll", "sys", "msi", "asar", "jsc", "node", "pak", "7z", "bin", "pdf", "pcap", "pcapng",
];

const MAX_BYTES: usize = 2 * 1024 * 1024;

/// Binary files the guard lets through, each by its exact path (P2-03): only the README's two
/// screenshots, taken by hand and checked for private details before they were committed (owner,
/// 2026-12-20; `docs/development.md`, The README).
const BINARY_ALLOWED: [&str; 2] = [
    "docs/screenshots/configuration.png",
    "docs/screenshots/display.png",
];

const NO_REPLY: &str = "@users.noreply.github.com";

/// DeepCreative code signatures, built from parts so this file doesn't hold them whole.
fn code_markers() -> [String; 3] {
    [
        ["__vite", "Preload"].concat(),
        ["defineStore(\"lp", "Store\""].concat(),
        ["bytecode", "-loader"].concat(),
    ]
}

/// The sensitive values, lower-case, from the git-ignored `docs/local/machine.md`, between
/// `<!-- guard:sensitive-begin -->` and `<!-- guard:sensitive-end -->`. Empty when the file is
/// absent, as on a fresh clone elsewhere.
#[derive(Clone, Debug, Default)]
pub struct Sensitive {
    values: Vec<String>,
}

impl Sensitive {
    pub fn load(repo: &Path) -> Result<Sensitive, String> {
        let path = repo.join("docs/local/machine.md");
        match fs::read_to_string(&path) {
            Ok(text) => Ok(Sensitive::parse(&text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Sensitive::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    pub fn parse(text: &str) -> Sensitive {
        let values = text
            .lines()
            .skip_while(|l| !l.contains("<!-- guard:sensitive-begin -->"))
            .skip(1)
            .take_while(|l| !l.contains("<!-- guard:sensitive-end -->"))
            .map(|l| {
                // A bullet, `-` or `*`, counts only when whitespace follows it.
                let l = l.trim_start();
                let mut chars = l.chars();
                let bullet = matches!(chars.next(), Some('-' | '*'))
                    && chars.next().is_some_and(char::is_whitespace);
                let l = if bullet { l[1..].trim_start() } else { l };
                l.replace('`', "").trim_end().to_lowercase()
            })
            .filter(|v| !v.is_empty())
            .collect();
        Sensitive { values }
    }

    /// Whether the list is empty, as on a clone without `docs/local/`.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The values, for a check that the list was read whole.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// The first listed value the text holds, letter case ignored.
    pub fn hit(&self, text: &str) -> Option<&str> {
        let lower = text.to_lowercase();
        self.values
            .iter()
            .find(|v| lower.contains(v.as_str()))
            .map(String::as_str)
    }
}

/// An identity as git records it, `Name <email> …`: the no-reply address, and no listed value.
pub fn check_identity(who: &str, ident: &str, sensitive: &Sensitive) -> Vec<String> {
    let mut problems = Vec::new();
    let email = ident
        .split_once('<')
        .and_then(|(_, rest)| rest.split_once('>'))
        .map_or("", |(email, _)| email);
    if !email.ends_with(NO_REPLY) {
        problems.push(format!(
            "{who} {email:?} isn't the GitHub no-reply address (AGENTS.md rule 10)"
        ));
    }
    if sensitive.hit(ident).is_some() {
        problems.push(format!("{who} contains a sensitive value"));
    }
    problems
}

/// git's scissors line after its comment character (git-commit(1), `--cleanup=scissors`): with
/// an editor, git drops it and everything after it, `git commit -v`'s diff among it.
const SCISSORS: &str = " ------------------------ >8 ------------------------";

/// Whether `line` is git's scissors line, whatever the comment character (`core.commentChar`).
fn is_scissors(line: &str) -> bool {
    line.strip_suffix(SCISSORS)
        .is_some_and(|comment| !comment.is_empty() && !comment.contains(char::is_whitespace))
}

/// The message file the `commit-msg` hook is given: no listed value in any line before git's
/// scissors line, comment lines included. git keeps a line that starts with `#` unless the
/// message is edited (git-commit(1), `--cleanup`: the default for `-m` and `-F` is
/// `whitespace`, which keeps `#commentary`), and the hook can't tell which it will be.
pub fn check_message(what: &str, message: &str, sensitive: &Sensitive) -> Vec<String> {
    let text: String = message
        .lines()
        .take_while(|line| !is_scissors(line))
        .collect::<Vec<_>>()
        .join("\n");
    check_recorded(what, &text, sensitive)
}

/// A message git has recorded, a commit's or a tag's: no listed value in any of it.
pub fn check_recorded(what: &str, message: &str, sensitive: &Sensitive) -> Vec<String> {
    match sensitive.hit(message) {
        Some(hit) => vec![format!("{what} contains a sensitive value (\"{hit}\")")],
        None => Vec::new(),
    }
}

/// A ref a push publishes, by its name on the remote: no listed value in the name, which the
/// remote shows to everyone (Phase 12 security review, SEC-06).
pub fn check_ref(name: &str, sensitive: &Sensitive) -> Vec<String> {
    match sensitive.hit(name) {
        Some(hit) => vec![format!(
            "{name}: its name contains a sensitive value (\"{hit}\")"
        )],
        None => Vec::new(),
    }
}

/// A file about to be committed or pushed: its name, which the repository publishes too (SEC-06),
/// then its kind, its size and its text.
pub fn check_file(path: &str, content: &[u8], binary: bool, sensitive: &Sensitive) -> Vec<String> {
    let lower = path.to_lowercase();
    if let Some(hit) = sensitive.hit(path) {
        return vec![format!(
            "{path}: its name contains a sensitive value (\"{hit}\")"
        )];
    }
    if LOCAL_ONLY.iter().any(|dir| path.starts_with(dir)) {
        return vec![format!("{path}: a local-only folder")];
    }
    if lower
        .rsplit_once('.')
        .is_some_and(|(_, ext)| BLOCKED_EXTENSIONS.contains(&ext))
    {
        return vec![format!("{path}: a binary or vendor file type")];
    }
    if content.len() > MAX_BYTES {
        return vec![format!(
            "{path}: {} bytes, over the {MAX_BYTES}-byte limit",
            content.len()
        )];
    }
    if binary && !BINARY_ALLOWED.contains(&path) {
        return vec![format!("{path}: a binary file (P2-03)")];
    }
    let mut problems = Vec::new();
    let text = String::from_utf8_lossy(content);
    // Markdown may quote these names.
    if !lower.ends_with(".md") && code_markers().iter().any(|m| text.contains(m.as_str())) {
        problems.push(format!("{path}: looks like DeepCreative code"));
    }
    if let Some(hit) = sensitive.hit(&text) {
        problems.push(format!("{path} contains a sensitive value (\"{hit}\")"));
    }
    problems
}

/// The paths whose change runs the Rust checks: code, packaging, the frames, the design, the
/// guard and CI, and every other file the tests read (owner, 2026-10-27; solution review P5-08,
/// whose rule is that what the tests read triggers them; the design from Phase 10 Task 0).
pub fn runs_rust_checks(path: &str) -> bool {
    const FOLDERS: [&str; 7] = [
        "crates/",
        "tools/",
        "packaging/",
        "docs/spec/frames/",
        "docs/design/",
        ".githooks/",
        ".github/",
    ];
    // The contract (odc-ipc's tests, and the service's and its fake's introspection), the
    // Dancer's pictures (the oracle reads them), the parity checklist, whose rows name tests
    // (odc-testkit's check), the README, whose "Installed on your system" and install commands
    // the packaging tests compare, and the changelog, whose versions they check (Phase 13 plan,
    // Task 3).
    const FILES: [&str; 7] = [
        "Cargo.toml",
        "Cargo.lock",
        "docs/spec/dbus.md",
        "docs/spec/music.md",
        "docs/spec/parity-checklist.md",
        "README.md",
        "CHANGELOG.md",
    ];
    FILES.contains(&path) || FOLDERS.iter().any(|f| path.starts_with(f))
}

/// Whether a commit that removes `path` runs the Rust checks: when changing it would, since the
/// code or a test may need what went, and for any spec file, whose existence the parity
/// checklist's test needs for each `replaced:` row that links to one (Phase 12 architecture
/// review, ARC-02; code review, CRV-02).
pub fn removal_runs_rust_checks(path: &str) -> bool {
    runs_rust_checks(path) || path.starts_with("docs/spec/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sensitive() -> Sensitive {
        Sensitive::parse(
            "# notes\n- not listed\n<!-- guard:sensitive-begin -->\n\n- SecretSerial123\n- `Dev Realname`\n<!-- guard:sensitive-end -->\n- not listed either\n",
        )
    }

    #[test]
    fn the_list_is_read_between_the_markers() {
        let s = sensitive();
        assert_eq!(s.len(), 2);
        assert_eq!(s.hit("x SECRETSERIAL123 y"), Some("secretserial123"));
        assert_eq!(s.hit("dev realname"), Some("dev realname"));
        assert_eq!(s.hit("not listed"), None);
        assert_eq!(Sensitive::parse("no markers here").len(), 0);
    }

    #[test]
    fn identities_need_the_no_reply_address_and_no_listed_value() {
        let s = sensitive();
        let good = "Dev <1+dev@users.noreply.github.com> 1700000000 +0000";
        assert!(check_identity("author", good, &s).is_empty());
        let wrong = check_identity("author", "Dev <dev@example.com> 1700000000 +0000", &s);
        assert!(wrong[0].contains("isn't the GitHub no-reply address"));
        let named = check_identity(
            "committer",
            "Dev Realname <1+d@users.noreply.github.com>",
            &s,
        );
        assert!(named[0].contains("sensitive value"));
    }

    #[test]
    fn files_are_refused_for_each_phase_2_reason_and_binaries() {
        let s = sensitive();
        let refused = [
            ("docs/local/notes.txt", &b"x"[..], false, "local-only"),
            ("research/x.txt", b"x", false, "local-only"),
            ("tools/app.EXE", b"x", false, "vendor file type"),
            ("firmware.bin", b"x", false, "vendor file type"),
            ("img.png", b"\x89PNG\0", true, "a binary file"),
            (
                "notes.txt",
                b"serial: secretserial123",
                false,
                "sensitive value",
            ),
            (
                "docs/SecretSerial123-notes.txt",
                b"x",
                false,
                "its name contains a sensitive value",
            ),
            (
                "img-secretserial123.png",
                b"\x89PNG\0",
                true,
                "its name contains a sensitive value",
            ),
        ];
        for (path, content, binary, reason) in refused {
            let problems = check_file(path, content, binary, &s);
            assert!(
                problems.iter().any(|p| p.contains(reason)),
                "{path}: {problems:?}"
            );
        }
        let big = vec![b'a'; MAX_BYTES + 1];
        assert!(check_file("big.txt", &big, false, &s)[0].contains("limit"));
        let marker = code_markers()[0].clone();
        assert!(check_file("app.js", marker.as_bytes(), false, &s)[0].contains("DeepCreative"));
        assert!(check_file("notes.md", marker.as_bytes(), false, &s).is_empty());
        assert!(check_file("src/main.rs", b"fn main() {}", false, &s).is_empty());
    }

    // The README's two screenshots are the only binary files let through, each by its exact path
    // (owner, 2026-12-20; P2-03), and both are in the repository: the same picture anywhere else
    // is refused.
    #[test]
    fn only_the_readme_s_screenshots_pass_as_binary_files() {
        let s = sensitive();
        let png = b"\x89PNG\r\n\x1a\n";
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for path in BINARY_ALLOWED {
            assert!(check_file(path, png, true, &s).is_empty(), "{path}");
            assert!(root.join(path).is_file(), "{path} is allowed but missing");
        }
        for path in [
            "docs/screenshots/other.png",
            "display.png",
            "docs/design/display.png",
        ] {
            let problems = check_file(path, png, true, &s);
            assert!(
                problems.iter().any(|p| p.contains("a binary file")),
                "{path}: {problems:?}"
            );
        }
    }

    // git keeps a `#` line of a message given with `-m` or `-F` (Phase 12 security review,
    // SEC-02): the hook checks it too, up to git's scissors line, and a recorded message is
    // checked whole.
    #[test]
    fn messages_are_checked_line_by_line_comment_lines_included() {
        let s = sensitive();
        assert!(!check_message("the message", "fix SecretSerial123", &s).is_empty());
        assert!(!check_message("the message", "# SecretSerial123\nfix", &s).is_empty());
        assert!(!check_message("the message", "fix\n; SecretSerial123", &s).is_empty());
        let verbose = "fix\n# ------------------------ >8 ------------------------\n\
                       # Do not modify or remove the line above.\n-SecretSerial123\n";
        assert!(check_message("the message", verbose, &s).is_empty());
        let other_char =
            "fix\n; ------------------------ >8 ------------------------\n-SecretSerial123";
        assert!(check_message("the message", other_char, &s).is_empty());
        assert!(!check_recorded("a recorded message", verbose, &s).is_empty());
        assert!(!check_recorded("a recorded message", "# SecretSerial123", &s).is_empty());
        assert!(check_recorded("a recorded message", "fix\n# a comment", &s).is_empty());
        assert!(!is_scissors(
            "------------------------ >8 ------------------------"
        ));
        assert!(!is_scissors(
            "a b ------------------------ >8 ------------------------"
        ));
    }

    #[test]
    fn a_pushed_ref_s_name_holds_no_listed_value() {
        let s = sensitive();
        assert!(check_ref("refs/heads/main", &s).is_empty());
        assert!(check_ref("refs/tags/v0.1.0", &s).is_empty());
        let named = check_ref("refs/heads/fix-SECRETSERIAL123", &s);
        assert!(named[0].contains("its name contains a sensitive value"));
    }

    #[test]
    fn code_and_what_the_tests_read_run_the_rust_checks_and_other_docs_dont() {
        for path in [
            "Cargo.toml",
            "Cargo.lock",
            "crates/odc-protocol/src/lib.rs",
            "tools/guard/src/main.rs",
            "packaging/udev/70-opendeepcool.rules",
            "docs/spec/frames/mode-001.txt",
            "docs/spec/dbus.md",
            "docs/spec/music.md",
            "docs/spec/parity-checklist.md",
            "README.md",
            "CHANGELOG.md",
            "docs/design/mockups/display.html",
            "docs/design/mockups-src/app.js",
            ".githooks/pre-commit",
            ".github/workflows/ci.yml",
        ] {
            assert!(runs_rust_checks(path), "{path}");
        }
        for path in [
            "AGENTS.md",
            "docs/prp/plans/x.plan.md",
            "docs/spec/display.md",
            "docs/spec/music.md.orig",
            "crates",
        ] {
            assert!(!runs_rust_checks(path), "{path}");
        }
    }

    // Removing what would run the checks runs them, and so does removing any spec file, which a
    // checklist row may link to; removing another document doesn't.
    #[test]
    fn a_removed_spec_file_runs_the_rust_checks_as_removed_code_does() {
        for path in [
            "crates/odc-render/src/value.rs",
            "docs/spec/frames/mode-001.txt",
            "docs/spec/settings.md",
            "README.md",
        ] {
            assert!(removal_runs_rust_checks(path), "{path}");
        }
        assert!(
            !runs_rust_checks("docs/spec/settings.md"),
            "an edit of it doesn't"
        );
        for path in [
            "AGENTS.md",
            "docs/prp/plans/x.plan.md",
            "docs/research/x.md",
        ] {
            assert!(!removal_runs_rust_checks(path), "{path}");
        }
    }
}
