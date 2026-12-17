//! The fresh install's checks and refusals (Phase 13 plan, Task 7), against fake trees and a
//! made-up PC: each kind of leftover, what is on, the caller and its arguments, the package file,
//! and the parts' order.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use odc_e2e::fresh_install::{
    Paths, Ran, Refusal, StepError, System, Tree, admin_files, anything_on, check_caller, holders,
    leftovers, pkgname, step, take_package,
};
use odc_testkit::fake_tree::{FakeTree, LP360_HID_ID};

/// A fresh tree for one test, and who owns its files: the test's own user and group.
fn tree(name: &str) -> (FakeTree, Tree) {
    let fake = FakeTree::create(
        PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("fresh-install")
            .join(name),
    )
    .expect("the tree");
    let probe = fake.file("probe", "").expect("a file");
    let meta = fs::metadata(probe).expect("its metadata");
    let tree = Tree {
        root: fake.root().to_owned(),
        root_ids: (meta.uid(), meta.gid()),
    };
    (fake, tree)
}

/// A tree that holds nothing of the package: the cooler's node root's 0600, a package
/// counter without the group's read, and other packages' files and accounts.
fn clean(name: &str) -> (FakeTree, Tree) {
    let (fake, tree) = tree(name);
    let node = fake.hidraw(3, LP360_HID_ID).expect("the node");
    fs::set_permissions(&node, fs::Permissions::from_mode(0o600)).expect("0600");
    fake.file("sys/class/powercap/intel-rapl:0/name", "package-0\n")
        .expect("a zone");
    let energy = fake
        .file("sys/class/powercap/intel-rapl:0/energy_uj", "1\n")
        .expect("its counter");
    fs::set_permissions(&energy, fs::Permissions::from_mode(0o400)).expect("0400");
    fake.file("etc/passwd", "root:x:0:0::/root:/bin/bash\n")
        .expect("passwd");
    fake.file("etc/group", "root:x:0:root\n").expect("group");
    fake.file("usr/share/applications/other.desktop", "")
        .expect("another package's file");
    fake.file(
        "etc/systemd/system/multi-user.target.wants/other.service",
        "",
    )
    .expect("another unit's link");
    (fake, tree)
}

