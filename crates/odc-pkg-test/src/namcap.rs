//! What namcap's check of the built package accepts (Phase 12 Arch review, ARL-01): its
//! machine-readable output read line by line, and the two kinds of warning the package explains.
//! The run's `namcap` step runs it; namcap's verbatim output pins it in the tests.

use std::path::Path;

/// The dynamic loader, which every Rust program lists as needed without calling it by a symbol:
/// namcap's `unused-sodepend` for it is explained (Phase 11 report, "namcap"). It is glibc's.
const LOADER: &str = "ld-linux-x86-64.so.2";

/// The dependencies the package uses without linking a library, which namcap, seeing only the
/// libraries a program links, calls "not needed" (`dependency-not-needed`): the PKGBUILD's
/// `depends` comment names them, the bus, pci.ids, pw-record, pkexec and systemctl.
const USED_WITHOUT_LINKING: [&str; 5] = ["dbus", "hwdata", "pipewire-audio", "polkit", "systemd"];

/// What `namcap -m` said about the package: a summary when it found no error and no warning but
/// the explained ones, or every other line it printed. namcap exits 0 whatever it finds, and
/// prints a package it can't read as a plain `Error:` line, so any line it isn't sure of fails.
pub(crate) fn namcap_findings(output: &str) -> Result<String, String> {
    let mut loader = 0;
    let mut used = Vec::new();
    let mut other = Vec::new();
    for line in output.lines().map(str::trim).filter(|l| !l.is_empty()) {
        // `<package> <E|W|I>: <tag> <arguments…>`, the machine-readable form.
        let finding = line
            .split_once(": ")
            .and_then(|(head, rest)| Some((head.rsplit_once(' ')?.1, rest)));
        let Some((kind, rest)) = finding else {
            other.push(line);
            continue;
        };
        let words: Vec<&str> = rest.split_whitespace().collect();
        match (kind, words.as_slice()) {
            ("W", ["unused-sodepend", library, _file])
                if Path::new(library).file_name() == Some(std::ffi::OsStr::new(LOADER)) =>
            {
                loader += 1;
            }
            ("W", ["dependency-not-needed", name]) if USED_WITHOUT_LINKING.contains(name) => {
                used.push(*name);
            }
            ("I", _) => {}
            _ => other.push(line),
        }
    }
    if other.is_empty() {
        Ok(format!(
            "no error, and {} warnings, each explained: the loader named by {loader} programs, \
             and the dependencies used without linking ({})",
            loader + used.len(),
            used.join(", ")
        ))
    } else {
        Err(format!(
            "namcap's findings that aren't explained ({}): {}",
            other.len(),
            other.join("; ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{USED_WITHOUT_LINKING, namcap_findings};

    /// `namcap -m` on the package of Phase 11a's sign-off (release 2, built 2026-11-24): the
    /// loader in each of the five programs, the five run-time dependencies, and graphene, which
    /// the settings app links but the PKGBUILD didn't name then.
    const PHASE_11A_BUILD: &str = "\
opendeepcool W: unused-sodepend /usr/lib64/ld-linux-x86-64.so.2 usr/bin/opendeepcool
opendeepcool W: unused-sodepend /usr/lib64/ld-linux-x86-64.so.2 usr/lib/opendeepcool/odc-gpu-rank
opendeepcool W: unused-sodepend /usr/lib64/ld-linux-x86-64.so.2 usr/lib/opendeepcool/opendeepcool-audio
opendeepcool W: unused-sodepend /usr/lib64/ld-linux-x86-64.so.2 usr/lib/opendeepcool/opendeepcool-boot
opendeepcool W: unused-sodepend /usr/lib64/ld-linux-x86-64.so.2 usr/lib/opendeepcool/opendeepcoold
opendeepcool W: dependency-implicitly-satisfied graphene (libraries-needed ['usr/lib/libgraphene-1.0.so.0'] ['usr/bin/opendeepcool'])
opendeepcool W: dependency-not-needed dbus
opendeepcool W: dependency-not-needed hwdata
opendeepcool W: dependency-not-needed pipewire-audio
opendeepcool W: dependency-not-needed polkit
opendeepcool W: dependency-not-needed systemd
";

    #[test]
    fn a_dependency_only_another_one_pulls_in_fails() {
        let why = namcap_findings(PHASE_11A_BUILD).expect_err("graphene isn't named");
        assert!(
            why.contains("dependency-implicitly-satisfied graphene"),
            "{why}"
        );
        assert!(why.contains("aren't explained (1)"), "{why}");
    }

    #[test]
    fn the_explained_warnings_pass() {
        let fixed: String = PHASE_11A_BUILD
            .lines()
            .filter(|line| !line.contains("graphene"))
            .map(|line| format!("{line}\n"))
            .collect();
        let note = namcap_findings(&fixed).expect("only explained warnings");
        assert!(note.contains("10 warnings"), "{note}");
        assert!(note.contains("named by 5 programs"), "{note}");
        assert!(
            note.contains("dbus, hwdata, pipewire-audio, polkit, systemd"),
            "{note}"
        );
        assert!(namcap_findings("").is_ok(), "no finding at all");
        let info = "opendeepcool I: Depends as namcap sees them: depends=(glibc)\n";
        assert!(namcap_findings(info).is_ok(), "information isn't a finding");
    }

    #[test]
    fn an_error_a_binary_check_or_an_unread_package_fails() {
        for line in [
            "opendeepcool E: missing-license",
            "opendeepcool W: elffile-without-relro usr/lib/opendeepcool/opendeepcoold",
            "opendeepcool W: elffile-nopie usr/bin/opendeepcool",
            "opendeepcool W: elffile-with-execstack usr/bin/opendeepcool",
            "opendeepcool W: elffile-with-textrel usr/bin/opendeepcool",
            "opendeepcool W: insecure-rpath /tmp usr/bin/opendeepcool",
            "opendeepcool W: unused-sodepend /usr/lib/libfoo.so.1 usr/bin/opendeepcool",
            "opendeepcool W: dependency-not-needed lm_sensors",
            "Error: Problem reading opendeepcool-0.1.0-1-x86_64.pkg.tar.zst",
        ] {
            let why = namcap_findings(line).expect_err(line);
            assert!(why.contains(line), "{why}");
        }
    }

    /// Every dependency the check explains is one the package names, so the list can't keep a
    /// dependency the PKGBUILD has dropped.
    #[test]
    fn every_explained_dependency_is_one_the_package_names() {
        let srcinfo = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/arch/.SRCINFO"),
        )
        .expect(".SRCINFO");
        for name in USED_WITHOUT_LINKING {
            assert!(
                srcinfo.lines().any(|l| l == format!("\tdepends = {name}")),
                "{name} isn't in depends"
            );
        }
    }
}