/// The removed package's list, as `pacman -Qlq` gives it.
fn listed() -> Vec<String> {
    [
        "/usr/",
        "/usr/lib/",
        "/usr/lib/opendeepcool/",
        "/usr/lib/opendeepcool/opendeepcoold",
        "/usr/share/",
        "/usr/share/applications/",
        "/usr/share/applications/opendeepcool.desktop",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

/// The folders other packages own.
fn others(folder: &str) -> bool {
    [
        "/usr/",
        "/usr/lib/",
        "/usr/share/",
        "/usr/share/applications/",
    ]
    .contains(&folder)
}

#[test]
fn a_pc_without_the_package_holds_nothing_of_it() {
    let (fake, tree) = clean("clean");
    fake.file("usr/lib/other/x", "").expect("another folder");
    assert_eq!(leftovers(&tree, &listed(), &others), Vec::<String>::new());
}

/// Each kind of leftover alone fails the check, and says itself.
#[test]
fn each_kind_of_leftover_alone_fails_the_check() {
    type Make = Box<dyn Fn(&FakeTree)>;
    let mut cases: Vec<(String, Make, String)> = vec![
        (
            "a file of its list, in a folder another package owns".into(),
            Box::new(|f: &FakeTree| {
                f.file("usr/share/applications/opendeepcool.desktop", "")
                    .map(drop)
                    .unwrap();
            }),
            "/usr/share/applications/opendeepcool.desktop is still there".into(),
        ),
        (
            "a folder of its list no other package owns".into(),
            Box::new(|f: &FakeTree| {
                f.file("usr/lib/opendeepcool/stray", "").map(drop).unwrap();
            }),
            "/usr/lib/opendeepcool/ is still there, and no other package owns it".into(),
        ),
        (
            "the service's link".into(),
            Box::new(|f: &FakeTree| {
                f.symlink(
                    "etc/systemd/system/multi-user.target.wants/opendeepcool.service",
                    "/usr/lib/systemd/system/opendeepcool.service",
                )
                .map(drop)
                .unwrap();
            }),
            "/etc/systemd/system/multi-user.target.wants/opendeepcool.service is still there"
                .into(),
        ),
        (
            "the sound helper's link".into(),
            Box::new(|f: &FakeTree| {
                f.symlink(
                    "etc/systemd/user/default.target.wants/opendeepcool-audio.service",
                    "/usr/lib/systemd/user/opendeepcool-audio.service",
                )
                .map(drop)
                .unwrap();
            }),
            "/etc/systemd/user/default.target.wants/opendeepcool-audio.service is still there"
                .into(),
        ),
        (
            "a link made by hand for this boot".into(),
            Box::new(|f: &FakeTree| {
                f.symlink(
                    "run/systemd/system/graphical.target.requires/opendeepcool-gpu-rank.service",
                    "/usr/lib/systemd/system/opendeepcool-gpu-rank.service",
                )
                .map(drop)
                .unwrap();
            }),
            "/run/systemd/system/graphical.target.requires/opendeepcool-gpu-rank.service is \
             still there"
                .into(),
        ),
        (
            "its account".into(),
            Box::new(|f: &FakeTree| {
                f.file(
                    "etc/passwd",
                    "root:x:0:0::/root:/bin/bash\nopendeepcool:x:956:956::/:/usr/bin/nologin\n",
                )
                .map(drop)
                .unwrap();
            }),
            "the account opendeepcool is still in /etc/passwd".into(),
        ),
        (
            "its group".into(),
            Box::new(|f: &FakeTree| {
                f.file("etc/group", "root:x:0:root\nopendeepcool:x:956:someone\n")
                    .map(drop)
                    .unwrap();
            }),
            "the group opendeepcool is still in /etc/group".into(),
        ),
        (
            "its state folder".into(),
            Box::new(|f: &FakeTree| {
                f.file("var/lib/opendeepcool/settings.toml", "")
                    .map(drop)
                    .unwrap();
            }),
            "/var/lib/opendeepcool is still there".into(),
        ),
        (
            "the cooler's node still the group's".into(),
            Box::new(|f: &FakeTree| f.mode("dev/hidraw3", 0o660).unwrap()),
            "the cooler's node hidraw3 is".into(),
        ),
        (
            "a package counter the group still reads".into(),
            Box::new(|f: &FakeTree| {
                f.mode("sys/class/powercap/intel-rapl:0/energy_uj", 0o440)
                    .unwrap();
            }),
            "intel-rapl:0/energy_uj is group".into(),
        ),
    ];
    for path in admin_files() {
        let relative = path.trim_start_matches('/').to_owned();
        cases.push((
            format!("an administrator's {path}"),
            Box::new(move |f: &FakeTree| f.file(&relative, "").map(drop).unwrap()),
            format!("{path} is still there"),
        ));
    }
    for (n, (what, make, said)) in cases.iter().enumerate() {
        let (fake, tree) = clean(&format!("leftover-{n}"));
        make(&fake);
        let found = leftovers(&tree, &listed(), &others);
        assert_eq!(found.len(), 1, "{what}: {found:?}");
        assert!(found[0].contains(said.as_str()), "{what}: {found:?}");
    }
    // The cooler's node owned by another group, mode untouched: refused too.
    let (fake, mut tree) = clean("leftover-group");
    drop(fake);
    tree.root_ids.1 = tree.root_ids.1.wrapping_add(1);
    let found = leftovers(&tree, &listed(), &others);
    assert!(
        found.iter().any(|f| f.contains("hidraw3"))
            && found.iter().any(|f| f.contains("energy_uj")),
        "another group is no root's group: {found:?}"
    );
}

#[test]
fn nothing_on_fails_for_a_link_a_state_folder_or_the_service_running() {
    let (_fake, tree) = clean("on-clean");
    assert_eq!(anything_on(&tree, "inactive"), Vec::<String>::new());

    let (fake, tree) = clean("on-link");
    fake.symlink(
        "etc/systemd/system/multi-user.target.wants/opendeepcool.service",
        "/usr/lib/systemd/system/opendeepcool.service",
    )
    .expect("the link");
    let on = anything_on(&tree, "inactive");
    assert_eq!(on.len(), 1, "{on:?}");
    assert!(on[0].contains("multi-user.target.wants/opendeepcool.service"));

    let (fake, tree) = clean("on-state");
    fake.file("var/lib/opendeepcool/settings.toml", "")
        .expect("the state");
    assert_eq!(
        anything_on(&tree, "inactive"),
        ["/var/lib/opendeepcool is there"]
    );

    let (_fake, tree) = clean("on-active");
    assert_eq!(
        anything_on(&tree, "active"),
        ["opendeepcool.service is active"]
    );
}

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

#[test]
fn the_step_refuses_a_caller_or_arguments_it_doesn_t_expect() {
    let uid = Some(OsStr::new("1000"));
    let file = "/home/someone/opendeepcool-0.1.0-1-x86_64.pkg.tar.zst";
    assert_eq!(
        check_caller(0, uid, &args(&["--package", file])),
        Ok(PathBuf::from(file))
    );
    assert_eq!(
        check_caller(1000, uid, &args(&["--package", file])),
        Err(Refusal::NotRoot { euid: 1000 })
    );
    assert_eq!(
        check_caller(0, None, &args(&["--package", file])),
        Err(Refusal::NoPkexecUid)
    );
    for bad in ["", "+1000", "10a0", "99999999999"] {
        assert_eq!(
            check_caller(0, Some(OsStr::new(bad)), &args(&["--package", file])),
            Err(Refusal::BadPkexecUid),
            "{bad:?}"
        );
    }
    for wrong in [
        &[][..],
        &["--package"][..],
        &["--package", file, "--package"][..],
        &["--package", file, "second"][..],
        &["--file", file][..],
        &["--package", ""][..],
    ] {
        assert!(
            matches!(
                check_caller(0, uid, &args(wrong)),
                Err(Refusal::Arguments { .. })
            ),
            "{wrong:?}"
        );
    }
    assert_eq!(
        check_caller(0, uid, &args(&["--package", "relative.pkg.tar.zst"])),
        Err(Refusal::NotAbsolute {
            path: PathBuf::from("relative.pkg.tar.zst")
        })
    );
}

#[test]
fn a_folder_a_link_or_a_missing_file_is_refused_before_anything_is_copied() {
    let (fake, tree) = tree("take");
    let stage = tree.root.join("stage");
    let real = fake
        .file("pkg/opendeepcool.pkg.tar.zst", "made up")
        .expect("a file");
    let link = fake.symlink("pkg/link.pkg.tar.zst", &real).expect("a link");
    let folder = tree.root.join("pkg");
    for (path, said) in [
        (&folder, "a folder"),
        (&link, "a link"),
        (&tree.root.join("pkg/missing"), "No such file"),
    ] {
        match take_package(path, &stage) {
            Err(StepError::Refused(Refusal::NotAFile { why, .. })) => {
                assert!(why.contains(said), "{why}");
            }
            other => panic!("{}: {other:?}", path.display()),
        }
        assert!(!stage.exists(), "nothing copied for {}", path.display());
    }
    // A stage a killed step left goes; the copy is root's alone and the file's bytes.
    fake.file("stage/old", "left").expect("a leftover stage");
    let copy = take_package(&real, &stage).expect("taken");
    assert_eq!(fs::read(&copy).expect("the copy"), b"made up");
    assert!(!stage.join("old").exists());
    let mode = |p: &Path| fs::metadata(p).expect("metadata").mode() & 0o7777;
    assert_eq!(mode(&stage), 0o700);
    assert_eq!(mode(&copy), 0o600);
}

#[test]
fn the_pkgname_is_read_from_the_one_line_that_names_it() {
    let ours = "# Generated by makepkg\npkgname = opendeepcool\npkgbase = opendeepcool\n";
    assert_eq!(pkgname(ours), Ok("opendeepcool".to_owned()));
    assert_eq!(pkgname("pkgname = other\n"), Ok("other".to_owned()));
    assert!(pkgname("pkgbase = opendeepcool\n").is_err());
    assert!(pkgname("pkgname = a\npkgname = b\n").is_err());
    assert!(pkgname("pkgname = \n").is_err());
}

/// A made-up PC for the step: each command's answer by its program and first argument, and
/// every command run, in order.
struct FakeSystem {
    answers: HashMap<String, Ran>,
    ran: RefCell<Vec<String>>,
}

impl FakeSystem {
    fn new(answers: &[(&str, bool, &str)]) -> FakeSystem {
        FakeSystem {
            answers: answers
                .iter()
                .map(|(key, ok, stdout)| {
                    (
                        (*key).to_owned(),
                        Ran {
                            ok: *ok,
                            stdout: (*stdout).to_owned(),
                            stderr: String::new(),
                        },
                    )
                })
                .collect(),
            ran: RefCell::new(Vec::new()),
        }
    }
}

impl System for FakeSystem {
    fn run(&self, program: &Path, args: &[&OsStr]) -> Result<Ran, String> {
        let name = program
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let first = args
            .first()
            .map(|a| a.to_string_lossy())
            .unwrap_or_default();
        let line = std::iter::once(name.clone())
            .chain(args.iter().map(|a| a.to_string_lossy().into_owned()))
            .collect::<Vec<_>>()
            .join(" ");
        self.ran.borrow_mut().push(line);
        Ok(self
            .answers
            .get(&format!("{name} {first}"))
            .cloned()
            .unwrap_or(Ran {
                ok: true,
                ..Ran::default()
            }))
    }
}

fn paths(tree: &Tree) -> Paths {
    Paths {
        tree: tree.clone(),
        stage: tree.root.join("stage"),
        odc_dev: PathBuf::from("/made/up/odc-dev"),
        repo: PathBuf::from("/made/up/checkout"),
        manifest: tree.root.join("var/lib/opendeepcool-dev/manifest"),
    }
}

const OURS: &str = "pkgname = opendeepcool\n";

#[test]
fn another_package_s_file_or_a_pc_without_the_package_is_refused_before_any_change() {
    let (fake, tree) = clean("refused");
    let file = fake.file("pkg/x.pkg.tar.zst", "made up").expect("a file");
    let paths = paths(&tree);
    let other = FakeSystem::new(&[("bsdtar -xOf", true, "pkgname = other\n")]);
    let mut out = Vec::new();
    match step(&other, &paths, &file, &mut out) {
        Err(StepError::Refused(Refusal::NotThePackage { why, .. })) => {
            assert!(why.contains("pkgname is other"), "{why}");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(other.ran.borrow().len(), 1, "only bsdtar ran");
    let missing = FakeSystem::new(&[("bsdtar -xOf", true, OURS), ("pacman -Qlq", false, "")]);
    assert!(matches!(
        step(&missing, &paths, &file, &mut out),
        Err(StepError::Refused(Refusal::NotInstalled { .. }))
    ));
    assert!(out.is_empty(), "no part reported");
    assert!(!paths.stage.exists(), "the copy is gone");
}

#[test]
fn the_parts_run_in_order_and_the_first_failure_stops_them_with_what_the_pc_holds() {
    let (fake, tree) = clean("parts");
    fake.file("var/lib/opendeepcool-dev/manifest", "file x\n")
        .expect("the test access");
    let file = fake.file("pkg/x.pkg.tar.zst", "made up").expect("a file");
    let paths = paths(&tree);
    let listing = "/usr/\n/usr/lib/opendeepcool/opendeepcoold\n";
    let well = FakeSystem::new(&[
        ("bsdtar -xOf", true, OURS),
        ("pacman -Qlq", true, listing),
        ("systemctl is-active", true, "active\n"),
        ("pacman -Qoq", true, "filesystem\n"),
    ]);
    // The service reads active before the install too: nothing_on fails there.
    let mut out = Vec::new();
    let result = step(&well, &paths, &file, &mut out);
    let text = String::from_utf8(out).expect("UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert!(matches!(result, Err(StepError::Failed(_))), "{result:?}");
    assert_eq!(lines.len(), 5, "{text}");
    for (line, part) in lines.iter().zip([
        "ok test_access_off",
        "ok uninstall",
        "ok nothing_left",
        "ok install",
        "FAILED nothing_on",
    ]) {
        assert!(line.starts_with(part), "{line}");
    }
    assert!(
        lines[4].contains("opendeepcool.service is active"),
        "{}",
        lines[4]
    );
    assert!(lines[4].contains("the PC holds: package:"), "{}", lines[4]);
    let ran = well.ran.borrow();
    assert!(ran.iter().any(|r| r == "odc-dev remove-root"), "{ran:?}");
    assert!(
        ran.iter()
            .any(|r| r == "pacman -R --noconfirm opendeepcool")
    );
    assert!(
        !ran.iter().any(|r| r.starts_with("opendeepcool-boot")),
        "{ran:?}"
    );
    assert!(!paths.stage.exists(), "the copy is gone");
}

#[test]
fn every_part_passes_on_a_pc_that_does_what_it_should() {
    let (fake, tree) = clean("every");
    fake.file("var/lib/opendeepcool-dev/manifest", "file x\n")
        .expect("the test access");
    let file = fake.file("pkg/x.pkg.tar.zst", "made up").expect("a file");
    let paths = paths(&tree);
    /// Inactive until `opendeepcool-boot on` has run, then active.
    struct Pc(FakeSystem);
    impl System for Pc {
        fn run(&self, program: &Path, args: &[&OsStr]) -> Result<Ran, String> {
            let mut ran = self.0.run(program, args)?;
            if program.ends_with("systemctl") && args.first() == Some(&OsStr::new("is-active")) {
                let on = self
                    .0
                    .ran
                    .borrow()
                    .iter()
                    .any(|r| r == "opendeepcool-boot on");
                ran.stdout = if on { "active\n" } else { "inactive\n" }.to_owned();
            }
            Ok(ran)
        }
    }
    let pc = Pc(FakeSystem::new(&[
        ("bsdtar -xOf", true, OURS),
        ("pacman -Qlq", true, "/usr/\n"),
        ("pacman -Qoq", true, "filesystem\n"),
    ]));
    let mut out = Vec::new();
    step(&pc, &paths, &file, &mut out).expect("every part");
    let text = String::from_utf8(out).expect("UTF-8");
    let parts: Vec<&str> = text
        .lines()
        .map(|l| l.split(' ').nth(1).unwrap_or_default())
        .collect();
    assert_eq!(
        parts,
        [
            "test_access_off",
            "uninstall",
            "nothing_left",
            "install",
            "nothing_on",
            "turned_on",
            "service_active",
            "test_access_on",
        ],
        "{text}"
    );
    assert!(text.lines().all(|l| l.starts_with("ok ")), "{text}");
    let ran = pc.0.ran.borrow();
    let index = |wanted: &str| {
        ran.iter()
            .position(|r| r.starts_with(wanted))
            .unwrap_or_else(|| panic!("{wanted} didn't run: {ran:?}"))
    };
    assert!(index("odc-dev remove-root") < index("pacman -R"));
    assert!(index("pacman -R") < index("pacman -U"));
    assert!(index("pacman -U") < index("opendeepcool-boot on"));
    assert!(index("opendeepcool-boot on") < index("odc-dev test-access-root"));
    assert!(
        ran.iter()
            .any(|r| r == "odc-dev test-access-root --repo /made/up/checkout"),
        "{ran:?}"
    );
}

#[test]
fn the_owner_s_programs_that_hold_the_cooler_are_named_and_others_are_not() {
    let (fake, tree) = tree("holders");
    let node = fake.hidraw(3, LP360_HID_ID).expect("the node");
    let other = fake.file("dev/null-ish", "").expect("another file");
    for (pid, comm, target) in [
        ("101", "wineserver", &node),
        ("102", "bash", &other),
        ("103", "odc-e2e", &node),
    ] {
        fake.file(format!("proc/{pid}/comm"), format!("{comm}\n"))
            .expect("comm");
        fs::create_dir_all(tree.root.join(format!("proc/{pid}/fd"))).expect("fd");
        symlink(target, tree.root.join(format!("proc/{pid}/fd/7"))).expect("an open file");
    }
    fake.file("proc/self/comm", "x")
        .expect("not a process number");
    assert_eq!(
        holders(&tree.root.join("proc"), &node, 103),
        ["101 (wineserver)"]
    );
}
